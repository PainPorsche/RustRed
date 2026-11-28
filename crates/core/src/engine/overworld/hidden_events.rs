//! `engine/overworld/hidden_events.asm`: ukryty obiekt przed graczem (ETAP R5).

use crate::data::HiddenFunction;
use crate::hw::{SPRITE_FACING_LEFT, SPRITE_FACING_RIGHT, SPRITE_FACING_UP, sprite1};
use crate::mem::Gb;

/// Szuka ukrytego obiektu przed graczem; zwraca jego procedurę (`hDidntFindAnyHiddenEvent = 0`) albo `None` ($FF).
///
/// # Źródło asm
/// `engine/overworld/hidden_events.asm` → `CheckForHiddenEvent` (`.hiddenMapLoop`, `.hiddenEventLoop`,
/// `.foundMatchingEvent`, `.noMatch`).
///
/// # Zgodność ze sprzętem
/// Zeruje `hItemAlreadyFound`, `hSavedMapTextPtr`, `hDidntFindAnyHiddenEvent` i argument; zapisuje
/// `wHiddenEventY/X`, `wHiddenEventIndex`, `wHiddenEventFunctionArgument`.
///
/// # Uproszczenia
/// Brak (bank procedury z `pokered.sym`; bez pliku symboli 0).
pub fn check_for_hidden_event(gb: &mut Gb) -> Option<HiddenFunction> {
    gb.hram.item_already_found = 0;
    gb.hram.saved_map_text_ptr = 0;
    gb.hram.didnt_find_any_hidden_event = 0;
    let events = gb
        .data
        .map(gb.wram.cur_map)
        .map_or_else(Vec::new, |m| m.hidden_events.clone());
    if gb.data.map(gb.wram.cur_map).is_some_and(|_| !events.is_empty()) {
        gb.wram.options_text_speed_cursor_x = 0; // wHiddenEventFunctionArgument (3 bajty zerowane)
        gb.wram.options_battle_anim_cursor_x = 0;
        gb.wram.options_battle_style_cursor_x = 0;
    }
    for event in events {
        gb.wram.options_cancel_cursor_x = event.y; // wHiddenEventY
        gb.wram.hidden_event_x = event.x;
        if coords_in_front_of_player_match(gb, event.y, event.x) {
            gb.wram.options_text_speed_cursor_x = event.argument; // wHiddenEventFunctionArgument
            gb.wram.options_battle_anim_cursor_x = event.bank; // wHiddenEventFunctionRomBank
            return Some(event.function);
        }
        gb.wram.options_battle_style_cursor_x = gb.wram.options_battle_style_cursor_x.wrapping_add(1); // wHiddenEventIndex
    }
    gb.hram.didnt_find_any_hidden_event = 0xFF;
    None
}

/// Czy pole przed graczem (według kierunku sprite'a) to (`y`, `x`); wynik też w `hCoordsInFrontOfPlayerMatch`.
///
/// # Źródło asm
/// `engine/overworld/hidden_events.asm` → `CheckIfCoordsInFrontOfPlayerMatch`.
pub fn coords_in_front_of_player_match(gb: &mut Gb, y: u8, x: u8) -> bool {
    let (py, px) = (gb.wram.y_coord, gb.wram.x_coord);
    let matched = match gb.wram.spr1(sprite1::FACING_DIRECTION) {
        SPRITE_FACING_UP => py.wrapping_sub(1) == y && px == x,
        SPRITE_FACING_LEFT => px.wrapping_sub(1) == x && py == y,
        SPRITE_FACING_RIGHT => px.wrapping_add(1) == x && py == y,
        _ => py.wrapping_add(1) == y && px == x,
    };
    gb.hram.coords_in_front_of_player_match = if matched { 0 } else { 0xFF };
    matched
}
