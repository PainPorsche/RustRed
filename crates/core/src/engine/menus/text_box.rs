//! `engine/menus/text_box.asm`: `DisplayTextBoxID_` dla ramek z tabel (ETAP R9a).

use crate::exec::GameResult;
use crate::home::text::{Src, coord, place_string, text_box_border};
use crate::hw::BIT_NO_TEXT_DELAY;
use crate::mem::Gb;

/// Rysuje ramkę `wTextBoxID` z `TextBoxCoordTable` albo ramkę z napisem z `TextBoxTextAndCoordTable`.
///
/// # Źródło asm
/// `home/textbox.asm` → `DisplayTextBoxID`; `engine/menus/text_box.asm` → `DisplayTextBoxID_` (`.coordTableMatch`,
/// `.textAndCoordTableMatch`: `PlaceString` z `BIT_NO_TEXT_DELAY`, potem `UpdateSprites`), `GetTextBoxIDCoords`.
///
/// # Uproszczenia
/// `TWO_OPTION_MENU` i `TextBoxFunctionTable` (sklep, pieniądze, menu ruchów pola) są w osobnych procedurach portu;
/// tu nieobsługiwane id nic nie rysuje (jak brak dopasowania w asm).
///
/// # Errors
/// Soft reset z `PlaceString`.
pub async fn display_text_box_id(gb: &mut Gb) -> GameResult {
    let id = gb.wram.text_box_id;
    let Some(text_box) = gb.data.text.text_boxes.iter().find(|b| b.id == id).cloned() else {
        return Ok(());
    };
    let [x1, y1, x2, y2] = text_box.corners;
    let width = x2.wrapping_sub(x1).wrapping_sub(1);
    let height = y2.wrapping_sub(y1).wrapping_sub(1);
    text_box_border(gb, coord(x1, y1), height, width);
    if let Some((text, x, y)) = text_box.text {
        let saved = gb.wram.status_flags5;
        gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
        place_string(gb, Src::Text(text, 0), coord(x, y)).await?;
        gb.wram.status_flags5 = saved;
        crate::home::update_sprites::update_sprites(gb);
    }
    Ok(())
}
