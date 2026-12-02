//! `engine/battle/move_effects/pay_day.asm` — Pay Day (monety po walce).

use crate::engine::battle::effects::{enemy_turn, print_far};
use crate::engine::math::bcd::add_bcd;
use crate::exec::GameResult;
use crate::mem::Gb;
use crate::ram::{
    H_DIVIDEND, H_DIVISOR, H_QUOTIENT, H_REMAINDER, W_BATTLE_MON_LEVEL, W_ENEMY_MON_LEVEL, W_PAY_DAY_MONEY,
    W_TOTAL_PAY_DAY_MONEY,
};

/// Dodaje do `wTotalPayDayMoney` 2 × poziom atakującego (BCD) i pisze „Coins scattered everywhere!”.
///
/// # Źródło asm
/// `engine/battle/move_effects/pay_day.asm` → `PayDayEffect_` (`.payDayEffect`, dwa `Divide` do BCD,
/// `AddBCDPredef`), `CoinsScatteredText`.
///
/// # Zgodność ze sprzętem
/// `wPayDayMoney` to te same bajty co `wNameBuffer` (unia WRAM); rejestry HRAM dzielenia jak po drugim `Divide`.
///
/// # Errors
/// Soft reset w tekście.
pub async fn pay_day_effect(gb: &mut Gb) -> GameResult {
    gb.w8(W_PAY_DAY_MONEY, 0);
    let level = gb.r8(if enemy_turn(gb) {
        W_ENEMY_MON_LEVEL
    } else {
        W_BATTLE_MON_LEVEL
    });
    let value = level.wrapping_add(level);
    let hundreds = value / 100;
    let rest = value % 100;
    gb.w8(W_PAY_DAY_MONEY + 1, hundreds);
    let (tens, ones) = (rest / 10, rest % 10);
    // Stan HRAM po drugim `Divide` (dzielna 4 bajty, dzielnik 10).
    gb.fill_mem(H_DIVIDEND, 3, 0);
    gb.w8(H_DIVIDEND + 3, rest);
    gb.w8(H_DIVISOR, 10);
    gb.fill_mem(H_QUOTIENT, 3, 0);
    gb.w8(H_QUOTIENT + 3, tens);
    gb.w8(H_REMAINDER, ones);
    gb.w8(W_PAY_DAY_MONEY + 2, tens << 4 | ones);
    add_bcd(gb, W_TOTAL_PAY_DAY_MONEY + 2, W_PAY_DAY_MONEY + 2, 3);
    print_far(gb, &["_CoinsScatteredText"]).await
}
