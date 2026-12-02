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

/// [`print_number`] z możliwym `VBlank` w środku (ETAP R12): w testach, gdy wyrocznia `# pc` wskazuje
/// `PrintNumber…` z HL w polu liczby (cyfry przed HL już zapisane) i `hWhoseTurn` zgodnym z trace'em (ETAP R13);
/// w grze bez `VBlank`.
pub async fn print_number_oracle(gb: &mut Gb, hl: u16, value: u32, digits: u8, flags: u8) -> u16 {
    let width = u16::from(digits & 0x0F);
    let split = crate::home::update_sprites::oracle(gb).and_then(|(label, at, _)| {
        let name_ok = label == "PrintNumber" || label.starts_with("PrintNumber.");
        (name_ok && at >= hl && at < hl.wrapping_add(width)).then_some(at)
    });
    // ETAP R13: HUD (`DrawHP`) i pasek HP (`UpdateHPBar_PrintHPNumber`) drukują w tym samym miejscu — rozstrzyga
    // `hWhoseTurn` z trace'u w chwili VBlank (rana w siebie: HUD z odwróconą turą).
    let split = split.filter(|_| crate::home::update_sprites::whose_turn_matches(gb));
    let Some(at) = split else {
        return print_number(gb, hl, value, digits, flags);
    };
    let saved: Vec<u8> = (0..width)
        .map(|i| crate::home::text::peek(gb, hl.wrapping_add(i)))
        .collect();
    let end = print_number(gb, hl, value, digits, flags);
    let drawn: Vec<u8> = (0..width)
        .map(|i| crate::home::text::peek(gb, hl.wrapping_add(i)))
        .collect();
    for (i, &byte) in (0..width).zip(&saved) {
        if hl.wrapping_add(i) >= at {
            crate::home::text::poke(gb, hl.wrapping_add(i), byte);
        }
    }
    crate::home::update_sprites::work_vblank(gb, false).await;
    for (i, &byte) in (0..width).zip(&drawn) {
        if hl.wrapping_add(i) >= at {
            crate::home::text::poke(gb, hl.wrapping_add(i), byte);
        }
    }
    end
}
