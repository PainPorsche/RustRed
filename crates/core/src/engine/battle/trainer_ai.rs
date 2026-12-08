//! `engine/battle/trainer_ai.asm`: wybór ruchu trenera i AI klas (przedmioty, zmiana Pokémona) (ETAP R24).

use crate::engine::battle::consts::{
    ATTACK_UP1_EFFECT, ATTACK_UP2_EFFECT, BIDE_EFFECT, DEFENSE_UP1_EFFECT, EFFECT_01, FLY_EFFECT,
    PARALYZE_EFFECT, POISON_EFFECT, SLEEP_EFFECT, SPECIAL_DAMAGE_EFFECT, SPEED_UP1_EFFECT, SUPER_FANG_EFFECT,
    XSTATITEM_DUPLICATE_ANIM,
};
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound_wait_for_current};
use crate::home::random::random_with_carry;
use crate::hw::LINK_STATE_BATTLING;
use crate::mem::Gb;
use crate::ram::{
    W_AI_COUNT, W_AI_ITEM, W_AI_LAYER2_ENCOURAGEMENT, W_BATTLE_MON_STATUS, W_BATTLE_MON_TYPE, W_BUFFER,
    W_ENEMY_BATTLE_STATUS2, W_ENEMY_BATTLE_STATUS3, W_ENEMY_DISABLED_MOVE, W_ENEMY_MON_HP,
    W_ENEMY_MON_MAX_HP, W_ENEMY_MON_MOVES, W_ENEMY_MON_PARTY_POS, W_ENEMY_MON_STATUS, W_ENEMY_MON1_HP,
    W_ENEMY_MOVE_EFFECT, W_ENEMY_MOVE_NUM, W_ENEMY_MOVE_POWER, W_ENEMY_MOVE_TYPE, W_ENEMY_PARTY_COUNT,
    W_FIRST_MONS_NOT_OUT_YET, W_HP_BAR_MAX_HP, W_HP_BAR_NEW_HP, W_HP_BAR_OLD_HP, W_HP_BAR_TYPE,
    W_IS_IN_BATTLE, W_TRAINER_CLASS, W_TYPE_EFFECTIVENESS,
};

/// `NUM_MOVES`.
const NUM_MOVES: u16 = 4;
/// `PARTYMON_STRUCT_LENGTH`.
const PARTYMON_STRUCT_LENGTH: u16 = 44;
/// `MON_STATUS` − `MON_HP` (pozycja statusu względem HP w strukturze drużyny).
const MON_STATUS_FROM_HP: u16 = 3;
/// Przedmioty AI (`constants/item_constants.asm`).
const FULL_RESTORE: u8 = 0x10;
/// `HYPER_POTION`.
const HYPER_POTION: u8 = 0x12;
/// `SUPER_POTION`.
const SUPER_POTION: u8 = 0x13;
/// `POTION`.
const POTION: u8 = 0x14;
/// `FULL_HEAL`.
const FULL_HEAL: u8 = 0x34;
/// `GUARD_SPEC`.
const GUARD_SPEC: u8 = 0x37;
/// `X_ATTACK`.
const X_ATTACK: u8 = 0x41;
/// `X_DEFEND`.
const X_DEFEND: u8 = 0x42;
/// `X_SPEED`.
const X_SPEED: u8 = 0x43;
/// `wEnemyBattleStatus2`, bit `PROTECTED_BY_MIST`.
const PROTECTED_BY_MIST: u8 = 1;
/// `wEnemyBattleStatus3`, bit `BADLY_POISONED`.
const BADLY_POISONED: u8 = 0;

