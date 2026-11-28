//! `home/clear_sprites.asm`: `ClearSprites`, `HideSprites`.

use crate::mem::Gb;

/// Y poza ekranem (`SCREEN_HEIGHT_PX + OAM_Y_OFS` = 144 + 16).
pub const HIDDEN_Y: u8 = 160;

/// Zeruje cały `wShadowOAM` (160 bajtów).
///
/// # Źródło asm
/// `home/clear_sprites.asm` → `ClearSprites`.
///
/// # Uproszczenia
/// Brak.
pub fn clear_sprites(gb: &mut Gb) {
    gb.wram.shadow_oam.fill(0);
}

/// Chowa wszystkie 40 sprite'ów: Y = 160 w każdym wpisie `wShadowOAM`.
///
/// # Źródło asm
/// `home/clear_sprites.asm` → `HideSprites`.
///
/// # Zgodność ze sprzętem
/// Zmienia tylko bajty Y, reszta wpisów zostaje.
///
/// # Uproszczenia
/// Brak.
pub fn hide_sprites(gb: &mut Gb) {
    for entry in gb.wram.shadow_oam.as_chunks_mut::<4>().0 {
        entry[0] = HIDDEN_Y;
    }
}
