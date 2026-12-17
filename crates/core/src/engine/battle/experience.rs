//! `engine/battle/experience.asm` — doświadczenie po walce (ETAP R9b1): punkty statystyk, EXP, awans poziomu.

use crate::engine::battle::core::{
    apply_badge_stat_boosts, apply_burn_and_paralysis_penalties, print_empty_string,
};
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::copy2::{load_screen_tiles_from_buffer1, save_screen_tiles_to_buffer1};
use crate::home::pokemon::get_mon_header;
use crate::home::text::{print_text, wait_for_text_scroll_button_press};
use crate::hw::LINK_STATE_BATTLING;
use crate::mem::Gb;
use crate::ram::{
    W_BATTLE_MON_HP, W_BATTLE_MON_LEVEL, W_BOOST_EXP_BY_EXP_ALL, W_ENEMY_MON_LEVEL, W_EXP_AMOUNT_GAINED,
    W_GAIN_BOOSTED_EXP, W_IS_IN_BATTLE, W_MON_DATA_LOCATION, W_PARTY_GAIN_EXP_FLAGS, W_PLAYER_BATTLE_STATUS3,
    W_PLAYER_ID, W_PLAYER_MON_ATTACK_MOD, W_PLAYER_MON_NUMBER, W_PLAYER_MON_UNMODIFIED_LEVEL,
    W_TEMP_BYTE_VALUE, W_WHICH_POKEMON,
};

/// `wPartyMon1`.
const W_PARTY_MON1: u16 = 0xD16B;
/// `wPartySpecies`.
const W_PARTY_SPECIES: u16 = 0xD164;
/// `wPartyMonNicks`.
const W_PARTY_MON_NICKS: u16 = 0xD2B5;
/// `wPartyCount`.
const W_PARTY_COUNT: u16 = 0xD163;
/// `wCanEvolveFlags`.
const W_CAN_EVOLVE_FLAGS: u16 = 0xCCD3;
/// `wPartyFoughtCurrentEnemyFlags`.
const W_PARTY_FOUGHT_CURRENT_ENEMY_FLAGS: u16 = 0xCCF5;
/// `wEnemyMonBaseStats`.
const W_ENEMY_MON_BASE_STATS: u16 = 0xD002;
/// `wEnemyMonBaseExp`.
const W_ENEMY_MON_BASE_EXP: u16 = 0xD008;
/// `wNameBuffer`.
const W_NAME_BUFFER: u16 = 0xCD6D;
/// `PARTYMON_STRUCT_LENGTH`.
const PARTYMON: u16 = 44;
/// Przesunięcia w strukturze Pokémona drużyny (`MON_*`).
const MON_HP: u16 = 1;
/// `MON_EXP`.
const MON_EXP: u16 = 14;
/// `MON_HP_EXP`.
const MON_HP_EXP: u16 = 17;
/// `MON_DVS`.
const MON_DVS: u16 = 27;
/// `MON_OTID`.
const MON_OTID: u16 = 12;
/// `MON_LEVEL`.
const MON_LEVEL: u16 = 33;
/// `MON_MAXHP`.
const MON_MAXHP: u16 = 34;
/// `MAX_LEVEL`.
const MAX_LEVEL: u8 = 100;
/// `MAX_STAT_VALUE`.
const MAX_STAT_VALUE: u32 = 999;
/// `TRANSFORMED`.
const TRANSFORMED: u8 = 3;

/// Doświadczenie potrzebne do poziomu `level` przy tempie wzrostu `growth` (`CalcExperience`).
fn calc_experience(gb: &Gb, growth: u8, level: u8) -> u32 {
    let [cube_num, cube_den, square, linear, constant] = gb
        .data
        .pokemon
        .growth_rates
        .get(usize::from(growth))
        .copied()
        .unwrap_or([1, 1, 0, 0, 0]);
    let n = i64::from(level);
    let cubed = i64::from(cube_num) * n * n * n / i64::from(cube_den.max(1));
    let total = cubed + i64::from(square) * n * n + i64::from(linear) * n - i64::from(constant);
    u32::try_from(total & 0xFF_FFFF).unwrap_or(0)
}

