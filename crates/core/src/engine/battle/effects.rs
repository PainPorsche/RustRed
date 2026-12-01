//! `engine/battle/effects.asm` — efekty ruchów (ETAP R9b1: zmiany statystyk; ETAP R11: sen, trucizna, oparzenie,
//! zamrożenie, paraliż, dezorientacja; pozostałe w R12).

use crate::engine::battle::animations::move_animation;
use crate::engine::battle::consts::{
    ATTACK_DOWN_SIDE_EFFECT, ATTACK_DOWN1_EFFECT, ATTACK_DOWN2_EFFECT, ATTACK_UP1_EFFECT, ATTACK_UP2_EFFECT,
    BIDE_EFFECT, BURN_SIDE_EFFECT1, BURN_SIDE_EFFECT2, CONFUSION_EFFECT, CONFUSION_SIDE_EFFECT, EFFECT_01,
    ENEMY_HUD_SHAKE_ANIM, EVASION_DOWN1_EFFECT, EVASION_DOWN2_EFFECT, EVASION_UP1_EFFECT, EVASION_UP2_EFFECT,
    FIRE, FREEZE_SIDE_EFFECT1, FREEZE_SIDE_EFFECT2, LEECH_SEED_EFFECT, PARALYZE_EFFECT,
    PARALYZE_SIDE_EFFECT1, PARALYZE_SIDE_EFFECT2, POISON, POISON_EFFECT, POISON_SIDE_EFFECT1,
    POISON_SIDE_EFFECT2, SHAKE_SCREEN_ANIM, SLEEP_EFFECT, SPECIAL_DOWN_SIDE_EFFECT, TOXIC,
};
use crate::engine::battle::core::{
    apply_badge_stat_boosts, apply_burn_and_paralysis_penalties, battle_random, halve_attack_due_to_burn,
    quarter_speed_due_to_paralysis,
};
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::delay::delay_frames;
use crate::home::text::print_text;
use crate::hw::LINK_STATE_BATTLING;
use crate::mem::Gb;
use crate::ram::{
    H_WHOSE_TURN, W_ANIMATION_ID, W_ANIMATION_TYPE, W_BATTLE_MON_ATTACK, W_BATTLE_MON_STATUS,
    W_BATTLE_MON_TYPE, W_ENEMY_BATTLE_STATUS1, W_ENEMY_BATTLE_STATUS2, W_ENEMY_BATTLE_STATUS3,
    W_ENEMY_CONFUSED_COUNTER, W_ENEMY_MON_ATTACK, W_ENEMY_MON_ATTACK_MOD, W_ENEMY_MON_PARTY_POS,
    W_ENEMY_MON_STATUS, W_ENEMY_MON_TYPE, W_ENEMY_MON_UNMODIFIED_ATTACK, W_ENEMY_MON1_STATUS,
    W_ENEMY_MOVE_NUM, W_ENEMY_TOXIC_COUNTER, W_MOVE_DIDNT_MISS, W_MOVE_MISSED, W_PARTY_MON1_STATUS,
    W_PLAYER_BATTLE_STATUS1, W_PLAYER_BATTLE_STATUS2, W_PLAYER_BATTLE_STATUS3, W_PLAYER_CONFUSED_COUNTER,
    W_PLAYER_MON_ATTACK_MOD, W_PLAYER_MON_NUMBER, W_PLAYER_MON_UNMODIFIED_ATTACK, W_PLAYER_MOVE_NUM,
    W_PLAYER_TOXIC_COUNTER, W_STRING_BUFFER,
};