/// Zestaw ruchów, z którego trener losuje: adres `wBuffer` (ruchy o najniższej ocenie, reszta 0) albo
/// `wEnemyMonMoves`, gdy klasa nie ma modyfikacji.
///
/// # Źródło asm
/// `engine/battle/trainer_ai.asm` → `AIEnemyTrainerChooseMoves` (ocena $A, zablokowany ruch $50,
/// `TrainerClassMoveChoiceModifications`, `.loopFindMinimumEntries`, `.loopUndoPartialIteration`,
/// `.filterMinimalEntries`), `AIMoveChoiceModification1`–`4`, `ReadMove`.
///
/// # Zgodność ze sprzętem
/// `ReadMove` zostawia w `wEnemyMoveNum`… dane ostatnio ocenianego ruchu (jak w asm).
#[must_use]
pub fn ai_enemy_trainer_choose_moves(gb: &mut Gb) -> u16 {
    gb.fill_mem(W_BUFFER, NUM_MOVES, 0x0A);
    let disabled = gb.r8(W_ENEMY_DISABLED_MOVE) >> 4;
    if disabled != 0 {
        gb.w8(W_BUFFER + u16::from(disabled - 1), 0x50);
    }
    let class = gb.r8(W_TRAINER_CLASS);
    let choices = gb
        .data
        .battle
        .trainers
        .move_choices
        .get(usize::from(class.wrapping_sub(1)))
        .cloned()
        .unwrap_or_default();
    if choices.is_empty() {
        return W_ENEMY_MON_MOVES;
    }
    for choice in choices {
        match choice {
            1 => ai_move_choice_modification1(gb),
            2 => ai_move_choice_modification2(gb),
            3 => ai_move_choice_modification3(gb),
            _ => {}
        }
    }
    // .loopFindMinimumEntries: wszystkie oceny maleją po kolei, aż któraś dojdzie do zera.
    let mut found = None;
    'outer: for _ in 0..1024 {
        for i in 0..NUM_MOVES {
            if gb.r8(W_ENEMY_MON_MOVES + i) == 0 {
                continue 'outer;
            }
            let value = gb.r8(W_BUFFER + i).wrapping_sub(1);
            gb.w8(W_BUFFER + i, value);
            if value == 0 {
                found = Some(i);
                break 'outer;
            }
        }
    }
    if let Some(i) = found {
        // .loopUndoPartialIteration: cofnięcie niedokończonego obrotu (pozycje i … 0).
        for j in (0..=i).rev() {
            let value = gb.r8(W_BUFFER + j).wrapping_add(1);
            gb.w8(W_BUFFER + j, value);
        }
    }
    for i in 0..NUM_MOVES {
        let id = gb.r8(W_ENEMY_MON_MOVES + i);
        if id == 0 {
            gb.w8(W_BUFFER + i, 0);
        }
        let value = if gb.r8(W_BUFFER + i) == 1 { id } else { 0 };
        gb.w8(W_BUFFER + i, value);
    }
    W_BUFFER
}

/// `ReadMove`: dane ruchu `id` z `Moves` do `wEnemyMoveNum` (6 bajtów).
fn read_move(gb: &mut Gb, id: u8) {
    let data = gb
        .data
        .pokemon
        .moves
        .get(usize::from(id.wrapping_sub(1)))
        .copied()
        .unwrap_or_default();
    gb.copy_bytes_to(W_ENEMY_MOVE_NUM, &data);
}

/// `AIMoveChoiceModification1`: zniechęca (+5) do ruchów tylko ze statusem, gdy Pokémon gracza ma już status.
fn ai_move_choice_modification1(gb: &mut Gb) {
    if gb.r8(W_BATTLE_MON_STATUS) == 0 {
        return;
    }
    for i in 0..NUM_MOVES {
        let id = gb.r8(W_ENEMY_MON_MOVES + i);
        if id == 0 {
            return;
        }
        read_move(gb, id);
        if gb.r8(W_ENEMY_MOVE_POWER) != 0 {
            continue;
        }
        let effect = gb.r8(W_ENEMY_MOVE_EFFECT);
        if [EFFECT_01, SLEEP_EFFECT, POISON_EFFECT, PARALYZE_EFFECT].contains(&effect) {
            let value = gb.r8(W_BUFFER + i).wrapping_add(5);
            gb.w8(W_BUFFER + i, value);
        }
    }
}

