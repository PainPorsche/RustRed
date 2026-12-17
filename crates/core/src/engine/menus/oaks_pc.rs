//! `engine/menus/oaks_pc.asm`: PC profesora Oaka — ocena Pokédexu (ETAP R38).

use crate::engine::events::pokedex_rating::display_dex_rating;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::copy2::{load_screen_tiles_from_buffer2_split, save_screen_tiles_to_buffer2};
use crate::home::text::print_text;
use crate::home::yes_no::yes_no_choice;
use crate::mem::Gb;

/// „Accessed PROF. OAK's PC.”, „Want to get your #DEX rated?”, YES — ocena, potem „Closed link to PROF.OAK's PC.”.
///
/// # Źródło asm
/// `engine/menus/oaks_pc.asm` → `OpenOaksPC` (`SaveScreenTilesToBuffer2`, `YesNoChoice`, `predef DisplayDexRating`,
/// `.closePC`, `ClosedOaksPCText` z `text_waitbutton`, `LoadScreenTilesFromBuffer2`).
///
/// # Errors
/// Soft reset w menu i tekstach.
pub async fn open_oaks_pc(gb: &mut Gb) -> GameResult {
    save_screen_tiles_to_buffer2(gb);
    let src = far_text(gb, &["_AccessedOaksPCText"]);
    print_text(gb, src).await?;
    let src = far_text(gb, &["_GetDexRatedText"]);
    print_text(gb, src).await?;
    yes_no_choice(gb).await?;
    if gb.wram.current_menu_item == 0 {
        display_dex_rating(gb).await?;
    }
    let src = far_text(gb, &["_ClosedOaksPCText", "$0D"]);
    print_text(gb, src).await?;
    load_screen_tiles_from_buffer2_split(gb, true).await;
    Ok(())
}
