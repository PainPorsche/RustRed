//! `home/window.asm`: obsługa menu (`HandleMenuInput`, kursory) i włączanie ramek tekstu (ETAP R5).

use crate::exec::GameResult;
use crate::home::joypad2::joypad_low_sensitivity;
use crate::home::palettes::delay3;
use crate::home::text::{coord, handle_down_arrow_blink_timing, peek, poke};
use crate::home::vblank::delay_frame;
use crate::hw::{BIT_DOUBLE_SPACED_MENU, BIT_NO_AUTO_TEXT_BOX, PAD_A, PAD_B, PAD_DOWN, PAD_UP, ch};
use crate::mem::Gb;

/// Obroty pętli `HandleMenuInput_.loop2` na klatkę w walce (ETAP R20, D84): VBlank w walce nie przegląda sprite'ów
/// mapy, a pętla menu jest krótsza niż czekanie na tekst — w emulatorze `hDownArrowBlinkCount1` maleje o 76 na
/// klatkę (lista torby z ▼ w (18, 11)).
const BATTLE_MENU_LOOP_ITERATIONS: u8 = 76;

/// Obroty pętli `HandleMenuInput_.loop2` na klatkę poza walką (ETAP R23): lista torby z menu START na Route 1 —
/// ▼ w (18, 11) znika i wraca co 22–23 klatki (≈ 1530 obrotów), średnio ≈ 68,9 obrotu na klatkę (VBlank z mapą,
/// sprite'ami i muzyką jest dłuższy niż w walce).
const OVERWORLD_MENU_LOOP_ITERATIONS: u8 = 69;

/// Odległość między pozycjami menu w `wTileMap` (2 wiersze, 1 przy `BIT_DOUBLE_SPACED_MENU`).
fn item_stride(gb: &Gb) -> u16 {
    if gb.hram.ui_layout_flags & (1 << BIT_DOUBLE_SPACED_MENU) != 0 {
        20
    } else {
        40
    }
}

/// Stawia ▶ przy `wCurrentMenuItem`, przywracając kafelek przy poprzedniej pozycji.
///
/// # Źródło asm
/// `home/window.asm` → `PlaceMenuCursor` (`.topMenuItemLoop`, `.oldMenuItemLoop`, `.checkForArrow1/2`).
///
/// # Zgodność ze sprzętem
/// `wTopMenuItemY = 0` → wiersz 0; kafelek pod ▶ zapamiętany w `wTileBehindCursor` (o ile nie był już ▶);
/// `wMenuCursorLocation` = adres ▶, `wLastMenuItem = wCurrentMenuItem`.
///
/// # Uproszczenia
/// Brak.
pub fn place_menu_cursor(gb: &mut Gb) {
    let top = coord(0, gb.wram.top_menu_item_y).wrapping_add(u16::from(gb.wram.top_menu_item_x));
    let stride = item_stride(gb);
    let old = top.wrapping_add(stride.wrapping_mul(u16::from(gb.wram.last_menu_item)));
    if peek(gb, old) == ch::ARROW {
        let behind = gb.wram.tile_behind_cursor;
        poke(gb, old, behind);
    }
    let new = top.wrapping_add(stride.wrapping_mul(u16::from(gb.wram.current_menu_item)));
    let tile = peek(gb, new);
    if tile != ch::ARROW {
        gb.wram.tile_behind_cursor = tile;
    }
    poke(gb, new, ch::ARROW);
    gb.wram.menu_cursor_location = new;
    gb.wram.last_menu_item = gb.wram.current_menu_item;
}

/// Zamienia ▶ pod `wMenuCursorLocation` na ▷ (pozycja menu nadrzędnego).
///
/// # Źródło asm
/// `home/window.asm` → `PlaceUnfilledArrowMenuCursor`.
pub fn place_unfilled_arrow_menu_cursor(gb: &mut Gb) {
    let at = gb.wram.menu_cursor_location;
    poke(gb, at, ch::UNFILLED_ARROW);
}

/// Zastępuje kursor spacją.
///
/// # Źródło asm
/// `home/window.asm` → `EraseMenuCursor`.
pub fn erase_menu_cursor(gb: &mut Gb) {
    let at = gb.wram.menu_cursor_location;
    poke(gb, at, ch::SPACE);
}

/// Włącza automatyczne ramki w `DisplayTextID` i czekanie na przycisk po tekście.
///
/// # Źródło asm
/// `home/window.asm` → `EnableAutoTextBoxDrawing`, `AutoTextBoxDrawingCommon`.
pub fn enable_auto_text_box_drawing(gb: &mut Gb) {
    gb.wram.auto_text_box_drawing_control = 0;
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 0;
}

/// Wyłącza automatyczne ramki w `DisplayTextID`.
///
/// # Źródło asm
/// `home/window.asm` → `DisableAutoTextBoxDrawing`.
pub fn disable_auto_text_box_drawing(gb: &mut Gb) {
    gb.wram.auto_text_box_drawing_control = 1 << BIT_NO_AUTO_TEXT_BOX;
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 0;
}

