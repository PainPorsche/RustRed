//! `engine/overworld/player_state.asm`: kafelek i pozycja przed graczem.

use crate::hw::{SPRITE_FACING_DOWN, SPRITE_FACING_LEFT, SPRITE_FACING_RIGHT, SPRITE_FACING_UP, sprite1};
use crate::mem::Gb;

/// Kafelek i pole przed graczem: zwraca (`d` = Y, `e` = X, `c` = kafelek) i zapisuje `wTileInFrontOfPlayer`.
///
/// # Źródło asm
/// `engine/overworld/player_state.asm` → `_GetTileAndCoordsInFrontOfPlayer` (`predef
/// GetTileAndCoordsInFrontOfPlayer`): kafelki `wTileMap` (8, 11) w dół, (8, 7) w górę, (6, 9) w lewo, (10, 9) w prawo.
///
/// # Zgodność ze sprzętem
/// Współrzędne 8-bitowe z przekręceniem (`inc d`/`dec d`). Przy kierunku spoza czterech wartości kafelkiem jest
/// sam kierunek (rejestr `a` w `.storeTile`) — jak w oryginale.
///
/// # Uproszczenia
/// Brak.
pub fn get_tile_and_coords_in_front_of_player(gb: &mut Gb) -> (u8, u8, u8) {
    let (mut d, mut e) = (gb.wram.y_coord, gb.wram.x_coord);
    let facing = gb.wram.spr1(sprite1::FACING_DIRECTION);
    let tile = |x, y| gb.wram.tile(x, y).unwrap_or(0);
    let c = match facing {
        SPRITE_FACING_DOWN => {
            d = d.wrapping_add(1);
            tile(8, 11)
        }
        SPRITE_FACING_UP => {
            d = d.wrapping_sub(1);
            tile(8, 7)
        }
        SPRITE_FACING_LEFT => {
            e = e.wrapping_sub(1);
            tile(6, 9)
        }
        SPRITE_FACING_RIGHT => {
            e = e.wrapping_add(1);
            tile(10, 9)
        }
        other => other,
    };
    gb.wram.tile_in_front_of_player = c;
    (d, e, c)
}

/// `hPlayerFacing` ($FFDB): bit kierunku pchania głazu (`BIT_FACING_DOWN` 0, `_UP` 1, `_LEFT` 2, `_RIGHT` 3).
const H_PLAYER_FACING: u16 = 0xFFDB;
/// `hPlayerYCoord` ($FFDC) — tu Y głazu (z przesunięciem 4).
const H_PLAYER_Y_COORD: u16 = 0xFFDC;
/// `hPlayerXCoord` ($FFDD) — tu X głazu (z przesunięciem 4).
const H_PLAYER_X_COORD: u16 = 0xFFDD;
/// `wBoulderSpriteIndex` ($D718).
pub const W_BOULDER_SPRITE_INDEX: u16 = 0xD718;
/// `wTileInFrontOfBoulderAndBoulderCollisionResult` ($D71C).
pub const W_TILE_IN_FRONT_OF_BOULDER_AND_BOULDER_COLLISION_RESULT: u16 = 0xD71C;
/// `wSprite01StateData2MapY` ($C214).
const W_SPRITE01_STATE_DATA2_MAP_Y: u16 = 0xC214;

/// Kafelek dwa pola przed graczem (za głazem): zapis do `wTileInFrontOfBoulderAndBoulderCollisionResult`
/// i `wTileInFrontOfPlayer`, bit kierunku w `hPlayerFacing`; zwraca kafelek.
///
/// # Źródło asm
/// `engine/overworld/player_state.asm` → `GetTileTwoStepsInFrontOfPlayer` (kafelki (8, 13), (8, 5), (4, 9), (12, 9)).
///
/// # Zgodność ze sprzętem
/// Przy kierunku spoza czterech wartości kafelkiem jest sam kierunek (rejestr `a`), jak w oryginale.
pub fn get_tile_two_steps_in_front_of_player(gb: &mut Gb) -> u8 {
    gb.w8(H_PLAYER_FACING, 0);
    let facing = gb.wram.spr1(sprite1::FACING_DIRECTION);
    let (bit, x, y) = match facing {
        SPRITE_FACING_DOWN => (0, 8, 13),
        SPRITE_FACING_UP => (1, 8, 5),
        SPRITE_FACING_LEFT => (2, 4, 9),
        SPRITE_FACING_RIGHT => (3, 12, 9),
        _ => (8, 0, 0),
    };
    let tile = if bit < 8 {
        gb.w8(H_PLAYER_FACING, 1 << bit);
        gb.wram.tile(x, y).unwrap_or(0)
    } else {
        facing
    };
    gb.w8(W_TILE_IN_FRONT_OF_BOULDER_AND_BOULDER_COLLISION_RESULT, tile);
    gb.wram.tile_in_front_of_player = tile;
    tile
}

