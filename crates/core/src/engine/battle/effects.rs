//! `engine/battle/effects.asm` — efekty ruchów (ETAP R9b1: zmiany statystyk; ETAP R11: sen, trucizna, oparzenie,
//! zamrożenie, paraliż, dezorientacja; ETAP R12: efekty jednoturowe; ETAP R13: wieloturowe; ETAP R14: MIMIC;
//! Transform i Substitute — R15).

use crate::engine::battle::animations::move_animation;
use crate::engine::battle::consts::{
    ATTACK_DOWN_SIDE_EFFECT, ATTACK_DOWN1_EFFECT, ATTACK_DOWN2_EFFECT, ATTACK_UP1_EFFECT, ATTACK_UP2_EFFECT,
    BIDE_EFFECT, BURN_SIDE_EFFECT1, BURN_SIDE_EFFECT2, CONFUSION_EFFECT, CONFUSION_SIDE_EFFECT,
    CONVERSION_EFFECT, DISABLE_EFFECT, DRAIN_HP_EFFECT, DREAM_EATER_EFFECT, EFFECT_01, ENEMY_HUD_SHAKE_ANIM,
    EVASION_DOWN1_EFFECT, EVASION_DOWN2_EFFECT, EVASION_UP1_EFFECT, EVASION_UP2_EFFECT, EXPLODE_EFFECT, FIRE,
    FLINCH_SIDE_EFFECT1, FLINCH_SIDE_EFFECT2, FOCUS_ENERGY_EFFECT, FREEZE_SIDE_EFFECT1, FREEZE_SIDE_EFFECT2,
    HAZE_EFFECT, HEAL_EFFECT, HYPER_BEAM_EFFECT, LEECH_SEED_EFFECT, LIGHT_SCREEN_EFFECT, MIMIC_EFFECT,
    MINIMIZE, MIST_EFFECT, OHKO_EFFECT, PARALYZE_EFFECT, PARALYZE_SIDE_EFFECT1, PARALYZE_SIDE_EFFECT2,
    PAY_DAY_EFFECT, POISON, POISON_EFFECT, POISON_SIDE_EFFECT1, POISON_SIDE_EFFECT2, RECOIL_EFFECT,
    REFLECT_EFFECT, SHAKE_SCREEN_ANIM, SLEEP_EFFECT, SPECIAL_DOWN_SIDE_EFFECT, SPLASH_EFFECT,
    SUBSTITUTE_EFFECT, SWITCH_AND_TELEPORT_EFFECT, TOXIC, TRANSFORM_EFFECT,
};
use crate::engine::battle::consts::{
    ATTACK_TWICE_EFFECT, CHARGE_EFFECT, DIG, EFFECT_1E, FLY, FLY_EFFECT, RAGE_EFFECT, RAZOR_WIND,
    SHRINKING_SQUARE_ANIM, SKULL_BASH, SKY_ATTACK, SLIDE_DOWN_ANIM, SOLARBEAM, TELEPORT,
    THRASH_PETAL_DANCE_EFFECT, TRAPPING_EFFECT, TWINEEDLE_EFFECT, TWO_TO_FIVE_ATTACKS_EFFECT, XSTATITEM_ANIM,
    XSTATITEM_DUPLICATE_ANIM,
};
use crate::engine::battle::core::{
    apply_badge_stat_boosts, apply_burn_and_paralysis_penalties, battle_random, halve_attack_due_to_burn,
    quarter_speed_due_to_paralysis,
};
use crate::engine::battle::move_effects as me;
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
use crate::ram::{W_ENEMY_MON_MINIMIZED, W_NAMED_OBJECT_INDEX, W_PLAYER_MON_MINIMIZED};

