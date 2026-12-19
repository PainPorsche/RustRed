//! `engine/events/hidden_events/school_blackboard.asm`: tablica w szkole w Viridian City i tablica o kablu w
//! domu na dachu Celadon Mansion (ETAP R44).

use crate::engine::text_asm::print_label;
use crate::exec::GameResult;
use crate::home::copy2::{load_screen_tiles_from_buffer1, save_screen_tiles_to_buffer1};
use crate::home::text::{Src, coord, place_string, text_box_border};
use crate::home::text_script::print_predef_text_id;
use crate::home::window::{enable_auto_text_box_drawing, handle_menu_input};
use crate::hw::{BIT_NO_TEXT_DELAY, PAD_A, PAD_B, PAD_LEFT, PAD_RIGHT};
use crate::mem::Gb;
use crate::ram::W_MENU_ITEM_OFFSET;

/// Ukryty tekst `hidden_text_predef … PrintBlackboardLinkCableText, Tekst` (jak `PrintNotebookText`).
///
/// # Źródło asm
/// `engine/events/hidden_events/school_blackboard.asm` → `PrintBlackboardLinkCableText` (`EnableAutoTextBoxDrawing`,
/// `wDoNotWaitForButtonPressAfterDisplayingText = 1`, `PrintPredefTextID` z `wHiddenEventFunctionArgument`).
///
/// # Errors
/// Soft reset w tekście.
pub async fn print_blackboard_link_cable_text(gb: &mut Gb) -> GameResult {
    enable_auto_text_box_drawing(gb);
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 1;
    let id = gb.wram.options_text_speed_cursor_x; // wHiddenEventFunctionArgument
    print_predef_text_id(gb, id).await
}

/// Ustawia menu listy: kursor 0, przyciski `keys`, `max` pozycji, lewy górny róg (1, 2).
fn init_menu(gb: &mut Gb, keys: u8, max: u8) {
    gb.w8(W_MENU_ITEM_OFFSET, 0);
    gb.wram.current_menu_item = 0;
    gb.wram.last_menu_item = 0;
    gb.wram.menu_watched_keys = keys;
    gb.wram.max_menu_item = max;
    gb.wram.top_menu_item_y = 2;
    gb.wram.top_menu_item_x = 1;
}

/// Ramka (0, 0) o wnętrzu `height` × `width`, napis `label` w (`x`, 2) bez opóźnienia liter.
async fn menu_box(gb: &mut Gb, height: u8, width: u8, labels: &[(&str, u8)]) -> GameResult {
    gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
    text_box_border(gb, coord(0, 0), height, width);
    for (label, x) in labels {
        if let Some(text) = gb.data.text.index(label) {
            place_string(gb, Src::Text(text, 0), coord(*x, 2)).await?;
        }
    }
    Ok(())
}

/// Tablica o kablu: lista „HOW TO LINK / COLOSSEUM / TRADE CENTER / STOP READING”, A pokazuje opis.
///
/// # Źródło asm
/// `engine/events/hidden_events/school_blackboard.asm` → `LinkCableHelp` (`text_asm`, `SaveScreenTilesToBuffer1`,
/// `LinkCableHelpText1`, `.linkHelpLoop`: `TextBoxBorder` 8 × 13, `HowToLinkText`, `LinkCableHelpText2`,
/// `HandleMenuInput`, `LinkCableInfoTexts`, `.exit`: `LoadScreenTilesFromBuffer1`).
///
/// # Errors
/// Soft reset w tekstach i menu.
pub async fn link_cable_help(gb: &mut Gb) -> GameResult {
    save_screen_tiles_to_buffer1(gb);
    print_label(gb, "LinkCableHelpText1").await?;
    init_menu(gb, PAD_A | PAD_B, 3);
    loop {
        menu_box(gb, 8, 13, &[("HowToLinkText", 2)]).await?;
        print_label(gb, "LinkCableHelpText2").await?;
        let keys = handle_menu_input(gb).await?;
        let item = gb.wram.current_menu_item;
        if keys & PAD_B != 0 || item == 3 {
            break;
        }
        gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
        let text = ["LinkCableInfoText1", "LinkCableInfoText2", "LinkCableInfoText3"]
            .get(usize::from(item))
            .copied()
            .unwrap_or("LinkCableInfoText1");
        print_label(gb, text).await?;
    }
    gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
    load_screen_tiles_from_buffer1(gb);
    Ok(())
}

/// Tablica w szkole: dwie kolumny statusów (SLP / PSN / PAR, BRN / FRZ / QUIT), LEWO/PRAWO zmienia kolumnę, A
/// pokazuje opis statusu.
///
/// # Źródło asm
/// `engine/events/hidden_events/school_blackboard.asm` → `ViridianSchoolBlackboard` (`text_asm`,
/// `ViridianSchoolBlackboardText1`, `.blackboardLoop`: `TextBoxBorder` 6 × 10, `StatusAilmentText1/2`,
/// `ViridianSchoolBlackboardText2`, `HandleMenuInput`, `.didNotPressRight`, `.didNotPressLeftOrRight`
/// z `wMenuItemOffset`, `ViridianBlackboardStatusPointers`, `.exitBlackboard`).
///
/// # Zgodność ze sprzętem
/// Indeks opisu = `wCurrentMenuItem` + `wMenuItemOffset`; pozycja 5 to QUIT.
///
/// # Errors
/// Soft reset w tekstach i menu.
pub async fn viridian_school_blackboard(gb: &mut Gb) -> GameResult {
    save_screen_tiles_to_buffer1(gb);
    print_label(gb, "ViridianSchoolBlackboardText1").await?;
    init_menu(gb, PAD_LEFT | PAD_RIGHT | PAD_A | PAD_B, 2);
    loop {
        menu_box(gb, 6, 10, &[("StatusAilmentText1", 1), ("StatusAilmentText2", 6)]).await?;
        print_label(gb, "ViridianSchoolBlackboardText2").await?;
        let keys = handle_menu_input(gb).await?;
        if keys & PAD_B != 0 {
            break;
        }
        if keys & PAD_RIGHT != 0 {
            gb.wram.max_menu_item = 2;
            gb.wram.top_menu_item_y = 2;
            gb.wram.top_menu_item_x = 6;
            gb.w8(W_MENU_ITEM_OFFSET, 3);
            continue;
        }
        if keys & PAD_LEFT != 0 {
            gb.wram.max_menu_item = 2;
            gb.wram.top_menu_item_y = 2;
            gb.wram.top_menu_item_x = 1;
            gb.w8(W_MENU_ITEM_OFFSET, 0);
            continue;
        }
        let item = gb.wram.current_menu_item.wrapping_add(gb.r8(W_MENU_ITEM_OFFSET));
        if item == 5 {
            break;
        }
        gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
        let text = [
            "ViridianBlackboardSleepText",
            "ViridianBlackboardPoisonText",
            "ViridianBlackboardPrlzText",
            "ViridianBlackboardBurnText",
            "ViridianBlackboardFrozenText",
        ]
        .get(usize::from(item))
        .copied();
        // `ViridianBlackboardStatusPointers` poza tabelą (asm skacze pod adres z dalszych bajtów ROM-u).
        let Some(text) = text else {
            gb.port.log("[tablica] pozycja poza tabelą opisów");
            break;
        };
        print_label(gb, text).await?;
    }
    gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
    load_screen_tiles_from_buffer1(gb);
    Ok(())
}
