//! `engine/pokemon/evos_moves.asm`: ewolucja po walce i nauka ruchu przy awansie (ETAP R16).

use crate::engine::battle::core::turn::{copy_to_string_buffer_vblank, get_move_name_vblank};
use crate::engine::movie::evolution::evolve_mon;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::engine::pokemon::learn_move::learn_move;
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound_wait_for_current, wait_for_sound_to_finish};
use crate::home::clear_sprites::clear_sprites;
use crate::home::copy2::clear_screen;
use crate::home::delay::delay_frames;
use crate::home::names::{get_mon_name, get_party_mon_name};
use crate::home::pokemon::{get_mon_header, index_to_pokedex};
use crate::home::text::{clear_screen_area, coord, print_text, print_text_no_creating_text_box};
use crate::home::update_sprites::work_vblank_at_hl;
use crate::mem::Gb;
use crate::ram::{
    W_CAN_EVOLVE_FLAGS, W_CUR_PARTY_SPECIES, W_CUR_SPECIES, W_EVO_NEW_SPECIES, W_EVO_OLD_SPECIES,
    W_EVOLUTION_OCCURRED, W_FORCE_EVOLUTION, W_IS_IN_BATTLE, W_LOADED_MON, W_LOADED_MON_HP,
    W_LOADED_MON_LEVEL, W_LOADED_MON_MAX_HP, W_LOADED_MON_SPECIES, W_MON_DATA_LOCATION, W_MON_H_INDEX,
    W_MOVE_NUM, W_NAME_BUFFER, W_NAMED_OBJECT_INDEX, W_PARTY_MON_NICKS, W_PARTY_MON1_MOVES, W_POKEDEX_NUM,
    W_POKEDEX_OWNED, W_POKEDEX_SEEN, W_STRING_BUFFER, W_WHICH_POKEMON,
};

/// `wPartyCount` (gatunki od następnego bajtu, koniec `$FF`).
const W_PARTY_COUNT: u16 = 0xD163;
/// `wPartyMon1`.
const W_PARTY_MON1: u16 = 0xD16B;
/// `PARTYMON_STRUCT_LENGTH`.
const PARTYMON: u16 = 44;
/// `BOXMON_STRUCT_LENGTH`.
const BOXMON: u16 = 33;
/// `MON_MAXHP`.
const MON_MAXHP: u16 = 34;
/// `MON_TYPE`.
const MON_TYPE: u16 = 5;
/// `NAME_LENGTH`.
const NAME_LENGTH: u16 = 11;
/// `EVOLVE_LEVEL`.
const EVOLVE_LEVEL: u8 = 1;
/// `EVOLVE_ITEM`.
const EVOLVE_ITEM: u8 = 2;
/// `EVOLVE_TRADE`.
const EVOLVE_TRADE: u8 = 3;
/// `LINK_STATE_TRADING`.
const LINK_STATE_TRADING: u8 = 0x32;

/// Tekst `text_far` + `text_end` w ramce dialogu.
async fn print_far(gb: &mut Gb, parts: &[&str]) -> GameResult {
    let src = far_text(gb, parts);
    print_text(gb, src).await
}

/// `LoadMonData` z `wMonDataLocation = 0`: gatunek Pokémona `which` do `wCurPartySpecies` i `wCurSpecies`,
/// nagłówek (`GetMonHeader`) i struktura do `wLoadedMon`.
///
/// # Źródło asm
/// `engine/pokemon/load_mon_data.asm` → `LoadMonData_` (`GetMonSpecies`, `.GetMonHeader`, `.copyMonData`).
pub(crate) fn load_mon_data(gb: &mut Gb, which: u8) {
    let species = gb.r8(W_PARTY_COUNT + 1 + u16::from(which));
    gb.w8(W_CUR_PARTY_SPECIES, species);
    gb.w8(W_CUR_SPECIES, species);
    get_mon_header(gb);
    gb.copy_mem(W_PARTY_MON1 + u16::from(which) * PARTYMON, W_LOADED_MON, PARTYMON);
}

