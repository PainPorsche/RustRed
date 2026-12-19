//! `home/yes_no.asm` i `engine/menus/text_box.asm`: menu YES/NO (`YesNoChoice`, `DisplayTwoOptionMenu`, ETAP R8b).

use std::rc::Rc;

use crate::exec::GameResult;
use crate::home::copy2::{load_screen_tiles_from_buffer1, save_screen_tiles_to_buffer1};
use crate::home::delay::delay_frames;
use crate::home::text::{Src, coord, peek, place_string, poke, text_box_border};
use crate::home::update_sprites::{take_vblank_before_next_call, update_sprites_split};
use crate::home::window::handle_menu_input;
use crate::hw::{BIT_NO_TEXT_DELAY, PAD_A, PAD_B};
use crate::mem::Gb;

/// `CHOSE_FIRST_ITEM` (`wMenuExitMethod`).
const CHOSE_FIRST_ITEM: u8 = 1;
/// `CHOSE_SECOND_ITEM`.
const CHOSE_SECOND_ITEM: u8 = 2;
/// `HEAL_CANCEL_MENU` (`wTwoOptionMenuID`).
const HEAL_CANCEL_MENU: u8 = 6;
/// `NO_YES_MENU` (`wTwoOptionMenuID`; kasowanie zapisu, ETAP R38).
pub const NO_YES_MENU: u8 = 7;
/// `BIT_SECOND_MENU_OPTION_DEFAULT` w `wTwoOptionMenuID`.
pub const BIT_SECOND_MENU_OPTION_DEFAULT: u8 = 7;

/// `TwoOptionMenuStrings` (`data/yes_no_menu_strings.asm`): szerokość, wysokość, pusty wiersz przed pierwszą opcją,
/// napisy — w kolejności stałych `*_MENU` (`YES_NO_MENU` … `NO_YES_MENU`).
const TWO_OPTION_MENU_STRINGS: [(u8, u8, bool, &str); 8] = [
    (4, 3, false, "YES<NEXT>NO@"),
    (6, 3, false, "NORTH<NEXT>WEST@"),
    (6, 3, false, "SOUTH<NEXT>EAST@"),
    (6, 3, false, "YES<NEXT>NO@"),
    (6, 3, false, "NORTH<NEXT>EAST@"),
    (7, 3, false, "TRADE<NEXT>CANCEL@"),
    (7, 4, true, "HEAL<NEXT>CANCEL@"),
    (4, 3, false, "NO<NEXT>YES@"),
];

/// Menu YES/NO w (14, 7) z kursorem w (15, 8); zwraca `true` (carry) dla NO.
///
/// # Źródło asm
/// `home/yes_no.asm` → `YesNoChoice` (`SaveScreenTilesToBuffer1`, `InitYesNoTextBoxParameters`: `YES_NO_MENU`,
/// `hlcoord 14, 7`, `lb bc, 8, 15`; `DisplayYesNoChoice`: `TWO_OPTION_MENU` → `DisplayTextBoxID`,
/// `LoadScreenTilesFromBuffer1`).
///
/// # Uproszczenia
/// Brak.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn yes_no_choice(gb: &mut Gb) -> GameResult<bool> {
    save_screen_tiles_to_buffer1(gb);
    gb.wram.two_option_menu_id = 0; // YES_NO_MENU
    display_yes_no_choice(gb, coord(14, 7), 8, 15).await
}

/// Menu HEAL / CANCEL siostry w (11, 6) z kursorem w (12, 8) (ETAP R37); zwraca `true` (carry) dla CANCEL.
///
/// # Źródło asm
/// `home/yes_no.asm` → `YesNoChoicePokeCenter` (`HEAL_CANCEL_MENU`, `hlcoord 11, 6`, `lb bc, 8, 12`).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn yes_no_choice_poke_center(gb: &mut Gb) -> GameResult<bool> {
    crate::home::copy2::save_screen_tiles_to_buffer1_split(gb).await;
    gb.wram.two_option_menu_id = HEAL_CANCEL_MENU;
    display_yes_no_choice(gb, coord(11, 6), 8, 12).await
}

/// `home/yes_no.asm` → `DisplayYesNoChoice` (`TWO_OPTION_MENU`, `DisplayTextBoxID`, `LoadScreenTilesFromBuffer1`).
async fn display_yes_no_choice(gb: &mut Gb, hl: u16, b: u8, c: u8) -> GameResult<bool> {
    gb.wram.text_box_id = 0x14; // TWO_OPTION_MENU
    let second = display_two_option_menu(gb, hl, b, c).await?;
    // ETAP R37: VBlank dopiero w ramce następnego tekstu (siostra) obsługuje `text_box_border_oracle`, a w sumach
    // kontrolnych pudełek (CHANGE BOX, ETAP R38) — zegar pracy w `engine::menus::save`, w przesuwaniu Pokémonów
    // (RELEASE) — `copy_data_until`.
    let later = crate::home::update_sprites::oracle(gb).is_some_and(|(label, ..)| {
        ["TextBoxBorder", "CalcCheckSum", "CopyDataUntil"]
            .iter()
            .any(|name| label.starts_with(name))
    });
    if !later && take_vblank_before_next_call(gb) {
        // VBlank tuż po kopii 360 bajtów, przed `ld a, 1` / `ldh [hAutoBGTransferEnabled], a` (D57).
        gb.hram.auto_bg_transfer_enabled = 0;
        load_screen_tiles_from_buffer1(gb);
        gb.hram.auto_bg_transfer_enabled = 0;
        crate::home::vblank::vblank_interrupt(gb).await;
        gb.hram.auto_bg_transfer_enabled = 1;
    } else {
        load_screen_tiles_from_buffer1(gb);
    }
    Ok(second)
}

