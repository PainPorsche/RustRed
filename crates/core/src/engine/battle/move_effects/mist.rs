//! `engine/battle/move_effects/mist.asm` — Mist (ochrona przed obniżaniem statystyk).

use crate::engine::battle::effects::{
    enemy_turn, play_current_move_animation, print_but_it_failed_text, print_far,
};
use crate::exec::GameResult;
use crate::mem::Gb;
use crate::ram::{W_ENEMY_BATTLE_STATUS2, W_PLAYER_BATTLE_STATUS2};

/// `PROTECTED_BY_MIST` (`w…BattleStatus2`).
const PROTECTED_BY_MIST: u8 = 1;

/// Otacza atakującego mgłą (`PROTECTED_BY_MIST`); już otoczony — „But it failed!”.
///
/// # Źródło asm
/// `engine/battle/move_effects/mist.asm` → `MistEffect_` (`.mistEffect`, `.mistAlreadyInUse`), `ShroudedInMistText`.
///
/// # Errors
/// Soft reset w tekstach.
pub async fn mist_effect(gb: &mut Gb) -> GameResult {
    let status2 = if enemy_turn(gb) {
        W_ENEMY_BATTLE_STATUS2
    } else {
        W_PLAYER_BATTLE_STATUS2
    };
    let value = gb.r8(status2);
    if value & (1 << PROTECTED_BY_MIST) != 0 {
        return print_but_it_failed_text(gb).await;
    }
    gb.w8(status2, value | 1 << PROTECTED_BY_MIST);
    play_current_move_animation(gb, false).await;
    print_far(gb, &["_ShroudedInMistText"]).await
}
