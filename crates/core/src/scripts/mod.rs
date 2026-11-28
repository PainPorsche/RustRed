//! `scripts/*.asm`: skrypty map (`<Mapa>_Script`, wołane co obrót `OverworldLoop` przez `RunMapScript`).
//!
//! ETAP R7b: pierwszy skrypt — pokój Reda na start nowej gry. Pozostałe mapy — ETAP R8.

pub mod reds_house_2f;

use crate::mem::Gb;

/// Skrypt bieżącej mapy (`wCurMapScriptPtr`); mapy bez przeniesionego skryptu nic nie robią.
///
/// # Źródło asm
/// `home/overworld.asm` → `RunMapScript` (`SwitchToMapRomBank`, `jp hl` do `wCurMapScriptPtr`).
///
/// # Uproszczenia
/// Skrypty pozostałych map (oraz `TryPushingBoulder`) — ETAP R8 i dalej.
pub fn run_cur_map_script(gb: &mut Gb) {
    let label = gb
        .data
        .map(gb.wram.cur_map)
        .map_or_else(String::new, |m| m.label.clone());
    if label == "RedsHouse2F" {
        reds_house_2f::reds_house_2f_script(gb);
    }
}
