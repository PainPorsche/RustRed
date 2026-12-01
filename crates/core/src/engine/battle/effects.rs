//! `engine/battle/effects.asm` — efekty ruchów (ETAP R9b1: zmiany statystyk; pozostałe w R9b2).

use crate::engine::battle::animations::move_animation;
use crate::engine::battle::consts::{
    ATTACK_DOWN_SIDE_EFFECT, ATTACK_DOWN1_EFFECT, ATTACK_DOWN2_EFFECT, ATTACK_UP1_EFFECT, ATTACK_UP2_EFFECT,
    BIDE_EFFECT, EVASION_DOWN1_EFFECT, EVASION_DOWN2_EFFECT, EVASION_UP1_EFFECT, EVASION_UP2_EFFECT,
    SPECIAL_DOWN_SIDE_EFFECT,
};
use crate::engine::battle::core::{
    apply_badge_stat_boosts, apply_burn_and_paralysis_penalties, battle_random,
};
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::text::print_text;
use crate::hw::LINK_STATE_BATTLING;
use crate::mem::Gb;
use crate::ram::{
    H_WHOSE_TURN, W_ANIMATION_ID, W_ANIMATION_TYPE, W_BATTLE_MON_ATTACK, W_ENEMY_BATTLE_STATUS1,
    W_ENEMY_BATTLE_STATUS2, W_ENEMY_MON_ATTACK, W_ENEMY_MON_ATTACK_MOD, W_ENEMY_MON_UNMODIFIED_ATTACK,
    W_ENEMY_MOVE_NUM, W_MOVE_DIDNT_MISS, W_MOVE_MISSED, W_PLAYER_BATTLE_STATUS1, W_PLAYER_BATTLE_STATUS2,
    W_PLAYER_MON_ATTACK_MOD, W_PLAYER_MON_UNMODIFIED_ATTACK, W_PLAYER_MOVE_NUM, W_STRING_BUFFER,
};

/// `MAX_STAT_VALUE`.
const MAX_STAT_VALUE: u16 = 999;
/// `HAS_SUBSTITUTE_UP`.
const HAS_SUBSTITUTE_UP: u8 = 4;
/// `INVULNERABLE`.
const INVULNERABLE: u8 = 6;
/// `MINIMIZE` (ruch).
const MINIMIZE: u8 = 0x6B;
/// `ANIMATIONTYPE_SHAKE_SCREEN_HORIZONTALLY_SLOW`.
const ANIM_SHAKE_HORIZONTALLY_SLOW: u8 = 3;
/// `ANIMATIONTYPE_SHAKE_SCREEN_HORIZONTALLY_SLOW_2`.
const ANIM_SHAKE_HORIZONTALLY_SLOW_2: u8 = 6;
/// Polecenie `text_pause` (`TX_PAUSE`) dla [`far_text`].
const TEXT_PAUSE: &str = "$0A";
/// Nazwy statystyk z `data/battle/stat_mod_names.asm` (`StatModTextStrings`).
const STAT_NAMES: [&str; 6] = ["ATTACK", "DEFENSE", "SPEED", "SPECIAL", "ACCURACY", "EVADE"];

/// Czy tura należy do przeciwnika.
fn enemy_turn(gb: &Gb) -> bool {
    gb.r8(H_WHOSE_TURN) != 0
}

/// Efekt ruchu strony, której jest tura.
fn move_effect(gb: &Gb) -> u8 {
    gb.r8(if enemy_turn(gb) {
        W_ENEMY_MOVE_NUM
    } else {
        W_PLAYER_MOVE_NUM
    } + 1)
}

/// Tekst `text_far` z `text_end`.
async fn print_far(gb: &mut Gb, labels: &[&str]) -> GameResult {
    let src = far_text(gb, labels);
    print_text(gb, src).await
}

