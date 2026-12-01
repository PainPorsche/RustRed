//! `engine/battle/move_effects/paralyze.asm` — paraliż ruchami statusowymi (Thunder Wave, Stun Spore, Glare).

use crate::engine::battle::consts::{ELECTRIC, GROUND};
use crate::engine::battle::core::quarter_speed_due_to_paralysis;
use crate::engine::battle::effects::{
    play_current_move_animation, print_didnt_affect_text, print_far, print_may_not_attack_text,
};
use crate::exec::GameResult;
use crate::home::delay::delay_frames;
use crate::mem::Gb;
use crate::ram::{
    H_WHOSE_TURN, W_BATTLE_MON_STATUS, W_BATTLE_MON_TYPE, W_ENEMY_MON_STATUS, W_ENEMY_MON_TYPE,
    W_ENEMY_MOVE_NUM, W_MOVE_MISSED, W_PLAYER_MOVE_NUM,
};

/// `PAR`.
const PAR: u8 = 6;
/// Przesunięcie typu ruchu w `w…MoveNum`.
const MOVE_TYPE: u16 = 3;

/// Paraliżuje cel bez statusu: ruch elektryczny nie działa na typ GROUND, potem test celności; sukces — szybkość / 4,
/// 30 klatek, animacja ruchu i „…'s paralyzed! It may not attack!”.
///
/// # Źródło asm
/// `engine/battle/move_effects/paralyze.asm` → `ParalyzeEffect_` (`.hitTest`, `.didntAffect`, `.doesntAffect`);
/// `engine/battle/core.asm` → `PrintDoesntAffectText`.
///
/// # Errors
/// Soft reset w tekstach.
pub async fn paralyze_effect(gb: &mut Gb) -> GameResult {
    let (status, types, move_num) = if gb.r8(H_WHOSE_TURN) == 0 {
        (W_ENEMY_MON_STATUS, W_ENEMY_MON_TYPE, W_PLAYER_MOVE_NUM)
    } else {
        (W_BATTLE_MON_STATUS, W_BATTLE_MON_TYPE, W_ENEMY_MOVE_NUM)
    };
    if gb.r8(status) != 0 {
        delay_frames(gb, 50).await;
        return print_didnt_affect_text(gb).await;
    }
    if gb.r8(move_num + MOVE_TYPE) == ELECTRIC && (gb.r8(types) == GROUND || gb.r8(types + 1) == GROUND) {
        delay_frames(gb, 50).await;
        return print_far(gb, &["_DoesntAffectMonText"]).await;
    }
    crate::engine::battle::core::turn::move_hit_test(gb);
    if gb.r8(W_MOVE_MISSED) != 0 {
        delay_frames(gb, 50).await;
        return print_didnt_affect_text(gb).await;
    }
    let value = gb.r8(status) | 1 << PAR;
    gb.w8(status, value);
    quarter_speed_due_to_paralysis(gb);
    delay_frames(gb, 30).await;
    play_current_move_animation(gb, false).await;
    print_may_not_attack_text(gb).await
}
