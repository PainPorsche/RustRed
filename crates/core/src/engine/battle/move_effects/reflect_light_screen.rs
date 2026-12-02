//! `engine/battle/move_effects/reflect_light_screen.asm` — Reflect i Light Screen.

use crate::engine::battle::consts::LIGHT_SCREEN_EFFECT;
use crate::engine::battle::effects::{
    enemy_turn, move_effect, play_current_move_animation, print_but_it_failed_text, print_far,
};
use crate::exec::GameResult;
use crate::home::delay::delay_frames;
use crate::mem::Gb;
use crate::ram::{W_ENEMY_BATTLE_STATUS3, W_PLAYER_BATTLE_STATUS3};

/// `HAS_LIGHT_SCREEN_UP` (`w…BattleStatus3`).
const HAS_LIGHT_SCREEN_UP: u8 = 1;
/// `HAS_REFLECT_UP`.
const HAS_REFLECT_UP: u8 = 2;

/// Ustawia ochronę Light Screen albo Reflect atakującego (podwaja obronę specjalną / fizyczną w
/// `GetDamageVars…`); już ustawiona — 50 klatek i „But it failed!”.
///
/// # Źródło asm
/// `engine/battle/move_effects/reflect_light_screen.asm` → `ReflectLightScreenEffect_` (`.reflect`, `.playAnim`,
/// `.moveFailed`), `LightScreenProtectedText`, `ReflectGainedArmorText`.
///
/// # Errors
/// Soft reset w tekstach.
pub async fn reflect_light_screen_effect(gb: &mut Gb) -> GameResult {
    let status3 = if enemy_turn(gb) {
        W_ENEMY_BATTLE_STATUS3
    } else {
        W_PLAYER_BATTLE_STATUS3
    };
    let (flag, text) = if move_effect(gb) == LIGHT_SCREEN_EFFECT {
        (HAS_LIGHT_SCREEN_UP, "_LightScreenProtectedText")
    } else {
        (HAS_REFLECT_UP, "_ReflectGainedArmorText")
    };
    let value = gb.r8(status3);
    if value & (1 << flag) != 0 {
        delay_frames(gb, 50).await;
        return print_but_it_failed_text(gb).await;
    }
    gb.w8(status3, value | 1 << flag);
    play_current_move_animation(gb, false).await;
    print_far(gb, &[text]).await
}