/// Wykonuje efekt ruchu strony `hWhoseTurn` z `MoveEffectPointerTable`.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `JumpMoveEffect`, `_JumpMoveEffect`; `data/moves/effects_pointers.asm`.
///
/// # Uproszczenia
/// ETAP R9b1: zmiany statystyk (`StatModifierUpEffect`, `StatModifierDownEffect`); pozostałe efekty — R9b2
/// (zapis w konsoli).
///
/// # Errors
/// Soft reset w tekstach.
pub async fn jump_move_effect(gb: &mut Gb) -> GameResult {
    let effect = move_effect(gb);
    if (ATTACK_UP1_EFFECT..=EVASION_UP1_EFFECT).contains(&effect)
        || (ATTACK_UP2_EFFECT..=EVASION_UP2_EFFECT).contains(&effect)
    {
        return stat_modifier_up_effect(gb).await;
    }
    if (ATTACK_DOWN1_EFFECT..=EVASION_DOWN1_EFFECT).contains(&effect)
        || (ATTACK_DOWN2_EFFECT..=EVASION_DOWN2_EFFECT).contains(&effect)
        || (ATTACK_DOWN_SIDE_EFFECT..=SPECIAL_DOWN_SIDE_EFFECT).contains(&effect)
    {
        return stat_modifier_down_effect(gb).await;
    }
    gb.port
        .log(&format!("[R9b2] efekt ruchu {effect:#04X} — kolejny etap"));
    Ok(())
}

/// `CheckTargetSubstitute`: cel ma Substitute.
fn target_has_substitute(gb: &Gb) -> bool {
    let status = if enemy_turn(gb) {
        W_PLAYER_BATTLE_STATUS2
    } else {
        W_ENEMY_BATTLE_STATUS2
    };
    gb.r8(status) & (1 << HAS_SUBSTITUTE_UP) != 0
}

/// Przelicza statystykę `stat` (0–3) strony `enemy` z niezmienionej wartości i stopnia `modifier` (1–13), limit 999,
/// najmniej 1 przy obniżeniu.
///
/// # Źródło asm
/// `.recalculateStat`, `UpdateStat`, `UpdateLoweredStat` w `StatModifierUpEffect` / `StatModifierDownEffect`.
fn recalculate_stat(gb: &mut Gb, enemy: bool, stat: u8, modifier: u8, lowered: bool) {
    let (current, original) = if enemy {
        (W_ENEMY_MON_ATTACK, W_ENEMY_MON_UNMODIFIED_ATTACK)
    } else {
        (W_BATTLE_MON_ATTACK, W_PLAYER_MON_UNMODIFIED_ATTACK)
    };
    let offset = u16::from(stat) * 2;
    let base = u32::from(gb.r16be(original + offset));
    let [num, den] = gb
        .data
        .battle
        .stat_mod_ratios
        .get(usize::from(modifier.wrapping_sub(1)))
        .copied()
        .unwrap_or([1, 1]);
    let value = (base * u32::from(num)).checked_div(u32::from(den)).unwrap_or(0);
    let value = if lowered {
        let v = value & 0xFFFF;
        if v == 0 { 1 } else { v }
    } else if value >= u32::from(MAX_STAT_VALUE) {
        u32::from(MAX_STAT_VALUE)
    } else {
        value
    };
    gb.w16be(current + offset, u16::try_from(value & 0xFFFF).unwrap_or(1));
}

/// `PrintStatText`: nazwa statystyki `b` (1–6) do `wStringBuffer`.
fn print_stat_text(gb: &mut Gb, b: u8) {
    let name = STAT_NAMES
        .get(usize::from(b.wrapping_sub(1)))
        .copied()
        .unwrap_or("");
    let mut bytes = gb.data.text.encode(name).unwrap_or_default();
    bytes.push(crate::hw::ch::TERMINATOR);
    gb.copy_bytes_to(W_STRING_BUFFER, &bytes);
}

