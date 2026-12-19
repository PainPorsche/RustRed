//! `engine/events/elevator.asm`: wybór piętra w windzie (ETAP R43).

use crate::exec::GameResult;
use crate::home::list_menu::display_list_menu_id;
use crate::hw::BIT_CUR_MAP_USED_ELEVATOR;
use crate::mem::Gb;
use crate::ram::{
    W_ELEVATOR_WARP_MAPS, W_ITEM_LIST, W_LIST_POINTER, W_LIST_SCROLL_OFFSET, W_PRINT_ITEM_PRICES,
    W_WHICH_POKEMON,
};

/// `SPECIALLISTMENU` (`wListMenuID`: piętra windy).
const SPECIALLISTMENU: u8 = 4;

/// „Which floor do you want?” i lista pięter z `wItemList`; po wyborze dwa pierwsze warpy mapy prowadzą na wybrane
/// piętro (`wElevatorWarpMaps`) i skrypt mapy uruchomi drżenie windy.
///
/// # Źródło asm
/// `engine/events/elevator.asm` → `DisplayElevatorFloorMenu` (`WhichFloorText`, `SPECIALLISTMENU`,
/// `DisplayListMenuID`, `BIT_CUR_MAP_USED_ELEVATOR`, `.UpdateWarp` dwa razy).
///
/// # Errors
/// Soft reset w tekście i menu.
pub async fn display_elevator_floor_menu(gb: &mut Gb) -> GameResult {
    crate::engine::text_asm::print_far(gb, "_WhichFloorText").await?;
    let [low, high] = W_ITEM_LIST.to_le_bytes();
    gb.w8(W_LIST_POINTER, low);
    gb.w8(W_LIST_POINTER + 1, high);
    let scroll = gb.r8(W_LIST_SCROLL_OFFSET);
    gb.wram.current_menu_item = 0;
    gb.w8(W_LIST_SCROLL_OFFSET, 0);
    gb.w8(W_PRINT_ITEM_PRICES, 0);
    gb.wram.list_menu_id = SPECIALLISTMENU;
    let chosen = display_list_menu_id(gb).await?;
    gb.w8(W_LIST_SCROLL_OFFSET, scroll);
    if !chosen {
        return Ok(());
    }
    gb.wram.current_map_script_flags |= 1 << BIT_CUR_MAP_USED_ELEVATOR;
    let at = W_ELEVATOR_WARP_MAPS.wrapping_add(u16::from(gb.r8(W_WHICH_POKEMON)).wrapping_mul(2));
    let (warp, map) = (gb.r8(at), gb.r8(at.wrapping_add(1)));
    for entry in 0..2 {
        if let Some(slot) = gb.wram.warp_entries.get_mut(entry * 4 + 2..entry * 4 + 4) {
            slot.copy_from_slice(&[warp, map]);
        }
    }
    Ok(())
}
