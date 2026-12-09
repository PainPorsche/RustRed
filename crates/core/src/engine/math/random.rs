//! `engine/math/random.asm`: `Random_`.

use crate::mem::Gb;

/// Cykle między pierwszym a drugim odczytem `rDIV` w `Random_`:
/// `ld b, a` (4) + `ldh a, [hRandomAdd]` (12) + `adc b` (4) + `ldh [hRandomAdd], a` (12) + `ldh a, [rDIV]` (12).
const SECOND_DIV_READ_DELAY: u64 = 44;
/// Przybliżone cykle jednego obrotu pętli losowania do skutku (`call BattleRandom`, `Random_`, `rrca`, `cp`, `jr`).
const RANDOM_LOOP_CYCLES: u64 = 120;

/// Losuje 16 bitów: `hRandomAdd += rDIV + carry`, `hRandomSub -= rDIV + carry`.
///
/// # Źródło asm
/// `engine/math/random.asm` → `Random_` (`ldh a, [rDIV]` / `adc b` / … / `sbc b`).
///
/// # Zgodność ze sprzętem
/// Arytmetyka 1:1: `adc` dodaje flagę przeniesienia `carry_in` sprzed wywołania, a `sbc` odejmuje przeniesienie
/// z tego `adc`. Obie operacje przekręcają się modulo 256 (zamierzone, `wrapping_*`). Drugi odczyt `rDIV` jest
/// 44 cykle po pierwszym (stała `SECOND_DIV_READ_DELAY`); każde kolejne wywołanie w tej samej klatce czyta `rDIV`
/// o 120 cykli później (`RANDOM_LOOP_CYCLES`).
///
/// # Uproszczenia
/// Wartość `rDIV` pochodzi z modelu [`crate::mem::DivModel`], nie z prawdziwego licznika cykli — patrz decyzja D11.
/// Każde miejsce wywołania musi podać właściwą flagę `carry_in` (to stan flagi C w kodzie wywołującym).
pub fn random_(gb: &mut Gb, carry_in: bool) -> bool {
    // ETAP R25: kolejne wywołanie w tej samej klatce — `rDIV` o tyle cykli dalej (bez tego pętla `RandomizeDamage`
    // przy stałym `rDIV` potrafiła kręcić się bez końca).
    let calls = if gb.random_calls.0 == gb.frame {
        gb.random_calls.1
    } else {
        0
    };
    gb.random_calls = (gb.frame, calls.wrapping_add(1));
    let later = calls.wrapping_mul(RANDOM_LOOP_CYCLES);
    let div1 = gb.div.read(gb.frame, later);
    let sum = u16::from(gb.hram.random_add) + u16::from(div1) + u16::from(carry_in);
    gb.hram.random_add = (sum & 0xFF) as u8;
    let carry = sum > 0xFF;
    let div2 = gb.div.read(gb.frame, later.wrapping_add(SECOND_DIV_READ_DELAY));
    let before = gb.hram.random_sub;
    gb.hram.random_sub = before.wrapping_sub(div2).wrapping_sub(u8::from(carry));
    // Flaga C po `sbc b` (pożyczka) — wejście `carry_in` następnego `Random` wywołanego zaraz po tym.
    u16::from(before) < u16::from(div2) + u16::from(carry)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::tests::test_gb;

    #[test]
    fn adc_i_sbc_z_przeniesieniem() {
        let mut gb = test_gb();
        let div1 = gb.div.read(gb.frame, 0);
        let div2 = gb.div.read(gb.frame, SECOND_DIV_READ_DELAY);
        gb.hram.random_add = 0xFF;
        gb.hram.random_sub = 0x00;
        random_(&mut gb, true);
        let expected_add = 0xFF_u8.wrapping_add(div1).wrapping_add(1);
        assert_eq!(gb.hram.random_add, expected_add);
        // 0xFF + div1 + 1 > 0xFF zawsze → przeniesienie 1 do sbc.
        assert_eq!(gb.hram.random_sub, 0_u8.wrapping_sub(div2).wrapping_sub(1));
    }

    #[test]
    fn bez_przeniesienia() {
        let mut gb = test_gb();
        gb.div.offset = 0;
        gb.hram.random_add = 0;
        gb.hram.random_sub = 0x80;
        let div1 = gb.div.read(0, 0);
        let div2 = gb.div.read(0, SECOND_DIV_READ_DELAY);
        random_(&mut gb, false);
        assert_eq!(gb.hram.random_add, div1);
        assert_eq!(gb.hram.random_sub, 0x80_u8.wrapping_sub(div2));
    }
}