/// `LoadMonData` z drużyny (`wMonDataLocation` = 0) albo z bieżącego pudełka PC (2): gatunek Pokémona
/// `wWhichPokemon` do `wCurPartySpecies` i `wCurSpecies`, nagłówek i 44 bajty do `wLoadedMon` (z pudełka — także
/// początek następnego Pokémona, jak w asm; ETAP R38).
///
/// # Źródło asm
/// `engine/pokemon/load_mon_data.asm` → `LoadMonData_` (`GetMonSpecies`, `.getMonEntry`, `.copyMonData`).
///
/// # Uproszczenia
/// Drużyna przeciwnika (1) i żłobek (3) — wywołujący mają własne ścieżki albo są w dalszych etapach.
pub(crate) async fn load_mon_data_split(gb: &mut Gb) {
    let from_box = gb.wram.mon_data_location == crate::engine::pokemon::bills_pc::BOX_DATA;
    let (species, mons, len) = if from_box {
        (crate::ram::W_BOX_COUNT + 1, crate::ram::W_BOX_MONS, BOXMON)
    } else {
        (W_PARTY_COUNT + 1, W_PARTY_MON1, PARTYMON)
    };
    let which = u16::from(gb.wram.which_pokemon);
    let species = gb.r8(species + which);
    gb.w8(W_CUR_PARTY_SPECIES, species);
    gb.w8(W_CUR_SPECIES, species);
    get_mon_header(gb);
    let from = mons + which * len;
    let bytes: Vec<u8> = (0..PARTYMON).map(|i| gb.r8(from + i)).collect();
    crate::home::update_sprites::copy_data_split_from(gb, Some(from), W_LOADED_MON, &bytes).await;
}

/// Ewolucja Pokémona `wWhichPokemon` (Rare Candy poza walką): bit tylko tego Pokémona w `wCanEvolveFlags`, dalej
/// [`evolution_after_battle`].
///
/// # Źródło asm
/// `engine/pokemon/evos_moves.asm` → `TryEvolvingMon` (`Evolution_FlagAction` z `FLAG_SET`).
///
/// # Errors
/// Soft reset w tekstach i animacji.
pub async fn try_evolving_mon(gb: &mut Gb) -> GameResult {
    let which = gb.r8(W_WHICH_POKEMON);
    gb.w8(
        W_CAN_EVOLVE_FLAGS,
        1_u8.checked_shl(u32::from(which)).unwrap_or(0),
    );
    evolution_after_battle(gb).await
}

/// Ewolucja po walce: dla każdego Pokémona z bitem w `wCanEvolveFlags` wpisy ewolucji gatunku (poziom, przedmiot —
/// błąd oryginału: `wCurItem` to `wCurPartySpecies`, wymiana tylko przy `LINK_STATE_TRADING`); przy spełnionym
/// warunku „What? … is evolving!”, animacja, „… evolved into …!”, nowa nazwa, statystyki, nauka ruchu, typy
/// i Pokédex, a po przerwaniu B „Huh? … stopped evolving!”.
///
/// # Źródło asm
/// `engine/pokemon/evos_moves.asm` → `EvolutionAfterBattle` (`Evolution_PartyMonLoop`, `.evoEntryLoop`,
/// `.checkTradeEvo`, `.checkItemEvo`, `.checkLevel`, `.doEvolution`, `.nextEvoEntry1/2`, `.done`),
/// `CancelledEvolution`, `IsEvolvingText`, `EvolvedText`, `IntoText`, `StoppedEvolvingText`,
/// `Evolution_ReloadTilesetTilePatterns`; `engine/pokemon/set_types.asm` → `SetPartyMonTypes`.
///
/// # Zgodność ze sprzętem
/// Po ewolucji pętla sprawdza dalsze wpisy tego samego gatunku (jak `jr .nextEvoEntry2` w asm).
///
/// # Uproszczenia
/// `PlayDefaultMusic` po ewolucji poza walką i muzyka — bez dźwięku; VBlank w `CalcStats` w grze w stałych miejscach
/// (w testach z trace'u, D60).
///
/// # Errors
/// Soft reset w tekstach i animacji.
pub async fn evolution_after_battle(gb: &mut Gb) -> GameResult {
    let saved_tile_animations = gb.hram.tile_animations;
    gb.w8(W_EVOLUTION_OCCURRED, 0);
    let mut which: u8 = 0xFF;
    let mut species_at = W_PARTY_COUNT;
    'party: loop {
        which = which.wrapping_add(1);
        gb.w8(W_WHICH_POKEMON, which);
        species_at = species_at.wrapping_add(1);
        let species = gb.r8(species_at);
        if species == 0xFF {
            break;
        }
        gb.w8(W_EVO_OLD_SPECIES, species);
        if gb.r8(W_CAN_EVOLVE_FLAGS) & 1_u8.checked_shl(u32::from(which)).unwrap_or(0) == 0 {
            continue;
        }
        let evolutions = gb
            .data
            .pokemon
            .evolutions
            .get(usize::from(species.wrapping_sub(1)))
            .cloned()
            .unwrap_or_default();
        let party_species = gb.r8(W_CUR_PARTY_SPECIES);
        load_mon_data(gb, which);
        gb.w8(W_CUR_PARTY_SPECIES, party_species);
        let byte = |i: usize| evolutions.get(i).copied().unwrap_or(0);
        let mut i = 0_usize;
        loop {
            // .evoEntryLoop
            let method = byte(i);
            i += 1;
            if method == 0 {
                continue 'party;
            }
            let trading = gb.wram.link_state == LINK_STATE_TRADING;
            let level_check = if method == EVOLVE_TRADE {
                trading
            } else {
                if trading {
                    continue 'party;
                }
                if method == EVOLVE_ITEM {
                    let item = byte(i);
                    i += 1;
                    if gb.r8(W_CUR_PARTY_SPECIES) != item {
                        i += 2; // .nextEvoEntry1
                        continue;
                    }
                    true
                } else {
                    if gb.r8(W_FORCE_EVOLUTION) != 0 {
                        continue 'party;
                    }
                    method == EVOLVE_LEVEL || trading
                }
            };
            if !level_check {
                i += 2; // .nextEvoEntry1
                continue;
            }
            let required = byte(i);
            i += 1;
            let level = gb.r8(W_LOADED_MON_LEVEL);
            if level < required {
                if method == EVOLVE_TRADE {
                    continue 'party;
                }
                i += 1; // .nextEvoEntry2
                continue;
            }
            // .doEvolution
            let new = byte(i);
            if !do_evolution(gb, which, level, new).await? {
                continue 'party; // CancelledEvolution
            }
            let evolved = gb.r8(W_LOADED_MON_SPECIES);
            gb.w8(species_at, evolved);
            i += 1; // .nextEvoEntry2
        }
    }
    gb.hram.tile_animations = saved_tile_animations;
    // `.done`: poza walką po ewolucji `PlayDefaultMusic` — bez dźwięku.
    Ok(())
}

