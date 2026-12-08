//! `engine/battle/read_trainer_party.asm`: drużyna trenera z `data/trainers/parties.asm` (ETAP R24).

use crate::engine::battle::get_trainer_name::RIVAL3;
use crate::engine::math::bcd::add_bcd;
use crate::engine::pokemon::add_mon::add_enemy_party_mon;
use crate::hw::OPP_ID_OFFSET;
use crate::mem::Gb;
use crate::ram::{
    W_AMOUNT_MONEY_WON, W_CUR_OPPONENT, W_ENEMY_MONS, W_ENEMY_PARTY_COUNT, W_LONE_ATTACK_NO,
    W_TRAINER_BASE_MONEY, W_TRAINER_NO,
};

/// `ENEMY_PARTY_DATA`.
const ENEMY_PARTY_DATA: u8 = 1;
/// `MON_MOVES` + 2 (trzeci ruch).
const THIRD_MOVE: u16 = 8 + 2;
/// Gatunki starterów: `STARTER1` (CHARMANDER), `STARTER3` (BULBASAUR).
const STARTER1: u8 = 0xB0;
/// `STARTER3`.
const STARTER3: u8 = 0x99;
/// `SKY_ATTACK`.
const SKY_ATTACK: u8 = 0x8F;
/// `MEGA_DRAIN`.
const MEGA_DRAIN: u8 = 0x48;
/// `FIRE_BLAST`.
const FIRE_BLAST: u8 = 0x7E;
/// `BLIZZARD`.
const BLIZZARD: u8 = 0x3B;

/// Drużyna trenera `wCurOpponent` / `wTrainerNo` do `wEnemyMons`, ruchy specjalne i nagroda `wAmountMoneyWon`.
///
/// # Źródło asm
/// `engine/battle/read_trainer_party.asm` → `ReadTrainer` (`.CheckNextTrainer`, `.SkipTrainer`, `.IterateTrainer`,
/// `.LoopTrainerData`, `.SpecialTrainer`, `.AddLoneMove`, `.AddTeamMove`, `.IterateTeamMoves`, `.GiveTeamMoves`,
/// `.ChampionRival`, `.GiveStarterMove`, `.FinishUp`, `.LastLoop`: podstawa × poziom ostatniego Pokémona przez
/// `AddBCDPredef`).
///
/// # Zgodność ze sprzętem
/// Dane wszystkich klas leżą kolejno jak w ROM-ie — numer trenera spoza klasy czyta drużyny następnej klasy.
///
/// # Uproszczenia
/// Walka przez kabel nie istnieje.
pub async fn read_trainer(gb: &mut Gb) {
    gb.w8(W_ENEMY_PARTY_COUNT, 0);
    gb.w8(W_ENEMY_PARTY_COUNT + 1, 0xFF);
    let class = gb.r8(W_CUR_OPPONENT).wrapping_sub(OPP_ID_OFFSET.wrapping_add(1));
    let trainers = &gb.data.battle.trainers;
    let mut at = trainers
        .party_offsets
        .get(usize::from(class))
        .copied()
        .unwrap_or(0);
    let parties = trainers.parties.clone();
    let byte = |i: usize| parties.get(i).copied().unwrap_or(0);
    let mut number = gb.r8(W_TRAINER_NO);
    loop {
        number = number.wrapping_sub(1);
        if number == 0 {
            break;
        }
        // .SkipTrainer
        for _ in 0..parties.len() {
            let b = byte(at);
            at = at.wrapping_add(1);
            if b == 0 {
                break;
            }
        }
    }
    let first = byte(at);
    at = at.wrapping_add(1);
    if first == 0xFF {
        // .SpecialTrainer: poziom i gatunek osobno dla każdego Pokémona.
        loop {
            let level = byte(at);
            at = at.wrapping_add(1);
            if level == 0 {
                break;
            }
            gb.wram.cur_enemy_level = level;
            gb.wram.cur_party_species = byte(at);
            at = at.wrapping_add(1);
            gb.wram.mon_data_location = ENEMY_PARTY_DATA;
            add_enemy_party_mon(gb).await;
        }
        add_special_moves(gb);
    } else {
        gb.wram.cur_enemy_level = first;
        loop {
            let species = byte(at);
            at = at.wrapping_add(1);
            if species == 0 {
                break;
            }
            gb.wram.cur_party_species = species;
            gb.wram.mon_data_location = ENEMY_PARTY_DATA;
            add_enemy_party_mon(gb).await;
        }
    }
    // .FinishUp
    gb.fill_mem(W_AMOUNT_MONEY_WON, 3, 0);
    for _ in 0..gb.wram.cur_enemy_level {
        add_bcd(gb, W_AMOUNT_MONEY_WON + 2, W_TRAINER_BASE_MONEY + 1, 2);
    }
}

/// `.AddLoneMove` / `.AddTeamMove` / `.ChampionRival`: ruch specjalny trzeciego slotu.
fn add_special_moves(gb: &mut Gb) {
    let lone = gb.r8(W_LONE_ATTACK_NO);
    if lone != 0 {
        let entry = gb
            .data
            .battle
            .trainers
            .lone_moves
            .get(usize::from(lone - 1))
            .copied()
            .unwrap_or_default();
        // `AddNTimes` z `a` = numer Pokémona (od 1) — wpis Pokémona o numerze o jeden wyższym niż indeks.
        let at = W_ENEMY_MONS + THIRD_MOVE + u16::from(entry[0]) * 44;
        gb.w8(at, entry[1]);
        return;
    }
    let class = gb.r8(W_CUR_OPPONENT).wrapping_sub(OPP_ID_OFFSET);
    if let Some(entry) = gb
        .data
        .battle
        .trainers
        .team_moves
        .iter()
        .find(|e| e[0] == class)
        .copied()
    {
        gb.w8(W_ENEMY_MONS + THIRD_MOVE + 4 * 44, entry[1]);
        return;
    }
    if class == RIVAL3 {
        gb.w8(W_ENEMY_MONS + THIRD_MOVE, SKY_ATTACK);
        let starter = gb.wram.rival_starter;
        let move_id = if starter == STARTER3 {
            MEGA_DRAIN
        } else if starter == STARTER1 {
            FIRE_BLAST
        } else {
            BLIZZARD
        };
        gb.w8(W_ENEMY_MONS + THIRD_MOVE + 5 * 44, move_id);
    }
}
