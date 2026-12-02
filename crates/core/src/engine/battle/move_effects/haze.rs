//! `engine/battle/move_effects/haze.asm` — Haze (zerowanie zmian statystyk i statusów).

use crate::engine::battle::effects::{enemy_turn, play_current_move_animation, print_far};
use crate::exec::GameResult;
use crate::mem::Gb;
use crate::ram::{
    W_BATTLE_MON_ATTACK, W_BATTLE_MON_STATUS, W_ENEMY_BATTLE_STATUS1, W_ENEMY_DISABLED_MOVE,
    W_ENEMY_MON_ATTACK, W_ENEMY_MON_ATTACK_MOD, W_ENEMY_MON_STATUS, W_ENEMY_MON_UNMODIFIED_ATTACK,
    W_ENEMY_SELECTED_MOVE, W_PLAYER_BATTLE_STATUS1, W_PLAYER_DISABLED_MOVE, W_PLAYER_DISABLED_MOVE_NUMBER,
    W_PLAYER_MON_ATTACK_MOD, W_PLAYER_MON_UNMODIFIED_ATTACK, W_PLAYER_SELECTED_MOVE,
};

/// `NUM_STAT_MODS`.
const NUM_STAT_MODS: u16 = 8;
/// `(NUM_STATS - 1) * 2` — bajty statystyk bez HP.
const STAT_BYTES: u16 = 8;
/// `FRZ`.
const FRZ: u8 = 5;
/// `SLP_MASK`.
const SLP_MASK: u8 = 0b111;
/// `CONFUSED` (`w…BattleStatus1`).
const CONFUSED: u8 = 7;
/// Bity `w…BattleStatus2` kasowane przez Haze: `USING_X_ACCURACY`, `PROTECTED_BY_MIST`, `GETTING_PUMPED`, `SEEDED`.
const STATUS2_CLEARED: u8 = 1 << 0 | 1 << 1 | 1 << 2 | 1 << 7;
/// Bity `w…BattleStatus3` zostawiane przez Haze: górna połowa i `TRANSFORMED`.
const STATUS3_KEPT: u8 = 0b1111_0000 | 1 << 3;
/// `CANNOT_MOVE`.
const CANNOT_MOVE: u8 = 0xFF;

/// Haze: stopnie statystyk obu stron = 7, statystyki z niezmienionych, status celu skasowany (śpiący albo zamrożony
/// cel traci ruch w tej turze), Disable, dezorientacja, mgła, Focus Energy, Leech Seed, ciężkie zatrucie, Reflect
/// i Light Screen obu stron skasowane.
///
/// # Źródło asm
/// `engine/battle/move_effects/haze.asm` → `HazeEffect_` (`.cureStatuses`, `.cureVolatileStatuses`),
/// `CureVolatileStatuses`, `ResetStatMods`, `ResetStats`, `StatusChangesEliminatedText`.
///
/// # Zgodność ze sprzętem
/// Status kasowany tylko celowi (atakujący zachowuje np. sen) i licznik ciężkiego zatrucia zostaje — jak w oryginale.
///
/// # Errors
/// Soft reset w tekstach.
pub async fn haze_effect(gb: &mut Gb) -> GameResult {
    gb.fill_mem(W_PLAYER_MON_ATTACK_MOD, NUM_STAT_MODS, 7);
    gb.fill_mem(W_ENEMY_MON_ATTACK_MOD, NUM_STAT_MODS, 7);
    gb.copy_mem(W_PLAYER_MON_UNMODIFIED_ATTACK, W_BATTLE_MON_ATTACK, STAT_BYTES);
    gb.copy_mem(W_ENEMY_MON_UNMODIFIED_ATTACK, W_ENEMY_MON_ATTACK, STAT_BYTES);
    let (status, selected) = if enemy_turn(gb) {
        (W_BATTLE_MON_STATUS, W_PLAYER_SELECTED_MOVE)
    } else {
        (W_ENEMY_MON_STATUS, W_ENEMY_SELECTED_MOVE)
    };
    let old = gb.r8(status);
    gb.w8(status, 0);
    if old & (1 << FRZ | SLP_MASK) != 0 {
        gb.w8(selected, CANNOT_MOVE);
    }
    gb.w8(W_PLAYER_DISABLED_MOVE, 0);
    gb.w8(W_ENEMY_DISABLED_MOVE, 0);
    gb.w8(W_PLAYER_DISABLED_MOVE_NUMBER, 0);
    gb.w8(W_PLAYER_DISABLED_MOVE_NUMBER + 1, 0);
    for status1 in [W_PLAYER_BATTLE_STATUS1, W_ENEMY_BATTLE_STATUS1] {
        cure_volatile_statuses(gb, status1);
    }
    play_current_move_animation(gb, false).await;
    print_far(gb, &["_StatusChangesEliminatedText"]).await
}

/// `CureVolatileStatuses`: dezorientacja, bity `STATUS2_CLEARED` i dolne bity `w…BattleStatus3` poza `TRANSFORMED`.
fn cure_volatile_statuses(gb: &mut Gb, status1: u16) {
    let value = gb.r8(status1) & !(1 << CONFUSED);
    gb.w8(status1, value);
    let value = gb.r8(status1 + 1) & !STATUS2_CLEARED;
    gb.w8(status1 + 1, value);
    let value = gb.r8(status1 + 2) & STATUS3_KEPT;
    gb.w8(status1 + 2, value);
}
