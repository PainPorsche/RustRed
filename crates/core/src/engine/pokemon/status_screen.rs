//! `engine/pokemon/status_screen.asm`: pasek HP w menu drużyny (ETAP R19).

use crate::engine::gfx::hp_bar::{draw_hp_bar, get_hp_bar_length};
use crate::home::print_num::print_number;
use crate::home::text::poke;
use crate::mem::Gb;
use crate::ram::{W_HP_BAR_TYPE, W_LOADED_MON_HP, W_LOADED_MON_MAX_HP};

/// Pasek HP `wLoadedMon` w menu drużyny (`wHPBarType` = 2) z liczbami „HP/maks.” na prawo od paska; zwraca długość
/// paska w pikselach (`e`).
///
/// # Źródło asm
/// `engine/pokemon/status_screen.asm` → `DrawHP2`, `DrawHP_` (`.nonzeroHP`, `.drawHPBarAndPrintFraction`,
/// `BIT_PARTY_MENU_HP_BAR` w `hUILayoutFlags` → `.printFraction` 9 kafelków w prawo); `engine/gfx/hp_bar.asm` →
/// `HPBarLength`.
///
/// # Zgodność ze sprzętem
/// VBlank w dzieleniu długości paska: w grze przy `vblank`, w testach z wyroczni `# pc` w `_Divide` przy
/// `wWhichPokemon` z trace'u.
///
/// # Uproszczenia
/// Bit `BIT_PARTY_MENU_HP_BAR` ustawiany i zerowany przez wywołującego w asm — tu położenie liczb wynika z samej
/// procedury (zmienne robocze `Multiply`/`Divide` w HRAM nie są zapisywane).
pub async fn draw_hp2(gb: &mut Gb, hl: u16, vblank: bool) -> u8 {
    gb.w8(W_HP_BAR_TYPE, 2);
    let hp = gb.r16be(W_LOADED_MON_HP);
    let max = gb.r16be(W_LOADED_MON_MAX_HP);
    let (e, c) = if hp == 0 {
        (0, 0)
    } else {
        // W testach VBlank tylko przy wyroczni `_Divide` i `wWhichPokemon` z trace'u (dwa wpisy w jednej klatce).
        let which = crate::home::update_sprites::expected_column(gb, "wWhichPokemon")
            .is_none_or(|want| want == u32::from(gb.wram.which_pokemon));
        if which && (vblank || gb.vblank_labels.is_some()) {
            // ETAP R20: także na wejściu `Divide` (menu drużyny rysowane po mikstrze; wyrocznia `# pc`).
            crate::home::update_sprites::work_vblank_at(gb, "Divide", false).await;
            crate::home::update_sprites::work_vblank_at(gb, "_Divide", true).await;
        }
        (get_hp_bar_length(hp, max), 6)
    };
    draw_hp_bar(gb, hl, 6, e, c);
    let after = print_number(gb, hl.wrapping_add(9), u32::from(hp), 3, 0);
    let slash = gb
        .data
        .text
        .encode("/")
        .and_then(|b| b.first().copied())
        .unwrap_or(0xF3);
    poke(gb, after, slash);
    print_number(gb, after.wrapping_add(1), u32::from(max), 3, 0);
    e
}
