//! `scripts/Museum1F.asm`: parter muzeum w Pewter City (ETAP R44 — oprawa skryptu dla skamielin; kasa biletów
//! w kroku fabuły).

use crate::hw::BIT_NO_AUTO_TEXT_BOX;
use crate::mem::Gb;
use crate::ram::W_MUSEUM_1F_CUR_SCRIPT;

/// Skrypt mapy: bez automatycznych ramek tekstu, czekanie na przycisk po tekście, krok `wMuseum1FCurScript`.
///
/// # Źródło asm
/// `scripts/Museum1F.asm` → `Museum1F_Script` (`wAutoTextBoxDrawingControl = 1 << BIT_NO_AUTO_TEXT_BOX`,
/// `wDoNotWaitForButtonPressAfterDisplayingText = 0`, `CallFunctionInTable`), `Museum1FDefaultScript` (gracz w
/// (9, 4) albo (10, 4) → `TEXT_MUSEUM1F_SCIENTIST1`), `Museum1FNoopScript`.
///
/// # Uproszczenia
/// Kasa biletów (`Museum1FScientist1Text`) — krok fabuły; do tego czasu na polu kasy tylko komunikat w konsoli
/// (bez `DisplayTextID`, by nieprzeniesiony tekst nie otwierał się w każdej klatce).
pub fn museum_1f_script(gb: &mut Gb) {
    gb.wram.auto_text_box_drawing_control = 1 << BIT_NO_AUTO_TEXT_BOX;
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 0;
    if gb.r8(W_MUSEUM_1F_CUR_SCRIPT) != 0 {
        return;
    }
    if gb.wram.y_coord == 4 && matches!(gb.wram.x_coord, 9 | 10) {
        gb.port.log("[skrypt] Museum1F: kasa biletów — krok fabuły");
    }
}
