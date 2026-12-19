//! `ItemUseSurfboard` (ETAP R42): wejście na wodę i zejście na ląd ruchem SURF.

use super::item_use_failed;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::overworld::{check_for_tile_pair_collisions_table, tile_pair_collisions_water};
use crate::home::text::print_text;
use crate::hw::{BIT_SCRIPTED_MOVEMENT_STATE, PAD_DOWN, PAD_LEFT, PAD_RIGHT, PAD_UP};
use crate::mem::Gb;

/// `wUnusedSimulatedJoypadStatesMask` ($CD39).
const W_UNUSED_SIMULATED_JOYPAD_STATES_MASK: u16 = 0xCD39;
/// `wSpriteStateData1`, bit `BIT_FACE_PLAYER` w `MOVEMENTSTATUS`.
const BIT_FACE_PLAYER: u8 = 7;

/// SURF (przez `UseItem` z `SURFBOARD`): pieszo — wejście na wodę przed graczem (krok symulowanym przyciskiem,
/// „X got on Y!”), na wodzie — zejście na przechodni ląd bez NPC i bez różnicy wysokości, inaczej „There's no place
/// to get off!”; na kafelku bez wody „No `SURFing` on X here!”.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUseSurfboard` (`.tryToStopSurfing`, `.passableTileLoop`,
/// `.cannotStopSurfing`, `.stopSurfing`, `.makePlayerMoveForward`, `.storeSimulatedButtonPress`),
/// `SurfingAttemptFailed`, `IsNextTileShoreOrWater`; `home/overworld.asm` → `IsSpriteInFrontOfPlayer2`.
///
/// # Zgodność ze sprzętem
/// Jak w asm: `wTileInFrontOfPlayer` i `wTilePlayerStandingOn` pochodzą z ostatniego sprawdzenia na mapie (procedura
/// ich nie odświeża). Po `IsSpriteInFrontOfPlayer2` asm kasuje `BIT_FACE_PLAYER` pod HL: u znalezionego NPC
/// (`MOVEMENTSTATUS`), a bez niego — w bajcie za ostatnim slotem sprite'ów (numer obrazka slotu `wNumSprites` + 1).
/// Zejście kończy się `wJoyIgnore` = $FF i grafiką pieszo (4 klatki); grafikę Surfa wczytuje `CloseTextDisplay`.
///
/// # Uproszczenia
/// Muzyka Surfa nie gra; przy `wNumSprites` = 0 bit pod przypadkowym HL nie jest kasowany.
///
/// # Errors
/// Soft reset w tekście.
pub(super) async fn item_use_surfboard(gb: &mut Gb) -> GameResult {
    let state = gb.wram.walk_bike_surf_state;
    gb.wram.walk_bike_surf_state_copy = state;
    let table = tile_pair_collisions_water(gb);
    if state != 2 {
        if !is_next_tile_shore_or_water(gb) || check_for_tile_pair_collisions_table(gb, &table) {
            return item_use_failed(gb, "_NoSurfingHereText").await;
        }
        make_player_move_forward(gb);
        gb.wram.status_flags5 |= 1 << BIT_SCRIPTED_MOVEMENT_STATE;
        gb.wram.walk_bike_surf_state = 2;
        crate::home::audio::play_default_music(gb).await;
        let src = far_text(gb, &["_SurfingGotOnText"]);
        return print_text(gb, src).await;
    }
    // .tryToStopSurfing
    gb.hram.text_id = 0; // hSpriteIndex
    crate::home::overworld::is_sprite_in_front_of_player(gb, 16);
    clear_face_player_bit(gb);
    let blocked = gb.hram.text_id != 0 || check_for_tile_pair_collisions_table(gb, &table);
    let passable = gb
        .data
        .tileset(gb.wram.cur_map_tileset)
        .is_some_and(|t| t.collision.contains(&gb.wram.tile_in_front_of_player));
    if blocked || !passable {
        let src = far_text(gb, &["_SurfingNoPlaceToGetOffText"]);
        return print_text(gb, src).await;
    }
    // .stopSurfing
    make_player_move_forward(gb);
    gb.wram.status_flags5 |= 1 << BIT_SCRIPTED_MOVEMENT_STATE;
    gb.wram.walk_bike_surf_state = 0;
    gb.wram.joy_ignore = 0xFF;
    crate::home::audio::play_default_music(gb).await;
    crate::home::overworld_maps::load_walking_player_sprite_graphics(gb).await;
    Ok(())
}

