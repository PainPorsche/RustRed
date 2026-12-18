//! `engine/overworld/hidden_events.asm`: ukryty obiekt przed graczem (ETAP R5), dziura w podłodze lochu (ETAP R41).

use crate::data::HiddenFunction;
use crate::hw::{SPRITE_FACING_LEFT, SPRITE_FACING_RIGHT, SPRITE_FACING_UP, sprite1};
use crate::mem::Gb;

/// `wWhichDungeonWarp` ($D71E): numer dziury (od 1), na której stoi gracz.
pub const W_WHICH_DUNGEON_WARP: u16 = 0xD71E;
/// `wDungeonWarpDestinationMap` ($D71D).
pub const W_DUNGEON_WARP_DESTINATION_MAP: u16 = 0xD71D;

/// Gracz wszedł na dziurę z tablicy `holes` (Y, X): `wWhichDungeonWarp` = numer dziury, `BIT_ON_DUNGEON_WARP`
/// i `BIT_DUNGEON_WARP` (warp w następnym obrocie pętli mapy); gdy gracz już stoi na dziurze — nic.
///
/// # Źródło asm
/// `engine/overworld/hidden_events.asm` → `IsPlayerOnDungeonWarp`.
pub fn is_player_on_dungeon_warp(gb: &mut Gb, holes: &[(u8, u8)]) {
    gb.w8(W_WHICH_DUNGEON_WARP, 0);
    if gb.wram.status_flags3 & (1 << crate::hw::BIT_ON_DUNGEON_WARP) != 0
        || !crate::home::map_objects::are_player_coords_in_array(gb, holes)
    {
        return;
    }
    let index = gb.r8(crate::home::map_objects::W_COORD_INDEX);
    gb.w8(W_WHICH_DUNGEON_WARP, index);
    gb.wram.status_flags3 |= 1 << crate::hw::BIT_ON_DUNGEON_WARP;
    gb.wram.status_flags6 |= 1 << crate::hw::BIT_DUNGEON_WARP;
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::tests::test_gb;

    #[test]
    fn gracz_na_dziurze_raz() {
        let mut gb = test_gb();
        let holes = [(6, 17), (6, 24)];
        gb.wram.y_coord = 6;
        gb.wram.x_coord = 24;
        is_player_on_dungeon_warp(&mut gb, &holes);
        assert_eq!(gb.r8(W_WHICH_DUNGEON_WARP), 2);
        assert_ne!(gb.wram.status_flags6 & (1 << crate::hw::BIT_DUNGEON_WARP), 0);
        // Już na dziurze (`BIT_ON_DUNGEON_WARP`) — tylko zerowanie numeru.
        is_player_on_dungeon_warp(&mut gb, &holes);
        assert_eq!(gb.r8(W_WHICH_DUNGEON_WARP), 0);
        gb.wram.status_flags3 = 0;
        gb.wram.x_coord = 20;
        is_player_on_dungeon_warp(&mut gb, &holes);
        assert_eq!(gb.r8(W_WHICH_DUNGEON_WARP), 0);
        assert_eq!(gb.r8(crate::home::map_objects::W_COORD_INDEX), 2);
    }
}