/// Czy głazu nie da się pchnąć: kafelek za nim nieprzechodni, różnica wysokości, schody ($15) albo inny sprite
/// za głazem — wynik ($FF = kolizja, 0 = wolne) w `wTileInFrontOfBoulderAndBoulderCollisionResult`.
///
/// # Źródło asm
/// `engine/overworld/player_state.asm` → `CheckForCollisionWhenPushingBoulder` (`.loop`, `.done`,
/// `CheckForTilePairCollisions2` z `TilePairCollisionsLand`), `CheckForBoulderCollisionWithSprites`
/// (`.pushingVerticallyLoop`, `.pushingHorizontallyLoop`, `.failure`).
///
/// # Zgodność ze sprzętem
/// Jak w asm: sprawdzane są wszystkie sprite'y 1…`wNumSprites` po `MAPY`/`MAPX`, także ukryte (głaz, który wpadł do
/// dziury, dalej blokuje swoje stare pole).
pub fn check_for_collision_when_pushing_boulder(gb: &mut Gb) {
    let tile = get_tile_two_steps_in_front_of_player(gb);
    let passable = gb
        .data
        .tileset(gb.wram.cur_map_tileset)
        .is_some_and(|t| t.collision.contains(&tile));
    let result = if !passable
        || crate::home::overworld::check_for_tile_pair_collisions2_land(gb)
        || gb.r8(W_TILE_IN_FRONT_OF_BOULDER_AND_BOULDER_COLLISION_RESULT) == 0x15
    {
        0xFF
    } else {
        check_for_boulder_collision_with_sprites(gb)
    };
    gb.w8(W_TILE_IN_FRONT_OF_BOULDER_AND_BOULDER_COLLISION_RESULT, result);
}

/// `CheckForBoulderCollisionWithSprites`: $FF, gdy któryś sprite stoi na polu, na które głaz ma się przesunąć.
fn check_for_boulder_collision_with_sprites(gb: &mut Gb) -> u8 {
    let boulder = gb.r8(W_BOULDER_SPRITE_INDEX).wrapping_sub(1);
    let base = W_SPRITE01_STATE_DATA2_MAP_Y.wrapping_add(u16::from(boulder.rotate_left(4)));
    let (y, x) = (gb.r8(base), gb.r8(base.wrapping_add(1)));
    gb.w8(H_PLAYER_Y_COORD, y);
    gb.w8(H_PLAYER_X_COORD, x);
    let facing = gb.r8(H_PLAYER_FACING);
    let target = if facing & 0b11 != 0 {
        (
            if facing & 1 != 0 {
                y.wrapping_add(1)
            } else {
                y.wrapping_sub(1)
            },
            x,
        )
    } else {
        (
            y,
            if facing & 0b100 != 0 {
                x.wrapping_sub(1)
            } else {
                x.wrapping_add(1)
            },
        )
    };
    // `dec c` / `jr z, .success` po każdym sprawdzeniu: przy `wNumSprites` = 0 pętla przechodzi 256 wpisów.
    let count = match gb.wram.num_sprites {
        0 => 256,
        n => u16::from(n),
    };
    for i in 0..count {
        let at = W_SPRITE01_STATE_DATA2_MAP_Y.wrapping_add(i.wrapping_mul(16));
        if (gb.r8(at), gb.r8(at.wrapping_add(1))) == target {
            return 0xFF;
        }
    }
    0
}

/// Czy gracz patrzy na brzeg mapy (stoi na skrajnym polu w kierunku patrzenia).
///
/// # Źródło asm
/// `engine/overworld/player_state.asm` → `IsPlayerFacingEdgeOfMap` (`.facingDown`: `2 × wCurMapHeight − 1 == Y` …).
#[must_use]
pub fn is_player_facing_edge_of_map(gb: &Gb) -> bool {
    let (y, x) = (gb.wram.y_coord, gb.wram.x_coord);
    match gb.wram.spr1(sprite1::FACING_DIRECTION) >> 2 {
        0 => gb.wram.cur_map_height.wrapping_mul(2).wrapping_sub(1) == y,
        1 => y == 0,
        2 => x == 0,
        3 => gb.wram.cur_map_width.wrapping_mul(2).wrapping_sub(1) == x,
        // `srl a` z innego kierunku skacze poza tabelę `dw` (dowolny kod w ROM-ie) — tu: nie.
        _ => false,
    }
}

