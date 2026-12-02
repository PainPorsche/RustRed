//! `engine/battle/move_effects/recoil.asm` — odrzut (Take Down, Double-Edge, Submission, Struggle).

use crate::engine::battle::consts::STRUGGLE;
use crate::engine::battle::effects::{enemy_turn, own_hp_bar, print_far};
use crate::engine::gfx::hp_bar::update_hp_bar2;
use crate::exec::GameResult;
use crate::mem::Gb;
use crate::ram::{
    W_BATTLE_MON_HP, W_BATTLE_MON_MAX_HP, W_DAMAGE, W_ENEMY_MON_HP, W_ENEMY_MON_MAX_HP, W_ENEMY_MOVE_NUM,
    W_HP_BAR_MAX_HP, W_HP_BAR_NEW_HP, W_HP_BAR_OLD_HP, W_PLAYER_MOVE_NUM,
};

/// Atakujący traci 1/4 zadanych obrażeń (Struggle — 1/2), najmniej 1 HP; pasek HP i „… hit with recoil!”.
///
/// # Źródło asm
/// `engine/battle/move_effects/recoil.asm` → `RecoilEffect_` (`.recoilEffect`, `.gotRecoilDamage`, `.updateHP`,
/// `.getHPBarCoords`, `.updateHPBar`), `HitWithRecoilText`.
///
/// # Zgodność ze sprzętem
/// Bez przerysowania HUD-ów po pasku — jak w oryginale.
///
/// # Errors
/// Soft reset w tekście.
pub async fn recoil_effect(gb: &mut Gb) -> GameResult {
    let (id, hp, max) = if enemy_turn(gb) {
        (gb.r8(W_ENEMY_MOVE_NUM), W_ENEMY_MON_HP, W_ENEMY_MON_MAX_HP)
    } else {
        (gb.r8(W_PLAYER_MOVE_NUM), W_BATTLE_MON_HP, W_BATTLE_MON_MAX_HP)
    };
    let mut recoil = gb.r16be(W_DAMAGE) >> 1;
    if id != STRUGGLE {
        recoil >>= 1;
    }
    if recoil == 0 {
        recoil = 1;
    }
    let max_hp = gb.r16be(max);
    gb.w8(W_HP_BAR_MAX_HP, max_hp.to_le_bytes()[0]);
    gb.w8(W_HP_BAR_MAX_HP + 1, max_hp.to_le_bytes()[1]);
    let old = gb.r16be(hp);
    gb.w8(W_HP_BAR_OLD_HP, old.to_le_bytes()[0]);
    gb.w8(W_HP_BAR_OLD_HP + 1, old.to_le_bytes()[1]);
    let new = old.saturating_sub(recoil);
    gb.w16be(hp, new);
    gb.w8(W_HP_BAR_NEW_HP, new.to_le_bytes()[0]);
    gb.w8(W_HP_BAR_NEW_HP + 1, new.to_le_bytes()[1]);
    let hl = own_hp_bar(gb);
    update_hp_bar2(gb, hl).await;
    print_far(gb, &["_HitWithRecoilText"]).await
}