/// Menu dwóch opcji: ramka, napisy, `HandleMenuInput`, 15 klatek, przywrócenie kafelków; `true` dla drugiej opcji.
///
/// # Źródło asm
/// `engine/menus/text_box.asm` → `DisplayTwoOptionMenu` (`BIT_NO_TEXT_DELAY`, `wMenuWatchedKeys = A | B`,
/// `wMaxMenuItem = 1`, `wTopMenuItemY/X = b/c`, `TwoOptionMenu_SaveScreenTiles` 5 × 6 do `wBuffer`,
/// `TwoOptionMenuStrings`, `TextBoxBorder`, `UpdateSprites`, `PlaceString`, B = druga opcja, `DelayFrames 15`,
/// `TwoOptionMenu_RestoreScreenTiles` z `UpdateSprites`).
///
/// Wszystkie rodzaje z `TwoOptionMenuStrings` (ETAP R43; `HEAL_CANCEL_MENU` — R37, `NO_YES_MENU` z B, które nie
/// działa — R38). Jak w asm zapamiętane i przywracane jest tylko 5 × 6 kafelków od `hl` — prawa i dolna krawędź
/// szerszych menu zostaje na ekranie.
///
/// # Uproszczenia
/// `TRADE_CANCEL_MENU` rysuje zwykłą ramkę zamiast `CableClub_TextBoxBorder` (klub kablowy bez kabla — poza
/// zakresem); identyfikator spoza tabeli działa jak `YES_NO_MENU`; dźwięk pominięty.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn display_two_option_menu(gb: &mut Gb, hl: u16, b: u8, c: u8) -> GameResult<bool> {
    gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
    gb.wram.out_of_battle_blackout = 0; // wChosenMenuItem
    gb.wram.menu_exit_method = 0;
    gb.wram.menu_watched_keys = PAD_A | PAD_B;
    gb.wram.max_menu_item = 1;
    gb.wram.top_menu_item_y = b;
    gb.wram.top_menu_item_x = c;
    gb.wram.last_menu_item = 0;
    gb.wram.menu_watch_moving_out_of_bounds = 0;
    let second_default = gb.wram.two_option_menu_id & (1 << BIT_SECOND_MENU_OPTION_DEFAULT) != 0;
    gb.wram.two_option_menu_id &= !(1 << BIT_SECOND_MENU_OPTION_DEFAULT);
    gb.wram.current_menu_item = u8::from(second_default);
    let saved = save_tiles(gb, hl);
    let no_yes = gb.wram.two_option_menu_id == NO_YES_MENU;
    let (width, height, blank_line, strings) = TWO_OPTION_MENU_STRINGS
        .get(usize::from(gb.wram.two_option_menu_id))
        .copied()
        .unwrap_or(TWO_OPTION_MENU_STRINGS[0]);
    let first_row = if blank_line { 2 } else { 1 };
    text_box_border(gb, hl, height, width);
    update_sprites_split(gb).await;
    let text = Src::Bytes(Rc::from(gb.data.text.encode(strings).unwrap_or_default()), 0);
    place_string(gb, text, hl.wrapping_add(first_row * 20 + 2)).await?;
    gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
    gb.wram.two_option_menu_id = 0;
    let keys = if no_yes {
        // `.noYesMenuInputLoop`: B nie działa, dźwięk przycisku dopiero po wyborze.
        let saved = gb.wram.misc_flags;
        gb.wram.misc_flags |= 1 << crate::hw::BIT_NO_MENU_BUTTON_SOUND;
        let keys = loop {
            let keys = handle_menu_input(gb).await?;
            if keys & PAD_B == 0 {
                break keys;
            }
        };
        gb.wram.misc_flags = saved;
        crate::home::audio::play_sound(gb, crate::home::audio::Sfx::PressAb);
        keys
    } else {
        handle_menu_input(gb).await?
    };
    let second = keys & PAD_B != 0 || {
        gb.wram.out_of_battle_blackout = gb.wram.current_menu_item;
        gb.wram.current_menu_item != 0
    };
    if second {
        gb.wram.current_menu_item = 1;
        gb.wram.out_of_battle_blackout = 1;
        gb.wram.menu_exit_method = CHOSE_SECOND_ITEM;
    } else {
        gb.wram.menu_exit_method = CHOSE_FIRST_ITEM;
    }
    delay_frames(gb, 15).await;
    restore_tiles(gb, hl, &saved);
    update_sprites_split(gb).await;
    Ok(second)
}

/// `TwoOptionMenu_SaveScreenTiles`: 5 wierszy po 6 kafelków od `hl` do `wBuffer`.
fn save_tiles(gb: &mut Gb, hl: u16) -> [u8; 30] {
    let mut out = [0; 30];
    let buffer = Gb::address_of("wBuffer").unwrap_or(0xCEE9);
    for (i, slot) in out.iter_mut().enumerate() {
        let (row, column) = (i / 6, i % 6);
        let offset = u16::try_from(row * 20 + column).unwrap_or(0);
        *slot = peek(gb, hl.wrapping_add(offset));
        gb.write_address(buffer.wrapping_add(u16::try_from(i).unwrap_or(0)), *slot);
    }
    out
}

/// `TwoOptionMenu_RestoreScreenTiles` (bez `UpdateSprites`).
fn restore_tiles(gb: &mut Gb, hl: u16, saved: &[u8; 30]) {
    for (i, tile) in saved.iter().enumerate() {
        let (row, column) = (i / 6, i % 6);
        let offset = u16::try_from(row * 20 + column).unwrap_or(0);
        poke(gb, hl.wrapping_add(offset), *tile);
    }
}
