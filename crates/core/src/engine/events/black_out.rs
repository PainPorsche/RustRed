//! `engine/events/black_out.asm`: `ResetStatusAndHalveMoneyOnBlackout` — stan gracza po porażce (ETAP R10).

use crate::engine::battle::consts::BIT_ESCAPE_WARP;
use crate::engine::events::heal_party::heal_party;
use crate::hw::{BIT_FLY_OR_DUNGEON_WARP, BIT_FLY_WARP};
use crate::mem::Gb;
use crate::ram::W_BATTLE_RESULT;

/// `hMoney` (3 bajty BCD — dzielna, po dzieleniu reszta).
const H_MONEY: u16 = 0xFF9F;
/// `hDivideBCDDivisor` = `hDivideBCDQuotient` (3 bajty BCD).
const H_DIVIDE_BCD_QUOTIENT: u16 = 0xFFA2;
/// `hDivideBCDBuffer` (3 bajty BCD).
const H_DIVIDE_BCD_BUFFER: u16 = 0xFFA5;
/// `PAD_BUTTONS | PAD_CTRL_PAD`.
const PAD_ALL: u8 = 0xFF;

/// Zeruje stan ruchu i walki, dzieli pieniądze przez 2 (BCD), ustawia warp ucieczki, blokuje przyciski i leczy
/// drużynę.
///
/// # Źródło asm
/// `engine/events/black_out.asm` → `ResetStatusAndHalveMoneyOnBlackout` (`HasEnoughMoney` z `hMoney = 0` — nigdy
/// carry, `predef DivideBCDPredef3`, `.lostmoney`, `predef_jump HealParty`); `engine/math/bcd.asm` → `DivideBCD`.
///
/// # Zgodność ze sprzętem
/// Po `DivideBCD` w HRAM zostaje to samo co w oryginale: iloraz w `hDivideBCDQuotient` i `hDivideBCDBuffer`, reszta
/// w `hMoney`.
///
/// # Uproszczenia
/// Kroki pośrednie `DivideBCD` (mnożenie dzielnika przez 10, `SubBCD`) liczone od razu.
pub fn reset_status_and_halve_money_on_blackout(gb: &mut Gb) {
    gb.w8(W_BATTLE_RESULT, 0);
    gb.wram.walk_bike_surf_state = 0;
    gb.w8(crate::ram::W_IS_IN_BATTLE, 0);
    gb.wram.map_pal_offset = 0;
    gb.wram.npc_movement_script_function_num = 0;
    gb.hram.joy_held = 0;
    gb.wram.npc_movement_script_pointer_table_num = 0;
    gb.wram.misc_flags = 0;
    let money = bcd_to_number(gb.wram.player_money);
    let quotient = number_to_bcd(money / 2);
    let remainder = number_to_bcd(money % 2);
    for (i, (q, r)) in (0_u16..).zip(quotient.into_iter().zip(remainder)) {
        gb.w8(H_DIVIDE_BCD_QUOTIENT + i, q);
        gb.w8(H_DIVIDE_BCD_BUFFER + i, q);
        gb.w8(H_MONEY + i, r);
    }
    gb.wram.player_money = quotient;
    gb.wram.status_flags6 |= 1 << BIT_FLY_OR_DUNGEON_WARP;
    gb.wram.status_flags6 &= !(1 << BIT_FLY_WARP);
    gb.wram.status_flags6 |= 1 << BIT_ESCAPE_WARP;
    gb.wram.joy_ignore = PAD_ALL;
    heal_party(gb);
}

/// Liczba z 3 bajtów BCD (cyfry spoza 0–9 liczone jak w arytmetyce: nibble × waga).
fn bcd_to_number(bcd: [u8; 3]) -> u32 {
    bcd.iter().fold(0, |acc, b| {
        acc * 100 + u32::from(b >> 4) * 10 + u32::from(b & 0x0F)
    })
}

/// 3 bajty BCD z liczby (do 999999).
fn number_to_bcd(mut value: u32) -> [u8; 3] {
    let mut out = [0_u8; 3];
    for byte in out.iter_mut().rev() {
        let low = value % 10;
        let high = (value / 10) % 10;
        value /= 100;
        *byte = u8::try_from(high << 4 | low).unwrap_or(0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{bcd_to_number, number_to_bcd};

    #[test]
    fn polowa_pieniedzy_w_bcd() {
        assert_eq!(bcd_to_number([0x00, 0x31, 0x75]), 3175);
        assert_eq!(number_to_bcd(3175 / 2), [0x00, 0x15, 0x87]);
        assert_eq!(number_to_bcd(999_999), [0x99, 0x99, 0x99]);
        assert_eq!(number_to_bcd(0), [0, 0, 0]);
    }
}
