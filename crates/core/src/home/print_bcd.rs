//! `home/print_bcd.asm`: liczby BCD w tekstach (ETAP R12: pieniądze z Pay Day).

use crate::exec::GameResult;
use crate::home::text::{poke, print_letter_delay};
use crate::mem::Gb;

/// `BIT_MONEY_SIGN`.
const BIT_MONEY_SIGN: u8 = 5;
/// `BIT_LEFT_ALIGN`.
const BIT_LEFT_ALIGN: u8 = 6;
/// `BIT_LEADING_ZEROES`.
const BIT_LEADING_ZEROES: u8 = 7;
/// Znak `'0'` w tablicy znaków pokered.
const DIGIT_0: u8 = 0xF6;
/// Znak `'¥'`.
const YEN: u8 = 0xF0;

/// Wypisuje liczbę BCD spod `de` pod `hl` (`c` = flagi i długość w bajtach) z opóźnieniem liter; zwraca końcowe
/// `hl`.
///
/// # Źródło asm
/// `home/print_bcd.asm` → `PrintBCDNumber` (`.loop`, `.skipRightAlignmentAdjustment`, `.skipCurrencySymbol`),
/// `PrintBCDDigit` (`.nonzeroDigit`, `.outputDigit`, `.zeroDigit`).
///
/// # Zgodność ze sprzętem
/// Bit 7 (`LEADING_ZEROES`) w asm znaczy „pomijaj zera wiodące”; `PrintLetterDelay` po każdej wypisanej cyfrze.
///
/// # Errors
/// Soft reset z `Joypad` w `PrintLetterDelay`.
pub async fn print_bcd_number(gb: &mut Gb, de: u16, hl: u16, c: u8) -> GameResult<u16> {
    let mut b = c;
    let length = c & !(1 << BIT_LEADING_ZEROES | 1 << BIT_LEFT_ALIGN | 1 << BIT_MONEY_SIGN);
    let mut hl = hl;
    if b & (1 << BIT_MONEY_SIGN) != 0 && b & (1 << BIT_LEADING_ZEROES) == 0 {
        poke(gb, hl, YEN);
        hl = hl.wrapping_add(1);
    }
    let mut de = de;
    for _ in 0..length {
        let value = gb.r8(de);
        for digit in [value >> 4, value & 0x0F] {
            hl = print_bcd_digit(gb, &mut b, hl, digit).await?;
        }
        de = de.wrapping_add(1);
    }
    if b & (1 << BIT_LEADING_ZEROES) != 0 {
        if b & (1 << BIT_LEFT_ALIGN) == 0 {
            hl = hl.wrapping_sub(1);
        }
        if b & (1 << BIT_MONEY_SIGN) != 0 {
            poke(gb, hl, YEN);
            hl = hl.wrapping_add(1);
        }
        poke(gb, hl, DIGIT_0);
        print_letter_delay(gb).await?;
        hl = hl.wrapping_add(1);
    }
    Ok(hl)
}

/// `PrintBCDDigit`: cyfra (z symbolem waluty przed pierwszą niezerową) albo pominięte zero wiodące.
async fn print_bcd_digit(gb: &mut Gb, b: &mut u8, hl: u16, digit: u8) -> GameResult<u16> {
    // ETAP R36: VBlank bywa na początku cyfry (wyrocznia `# pc`, HL = miejsce cyfry; w grze bez)
    // albo tuż przed jej wywołaniem (`PrintBCDNumber.loop`).
    crate::home::update_sprites::work_vblank_at_hl(gb, "PrintBCDDigit", hl, false).await;
    crate::home::update_sprites::work_vblank_at_hl(gb, "PrintBCDNumber.loop", hl, false).await;
    let mut hl = hl;
    if digit == 0 && *b & (1 << BIT_LEADING_ZEROES) != 0 {
        if *b & (1 << BIT_LEFT_ALIGN) == 0 {
            hl = hl.wrapping_add(1);
        }
        return Ok(hl);
    }
    if digit != 0 && *b & (1 << BIT_LEADING_ZEROES) != 0 {
        if *b & (1 << BIT_MONEY_SIGN) != 0 {
            poke(gb, hl, YEN);
            hl = hl.wrapping_add(1);
            *b &= !(1 << BIT_MONEY_SIGN);
        }
        *b &= !(1 << BIT_LEADING_ZEROES);
    }
    poke(gb, hl, DIGIT_0.wrapping_add(digit));
    print_letter_delay(gb).await?;
    Ok(hl.wrapping_add(1))
}