/// `MAX_STAT_VALUE`.
const MAX_STAT_VALUE: u16 = 999;
/// `HAS_SUBSTITUTE_UP`.
const HAS_SUBSTITUTE_UP: u8 = 4;
/// `NEEDS_TO_RECHARGE` (`w…BattleStatus2`).
const NEEDS_TO_RECHARGE: u8 = 5;
/// `CONFUSED` (`w…BattleStatus1`).
const CONFUSED: u8 = 7;
/// `BADLY_POISONED` (`w…BattleStatus3`).
const BADLY_POISONED: u8 = 0;
/// `SLP_MASK`.
const SLP_MASK: u8 = 0b111;
/// `PSN`.
const PSN: u8 = 3;
/// `BRN`.
const BRN: u8 = 4;
/// `FRZ`.
const FRZ: u8 = 5;
/// `PAR`.
const PAR: u8 = 6;
/// `PARTYMON_STRUCT_LENGTH`.
const PARTYMON_STRUCT_LENGTH: u16 = 44;
/// Przesunięcie typu ruchu w `w…MoveNum`.
const MOVE_TYPE: u16 = 3;
/// `10 percent` (= 10 · 255 / 100).
const PERCENT_10: u8 = 25;
/// `20 percent`.
const PERCENT_20: u8 = 51;
/// `30 percent`.
const PERCENT_30: u8 = 76;
/// `40 percent`.
const PERCENT_40: u8 = 102;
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
pub(crate) async fn print_far(gb: &mut Gb, labels: &[&str]) -> GameResult {
    let src = far_text(gb, labels);
    print_text(gb, src).await
}

/// Wykonuje efekt ruchu strony `hWhoseTurn` z `MoveEffectPointerTable`.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `JumpMoveEffect`, `_JumpMoveEffect`; `data/moves/effects_pointers.asm`.
///
/// # Uproszczenia
/// ETAP R9b1: zmiany statystyk (`StatModifierUpEffect`, `StatModifierDownEffect`); ETAP R11: statusy; pozostałe
/// efekty — R12 (zapis w konsoli).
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
    match effect {
        EFFECT_01 | SLEEP_EFFECT => sleep_effect(gb).await,
        POISON_SIDE_EFFECT1 | POISON_SIDE_EFFECT2 | POISON_EFFECT => poison_effect(gb).await,
        BURN_SIDE_EFFECT1
        | FREEZE_SIDE_EFFECT1
        | PARALYZE_SIDE_EFFECT1
        | BURN_SIDE_EFFECT2
        | FREEZE_SIDE_EFFECT2
        | PARALYZE_SIDE_EFFECT2 => freeze_burn_paralyze_effect(gb).await,
        CONFUSION_EFFECT => confusion_effect(gb).await,
        CONFUSION_SIDE_EFFECT => confusion_side_effect(gb).await,
        PARALYZE_EFFECT => crate::engine::battle::move_effects::paralyze::paralyze_effect(gb).await,
        LEECH_SEED_EFFECT => crate::engine::battle::move_effects::leech_seed::leech_seed_effect(gb).await,
        _ => {
            gb.port
                .log(&format!("[R12] efekt ruchu {effect:#04X} — kolejny etap"));
            Ok(())
        }
    }
}

