//! `engine/battle/move_effects/focus_energy.asm` — Focus Energy (`GETTING_PUMPED`).

use crate::engine::battle::effects::{
    TEXT_PAUSE, enemy_turn, play_current_move_animation, print_but_it_failed_text, print_far,
};
use crate::exec::GameResult;
use crate::home::delay::delay_frames;
use crate::mem::Gb;
use crate::ram::{W_ENEMY_BATTLE_STATUS2, W_PLAYER_BATTLE_STATUS2};

/// `GETTING_PUMPED` (`w…BattleStatus2`).
const GETTING_PUMPED: u8 = 2;

/// Ustawia `GETTING_PUMPED` atakującego (błąd oryginału: w `CriticalHitTest` dzieli szansę na krytyk); już ustawione —
/// 50 klatek i „But it failed!”.
///
/// # Źródło asm
/// `engine/battle/move_effects/focus_energy.asm` → `FocusEnergyEffect_` (`.notEnemy`, `.alreadyUsing`),
/// `GettingPumpedText` (`text_pause`).
///
/// # Errors
/// Soft reset w tekstach.
pub async fn focus_energy_effect(gb: &mut Gb) -> GameResult {
    let status2 = if enemy_turn(gb) {
        W_ENEMY_BATTLE_STATUS2
    } else {
        W_PLAYER_BATTLE_STATUS2
    };
    let value = gb.r8(status2);
    if value & (1 << GETTING_PUMPED) != 0 {
        delay_frames(gb, 50).await;
        return print_but_it_failed_text(gb).await;
    }
    gb.w8(status2, value | 1 << GETTING_PUMPED);
    play_current_move_animation(gb, false).await;
    print_far(gb, &[TEXT_PAUSE, "_GettingPumpedText"]).await
}