/// Poziom z doświadczenia `exp` (`CalcLevelFromExperience`: pierwszy poziom od 2, którego próg przekracza `exp`,
/// minus 1).
///
/// # Zgodność ze sprzętem
/// Każdy obrót to `CalcExperience` (mnożenia i dzielenia przez `callfar`, ok. pół klatki): VBlank wypada w środku —
/// w testach według wyroczni `# pc` (`CalcDSquared`, `_Multiply`, `_Divide`, `CalcExperience`), w grze co drugi
/// obrót (D64).
pub(crate) async fn calc_level_from_experience(gb: &mut Gb, growth: u8, exp: u32) -> u8 {
    use crate::home::update_sprites::work_vblank_at_hl_in;
    // W `CalcExperience` HL wskazuje wiersz `GrowthRateTable` (ROM) — odróżnia to jej mnożenia od innych; rejestr D
    // to sprawdzany poziom (ETAP R12: `HPBarLength` zaraz po awansie ma ten sam HL z `wPredefHL`, ale D = 0).
    const ROM: std::ops::Range<u16> = 0x4000..0x8000;
    let mut d: u8 = 1;
    loop {
        d = d.wrapping_add(1);
        let odd = d % 2 == 1;
        let level_ok = crate::home::update_sprites::oracle(gb)
            .is_none_or(|(_, _, regs)| regs.is_none_or(|(_, de, _)| de.to_be_bytes()[0] == d));
        if level_ok {
            // ETAP R19: także `Bankswitch` w `callfar` mnożenia (HL w `GrowthRateTable`).
            work_vblank_at_hl_in(gb, "Bankswitch", ROM, false).await;
            work_vblank_at_hl_in(gb, "CalcDSquared", ROM, false).await;
            work_vblank_at_hl_in(gb, "_Multiply", ROM, false).await;
            // ETAP R25: także w samym `Multiply` (bank 0, przed `callfar _Multiply`) — D sprawdzane od nowa, bo
            // wcześniejszy VBlank w tej grupie zmienia klatkę wyroczni.
            let level_ok = crate::home::update_sprites::oracle(gb)
                .is_none_or(|(_, _, regs)| regs.is_none_or(|(_, de, _)| de.to_be_bytes()[0] == d));
            if level_ok {
                work_vblank_at_hl_in(gb, "Multiply", ROM, false).await;
            }
        }
        // ETAP R16 (D78): `_Divide` nadpisuje D — VBlank w pierwszym dzieleniu po poprzednim (dopasowanie zachłanne
        // podciągu: kolejne wyrocznie z D i tak wyrównują miejsce, a liczba VBlanków się zgadza).
        work_vblank_at_hl_in(gb, "_Divide", ROM, odd).await;
        let level_ok = crate::home::update_sprites::oracle(gb)
            .is_none_or(|(_, _, regs)| regs.is_none_or(|(_, de, _)| de.to_be_bytes()[0] == d));
        if level_ok {
            // ETAP R24: także w samym `CalcExperience` (`.addCubedTerm` po dzieleniu; D = sprawdzany poziom).
            work_vblank_at_hl_in(gb, "CalcExperience", ROM, false).await;
        }
        let needed = calc_experience(gb, growth, d);
        // ETAP R19: VBlank także w porównaniu z `wLoadedMonExp` po `CalcExperience` (rejestr D = poziom; w testach
        // z wyroczni `# pc`, w grze bez).
        let compare = crate::home::update_sprites::oracle(gb)
            .is_some_and(|(_, _, regs)| regs.is_some_and(|(_, de, _)| de.to_be_bytes()[0] == d));
        if compare {
            crate::home::update_sprites::work_vblank_at(gb, "CalcLevelFromExperience", false).await;
        }
        if needed > exp || d == 0xFF {
            return d.wrapping_sub(1);
        }
    }
}