/// `MAX_STAT_VALUE`.
const MAX_STAT_VALUE: u16 = 999;
/// `HAS_SUBSTITUTE_UP`.
const HAS_SUBSTITUTE_UP: u8 = 4;
/// `NEEDS_TO_RECHARGE` (`w…BattleStatus2`).
const NEEDS_TO_RECHARGE: u8 = 5;
/// `CONFUSED` (`w…BattleStatus1`).
const CONFUSED: u8 = 7;
/// `FLINCHED` (`w…BattleStatus1`).
const FLINCHED: u8 = 3;
/// `SEEDED` (`w…BattleStatus2`).
const SEEDED: u8 = 7;
/// `PP_MASK`.
const PP_MASK: u8 = 0x3F;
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
/// `STORING_ENERGY` (`w…BattleStatus1`, Bide).
const STORING_ENERGY: u8 = 0;
/// `THRASHING_ABOUT` (`w…BattleStatus1`).
const THRASHING_ABOUT: u8 = 1;
/// `ATTACKING_MULTIPLE_TIMES` (`w…BattleStatus1`).
const ATTACKING_MULTIPLE_TIMES: u8 = 2;
/// `CHARGING_UP` (`w…BattleStatus1`).
const CHARGING_UP: u8 = 4;
/// `USING_TRAPPING_MOVE` (`w…BattleStatus1`).
const USING_TRAPPING_MOVE: u8 = 5;
/// `USING_RAGE` (`w…BattleStatus2`).
const USING_RAGE: u8 = 6;
/// `ANIMATIONTYPE_SHAKE_SCREEN_HORIZONTALLY_SLOW`.
const ANIM_SHAKE_HORIZONTALLY_SLOW: u8 = 3;
/// `ANIMATIONTYPE_SHAKE_SCREEN_HORIZONTALLY_SLOW_2`.
const ANIM_SHAKE_HORIZONTALLY_SLOW_2: u8 = 6;
/// Polecenie `text_pause` (`TX_PAUSE`) dla [`far_text`].
pub(crate) const TEXT_PAUSE: &str = "$0A";
/// Nazwy statystyk z `data/battle/stat_mod_names.asm` (`StatModTextStrings`).
const STAT_NAMES: [&str; 6] = ["ATTACK", "DEFENSE", "SPEED", "SPECIAL", "ACCURACY", "EVADE"];

/// Czy tura należy do przeciwnika.
pub(crate) fn enemy_turn(gb: &Gb) -> bool {
    gb.r8(H_WHOSE_TURN) != 0
}

/// Efekt ruchu strony, której jest tura.
pub(crate) fn move_effect(gb: &Gb) -> u8 {
    gb.r8(if enemy_turn(gb) {
        W_ENEMY_MOVE_NUM
    } else {
        W_PLAYER_MOVE_NUM
    } + 1)
}

/// Pasek HP atakującego: adres w `wTileMap` i `wHPBarType` (gracz `hlcoord 10, 9` / 1, przeciwnik `hlcoord 2, 2`
/// / 0) — zapisuje typ i zwraca adres dla `UpdateHPBar2`.
pub(crate) fn own_hp_bar(gb: &mut Gb) -> u16 {
    let (hl, kind) = if enemy_turn(gb) {
        (crate::home::text::coord(2, 2), 0)
    } else {
        (crate::home::text::coord(10, 9), 1)
    };
    gb.w8(crate::ram::W_HP_BAR_TYPE, kind);
    hl
}