/// Animacja bieżącego ruchu (`PlayCurrentMoveAnimation`, `wAnimationType` = 0) albo z potrząsaniem
/// (`PlayCurrentMoveAnimation2`).
async fn play_current_move_animation(gb: &mut Gb, shake: bool) {
    let enemy = enemy_turn(gb);
    if !shake {
        gb.w8(W_ANIMATION_TYPE, 0);
    }
    let id = gb.r8(if enemy {
        W_ENEMY_MOVE_NUM
    } else {
        W_PLAYER_MOVE_NUM
    });
    if id == 0 {
        return;
    }
    gb.w8(W_ANIMATION_ID, id);
    if shake {
        gb.w8(
            W_ANIMATION_TYPE,
            if enemy {
                ANIM_SHAKE_HORIZONTALLY_SLOW
            } else {
                ANIM_SHAKE_HORIZONTALLY_SLOW_2
            },
        );
    }
    // `PlayBattleAnimationGotID` → `predef MoveAnimation` (bez `Delay3` z `PlayMoveAnimation`).
    move_animation(gb).await;
}

/// Kary za paraliż i oparzenie dla strony, której nie jest tura (`QuarterSpeedDueToParalysis`,
/// `HalveAttackDueToBurn`).
fn penalties_for_other_side(gb: &mut Gb) {
    let whose = gb.r8(H_WHOSE_TURN);
    apply_burn_and_paralysis_penalties(gb, whose);
}

/// Podnosi stopień statystyki atakującego o 1 albo 2 (najwyżej +6) i przelicza ją.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `StatModifierUpEffect`, `UpdateStat`, `UpdateStatDone`,
/// `RestoreOriginalStatModifier`, `PrintNothingHappenedText`, `MonsStatsRoseText`.
///
/// # Uproszczenia
/// Minimize z Substitute (`HideSubstituteShowMonAnim`) — R9b2.
///
/// # Errors
/// Soft reset w tekstach.
async fn stat_modifier_up_effect(gb: &mut Gb) -> GameResult {
    let enemy = enemy_turn(gb);
    let mods = if enemy {
        W_ENEMY_MON_ATTACK_MOD
    } else {
        W_PLAYER_MON_ATTACK_MOD
    };
    let effect = move_effect(gb);
    let mut c = effect.wrapping_sub(ATTACK_UP1_EFFECT);
    if c >= EVASION_UP1_EFFECT + 3 - ATTACK_UP1_EFFECT {
        c = c.wrapping_sub(ATTACK_UP2_EFFECT - ATTACK_UP1_EFFECT);
    }
    let at = mods + u16::from(c);
    let mut b = gb.r8(at).wrapping_add(1);
    if b > 13 {
        return print_far(gb, &["_NothingHappenedText"]).await;
    }
    if effect >= ATTACK_UP1_EFFECT + 8 {
        b += 1;
        if b > 13 {
            b = 13;
        }
    }
    gb.w8(at, b);
    if c < 4 {
        let (modified, _) = if enemy {
            (W_ENEMY_MON_ATTACK, W_ENEMY_MON_UNMODIFIED_ATTACK)
        } else {
            (W_BATTLE_MON_ATTACK, W_PLAYER_MON_UNMODIFIED_ATTACK)
        };
        if gb.r16be(modified + u16::from(c) * 2) == MAX_STAT_VALUE {
            gb.w8(at, b.wrapping_sub(1));
            return print_far(gb, &["_NothingHappenedText"]).await;
        }
        recalculate_stat(gb, enemy, c, b, false);
    }
    print_stat_text(gb, c + 1);
    let id = gb.r8(if enemy {
        W_ENEMY_MOVE_NUM
    } else {
        W_PLAYER_MOVE_NUM
    });
    if id == MINIMIZE {
        gb.port.log("[R9b2] Minimize — kolejny etap");
    }
    play_current_move_animation(gb, false).await;
    if !enemy {
        apply_badge_stat_boosts(gb);
    }
    if move_effect(gb) >= ATTACK_DOWN1_EFFECT {
        print_far(
            gb,
            &["_MonsStatsRoseText", TEXT_PAUSE, "_GreatlyRoseText", "_RoseText"],
        )
        .await?;
    } else {
        print_far(gb, &["_MonsStatsRoseText", "_RoseText"]).await?;
    }
    penalties_for_other_side(gb);
    Ok(())
}

