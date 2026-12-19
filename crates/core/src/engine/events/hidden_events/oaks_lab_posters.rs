//! `engine/events/hidden_events/oaks_lab_posters.asm`: prawy plakat w laboratorium Oaka (ETAP R43; lewy to zwykły
//! tekst predef).

use crate::exec::GameResult;
use crate::home::count_set_bits::count_set_bits;
use crate::home::text_script::print_predef_text_id;
use crate::home::window::enable_auto_text_box_drawing;
use crate::mem::Gb;

/// `wPokedexOwned` ($D2F7, 19 bajtów).
const W_POKEDEX_OWNED: u16 = 0xD2F7;

/// Prawy plakat: przy mniej niż 2 złapanych gatunkach `SaveOptionText`, inaczej `StrengthsAndWeaknessesText`.
///
/// # Źródło asm
/// `engine/events/hidden_events/oaks_lab_posters.asm` → `DisplayOakLabRightPoster` (`CountSetBits` na
/// `wPokedexOwned`, `jp PrintPredefTextID`).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn display_oak_lab_right_poster(gb: &mut Gb) -> GameResult {
    enable_auto_text_box_drawing(gb);
    let label = if count_set_bits(gb, W_POKEDEX_OWNED, 19) < 2 {
        "SaveOptionText"
    } else {
        "StrengthsAndWeaknessesText"
    };
    match gb.data.text.predef_id(label) {
        Some(id) => print_predef_text_id(gb, id).await,
        None => Ok(()),
    }
}