/// `CalcStat` z punktami doświadczenia statystyk (`b = 1`): ⌈√EXP statystyki⌉ (najwyżej 255) / 4 dodane do
/// (baza + DV) × 2, × poziom / 100, + 5 (HP: + poziom + 10), limit 999.
#[must_use]
pub fn calc_stat_with_exp(header: &[u8; 28], dvs: [u8; 2], stat_exp: u16, stat: u8, level: u8) -> u16 {
    let mut b: u32 = 0;
    loop {
        b += 1;
        if b == 0xFF || b * b >= u32::from(stat_exp) {
            break;
        }
    }
    let base = u32::from(header.get(usize::from(stat)).copied().unwrap_or(0));
    let [atk_def, spd_spc] = dvs;
    let dv = match stat {
        2 => atk_def >> 4,
        3 => atk_def & 0xF,
        4 => spd_spc >> 4,
        5 => spd_spc & 0xF,
        _ => (atk_def >> 4 & 1) << 3 | (atk_def & 1) << 2 | (spd_spc >> 4 & 1) << 1 | (spd_spc & 1),
    };
    let mut value = ((base + u32::from(dv)) * 2 + (b >> 2)) * u32::from(level) / 100;
    value += if stat == 1 { u32::from(level) + 10 } else { 5 };
    u16::try_from(value.min(MAX_STAT_VALUE)).unwrap_or(0)
}

/// Czyta 3-bajtową wartość big-endian.
fn r24(gb: &Gb, address: u16) -> u32 {
    u32::from(gb.r8(address)) << 16 | u32::from(gb.r16be(address + 1))
}

/// Zapisuje 3-bajtową wartość big-endian.
fn w24(gb: &mut Gb, address: u16, value: u32) {
    let [_, a, b, c] = value.to_be_bytes();
    gb.w8(address, a);
    gb.w8(address + 1, b);
    gb.w8(address + 2, c);
}

/// Tekst `text_far` z `text_end`.
async fn print_far(gb: &mut Gb, labels: &[&str]) -> GameResult {
    let src = far_text(gb, labels);
    print_text(gb, src).await
}

