//! `engine/battle/wild_encounters.asm`: `TryDoWildEncounter` (ETAP R9a).

use crate::engine::overworld::player_state::is_player_standing_on_door_tile_or_warp_tile;
use crate::exec::GameResult;
use crate::home::text::{coord, peek};
use crate::hw::{FIRST_INDOOR_MAP, FOREST};
use crate::mem::Gb;
use crate::ram::{
    W_CUR_ENEMY_LEVEL, W_CUR_PARTY_SPECIES, W_ENEMY_MON_SPECIES2, W_GRASS_MONS, W_GRASS_RATE,
    W_PARTY_MON1_LEVEL, W_REPEL_REMAINING_STEPS, W_WATER_MONS, W_WATER_RATE,
};

/// `TEXT_REPEL_WORE_OFF` (`constants/text_constants.asm`).
const TEXT_REPEL_WORE_OFF: u8 = 0xD2;
/// Kafelek wody we wszystkich tilesetach z wodą (`$14`).
const WATER_TILE: u8 = 0x14;

/// Czy gracz stoi o kafelek poza mapą (`wYCoord = 2 × wysokość` albo `−1`, tak samo X).
///
/// # Źródło asm
/// `engine/overworld/is_player_just_outside_map.asm` → `IsPlayerJustOutsideMap`.
fn is_player_just_outside_map(gb: &Gb) -> bool {
    // `add a` / `cp b` / `ret z` / `inc b` (Z, gdy współrzędna = $FF).
    let outside = |coord: u8, size: u8| coord == size.wrapping_mul(2) || coord == 0xFF;
    outside(gb.wram.y_coord, gb.wram.cur_map_height) || outside(gb.wram.x_coord, gb.wram.cur_map_width)
}

/// Próbuje rozpocząć spotkanie z dzikim Pokémonem; `true` = spotkanie (gatunek i poziom w `wEnemyMonSpecies2`,
/// `wCurPartySpecies`, `wCurEnemyLevel`).
///
/// # Źródło asm
/// `engine/battle/wild_encounters.asm` → `TryDoWildEncounter` (`.notStandingOnDoorOrWarpTile`, `.next`,
/// `.CanEncounter`, `.determineEncounterSlot`, `.gotWildEncounterType`, `.lastRepelStep`, `.willEncounter`).
///
/// # Zgodność ze sprzętem
/// Losowość to bieżące `hRandomAdd`/`hRandomSub` (bez wywołania `Random`): spotkanie, gdy `hRandomAdd` <
/// częstości; slot — pierwszy z `WildMonEncounterSlotChances` o sumie ≥ `hRandomSub`. O trawie/wodzie decyduje
/// kafelek (9, 9) ekranu, o tabeli — kafelek (8, 9) (lewy brzeg wody bierze tabelę trawy, jak w oryginale);
/// w budynkach z dzikimi Pokémonami (poza lasem) spotkanie jest wszędzie.
///
/// # Uproszczenia
/// Brak.
///
/// # Errors
/// Soft reset w tekście „REPEL’s effect wore off”.
pub async fn try_do_wild_encounter(gb: &mut Gb) -> GameResult<bool> {
    if gb.wram.npc_movement_script_pointer_table_num != 0 || gb.wram.movement_flags != 0 {
        return Ok(false);
    }
    if is_player_standing_on_door_tile_or_warp_tile(gb) || is_player_just_outside_map(gb) {
        return Ok(false);
    }
    let repel = gb.r8(W_REPEL_REMAINING_STEPS);
    if repel != 0 {
        let left = repel - 1;
        if left == 0 {
            // .lastRepelStep
            gb.w8(W_REPEL_REMAINING_STEPS, 0);
            gb.hram.text_id = TEXT_REPEL_WORE_OFF;
            crate::home::window::enable_auto_text_box_drawing(gb);
            crate::home::text_script::display_text_id(gb).await?;
            return Ok(false);
        }
        gb.w8(W_REPEL_REMAINING_STEPS, left);
    }
    let tile = peek(gb, coord(9, 9));
    let rate = if tile == gb.wram.grass_tile {
        gb.r8(W_GRASS_RATE)
    } else if tile == WATER_TILE {
        gb.r8(W_WATER_RATE)
    } else if gb.wram.cur_map >= FIRST_INDOOR_MAP && gb.wram.cur_map_tileset != FOREST {
        gb.r8(W_GRASS_RATE)
    } else {
        return Ok(false);
    };
    if gb.hram.random_add >= rate {
        return Ok(false);
    }
    let b = gb.hram.random_sub;
    let slot = gb
        .data
        .battle
        .slot_chances
        .iter()
        .find(|[chance, _]| *chance >= b)
        .map_or(0, |[_, slot]| *slot);
    let table = if peek(gb, coord(8, 9)) == WATER_TILE {
        W_WATER_MONS
    } else {
        W_GRASS_MONS
    };
    let at = table.wrapping_add(u16::from(slot));
    let level = gb.r8(at);
    let species = gb.r8(at.wrapping_add(1));
    gb.w8(W_CUR_ENEMY_LEVEL, level);
    gb.w8(W_CUR_PARTY_SPECIES, species);
    gb.w8(W_ENEMY_MON_SPECIES2, species);
    // Repel: spotkanie tylko z Pokémonem o poziomie ≥ poziomu pierwszego w drużynie.
    let repelled = gb.r8(W_REPEL_REMAINING_STEPS) != 0 && level < gb.r8(W_PARTY_MON1_LEVEL);
    Ok(!repelled)
}
