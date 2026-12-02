//! `engine/battle/move_effects/drain_hp.asm` — Absorb, Mega Drain, Leech Life i Dream Eater.

use crate::engine::battle::consts::DREAM_EATER_EFFECT;
use crate::engine::battle::core::{
    draw_enemy_hud_and_hp_bar, draw_player_hud_and_hp_bar, read_player_mon_cur_hp_and_status,
};
use crate::engine::battle::effects::{enemy_turn, move_effect, own_hp_bar, print_far};
use crate::engine::gfx::hp_bar::update_hp_bar2;
use crate::exec::GameResult;
use crate::mem::Gb;
use crate::ram::{
    W_BATTLE_MON_HP, W_BATTLE_MON_MAX_HP, W_DAMAGE, W_ENEMY_MON_HP, W_ENEMY_MON_MAX_HP, W_HP_BAR_MAX_HP,
    W_HP_BAR_NEW_HP, W_HP_BAR_OLD_HP,
};

/// Atakujący odzyskuje połowę zadanych obrażeń (najmniej 1, najwyżej do maks. HP); pasek HP, oba HUD-y i tekst.
///
/// # Źródło asm
/// `engine/battle/move_effects/drain_hp.asm` → `DrainHPEffect_` (`.getAttackerHP`, `.addDamageToAttackerHP`,
/// `.capToMaxHP`, `.next`, `.next2`, `.next3`, `.printText`), `SuckedHealthText`, `DreamWasEatenText`.
///
/// # Zgodność ze sprzętem
/// `wDamage` zostaje podzielone przez 2 w pamięci (tak jak w oryginale).
///
/// # Errors
/// Soft reset w tekście.
pub async fn drain_hp_effect(gb: &mut Gb) -> GameResult {
    let mut half = gb.r16be(W_DAMAGE) >> 1;
    if half == 0 {
        half = 1;
    }
    gb.w16be(W_DAMAGE, half);
    let (hp, max) = if enemy_turn(gb) {
        (W_ENEMY_MON_HP, W_ENEMY_MON_MAX_HP)
    } else {
        (W_BATTLE_MON_HP, W_BATTLE_MON_MAX_HP)
    };
    let old = gb.r16be(hp);
    gb.w8(W_HP_BAR_OLD_HP, old.to_le_bytes()[0]);
    gb.w8(W_HP_BAR_OLD_HP + 1, old.to_le_bytes()[1]);
    let max_hp = gb.r16be(max);
    gb.w8(W_HP_BAR_MAX_HP, max_hp.to_le_bytes()[0]);
    gb.w8(W_HP_BAR_MAX_HP + 1, max_hp.to_le_bytes()[1]);
    let new = match old.checked_add(half) {
        Some(v) if v <= max_hp => v,
        _ => max_hp,
    };
    gb.w16be(hp, new);
    gb.w8(W_HP_BAR_NEW_HP, new.to_le_bytes()[0]);
    gb.w8(W_HP_BAR_NEW_HP + 1, new.to_le_bytes()[1]);
    let hl = own_hp_bar(gb);
    update_hp_bar2(gb, hl).await;
    draw_player_hud_and_hp_bar(gb).await;
    draw_enemy_hud_and_hp_bar(gb);
    read_player_mon_cur_hp_and_status(gb);
    let text = if move_effect(gb) == DREAM_EATER_EFFECT {
        "_DreamWasEatenText"
    } else {
        "_SuckedHealthText"
    };
    print_far(gb, &[text]).await
}
