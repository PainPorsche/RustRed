//! `engine/battle/move_effects/conversion.asm` — Conversion (typy celu dla atakującego).

use crate::engine::battle::effects::{
    enemy_turn, play_current_move_animation, print_but_it_failed_text, print_far,
};
use crate::exec::GameResult;
use crate::mem::Gb;
use crate::ram::{W_BATTLE_MON_TYPE, W_ENEMY_BATTLE_STATUS1, W_ENEMY_MON_TYPE, W_PLAYER_BATTLE_STATUS1};

/// `INVULNERABLE` (`w…BattleStatus1`).
const INVULNERABLE: u8 = 6;

/// Kopiuje oba typy celu do atakującego; cel w Fly/Dig — „But it failed!”.
///
/// # Źródło asm
/// `engine/battle/move_effects/conversion.asm` → `ConversionEffect_` (`.conversionEffect`), `ConvertedTypeText`,
/// `PrintButItFailedText`.
///
/// # Errors
/// Soft reset w tekstach.
pub async fn conversion_effect(gb: &mut Gb) -> GameResult {
    let (source, dest, status1) = if enemy_turn(gb) {
        (W_BATTLE_MON_TYPE, W_ENEMY_MON_TYPE, W_PLAYER_BATTLE_STATUS1)
    } else {
        (W_ENEMY_MON_TYPE, W_BATTLE_MON_TYPE, W_ENEMY_BATTLE_STATUS1)
    };
    if gb.r8(status1) & (1 << INVULNERABLE) != 0 {
        return print_but_it_failed_text(gb).await;
    }
    gb.copy_mem(source, dest, 2);
    play_current_move_animation(gb, false).await;
    print_far(gb, &["_ConvertedTypeText"]).await
}
