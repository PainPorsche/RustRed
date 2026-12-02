//! `engine/battle/move_effects/heal.asm` — Recover, Softboiled i Rest.

use crate::engine::battle::consts::REST;
use crate::engine::battle::core::draw_huds_and_hp_bars;
use crate::engine::battle::effects::{
    enemy_turn, own_hp_bar, play_current_move_animation, print_but_it_failed_text, print_far,
};
use crate::engine::gfx::hp_bar::update_hp_bar2;
use crate::exec::GameResult;
use crate::home::delay::delay_frames;
use crate::mem::Gb;
use crate::ram::{
    W_BATTLE_MON_HP, W_BATTLE_MON_MAX_HP, W_BATTLE_MON_STATUS, W_ENEMY_MON_HP, W_ENEMY_MON_MAX_HP,
    W_ENEMY_MON_STATUS, W_ENEMY_MOVE_NUM, W_HP_BAR_MAX_HP, W_HP_BAR_NEW_HP, W_HP_BAR_OLD_HP,
    W_PLAYER_MOVE_NUM,
};

/// Leczy atakującego: Recover i Softboiled o połowę maks. HP, Rest — do pełna z 2 turami snu (status skasowany);
/// pełne HP — 50 klatek i „But it failed!”.
///
/// # Źródło asm
/// `engine/battle/move_effects/heal.asm` → `HealEffect_` (`.healEffect`, `.restEffect`, `.printRestText`,
/// `.healHP`, `.gotHPAmountToHeal`, `.playAnim`, `.updateHPBar`, `.failed`), `StartedSleepingEffect`,
/// `FellAsleepBecameHealthyText`, `RegainedHealthText`.
///
/// # Zgodność ze sprzętem
/// Porównanie z maks. HP pomija starsze bajty (błąd oryginału): ruch chybia też, gdy brakuje dokładnie 255 albo 511 HP.
///
/// # Errors
/// Soft reset w tekstach.
pub async fn heal_effect(gb: &mut Gb) -> GameResult {
    let enemy = enemy_turn(gb);
    let (hp, max, status, id) = if enemy {
        (
            W_ENEMY_MON_HP,
            W_ENEMY_MON_MAX_HP,
            W_ENEMY_MON_STATUS,
            gb.r8(W_ENEMY_MOVE_NUM),
        )
    } else {
        (
            W_BATTLE_MON_HP,
            W_BATTLE_MON_MAX_HP,
            W_BATTLE_MON_STATUS,
            gb.r8(W_PLAYER_MOVE_NUM),
        )
    };
    let borrow = u8::from(gb.r8(hp) < gb.r8(max));
    if gb.r8(hp + 1).wrapping_sub(gb.r8(max + 1)).wrapping_sub(borrow) == 0 {
        delay_frames(gb, 50).await;
        return print_but_it_failed_text(gb).await;
    }
    let rest = id == REST;
    if rest {
        delay_frames(gb, 50).await;
        let had_status = gb.r8(status) != 0;
        gb.w8(status, 2);
        let text = if had_status {
            "_FellAsleepBecameHealthyText"
        } else {
            "_StartedSleepingEffect"
        };
        print_far(gb, &[text]).await?;
    }
    let max_hp = gb.r16be(max);
    gb.w8(W_HP_BAR_MAX_HP, max_hp.to_le_bytes()[0]);
    gb.w8(W_HP_BAR_MAX_HP + 1, max_hp.to_le_bytes()[1]);
    let amount = if rest { max_hp } else { max_hp >> 1 };
    let old = gb.r16be(hp);
    gb.w8(W_HP_BAR_OLD_HP, old.to_le_bytes()[0]);
    gb.w8(W_HP_BAR_OLD_HP + 1, old.to_le_bytes()[1]);
    let mut new = old.wrapping_add(amount);
    if new >= max_hp {
        new = max_hp;
    }
    gb.w16be(hp, new);
    gb.w8(W_HP_BAR_NEW_HP, new.to_le_bytes()[0]);
    gb.w8(W_HP_BAR_NEW_HP + 1, new.to_le_bytes()[1]);
    play_current_move_animation(gb, false).await;
    let hl = own_hp_bar(gb);
    update_hp_bar2(gb, hl).await;
    draw_huds_and_hp_bars(gb).await;
    print_far(gb, &["_RegainedHealthText"]).await
}
