//! `engine/events/hidden_events/town_map.asm`: mapa regionu na ścianie domu (ETAP R43).

use crate::exec::GameResult;
use crate::hw::BIT_NO_TEXT_DELAY;
use crate::mem::Gb;

/// Część `text_asm` tekstu `TownMapText` (po „A TOWN MAP.” i `text_promptbutton`): mapa regionu jak z przedmiotu,
/// potem zamknięcie okna tekstu.
///
/// # Źródło asm
/// `engine/events/hidden_events/town_map.asm` → `TownMapText` (`wDoNotWaitForButtonPressAfterDisplayingText = 1`,
/// `BIT_NO_TEXT_DELAY`, `GBPalWhiteOutWithDelay3`, `hWY = 0`, `hAutoBGTransferEnabled = 1`, `LoadFontTilePatterns`,
/// `DisplayTownMap`, `CloseTextDisplay` przed `TextScriptEnd` — `DisplayTextID` zamyka okno drugi raz w
/// `HoldTextDisplayOpen`).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn town_map_text(gb: &mut Gb) -> GameResult {
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 1;
    gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
    crate::home::palettes::gb_pal_white_out_with_delay3(gb).await;
    gb.hram.wy = 0;
    gb.hram.auto_bg_transfer_enabled = 1;
    crate::home::load_font::load_font_tile_patterns(gb).await;
    Box::pin(crate::engine::items::town_map::display_town_map(gb)).await?;
    gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
    crate::home::text_script::close_text_display(gb).await;
    Ok(())
}
