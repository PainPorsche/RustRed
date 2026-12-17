//! `engine/movie/oak_speech/clear_save.asm`: kasowanie zapisu z ekranu tytułowego (ETAP R38).

use crate::engine::menus::save::clear_all_sram_banks;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::copy2::clear_screen;
use crate::home::load_font::{load_font_tile_patterns, load_text_box_tile_patterns};
use crate::home::palettes::run_palette_command;
use crate::home::text::{coord, print_text};
use crate::home::yes_no::{NO_YES_MENU, display_two_option_menu};
use crate::mem::Gb;

/// „Clear all saved data?” z menu NO / YES (UP+SELECT+B na ekranie tytułowym); YES wypełnia cały SRAM `$FF`.
/// W obu przypadkach wywołujący zaczyna od [`crate::home::init::init`].
///
/// # Źródło asm
/// `engine/movie/oak_speech/clear_save.asm` → `DoClearSaveDialogue` (`ClearScreen`, `LoadFontTilePatterns`,
/// `LoadTextBoxTilePatterns`, `NO_YES_MENU` w (14, 7), `jp z, Init`, `ClearAllSRAMBanks`, `jp Init`).
///
/// # Uproszczenia
/// Paleta Super Game Boya (`RunDefaultPaletteCommand`) pominięta. Plik `.sav` zostaje na dysku — zmienia się tylko
/// SRAM gry, a nowy plik powstaje przy następnym zapisie.
///
/// # Errors
/// Soft reset w menu.
pub async fn do_clear_save_dialogue(gb: &mut Gb) -> GameResult {
    clear_screen(gb).await;
    run_palette_command(gb);
    load_font_tile_patterns(gb).await;
    load_text_box_tile_patterns(gb).await;
    let src = far_text(gb, &["_ClearSaveDataText"]);
    print_text(gb, src).await?;
    gb.wram.two_option_menu_id = NO_YES_MENU;
    gb.wram.text_box_id = crate::hw::TWO_OPTION_MENU;
    display_two_option_menu(gb, coord(14, 7), 8, 15).await?;
    if gb.wram.current_menu_item != 0 {
        clear_all_sram_banks(gb).await;
    }
    Ok(())
}
