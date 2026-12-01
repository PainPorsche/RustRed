//! `engine/battle/move_effects/leech_seed.asm` — Leech Seed (obsiane HP odbiera `HandlePoisonBurnLeechSeed`).

use crate::engine::battle::consts::GRASS;
use crate::engine::battle::effects::{play_current_move_animation, print_far};
use crate::exec::GameResult;
use crate::home::delay::delay_frames;
use crate::mem::Gb;
use crate::ram::{
    H_WHOSE_TURN, W_BATTLE_MON_TYPE, W_ENEMY_BATTLE_STATUS2, W_ENEMY_MON_TYPE, W_MOVE_MISSED,
    W_PLAYER_BATTLE_STATUS2,
};

/// `SEEDED` (`w…BattleStatus2`).
const SEEDED: u8 = 7;

/// Obsiewa cel: test celności, potem chybia na typ GRASS i cel już obsiany („… evaded attack!” po 50 klatkach);
/// sukces — animacja ruchu i „… was seeded!”.
///
/// # Źródło asm
/// `engine/battle/move_effects/leech_seed.asm` → `LeechSeedEffect_` (`.leechSeedEffect`, `.moveMissed`),
/// `WasSeededText`, `EvadedAttackText`.
///
/// # Errors
/// Soft reset w tekstach.
pub async fn leech_seed_effect(gb: &mut Gb) -> GameResult {
    crate::engine::battle::core::turn::move_hit_test(gb);
    let (status2, types) = if gb.r8(H_WHOSE_TURN) == 0 {
        (W_ENEMY_BATTLE_STATUS2, W_ENEMY_MON_TYPE)
    } else {
        (W_PLAYER_BATTLE_STATUS2, W_BATTLE_MON_TYPE)
    };
    let missed = gb.r8(W_MOVE_MISSED) != 0
        || gb.r8(types) == GRASS
        || gb.r8(types + 1) == GRASS
        || gb.r8(status2) & (1 << SEEDED) != 0;
    if missed {
        delay_frames(gb, 50).await;
        return print_far(gb, &["_EvadedAttackText"]).await;
    }
    let value = gb.r8(status2) | 1 << SEEDED;
    gb.w8(status2, value);
    play_current_move_animation(gb, false).await;
    print_far(gb, &["_WasSeededText"]).await
}