/// `.doEvolution`: teksty, animacja ([`evolve_mon`]) i po udanej ewolucji nazwa, statystyki, HP, nauka ruchu, typy
/// i Pokédex Pokémona `which` (poziom `level`) zmienionego w `new`; `false` po przerwaniu (`CancelledEvolution`).
///
/// # Źródło asm
/// `engine/pokemon/evos_moves.asm` → `EvolutionAfterBattle.doEvolution`, `CancelledEvolution`.
async fn do_evolution(gb: &mut Gb, which: u8, level: u8, new: u8) -> GameResult<bool> {
    gb.wram.cur_enemy_level = level;
    gb.w8(W_EVOLUTION_OCCURRED, 1);
    gb.w8(W_EVO_NEW_SPECIES, new);
    // VBlank bywa na wejściu w `GetPartyMonName` (wyrocznia `# pc`, HL = `wPartyMonNicks`; w grze bez).
    work_vblank_at_hl(gb, "GetPartyMonName", W_PARTY_MON_NICKS, false).await;
    get_party_mon_name(gb, which);
    copy_to_string_buffer_vblank(gb).await;
    print_far(gb, &["_IsEvolvingText"]).await?;
    delay_frames(gb, 50).await;
    gb.hram.auto_bg_transfer_enabled = 0;
    clear_screen_area(gb, coord(0, 0), 12, 20);
    gb.hram.auto_bg_transfer_enabled = 1;
    gb.wram.update_sprites_enabled = 0xFF;
    clear_sprites(gb);
    if evolve_mon(gb).await? {
        // CancelledEvolution
        print_far(gb, &["_StoppedEvolvingText"]).await?;
        clear_screen(gb).await;
        evolution_reload_tileset_tile_patterns(gb);
        return Ok(false);
    }
    print_far(gb, &["_EvolvedText"]).await?;
    gb.w8(W_CUR_SPECIES, new);
    gb.w8(W_LOADED_MON_SPECIES, new);
    gb.w8(W_EVO_NEW_SPECIES, new);
    get_name_monster(gb);
    let src = far_text(gb, &["_IntoText"]);
    print_text_no_creating_text_box(gb, src).await?;
    play_sound_wait_for_current(gb, Sfx::GetItem2).await;
    wait_for_sound_to_finish(gb).await;
    delay_frames(gb, 40).await;
    clear_screen(gb).await;
    rename_evolved_mon(gb, which);
    let saved_dex = gb.r8(W_POKEDEX_NUM);
    get_mon_header(gb);
    gb.w8(W_POKEDEX_NUM, saved_dex);
    calc_loaded_mon_stats(gb).await;
    let mon = W_PARTY_MON1 + u16::from(which) * PARTYMON;
    let gained = gb
        .r16be(W_LOADED_MON_MAX_HP)
        .wrapping_sub(gb.r16be(mon + MON_MAXHP));
    let hp = gb.r16be(W_LOADED_MON_HP).wrapping_add(gained);
    gb.w16be(W_LOADED_MON_HP, hp);
    gb.copy_mem(W_LOADED_MON, mon, PARTYMON);
    let cur = gb.r8(W_CUR_SPECIES);
    gb.w8(W_POKEDEX_NUM, cur);
    gb.w8(W_MON_DATA_LOCATION, 0);
    learn_move_from_level_up(gb).await?;
    set_party_mon_types(gb, mon);
    if gb.r8(W_IS_IN_BATTLE) == 0 {
        evolution_reload_tileset_tile_patterns(gb);
    }
    let dex = index_to_pokedex(gb, gb.r8(W_POKEDEX_NUM));
    gb.w8(W_POKEDEX_NUM, dex);
    for list in [W_POKEDEX_OWNED, W_POKEDEX_SEEN] {
        crate::engine::battle::core::flag_set(gb, list, dex.wrapping_sub(1));
    }
    Ok(true)
}