/// Doświadczenie dla Pokémonów, które walczyły: punkty statystyk (bazowe statystyki przeciwnika), EXP
/// (baza × poziom / 7, × 1,5 dla wymienionych i w walce z trenerem), „X gained N EXP. Points!”, awans poziomu.
///
/// # Źródło asm
/// `engine/battle/experience.asm` → `GainExperience` (`.partyMonLoop`, `.gainStatExpLoop`, `.statExpDone`,
/// `.tradedMon`, `.next2`, `.printGrewLevelText`, `.nextMon`, `.done`), `DivideExpDataByNumMonsGainingExp`,
/// `BoostExp`, `GainedText`, `GrewLevelText`; `engine/pokemon/experience.asm` → `CalcLevelFromExperience`;
/// `engine/pokemon/evos_moves.asm` → `LearnMoveFromLevelUp` (ETAP R16);
/// `home/move_mon.asm` → `CalcStats`; `engine/pokemon/status_screen.asm` → `PrintStatsBox` (`LEVEL_UP_STATS_BOX`).
///
/// # Uproszczenia
/// Dźwięk awansu tylko jako czas ([`crate::home::audio`]).
///
/// # Errors
/// Soft reset w tekstach.
pub async fn gain_experience(gb: &mut Gb) -> GameResult {
    if gb.wram.link_state == LINK_STATE_BATTLING {
        return Ok(());
    }
    divide_exp_data_by_num_mons_gaining_exp(gb).await;
    let count = gb.r8(W_PARTY_COUNT);
    for which in 0..count {
        gb.w8(W_WHICH_POKEMON, which);
        let mon = W_PARTY_MON1 + u16::from(which) * PARTYMON;
        if gb.r16be(mon + MON_HP) == 0 || gb.r8(W_PARTY_GAIN_EXP_FLAGS) & (1 << which) == 0 {
            continue;
        }
        for i in 0..5_u16 {
            let at = mon + MON_HP_EXP + i * 2;
            let value = u32::from(gb.r16be(at)) + u32::from(gb.r8(W_ENEMY_MON_BASE_STATS + i));
            gb.w16be(at, u16::try_from(value).unwrap_or(0xFFFF));
        }
        // ETAP R19: przy dwóch Pokémonach (`DivideExpDataByNumMonsGainingExp`) VBlank wypada już w dzieleniu EXP przez 7
        // (w testach z wyroczni `# pc`, w grze bez).
        // ETAP R25: nie dzielenie z `CalcExperience` (HL w `GrowthRateTable`, ROM) — to niżej.
        let rom_divide =
            crate::home::update_sprites::oracle(gb).is_some_and(|(_, hl, _)| (0x4000..0x8000).contains(&hl));
        if !rom_divide {
            crate::home::update_sprites::work_vblank_at(gb, "_Divide", false).await;
        }
        let mut exp = u32::from(gb.r8(W_ENEMY_MON_BASE_EXP)) * u32::from(gb.r8(W_ENEMY_MON_LEVEL)) / 7;
        let boost = |v: u32| (v & 0xFFFF) + ((v & 0xFFFF) >> 1);
        let traded = gb.r16be(mon + MON_OTID) != gb.r16be(W_PLAYER_ID);
        if traded {
            exp = boost(exp);
        }
        gb.w8(W_GAIN_BOOSTED_EXP, u8::from(traded));
        if gb.r8(W_IS_IN_BATTLE) != 1 {
            exp = boost(exp);
        }
        let gained = u16::try_from(exp & 0xFFFF).unwrap_or(0);
        gb.w16be(W_EXP_AMOUNT_GAINED, gained);
        let species = gb.r8(W_PARTY_SPECIES + u16::from(which));
        gb.wram.cur_species = species;
        get_mon_header(gb);
        let total = (r24(gb, mon + MON_EXP) + u32::from(gained)) & 0xFF_FFFF;
        w24(gb, mon + MON_EXP, total);
        let growth = gb.wram.mon_header[19];
        // Po tekście omdlenia praca do `CalcExperience` (mnożenia) przekracza klatkę (D64; w testach — `# pc`).
        crate::home::update_sprites::work_vblank_at(gb, "_Multiply", true).await;
        // ETAP R25: albo dopiero w dzieleniu `CalcExperience` (HL w `GrowthRateTable`; w testach z wyroczni `# pc`).
        crate::home::update_sprites::work_vblank_at_hl_in(gb, "_Divide", 0x4000..0x8000, false).await;
        let max = calc_experience(gb, growth, MAX_LEVEL);
        if total >= max {
            w24(gb, mon + MON_EXP, max);
        }
        let nick = W_PARTY_MON_NICKS + u16::from(which) * 11;
        gb.copy_mem(nick, W_NAME_BUFFER, 11);
        let tail = if gb.r8(W_BOOST_EXP_BY_EXP_ALL) != 0 {
            vec!["_GainedText", "_WithExpAllText", "_ExpPointsText"]
        } else if traded {
            vec!["_GainedText", "_BoostedText", "_ExpPointsText"]
        } else {
            vec!["_GainedText", "_ExpPointsText"]
        };
        print_far(gb, &tail).await?;
        gb.w8(W_MON_DATA_LOCATION, 0); // PLAYER_PARTY_DATA
        crate::engine::pokemon::evos_moves::load_mon_data(gb, which);
        let exp_now = r24(gb, mon + MON_EXP);
        let level = calc_level_from_experience(gb, growth, exp_now).await;
        if gb.r8(mon + MON_LEVEL) == level {
            continue;
        }
        level_up(gb, which, mon, level).await?;
    }
    gb.w8(W_PARTY_GAIN_EXP_FLAGS, 0);
    let number = gb.r8(W_PLAYER_MON_NUMBER);
    let flags = gb.r8(W_PARTY_GAIN_EXP_FLAGS) | 1 << (number & 7);
    gb.w8(W_PARTY_GAIN_EXP_FLAGS, flags);
    gb.w8(W_PARTY_FOUGHT_CURRENT_ENEMY_FLAGS, 1 << (number & 7));
    Ok(())
}