/// `AIMoveChoiceModification2`: przy `wAILayer2Encouragement` = 1 lekko zachęca (−1) do ruchów zmieniających
/// statystyki i podobnych efektów.
fn ai_move_choice_modification2(gb: &mut Gb) {
    if gb.r8(W_AI_LAYER2_ENCOURAGEMENT) != 1 {
        return;
    }
    for i in 0..NUM_MOVES {
        let id = gb.r8(W_ENEMY_MON_MOVES + i);
        if id == 0 {
            return;
        }
        read_move(gb, id);
        let effect = gb.r8(W_ENEMY_MOVE_EFFECT);
        if (ATTACK_UP1_EFFECT..BIDE_EFFECT).contains(&effect)
            || (ATTACK_UP2_EFFECT..POISON_EFFECT).contains(&effect)
        {
            let value = gb.r8(W_BUFFER + i).wrapping_sub(1);
            gb.w8(W_BUFFER + i, value);
        }
    }
}

/// `AIMoveChoiceModification3`: zachęca do ruchów skutecznych, zniechęca do mało skutecznych, gdy jest lepszy ruch
/// (Super Fang, obrażenia stałe, Fly albo ruch zadający obrażenia innego typu).
fn ai_move_choice_modification3(gb: &mut Gb) {
    for i in 0..NUM_MOVES {
        let id = gb.r8(W_ENEMY_MON_MOVES + i);
        if id == 0 {
            return;
        }
        read_move(gb, id);
        ai_get_type_effectiveness(gb);
        let effectiveness = gb.r8(W_TYPE_EFFECTIVENESS);
        if effectiveness == 0x10 {
            continue;
        }
        if effectiveness > 0x10 {
            let value = gb.r8(W_BUFFER + i).wrapping_sub(1);
            gb.w8(W_BUFFER + i, value);
            continue;
        }
        let move_type = gb.r8(W_ENEMY_MOVE_TYPE);
        let mut better = 0_u8;
        for j in 0..NUM_MOVES {
            let other = gb.r8(W_ENEMY_MON_MOVES + j);
            if other == 0 {
                break;
            }
            read_move(gb, other);
            let effect = gb.r8(W_ENEMY_MOVE_EFFECT);
            if [SUPER_FANG_EFFECT, SPECIAL_DAMAGE_EFFECT, FLY_EFFECT].contains(&effect) {
                better = effect;
                break;
            }
            let power = gb.r8(W_ENEMY_MOVE_POWER);
            if gb.r8(W_ENEMY_MOVE_TYPE) != move_type && power != 0 {
                better = power;
                break;
            }
        }
        if better != 0 {
            let value = gb.r8(W_BUFFER + i).wrapping_add(1);
            gb.w8(W_BUFFER + i, value);
        }
    }
}

/// Skuteczność typu ruchu przeciwnika wobec Pokémona gracza (pierwsza pasująca para z `TypeEffects`; domyślnie
/// $10 — błąd oryginału, powinno być `EFFECTIVE`).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `AIGetTypeEffectiveness`.
fn ai_get_type_effectiveness(gb: &mut Gb) {
    let attack = gb.r8(W_ENEMY_MOVE_TYPE);
    let (type1, type2) = (gb.r8(W_BATTLE_MON_TYPE), gb.r8(W_BATTLE_MON_TYPE + 1));
    gb.w8(W_TYPE_EFFECTIVENESS, 0x10);
    if let Some(entry) = gb
        .data
        .battle
        .type_effects
        .iter()
        .find(|e| e[0] == attack && (e[1] == type1 || e[1] == type2))
    {
        let value = entry[2];
        gb.w8(W_TYPE_EFFECTIVENESS, value);
    }
}

