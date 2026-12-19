//! `engine/events/hidden_events/magazines.asm`: czasopisma na półce (ETAP R43).

use crate::exec::GameResult;
use crate::home::text_script::print_predef_text_id;
use crate::home::window::enable_auto_text_box_drawing;
use crate::mem::Gb;

/// Tekst czasopism.
///
/// # Źródło asm
/// `engine/events/hidden_events/magazines.asm` → `PrintMagazinesText` (`tx_pre MagazinesText` = `call
/// PrintPredefTextID`, potem `ret`).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn print_magazines_text(gb: &mut Gb) -> GameResult {
    enable_auto_text_box_drawing(gb);
    match gb.data.text.predef_id("MagazinesText") {
        Some(id) => print_predef_text_id(gb, id).await,
        None => Ok(()),
    }
}
