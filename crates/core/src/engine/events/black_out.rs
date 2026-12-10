//! `engine/events/black_out.asm`: `ResetStatusAndHalveMoneyOnBlackout` — stan gracza po porażce (ETAP R10).

use crate::engine::battle::consts::BIT_ESCAPE_WARP;
use crate::engine::events::heal_party::heal_party;
use crate::engine::math::bcd::{H_DIVIDE_BCD_DIVISOR, H_MONEY, divide_bcd};
use crate::hw::{BIT_FLY_OR_DUNGEON_WARP, BIT_FLY_WARP};
use crate::mem::Gb;
use crate::ram::W_BATTLE_RESULT;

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
/// Jak w [`crate::engine::math::bcd::divide_bcd`].
pub fn reset_status_and_halve_money_on_blackout(gb: &mut Gb) {
    gb.w8(W_BATTLE_RESULT, 0);
    gb.wram.walk_bike_surf_state = 0;
    gb.w8(crate::ram::W_IS_IN_BATTLE, 0);
    gb.wram.map_pal_offset = 0;
    gb.wram.npc_movement_script_function_num = 0;
    gb.hram.joy_held = 0;
    gb.wram.npc_movement_script_pointer_table_num = 0;
    gb.wram.misc_flags = 0;
    let money = gb.wram.player_money;
    gb.copy_bytes_to(H_MONEY, &money);
    gb.copy_bytes_to(H_DIVIDE_BCD_DIVISOR, &[0, 0, 2]);
    divide_bcd(gb);
    let at = H_DIVIDE_BCD_DIVISOR;
    let quotient = [gb.r8(at), gb.r8(at + 1), gb.r8(at + 2)];
    gb.wram.player_money = quotient;
    gb.wram.status_flags6 |= 1 << BIT_FLY_OR_DUNGEON_WARP;
    gb.wram.status_flags6 &= !(1 << BIT_FLY_WARP);
    gb.wram.status_flags6 |= 1 << BIT_ESCAPE_WARP;
    gb.wram.joy_ignore = PAD_ALL;
    heal_party(gb);
}