/// `res BIT_FACE_PLAYER, [hl]` po `IsSpriteInFrontOfPlayer2`: HL wskazuje `MOVEMENTSTATUS` znalezionego NPC albo
/// bajt za ostatnim przejrzanym slotem.
fn clear_face_player_bit(gb: &mut Gb) {
    let found = gb.hram.text_id;
    let count = gb.wram.num_sprites;
    let offset = if found != 0 {
        (found << 4) | crate::hw::sprite1::MOVEMENT_STATUS
    } else if count != 0 {
        count.wrapping_add(1) << 4
    } else {
        return;
    };
    let value = gb.wram.spr1(offset) & !(1 << BIT_FACE_PLAYER);
    gb.wram.set_spr1(offset, value);
}

/// `.makePlayerMoveForward`: jeden symulowany przycisk kierunku, w którym patrzy gracz (`wPlayerDirection`).
fn make_player_move_forward(gb: &mut Gb) {
    let direction = gb.wram.player_direction;
    let button = if direction & crate::hw::PLAYER_DIR_UP != 0 {
        PAD_UP
    } else if direction & crate::hw::PLAYER_DIR_DOWN != 0 {
        PAD_DOWN
    } else if direction & crate::hw::PLAYER_DIR_LEFT != 0 {
        PAD_LEFT
    } else {
        PAD_RIGHT
    };
    if let Some(slot) = gb.wram.simulated_joypad_states.first_mut() {
        *slot = button;
    }
    gb.w8(W_UNUSED_SIMULATED_JOYPAD_STATES_MASK, 0);
    gb.wram.simulated_joypad_states_index = 1;
}

/// Czy przed graczem jest woda albo brzeg (C = 0 → `true`): tylko na tilesetach z `WaterTilesets`; $14 (woda),
/// $32 i $48 (wschodnie brzegi — poza `SHIP_PORT`).
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `IsNextTileShoreOrWater` (`.skipShoreTiles`, `.shoreOrWater`).
#[must_use]
pub fn is_next_tile_shore_or_water(gb: &Gb) -> bool {
    let tileset = gb.wram.cur_map_tileset;
    if !gb.data.travel.water_tilesets.contains(&tileset) {
        return false;
    }
    let tile = gb.wram.tile_in_front_of_player;
    tile == 0x14 || (tileset != crate::hw::SHIP_PORT && (tile == 0x48 || tile == 0x32))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::tests::{test_data, test_gb};

    #[test]
    fn woda_i_brzeg_przed_graczem() {
        let mut gb = test_gb();
        let mut data = test_data();
        data.travel.water_tilesets = vec![0, crate::hw::SHIP_PORT];
        gb.data = std::rc::Rc::new(data);
        for (tileset, tile, ok) in [
            (0, 0x14, true),
            (0, 0x32, true),
            (0, 0x48, true),
            (0, 0x2C, false),
            (crate::hw::SHIP_PORT, 0x32, false),
            (crate::hw::SHIP_PORT, 0x14, true),
            (5, 0x14, false),
        ] {
            gb.wram.cur_map_tileset = tileset;
            gb.wram.tile_in_front_of_player = tile;
            assert_eq!(is_next_tile_shore_or_water(&gb), ok, "{tileset} {tile:#x}");
        }
    }
}