/// Czy przed graczem jest kafelek „dywanu” warpu (dla kierunku patrzenia).
///
/// # Źródło asm
/// `engine/overworld/player_state.asm` → `IsWarpTileInFrontOfPlayer`, `IsSSAnneBowWarpTileInFrontOfPlayer`
/// (`WarpTileListPointers` z `data/tilesets/warp_carpet_tile_ids.asm`).
#[must_use]
pub fn is_warp_tile_in_front_of_player(gb: &mut Gb) -> bool {
    get_tile_and_coords_in_front_of_player(gb);
    let tile = gb.wram.tile_in_front_of_player;
    if gb
        .data
        .map_by_label("SSAnneBow")
        .is_some_and(|m| m.id == gb.wram.cur_map)
    {
        return tile == 0x15;
    }
    let facing = usize::from(gb.wram.spr1(sprite1::FACING_DIRECTION) >> 2);
    gb.data
        .overworld
        .warp_carpet_tiles
        .get(facing)
        .is_some_and(|list| list.contains(&tile))
}

/// Czy gracz stoi na drzwiach albo kafelku warpu; kafelek warpu gasi `BIT_STANDING_ON_WARP`.
///
/// # Źródło asm
/// `engine/overworld/player_state.asm` → `IsPlayerStandingOnDoorTileOrWarpTile` (`WarpTileIDPointers`).
///
/// # Zgodność ze sprzętem
/// C = 1 (warp) dla drzwi i dla kafelka warpu; w drugim przypadku bit „stoi na warpie” jest zerowany, jak w asm.
pub fn is_player_standing_on_door_tile_or_warp_tile(gb: &mut Gb) -> bool {
    if crate::engine::overworld::doors::is_player_standing_on_door_tile(gb) {
        return true;
    }
    let tile = gb.wram.tile(8, 9).unwrap_or(0);
    let warp = gb
        .data
        .tileset(gb.wram.cur_map_tileset)
        .is_some_and(|t| t.warp_tiles.contains(&tile));
    if warp {
        gb.wram.movement_flags &= !(1 << crate::hw::BIT_STANDING_ON_WARP);
    }
    warp
}

/// Czy gracz stoi na warpie (po walce): ustawia `wDestinationWarpID`, `hWarpDestinationMap`
/// i `BIT_STANDING_ON_WARP`.
///
/// # Źródło asm
/// `engine/overworld/player_state.asm` → `IsPlayerStandingOnWarp` (`.loop`, `.nextWarp1`, `.nextWarp2`).
///
/// # Uproszczenia
/// Brak.
pub fn is_player_standing_on_warp(gb: &mut Gb) {
    let count = usize::from(gb.wram.number_of_warps);
    for i in 0..count {
        let entry = gb
            .wram
            .warp_entries
            .get(i * 4..i * 4 + 4)
            .map(|e| [e[0], e[1], e[2], e[3]]);
        let Some([y, x, warp, map]) = entry else {
            return;
        };
        if y == gb.wram.y_coord && x == gb.wram.x_coord {
            gb.wram.destination_warp_id = warp;
            gb.hram.warp_destination_map = map;
            gb.wram.movement_flags |= 1 << crate::hw::BIT_STANDING_ON_WARP;
            return;
        }
    }
}

/// `wSeafoamIslandsB3FCurScript` ($D666).
pub const W_SEAFOAM_ISLANDS_B3F_CUR_SCRIPT: u16 = 0xD666;
/// `wSeafoamIslandsB4FCurScript` ($D668).
pub const W_SEAFOAM_ISLANDS_B4F_CUR_SCRIPT: u16 = 0xD668;
/// `SCRIPT_SEAFOAMISLANDSB3F_MOVE_OBJECT` i `SCRIPT_SEAFOAMISLANDSB4F_MOVE_OBJECT`.
const SCRIPT_SEAFOAM_MOVE_OBJECT: u8 = 2;
/// `SEAFOAM_ISLANDS_B3F`.
const SEAFOAM_ISLANDS_B3F: u8 = 0xA1;
/// `SEAFOAM_ISLANDS_B4F`.
pub const SEAFOAM_ISLANDS_B4F: u8 = 0xA2;

