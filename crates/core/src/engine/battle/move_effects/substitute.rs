//! `engine/battle/move_effects/substitute.asm` — Substitute (zastępca za ¼ maksymalnego HP).

use crate::engine::battle::animations::animation_substitute;
use crate::engine::battle::core::draw_huds_and_hp_bars;
use crate::engine::battle::effects::{enemy_turn, play_current_move_animation, print_far};
use crate::exec::GameResult;
use crate::home::delay::delay_frames;
use crate::hw::BIT_BATTLE_ANIMATION;
use crate::mem::Gb;
use crate::ram::{
    W_BATTLE_MON_HP, W_BATTLE_MON_MAX_HP, W_ENEMY_BATTLE_STATUS2, W_ENEMY_MON_HP, W_ENEMY_MON_MAX_HP,
    W_ENEMY_SUBSTITUTE_HP, W_PLAYER_BATTLE_STATUS2, W_PLAYER_SUBSTITUTE_HP,
};

/// `HAS_SUBSTITUTE_UP` (`w…BattleStatus2`).
pub(crate) const HAS_SUBSTITUTE_UP: u8 = 4;

/// Po 50 klatkach tworzy zastępcę atakującego: odejmuje ¼ maksymalnego HP, zapisuje je jako HP zastępcy
/// i ustawia `HAS_SUBSTITUTE_UP`; zastępca już jest — „has a SUBSTITUTE!”, za mało HP — „Too weak…”.
///
/// # Źródło asm
/// `engine/battle/move_effects/substitute.asm` → `SubstituteEffect_` (`.notEnemy`, `.alreadyHasSubstitute`,
/// `.notEnoughHP`, `SubstituteText`, `HasSubstituteText`, `TooWeakSubstituteText`, `jpfar DrawHUDsAndHPBars`).
///
/// # Zgodność ze sprzętem
/// Jak w oryginale: ćwiartka liczona z założeniem max HP ≤ 1023 (tylko młodszy bajt), HP zastępcy zapisane także
/// przy „Too weak…”, a HP równe ćwiartce daje zastępcę i 0 HP (gałąź tylko na przeniesieniu). Przy wyłączonych
/// animacjach `AnimationSubstitute`, inaczej animacja ruchu.
///
/// # Errors
/// Soft reset w tekstach.
pub async fn substitute_effect(gb: &mut Gb) -> GameResult {
    delay_frames(gb, 50).await;
    let (max_hp, hp, substitute_hp, status2) = if enemy_turn(gb) {
        (
            W_ENEMY_MON_MAX_HP,
            W_ENEMY_MON_HP,
            W_ENEMY_SUBSTITUTE_HP,
            W_ENEMY_BATTLE_STATUS2,
        )
    } else {
        (
            W_BATTLE_MON_MAX_HP,
            W_BATTLE_MON_HP,
            W_PLAYER_SUBSTITUTE_HP,
            W_PLAYER_BATTLE_STATUS2,
        )
    };
    let status = gb.r8(status2);
    if status & (1 << HAS_SUBSTITUTE_UP) != 0 {
        return print_far(gb, &["_HasSubstituteText"]).await;
    }
    let quarter = (gb.r16be(max_hp) >> 2).to_le_bytes()[0]; // `srl a` / `rr b` dwa razy, wynik w `b`
    gb.w8(substitute_hp, quarter);
    let (low, borrow) = gb.r8(hp + 1).overflowing_sub(quarter);
    let (high, underflow) = gb.r8(hp).overflowing_sub(u8::from(borrow));
    if underflow {
        return print_far(gb, &["_TooWeakSubstituteText"]).await;
    }
    gb.w8(hp, high);
    gb.w8(hp + 1, low);
    gb.w8(status2, status | 1 << HAS_SUBSTITUTE_UP);
    if gb.wram.options & (1 << BIT_BATTLE_ANIMATION) != 0 {
        animation_substitute(gb).await;
    } else {
        play_current_move_animation(gb, false).await;
    }
    print_far(gb, &["_SubstituteText"]).await?;
    draw_huds_and_hp_bars(gb).await;
    Ok(())
}