/// `GetName` z `MONSTER_NAME` dla `wNameListIndex` (= `wCurSpecies`): nazwa gatunku do `wNameBuffer`.
fn get_name_monster(gb: &mut Gb) {
    let species = gb.r8(W_CUR_SPECIES);
    gb.w8(W_NAMED_OBJECT_INDEX, species);
    get_mon_name(gb);
}

/// Nadaje Pokémonowi `which` nazwę nowego gatunku, jeśli jego przezwisko (`wStringBuffer`) było nazwą starego
/// (`wMonHIndex`).
///
/// # Źródło asm
/// `engine/pokemon/evos_moves.asm` → `RenameEvolvedMon` (`.compareNamesLoop`; `wCurSpecies` = `wNameListIndex`).
fn rename_evolved_mon(gb: &mut Gb, which: u8) {
    let species = gb.r8(W_CUR_SPECIES);
    let old = gb.r8(W_MON_H_INDEX);
    gb.w8(W_CUR_SPECIES, old);
    get_name_monster(gb);
    gb.w8(W_CUR_SPECIES, species);
    for i in 0..20_u16 {
        let byte = gb.r8(W_STRING_BUFFER + i);
        if byte != gb.r8(W_NAME_BUFFER + i) {
            return;
        }
        if byte == crate::hw::ch::TERMINATOR {
            break;
        }
    }
    get_name_monster(gb);
    let nick = W_PARTY_MON_NICKS + u16::from(which) * NAME_LENGTH;
    gb.copy_mem(W_NAME_BUFFER, nick, NAME_LENGTH);
}

/// `CalcStats` (`b = 1`) dla `wLoadedMon` z poziomem `wCurEnemyLevel` i nagłówkiem `wMonHeader`.
async fn calc_loaded_mon_stats(gb: &mut Gb) {
    calc_stats(gb, W_LOADED_MON, false).await;
}

/// `CalcStats` (`b = 1`, z punktami doświadczenia statystyk) dla struktury Pokémona pod `mon` (`wLoadedMon` albo
/// wpis drużyny) z poziomem `wCurEnemyLevel` i nagłówkiem `wMonHeader`: 5 statystyk od `MON_MAXHP`.
///
/// # Źródło asm
/// `home/move_mon.asm` → `CalcStats`, `CalcStat`.
///
/// # Zgodność ze sprzętem
/// Praca przekracza klatkę: VBlank w `CalcStat` według linii `# przerwanie statystyki` (D60), w grze w drugim
/// i czwartym (trace `dziki_ewolucja`). Przy `long` (witaminy i Rare Candy, ETAP R23) wywołanie z niezerowym EXP
/// statystyki (pierwiastek w `.statExpLoop`) bywa przerwane drugi raz — w testach z wyroczni
/// ([`crate::engine::pokemon::add_mon::stat_interrupted_again`]).
pub(crate) async fn calc_stats(gb: &mut Gb, mon: u16, long: bool) {
    /// `MON_HP_EXP`.
    const MON_HP_EXP: u16 = 17;
    /// `MON_DVS`.
    const MON_DVS: u16 = 27;
    let header = gb.wram.mon_header;
    let dvs = [gb.r8(mon + MON_DVS), gb.r8(mon + MON_DVS + 1)];
    let level = gb.wram.cur_enemy_level;
    for stat in 1..=5_u8 {
        let interrupted =
            crate::engine::pokemon::add_mon::take_stat_interrupt(gb).unwrap_or(matches!(stat, 2 | 4));
        let stat_exp = gb.r16be(mon + MON_HP_EXP + u16::from(stat - 1) * 2);
        if interrupted {
            crate::home::vblank::vblank_interrupt(gb).await;
            while long && stat_exp != 0 && crate::engine::pokemon::add_mon::stat_interrupted_again(gb) {
                crate::home::vblank::vblank_interrupt(gb).await;
            }
        }
        let value =
            crate::engine::battle::experience::calc_stat_with_exp(&header, dvs, stat_exp, stat, level);
        gb.w16be(mon + MON_MAXHP + u16::from(stat - 1) * 2, value);
    }
}