/// Wymuszony rower (wejścia na Cycling Road z bram Route 16 i 18) albo Surf (prądy Seafoam Islands B3F i B4F) na
/// polach z `ForcedBikeOrSurfMaps`; potem grafika gracza i muzyka.
///
/// # Źródło asm
/// `engine/overworld/player_state.asm` → `CheckForceBikeOrSurf` (`.incorrectMap`, `.incorrectY`, `.forceSurfing`),
/// `home/overworld.asm` → `ForceBikeOrSurf` (`LoadPlayerSpriteGraphics`, `PlayDefaultMusic`).
///
/// # Zgodność ze sprzętem
/// Jak w asm na każdej mapie z listy (także na Route 16 i 18) zapisuje skrypt `…MoveObject` do
/// `wSeafoamIslandsB3FCurScript`, a poza B3F — także do `wSeafoamIslandsB4FCurScript`.
///
/// # Uproszczenia
/// Skrypty prądów Seafoam B3F/B4F (spychanie gracza) — etap R60.
pub async fn check_force_bike_or_surf(gb: &mut Gb) {
    if gb.wram.status_flags6 & (1 << crate::engine::battle::consts::BIT_ALWAYS_ON_BIKE) != 0 {
        return;
    }
    let (map, y, x) = (gb.wram.cur_map, gb.wram.y_coord, gb.wram.x_coord);
    if !gb.data.travel.forced_bike_or_surf.contains(&[map, y, x]) {
        return;
    }
    gb.w8(W_SEAFOAM_ISLANDS_B3F_CUR_SCRIPT, SCRIPT_SEAFOAM_MOVE_OBJECT);
    let state = if map == SEAFOAM_ISLANDS_B3F {
        2
    } else {
        gb.w8(W_SEAFOAM_ISLANDS_B4F_CUR_SCRIPT, SCRIPT_SEAFOAM_MOVE_OBJECT);
        if map == SEAFOAM_ISLANDS_B4F {
            2
        } else {
            gb.wram.status_flags6 |= 1 << crate::engine::battle::consts::BIT_ALWAYS_ON_BIKE;
            1
        }
    };
    gb.wram.walk_bike_surf_state = state;
    gb.wram.walk_bike_surf_state_copy = state;
    // ForceBikeOrSurf
    crate::home::overworld_maps::load_player_sprite_graphics(gb).await;
    crate::home::audio::play_default_music(gb).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::tests::test_gb;

    #[test]
    fn kafelek_przed_graczem_w_kazdym_kierunku() {
        let mut gb = test_gb();
        gb.wram.y_coord = 5;
        gb.wram.x_coord = 0;
        gb.wram.set_tile(8, 11, 0x11);
        gb.wram.set_tile(8, 7, 0x22);
        gb.wram.set_tile(6, 9, 0x33);
        gb.wram.set_tile(10, 9, 0x44);
        for (facing, expected) in [
            (0x0, (6, 0, 0x11)),
            (0x4, (4, 0, 0x22)),
            (0x8, (5, 0xFF, 0x33)),
            (0xC, (5, 1, 0x44)),
        ] {
            gb.wram.set_spr1(sprite1::FACING_DIRECTION, facing);
            assert_eq!(get_tile_and_coords_in_front_of_player(&mut gb), expected);
            assert_eq!(gb.wram.tile_in_front_of_player, expected.2);
        }
        gb.wram.set_spr1(sprite1::FACING_DIRECTION, 0x3);
        assert_eq!(get_tile_and_coords_in_front_of_player(&mut gb).2, 0x3);
    }

    #[test]
    fn wymuszony_rower_i_surf() {
        let mut gb = test_gb();
        let mut data = crate::mem::tests::test_data();
        data.travel.forced_bike_or_surf = vec![[0x1B, 10, 17], [SEAFOAM_ISLANDS_B3F, 7, 18]];
        data.travel.bike_riding_tilesets = vec![0];
        gb.data = std::rc::Rc::new(data);
        gb.wram.cur_map_tileset = 0;
        gb.hram.tile_animations = 1; // Surf zostaje tylko na mapie z animacją kafelków
        let run = |gb: &mut Gb| {
            let mut task = crate::exec::Task::new(async {
                check_force_bike_or_surf(gb).await;
                Ok(())
            });
            while task.step() == crate::exec::Step::Running {}
        };
        gb.wram.cur_map = 0x1B;
        (gb.wram.y_coord, gb.wram.x_coord) = (10, 17);
        run(&mut gb);
        assert_eq!(gb.wram.walk_bike_surf_state, 1);
        assert_ne!(
            gb.wram.status_flags6 & (1 << crate::engine::battle::consts::BIT_ALWAYS_ON_BIKE),
            0
        );
        assert_eq!(
            gb.r8(W_SEAFOAM_ISLANDS_B4F_CUR_SCRIPT),
            SCRIPT_SEAFOAM_MOVE_OBJECT
        );
        gb.wram.status_flags6 = 0;
        gb.w8(W_SEAFOAM_ISLANDS_B4F_CUR_SCRIPT, 0);
        gb.wram.cur_map = SEAFOAM_ISLANDS_B3F;
        (gb.wram.y_coord, gb.wram.x_coord) = (7, 18);
        run(&mut gb);
        assert_eq!(gb.wram.walk_bike_surf_state, 2);
        assert_eq!(
            gb.r8(W_SEAFOAM_ISLANDS_B3F_CUR_SCRIPT),
            SCRIPT_SEAFOAM_MOVE_OBJECT
        );
        assert_eq!(gb.r8(W_SEAFOAM_ISLANDS_B4F_CUR_SCRIPT), 0);
    }
}