/// AI trenera przed jego ruchem: z prawdopodobieństwem klasy używa przedmiotu albo zmienia Pokémona (najwyżej
/// `wAICount` razy na Pokémona); `true` = akcja zużyła turę (flaga C).
///
/// # Źródło asm
/// `engine/battle/trainer_ai.asm` → `TrainerAI` (`TrainerAIPointers`: przy `wAICount` = $FF licznik z tabeli,
/// `call Random`, `jp hl`), procedury klas (`JugglerAI` … `LanceAI`, `GenericAI`).
///
/// # Errors
/// Soft reset w tekstach.
pub async fn trainer_ai(gb: &mut Gb) -> GameResult<bool> {
    if gb.r8(W_IS_IN_BATTLE) == 1 || gb.wram.link_state == LINK_STATE_BATTLING {
        return Ok(false);
    }
    let class = gb.r8(W_TRAINER_CLASS);
    let (count, routine) = gb
        .data
        .battle
        .trainers
        .ai
        .get(usize::from(class.wrapping_sub(1)))
        .cloned()
        .unwrap_or((0, String::new()));
    let ai_count = gb.r8(W_AI_COUNT);
    if ai_count == 0 {
        return Ok(false);
    }
    if ai_count == 0xFF {
        gb.w8(W_AI_COUNT, count);
    }
    let (a, _) = random_with_carry(gb, false);
    let percent = |p: u16| u8::try_from(p * 255 / 100).unwrap_or(0);
    match routine.as_str() {
        "JugglerAI" if a < percent(25) + 1 => ai_switch_if_enough_mons(gb).await,
        "BlackbeltAI" if a < percent(13) - 1 => ai_increase_stat(gb, X_ATTACK, ATTACK_UP1_EFFECT).await,
        "GiovanniAI" if a < percent(25) + 1 => ai_use_guard_spec(gb).await,
        "CooltrainerMAI" | "KogaAI" if a < percent(25) + 1 => {
            ai_increase_stat(gb, X_ATTACK, ATTACK_UP1_EFFECT).await
        }
        "CooltrainerFAI" => {
            // Zamierzone 25% nie działa (`ret nc` zakomentowane w oryginale).
            if ai_check_if_hp_below_fraction(gb, 10) {
                return ai_recover_hp(gb, HYPER_POTION, 200).await;
            }
            if !ai_check_if_hp_below_fraction(gb, 5) {
                return Ok(false);
            }
            ai_switch_if_enough_mons(gb).await
        }
        "BrockAI" => {
            if gb.r8(W_ENEMY_MON_STATUS) == 0 {
                return Ok(false);
            }
            ai_use_full_heal(gb).await
        }
        "MistyAI" | "BrunoAI" if a < percent(25) + 1 => {
            ai_increase_stat(gb, X_DEFEND, DEFENSE_UP1_EFFECT).await
        }
        "LtSurgeAI" if a < percent(25) + 1 => ai_increase_stat(gb, X_SPEED, SPEED_UP1_EFFECT).await,
        "ErikaAI" if a < percent(50) + 1 => hp_below_then(gb, 10, SUPER_POTION, 50).await,
        "BlaineAI" if a < percent(25) + 1 => ai_recover_hp(gb, SUPER_POTION, 50).await,
        "SabrinaAI" if a < percent(25) + 1 => hp_below_then(gb, 10, HYPER_POTION, 200).await,
        "Rival2AI" if a < percent(13) - 1 => hp_below_then(gb, 5, POTION, 20).await,
        "Rival3AI" if a < percent(13) - 1 => {
            if !ai_check_if_hp_below_fraction(gb, 5) {
                return Ok(false);
            }
            ai_use_full_restore(gb).await
        }
        "LoreleiAI" if a < percent(50) + 1 => hp_below_then(gb, 5, SUPER_POTION, 50).await,
        "AgathaAI" => {
            if a < percent(8) {
                return ai_switch_if_enough_mons(gb).await;
            }
            if a > percent(50) {
                return Ok(false);
            }
            hp_below_then(gb, 4, SUPER_POTION, 50).await
        }
        "LanceAI" if a < percent(50) + 1 => hp_below_then(gb, 5, HYPER_POTION, 200).await,
        _ => Ok(false), // GenericAI i losowanie powyżej progu
    }
}

/// `AICheckIfHPBelowFraction` z `a = fraction`, potem mikstura `item` za `hp`.
async fn hp_below_then(gb: &mut Gb, fraction: u8, item: u8, hp: u8) -> GameResult<bool> {
    if !ai_check_if_hp_below_fraction(gb, fraction) {
        return Ok(false);
    }
    ai_recover_hp(gb, item, hp).await
}