/// Obniża stopień statystyki celu o 1 albo 2 (najmniej −6); przeciwnik chybia w 25%, efekty uboczne działają w 33%.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `StatModifierDownEffect`, `UpdateLoweredStat`, `UpdateLoweredStatDone`,
/// `CantLowerAnymore`, `MoveMissed`, `MonsStatsFellText`, `PrintStatText`, `ConditionalPrintButItFailed`.
///
/// # Errors
/// Soft reset w tekstach.
async fn stat_modifier_down_effect(gb: &mut Gb) -> GameResult {
    let enemy = enemy_turn(gb);
    let mods = if enemy {
        W_PLAYER_MON_ATTACK_MOD
    } else {
        W_ENEMY_MON_ATTACK_MOD
    };
    let target_status1 = if enemy {
        W_PLAYER_BATTLE_STATUS1
    } else {
        W_ENEMY_BATTLE_STATUS1
    };
    let effect = move_effect(gb);
    let side = effect >= ATTACK_DOWN_SIDE_EFFECT;
    if enemy && gb.wram.link_state != LINK_STATE_BATTLING && battle_random(gb) < 64 {
        return move_missed(gb, side).await;
    }
    if target_has_substitute(gb) {
        return move_missed(gb, side).await;
    }
    let c = if side {
        if battle_random(gb) >= 85 {
            return Ok(());
        }
        effect - ATTACK_DOWN_SIDE_EFFECT
    } else {
        crate::engine::battle::core::turn::move_hit_test(gb);
        if gb.r8(W_MOVE_MISSED) != 0 || gb.r8(target_status1) & (1 << INVULNERABLE) != 0 {
            return move_missed(gb, side).await;
        }
        let mut c = effect - ATTACK_DOWN1_EFFECT;
        if c >= EVASION_DOWN1_EFFECT + 3 - ATTACK_DOWN1_EFFECT {
            c -= ATTACK_DOWN2_EFFECT - ATTACK_DOWN1_EFFECT;
        }
        c
    };
    let at = mods + u16::from(c);
    let mut b = gb.r8(at).wrapping_sub(1);
    if b == 0 {
        return cant_lower_anymore(gb, side).await;
    }
    if effect >= ATTACK_DOWN2_EFFECT - 0x16 && !side {
        b -= 1;
        if b == 0 {
            b = 1;
        }
    }
    gb.w8(at, b);
    if c < 4 {
        let modified = if enemy {
            W_BATTLE_MON_ATTACK
        } else {
            W_ENEMY_MON_ATTACK
        };
        if gb.r16be(modified + u16::from(c) * 2) == 1 {
            gb.w8(at, b.wrapping_add(1));
            return cant_lower_anymore(gb, side).await;
        }
        recalculate_stat(gb, !enemy, c, b, true);
    }
    print_stat_text(gb, c + 1);
    if !side {
        play_current_move_animation(gb, true).await;
    }
    if enemy {
        apply_badge_stat_boosts(gb);
    }
    let effect = move_effect(gb);
    if (BIDE_EFFECT..ATTACK_DOWN_SIDE_EFFECT).contains(&effect) {
        print_far(
            gb,
            &["_MonsStatsFellText", TEXT_PAUSE, "_GreatlyFellText", "_FellText"],
        )
        .await?;
    } else {
        print_far(gb, &["_MonsStatsFellText", "_FellText"]).await?;
    }
    penalties_for_other_side(gb);
    Ok(())
}

/// `CantLowerAnymore`: „Nothing happened!” (poza efektami ubocznymi).
async fn cant_lower_anymore(gb: &mut Gb, side: bool) -> GameResult {
    if side {
        return Ok(());
    }
    print_far(gb, &["_NothingHappenedText"]).await
}

/// `MoveMissed`: „But it failed!”, gdy sam atak chybił (poza efektami ubocznymi; `ConditionalPrintButItFailed`).
async fn move_missed(gb: &mut Gb, side: bool) -> GameResult {
    if side || gb.r8(W_MOVE_DIDNT_MISS) != 0 {
        return Ok(());
    }
    print_far(gb, &["_ButItFailedText"]).await
}
