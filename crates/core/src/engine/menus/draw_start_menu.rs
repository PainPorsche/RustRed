//! `engine/menus/draw_start_menu.asm`: rysowanie menu START.

use crate::exec::GameResult;
use crate::home::text::{Src, coord, place_string, text_box_border};
use crate::hw::{
    BIT_LINK_CONNECTED, BIT_NO_TEXT_DELAY, EVENT_GOT_POKEDEX, PAD_A, PAD_B, PAD_DOWN, PAD_START, PAD_UP,
};
use crate::mem::Gb;

/// Ramka i pozycje menu START (`POKéDEX` tylko z `EVENT_GOT_POKEDEX`, imię gracza, SAVE albo RESET).
///
/// # Źródło asm
/// `engine/menus/draw_start_menu.asm` → `DrawStartMenu`, `PrintStartMenuItem`.
///
/// # Zgodność ze sprzętem
/// Napisy bez opóźnienia (`BIT_NO_TEXT_DELAY` na czas rysowania); `wMaxMenuItem` = 6 albo 7 (liczba pozycji —
/// zawijanie robi `RedisplayStartMenu`); kursor w (11, 2), pozycje co 2 wiersze.
///
/// # Uproszczenia
/// Brak.
///
/// # Errors
/// Soft reset z `Joypad` (w praktyce brak — litery bez opóźnienia).
pub async fn draw_start_menu(gb: &mut Gb) -> GameResult {
    let pokedex = gb.wram.event(EVENT_GOT_POKEDEX);
    text_box_border(gb, coord(10, 0), if pokedex { 0x0E } else { 0x0C }, 0x08);
    gb.wram.menu_watched_keys = PAD_DOWN | PAD_UP | PAD_START | PAD_B | PAD_A;
    gb.wram.top_menu_item_y = 2;
    gb.wram.top_menu_item_x = 0x0B;
    gb.wram.current_menu_item = gb.wram.battle_and_start_saved_menu_item;
    gb.wram.last_menu_item = gb.wram.battle_and_start_saved_menu_item;
    gb.wram.menu_watch_moving_out_of_bounds = 0;
    gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
    let fixed = |gb: &Gb, text: &str| -> Src {
        let bytes = gb.data.text.encode(text).unwrap_or_default();
        Src::Bytes(std::rc::Rc::from(bytes), 0)
    };
    let mut items: Vec<Src> = Vec::new();
    if pokedex {
        items.push(fixed(gb, "POKéDEX@"));
    }
    gb.wram.max_menu_item = if pokedex { 7 } else { 6 };
    items.push(fixed(gb, "POKéMON@"));
    items.push(fixed(gb, "ITEM@"));
    items.push(Src::Ram(0xD158)); // wPlayerName
    items.push(if gb.wram.status_flags4 & (1 << BIT_LINK_CONNECTED) != 0 {
        fixed(gb, "RESET@")
    } else {
        fixed(gb, "SAVE@")
    });
    items.push(fixed(gb, "OPTION@"));
    items.push(fixed(gb, "EXIT@"));
    let mut hl = coord(12, 2);
    for item in items {
        place_string(gb, item, hl).await?;
        hl = hl.wrapping_add(40);
    }
    gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
    Ok(())
}