/// Czeka na przycisk w menu i przesuwa kursor; zwraca `hJoy5` (0 = upłynął limit odczytów).
///
/// # Źródło asm
/// `home/window.asm` → `HandleMenuInput`, `HandleMenuInput_` (`.loop1`, `.loop2`, `.keyPressed`,
/// `.checkIfDownPressed`, `.checkOtherKeys`, `.noWrappingAround`, `.giveUpWaiting`).
///
/// # Zgodność ze sprzętem
/// Po każdym ruchu kursora `PlaceMenuCursor` + `Delay3` (3 klatki); zawijanie tylko z `wMenuWrappingEnabled`,
/// zerowanym przy wyjściu; `wCheckFor180DegreeTurn = 0` po wciśnięciu; liczniki migania zapisane i przywrócone.
/// `wMenuJoypadPollCount` jest tylko czytany (asm nie zapisuje zmniejszonej wartości) — limit działa dla 1.
///
/// # Uproszczenia
/// `SFX_PRESS_AB` tylko jako czas ([`crate::home::audio`]). Pętla bez `DelayFrame` jak
/// w [`crate::home::text::wait_for_text_scroll_button_press`]; z animacją ikony — [`handle_menu_input_`].
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn handle_menu_input(gb: &mut Gb) -> GameResult<u8> {
    gb.wram.party_menu_anim_mon_enabled = 0;
    handle_menu_input_(gb).await
}

/// [`handle_menu_input`] bez zerowania `wPartyMenuAnimMonEnabled`: w menu drużyny każdy obrót pętli animuje ikonę
/// wybranego Pokémona (`AnimatePartyMon` z `DelayFrame`), więc przyciski są czytane raz na klatkę.
///
/// # Źródło asm
/// `home/window.asm` → `HandleMenuInput_` (`.loop2`: `farcall AnimatePartyMon` przy `wPartyMenuAnimMonEnabled` ≠ 0).
///
/// # Uproszczenia
/// Jak [`handle_menu_input`].
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn handle_menu_input_(gb: &mut Gb) -> GameResult<u8> {
    let saved = (
        *gb.hram.down_arrow_blink_count1(),
        *gb.hram.down_arrow_blink_count2(),
    );
    *gb.hram.down_arrow_blink_count1() = 0;
    *gb.hram.down_arrow_blink_count2() = 6;
    let restore = |gb: &mut Gb| {
        *gb.hram.down_arrow_blink_count2() = saved.1;
        *gb.hram.down_arrow_blink_count1() = saved.0;
        gb.wram.menu_wrapping_enabled = 0;
    };
    'loop1: loop {
        gb.wram.anim_counter = 0;
        place_menu_cursor(gb);
        delay3(gb).await;
        loop {
            let animate = gb.wram.party_menu_anim_mon_enabled != 0;
            if animate {
                crate::engine::gfx::mon_icons::animate_party_mon(gb).await;
            }
            joypad_low_sensitivity(gb).await?;
            let b = gb.hram.joy5;
            if b == 0 && animate {
                handle_down_arrow_blink_timing(gb, coord(18, 11));
                if gb.wram.menu_joypad_poll_count.wrapping_sub(1) == 0 {
                    restore(gb);
                    return Ok(0);
                }
                continue;
            }
            if b == 0 {
                handle_down_arrow_blink_timing(gb, coord(18, 11));
                if gb.wram.menu_joypad_poll_count.wrapping_sub(1) == 0 {
                    restore(gb);
                    return Ok(0);
                }
                let per_frame = if gb.r8(crate::ram::W_IS_IN_BATTLE) == 0 {
                    OVERWORLD_MENU_LOOP_ITERATIONS
                } else {
                    BATTLE_MENU_LOOP_ITERATIONS
                };
                crate::home::text::blink_loop_rest(gb, coord(18, 11), per_frame);
                joypad_low_sensitivity(gb).await?; // kolejne obroty w tej samej klatce
                delay_frame(gb).await;
                continue;
            }
            // .keyPressed
            gb.wram.check_for_180_degree_turn = 0;
            let mut out_of_bounds = false;
            if b & PAD_UP != 0 {
                if gb.wram.current_menu_item != 0 {
                    gb.wram.current_menu_item -= 1;
                } else if gb.wram.menu_wrapping_enabled != 0 {
                    gb.wram.current_menu_item = gb.wram.max_menu_item;
                } else {
                    out_of_bounds = true;
                }
            } else if b & PAD_DOWN != 0 {
                let next = gb.wram.current_menu_item.wrapping_add(1);
                if gb.wram.max_menu_item >= next {
                    gb.wram.current_menu_item = next;
                } else if gb.wram.menu_wrapping_enabled != 0 {
                    gb.wram.current_menu_item = 0;
                } else {
                    out_of_bounds = true;
                }
            }
            let finish = if out_of_bounds && gb.wram.menu_watch_moving_out_of_bounds != 0 {
                true // .noWrappingAround → .checkIfAButtonOrBButtonPressed
            } else {
                gb.wram.menu_watched_keys & b != 0
            };
            if !finish {
                continue 'loop1;
            }
            if gb.hram.joy5 & (PAD_A | PAD_B) != 0
                && gb.wram.misc_flags & (1 << crate::hw::BIT_NO_MENU_BUTTON_SOUND) == 0
            {
                crate::home::audio::play_sound(gb, crate::home::audio::Sfx::PressAb);
            }
            restore(gb);
            return Ok(gb.hram.joy5);
        }
    }
}