/// `CheckTargetSubstitute`: cel ma Substitute.
pub(crate) fn target_has_substitute(gb: &Gb) -> bool {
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
pub(crate) async fn play_current_move_animation(gb: &mut Gb, shake: bool) {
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
/// Minimize z Substitute (`HideSubstituteShowMonAnim`) — R12.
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
        gb.port.log("[R12] Minimize — kolejny etap");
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

/// `PlayBattleAnimation`: animacja `id` z bieżącym `wAnimationType`.
async fn play_battle_animation(gb: &mut Gb, id: u8) {
    gb.w8(W_ANIMATION_ID, id);
    move_animation(gb).await;
}

/// `PlayBattleAnimation2`: animacja `id` z potrząsaniem (`wAnimationType` 6 w turze gracza, 3 w turze przeciwnika).
async fn play_battle_animation2(gb: &mut Gb, id: u8) {
    gb.w8(W_ANIMATION_ID, id);
    gb.w8(
        W_ANIMATION_TYPE,
        if enemy_turn(gb) {
            ANIM_SHAKE_HORIZONTALLY_SLOW
        } else {
            ANIM_SHAKE_HORIZONTALLY_SLOW_2
        },
    );
    move_animation(gb).await;
}

/// „…didn't affect …!” (`PrintDidntAffectText`).
pub(crate) async fn print_didnt_affect_text(gb: &mut Gb) -> GameResult {
    print_far(gb, &["_DidntAffectText"]).await
}

/// „…'s paralyzed! It may not attack!” (`PrintMayNotAttackText`).
pub(crate) async fn print_may_not_attack_text(gb: &mut Gb) -> GameResult {
    print_far(gb, &["_ParalyzedMayNotAttackText"]).await
}

/// Usypia cel na 1–7 tur; cel ładujący Hyper Beam zasypia bez testu celności i bez sprawdzania innego statusu.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `SleepEffect` (`.sleepEffect`, `.notAlreadySleeping`, `.setSleepCounter`,
/// `.didntAffect`), `FellAsleepText`, `AlreadyAsleepText`.
///
/// # Errors
/// Soft reset w tekstach.
async fn sleep_effect(gb: &mut Gb) -> GameResult {
    let (status, status2) = if enemy_turn(gb) {
        (W_BATTLE_MON_STATUS, W_PLAYER_BATTLE_STATUS2)
    } else {
        (W_ENEMY_MON_STATUS, W_ENEMY_BATTLE_STATUS2)
    };
    let flags = gb.r8(status2);
    gb.w8(status2, flags & !(1 << NEEDS_TO_RECHARGE));
    if flags & (1 << NEEDS_TO_RECHARGE) == 0 {
        let value = gb.r8(status);
        if value & SLP_MASK != 0 {
            return print_far(gb, &["_AlreadyAsleepText"]).await;
        }
        if value != 0 {
            return print_didnt_affect_text(gb).await;
        }
        crate::engine::battle::core::turn::move_hit_test(gb);
        if gb.r8(W_MOVE_MISSED) != 0 {
            return print_didnt_affect_text(gb).await;
        }
    }
    let turns = loop {
        let r = battle_random(gb) & SLP_MASK;
        if r != 0 {
            break r;
        }
    };
    gb.w8(status, turns);
    play_current_move_animation(gb, true).await;
    print_far(gb, &["_FellAsleepText"]).await
}

/// Zatruwa cel (Toxic — ciężko, z licznikiem); efekty uboczne z szansą 20% albo 40% bez testu celności. Nie działa
/// na Substitute, cel ze statusem i typ POISON.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `PoisonEffect` (`.sideEffectTest`, `.inflictPoison`, `.ok`, `.normalPoison`,
/// `.continue`, `.regularPoisonEffect`, `.noEffect`, `.didntAffect`), `PoisonedText`, `BadlyPoisonedText`.
///
/// # Errors
/// Soft reset w tekstach.
async fn poison_effect(gb: &mut Gb) -> GameResult {
    let enemy = enemy_turn(gb);
    let (status, types, move_num) = if enemy {
        (W_BATTLE_MON_STATUS, W_BATTLE_MON_TYPE, W_ENEMY_MOVE_NUM)
    } else {
        (W_ENEMY_MON_STATUS, W_ENEMY_MON_TYPE, W_PLAYER_MOVE_NUM)
    };
    let effect = gb.r8(move_num + 1);
    let no_effect = target_has_substitute(gb)
        || gb.r8(status) != 0
        || gb.r8(types) == POISON
        || gb.r8(types + 1) == POISON;
    if no_effect {
        if effect != POISON_EFFECT {
            return Ok(());
        }
        delay_frames(gb, 50).await;
        return print_didnt_affect_text(gb).await;
    }
    let chance = match effect {
        POISON_SIDE_EFFECT1 => Some(PERCENT_20 + 1),
        POISON_SIDE_EFFECT2 => Some(PERCENT_40 + 1),
        _ => None,
    };
    if let Some(chance) = chance {
        if battle_random(gb) >= chance {
            return Ok(());
        }
    } else {
        crate::engine::battle::core::turn::move_hit_test(gb);
        if gb.r8(W_MOVE_MISSED) != 0 {
            delay_frames(gb, 50).await;
            return print_didnt_affect_text(gb).await;
        }
    }
    let value = gb.r8(status) | 1 << PSN;
    gb.w8(status, value);
    let (animation, status3, counter) = if enemy {
        (SHAKE_SCREEN_ANIM, W_PLAYER_BATTLE_STATUS3, W_PLAYER_TOXIC_COUNTER)
    } else {
        (
            ENEMY_HUD_SHAKE_ANIM,
            W_ENEMY_BATTLE_STATUS3,
            W_ENEMY_TOXIC_COUNTER,
        )
    };
    let text = if gb.r8(move_num) == TOXIC {
        let flags = gb.r8(status3) | 1 << BADLY_POISONED;
        gb.w8(status3, flags);
        gb.w8(counter, 0);
        "_BadlyPoisonedText"
    } else {
        "_PoisonedText"
    };
    if gb.r8(move_num + 1) == POISON_EFFECT {
        play_current_move_animation(gb, true).await;
    } else {
        play_battle_animation2(gb, animation).await;
    }
    print_far(gb, &[text]).await
}

/// Efekt uboczny oparzenia, zamrożenia albo paraliżu (10% albo 30%); nie działa na Substitute, cel ze statusem
/// (zamrożony cel rozmraża ognisty ruch) i cel typu ruchu.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `FreezeBurnParalyzeEffect` (`.regular_effectiveness`, `.burn1`, `.freeze1`,
/// `.opponentAttacker`, `.burn2`, `.freeze2`), `ClearHyperBeam`, `BurnedText`, `FrozenText`, `PrintMayNotAttackText`.
///
/// # Zgodność ze sprzętem
/// Gdy atakuje przeciwnik, paraliż i oparzenie gracza są bez animacji, a zamrożenie nie kasuje ładowania Hyper Beam —
/// jak w oryginale.
///
/// # Errors
/// Soft reset w tekstach.
async fn freeze_burn_paralyze_effect(gb: &mut Gb) -> GameResult {
    gb.w8(W_ANIMATION_TYPE, 0);
    if target_has_substitute(gb) {
        return Ok(());
    }
    let enemy = enemy_turn(gb);
    let (status, types, move_num) = if enemy {
        (W_BATTLE_MON_STATUS, W_BATTLE_MON_TYPE, W_ENEMY_MOVE_NUM)
    } else {
        (W_ENEMY_MON_STATUS, W_ENEMY_MON_TYPE, W_PLAYER_MOVE_NUM)
    };
    let current = gb.r8(status);
    if current != 0 {
        return check_defrost(gb, current).await;
    }
    let move_type = gb.r8(move_num + MOVE_TYPE);
    if gb.r8(types) == move_type || gb.r8(types + 1) == move_type {
        return Ok(());
    }
    let mut effect = gb.r8(move_num + 1);
    let chance = if effect < PARALYZE_SIDE_EFFECT1 + 1 {
        PERCENT_10 + 1
    } else {
        effect = effect.wrapping_sub(PARALYZE_SIDE_EFFECT2 - PARALYZE_SIDE_EFFECT1);
        PERCENT_30 + 1
    };
    if battle_random(gb) >= chance {
        return Ok(());
    }
    match effect {
        BURN_SIDE_EFFECT1 => {
            gb.w8(status, 1 << BRN);
            halve_attack_due_to_burn(gb);
            if !enemy {
                play_battle_animation(gb, ENEMY_HUD_SHAKE_ANIM).await;
            }
            print_far(gb, &["_BurnedText"]).await
        }
        FREEZE_SIDE_EFFECT1 => {
            if !enemy {
                clear_hyper_beam(gb);
            }
            gb.w8(status, 1 << FRZ);
            if !enemy {
                play_battle_animation(gb, ENEMY_HUD_SHAKE_ANIM).await;
            }
            print_far(gb, &["_FrozenText"]).await
        }
        _ => {
            gb.w8(status, 1 << PAR);
            quarter_speed_due_to_paralysis(gb);
            if !enemy {
                play_battle_animation(gb, ENEMY_HUD_SHAKE_ANIM).await;
            }
            print_may_not_attack_text(gb).await
        }
    }
}

/// `ClearHyperBeam`: cel nie musi już ładować Hyper Beam.
fn clear_hyper_beam(gb: &mut Gb) {
    let status2 = if enemy_turn(gb) {
        W_PLAYER_BATTLE_STATUS2
    } else {
        W_ENEMY_BATTLE_STATUS2
    };
    let value = gb.r8(status2) & !(1 << NEEDS_TO_RECHARGE);
    gb.w8(status2, value);
}

/// Ognisty ruch rozmraża zamrożony cel (status w walce i w drużynie = 0, „… was defrosted!”).
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `CheckDefrost` (`.opponent`, `.common`), `FireDefrostedText`.
///
/// # Zgodność ze sprzętem
/// W dzikiej walce zapis statusu „w drużynie” przeciwnika trafia do `wEnemyMon1Status` + pozycja × 44 — jak
/// w oryginale.
///
/// # Errors
/// Soft reset w tekście.
async fn check_defrost(gb: &mut Gb, status: u8) -> GameResult {
    if status & (1 << FRZ) == 0 {
        return Ok(());
    }
    let (move_num, battle_status, party, index) = if enemy_turn(gb) {
        (
            W_ENEMY_MOVE_NUM,
            W_BATTLE_MON_STATUS,
            W_PARTY_MON1_STATUS,
            gb.r8(W_PLAYER_MON_NUMBER),
        )
    } else {
        (
            W_PLAYER_MOVE_NUM,
            W_ENEMY_MON_STATUS,
            W_ENEMY_MON1_STATUS,
            gb.r8(W_ENEMY_MON_PARTY_POS),
        )
    };
    if gb.r8(move_num + MOVE_TYPE) != FIRE {
        return Ok(());
    }
    gb.w8(battle_status, 0);
    gb.w8(
        party.wrapping_add(u16::from(index).wrapping_mul(PARTYMON_STRUCT_LENGTH)),
        0,
    );
    print_far(gb, &["_FireDefrostedText"]).await
}

/// Efekt uboczny dezorientacji (10%).
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `ConfusionSideEffect`.
///
/// # Errors
/// Soft reset w tekstach.
async fn confusion_side_effect(gb: &mut Gb) -> GameResult {
    if battle_random(gb) >= PERCENT_10 {
        return Ok(());
    }
    confusion_side_effect_success(gb).await
}

/// Dezorientuje cel (Confuse Ray, Supersonic): Substitute i chybienie dają „But it failed!”.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `ConfusionEffect`, `ConfusionEffectFailed`.
///
/// # Errors
/// Soft reset w tekstach.
async fn confusion_effect(gb: &mut Gb) -> GameResult {
    if target_has_substitute(gb) {
        return confusion_effect_failed(gb, gb.r8(H_WHOSE_TURN)).await;
    }
    crate::engine::battle::core::turn::move_hit_test(gb);
    let missed = gb.r8(W_MOVE_MISSED);
    if missed != 0 {
        return confusion_effect_failed(gb, missed).await;
    }
    confusion_side_effect_success(gb).await
}

/// Cel zdezorientowany na 2–5 tur (bez animacji przy efekcie ubocznym); już zdezorientowany — porażka.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `ConfusionSideEffectSuccess` (`.confuseTarget`), `BecameConfusedText`.
///
/// # Errors
/// Soft reset w tekstach.
async fn confusion_side_effect_success(gb: &mut Gb) -> GameResult {
    let (status1, counter, effect) = if enemy_turn(gb) {
        (
            W_PLAYER_BATTLE_STATUS1,
            W_PLAYER_CONFUSED_COUNTER,
            gb.r8(W_ENEMY_MOVE_NUM + 1),
        )
    } else {
        (
            W_ENEMY_BATTLE_STATUS1,
            W_ENEMY_CONFUSED_COUNTER,
            gb.r8(W_PLAYER_MOVE_NUM + 1),
        )
    };
    let flags = gb.r8(status1);
    if flags & (1 << CONFUSED) != 0 {
        return confusion_effect_failed(gb, effect).await;
    }
    gb.w8(status1, flags | 1 << CONFUSED);
    let turns = (battle_random(gb) & 3) + 2;
    gb.w8(counter, turns);
    if effect != CONFUSION_SIDE_EFFECT {
        play_current_move_animation(gb, true).await;
    }
    print_far(gb, &["_BecameConfusedText"]).await
}

/// Porażka dezorientacji: przy efekcie ubocznym nic, inaczej 50 klatek i `ConditionalPrintButItFailed`; `a` —
/// wartość rejestru `a` w asm (efekt ruchu, `wMoveMissed` albo `hWhoseTurn`).
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `ConfusionEffectFailed`, `ConditionalPrintButItFailed`.
///
/// # Errors
/// Soft reset w tekście.
async fn confusion_effect_failed(gb: &mut Gb, a: u8) -> GameResult {
    if a == CONFUSION_SIDE_EFFECT {
        return Ok(());
    }
    delay_frames(gb, 50).await;
    move_missed(gb, false).await
}
