//! `engine/gfx/hp_bar.asm` i `home/pokemon.asm`: długość i rysowanie paska HP (ETAP R9a).

use crate::home::text::poke;
use crate::mem::Gb;
use crate::ram::W_HP_BAR_TYPE;

/// Liczba pikseli paska HP (48 = pełny) dla HP `bc` przy maksimum `de`, najmniej 1.
///
/// # Źródło asm
/// `engine/gfx/hp_bar.asm` → `GetHPBarLength` (`bc × 48 / de`; przy `de` > 255 obie wartości dzielone przez 4,
/// wynik — młodszy bajt ilorazu).
///
/// # Uproszczenia
/// Zmienne robocze `hMultiplicand`, `hDivisor` nie są zapisywane.
#[must_use]
pub fn get_hp_bar_length(bc: u16, de: u16) -> u8 {
    let mut product = u32::from(bc) * 48;
    let mut divisor = de;
    if de > 0xFF {
        divisor = de >> 2;
        product = (product & 0xFFFF) >> 2;
    }
    let divisor = u32::from(divisor & 0xFF);
    let e = product.checked_div(divisor).unwrap_or(0) & 0xFF;
    if e == 0 { 1 } else { u8::try_from(e).unwrap_or(1) }
}

/// Rysuje pasek HP: „HP:”, `d` kafelków paska wypełnionych do `e` pikseli (przy `e` = 0 i `c` ≠ 0 — 1 piksel)
/// i prawy koniec zależny od `wHPBarType`.
///
/// # Źródło asm
/// `home/pokemon.asm` → `DrawHPBar` (`.draw`, `.ok`, `.fill`, `.partial`).
///
/// # Uproszczenia
/// Brak.
pub fn draw_hp_bar(gb: &mut Gb, hl: u16, d: u8, e: u8, c: u8) {
    poke(gb, hl, 0x71); // „HP:”
    poke(gb, hl.wrapping_add(1), 0x62);
    let start = hl.wrapping_add(2);
    let mut at = start;
    for _ in 0..d {
        poke(gb, at, 0x63);
        at = at.wrapping_add(1);
    }
    let right = if gb.r8(W_HP_BAR_TYPE) == 1 { 0x6D } else { 0x6C };
    poke(gb, at, right);
    let mut e = e;
    if e == 0 {
        if c == 0 {
            return;
        }
        e = 1;
    }
    let mut at = start;
    loop {
        if e < 8 {
            poke(gb, at, 0x63_u8.wrapping_add(e));
            return;
        }
        e -= 8;
        poke(gb, at, 0x6B);
        at = at.wrapping_add(1);
        if e == 0 {
            return;
        }
    }
}

/// Kolor paska HP dla długości `e`: 0 = zielony (≥ 27), 1 = żółty (≥ 10), 2 = czerwony.
///
/// # Źródło asm
/// `home/palettes.asm` → `GetHealthBarColor`.
#[must_use]
pub const fn get_health_bar_color(e: u8) -> u8 {
    if e >= 27 {
        0
    } else if e >= 10 {
        1
    } else {
        2
    }
}
