//! `scripts/*.asm`: skrypty map (`<Mapa>_Script`, wołane co obrót `OverworldLoop` przez `RunMapScript`).
//!
//! ETAP R7b: pokój Reda na start nowej gry; ETAP R8a: Pallet Town i początek laboratorium Oaka.

pub mod oaks_lab;
pub mod pallet_town;
pub mod reds_house_2f;

use crate::data::MapText;
use crate::exec::GameResult;
use crate::mem::Gb;

/// Numer tekstu bieżącej mapy (`TEXT_*`, pozycja w `<Mapa>_TextPointers` od 1) o etykiecie `label`; 0, gdy brak.
#[must_use]
pub fn text_id(gb: &Gb, label: &str) -> u8 {
    gb.data
        .map(gb.wram.cur_map)
        .and_then(|m| {
            m.texts.iter().position(|t| {
                matches!(t, MapText::Text(i) if gb.data.text.names.get(usize::from(*i)).is_some_and(|n| n == label))
            })
        })
        .and_then(|i| u8::try_from(i + 1).ok())
        .unwrap_or(0)
}

/// Skrypt bieżącej mapy (`wCurMapScriptPtr`); mapy bez przeniesionego skryptu nic nie robią.
///
/// # Źródło asm
/// `home/overworld.asm` → `RunMapScript` (`SwitchToMapRomBank`, `jp hl` do `wCurMapScriptPtr`).
///
/// Mapy, których skrypt to sam `ExecuteCurMapScriptInTable` z trzema krokami trenerów (Viridian Forest, Route 3…;
/// ETAP R25), wykonują [`crate::home::trainers::trainer_map_script`].
///
/// # Uproszczenia
/// Skrypty pozostałych map (oraz `TryPushingBoulder`) — kolejne etapy.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`] (teksty w skryptach).
pub async fn run_cur_map_script(gb: &mut Gb) -> GameResult {
    let (label, trainer_script) = gb.data.map(gb.wram.cur_map).map_or_else(
        || (String::new(), None),
        |m| {
            let var = m.trainers.as_ref().and_then(|t| t.script_var.clone());
            (m.label.clone(), var)
        },
    );
    match label.as_str() {
        "RedsHouse2F" => reds_house_2f::reds_house_2f_script(gb),
        "PalletTown" => Box::pin(pallet_town::pallet_town_script(gb)).await?,
        "OaksLab" => Box::pin(oaks_lab::oaks_lab_script(gb)).await?,
        _ => {
            if let Some(var) = trainer_script {
                Box::pin(crate::home::trainers::trainer_map_script(gb, &var)).await?;
            }
        }
    }
    Ok(())
}