/// `DecrementAICount`: `wAICount` − 1, flaga C.
fn decrement_ai_count(gb: &mut Gb) -> bool {
    let value = gb.r8(W_AI_COUNT).wrapping_sub(1);
    gb.w8(W_AI_COUNT, value);
    true
}

/// `AIUseFullRestore`: leczy status i całe HP (pasek), „X used FULL RESTORE on Y!”.
async fn ai_use_full_restore(gb: &mut Gb) -> GameResult<bool> {
    ai_cure_status(gb);
    gb.w8(W_AI_ITEM, FULL_RESTORE);
    gb.w8(W_HP_BAR_OLD_HP, gb.r8(W_ENEMY_MON_HP + 1));
    gb.w8(W_HP_BAR_OLD_HP + 1, gb.r8(W_ENEMY_MON_HP));
    let (max_lo, max_hi) = (gb.r8(W_ENEMY_MON_MAX_HP + 1), gb.r8(W_ENEMY_MON_MAX_HP));
    gb.w8(W_HP_BAR_NEW_HP, max_lo);
    gb.w8(W_HP_BAR_MAX_HP, max_lo);
    gb.w8(W_ENEMY_MON_HP + 1, max_lo);
    gb.w8(W_HP_BAR_NEW_HP + 1, max_hi);
    gb.w8(W_HP_BAR_MAX_HP + 1, max_hi);
    gb.w8(W_ENEMY_MON_HP, max_hi);
    ai_print_item_use_and_update_hp_bar(gb).await
}

/// `AIRecoverHP`: leczy `hp` (najwyżej do maks.), „X used ITEM on Y!” i pasek HP.
async fn ai_recover_hp(gb: &mut Gb, item: u8, hp: u8) -> GameResult<bool> {
    gb.w8(W_AI_ITEM, item);
    let old = gb.r16be(W_ENEMY_MON_HP);
    let [old_hi, old_lo] = old.to_be_bytes();
    gb.w8(W_HP_BAR_OLD_HP, old_lo);
    gb.w8(W_HP_BAR_OLD_HP + 1, old_hi);
    let new = old.wrapping_add(u16::from(hp));
    let [new_hi, new_lo] = new.to_be_bytes();
    gb.w16be(W_ENEMY_MON_HP, new);
    gb.w8(W_HP_BAR_NEW_HP, new_lo);
    gb.w8(W_HP_BAR_NEW_HP + 1, new_hi);
    let max = gb.r16be(W_ENEMY_MON_MAX_HP);
    let [max_hi, max_lo] = max.to_be_bytes();
    gb.w8(W_HP_BAR_MAX_HP, max_lo);
    gb.w8(W_HP_BAR_MAX_HP + 1, max_hi);
    if max < new {
        gb.w16be(W_ENEMY_MON_HP, max);
        gb.w8(W_HP_BAR_NEW_HP, max_lo);
        gb.w8(W_HP_BAR_NEW_HP + 1, max_hi);
    }
    ai_print_item_use_and_update_hp_bar(gb).await
}

/// `AIPrintItemUseAndUpdateHPBar`: tekst użycia, pasek HP przeciwnika (`UpdateHPBar2` w (2, 2)), `DecrementAICount`.
async fn ai_print_item_use_and_update_hp_bar(gb: &mut Gb) -> GameResult<bool> {
    ai_print_item_use_(gb).await?;
    gb.w8(W_HP_BAR_TYPE, 0);
    crate::engine::gfx::hp_bar::update_hp_bar2(gb, crate::home::text::coord(2, 2)).await;
    Ok(decrement_ai_count(gb))
}

