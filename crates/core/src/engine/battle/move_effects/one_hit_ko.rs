//! `engine/battle/move_effects/one_hit_ko.asm` — ruchy OHKO (Horn Drill, Fissure, Guillotine).

use crate::engine::battle::effects::enemy_turn;
use crate::mem::Gb;
use crate::ram::{W_BATTLE_MON_SPEED, W_CRITICAL_HIT_OR_OHKO, W_DAMAGE, W_ENEMY_MON_SPEED, W_MOVE_MISSED};

/// OHKO: obrażenia $FFFF i `wCriticalHitOrOHKO = 2`, gdy atakujący nie jest wolniejszy od celu; wolniejszy —
/// obrażenia 0, `wCriticalHitOrOHKO = $FF` („is unaffected!”) i chybienie.
///
/// # Źródło asm
/// `engine/battle/move_effects/one_hit_ko.asm` → `OneHitKOEffect_` (`.compareSpeed`, `.userIsSlower`).
pub fn one_hit_ko_effect(gb: &mut Gb) {
    gb.w16be(W_DAMAGE, 0);
    gb.w8(W_CRITICAL_HIT_OR_OHKO, 0xFF);
    let (own, other) = if enemy_turn(gb) {
        (W_ENEMY_MON_SPEED, W_BATTLE_MON_SPEED)
    } else {
        (W_BATTLE_MON_SPEED, W_ENEMY_MON_SPEED)
    };
    if gb.r16be(own) < gb.r16be(other) {
        gb.w8(W_MOVE_MISSED, 1);
        return;
    }
    gb.w16be(W_DAMAGE, 0xFFFF);
    gb.w8(W_CRITICAL_HIT_OR_OHKO, 2);
}