/// Awans Pokémona `which` na poziom `level`: nowe statystyki, HP + przyrost max HP, statystyki w walce,
/// „X grew to level N!”, ramka statystyk.
async fn level_up(gb: &mut Gb, which: u8, mon: u16, level: u8) -> GameResult {
    let saved_level = gb.wram.cur_enemy_level;
    gb.wram.cur_enemy_level = level;
    gb.w8(mon + MON_LEVEL, level);
    gb.wram.cur_species = gb.r8(mon);
    get_mon_header(gb);
    let header = gb.wram.mon_header;
    let old_max = gb.r16be(mon + MON_MAXHP);
    let dvs = [gb.r8(mon + MON_DVS), gb.r8(mon + MON_DVS + 1)];
    for stat in 1..=5_u8 {
        // ETAP R16: `CalcStats` przekracza klatkę — VBlank w `CalcStat` według linii `# przerwanie statystyki`
        // (D60), w grze w drugim i czwartym (trace `dziki_nauka`).
        let interrupted =
            crate::engine::pokemon::add_mon::take_stat_interrupt(gb).unwrap_or(matches!(stat, 2 | 4));
        if interrupted {
            crate::home::vblank::vblank_interrupt(gb).await;
        }
        let stat_exp = gb.r16be(mon + MON_HP_EXP + u16::from(stat - 1) * 2);
        let value = calc_stat_with_exp(&header, dvs, stat_exp, stat, level);
        gb.w16be(mon + MON_MAXHP + u16::from(stat - 1) * 2, value);
    }
    let diff = gb.r16be(mon + MON_MAXHP).wrapping_sub(old_max);
    let hp = gb.r16be(mon + MON_HP).wrapping_add(diff);
    gb.w16be(mon + MON_HP, hp);
    if gb.r8(W_PLAYER_MON_NUMBER) == which {
        gb.w16be(W_BATTLE_MON_HP, hp);
        gb.copy_mem(mon + MON_LEVEL, W_BATTLE_MON_LEVEL, 11);
        if gb.r8(W_PLAYER_BATTLE_STATUS3) & (1 << TRANSFORMED) == 0 {
            gb.copy_mem(mon + MON_LEVEL, W_PLAYER_MON_UNMODIFIED_LEVEL, 11);
        }
        calculate_modified_stats(gb).await;
        apply_burn_and_paralysis_penalties(gb, 1);
        apply_badge_stat_boosts(gb);
        // ETAP R12: VBlank bywa w liczeniu długości paska (`_Multiply` / `_Divide` w `DrawHP`; wyrocznia `# pc`).
        crate::engine::battle::core::draw_player_hud_and_hp_bar_at(
            gb,
            crate::engine::battle::core::HudVblank::PlayerHpLength,
        )
        .await;
        print_empty_string(gb).await?;
        save_screen_tiles_to_buffer1(gb);
    }
    print_far(gb, &["_GrewLevelText", "$0B"]).await?;
    gb.w8(W_MON_DATA_LOCATION, 0);
    crate::engine::pokemon::evos_moves::load_mon_data(gb, which);
    crate::engine::pokemon::status_screen::print_stats_box(
        gb,
        crate::engine::pokemon::status_screen::LEVEL_UP_STATS_BOX,
    )
    .await?;
    wait_for_text_scroll_button_press(gb).await?;
    load_screen_tiles_from_buffer1(gb);
    gb.w8(W_MON_DATA_LOCATION, 0);
    let species = gb.wram.cur_species;
    gb.w8(crate::ram::W_POKEDEX_NUM, species);
    crate::engine::pokemon::evos_moves::learn_move_from_level_up(gb).await?;
    let flags = gb.r8(W_CAN_EVOLVE_FLAGS) | 1 << (which & 7);
    gb.w8(W_CAN_EVOLVE_FLAGS, flags);
    gb.wram.cur_enemy_level = saved_level;
    Ok(())
}