/// `AISwitchIfEnoughMons`: zmiana Pokémona, gdy co najmniej dwa w drużynie przeciwnika mają HP.
async fn ai_switch_if_enough_mons(gb: &mut Gb) -> GameResult<bool> {
    let count = gb.r8(W_ENEMY_PARTY_COUNT);
    let n = if count == 0 { 256 } else { u16::from(count) };
    let alive = (0..n)
        .filter(|i| gb.r16be(W_ENEMY_MON1_HP.wrapping_add(i * PARTYMON_STRUCT_LENGTH)) != 0)
        .count();
    if alive >= 2 {
        return switch_enemy_mon(gb).await;
    }
    Ok(false)
}

/// `SwitchEnemyMon`: HP, pozycja i status do drużyny, „X withdrew Y!”, `EnemySendOut` (z `wFirstMonsNotOutYet`
/// = 1, by gracz nie mógł odpowiedzieć zmianą).
async fn switch_enemy_mon(gb: &mut Gb) -> GameResult<bool> {
    let pos = u16::from(gb.r8(W_ENEMY_MON_PARTY_POS));
    let dest = W_ENEMY_MON1_HP.wrapping_add(pos * PARTYMON_STRUCT_LENGTH);
    gb.copy_mem(W_ENEMY_MON_HP, dest, MON_STATUS_FROM_HP + 1);
    crate::engine::battle::effects::print_far(gb, &["_AIBattleWithdrawText"]).await?;
    gb.w8(W_FIRST_MONS_NOT_OUT_YET, 1);
    Box::pin(crate::engine::battle::core::enemy_send_out(gb)).await?;
    gb.w8(W_FIRST_MONS_NOT_OUT_YET, 0);
    Ok(gb.wram.link_state != LINK_STATE_BATTLING)
}

/// `AIUseFullHeal`: dźwięk, leczenie statusu, „X used FULL HEAL on Y!”.
async fn ai_use_full_heal(gb: &mut Gb) -> GameResult<bool> {
    play_sound_wait_for_current(gb, Sfx::HealAilment).await;
    ai_cure_status(gb);
    ai_print_item_use(gb, FULL_HEAL).await
}

/// `AICureStatus`: status aktywnego Pokémona przeciwnika i jego wpisu w drużynie = 0, bez `BADLY_POISONED`.
fn ai_cure_status(gb: &mut Gb) {
    let pos = u16::from(gb.r8(W_ENEMY_MON_PARTY_POS));
    gb.w8(
        W_ENEMY_MON1_HP.wrapping_add(pos * PARTYMON_STRUCT_LENGTH + MON_STATUS_FROM_HP),
        0,
    );
    gb.w8(W_ENEMY_MON_STATUS, 0);
    let status3 = gb.r8(W_ENEMY_BATTLE_STATUS3) & !(1 << BADLY_POISONED);
    gb.w8(W_ENEMY_BATTLE_STATUS3, status3);
}

/// `AIUseGuardSpec`: dźwięk, `PROTECTED_BY_MIST`, „X used GUARD SPEC. on Y!”.
async fn ai_use_guard_spec(gb: &mut Gb) -> GameResult<bool> {
    play_sound_wait_for_current(gb, Sfx::HealAilment).await;
    let status2 = gb.r8(W_ENEMY_BATTLE_STATUS2) | 1 << PROTECTED_BY_MIST;
    gb.w8(W_ENEMY_BATTLE_STATUS2, status2);
    ai_print_item_use(gb, GUARD_SPEC).await
}

/// `AICheckIfHPBelowFraction`: czy HP przeciwnika < maks. HP / `fraction` (`Divide`, porównanie 16-bitowe).
fn ai_check_if_hp_below_fraction(gb: &Gb, fraction: u8) -> bool {
    let quotient = gb
        .r16be(W_ENEMY_MON_MAX_HP)
        .checked_div(u16::from(fraction))
        .unwrap_or(0);
    gb.r16be(W_ENEMY_MON_HP) < quotient
}

