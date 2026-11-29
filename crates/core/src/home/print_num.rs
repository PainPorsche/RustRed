//! `home/print_num.asm`: `PrintNumber` (ETAP R8b).

use crate::home::text::poke;
use crate::mem::Gb;

/// `LEADING_ZEROES` (bit 7 `b`): zera wiodące jako „0”.
pub const LEADING_ZEROES: u8 = 1 << 7;
/// `LEFT_ALIGN` (bit 6 `b`): bez przesuwania przed pierwszą cyfrą.
pub const LEFT_ALIGN: u8 = 1 << 6;

/// Wypisuje liczbę `value` na `digits` cyfrach (2–7) od `hl` z flagami `flags`; zwraca adres za ostatnią cyfrą.
///
/// # Źródło asm
/// `home/print_num.asm` → `PrintNumber` (`.PrintDigit` przez odejmowanie potęg 10, `.tens`, `.PrintLeadingZero`,
/// `.NextDigit`).
///
/// # Zgodność ze sprzętem
/// Pierwsza cyfra to pełny iloraz (przy liczbie dłuższej niż `digits` — znak „0” + iloraz, jak w oryginale); bez
/// `LEADING_ZEROES` zera wiodące zostawiają kafelek bez zmian, przy `LEFT_ALIGN` także bez przesunięcia.
///
/// # Uproszczenia
/// Zmienne robocze HRAM (`hNumToPrint`, `hPowerOf10`, `hPastLeadingZeros`) są lokalne.
pub fn print_number(gb: &mut Gb, hl: u16, value: u32, digits: u8, flags: u8) -> u16 {
    let zero = gb
        .data
        .text
        .encode("0")
        .and_then(|b| b.first().copied())
        .unwrap_or(0xF6);
    let mut at = hl;
    let mut rest = value;
    let mut past = false;
    let next = |at: u16, past: bool| {
        if flags & LEADING_ZEROES == 0 && flags & LEFT_ALIGN != 0 && !past {
            at
        } else {
            at.wrapping_add(1)
        }
    };
    for k in (1..u32::from(digits.clamp(2, 7))).rev() {
        let power = 10_u32.pow(k);
        let q = rest / power;
        rest -= q * power;
        if past || q != 0 {
            poke(gb, at, zero.wrapping_add(u8::try_from(q).unwrap_or(u8::MAX)));
            past = true;
        } else if flags & LEADING_ZEROES != 0 {
            poke(gb, at, zero);
        }
        at = next(at, past);
    }
    poke(gb, at, zero.wrapping_add(u8::try_from(rest).unwrap_or(0)));
    at.wrapping_add(1)
}