/// „But it failed!” (`PrintButItFailedText_`).
pub(crate) async fn print_but_it_failed_text(gb: &mut Gb) -> GameResult {
    print_far(gb, &["_ButItFailedText"]).await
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
/// Transform i Substitute — R15 (zapis w konsoli); Mirror Move i Metronome nie przechodzą przez `JumpMoveEffect`
/// (`MirrorMoveCheck` w `core::turn`, ETAP R14).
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
        DRAIN_HP_EFFECT | DREAM_EATER_EFFECT => me::drain_hp::drain_hp_effect(gb).await,
        EXPLODE_EFFECT => {
            explode_effect(gb);
            Ok(())
        }
        PAY_DAY_EFFECT => me::pay_day::pay_day_effect(gb).await,
        CONVERSION_EFFECT => me::conversion::conversion_effect(gb).await,
        HAZE_EFFECT => me::haze::haze_effect(gb).await,
        SWITCH_AND_TELEPORT_EFFECT => switch_and_teleport_effect(gb).await,
        FLINCH_SIDE_EFFECT1 | FLINCH_SIDE_EFFECT2 => {
            flinch_side_effect(gb);
            Ok(())
        }
        OHKO_EFFECT => {
            me::one_hit_ko::one_hit_ko_effect(gb);
            Ok(())
        }
        MIST_EFFECT => me::mist::mist_effect(gb).await,
        FOCUS_ENERGY_EFFECT => me::focus_energy::focus_energy_effect(gb).await,
        RECOIL_EFFECT => me::recoil::recoil_effect(gb).await,
        HEAL_EFFECT => me::heal::heal_effect(gb).await,
        LIGHT_SCREEN_EFFECT | REFLECT_EFFECT => {
            me::reflect_light_screen::reflect_light_screen_effect(gb).await
        }
        HYPER_BEAM_EFFECT => {
            hyper_beam_effect(gb);
            Ok(())
        }
        SPLASH_EFFECT => splash_effect(gb).await,
        DISABLE_EFFECT => disable_effect(gb).await,
        SUBSTITUTE_EFFECT => {
            gb.port.log("[R15] Substitute — kolejny etap");
            Ok(())
        }
        BIDE_EFFECT => {
            bide_effect(gb).await;
            Ok(())
        }
        THRASH_PETAL_DANCE_EFFECT => {
            thrash_petal_dance_effect(gb).await;
            Ok(())
        }
        TWO_TO_FIVE_ATTACKS_EFFECT | EFFECT_1E | ATTACK_TWICE_EFFECT | TWINEEDLE_EFFECT => {
            two_to_five_attacks_effect(gb);
            Ok(())
        }
        CHARGE_EFFECT | FLY_EFFECT => charge_effect(gb).await,
        TRAPPING_EFFECT => {
            trapping_effect(gb);
            Ok(())
        }
        RAGE_EFFECT => {
            rage_effect(gb);
            Ok(())
        }
        MIMIC_EFFECT => mimic_effect(gb).await,
        TRANSFORM_EFFECT => {
            gb.port.log("[R15] Transform — kolejny etap");
            Ok(())
        }
        _ => {
            // `NULL` w `MoveEffectPointerTable` (Mirror Move, Swift, Super Fang…) — te efekty omijają
            // `JumpMoveEffect` (listy `SpecialEffects`); na sprzęcie skok pod $0000.
            gb.port.log(&format!(
                "efekt ruchu {effect:#04X} bez procedury (NULL) — pominięty"
            ));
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
/// Minimize z Substitute (`HideSubstituteShowMonAnim`, `ReshowSubstituteAnim`) — R15 (zapis w konsoli).
///
/// # Errors
/// Soft reset w tekstach.
pub(crate) async fn stat_modifier_up_effect(gb: &mut Gb) -> GameResult {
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
    let substitute = id == MINIMIZE
        && gb.r8(if enemy {
            W_ENEMY_BATTLE_STATUS2
        } else {
            W_PLAYER_BATTLE_STATUS2
        }) & (1 << HAS_SUBSTITUTE_UP)
            != 0;
    if substitute {
        gb.port
            .log("[R15] Minimize z Substitute (HideSubstituteShowMonAnim) — kolejny etap");
    }
    play_current_move_animation(gb, false).await;
    if id == MINIMIZE {
        gb.w8(
            if enemy {
                W_ENEMY_MON_MINIMIZED
            } else {
                W_PLAYER_MON_MINIMIZED
            },
            1,
        );
        if substitute {
            gb.port
                .log("[R15] Minimize z Substitute (ReshowSubstituteAnim) — kolejny etap");
        }
    }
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
pub(crate) async fn play_battle_animation(gb: &mut Gb, id: u8) {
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

/// Atakujący (Explosion, Selfdestruct) traci całe HP i status, Leech Seed znika.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `ExplodeEffect` (`.faintUser`).
fn explode_effect(gb: &mut Gb) {
    let (hp, status2) = if enemy_turn(gb) {
        (crate::ram::W_ENEMY_MON_HP, W_ENEMY_BATTLE_STATUS2)
    } else {
        (crate::ram::W_BATTLE_MON_HP, W_PLAYER_BATTLE_STATUS2)
    };
    gb.w16be(hp, 0);
    gb.w8(hp + 3, 0);
    let value = gb.r8(status2) & !(1 << SEEDED);
    gb.w8(status2, value);
}

/// Wzdrygnięcie celu (10% albo 30%, nie przez Substitute); kasuje też ładowanie Hyper Beam celu.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `FlinchSideEffect` (`.flinchSideEffect`, `.gotEffectChance`), `ClearHyperBeam`.
fn flinch_side_effect(gb: &mut Gb) {
    if target_has_substitute(gb) {
        return;
    }
    let status1 = if enemy_turn(gb) {
        W_PLAYER_BATTLE_STATUS1
    } else {
        W_ENEMY_BATTLE_STATUS1
    };
    let chance = if move_effect(gb) == FLINCH_SIDE_EFFECT1 {
        PERCENT_10 + 1
    } else {
        PERCENT_30 + 1
    };
    if battle_random(gb) >= chance {
        return;
    }
    let value = gb.r8(status1) | 1 << FLINCHED;
    gb.w8(status1, value);
    clear_hyper_beam(gb);
}

/// Hyper Beam: atakujący musi w następnej turze ładować (`NEEDS_TO_RECHARGE`).
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `HyperBeamEffect`.
fn hyper_beam_effect(gb: &mut Gb) {
    let status2 = if enemy_turn(gb) {
        W_ENEMY_BATTLE_STATUS2
    } else {
        W_PLAYER_BATTLE_STATUS2
    };
    let value = gb.r8(status2) | 1 << NEEDS_TO_RECHARGE;
    gb.w8(status2, value);
}

/// Splash: animacja i „No effect!”.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `SplashEffect`, `PrintNoEffectText`.
///
/// # Errors
/// Soft reset w tekście.
async fn splash_effect(gb: &mut Gb) -> GameResult {
    play_current_move_animation(gb, false).await;
    print_far(gb, &["_NoEffectText"]).await
}

/// Blokuje losowy ruch celu na 1–8 tur (`w…DisabledMove`: numer w górnej połowie, licznik w dolnej); cel z już
/// zablokowanym ruchem albo chybienie — „But it failed!”.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `DisableEffect` (`.disableEffect`, `.pickMoveToDisable`, `.enemyTurn`,
/// `.playerTurnNotLinkBattle`, `.printDisableText`, `.moveMissedPopHL`, `.moveMissed`), `MoveWasDisabledText`.
///
/// # Zgodność ze sprzętem
/// Przeciwnik losuje tylko ruchy Pokémona gracza z PP > 0 (przy braku PP — porażka); gracz w walce bez kabla losuje
/// spośród wszystkich ruchów przeciwnika (dziki ma nieskończone PP) — jak w oryginale.
///
/// # Errors
/// Soft reset w tekście.
async fn disable_effect(gb: &mut Gb) -> GameResult {
    use crate::ram::{
        W_BATTLE_MON_MOVES, W_BATTLE_MON_PP, W_ENEMY_DISABLED_MOVE, W_ENEMY_DISABLED_MOVE_NUMBER,
        W_ENEMY_MON_MOVES, W_ENEMY_MON_PP, W_PLAYER_DISABLED_MOVE, W_PLAYER_DISABLED_MOVE_NUMBER,
    };
    crate::engine::battle::core::turn::move_hit_test(gb);
    if gb.r8(W_MOVE_MISSED) != 0 {
        return print_but_it_failed_text(gb).await;
    }
    let enemy = enemy_turn(gb);
    let (disabled, moves) = if enemy {
        (W_PLAYER_DISABLED_MOVE, W_BATTLE_MON_MOVES)
    } else {
        (W_ENEMY_DISABLED_MOVE, W_ENEMY_MON_MOVES)
    };
    if gb.r8(disabled) != 0 {
        return print_but_it_failed_text(gb).await;
    }
    let pp = if enemy {
        Some(W_BATTLE_MON_PP)
    } else if gb.wram.link_state == LINK_STATE_BATTLING {
        Some(W_ENEMY_MON_PP)
    } else {
        None
    };
    let (slot, id) = loop {
        let c = battle_random(gb) & 3;
        let id = gb.r8(moves + u16::from(c));
        if id == 0 {
            continue;
        }
        if let Some(pp) = pp {
            let any = (0..4).fold(0, |a, i| a | gb.r8(pp + i)) & PP_MASK;
            if any == 0 {
                return print_but_it_failed_text(gb).await;
            }
            if gb.r8(pp + u16::from(c)) == 0 {
                continue;
            }
        }
        break (c, id);
    };
    gb.w8(W_NAMED_OBJECT_INDEX, id);
    let turns = (battle_random(gb) & 7) + 1;
    gb.w8(disabled, ((slot + 1) << 4).wrapping_add(turns));
    play_current_move_animation(gb, true).await;
    gb.w8(
        if enemy {
            W_PLAYER_DISABLED_MOVE_NUMBER
        } else {
            W_ENEMY_DISABLED_MOVE_NUMBER
        },
        id,
    );
    crate::engine::battle::core::turn::get_move_name(gb, id);
    print_far(gb, &["_MoveWasDisabledText"]).await
}

/// MIMIC: po 50 klatkach i teście celności ruch celu zastępuje MIMIC w ruchach atakującego (do końca walki;
/// PP bez zmian) — gracz wybiera go z menu ruchów przeciwnika („WHICH TECHNIQUE?”), przeciwnik i gracz w walce
/// przez kabel losują; potem animacja i „<USER> learned <ruch>!”. Chybienie albo cel w Fly/Dig — „But, it failed!”.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `MimicEffect` (`.enemyTurn`, `.getRandomMove`, `.letPlayerChooseMove`,
/// `.playerTurn`, `.mimicMissed`), `MimicLearnedMoveText`; `engine/battle/core.asm` → `MoveSelectionMenu`
/// (`wMoveMenuType` = 1).
///
/// # Zgodność ze sprzętem
/// Gracz: MIMIC zastępuje ruch w miejscu `wCurrentMenuItem` sprzed menu (zapamiętanym przez `push af`), przeciwnik
/// — w `wEnemyMoveListIndex`; nietykalność celu sprawdzana dopiero po teście celności — jak w oryginale.
///
/// # Errors
/// Soft reset w menu i tekstach.
async fn mimic_effect(gb: &mut Gb) -> GameResult {
    use crate::ram::{W_BATTLE_MON_MOVES, W_ENEMY_MON_MOVES, W_MOVE_MENU_TYPE, W_PLAYER_MOVE_LIST_INDEX};
    /// `wEnemyMoveListIndex`.
    const W_ENEMY_MOVE_LIST_INDEX: u16 = 0xCCE2;
    /// `INVULNERABLE` (`w…BattleStatus1`).
    const INVULNERABLE: u8 = 6;
    delay_frames(gb, 50).await;
    crate::engine::battle::core::turn::move_hit_test(gb);
    if gb.r8(W_MOVE_MISSED) != 0 {
        return print_but_it_failed_text(gb).await;
    }
    let enemy = enemy_turn(gb);
    let (id, moves, slot) = if !enemy && gb.wram.link_state != LINK_STATE_BATTLING {
        // .letPlayerChooseMove
        if gb.r8(W_ENEMY_BATTLE_STATUS1) & (1 << INVULNERABLE) != 0 {
            return print_but_it_failed_text(gb).await;
        }
        let saved = gb.wram.current_menu_item;
        gb.w8(W_MOVE_MENU_TYPE, 1);
        crate::engine::battle::core::turn::move_selection_menu(gb).await?;
        crate::home::copy2::load_screen_tiles_from_buffer1(gb);
        let item = gb.wram.current_menu_item;
        let id = gb.r8(W_ENEMY_MON_MOVES.wrapping_add(u16::from(item)));
        (id, W_BATTLE_MON_MOVES, saved)
    } else {
        // Cel: przy ruchu przeciwnika — Pokémon gracza, przez kabel — przeciwnik.
        let (source, status1) = if enemy {
            (W_BATTLE_MON_MOVES, W_PLAYER_BATTLE_STATUS1)
        } else {
            (W_ENEMY_MON_MOVES, W_ENEMY_BATTLE_STATUS1)
        };
        if gb.r8(status1) & (1 << INVULNERABLE) != 0 {
            return print_but_it_failed_text(gb).await;
        }
        let id = loop {
            let c = battle_random(gb) & 3;
            let id = gb.r8(source + u16::from(c));
            if id != 0 {
                break id;
            }
        };
        if enemy {
            (id, W_ENEMY_MON_MOVES, gb.r8(W_ENEMY_MOVE_LIST_INDEX))
        } else {
            (id, W_BATTLE_MON_MOVES, gb.r8(W_PLAYER_MOVE_LIST_INDEX))
        }
    };
    gb.w8(moves.wrapping_add(u16::from(slot)), id);
    gb.w8(W_NAMED_OBJECT_INDEX, id);
    crate::engine::battle::core::turn::get_move_name(gb, id);
    play_current_move_animation(gb, false).await;
    print_far(gb, &["_MimicLearnedMoveText"]).await
}

/// Teleport, Roar i Whirlwind: w dzikiej walce ucieczka, gdy atakujący ma poziom ≥ celu albo los z 0…(suma poziomów)
/// ≥ poziom celu / 4; inaczej 50 klatek i „But it failed!” (Teleport) albo „didn't affect” (Roar, Whirlwind);
/// w walce z trenerem — „is unaffected!” / „But it failed!”.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `SwitchAndTeleportEffect` (`.rejectionSampleLoop1/2`,
/// `.playerMoveWasSuccessful`, `.enemyMoveWasSuccessful`, `.notWildBattle1/2`, `.playAnimAndPrintText`),
/// `RanFromBattleText`, `RanAwayScaredText`, `WasBlownAwayText`.
///
/// # Errors
/// Soft reset w tekstach.
async fn switch_and_teleport_effect(gb: &mut Gb) -> GameResult {
    use crate::engine::battle::consts::{ROAR, TELEPORT};
    use crate::ram::{W_BATTLE_MON_LEVEL, W_CUR_ENEMY_LEVEL, W_ESCAPED_FROM_BATTLE, W_IS_IN_BATTLE};
    let enemy = enemy_turn(gb);
    let id = gb.r8(if enemy {
        W_ENEMY_MOVE_NUM
    } else {
        W_PLAYER_MOVE_NUM
    });
    if gb.r8(W_IS_IN_BATTLE) != 1 {
        delay_frames(gb, 50).await;
        if id != TELEPORT {
            return print_far(gb, &["_IsUnaffectedText"]).await;
        }
        return if enemy {
            move_missed(gb, false).await
        } else {
            print_but_it_failed_text(gb).await
        };
    }
    let (own, other) = if enemy {
        (gb.r8(W_CUR_ENEMY_LEVEL), gb.r8(W_BATTLE_MON_LEVEL))
    } else {
        (gb.r8(W_BATTLE_MON_LEVEL), gb.r8(W_CUR_ENEMY_LEVEL))
    };
    if own < other {
        let c = own.wrapping_add(other).wrapping_add(1);
        let r = loop {
            let r = battle_random(gb);
            if r < c {
                break r;
            }
        };
        if r < other >> 2 {
            delay_frames(gb, 50).await;
            if id != TELEPORT {
                return print_didnt_affect_text(gb).await;
            }
            return print_but_it_failed_text(gb).await;
        }
    }
    crate::engine::battle::core::read_player_mon_cur_hp_and_status(gb);
    gb.w8(W_ANIMATION_TYPE, 0);
    gb.w8(W_ESCAPED_FROM_BATTLE, 1);
    play_battle_animation(gb, id).await;
    delay_frames(gb, 20).await;
    let text = match id {
        TELEPORT => "_RanFromBattleText",
        ROAR => "_RanAwayScaredText",
        _ => "_WasBlownAwayText",
    };
    print_far(gb, &[text]).await
}

/// Adresy `w…BattleStatus1` i `w…NumAttacksLeft` strony, której jest tura.
fn own_status1_and_attacks_left(gb: &Gb) -> (u16, u16) {
    if enemy_turn(gb) {
        (W_ENEMY_BATTLE_STATUS1, crate::ram::W_ENEMY_NUM_ATTACKS_LEFT)
    } else {
        (W_PLAYER_BATTLE_STATUS1, crate::ram::W_PLAYER_NUM_ATTACKS_LEFT)
    }
}

/// Bide: atakujący gromadzi energię (`STORING_ENERGY`) przez 2–3 tury; zeruje sumę obrażeń i efekty ruchów obu
/// stron, animacja `XSTATITEM_ANIM` (+ `hWhoseTurn`) z potrząsaniem.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `BideEffect` (`.bideEffect`), `PlayBattleAnimation2`.
///
/// # Zgodność ze sprzętem
/// Zeruje `wPlayerMoveEffect` i `wEnemyMoveEffect` niezależnie od tury — jak w oryginale.
async fn bide_effect(gb: &mut Gb) {
    let (status1, attacks_left) = own_status1_and_attacks_left(gb);
    let accumulated = if enemy_turn(gb) {
        crate::ram::W_ENEMY_BIDE_ACCUMULATED_DAMAGE
    } else {
        crate::ram::W_PLAYER_BIDE_ACCUMULATED_DAMAGE
    };
    let value = gb.r8(status1) | 1 << STORING_ENERGY;
    gb.w8(status1, value);
    gb.w16be(accumulated, 0);
    gb.w8(W_PLAYER_MOVE_NUM + 1, 0);
    gb.w8(W_ENEMY_MOVE_NUM + 1, 0);
    let turns = (battle_random(gb) & 1) + 2;
    gb.w8(attacks_left, turns);
    let id = XSTATITEM_ANIM.wrapping_add(gb.r8(H_WHOSE_TURN));
    play_battle_animation2(gb, id).await;
}

/// Thrash / Petal Dance: atakujący szaleje (`THRASHING_ABOUT`) jeszcze 2–3 tury; animacja `SHRINKING_SQUARE_ANIM`
/// (+ `hWhoseTurn`) z potrząsaniem.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `ThrashPetalDanceEffect`, `PlayBattleAnimation2`.
async fn thrash_petal_dance_effect(gb: &mut Gb) {
    let (status1, attacks_left) = own_status1_and_attacks_left(gb);
    let value = gb.r8(status1) | 1 << THRASHING_ABOUT;
    gb.w8(status1, value);
    let turns = (battle_random(gb) & 1) + 2;
    gb.w8(attacks_left, turns);
    let id = SHRINKING_SQUARE_ANIM.wrapping_add(gb.r8(H_WHOSE_TURN));
    play_battle_animation2(gb, id).await;
}

/// 2–5 losowań liczby trafień (3/8 na 2 i 3, 1/8 na 4 i 5): `(Random & 3)`, a przy wyniku ≥ 2 drugie losowanie.
fn two_to_five_roll(gb: &mut Gb) -> u8 {
    let mut a = battle_random(gb) & 3;
    if a >= 2 {
        a = battle_random(gb) & 3;
    }
    a
}

/// Ataki wielokrotne: ustawia `ATTACKING_MULTIPLE_TIMES` i liczbę trafień (Double Kick 2, Twineedle 2 z efektem
/// zmienionym na trucizny 20%, pozostałe 2–5) w `w…NumAttacksLeft` i `w…NumHits`; przy kolejnych trafieniach nic.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `TwoToFiveAttacksEffect` (`.setNumberOfHits`, `.gotNumHits`,
/// `.saveNumberOfHits`, `.twineedle`).
fn two_to_five_attacks_effect(gb: &mut Gb) {
    let (status1, attacks_left) = own_status1_and_attacks_left(gb);
    let (hits, effect_addr) = if enemy_turn(gb) {
        (crate::ram::W_ENEMY_NUM_HITS, W_ENEMY_MOVE_NUM + 1)
    } else {
        (crate::ram::W_PLAYER_NUM_HITS, W_PLAYER_MOVE_NUM + 1)
    };
    if gb.r8(status1) & (1 << ATTACKING_MULTIPLE_TIMES) != 0 {
        return;
    }
    let value = gb.r8(status1) | 1 << ATTACKING_MULTIPLE_TIMES;
    gb.w8(status1, value);
    let count = match gb.r8(effect_addr) {
        TWINEEDLE_EFFECT => {
            gb.w8(effect_addr, POISON_SIDE_EFFECT1);
            2
        }
        ATTACK_TWICE_EFFECT => 2,
        _ => two_to_five_roll(gb) + 2,
    };
    gb.w8(attacks_left, count);
    gb.w8(hits, count);
}

/// Ruchy dwuturowe, tura 1: `CHARGING_UP` (Fly i Dig także `INVULNERABLE`), animacja (`XSTATITEM_ANIM` gracza,
/// `XSTATITEM_DUPLICATE_ANIM` przeciwnika, Fly — `TELEPORT`, Dig — `SLIDE_DOWN_ANIM`), `wChargeMoveNum` i tekst
/// „<USER> made a whirlwind! / took in sunlight! / lowered its head! / is glowing! / flew up high! / dug a hole!”.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `ChargeEffect` (`.chargeEffect`, `.notFly`, `.notDigOrFly`),
/// `ChargeMoveEffectText` (`text_asm`, `.gotText`), `PlayBattleAnimation`.
///
/// # Zgodność ze sprzętem
/// Tekst wybiera numer ruchu; ruch spoza listy (nie występuje w danych) dostaje tekst Dig — jak `.gotText`.
///
/// # Errors
/// Soft reset w tekście.
async fn charge_effect(gb: &mut Gb) -> GameResult {
    let enemy = enemy_turn(gb);
    let (status1, move_num) = if enemy {
        (W_ENEMY_BATTLE_STATUS1, W_ENEMY_MOVE_NUM)
    } else {
        (W_PLAYER_BATTLE_STATUS1, W_PLAYER_MOVE_NUM)
    };
    let mut animation = if enemy {
        XSTATITEM_DUPLICATE_ANIM
    } else {
        XSTATITEM_ANIM
    };
    let mut value = gb.r8(status1) | 1 << CHARGING_UP;
    if gb.r8(move_num + 1) == FLY_EFFECT {
        value |= 1 << INVULNERABLE;
        animation = TELEPORT;
    }
    let id = gb.r8(move_num);
    if id == DIG {
        value |= 1 << INVULNERABLE;
        animation = SLIDE_DOWN_ANIM;
    }
    gb.w8(status1, value);
    gb.w8(W_ANIMATION_TYPE, 0);
    play_battle_animation(gb, animation).await;
    gb.w8(crate::ram::W_CHARGE_MOVE_NUM, id);
    let text = match id {
        RAZOR_WIND => "_MadeWhirlwindText",
        SOLARBEAM => "_TookInSunlightText",
        SKULL_BASH => "_LoweredItsHeadText",
        SKY_ATTACK => "_SkyAttackGlowingText",
        FLY => "_FlewUpHighText",
        _ => "_DugAHoleText",
    };
    print_far(gb, &["_ChargeMoveEffectText", text]).await
}

/// Ruchy wiążące (Wrap, Bind, Fire Spin, Clamp): `USING_TRAPPING_MOVE` i licznik 1–4 dalszych tur (łącznie 2–5
/// ataków, 3/8 na 2 i 3, 1/8 na 4 i 5); cel nie musi już ładować Hyper Beam. Przy trwającym wiązaniu nic.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `TrappingEffect` (`.trappingEffect`, `.setTrappingCounter`), `ClearHyperBeam`.
///
/// # Zgodność ze sprzętem
/// Efekt działa przed testem celności — chybiony ruch też kasuje ładowanie Hyper Beam celu (jak w oryginale).
fn trapping_effect(gb: &mut Gb) {
    let (status1, attacks_left) = own_status1_and_attacks_left(gb);
    if gb.r8(status1) & (1 << USING_TRAPPING_MOVE) != 0 {
        return;
    }
    clear_hyper_beam(gb);
    let value = gb.r8(status1) | 1 << USING_TRAPPING_MOVE;
    gb.w8(status1, value);
    let count = two_to_five_roll(gb) + 1;
    gb.w8(attacks_left, count);
}

/// Rage: atakujący wpada w szał (`USING_RAGE`) do końca walki.
///
/// # Źródło asm
/// `engine/battle/effects.asm` → `RageEffect`.
fn rage_effect(gb: &mut Gb) {
    let status2 = if enemy_turn(gb) {
        W_ENEMY_BATTLE_STATUS2
    } else {
        W_PLAYER_BATTLE_STATUS2
    };
    let value = gb.r8(status2) | 1 << USING_RAGE;
    gb.w8(status2, value);
}