/// `AIIncreaseStat`: „X used ITEM on Y!”, `StatModifierUpEffect` z chwilowym ruchem
/// `XSTATITEM_DUPLICATE_ANIM` i efektem `effect`, `DecrementAICount`.
async fn ai_increase_stat(gb: &mut Gb, item: u8, effect: u8) -> GameResult<bool> {
    gb.w8(W_AI_ITEM, item);
    ai_print_item_use_(gb).await?;
    let (saved_effect, saved_num) = (gb.r8(W_ENEMY_MOVE_EFFECT), gb.r8(W_ENEMY_MOVE_NUM));
    gb.w8(W_ENEMY_MOVE_NUM, XSTATITEM_DUPLICATE_ANIM);
    gb.w8(W_ENEMY_MOVE_EFFECT, effect);
    crate::engine::battle::effects::stat_modifier_up_effect(gb).await?;
    gb.w8(W_ENEMY_MOVE_NUM, saved_num);
    gb.w8(W_ENEMY_MOVE_EFFECT, saved_effect);
    Ok(decrement_ai_count(gb))
}

/// `AIPrintItemUse`: tekst użycia przedmiotu `item` i `DecrementAICount`.
async fn ai_print_item_use(gb: &mut Gb, item: u8) -> GameResult<bool> {
    gb.w8(W_AI_ITEM, item);
    ai_print_item_use_(gb).await?;
    Ok(decrement_ai_count(gb))
}

/// `AIPrintItemUse_`: nazwa `wAIItem` i „X used ITEM on Y!”.
async fn ai_print_item_use_(gb: &mut Gb) -> GameResult {
    gb.wram.pokedex_num = gb.r8(W_AI_ITEM); // wNamedObjectIndex
    crate::home::names::get_item_name(gb);
    crate::engine::battle::effects::print_far(gb, &["_AIBattleUseItemText"]).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::{DivModel, tests::test_data};
    use std::rc::Rc;

    /// Klasa 1 z modyfikacjami `choices` i ruchy przeciwnika `moves`.
    fn gb(choices: Vec<u8>, moves: [u8; 4]) -> Gb {
        let mut data = test_data();
        data.battle.trainers.move_choices = vec![choices];
        let mut gb = Gb::after_init(Rc::default(), Rc::new(data), DivModel::default());
        gb.w8(W_TRAINER_CLASS, 1);
        gb.copy_bytes_to(W_ENEMY_MON_MOVES, &moves);
        gb
    }

    #[test]
    fn klasa_bez_modyfikacji_losuje_z_ruchow_pokemona() {
        let mut gb = gb(vec![], [33, 39, 0, 0]);
        assert_eq!(ai_enemy_trainer_choose_moves(&mut gb), W_ENEMY_MON_MOVES);
    }

    #[test]
    fn rowne_oceny_zostawiaja_wszystkie_ruchy() {
        // Modyfikacja 1 bez statusu gracza nic nie zmienia: ruchy w `wBuffer`, puste sloty = 0.
        let mut gb = gb(vec![1], [33, 39, 0, 0]);
        assert_eq!(ai_enemy_trainer_choose_moves(&mut gb), W_BUFFER);
        let buffer: Vec<u8> = (0..4).map(|i| gb.r8(W_BUFFER + i)).collect();
        assert_eq!(buffer, [33, 39, 0, 0]);
    }

    #[test]
    fn zablokowany_ruch_wypada() {
        let mut gb = gb(vec![1], [33, 39, 45, 0]);
        gb.w8(W_ENEMY_DISABLED_MOVE, 2 << 4);
        let _ = ai_enemy_trainer_choose_moves(&mut gb);
        let buffer: Vec<u8> = (0..4).map(|i| gb.r8(W_BUFFER + i)).collect();
        assert_eq!(buffer, [33, 0, 45, 0]);
    }

    #[test]
    fn hp_ponizej_ulamka() {
        let mut gb = gb(vec![], [1, 0, 0, 0]);
        gb.w16be(W_ENEMY_MON_MAX_HP, 100);
        gb.w16be(W_ENEMY_MON_HP, 19);
        assert!(ai_check_if_hp_below_fraction(&gb, 5));
        gb.w16be(W_ENEMY_MON_HP, 20);
        assert!(!ai_check_if_hp_below_fraction(&gb, 5));
    }
}
