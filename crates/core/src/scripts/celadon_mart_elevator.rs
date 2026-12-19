//! `scripts/CeladonMartElevator.asm`: winda w Celadon Mart (ETAP R43).

use crate::exec::GameResult;
use crate::hw::{BIT_CUR_MAP_LOADED_1, BIT_CUR_MAP_USED_ELEVATOR};
use crate::mem::Gb;
use crate::ram::W_ELEVATOR_WARP_MAPS;

/// Etykieta windy w [`crate::data::MapEventsData::elevators`].
const ELEVATOR: &str = "CeladonMartElevator";

/// Skrypt mapy: po wejściu dwa warpy wyjścia prowadzą tam, skąd gracz przyszedł; po wyborze piętra — drżenie windy.
///
/// # Źródło asm
/// `scripts/CeladonMartElevator.asm` → `CeladonMartElevator_Script` (`CeladonMartElevatorStoreWarpEntriesScript`,
/// `CeladonMartElevatorShakeScript`, `wAutoTextBoxDrawingControl = 0`,
/// `wDoNotWaitForButtonPressAfterDisplayingText = 1`).
pub async fn celadon_mart_elevator_script(gb: &mut Gb) {
    let flags = gb.wram.current_map_script_flags;
    gb.wram.current_map_script_flags &= !(1 << BIT_CUR_MAP_LOADED_1);
    if flags & (1 << BIT_CUR_MAP_LOADED_1) != 0 {
        let (warp, map) = (gb.wram.warped_from_which_warp, gb.wram.warped_from_which_map);
        for entry in 0..2 {
            if let Some(slot) = gb.wram.warp_entries.get_mut(entry * 4 + 2..entry * 4 + 4) {
                slot.copy_from_slice(&[warp, map]);
            }
        }
    }
    let used = gb.wram.current_map_script_flags & (1 << BIT_CUR_MAP_USED_ELEVATOR) != 0;
    gb.wram.current_map_script_flags &= !(1 << BIT_CUR_MAP_USED_ELEVATOR);
    if used {
        crate::engine::overworld::elevator::shake_elevator(gb).await;
    }
    gb.wram.auto_text_box_drawing_control = 0;
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 1;
}

/// Panel windy: lista pięter (`LoadItemList`), cele pięter do `wElevatorWarpMaps`, menu pięter.
///
/// # Źródło asm
/// `scripts/CeladonMartElevator.asm` → `CeladonMartElevatorText` (`CeladonMartElevatorCopyWarpMapsScript`,
/// `predef DisplayElevatorFloorMenu`).
///
/// # Errors
/// Soft reset w tekście i menu.
pub async fn celadon_mart_elevator_text(gb: &mut Gb) -> GameResult {
    let Some(elevator) = gb
        .data
        .map_events
        .elevators
        .iter()
        .find(|e| e.map == ELEVATOR)
        .cloned()
    else {
        return Ok(());
    };
    crate::home::text_script::load_item_list(gb, &elevator.floors);
    let maps: Vec<u8> = elevator.warp_maps.iter().flatten().copied().collect();
    gb.copy_bytes_to(W_ELEVATOR_WARP_MAPS, &maps);
    Box::pin(crate::engine::events::elevator::display_elevator_floor_menu(gb)).await
}
