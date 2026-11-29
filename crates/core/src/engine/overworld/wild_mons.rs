//! `engine/overworld/wild_mons.asm`: `LoadWildData` (ETAP R9a).

use crate::mem::Gb;
use crate::ram::{W_GRASS_MONS, W_GRASS_RATE, W_WATER_MONS, W_WATER_RATE};

/// Wczytuje częstość i sloty dzikich Pokémonów bieżącej mapy do `wGrassRate`/`wGrassMons` i `wWaterRate`/`wWaterMons`.
///
/// # Źródło asm
/// `engine/overworld/wild_mons.asm` → `LoadWildData` (`WildDataPointers[wCurMap]`, `.NoGrassData`).
///
/// # Zgodność ze sprzętem
/// Przy częstości 0 sloty nie są kopiowane — w `wGrassMons` zostaje zawartość z poprzedniej mapy (podstawa błędu
/// `MissingNo.`, jak w oryginale).
///
/// # Uproszczenia
/// Brak.
pub fn load_wild_data(gb: &mut Gb) {
    let Some(map) = gb.data.battle.wild.get(usize::from(gb.wram.cur_map)).copied() else {
        return;
    };
    gb.w8(W_GRASS_RATE, map.grass_rate);
    if map.grass_rate != 0 {
        for (i, byte) in (0..).zip(map.grass) {
            gb.w8(W_GRASS_MONS + i, byte);
        }
    }
    gb.w8(W_WATER_RATE, map.water_rate);
    if map.water_rate != 0 {
        for (i, byte) in (0..).zip(map.water) {
            gb.w8(W_WATER_MONS + i, byte);
        }
    }
}