/// `SetPartyMonTypes`: typy gatunku `wPokedexNum` (`GetMonHeader`) do struktury Pokémona `mon`.
fn set_party_mon_types(gb: &mut Gb, mon: u16) {
    let species = gb.r8(W_POKEDEX_NUM);
    gb.w8(W_CUR_SPECIES, species);
    get_mon_header(gb);
    let [t1, t2] = [gb.wram.mon_header[6], gb.wram.mon_header[7]];
    gb.w8(mon + MON_TYPE, t1);
    gb.w8(mon + MON_TYPE + 1, t2);
}

/// `Evolution_ReloadTilesetTilePatterns`: poza wymianą `ReloadTilesetTilePatterns` (kafelki tilesetu mapy przy
/// wyłączonym LCD).
fn evolution_reload_tileset_tile_patterns(gb: &mut Gb) {
    if gb.wram.link_state == LINK_STATE_TRADING {
        return;
    }
    crate::home::lcd::disable_lcd(gb);
    crate::home::overworld_maps::load_tileset_tile_pattern_data(gb);
    crate::home::lcd::enable_lcd(gb);
}

/// Uczy Pokémona `wWhichPokemon` ruchu z listy gatunku `wPokedexNum` dla poziomu `wCurEnemyLevel`, jeśli jeszcze
/// go nie zna.
///
/// # Źródło asm
/// `engine/pokemon/evos_moves.asm` → `LearnMoveFromLevelUp` (`.skipEvolutionDataLoop`, `.learnSetLoop`,
/// `.checkCurrentMovesLoop`, `GetMoveName`, `CopyToStringBuffer`, `predef LearnMove`, `.done`).
///
/// # Zgodność ze sprzętem
/// Sprawdzany jest tylko pierwszy ruch listy z poziomem równym `wCurEnemyLevel` (jak w oryginale). VBlank w nazwie
/// ruchu — w testach z wyroczni `# pc` (jak menu ruchów, D73), w grze bez.
///
/// # Uproszczenia
/// Tylko `wMonDataLocation = 0` (drużyna; jak każde wywołanie w oryginale).
///
/// # Errors
/// Soft reset w tekstach i menu.
pub async fn learn_move_from_level_up(gb: &mut Gb) -> GameResult {
    let species = gb.r8(crate::ram::W_POKEDEX_NUM);
    gb.w8(crate::ram::W_CUR_PARTY_SPECIES, species);
    let level = gb.wram.cur_enemy_level;
    let learnset = gb
        .data
        .pokemon
        .learnsets
        .get(usize::from(species.wrapping_sub(1)))
        .cloned()
        .unwrap_or_default();
    if let Some(&(_, id)) = learnset.iter().find(|(l, _)| *l == level) {
        let which = gb.r8(W_WHICH_POKEMON);
        let moves = W_PARTY_MON1_MOVES + u16::from(which) * PARTYMON;
        if !(0..4).any(|i| gb.r8(moves + i) == id) {
            gb.w8(W_MOVE_NUM, id);
            gb.w8(W_NAMED_OBJECT_INDEX, id);
            get_move_name_vblank(gb, id, None).await;
            copy_to_string_buffer_vblank(gb).await;
            learn_move(gb).await?;
        }
    }
    let species = gb.r8(crate::ram::W_CUR_PARTY_SPECIES);
    gb.w8(crate::ram::W_POKEDEX_NUM, species);
    Ok(())
}
