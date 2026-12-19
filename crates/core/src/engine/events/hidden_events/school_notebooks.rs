//! `engine/events/hidden_events/school_notebooks.asm`: zeszyty w szkole w Viridian City i notes o TM-ach
//! (ETAP R44).

use crate::engine::text_asm::print_label;
use crate::exec::GameResult;
use crate::home::text_script::print_predef_text_id;
use crate::home::window::enable_auto_text_box_drawing;
use crate::home::yes_no::yes_no_choice;
use crate::mem::Gb;

/// Ukryty tekst `hidden_text_predef … PrintNotebookText, Tekst`: tekst predef z `wHiddenEventFunctionArgument`
/// bez czekania na przycisk po tekście.
///
/// # Źródło asm
/// `engine/events/hidden_events/school_notebooks.asm` → `PrintNotebookText` (`EnableAutoTextBoxDrawing`,
/// `wDoNotWaitForButtonPressAfterDisplayingText = 1`, `jp PrintPredefTextID`).
///
/// # Errors
/// Soft reset w tekście.
pub async fn print_notebook_text(gb: &mut Gb) -> GameResult {
    enable_auto_text_box_drawing(gb);
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 1;
    let id = gb.wram.options_text_speed_cursor_x; // wHiddenEventFunctionArgument
    print_predef_text_id(gb, id).await
}

/// Zeszyt w szkole: cztery strony, między nimi „Turn the page?” z YES/NO (NO kończy czytanie).
///
/// # Źródło asm
/// `engine/events/hidden_events/school_notebooks.asm` → `ViridianSchoolNotebook` (`text_asm`,
/// `ViridianSchoolNotebookText1–5`, `TurnPageSchoolNotebook`: `TurnPageText`, `YesNoChoice`, `.doneReading`).
///
/// # Errors
/// Soft reset w tekstach i menu.
pub async fn viridian_school_notebook(gb: &mut Gb) -> GameResult {
    for page in [
        "ViridianSchoolNotebookText1",
        "ViridianSchoolNotebookText2",
        "ViridianSchoolNotebookText3",
    ] {
        print_label(gb, page).await?;
        if turn_page_school_notebook(gb).await? {
            return Ok(());
        }
    }
    print_label(gb, "ViridianSchoolNotebookText4").await?;
    print_label(gb, "ViridianSchoolNotebookText5").await
}

/// „Turn the page?” i YES/NO; `true` = NO (`wCurrentMenuItem` ≠ 0).
///
/// # Źródło asm
/// `engine/events/hidden_events/school_notebooks.asm` → `TurnPageSchoolNotebook`.
async fn turn_page_school_notebook(gb: &mut Gb) -> GameResult<bool> {
    print_label(gb, "TurnPageText").await?;
    yes_no_choice(gb).await
}