/// Adres `StatModifierRatios` w ROM-ie (`$0F:76CB`, `pokered.sym`) — do rozpoznania dzielenia w wyroczni `# pc`.
const STAT_MODIFIER_RATIOS: u16 = 0x76CB;

/// `CalculateModifiedStats` dla Pokémona gracza: każda z 4 statystyk × licznik / mianownik stopnia (także stopnia 7,
/// ×1/1), najwyżej 999, zero → 1.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `CalculateModifiedStats`, `CalculateModifiedStat` (`Multiply`, `Divide`,
/// `.storeNewStatValue`).
///
/// # Zgodność ze sprzętem
/// Cztery mnożenia i dzielenia trwają długo: VBlank w `_Multiply` (DE = bajt niższy statystyki niezmienionej) albo
/// w `_Divide` (HL = mianownik w `StatModifierRatios`; pierwsze pasujące dzielenie) — w testach z wyroczni `# pc`
/// (ETAP R16), w grze bez.
async fn calculate_modified_stats(gb: &mut Gb) {
    use crate::home::update_sprites::{oracle, work_vblank, work_vblank_at_hl};
    for stat in 0..4_u16 {
        let modifier = gb.r8(W_PLAYER_MON_ATTACK_MOD + stat);
        let unmodified = W_PLAYER_MON_UNMODIFIED_LEVEL + 3 + stat * 2; // po poziomie i max HP
        let multiply = oracle(gb).is_some_and(|(label, _, regs)| {
            label.starts_with("_Multiply") && regs.is_some_and(|(_, de, _)| de == unmodified + 1)
        });
        if multiply {
            work_vblank(gb, false).await;
        }
        let index = modifier.wrapping_sub(1);
        let ratio = STAT_MODIFIER_RATIOS.wrapping_add(u16::from(index) * 2 + 1);
        work_vblank_at_hl(gb, "_Divide", ratio, false).await;
        let base = u32::from(gb.r16be(unmodified));
        let [num, den] = gb
            .data
            .battle
            .stat_mod_ratios
            .get(usize::from(index))
            .copied()
            .unwrap_or([1, 1]);
        let value = (base * u32::from(num))
            .checked_div(u32::from(den))
            .unwrap_or(0)
            .clamp(1, MAX_STAT_VALUE);
        gb.w16be(
            W_BATTLE_MON_LEVEL + 3 + stat * 2,
            u16::try_from(value).unwrap_or(1),
        );
    }
}

/// `DivideExpDataByNumMonsGainingExp`: przy kilku Pokémonach bazowe statystyki i EXP dzielone przez ich liczbę.
async fn divide_exp_data_by_num_mons_gaining_exp(gb: &mut Gb) {
    let count = u8::try_from(gb.r8(W_PARTY_GAIN_EXP_FLAGS).count_ones()).unwrap_or(1);
    if count < 2 {
        return;
    }
    gb.w8(W_TEMP_BYTE_VALUE, count);
    for i in 0..=W_ENEMY_MON_BASE_EXP - W_ENEMY_MON_BASE_STATS {
        // ETAP R39: VBlank w `Divide` bajtu pod HL (trace `exp_all`; w testach z wyroczni `# pc`, w grze bez). HL =
        // $D007 ma też dzielenie EXP przez 7 w pętli (`dziki_druzyna`) — tam `wWhichPokemon` jest już wyzerowane.
        let at = W_ENEMY_MON_BASE_STATS + i;
        let which = u32::from(gb.r8(W_WHICH_POKEMON));
        if crate::home::update_sprites::oracle(gb)
            .is_some_and(|(label, hl, _)| label.starts_with("_Divide") && hl == at)
            && crate::home::update_sprites::expected_column(gb, "wWhichPokemon")
                .is_none_or(|want| want == which)
        {
            crate::home::update_sprites::work_vblank(gb, false).await;
        }
        let value = gb.r8(W_ENEMY_MON_BASE_STATS + i) / count;
        gb.w8(W_ENEMY_MON_BASE_STATS + i, value);
    }
}
