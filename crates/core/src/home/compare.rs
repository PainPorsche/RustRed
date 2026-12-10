//! `home/compare.asm`: porównanie liczb big endian (`StringCmp`, ETAP R27 — pieniądze w sklepie).

use crate::mem::Gb;

/// Porównuje `c` bajtów pod `de` i `hl` (od najstarszego); `true` = carry (pierwszy różny bajt pod `de` mniejszy).
///
/// # Źródło asm
/// `home/compare.asm` → `StringCmp`.
#[must_use]
pub fn string_cmp(gb: &Gb, de: u16, hl: u16, c: u8) -> bool {
    for i in 0..u16::from(c) {
        let (a, b) = (gb.r8(de.wrapping_add(i)), gb.r8(hl.wrapping_add(i)));
        if a != b {
            return a < b;
        }
    }
    false
}
