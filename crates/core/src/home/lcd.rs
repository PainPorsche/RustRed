//! `home/lcd.asm`: `DisableLCD`, `EnableLCD`.

use crate::hw::LCDC_ON;
use crate::mem::Gb;

/// Wyłącza LCD (bit `B_LCDC_ENABLE` w `rLCDC`); kopie do VRAM idą od razu, VBlank nie przychodzi.
///
/// # Źródło asm
/// `home/lcd.asm` → `DisableLCD` (`rIF = 0`, `res B_IE_VBLANK` w `rIE`, czekanie na `rLY = LY_VBLANK + 1`,
/// `and ~LCDC_ON`, przywrócenie `rIE`).
///
/// # Zgodność ze sprzętem
/// Czekanie na linię 145 odbywa się z wyłączonym przerwaniem VBlank, więc nie daje klatki.
///
/// # Uproszczenia
/// `rIF`/`rIE` i czas czekania na linię nie są modelowane.
pub fn disable_lcd(gb: &mut Gb) {
    gb.io.lcdc &= !LCDC_ON;
}

/// Włącza LCD (`set B_LCDC_ENABLE, a`).
///
/// # Źródło asm
/// `home/lcd.asm` → `EnableLCD`.
///
/// # Uproszczenia
/// Brak.
pub fn enable_lcd(gb: &mut Gb) {
    gb.io.lcdc |= LCDC_ON;
}
