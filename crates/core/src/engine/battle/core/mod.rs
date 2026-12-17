//! `engine/battle/core.asm`: `CopyUncompressedPicToHL` (ETAP R7a: Pokémon na ekranie tytułowym).

pub mod disobedience;
pub mod mirror_move;
pub mod status;
pub mod turn;

use crate::engine::battle::animations::write_tile;
use crate::mem::Gb;

/// Wpisuje do `wTileMap` od `hl` numery kafelków obrazka 7×7 kolumnami: `a`, `a + 1`, … w dół, potem w prawo
/// (przy `wSpriteFlipped` — od prawej kolumny w lewo).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `CopyUncompressedPicToHL` (`lb bc, 7, 7`, `.loop`, `.innerLoop`, `.flipped`:
/// start 6 kolumn w prawo, `dec hl` po kolumnie); `CopyUncompressedPicToTilemap` (`hStartTileID`).
///
/// # Uproszczenia
/// Brak.
pub fn copy_uncompressed_pic_to_hl(gb: &mut Gb, hl: u16, a: u8) {
    let flipped = gb.wram.sprite_flipped != 0;
    let mut tile = a;
    for column in 0..7_u16 {
        let x = if flipped { 6 - column } else { column };
        for row in 0..7_u16 {
            write_tile(gb, hl.wrapping_add(row * 20).wrapping_add(x), tile);
            tile = tile.wrapping_add(1);
        }
    }
}

use crate::engine::battle::animations::{copy_downscaled_mon_tiles, play_move_animation};
use crate::engine::battle::battle_transitions::battle_transition;
use crate::engine::battle::common_text::{print_beginning_battle_text, print_send_out_mon_message};
use crate::engine::battle::draw_hud_pokeball_gfx::{place_enemy_hud_tiles, place_player_hud_tiles};
use crate::engine::battle::end_of_battle::end_of_battle;
use crate::engine::battle::init_battle_variables::init_battle_variables;
use crate::engine::battle::scale_sprites::scale_sprite_by_two;
use crate::engine::battle::wild_encounters::try_do_wild_encounter;
use crate::engine::gfx::hp_bar::{draw_hp_bar, get_health_bar_color, get_hp_bar_length};
use crate::engine::menus::text_box::display_text_box_id;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::engine::pokemon::add_mon::{calc_stat_value, take_stat_interrupt, write_moves};
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound_wait_for_current, wait_for_sound_to_finish};
use crate::home::clear_sprites::{clear_sprites, hide_sprites};
use crate::home::copy2::{
    clear_screen, copy_video_data, copy_video_data_double_tiles, load_screen_tiles_from_buffer1,
    save_screen_tiles_to_buffer1,
};
use crate::home::delay::delay_frames;
use crate::home::lcd::{disable_lcd, enable_lcd};
use crate::home::load_font::{load_font_tile_patterns, load_hp_bar_and_status_tile_patterns};
use crate::home::names::get_mon_name;
use crate::home::palettes::{delay3, run_palette_command};
use crate::home::pics::load_mon_front_sprite;
use crate::home::pokemon::{get_mon_header, index_to_pokedex};
use crate::home::print_num::{LEFT_ALIGN, print_number};
use crate::home::random::random_with_carry;
use crate::home::text::{Src, clear_screen_area, coord, poke, print_text};
use crate::home::vblank::delay_frame;
use crate::home::vblank::vblank_interrupt;
use crate::home::window::{handle_menu_input, place_unfilled_arrow_menu_cursor};
use crate::hw::{
    ATKDEFDV_TRAINER, BATTLE_MENU_TEMPLATE, BATTLE_TYPE_OLD_MAN, BATTLE_TYPE_SAFARI, BIT_BATTLE_SHIFT,
    BIT_DEBUG_MODE, BIT_LOW_HEALTH_ALARM, BIT_TEXT_DELAY, HP_BAR_RED, LINK_STATE_BATTLING, MESSAGE_BOX,
    MON_GHOST, NUM_STAT_MODS, OPP_ID_OFFSET, PAD_A, PAD_B, PAD_LEFT, PAD_RIGHT, POKEMON_TOWER_1F,
    POKEMON_TOWER_7F, POOF_ANIM, RESTLESS_SOUL, SAFARI_BATTLE_MENU_TEMPLATE, SILPH_SCOPE, SPDSPCDV_TRAINER,
};
use crate::mem::V_CHARS2;
use crate::ram::{
    H_ENEMY_SPEED, H_WHOSE_TURN, W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, W_BAG_ITEMS, W_BATTLE_MON_ATTACK,
    W_BATTLE_MON_DVS, W_BATTLE_MON_HP, W_BATTLE_MON_LEVEL, W_BATTLE_MON_NICK, W_BATTLE_MON_PP,
    W_BATTLE_MON_SPECIES, W_BATTLE_MON_SPECIES2, W_BATTLE_MON_SPEED, W_BATTLE_MON_STATUS, W_BATTLE_RESULT,
    W_BATTLE_TYPE, W_BOOST_EXP_BY_EXP_ALL, W_BUFFER, W_CHANNEL_SOUND_IDS, W_DAMAGE_MULTIPLIERS,
    W_DOWNSCALED_MON_SIZE, W_ENEMY_BATTLE_STATUS1, W_ENEMY_BATTLE_STATUS3, W_ENEMY_HP_BAR_COLOR,
    W_ENEMY_MON_ACTUAL_CATCH_RATE, W_ENEMY_MON_ATTACK, W_ENEMY_MON_BASE_EXP, W_ENEMY_MON_BASE_STATS,
    W_ENEMY_MON_CATCH_RATE, W_ENEMY_MON_DVS, W_ENEMY_MON_HP, W_ENEMY_MON_LEVEL, W_ENEMY_MON_MAX_HP,
    W_ENEMY_MON_MOVES, W_ENEMY_MON_NICK, W_ENEMY_MON_PP, W_ENEMY_MON_SPECIES, W_ENEMY_MON_SPECIES2,
    W_ENEMY_MON_SPEED, W_ENEMY_MON_STAT_MODS, W_ENEMY_MON_STATUS, W_ENEMY_MON_TYPE1, W_ENEMY_MON_TYPE2,
    W_ENEMY_MON_UNMODIFIED_LEVEL, W_ENEMY_MON1_HP, W_FIRST_MONS_NOT_OUT_YET, W_FORCE_PLAYER_TO_CHOOSE_MON,
    W_HP_BAR_TYPE, W_IS_IN_BATTLE, W_LEARNING_MOVES_FROM_DAY_CARE, W_LOADED_MON, W_LOADED_MON_HP,
    W_LOADED_MON_LEVEL, W_LOADED_MON_MAX_HP, W_LOADED_MON_SPECIES, W_LOADED_MON_STATUS, W_LOW_HEALTH_ALARM,
    W_LOW_HEALTH_ALARM_DISABLED, W_MAP_PAL_OFFSET, W_MONH_SPRITE_DIM, W_NUM_BAG_ITEMS, W_NUM_RUN_ATTEMPTS,
    W_OBTAINED_BADGES, W_PARTY_FOUGHT_CURRENT_ENEMY_FLAGS, W_PARTY_GAIN_EXP_FLAGS, W_PARTY_MON_NICKS,
    W_PLAYER_DISABLED_MOVE, W_PLAYER_DISABLED_MOVE_NUMBER, W_PLAYER_HP_BAR_COLOR, W_PLAYER_MON_ATTACK_MOD,
    W_PLAYER_MON_MINIMIZED, W_PLAYER_MON_NUMBER, W_PLAYER_MON_UNMODIFIED_LEVEL, W_PLAYER_MOVE_LIST_INDEX,
    W_PLAYER_MOVE_NUM, W_PLAYER_STATS_TO_DOUBLE, W_PLAYER_USED_MOVE, W_SAVED_TILE_ANIMATIONS,
    W_TEMP_BYTE_VALUE, W_TRAINER_CLASS, W_TRANSFORMED_ENEMY_MON_ORIGINAL_DVS,
};

/// `vFrontPic` (`vChars2`, kafelek 0).
pub(crate) const V_FRONT_PIC: u16 = V_CHARS2;
/// `vBackPic` (`vFrontPic` + 7 × 7 kafelków).
pub(crate) const V_BACK_PIC: u16 = V_CHARS2 + 49;
/// `wShadowOAM`.
const SHADOW_OAM: u16 = 0xC300;
/// `hSlideAmount` / `hOAMTile` / `hBaseTileID` ($FF8B).
const H_FF8B: u16 = 0xFF8B;
/// `wPartyMon1HP`.
const W_PARTY_MON1_HP: u16 = 0xD16C;
/// `wPartyMon1Species`.
const W_PARTY_MONS: u16 = 0xD16B;
/// `wPartyCount`.
const W_PARTY_COUNT: u16 = 0xD163;
/// `wPartySpecies`.
const W_PARTY_SPECIES: u16 = 0xD164;
/// `wSerialExchangeNybbleReceiveData`.
const W_SERIAL_NYBBLE: u16 = 0xCC3E;
/// Status: bity `PSN`, `BRN`, `FRZ`, `PAR` i maska snu.
const PSN: u8 = 3;
/// `BRN`.
const BRN: u8 = 4;
/// `FRZ`.
const FRZ: u8 = 5;
/// `PAR`.
const PAR: u8 = 6;
/// `SLP_MASK`.
const SLP_MASK: u8 = 0b111;
/// `USING_TRAPPING_MOVE`.
const USING_TRAPPING_MOVE: u8 = 5;
/// `wEnemyBattleStatus3`: `TRANSFORMED`.
const TRANSFORMED: u8 = 3;
/// `MAX_STAT_VALUE`.
const MAX_STAT_VALUE: u16 = 999;
/// Kafelek spacji.
const SPACE: u8 = 0x7F;

/// `BattleRandom`: losowy bajt; poza walką przez kabel to `Random` z przeniesieniem z `cp LINK_STATE_BATTLING`.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `BattleRandom`.
///
/// # Uproszczenia
/// Wspólny generator walki przez kabel — nie ma walk przez kabel.
pub fn battle_random(gb: &mut Gb) -> u8 {
    let carry = gb.wram.link_state < LINK_STATE_BATTLING;
    random_with_carry(gb, carry).0
}

/// Walka po kroku na mapie: trener (`wCurOpponent`) albo próba spotkania z dzikim Pokémonem; `true` = była walka.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `InitBattle`, `InitOpponent`, `DetermineWildOpponent`, `InitBattleCommon`
/// (`wMapPalOffset` i `wLetterPrintingDelayFlags` zapamiętane, bez opóźnienia liter), `_InitBattleCommon` (koniec).
///
/// # Errors
/// Soft reset w tekstach i menu walki.
pub async fn init_battle(gb: &mut Gb) -> GameResult<bool> {
    let opponent = gb.wram.cur_opponent;
    if opponent != 0 {
        gb.wram.cur_party_species = opponent;
        gb.w8(W_ENEMY_MON_SPECIES2, opponent);
    } else {
        if gb.wram.status_flags6 & (1 << BIT_DEBUG_MODE) != 0 && gb.hram.joy_held & PAD_B != 0 {
            return Ok(false);
        }
        if gb.wram.number_of_no_random_battle_steps_left != 0 {
            return Ok(false);
        }
        if !try_do_wild_encounter(gb).await? {
            return Ok(false);
        }
    }
    init_battle_common(gb).await
}

/// Walka po rozstrzygnięciu przeciwnika (`wEnemyMonSpecies2`, `wCurEnemyLevel`); `true` = była walka.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `InitBattleCommon` (gałąź trenera i `jp c, InitWildBattle`), koniec
/// `_InitBattleCommon`.
///
/// # Errors
/// Soft reset w tekstach i menu walki.
pub async fn init_battle_common(gb: &mut Gb) -> GameResult<bool> {
    let map_pal_offset = gb.r8(W_MAP_PAL_OFFSET);
    let letter_flags = gb.wram.letter_printing_delay_flags;
    gb.wram.letter_printing_delay_flags &= !(1 << BIT_TEXT_DELAY);
    init_battle_variables(gb).await;
    let opponent = gb.r8(W_ENEMY_MON_SPECIES2);
    if opponent >= OPP_ID_OFFSET {
        init_trainer_battle(gb, opponent - OPP_ID_OFFSET).await?;
    } else {
        init_wild_battle(gb).await?;
    }
    gb.wram.letter_printing_delay_flags = letter_flags;
    gb.w8(W_MAP_PAL_OFFSET, map_pal_offset);
    gb.hram.tile_animations = gb.r8(W_SAVED_TILE_ANIMATIONS);
    Ok(true)
}

/// Walka z trenerem klasy `class`: nazwa, obrazek i nagroda, drużyna, przejście, obrazek trenera i wspólny
/// początek walki.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `InitBattleCommon` (od `ld [wTrainerClass], a`: `GetTrainerInformation`,
/// `ReadTrainer`, `DoBattleTransitionAndInitBattleVariables`, `_LoadTrainerPic`, `wAICount` = $FF,
/// `CopyUncompressedPicToTilemap` w (12, 0), `wEnemyMonPartyPos` = $FF, `wIsInBattle` = 2), `_InitBattleCommon`.
///
/// # Errors
/// Soft reset w tekstach i menu walki.
async fn init_trainer_battle(gb: &mut Gb, class: u8) -> GameResult {
    gb.w8(W_TRAINER_CLASS, class);
    crate::home::trainers2::get_trainer_information(gb);
    crate::engine::battle::read_trainer_party::read_trainer(gb).await;
    do_battle_transition_and_init_battle_variables(gb).await;
    load_trainer_pic(gb).await;
    gb.w8(W_ENEMY_MON_SPECIES2, 0);
    gb.hram.start_tile_id = 0;
    gb.w8(crate::ram::W_AI_COUNT, 0xFF);
    copy_uncompressed_pic_to_hl(gb, coord(12, 0), 0);
    gb.w8(crate::ram::W_ENEMY_MON_PARTY_POS, 0xFF);
    gb.w8(W_IS_IN_BATTLE, 2);
    init_battle_common_(gb).await
}

/// Obrazek trenera `wTrainerClass` do `vFrontPic` (7 × 7 kafelków).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `_LoadTrainerPic` (`UncompressSpriteFromDE`, `LoadUncompressedSpriteData` z $77).
///
/// # Zgodność ze sprzętem
/// Czas dekompresji: w testach z wyroczni `# pc`, w grze z tabeli obrazków trenerów
/// ([`crate::home::pics::load_trainer_pic_tiles`]).
///
/// # Uproszczenia
/// Obrazek wybiera numer klasy (`wTrainerPicPointer` w porcie nie zawiera adresu ROM-u); walka przez kabel
/// (`RedPicFront`) nie istnieje.
pub async fn load_trainer_pic(gb: &mut Gb) {
    let class = gb.r8(W_TRAINER_CLASS);
    let Some(pic) = gb
        .data
        .battle
        .trainers
        .pics
        .get(usize::from(class.wrapping_sub(1)))
        .cloned()
    else {
        return;
    };
    crate::home::pics::load_trainer_pic_tiles(gb, &pic, V_FRONT_PIC).await;
}

/// Walka z dzikim Pokémonem: dane przeciwnika, przejście, obrazek (albo duch) i wspólny początek walki.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `InitWildBattle` (`.isGhost`, `.isNoGhost`, `.spriteLoaded`), `_InitBattleCommon`.
///
/// # Errors
/// Soft reset w tekstach i menu walki.
async fn init_wild_battle(gb: &mut Gb) -> GameResult {
    gb.w8(W_IS_IN_BATTLE, 1);
    load_enemy_mon_data(gb).await;
    do_battle_transition_and_init_battle_variables(gb).await;
    if gb.wram.cur_opponent == RESTLESS_SOUL || is_ghost_battle(gb) {
        gb.w8(W_MONH_SPRITE_DIM, 0x66);
        let ghost = b"GHOST";
        let name: Vec<u8> = ghost
            .iter()
            .map(|c| {
                gb.data
                    .text
                    .encode(&char::from(*c).to_string())
                    .and_then(|b| b.first().copied())
                    .unwrap_or(0)
            })
            .chain([crate::hw::ch::TERMINATOR])
            .collect();
        for (i, byte) in (0..).zip(name) {
            gb.w8(W_ENEMY_MON_NICK + i, byte);
        }
        let species = gb.wram.cur_party_species;
        gb.wram.cur_party_species = MON_GHOST;
        let pic = gb.data.battle.ghost.clone();
        crate::home::pics::load_pic(gb, &pic, V_FRONT_PIC).await;
        gb.wram.cur_party_species = species;
    } else {
        load_mon_front_sprite(gb, V_FRONT_PIC).await;
    }
    gb.w8(W_TRAINER_CLASS, 0);
    gb.hram.start_tile_id = 0;
    copy_uncompressed_pic_to_hl(gb, coord(12, 0), 0);
    init_battle_common_(gb).await
}

/// Czy to walka z duchem: dziki Pokémon w Pokémon Tower bez SILPH SCOPE w torbie.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `IsGhostBattle`; `home/map_objects.asm` → `IsItemInBag`.
#[must_use]
pub fn is_ghost_battle(gb: &Gb) -> bool {
    if gb.r8(W_IS_IN_BATTLE) != 1 {
        return false;
    }
    let map = gb.wram.cur_map;
    if !(POKEMON_TOWER_1F..=POKEMON_TOWER_7F).contains(&map) {
        return false;
    }
    let count = gb.r8(W_NUM_BAG_ITEMS);
    !(0..u16::from(count)).any(|i| gb.r8(W_BAG_ITEMS + i * 2) == SILPH_SCOPE)
}

/// Wspólny początek walki: sylwetki, HUD przeciwnika (dziki Pokémon), `StartBattle`, `EndOfBattle`.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `_InitBattleCommon` (do `callfar EndOfBattle`).
///
/// # Errors
/// Soft reset w tekstach i menu walki.
async fn init_battle_common_(gb: &mut Gb) -> GameResult {
    run_palette_command(gb); // SET_PAL_BATTLE_BLACK
    slide_player_and_enemy_silhouettes_on_screen(gb).await?;
    gb.hram.auto_bg_transfer_enabled = 0;
    print_text(
        gb,
        Src::Bytes(std::rc::Rc::from(vec![crate::hw::ch::TERMINATOR]), 0),
    )
    .await?;
    save_screen_tiles_to_buffer1(gb);
    clear_screen(gb).await;
    gb.hram.auto_bg_transfer_dest = 0x9800;
    gb.hram.auto_bg_transfer_enabled = 1;
    delay3(gb).await;
    gb.hram.auto_bg_transfer_dest = 0x9C00;
    load_screen_tiles_from_buffer1(gb);
    clear_screen_area(gb, coord(9, 7), 5, 10);
    clear_screen_area(gb, coord(1, 0), 4, 10);
    clear_sprites(gb);
    if gb.r8(W_IS_IN_BATTLE) == 1 {
        draw_enemy_hud_and_hp_bar(gb);
    }
    start_battle(gb).await?;
    end_of_battle(gb).await?;
    Ok(())
}

/// Dane dzikiego Pokémona `wEnemyMonSpecies2` na poziomie `wCurEnemyLevel`: DV losowe, statystyki, ruchy z poziomu,
/// PP, nazwa, flaga „widziany” w Pokédexie, modyfikatory statystyk 7.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `LoadEnemyMonData` (`.storeDVs`, `.copyTypes`, `.copyStandardMoves`,
/// `.loadMovePPs`, `.copyBaseStatsLoop`, `.statModLoop`); `home/move_mon.asm` → `CalcStats`.
///
/// # Zgodność ze sprzętem
/// DV: pierwszy `BattleRandom` → szybkość/specjalna, drugi → atak/obrona. Statystyki zapisywane po kolei — VBlank
/// w środku `CalcStat` (mnożenie i dzielenie) w testach z golden trace'u (D60), w grze bez przerwania.
///
/// W walce z trenerem (ETAP R24) DV stałe (`ATKDEFDV_TRAINER`, `SPDSPCDV_TRAINER`), HP, status i ruchy z drużyny
/// przeciwnika (`wWhichPokemon`), pozycja do `wEnemyMonPartyPos`.
///
/// # Uproszczenia
/// Walka przez kabel (`LoadEnemyMonFromParty`) nie istnieje.
pub async fn load_enemy_mon_data(gb: &mut Gb) {
    let species = gb.r8(W_ENEMY_MON_SPECIES2);
    gb.w8(W_ENEMY_MON_SPECIES, species);
    gb.wram.cur_species = species;
    get_mon_header(gb);
    let (atk_def, spd_spc) = if gb.r8(W_ENEMY_BATTLE_STATUS3) & (1 << TRANSFORMED) != 0 {
        (
            gb.r8(W_TRANSFORMED_ENEMY_MON_ORIGINAL_DVS),
            gb.r8(W_TRANSFORMED_ENEMY_MON_ORIGINAL_DVS + 1),
        )
    } else if gb.r8(W_IS_IN_BATTLE) == 2 {
        (ATKDEFDV_TRAINER, SPDSPCDV_TRAINER)
    } else {
        let b = battle_random(gb);
        let a = battle_random(gb);
        (a, b)
    };
    gb.w8(W_ENEMY_MON_DVS, atk_def);
    gb.w8(W_ENEMY_MON_DVS + 1, spd_spc);
    let level = gb.wram.cur_enemy_level;
    gb.w8(W_ENEMY_MON_LEVEL, level);
    let header = gb.wram.mon_header;
    for stat in 1..=5_u8 {
        if take_stat_interrupt(gb) == Some(true) {
            vblank_interrupt(gb).await;
        }
        let value = calc_stat_value(&header, [atk_def, spd_spc], stat, level);
        gb.w16be(W_ENEMY_MON_MAX_HP + u16::from(stat - 1) * 2, value);
    }
    let trainer = gb.r8(W_IS_IN_BATTLE) == 2;
    let party_mon = W_ENEMY_MON1_HP.wrapping_add(u16::from(gb.wram.which_pokemon) * 44);
    if trainer {
        // .copyHPAndStatusFromPartyData
        let hp = gb.r16be(party_mon);
        gb.w16be(W_ENEMY_MON_HP, hp);
        gb.w8(crate::ram::W_ENEMY_MON_PARTY_POS, gb.wram.which_pokemon);
        gb.w8(W_ENEMY_MON_STATUS, gb.r8(party_mon.wrapping_add(3)));
    } else if gb.r8(W_ENEMY_BATTLE_STATUS3) & (1 << TRANSFORMED) == 0 {
        let max = gb.r16be(W_ENEMY_MON_MAX_HP);
        gb.w16be(W_ENEMY_MON_HP, max);
        gb.w8(W_ENEMY_MON_STATUS, 0);
    }
    gb.w8(W_ENEMY_MON_TYPE1, header[6]);
    gb.w8(W_ENEMY_MON_TYPE2, header[7]);
    gb.w8(W_ENEMY_MON_CATCH_RATE, header[8]);
    if trainer {
        // Ruchy z drużyny trenera (`wEnemyMon1Moves` + pozycja × 44).
        gb.copy_mem(party_mon.wrapping_add(7), W_ENEMY_MON_MOVES, 4);
    } else {
        let mut moves = [header[15], header[16], header[17], header[18]];
        gb.w8(W_LEARNING_MOVES_FROM_DAY_CARE, 0);
        write_moves(gb, &mut moves, species, level);
        for (i, id) in (0..).zip(moves) {
            gb.w8(W_ENEMY_MON_MOVES + i, id);
        }
    }
    load_move_pps(gb, W_ENEMY_MON_MOVES, W_ENEMY_MON_PP).await;
    for i in 0..5 {
        // ETAP R12: VBlank bywa w `.copyBaseStatsLoop` (DE = cel; `+2` — po `ld [de], a`; wyrocznia `# pc`).
        let hit = crate::home::update_sprites::oracle(gb).is_some_and(|(label, _, regs)| {
            label == "LoadEnemyMonData.copyBaseStatsLoop"
                && regs.is_some_and(|(_, de, offset)| {
                    de.wrapping_add(u16::from(offset == 2))
                        .wrapping_sub(W_ENEMY_MON_BASE_STATS)
                        == i
                })
        });
        if hit {
            crate::home::update_sprites::work_vblank(gb, false).await;
        }
        gb.w8(W_ENEMY_MON_BASE_STATS + i, header[1 + usize::from(i)]);
    }
    gb.w8(W_ENEMY_MON_ACTUAL_CATCH_RATE, header[8]);
    gb.w8(W_ENEMY_MON_BASE_EXP, header[9]);
    gb.wram.pokedex_num = species; // wNamedObjectIndex
    // ETAP R21: po złapaniu VBlank bywa w `AddNTimes` z `GetMonName` (DE zostaje na `wEnemyMonBaseExp`;
    // wyrocznia `# pc`, w grze bez).
    let in_get_mon_name = crate::home::update_sprites::oracle(gb).is_some_and(|(label, _, regs)| {
        label.starts_with("AddNTimes") && regs.is_some_and(|(_, de, _)| de == W_ENEMY_MON_BASE_STATS + 6)
    });
    if in_get_mon_name {
        crate::home::update_sprites::work_vblank(gb, false).await;
    }
    get_mon_name(gb);
    gb.copy_mem(W_NAME_BUFFER_ADDR, W_ENEMY_MON_NICK, 11);
    let dex = index_to_pokedex(gb, species);
    gb.wram.pokedex_num = dex;
    if let Some(bit) = dex.checked_sub(1)
        && let Some(byte) = gb.wram.pokedex_seen.get_mut(usize::from(bit / 8))
    {
        *byte |= 1 << (bit % 8);
    }
    gb.copy_mem(W_ENEMY_MON_LEVEL, W_ENEMY_MON_UNMODIFIED_LEVEL, 11);
    gb.fill_mem(W_ENEMY_MON_STAT_MODS, u16::from(NUM_STAT_MODS), 7);
}

/// `wNameBuffer`.
const W_NAME_BUFFER_ADDR: u16 = 0xCD6D;

/// PP ruchów z `Moves` (bajt `MOVE_PP`) dla 4 ruchów od `moves` do `pp`.
///
/// # Źródło asm
/// `engine/pokemon/add_mon.asm` → `LoadMovePPs`, `AddPartyMon_WriteMovePP` (dane ruchu przez `wMoveData`,
/// `FarCopyData` z bankiem w `wBuffer`).
///
/// # Zgodność ze sprzętem
/// VBlank przy pierwszym ruchu, gdy praca przekracza klatkę ([`crate::home::update_sprites::work_vblank`]).
async fn load_move_pps(gb: &mut Gb, moves: u16, pp: u16) {
    for i in 0..4 {
        let id = gb.r8(moves + i);
        let value = if id == 0 {
            0
        } else {
            // `AddNTimes` (pozycja ruchu w `Moves`): w trace'ach dzikich walk tu kończy się klatka pracy
            // `LoadEnemyMonData` (statystyki, ruchy) — w grze przy pierwszym ruchu.
            // ETAP R12: w testach tylko przy wyroczni `AddNTimes` (gdy praca jest krótsza, VBlank wypada dalej);
            // ETAP R20: ruch rozstrzyga DE (`wEnemyMonPP` − 1 + numer ruchu), np. drugi ruch przy krótszej pracy.
            let this_move = crate::home::update_sprites::oracle(gb).map_or(i == 0, |(_, _, regs)| {
                regs.map_or(i == 0, |(_, de, _)| de == pp.wrapping_sub(1).wrapping_add(i))
            });
            if this_move {
                crate::home::update_sprites::work_vblank_at(gb, "AddNTimes", true).await;
            }
            let data = gb
                .data
                .pokemon
                .moves
                .get(usize::from(id - 1))
                .copied()
                .unwrap_or_default();
            let bank = gb.data.pokemon.moves_bank;
            gb.w8(W_BUFFER, bank); // `FarCopyData` zapamiętuje bank w `wBuffer`
            gb.copy_bytes_to(W_NAME_BUFFER_ADDR, &data); // wMoveData
            data[5]
        };
        gb.w8(pp + i, value);
    }
}

/// Przejście do walki i zerowanie zmiennych: kafelki HUD, czysty ekran.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `DoBattleTransitionAndInitBattleVariables` (`.next`), `LoadHudAndHpBarAndStatusTilePatterns`.
///
/// # Uproszczenia
/// Walka przez kabel (`DisplayLinkBattleVersusTextBox`) — nie ma walk przez kabel.
async fn do_battle_transition_and_init_battle_variables(gb: &mut Gb) {
    delay_frame(gb).await;
    battle_transition(gb).await;
    load_hud_and_hp_bar_and_status_tile_patterns(gb).await;
    gb.hram.auto_bg_transfer_enabled = 1;
    gb.wram.update_sprites_enabled = 0xFF;
    clear_sprites(gb);
    clear_screen(gb).await;
    gb.hram.auto_bg_transfer_enabled = 0;
    gb.hram.wy = 0;
    gb.io.wy = 0;
    gb.hram.tile_animations = 0;
    gb.fill_mem(W_PLAYER_STATS_TO_DOUBLE, 5, 0);
    gb.w8(W_PLAYER_DISABLED_MOVE, 0);
}

/// Kafelki pasków HP, statusów i ramek HUD walki.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `LoadHudAndHpBarAndStatusTilePatterns`, `LoadHudTilePatterns` (LCD włączony:
/// `CopyVideoDataDouble` do `vChars2` $6D i $73; wyłączony: `FarCopyDataDouble` od razu).
pub async fn load_hud_and_hp_bar_and_status_tile_patterns(gb: &mut Gb) {
    load_hp_bar_and_status_tile_patterns(gb).await;
    load_hud_tile_patterns(gb).await;
}

/// `LoadHudTilePatterns`.
pub(crate) async fn load_hud_tile_patterns(gb: &mut Gb) {
    let first = gb.data.battle.hud_tiles1.clone();
    let second = gb.data.battle.hud_tiles2.clone();
    if gb.io.lcd_on() {
        copy_video_data_double_tiles(gb, V_CHARS2 + 0x6D, &first).await;
        copy_video_data_double_tiles(gb, V_CHARS2 + 0x73, &second).await;
    } else {
        gb.vram.write_tiles(V_CHARS2 + 0x6D, &first);
        gb.vram.write_tiles(V_CHARS2 + 0x73, &second);
    }
}

/// Wsuwa sylwetki gracza (z tyłu) i przeciwnika na ekran, potem pokazuje obrazki i tekst początku walki.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `SlidePlayerAndEnemySilhouettesOnScreen` (`.clearBackgroundLoop`, `.copyRowLoop`,
/// `.slideSilhouettesLoop`), `SetScrollXForSlidingPlayerBodyLeft` (zapis `rSCX` w liniach $40 i $60),
/// `SlidePlayerHeadLeft` (21 wpisów OAM o 2 piksele w lewo).
///
/// # Zgodność ze sprzętem
/// Pętla czeka na linię $40 — pierwszy obrót jeszcze w klatce po `DelayFrame`, każdy następny w kolejnej (72 obroty
/// = 71 przerwań VBlank). Ciało gracza przesuwa się `rSCX` w liniach $40–$5F, przeciwnik — `hSCX`, głowa — OAM.
///
/// # Errors
/// Soft reset w tekście.
async fn slide_player_and_enemy_silhouettes_on_screen(gb: &mut Gb) -> GameResult {
    load_player_back_pic(gb).await;
    gb.wram.text_box_id = MESSAGE_BOX;
    display_text_box_id(gb).await?;
    clear_screen_area(gb, coord(1, 5), 3, 7);
    disable_lcd(gb);
    load_font_tile_patterns(gb).await;
    load_hud_and_hp_bar_and_status_tile_patterns(gb).await;
    gb.vram.bg_map0.fill(SPACE);
    for row in 0..18 {
        for column in 0..20 {
            let tile = gb.wram.tile_map.get(row * 20 + column).copied().unwrap_or(SPACE);
            if let Some(slot) = gb.vram.bg_map0.get_mut(row * 32 + column) {
                *slot = tile;
            }
        }
    }
    enable_lcd(gb);
    gb.hram.wy = 0x90;
    gb.io.wy = 0x90;
    gb.hram.tile_animations = 0;
    gb.hram.scy = 0;
    gb.wram.update_sprites_enabled = 0xFF;
    delay3(gb).await;
    gb.hram.auto_bg_transfer_enabled = 0;
    let mut b: u8 = 0x70;
    let mut c: u8 = 0x90;
    gb.hram.scx = c;
    delay_frame(gb).await;
    gb.io.bgp = 0b1110_0100;
    gb.io.obp0 = 0b1110_0100;
    gb.io.obp1 = 0b1110_0100;
    let mut first = true;
    loop {
        if !first {
            vblank_interrupt(gb).await;
        }
        first = false;
        crate::engine::movie::title2::scroll_between(gb, b, 0x40);
        b = b.wrapping_add(2);
        crate::engine::movie::title2::scroll_between(gb, 0, 0x60);
        for entry in gb.wram.shadow_oam.as_chunks_mut::<4>().0.iter_mut().take(21) {
            entry[1] = entry[1].wrapping_sub(2);
        }
        gb.hram.scx = c;
        c = c.wrapping_sub(2);
        if c == 0 {
            break;
        }
    }
    gb.hram.auto_bg_transfer_enabled = 1;
    gb.hram.start_tile_id = 0x31;
    copy_uncompressed_pic_to_hl(gb, coord(1, 5), 0x31);
    gb.hram.wy = 0;
    gb.io.wy = 0;
    gb.hram.auto_bg_transfer_enabled = 1;
    delay3(gb).await;
    run_palette_command(gb); // SET_PAL_BATTLE
    hide_sprites(gb);
    print_beginning_battle_text(gb).await
}

/// Czas obrazka gracza z tyłu w klatkach, zmierzony w emulatorze (D49): przerwania VBlank w dekompresji
/// (`UncompressSpriteData`) i `ScaleSpriteByTwo` oraz w `InterlaceMergeSpriteBuffers` (przed `CopyVideoData`).
/// Obrazki Pokémonów — razem z tabeli pomiaru (`home::pomiary::BACK_UNCOMPRESS_FRAMES`, D66).
const BACK_PIC_FRAMES: &[(&str, u8, u8)] = &[("RED", 14, 1)];

/// Przerwania VBlank w dekompresji i powiększaniu obrazka z tyłu `name` (0 dla nieznanego). W testach zgodności
/// liczba z wyroczni `# pc` (kolejne klatki z etykietą procedury dekompresji): czas zależy od fazy klatki, w której
/// praca się zaczyna (ETAP R15: obrazek gracza narysowany od nowa po zastępcy — 14 zamiast 15 klatek); w grze z tabeli
/// pomiaru (D49, D66).
async fn back_pic_uncompress(gb: &mut Gb, name: &str) {
    if gb.vblank_labels.is_some() && back_pic_uncompress_oracle(gb) {
        while back_pic_uncompress_oracle(gb) {
            vblank_interrupt(gb).await;
        }
        return;
    }
    let frames = BACK_PIC_FRAMES
        .iter()
        .find(|(n, ..)| *n == name)
        .map(|(_, f, _)| *f)
        .or_else(|| {
            crate::home::pomiary::BACK_UNCOMPRESS_FRAMES
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, f)| *f)
        })
        .unwrap_or(0);
    for _ in 0..frames {
        vblank_interrupt(gb).await;
    }
}

/// Czy wyrocznia `# pc` bieżącej klatki wskazuje procedurę dekompresji ([`UNCOMPRESS_LABELS`]).
fn back_pic_uncompress_oracle(gb: &Gb) -> bool {
    crate::home::update_sprites::oracle(gb).is_some_and(|(label, ..)| {
        let base = label.split('.').next().unwrap_or("");
        crate::home::pics::UNCOMPRESS_LABELS.contains(&base)
    })
}

/// Przerwania VBlank w `InterlaceMergeSpriteBuffers` obrazka z tyłu `name`.
async fn back_pic_interlace(gb: &mut Gb, name: &str) {
    // ETAP R24: w testach liczba klatek z wyroczni `# pc` (w walce z trenerem przeplatanie mieści się w klatce).
    if gb.vblank_labels.is_some() {
        while crate::home::update_sprites::oracle(gb)
            .is_some_and(|(label, ..)| label.split('.').next() == Some("InterlaceMergeSpriteBuffers"))
        {
            vblank_interrupt(gb).await;
        }
        return;
    }
    let frames = BACK_PIC_FRAMES
        .iter()
        .find(|(n, ..)| *n == name)
        .map_or(0, |(.., f)| *f);
    for _ in 0..frames {
        vblank_interrupt(gb).await;
    }
}

/// Obrazek gracza (albo starca) z tyłu: kafelki do `vBackPic` i `vSprites`, głowa jako 21 sprite'ów.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `LoadPlayerBackPic` (`.loop`, `.innerLoop`: OAM Y = $38 + 8 × wiersz, X = $A0 +
/// 8 × kolumna, kafelek = 7 × kolumna + wiersz), `InterlaceMergeSpriteBuffers` (`CopyVideoData` do `vBackPic`),
/// kopia `sSpriteBuffer1` do `vSprites`, `CopyUncompressedPicToTilemap` od (1, 5).
///
/// # Uproszczenia
/// Dekompresja `.pic` z tabeli czasu (D49), grafika z PNG ([`scale_sprite_by_two`]).
async fn load_player_back_pic(gb: &mut Gb) {
    let old_man = gb.r8(W_BATTLE_TYPE) == BATTLE_TYPE_OLD_MAN;
    let pic = if old_man {
        gb.data.battle.old_man_back.clone()
    } else {
        gb.data.battle.red_back.clone()
    };
    back_pic_uncompress(gb, &pic.name).await;
    let tiles = scale_sprite_by_two(&pic);
    let mut tile = 0_u8;
    for column in 0..7_u8 {
        for row in 0..3_u8 {
            let at = SHADOW_OAM + u16::from(column * 3 + row) * 4;
            gb.w8(at, 0x38 + row * 8);
            gb.w8(at + 1, 0xA0 + column * 8);
            gb.w8(at + 2, tile);
            tile = tile.wrapping_add(1);
        }
        tile = tile.wrapping_add(4);
    }
    gb.w8(H_FF8B, tile); // hOAMTile
    back_pic_interlace(gb, &pic.name).await;
    copy_video_data(gb, V_BACK_PIC, &tiles).await;
    copy_video_data(gb, 0, &tiles).await;
    gb.hram.start_tile_id = 0x31;
    copy_uncompressed_pic_to_hl(gb, coord(1, 5), 0x31);
}

/// Obrazek z tyłu Pokémona `wBattleMonSpecies2`: czyszczenie miejsca, kafelki do `vBackPic` i kopia do `vSprites`.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `LoadMonBackPic` (`ClearScreenArea` (1, 5) 7 × 8, `UncompressMonSprite`,
/// `ScaleSpriteByTwo`, `InterlaceMergeSpriteBuffers`, `CopyVideoData` `vBackPic` → `vSprites`).
///
/// # Uproszczenia
/// Jak [`load_player_back_pic`].
pub(crate) async fn load_mon_back_pic(gb: &mut Gb) {
    let species = gb.r8(W_BATTLE_MON_SPECIES2);
    gb.wram.cur_party_species = species;
    clear_screen_area(gb, coord(1, 5), 7, 8);
    let Some(pic) = gb.data.intro.mon_back_pic(species).cloned() else {
        return;
    };
    back_pic_uncompress(gb, &pic.name).await;
    back_pic_interlace(gb, &pic.name).await;
    let tiles = scale_sprite_by_two(&pic);
    copy_video_data(gb, V_BACK_PIC, &tiles).await;
    copy_video_data(gb, 0, &tiles).await;
}

/// Początek walki: pierwszy zdrowy Pokémon gracza schodzi z ekranu trenera i wychodzi z Poké Balla.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `StartBattle` (`.findFirstAliveEnemyMonLoop`, `.checkAnyPartyAlive`,
/// `.playerSendOutFirstMon`, `.findFirstAliveMonLoop`, `.foundFirstAliveMon`; w walce z trenerem
/// `EnemySendOutFirstMon`), potem `MainInBattleLoop`.
///
/// # Uproszczenia
/// Safari Zone — etap R56, pokaz starca — R46 (zapis w konsoli).
///
/// # Errors
/// Soft reset w tekstach i menu walki.
async fn start_battle(gb: &mut Gb) -> GameResult {
    gb.w8(W_PARTY_GAIN_EXP_FLAGS, 0);
    gb.w8(W_PARTY_FOUGHT_CURRENT_ENEMY_FLAGS, 0);
    gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
    gb.w8(W_FIRST_MONS_NOT_OUT_YET, 1);
    let mut hl = W_ENEMY_MON1_HP;
    let mut d: u8 = 3;
    for _ in 0..256 {
        d = d.wrapping_add(1);
        if gb.r8(hl) | gb.r8(hl + 1) != 0 {
            break;
        }
        hl = hl.wrapping_add(44);
    }
    gb.w8(W_SERIAL_NYBBLE, d);
    if gb.r8(W_IS_IN_BATTLE) != 1 {
        enemy_send_out_first_mon(gb).await?;
    }
    delay_frames(gb, 40).await;
    save_screen_tiles_to_buffer1(gb);
    if !any_party_alive(gb) {
        return turn::handle_player_black_out(gb).await;
    }
    load_screen_tiles_from_buffer1(gb);
    if gb.r8(W_BATTLE_TYPE) != 0 {
        let step = if gb.r8(W_BATTLE_TYPE) == BATTLE_TYPE_OLD_MAN {
            "[R46] pokaz łapania przez starca — kolejny etap"
        } else {
            "[R56] walka w Safari Zone — kolejny etap"
        };
        gb.port.log(step);
        return Ok(());
    }
    // .playerSendOutFirstMon
    let mut which = 0_u8;
    loop {
        gb.wram.which_pokemon = which;
        if !has_mon_fainted(gb).await? {
            break;
        }
        which = which.wrapping_add(1);
        if which == 0 {
            break;
        }
    }
    gb.w8(W_PLAYER_MON_NUMBER, which);
    let species = gb.r8(W_PARTY_SPECIES + u16::from(which));
    gb.wram.cur_party_species = species;
    gb.w8(W_BATTLE_MON_SPECIES2, species);
    // ETAP R24: w walce z trenerem praca od ostatniego `DelayFrame` bywa dłuższa — VBlank wypada już w tej kopii
    // (wyrocznia `# pc` z HL w `wTileMapBackup`; obie kopie od `SaveScreenTilesToBuffer1` mają tę samą treść).
    crate::home::copy2::load_screen_tiles_from_buffer1_split(gb).await;
    slide_trainer_pic_off_screen(gb, coord(1, 5), 9).await;
    save_screen_tiles_to_buffer1(gb);
    for flags in [W_PARTY_GAIN_EXP_FLAGS, W_PARTY_FOUGHT_CURRENT_ENEMY_FLAGS] {
        flag_set(gb, flags, which);
    }
    load_battle_mon_from_party(gb);
    load_screen_tiles_from_buffer1(gb);
    send_out_mon(gb).await?;
    turn::main_in_battle_loop(gb).await
}

/// Trener wypuszcza kolejnego Pokémona po omdleniu poprzedniego: flagi doświadczenia tylko dla aktywnego
/// Pokémona gracza, potem [`enemy_send_out_first_mon`].
///
/// # Źródło asm
/// `engine/battle/core.asm` → `EnemySendOut`.
///
/// # Errors
/// Soft reset w tekstach i menu.
pub async fn enemy_send_out(gb: &mut Gb) -> GameResult {
    let which = gb.r8(W_PLAYER_MON_NUMBER);
    for flags in [W_PARTY_GAIN_EXP_FLAGS, W_PARTY_FOUGHT_CURRENT_ENEMY_FLAGS] {
        gb.w8(flags, 0);
        flag_set(gb, flags, which);
    }
    enemy_send_out_first_mon(gb).await
}

/// Trener wypuszcza Pokémona: obrazek trenera zjeżdża w prawo, pierwszy zdrowy Pokémon spoza `wEnemyMonPartyPos`,
/// przy stylu SHIFT pytanie „X is about to use Y! Will Z change #MON?” (YES — menu drużyny i zmiana), „X sent out
/// Y!”, wyrastanie z Poké Balla, krzyk, HUD.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `EnemySendOutFirstMon` (`.next`, `.next2`, `.next3`, `TrainerAboutToUseText`,
/// `TWO_OPTION_MENU` w (0, 7), `BATTLE_PARTY_MENU`, `.next9`, `.next6`, `.next8`, `.next7`, `.next4`,
/// `TrainerSentOutText`, `AnimateSendingOutMon` z `hStartTileID` = −$31 w (15, 6), `SwitchPlayerMon`),
/// `SlideTrainerPicOffScreen` z 8 kafelkami w prawo.
///
/// # Uproszczenia
/// Walka przez kabel nie istnieje; palety SGB bez zmian na DMG.
///
/// # Errors
/// Soft reset w tekstach i menu.
pub async fn enemy_send_out_first_mon(gb: &mut Gb) -> GameResult {
    use crate::ram::{
        W_AI_COUNT, W_ENEMY_DISABLED_MOVE, W_ENEMY_DISABLED_MOVE_NUMBER, W_ENEMY_MON_MINIMIZED,
        W_ENEMY_MON_PARTY_POS, W_ENEMY_MONS, W_ENEMY_PARTY_SPECIES, W_ENEMY_STATS_TO_DOUBLE,
        W_LAST_SWITCH_IN_ENEMY_MON_HP, W_PLAYER_BATTLE_STATUS1, W_PLAYER_USED_MOVE,
    };
    gb.fill_mem(W_ENEMY_STATS_TO_DOUBLE, 5, 0);
    gb.w8(W_ENEMY_DISABLED_MOVE, 0);
    gb.w8(W_ENEMY_DISABLED_MOVE_NUMBER, 0);
    gb.w8(W_ENEMY_MON_MINIMIZED, 0);
    gb.fill_mem(W_PLAYER_USED_MOVE, 2, 0);
    gb.w8(W_AI_COUNT, 0xFF);
    let status1 = gb.r8(W_PLAYER_BATTLE_STATUS1) & !(1 << USING_TRAPPING_MOVE);
    gb.w8(W_PLAYER_BATTLE_STATUS1, status1);
    slide_trainer_pic_off_screen(gb, coord(18, 0), 8).await;
    print_empty_string(gb).await?;
    save_screen_tiles_to_buffer1(gb);
    // .next / .next2: pierwszy Pokémon z HP inny niż aktywny.
    let mut b: u8 = 0xFF;
    for _ in 0..256 {
        b = b.wrapping_add(1);
        if gb.r8(W_ENEMY_MON_PARTY_POS) == b {
            continue;
        }
        gb.wram.which_pokemon = b;
        if gb.r16be(W_ENEMY_MONS.wrapping_add(u16::from(b) * 44 + 1)) != 0 {
            break;
        }
    }
    let which = gb.wram.which_pokemon;
    gb.wram.cur_enemy_level = gb.r8(W_ENEMY_MONS.wrapping_add(u16::from(which) * 44 + 33));
    let species = gb.r8(W_ENEMY_PARTY_SPECIES.wrapping_add(u16::from(which)));
    gb.w8(W_ENEMY_MON_SPECIES2, species);
    gb.wram.cur_party_species = species;
    load_enemy_mon_data(gb).await;
    gb.w16be(W_LAST_SWITCH_IN_ENEMY_MON_HP, gb.r16be(W_ENEMY_MON_HP));
    gb.wram.current_menu_item = 1;
    let ask = gb.r8(W_FIRST_MONS_NOT_OUT_YET) != 1
        && gb.r8(W_PARTY_COUNT) != 1
        && gb.wram.link_state != LINK_STATE_BATTLING
        && gb.wram.options & (1 << BIT_BATTLE_SHIFT) == 0;
    if ask {
        let src = far_text(gb, &["_TrainerAboutToUseText"]);
        print_text(gb, src).await?;
        gb.wram.text_box_id = crate::hw::TWO_OPTION_MENU;
        crate::home::yes_no::display_two_option_menu(gb, coord(0, 7), 8, 1).await?;
        if gb.wram.current_menu_item == 0 {
            gb.w8(
                crate::ram::W_PARTY_MENU_TYPE_OR_MESSAGE_ID,
                crate::engine::menus::party_menu::BATTLE_PARTY_MENU,
            );
            let mut chosen = crate::home::pokemon::display_party_menu(gb).await?;
            loop {
                // .next9
                gb.wram.current_menu_item = 1;
                if !chosen {
                    break;
                }
                if gb.wram.which_pokemon == gb.r8(W_PLAYER_MON_NUMBER) {
                    let src = far_text(gb, &["_AlreadyOutText"]);
                    print_text(gb, src).await?;
                } else if !has_mon_fainted(gb).await? {
                    gb.wram.current_menu_item = 0;
                    break;
                }
                // .next8
                chosen = crate::home::pokemon::go_back_to_party_menu(gb).await?;
            }
            // .next7
            crate::home::palettes::gb_pal_white_out(gb);
            load_hud_tile_patterns(gb).await;
            load_screen_tiles_from_buffer1(gb);
        }
    }
    // .next4
    clear_sprites(gb);
    clear_screen_area(gb, coord(0, 0), 4, 11);
    run_palette_command(gb); // SET_PAL_BATTLE
    crate::home::palettes::gb_pal_normal(gb);
    let src = far_text(gb, &["_TrainerSentOutText"]);
    print_text(gb, src).await?;
    let species = gb.r8(W_ENEMY_MON_SPECIES2);
    gb.wram.cur_party_species = species;
    gb.wram.cur_species = species;
    get_mon_header(gb);
    load_mon_front_sprite(gb, V_FRONT_PIC).await;
    gb.hram.start_tile_id = 0u8.wrapping_sub(0x31);
    animate_sending_out_mon(gb, coord(15, 6)).await;
    crate::home::pokemon::play_cry_in_battle(gb, species, false).await;
    draw_enemy_hud_and_hp_bar(gb);
    if gb.wram.current_menu_item != 0 {
        return Ok(());
    }
    gb.w8(W_PARTY_GAIN_EXP_FLAGS, 0);
    gb.w8(W_PARTY_FOUGHT_CURRENT_ENEMY_FLAGS, 0);
    save_screen_tiles_to_buffer1(gb);
    switch_player_mon(gb).await
}

/// Czy któryś Pokémon trenera ma HP.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `AnyEnemyPokemonAliveCheck`.
#[must_use]
pub fn any_enemy_pokemon_alive_check(gb: &Gb) -> bool {
    let count = gb.r8(crate::ram::W_ENEMY_PARTY_COUNT);
    let n = if count == 0 { 256 } else { u16::from(count) };
    (0..n).any(|i| gb.r16be(W_ENEMY_MON1_HP.wrapping_add(i * 44)) != 0)
}

/// `FlagActionPredef` z `b = FLAG_SET`: ustawia bit `bit` w tablicy flag od `hl`.
///
/// # Źródło asm
/// `engine/flag_action.asm` → `FlagAction`.
pub fn flag_set(gb: &mut Gb, hl: u16, bit: u8) {
    let at = hl.wrapping_add(u16::from(bit / 8));
    let value = gb.r8(at) | 1 << (bit % 8);
    gb.w8(at, value);
}

/// Czy któryś Pokémon drużyny ma HP (`d` ≠ 0).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `AnyPartyAlive`.
pub(crate) fn any_party_alive(gb: &Gb) -> bool {
    let count = gb.r8(W_PARTY_COUNT);
    let n = if count == 0 { 256 } else { u16::from(count) };
    (0..n).any(|i| {
        let hp = W_PARTY_MON1_HP.wrapping_add(i * 44);
        gb.r8(hp) | gb.r8(hp + 1) != 0
    })
}

/// Czy Pokémon `wWhichPokemon` jest omdlały; przy wymianie w trakcie walki — tekst „There's no will to fight!”.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `HasMonFainted`.
///
/// # Errors
/// Soft reset w tekście.
async fn has_mon_fainted(gb: &mut Gb) -> GameResult<bool> {
    let hp = W_PARTY_MON1_HP.wrapping_add(u16::from(gb.wram.which_pokemon) * 44);
    if gb.r8(hp) | gb.r8(hp + 1) != 0 {
        return Ok(false);
    }
    if gb.r8(W_FIRST_MONS_NOT_OUT_YET) == 0 {
        let src = far_text(gb, &["_NoWillText"]);
        print_text(gb, src).await?;
    }
    Ok(true)
}

/// Przesuwa obrazek 7 wierszy od `hl` o kafelek w lewo (`a` = 9 — gracz) albo w prawo (8 — trener), `a` razy
/// co 2 klatki.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `SlideTrainerPicOffScreen` (`hSlideAmount`, `.slideStepLoop`, `.rowLoop`,
/// `.columnLoop`, `.slideRight`).
async fn slide_trainer_pic_off_screen(gb: &mut Gb, hl: u16, a: u8) {
    gb.w8(H_FF8B, a); // hSlideAmount
    // ETAP R25: w testach, gdy wyrocznia `# pc` wskazuje ostatni wiersz (B = 1) — VBlank przed bajtem spod HL
    // (`.columnLoop`/`.nextColumn`: HL = następny kafelek; trace'y `trener_wzrok`, `trener_zmiana`); inaczej po
    // pierwszym przesunięciu (przerwanie we wcześniejszym wierszu zgadza się z emulatorem dopiero po całym kroku —
    // trace'y `dziki_animacje*`, przyczyna nieustalona).
    let oracle_hl = crate::home::update_sprites::oracle(gb)
        .filter(|(label, _, regs)| {
            label.starts_with("SlideTrainerPicOffScreen") && regs.is_some_and(|(bc, ..)| bc >> 8 == 1)
        })
        .map(|(_, at, _)| at);
    let mut pending = oracle_hl;
    for step in 0..a {
        for row in 0..7_u16 {
            let line = hl.wrapping_add(row * 20);
            let mut at = line;
            for _ in 0..a {
                if pending == Some(at) && crate::home::update_sprites::oracle(gb).is_some() {
                    pending = None;
                    crate::home::vblank::vblank_interrupt(gb).await;
                }
                let byte = crate::home::text::peek(gb, at);
                if a == 8 {
                    poke(gb, at.wrapping_add(1), byte);
                    at = at.wrapping_sub(1);
                } else {
                    poke(gb, at.wrapping_sub(1), byte);
                    at = at.wrapping_add(1);
                }
            }
        }
        if step == 0 && oracle_hl.is_none() {
            // Praca od ostatniego `DelayFrame` (kopie `wTileMap` przed zejściem trenera) przekracza klatkę: VBlank
            // wypada w środku pierwszego przesunięcia (trace `dziki_ucieczka`).
            crate::home::update_sprites::work_vblank(gb, true).await;
        }
        delay_frames(gb, 2).await;
    }
}

/// Kopiuje dane Pokémona `wWhichPokemon` z drużyny do `wBattleMon`, nazwę, statystyki bez modyfikatorów, kary
/// za status, premie z odznak i modyfikatory 7.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `LoadBattleMonFromParty`, `ApplyBurnAndParalysisPenaltiesToPlayer`,
/// `ApplyBadgeStatBoosts`.
fn load_battle_mon_from_party(gb: &mut Gb) {
    let mon = W_PARTY_MONS.wrapping_add(u16::from(gb.wram.which_pokemon) * 44);
    gb.copy_mem(mon, W_BATTLE_MON_SPECIES, W_BATTLE_MON_DVS - W_BATTLE_MON_SPECIES);
    gb.copy_mem(mon + 27, W_BATTLE_MON_DVS, 2);
    gb.copy_mem(mon + 29, W_BATTLE_MON_PP, 4);
    gb.copy_mem(mon + 33, W_BATTLE_MON_LEVEL, W_BATTLE_MON_PP - W_BATTLE_MON_LEVEL);
    gb.wram.cur_species = gb.r8(W_BATTLE_MON_SPECIES2);
    get_mon_header(gb);
    let nick = W_PARTY_MON_NICKS.wrapping_add(u16::from(gb.r8(W_PLAYER_MON_NUMBER)) * 11);
    gb.copy_mem(nick, W_BATTLE_MON_NICK, 11);
    gb.copy_mem(W_BATTLE_MON_LEVEL, W_PLAYER_MON_UNMODIFIED_LEVEL, 11);
    apply_burn_and_paralysis_penalties(gb, 1);
    apply_badge_stat_boosts(gb);
    gb.fill_mem(W_PLAYER_MON_ATTACK_MOD, u16::from(NUM_STAT_MODS), 7);
}

/// Kary za paraliż (szybkość / 4) i oparzenie (atak / 2), najmniej 1; `whose` = 1 — Pokémon gracza.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `ApplyBurnAndParalysisPenalties` (`hWhoseTurn` = `whose`; przy 0 kary dostaje
/// przeciwnik).
pub(crate) fn apply_burn_and_paralysis_penalties(gb: &mut Gb, whose: u8) {
    gb.w8(H_WHOSE_TURN, whose);
    quarter_speed_due_to_paralysis(gb);
    halve_attack_due_to_burn(gb);
}

/// Szybkość / 4 (najmniej 1) sparaliżowanego Pokémona strony, której nie jest tura (`hWhoseTurn`).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `QuarterSpeedDueToParalysis`.
pub(crate) fn quarter_speed_due_to_paralysis(gb: &mut Gb) {
    let (status, speed) = if gb.r8(H_WHOSE_TURN) == 0 {
        (W_ENEMY_MON_STATUS, W_ENEMY_MON_SPEED)
    } else {
        (W_BATTLE_MON_STATUS, W_BATTLE_MON_SPEED)
    };
    if gb.r8(status) & (1 << PAR) != 0 {
        let value = (gb.r16be(speed) >> 2).max(1);
        gb.w16be(speed, value);
    }
}

/// Atak / 2 (najmniej 1) oparzonego Pokémona strony, której nie jest tura (`hWhoseTurn`).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `HalveAttackDueToBurn`.
pub(crate) fn halve_attack_due_to_burn(gb: &mut Gb) {
    let (status, attack) = if gb.r8(H_WHOSE_TURN) == 0 {
        (W_ENEMY_MON_STATUS, W_ENEMY_MON_ATTACK)
    } else {
        (W_BATTLE_MON_STATUS, W_BATTLE_MON_ATTACK)
    };
    if gb.r8(status) & (1 << BRN) != 0 {
        let value = (gb.r16be(attack) >> 1).max(1);
        gb.w16be(attack, value);
    }
}

/// Odznaki z parzystymi bitami podnoszą atak, obronę, szybkość i specjalną o 1/8 (limit 999).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `ApplyBadgeStatBoosts` (`.loop`, `.applyBoostToStat`).
pub(crate) fn apply_badge_stat_boosts(gb: &mut Gb) {
    if gb.wram.link_state == LINK_STATE_BATTLING {
        return;
    }
    let badges = gb.r8(W_OBTAINED_BADGES);
    for i in 0..4_u16 {
        if badges & (1 << (i * 2)) == 0 {
            continue;
        }
        let at = W_BATTLE_MON_ATTACK + i * 2;
        let stat = gb.r16be(at);
        let boosted = stat.wrapping_add(stat >> 3);
        gb.w16be(
            at,
            if boosted >= MAX_STAT_VALUE {
                MAX_STAT_VALUE
            } else {
                boosted
            },
        );
    }
}

/// Wypuszcza Pokémona gracza: tekst, HUD, obrazek z tyłu, „poof”, wyrastanie z Poké Balla i krzyk.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `SendOutMon` (`.skipDrawingEnemyHUDAndHPBar`, zerowanie zmiennych tury,
/// `POOF_ANIM`, `AnimateSendingOutMon` od (4, 11), `PlayCry`, `PrintEmptyString`).
///
/// # Errors
/// Soft reset w tekście.
async fn send_out_mon(gb: &mut Gb) -> GameResult {
    print_send_out_mon_message(gb).await?;
    if gb.r16be(W_ENEMY_MON_HP) != 0 {
        draw_enemy_hud_and_hp_bar(gb);
    }
    draw_player_hud_and_hp_bar(gb).await;
    load_mon_back_pic(gb).await;
    gb.hram.start_tile_id = 0;
    gb.wram.battle_and_start_saved_menu_item = 0;
    gb.w8(W_PLAYER_MOVE_LIST_INDEX, 0); // wBattleAndStartSavedMenuItem + 1
    for address in [W_BOOST_EXP_BY_EXP_ALL, W_DAMAGE_MULTIPLIERS, W_PLAYER_MOVE_NUM] {
        gb.w8(address, 0);
    }
    gb.fill_mem(W_PLAYER_USED_MOVE, 2, 0);
    gb.fill_mem(W_PLAYER_STATS_TO_DOUBLE, 5, 0);
    gb.w8(W_PLAYER_DISABLED_MOVE, 0);
    gb.w8(W_PLAYER_DISABLED_MOVE_NUMBER, 0);
    gb.w8(W_PLAYER_MON_MINIMIZED, 0);
    run_palette_command(gb); // SET_PAL_BATTLE
    let status1 = gb.r8(W_ENEMY_BATTLE_STATUS1) & !(1 << USING_TRAPPING_MOVE);
    gb.w8(W_ENEMY_BATTLE_STATUS1, status1);
    gb.w8(H_WHOSE_TURN, 1);
    play_move_animation(gb, POOF_ANIM).await;
    animate_sending_out_mon(gb, coord(4, 11)).await;
    let species = gb.wram.cur_party_species;
    crate::home::pokemon::play_cry_in_battle(gb, species, true).await;
    print_empty_string(gb).await?;
    save_screen_tiles_to_buffer1(gb);
    Ok(())
}

/// Pokémon „wyrasta” z Poké Balla: kafelek $4C + `wIsInBattle`, obrazek 3×3, 5×5 i pełny 7×7.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `AnimateSendingOutMon` (`hBaseTileID` = `hStartTileID`, `Delay3`, 4 i 5 klatek).
pub async fn animate_sending_out_mon(gb: &mut Gb, hl: u16) {
    let base = gb.hram.start_tile_id;
    gb.w8(H_FF8B, base); // hBaseTileID
    let in_battle = gb.r8(W_IS_IN_BATTLE);
    let mut hl = hl;
    if in_battle != 0 {
        poke(gb, hl, in_battle.wrapping_add(0x4C));
        delay3(gb).await;
        hl = hl.wrapping_sub(41);
        gb.w8(W_DOWNSCALED_MON_SIZE, 1);
        copy_downscaled_mon_tiles(gb, hl, 1, base);
        delay_frames(gb, 4).await;
        hl = hl.wrapping_sub(41);
        gb.w8(W_DOWNSCALED_MON_SIZE, 0);
        copy_downscaled_mon_tiles(gb, hl, 0, base);
        delay_frames(gb, 5).await;
        hl = hl.wrapping_sub(41);
    } else {
        hl = hl.wrapping_sub(123);
    }
    copy_uncompressed_pic_to_hl(gb, hl, base.wrapping_add(0x31));
}

/// `PrintEmptyString`: ramka tekstu bez tekstu.
///
/// # Errors
/// Soft reset.
pub async fn print_empty_string(gb: &mut Gb) -> GameResult {
    print_text(
        gb,
        Src::Bytes(std::rc::Rc::from(vec![crate::hw::ch::TERMINATOR]), 0),
    )
    .await
}

/// Zapisuje HP, numer w drużynie i status Pokémona walczącego do struktury drużyny.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `ReadPlayerMonCurHPAndStatus`.
pub(crate) fn read_player_mon_cur_hp_and_status(gb: &mut Gb) {
    let at = W_PARTY_MON1_HP.wrapping_add(u16::from(gb.r8(W_PLAYER_MON_NUMBER)) * 44);
    gb.copy_mem(W_BATTLE_MON_HP, at, 4);
}

/// Oba HUD-y i paski HP (z menu walki — z `VBlank` w nazwie Pokémona gracza, gdy praca przekracza klatkę).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `DrawHUDsAndHPBars`.
pub(crate) async fn draw_huds_and_hp_bars(gb: &mut Gb) {
    draw_huds_and_hp_bars_at(gb, HudVblank::Letter(2)).await;
}

/// Miejsce możliwego `VBlank` w [`draw_player_hud_and_hp_bar`] (D64: wybiera wywołujący z analizy trace'ów).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HudVblank {
    /// Bez `VBlank`.
    None,
    /// Przed literą nazwy o tym indeksie.
    Letter(usize),
    /// Miejsca według wyrocznii `# pc` (w grze — VBlank w HUD-zie przeciwnika przed dzieleniem długości paska):
    /// pętla `.fill` paska gracza i `_Divide` paska przeciwnika (`wHPBarType` jeszcze 1).
    Labels,
    /// Tylko HUD gracza: `_Divide` długości paska w `DrawHP` (wyrocznia `# pc`; w grze bez VBlank).
    PlayerHpLength,
    /// `_Multiply` / `_Divide` długości paska gracza (w `DrawHP`) i przeciwnika (wyrocznia `# pc`; w grze bez VBlank;
    /// ETAP R11 — HUD-y na końcu tury).
    HpLengths,
}

/// VBlank w liczeniu długości paska HP (`Multiply`, `_Multiply`, `Divide`, `_Divide`, `callfar` przez
/// `Bankswitch` — wyrocznia `# pc`; w grze bez; ETAP R11, R12). Praca przed zapisem paska nie zmienia pamięci poza
/// rejestrami HRAM mnożenia, więc miejsce jest jedno.
async fn hp_length_vblank(gb: &mut Gb) {
    // ETAP R13: HUD-y rysowane dwa razy z rzędu (po ruchu gracza i na końcu tury) — rozstrzyga `hWhoseTurn`.
    if !crate::home::update_sprites::whose_turn_matches(gb) {
        return;
    }
    // `Bankswitch` (i `.Return`) — `callfar _Multiply` / `_Divide` (ETAP R12); sam `GetHPBarLength` (ETAP R13).
    for label in [
        "GetHPBarLength",
        "Multiply",
        "_Multiply",
        "GetHPBarLength.maxHPSmaller256",
        "Divide",
        "_Divide",
        "Bankswitch",
    ] {
        crate::home::update_sprites::work_vblank_at(gb, label, false).await;
    }
}

/// [`draw_huds_and_hp_bars`] z wybranym miejscem `VBlank`.
pub(crate) async fn draw_huds_and_hp_bars_at(gb: &mut Gb, vblank: HudVblank) {
    draw_player_hud_and_hp_bar_split(gb, vblank).await;
    if matches!(vblank, HudVblank::Labels | HudVblank::HpLengths) {
        draw_enemy_hud_split(gb).await;
    } else {
        draw_enemy_hud_level_vblank(gb).await;
    }
    if matches!(vblank, HudVblank::Labels | HudVblank::HpLengths) {
        // ETAP R11: przygotowanie dzielenia w samym `DrawEnemyHUDAndHPBar` (wyrocznia `# pc`; w grze bez); ETAP R14:
        // także odczyt HP po poziomie (`.skipPrintLevel`).
        for label in [
            "DrawEnemyHUDAndHPBar.skipPrintLevel",
            "DrawEnemyHUDAndHPBar.hpNonzero",
            "DrawEnemyHUDAndHPBar.doDivide",
        ] {
            crate::home::update_sprites::work_vblank_at(gb, label, false).await;
        }
    }
    if vblank == HudVblank::Labels {
        // ETAP R11: VBlank bywa też wcześniej — w mnożeniu HP × 48 (wyrocznia `# pc`; w grze bez).
        hp_length_vblank(gb).await;
        crate::home::update_sprites::work_vblank_at(gb, "_Divide", true).await;
    }
    if vblank == HudVblank::HpLengths {
        hp_length_vblank(gb).await;
    }
    if vblank == HudVblank::None {
        draw_enemy_hp_bar(gb);
    } else {
        draw_enemy_hp_bar_split(gb).await;
    }
}

/// HUD gracza: ramka, nazwa, status albo poziom, pasek HP z liczbami, kolor paska i alarm niskiego HP.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `DrawPlayerHUDAndHPBar` (`.doNotPrintLevel`, `.fainted`, `.setLowHealthAlarm`);
/// `engine/pokemon/status_screen.asm` → `DrawHP` (`wHPBarType` = 1, liczby pod paskiem).
pub async fn draw_player_hud_and_hp_bar(gb: &mut Gb) {
    draw_player_hud_and_hp_bar_split(gb, HudVblank::None).await;
}

/// [`draw_player_hud_and_hp_bar`] z wybranym miejscem `VBlank`.
pub(crate) async fn draw_player_hud_and_hp_bar_at(gb: &mut Gb, vblank: HudVblank) {
    draw_player_hud_and_hp_bar_split(gb, vblank).await;
}

/// [`draw_player_hud_and_hp_bar`] z możliwym `VBlank` przed literą `vblank_at` nazwy
/// ([`crate::home::update_sprites::work_vblank`]; w trace `dziki_ucieczka` po 2 literach w menu walki: praca od
/// `Delay3` w `PrintEmptyString` — kopie `wTileMap` — przekracza klatkę).
async fn draw_player_hud_and_hp_bar_split(gb: &mut Gb, vblank: HudVblank) {
    gb.hram.auto_bg_transfer_enabled = 0;
    if vblank == HudVblank::Labels {
        clear_screen_area_split(gb, coord(9, 7), 5, 11).await;
    } else {
        clear_screen_area(gb, coord(9, 7), 5, 11);
    }
    if vblank == HudVblank::Labels {
        // ETAP R11: VBlank bywa na wejściu do `PlacePlayerHUDTiles` (wyrocznia `# pc`; w grze bez).
        crate::home::update_sprites::work_vblank_at(gb, "PlacePlayerHUDTiles", false).await;
    }
    place_player_hud_tiles(gb);
    poke(gb, coord(18, 9), 0x73);
    let at = center_mon_name(gb, W_BATTLE_MON_NICK, coord(10, 7));
    for i in 0..11_u16 {
        if let HudVblank::Letter(default) = vblank {
            // W testach miejsce z wyroczni `# pc K: PlaceNextChar $HL` (HL = pole litery; ETAP R10: przy alarmie
            // niskiego HP krzyk po „Go!” nie czeka i VBlank wypada literę wcześniej), w grze — litera `default`.
            crate::home::update_sprites::work_vblank_at_hl(
                gb,
                "PlaceNextChar",
                at.wrapping_add(i),
                default == usize::from(i),
            )
            .await;
        } else if vblank == HudVblank::PlayerHpLength {
            // ETAP R24: po awansie VBlank bywa też przed literą nazwy (wyrocznia `# pc` z HL; w grze bez).
            crate::home::update_sprites::work_vblank_at_hl(gb, "PlaceNextChar", at.wrapping_add(i), false)
                .await;
        }
        // ETAP R25: VBlank bywa też w `PrintLetterDelay` przed literą (HL = jej pole; wyrocznia `# pc`, w grze bez).
        crate::home::update_sprites::work_vblank_at_hl(gb, "PrintLetterDelay", at.wrapping_add(i), false)
            .await;
        let byte = gb.r8(W_BATTLE_MON_NICK.wrapping_add(i));
        if byte == crate::hw::ch::TERMINATOR {
            break;
        }
        poke(gb, at.wrapping_add(i), byte);
    }
    gb.copy_mem(
        W_BATTLE_MON_SPECIES,
        W_LOADED_MON,
        W_BATTLE_MON_DVS - W_BATTLE_MON_SPECIES,
    );
    gb.copy_mem(
        W_BATTLE_MON_LEVEL,
        W_LOADED_MON_LEVEL,
        W_BATTLE_MON_PP - W_BATTLE_MON_LEVEL,
    );
    // ETAP R15: VBlank bywa na wejściu do `PrintStatusConditionNotFainted` (HL = (15, 8)) albo po powrocie (`pop hl`,
    // HL = (14, 8)); wyrocznie `# pc`, w grze bez.
    crate::home::update_sprites::work_vblank_at_hl(gb, "PrintStatusConditionNotFainted", coord(15, 8), false)
        .await;
    let status_printed = print_status_condition_not_fainted(gb, W_LOADED_MON_STATUS, coord(15, 8));
    crate::home::update_sprites::work_vblank_at_hl(gb, "DrawPlayerHUDAndHPBar", coord(14, 8), false).await;
    if !status_printed {
        let level = gb.r8(W_LOADED_MON_LEVEL);
        print_level(gb, coord(14, 8), level);
    }
    gb.wram.cur_party_species = gb.r8(W_LOADED_MON_SPECIES);
    // ETAP R13: VBlank bywa na wejściu do `predef DrawHP` (`GetPredefPointer`) — rozstrzyga stan HUD-u z trace'u
    // (w grze bez).
    if crate::home::update_sprites::hud_state_oracle(gb) {
        for label in ["Predef", "GetPredefPointer", "GetPredefPointer.nocarry"] {
            crate::home::update_sprites::work_vblank_at(gb, label, false).await;
        }
    }
    let e = draw_hp(gb, coord(10, 9), vblank).await;
    // ETAP R12: VBlank bywa po powrocie z `predef DrawHP` (`Predef.done`, HL = pasek; wyrocznia `# pc`; w grze bez).
    crate::home::update_sprites::work_vblank_at_hl(gb, "Predef", coord(10, 9), false).await;
    gb.hram.auto_bg_transfer_enabled = 1;
    get_battle_health_bar_color(gb, W_PLAYER_HP_BAR_COLOR, e);
    let fainted = gb.r16be(W_BATTLE_MON_HP) == 0;
    if !fainted {
        if gb.r8(W_LOW_HEALTH_ALARM_DISABLED) != 0 {
            return;
        }
        // ETAP R13: VBlank bywa przy sprawdzeniu koloru paska (`.doNotPrintLevel`; wyrocznia `# pc`; w grze bez).
        crate::home::update_sprites::work_vblank_at(gb, "DrawPlayerHUDAndHPBar.doNotPrintLevel", false).await;
        if gb.r8(W_PLAYER_HP_BAR_COLOR) == HP_BAR_RED {
            let alarm = gb.r8(W_LOW_HEALTH_ALARM) | 1 << BIT_LOW_HEALTH_ALARM;
            gb.w8(W_LOW_HEALTH_ALARM, alarm);
            return;
        }
    }
    let was_on = gb.r8(W_LOW_HEALTH_ALARM) & (1 << BIT_LOW_HEALTH_ALARM) != 0;
    gb.w8(W_LOW_HEALTH_ALARM, 0);
    if was_on {
        gb.w8(W_CHANNEL_SOUND_IDS + 4, 0);
    }
}

/// HUD przeciwnika: ramka, nazwa, status albo poziom, pasek HP (48 pikseli) i kolor paska.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `DrawEnemyHUDAndHPBar` (`.hpNonzero`: HP × 48 / maks. HP, przy maks. > 255 obie
/// wartości / 4; `.doDivide`, `.drawHPBar`), `GetBattleHealthBarColor`.
pub fn draw_enemy_hud_and_hp_bar(gb: &mut Gb) {
    draw_enemy_hud(gb);
    draw_enemy_hp_bar(gb);
}

/// Pierwsza część [`draw_enemy_hud_and_hp_bar`]: ramka, nazwa, status albo poziom.
fn draw_enemy_hud(gb: &mut Gb) {
    if draw_enemy_hud_head(gb) {
        print_enemy_level(gb);
    }
}

/// [`draw_enemy_hud`] z możliwym VBlank na wejściu do `PrintLevel` (wyrocznia `# pc` z HL; w grze bez; ETAP R13:
/// po turze Bide bez tekstu rysowanie HUD-ów zaczyna się w środku klatki).
async fn draw_enemy_hud_level_vblank(gb: &mut Gb) {
    if draw_enemy_hud_head(gb) {
        crate::home::update_sprites::work_vblank_at_hl(gb, "PrintLevel", coord(4, 1), false).await;
        let level = gb.r8(W_ENEMY_MON_LEVEL);
        print_enemy_level_common_vblank(gb, level).await;
        print_enemy_level(gb);
    }
}

/// Ramka, nazwa i status przeciwnika; `true` = bez statusu (dalej poziom).
fn draw_enemy_hud_head(gb: &mut Gb) -> bool {
    gb.hram.auto_bg_transfer_enabled = 0;
    clear_screen_area(gb, coord(0, 0), 4, 12);
    place_enemy_hud_tiles(gb);
    let at = center_mon_name(gb, W_ENEMY_MON_NICK, coord(1, 0));
    place_name(gb, W_ENEMY_MON_NICK, at);
    !print_status_condition_not_fainted(gb, W_ENEMY_MON_STATUS, coord(5, 1))
}

/// Poziom przeciwnika w HUD-zie (`wLoadedMonLevel`, `PrintLevel` w `hlcoord 4, 1`).
fn print_enemy_level(gb: &mut Gb) {
    let level = gb.r8(W_ENEMY_MON_LEVEL);
    gb.w8(W_LOADED_MON_LEVEL, level);
    print_level(gb, coord(4, 1), level);
}

/// `ClearScreenArea` (spacje w prostokącie `rows` × `cols` od `hl`) z możliwym VBlank przed kafelkiem (wyrocznia
/// `# pc K: ClearScreenArea… $HL`; w grze bez; ETAP R11). ETAP R25: także po ostatnim kafelku wiersza (HL = pole
/// za wierszem, przed przejściem do następnego).
async fn clear_screen_area_split(gb: &mut Gb, hl: u16, rows: u16, cols: u16) {
    for row in 0..rows {
        for col in 0..cols {
            let at = hl.wrapping_add(row * 20 + col);
            crate::home::update_sprites::work_vblank_at_hl(gb, "ClearScreenArea", at, false).await;
            poke(gb, at, SPACE);
        }
        let end = hl.wrapping_add(row * 20 + cols);
        if row + 1 < rows {
            crate::home::update_sprites::work_vblank_at_hl(gb, "ClearScreenArea", end, false).await;
        }
    }
}

/// [`draw_enemy_hud`] z możliwym VBlank przed literą nazwy (wyrocznia `# pc K: PlaceNextChar $HL`; w grze bez;
/// ETAP R11).
async fn draw_enemy_hud_split(gb: &mut Gb) {
    gb.hram.auto_bg_transfer_enabled = 0;
    clear_screen_area_split(gb, coord(0, 0), 4, 12).await;
    crate::engine::battle::draw_hud_pokeball_gfx::place_enemy_hud_tiles_split(gb).await;
    // ETAP R17: VBlank bywa przed `CenterMonName` (`hlcoord 1, 0`; wyrocznia `# pc` z HL; w grze bez).
    crate::home::update_sprites::work_vblank_at_hl(gb, "DrawEnemyHUDAndHPBar", coord(1, 0), false).await;
    // ETAP R21: także w samym `CenterMonName` (przed literami nazwy; wyrocznia `# pc`; w grze bez).
    crate::home::update_sprites::work_vblank_at(gb, "CenterMonName", false).await;
    let at = center_mon_name(gb, W_ENEMY_MON_NICK, coord(1, 0));
    for i in 0..11_u16 {
        crate::home::update_sprites::work_vblank_at_place_char(gb, at.wrapping_add(i), true).await;
        let byte = gb.r8(W_ENEMY_MON_NICK.wrapping_add(i));
        if byte == crate::hw::ch::TERMINATOR {
            break;
        }
        poke(gb, at.wrapping_add(i), byte);
    }
    // ETAP R12: VBlank bywa po nazwie (`hlcoord 4, 1` / `push hl`; wyrocznia `# pc` z HL; w grze bez).
    crate::home::update_sprites::work_vblank_at_hl(gb, "DrawEnemyHUDAndHPBar", coord(4, 1), false).await;
    // ETAP R14: także na wejściu do `PrintStatusConditionNotFainted` (HL = pole statusu; w grze bez).
    crate::home::update_sprites::work_vblank_at_hl(gb, "PrintStatusConditionNotFainted", coord(5, 1), false)
        .await;
    // ETAP R24: także w `PrintStatusAilment` (`farcall`, HL = pole statusu; w grze bez).
    crate::home::update_sprites::work_vblank_at_hl(gb, "PrintStatusAilment", coord(5, 1), false).await;
    if !print_status_condition_not_fainted(gb, W_ENEMY_MON_STATUS, coord(5, 1)) {
        let level = gb.r8(W_ENEMY_MON_LEVEL);
        gb.w8(W_LOADED_MON_LEVEL, level);
        print_enemy_level_common_vblank(gb, level).await;
        print_level(gb, coord(4, 1), level);
    }
}

/// VBlank w `PrintLevelCommon` HUD-u przeciwnika — po `<LV>` i zapisie `wTempByteValue`, przed `PrintNumber`
/// (HL = (5, 1); wyrocznia `# pc`; w grze bez; ETAP R15).
async fn print_enemy_level_common_vblank(gb: &mut Gb, level: u8) {
    if level < 100 {
        poke(gb, coord(4, 1), 0x6E); // <LV>
    }
    gb.w8(W_TEMP_BYTE_VALUE, level);
    crate::home::update_sprites::work_vblank_at_hl(gb, "PrintLevelCommon", coord(5, 1), false).await;
    // ETAP R17: także w samym `PrintNumber` poziomu (`.ok`; wyrocznia `# pc` z HL; w grze bez).
    crate::home::update_sprites::work_vblank_at_hl(gb, "PrintNumber", coord(5, 1), false).await;
}

/// Druga część [`draw_enemy_hud_and_hp_bar`]: pasek HP i jego kolor.
fn draw_enemy_hp_bar(gb: &mut Gb) {
    let (d, e, c) = enemy_hp_bar_length(gb);
    gb.w8(W_HP_BAR_TYPE, 0);
    draw_hp_bar(gb, coord(2, 2), d, e, c);
    gb.hram.auto_bg_transfer_enabled = 1;
    get_battle_health_bar_color(gb, W_ENEMY_HP_BAR_COLOR, e);
}

/// [`draw_enemy_hp_bar`] z możliwym VBlank przed kafelkiem paska (wyrocznia `# pc K: DrawHPBar… $HL`; ETAP R11).
async fn draw_enemy_hp_bar_split(gb: &mut Gb) {
    let (d, e, c) = enemy_hp_bar_length(gb);
    gb.w8(W_HP_BAR_TYPE, 0);
    crate::engine::gfx::hp_bar::draw_hp_bar_split(gb, coord(2, 2), d, e, c).await;
    gb.hram.auto_bg_transfer_enabled = 1;
    get_battle_health_bar_color(gb, W_ENEMY_HP_BAR_COLOR, e);
}

/// Długość paska HP przeciwnika (`d`, `e`, `c` dla `DrawHPBar`): HP × 48 / maks. HP, przy maks. > 255 obie wartości / 4.
fn enemy_hp_bar_length(gb: &Gb) -> (u8, u8, u8) {
    let hp = gb.r16be(W_ENEMY_MON_HP);
    if hp == 0 {
        return (6, 0, 0);
    }
    let max = gb.r16be(W_ENEMY_MON_MAX_HP);
    let mut product = u32::from(hp) * 48;
    let mut divisor = u32::from(max & 0xFF);
    if max > 0xFF {
        divisor = u32::from((max >> 2) & 0xFF);
        product = (product & 0xFFFF) >> 2;
    }
    let e = product.checked_div(divisor).unwrap_or(0) & 0xFF;
    (6, u8::try_from(e).unwrap_or(0), 6)
}

/// Kolor paska HP pod `hl` według długości `e` (`RunPaletteCommand` przy zmianie — na DMG bez skutku).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `GetBattleHealthBarColor`; `home/palettes.asm` → `GetHealthBarColor`.
fn get_battle_health_bar_color(gb: &mut Gb, hl: u16, e: u8) {
    let color = get_health_bar_color(e);
    gb.w8(hl, color);
}

/// Pasek HP z liczbami pod nim dla `wLoadedMon` (`wHPBarType` = 1); zwraca długość paska (`e`).
///
/// # Źródło asm
/// `engine/pokemon/status_screen.asm` → `DrawHP`, `DrawHP_` (`.nonzeroHP`, `.printFractionBelowBar`);
/// `engine/gfx/hp_bar.asm` → `HPBarLength`.
async fn draw_hp(gb: &mut Gb, hl: u16, vblank: HudVblank) -> u8 {
    gb.w8(W_HP_BAR_TYPE, 1);
    // ETAP R12: VBlank bywa też w dzieleniu paska gracza w innych miejscach (menu walki, HUD po odrzucie) — tę samą
    // etykietę ma pasek przeciwnika, więc rozstrzyga stan HUD-u z trace'u (w grze bez VBlank).
    if vblank == HudVblank::PlayerHpLength
        || vblank == HudVblank::HpLengths
        || crate::home::update_sprites::hud_state_oracle(gb)
    {
        hp_length_vblank(gb).await;
    }
    let split = vblank == HudVblank::Labels;
    let hp = gb.r16be(W_LOADED_MON_HP);
    let max = gb.r16be(W_LOADED_MON_MAX_HP);
    let (d, e, c) = if hp == 0 {
        (6, 0, 0)
    } else {
        (6, get_hp_bar_length(hp, max), 6)
    };
    if split {
        crate::engine::gfx::hp_bar::draw_hp_bar_split(gb, hl, d, e, c).await;
    } else {
        draw_hp_bar(gb, hl, d, e, c);
    }
    let below = hl.wrapping_add(21);
    // ETAP R12: VBlank bywa w `PrintNumber` liczb pod paskiem (wyrocznia `# pc`; w grze bez).
    let after = crate::home::print_num::print_number_oracle(gb, below, u32::from(hp), 3, 0).await;
    poke(gb, after, slash(gb));
    crate::home::print_num::print_number_oracle(gb, after.wrapping_add(1), u32::from(max), 3, 0).await;
    e
}

/// Kod znaku `/`.
fn slash(gb: &Gb) -> u8 {
    gb.data
        .text
        .encode("/")
        .and_then(|b| b.first().copied())
        .unwrap_or(0xF3)
}

/// `CenterMonName`: nazwy 1–2-literowe o 2 kafelki w prawo, 3–4-literowe o 1.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `CenterMonName`.
fn center_mon_name(gb: &Gb, name: u16, hl: u16) -> u16 {
    let terminator = crate::hw::ch::TERMINATOR;
    let mut hl = hl.wrapping_add(2);
    let mut de = name;
    for _ in 0..2 {
        de = de.wrapping_add(1);
        if gb.r8(de) == terminator {
            return hl;
        }
        de = de.wrapping_add(1);
        if gb.r8(de) == terminator {
            return hl;
        }
        hl = hl.wrapping_sub(1);
    }
    hl
}

/// `PlaceString` imienia z RAM bez opóźnień (znaki do `@`).
fn place_name(gb: &mut Gb, name: u16, hl: u16) {
    for i in 0..11 {
        let byte = gb.r8(name.wrapping_add(i));
        if byte == crate::hw::ch::TERMINATOR {
            return;
        }
        poke(gb, hl.wrapping_add(i), byte);
    }
}

/// Status (`PSN`, `BRN`, `FRZ`, `PAR`, `SLP`) od `hl`; `false`, gdy brak statusu.
///
/// # Źródło asm
/// `home/pokemon.asm` → `PrintStatusConditionNotFainted`; `engine/pokemon/status_ailments.asm` →
/// `PrintStatusAilment`.
pub(crate) fn print_status_condition_not_fainted(gb: &mut Gb, status: u16, hl: u16) -> bool {
    let value = gb.r8(status);
    let text = if value & (1 << PSN) != 0 {
        "PSN"
    } else if value & (1 << BRN) != 0 {
        "BRN"
    } else if value & (1 << FRZ) != 0 {
        "FRZ"
    } else if value & (1 << PAR) != 0 {
        "PAR"
    } else if value & SLP_MASK != 0 {
        "SLP"
    } else {
        return false;
    };
    let bytes = gb.data.text.encode(text).unwrap_or_default();
    for (i, byte) in (0..).zip(bytes) {
        poke(gb, hl.wrapping_add(i), byte);
    }
    true
}

/// `:L` i poziom (2 cyfry; od 100 — 3 cyfry na miejscu `:L`).
///
/// # Źródło asm
/// `home/pokemon.asm` → `PrintLevel`, `PrintLevelCommon` (`wTempByteValue`, `LEFT_ALIGN`).
pub(crate) fn print_level(gb: &mut Gb, hl: u16, level: u8) {
    gb.w8(W_TEMP_BYTE_VALUE, level);
    if level < 100 {
        poke(gb, hl, 0x6E); // <LV>
        print_number(gb, hl.wrapping_add(1), u32::from(level), 2, LEFT_ALIGN);
    } else {
        poke(gb, hl, 0x6E);
        print_number(gb, hl, u32::from(level), 3, LEFT_ALIGN);
    }
}

/// Menu walki `FIGHT` / `PkMn` / `ITEM` / `RUN` w dwóch kolumnach; `true` = koniec walki (ucieczka udana albo
/// Pokémon złapany).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `DisplayBattleMenu` (`.handleBattleMenuInput`, `.leftColumn`, `.rightColumn`,
/// `.AButtonPressed` z zamianą `ITEM` ↔ `PkMn`, `.handleMenuSelection`), `PartyMenuOrRockOrRun`,
/// `BattleMenu_RunWasSelected`.
///
/// # Uproszczenia
/// Safari Zone, pokaz starca i walka przez kabel — kolejne etapy: zapis w konsoli i menu od nowa; drużyna (`PkMn`) —
/// [`party_menu_or_rock_or_run`], torba (`ITEM`) — [`bag_was_selected`].
///
/// # Errors
/// Soft reset w menu.
pub(crate) async fn display_battle_menu(gb: &mut Gb, vblank: HudVblank) -> GameResult<bool> {
    let mut vblank = vblank;
    loop {
        crate::home::copy2::load_screen_tiles_from_buffer1_split(gb).await;
        let battle_type = gb.r8(W_BATTLE_TYPE);
        if battle_type == 0 {
            draw_huds_and_hp_bars_at(gb, vblank).await;
            print_empty_string(gb).await?;
            save_screen_tiles_to_buffer1(gb);
        }
        gb.wram.text_box_id = if battle_type == BATTLE_TYPE_SAFARI {
            SAFARI_BATTLE_MENU_TEMPLATE
        } else {
            BATTLE_MENU_TEMPLATE
        };
        display_text_box_id(gb).await?;
        if battle_type == BATTLE_TYPE_OLD_MAN {
            gb.port.log("[R46] pokaz łapania przez starca — kolejny etap");
            return Ok(true);
        }
        let saved = gb.wram.battle_and_start_saved_menu_item;
        gb.wram.current_menu_item = saved;
        gb.wram.last_menu_item = saved;
        let mut right = saved >= 2;
        if right {
            gb.wram.current_menu_item = saved - 2;
            gb.wram.last_menu_item = saved - 2;
        }
        loop {
            if right {
                poke(gb, coord(9, 14), SPACE);
                poke(gb, coord(9, 16), SPACE);
                set_menu(gb, 0x0F, PAD_LEFT | PAD_A);
                let keys = handle_menu_input(gb).await?;
                if keys & PAD_LEFT != 0 {
                    right = false;
                    continue;
                }
                gb.wram.current_menu_item = gb.wram.current_menu_item.wrapping_add(2);
            } else {
                poke(gb, coord(15, 14), SPACE);
                poke(gb, coord(15, 16), SPACE);
                set_menu(gb, 0x09, PAD_RIGHT | PAD_A);
                let keys = handle_menu_input(gb).await?;
                if keys & PAD_RIGHT != 0 {
                    right = true;
                    continue;
                }
            }
            break;
        }
        place_unfilled_arrow_menu_cursor(gb);
        let mut item = gb.wram.current_menu_item;
        gb.wram.battle_and_start_saved_menu_item = item;
        if battle_type != BATTLE_TYPE_SAFARI {
            item = match item {
                1 => 2,
                2 => 1,
                other => other,
            };
        }
        match item {
            0 => {
                if battle_type == BATTLE_TYPE_SAFARI {
                    gb.port.log("[R56] Safari Ball — kolejny etap");
                    continue;
                }
                gb.w8(W_NUM_RUN_ATTEMPTS, 0);
                load_screen_tiles_from_buffer1(gb);
                return Ok(false);
            }
            2 => {
                match item_was_selected(gb, battle_type).await? {
                    Torba::Uzyty => return Ok(false),
                    Torba::Zlapany => return Ok(true),
                    Torba::Powrot => {}
                }
                // ETAP R20: po torbie HUD-y rysowane od nowa z VBlank z wyroczni `# pc` (w grze — jak `Labels`).
                vblank = HudVblank::Labels;
            }
            1 => {
                if party_menu_or_rock_or_run(gb).await? {
                    return Ok(false);
                }
            }
            _ => {
                // BattleMenu_RunWasSelected
                load_screen_tiles_from_buffer1(gb);
                gb.wram.current_menu_item = 3;
                let escaped = try_running_from_battle(gb, W_BATTLE_MON_SPEED).await?;
                gb.w8(W_FORCE_PLAYER_TO_CHOOSE_MON, 0);
                if escaped {
                    return Ok(true);
                }
                if gb.r8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN) != 0 {
                    return Ok(false);
                }
            }
        }
    }
}

/// `ITEM` w menu walki (`.upperLeftMenuItemWasNotSelected` z `a` = 2): walka przez kabel i Safari Zone — kolejne
/// etapy (zapis w konsoli), inaczej [`bag_was_selected`]; `true` = przedmiot użyty.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `DisplayBattleMenu` (`.notLinkBattle`: `SaveScreenTilesToBuffer2`).
///
/// # Errors
/// Soft reset w menu i tekstach.
async fn item_was_selected(gb: &mut Gb, battle_type: u8) -> GameResult<Torba> {
    if gb.r8(crate::ram::W_LINK_STATE) == LINK_STATE_BATTLING {
        gb.port.log("torba w walce przez kabel — poza planem 1.0");
        return Ok(Torba::Powrot);
    }
    crate::home::copy2::save_screen_tiles_to_buffer2(gb);
    if battle_type == BATTLE_TYPE_SAFARI {
        gb.port.log("[R56] przynęta w Safari Zone — kolejny etap");
        return Ok(Torba::Powrot);
    }
    bag_was_selected(gb).await
}

/// Wynik torby w walce.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Torba {
    /// B albo CANCEL — powrót do menu walki.
    Powrot,
    /// Przedmiot użyty — tura zużyta (`wActionResultOrTookBattleTurn` = 1).
    Uzyty,
    /// Pokémon złapany Poké Ballem — koniec walki (`wBattleResult` = 2).
    Zlapany,
}

/// `ITEM` w menu walki: torba i użycie przedmiotu ([`Torba`]).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `BagWasSelected`, `DisplayPlayerBag`, `DisplayBagMenu` (`wPrintItemPrices`,
/// `ITEMLISTMENU`, `wBagSavedMenuItem`), `UseBagItem` (`GetItemName`, `CopyToStringBuffer`, `wPseudoItemID`,
/// `UseItem`, `LoadHudTilePatterns`, `ClearSprites`, nieudane użycie → `BagWasSelected`, licznik ruchu wiążącego,
/// `.checkIfMonCaptured`, `.returnAfterUsingItem_NoCapture`, `.returnAfterCapturingMon`).
///
/// # Uproszczenia
/// Pokaz starca (`OldManItemList`) — etap R46.
///
/// # Errors
/// Soft reset w menu i tekstach.
async fn bag_was_selected(gb: &mut Gb) -> GameResult<Torba> {
    use crate::ram::{
        W_BAG_SAVED_MENU_ITEM, W_CUR_ITEM, W_LIST_POINTER, W_MENU_ITEM_TO_SWAP, W_NAMED_OBJECT_INDEX,
        W_NUM_BAG_ITEMS, W_PLAYER_BATTLE_STATUS1, W_PLAYER_NUM_ATTACKS_LEFT, W_PRINT_ITEM_PRICES,
        W_PSEUDO_ITEM_ID,
    };
    loop {
        load_screen_tiles_from_buffer1(gb);
        if gb.r8(W_BATTLE_TYPE) == 0 {
            draw_huds_and_hp_bars_at(gb, HudVblank::Labels).await;
        }
        let [lo, hi] = W_NUM_BAG_ITEMS.to_le_bytes();
        gb.w8(W_LIST_POINTER, lo);
        gb.w8(W_LIST_POINTER + 1, hi);
        gb.w8(W_PRINT_ITEM_PRICES, 0);
        gb.wram.list_menu_id = crate::home::list_menu::ITEMLISTMENU;
        gb.wram.current_menu_item = gb.r8(W_BAG_SAVED_MENU_ITEM);
        let chosen = crate::home::list_menu::display_list_menu_id(gb).await?;
        gb.w8(W_BAG_SAVED_MENU_ITEM, gb.wram.current_menu_item);
        gb.wram.menu_watch_moving_out_of_bounds = 0;
        gb.w8(W_MENU_ITEM_TO_SWAP, 0);
        if !chosen {
            return Ok(Torba::Powrot);
        }
        // UseBagItem
        gb.w8(W_NAMED_OBJECT_INDEX, gb.r8(W_CUR_ITEM));
        crate::home::names::get_item_name(gb);
        crate::engine::battle::core::turn::copy_to_string_buffer_vblank(gb).await;
        gb.w8(W_PSEUDO_ITEM_ID, 0);
        crate::engine::items::item_effects::use_item_(gb).await?;
        load_hud_tile_patterns(gb).await;
        clear_sprites(gb);
        gb.wram.current_menu_item = 0;
        if gb.r8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN) == 0 {
            continue;
        }
        let status1 = gb.r8(W_PLAYER_BATTLE_STATUS1);
        if status1 & (1 << USING_TRAPPING_MOVE) != 0 {
            let left = gb.r8(W_PLAYER_NUM_ATTACKS_LEFT).wrapping_sub(1);
            gb.w8(W_PLAYER_NUM_ATTACKS_LEFT, left);
            if left == 0 {
                gb.w8(W_PLAYER_BATTLE_STATUS1, status1 & !(1 << USING_TRAPPING_MOVE));
            }
        }
        if gb.r8(crate::ram::W_CAPTURED_MON_SPECIES) != 0 {
            // .returnAfterCapturingMon
            crate::home::palettes::gb_pal_normal(gb);
            gb.w8(crate::ram::W_CAPTURED_MON_SPECIES, 0);
            gb.w8(W_BATTLE_RESULT, 2);
            return Ok(Torba::Zlapany);
        }
        load_screen_tiles_from_buffer1(gb);
        draw_huds_and_hp_bars_at(gb, HudVblank::Labels).await;
        delay3(gb).await;
        crate::home::palettes::gb_pal_normal(gb);
        return Ok(Torba::Uzyty);
    }
}

/// `PkMn` w menu walki: menu drużyny, podmenu SWITCH / STATS / CANCEL i zmiana Pokémona; `true` = Pokémon
/// zmieniony (tura zużyta, `wActionResultOrTookBattleTurn` = 1), `false` = powrót do menu walki.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `PartyMenuOrRockOrRun` (`SaveScreenTilesToBuffer2`, `.partyMenuWasSelected`,
/// `.quitPartyMenu`, `.partyMonDeselected`, `.partyMonWasSelected` z `SWITCH_STATS_CANCEL_MENU_TEMPLATE`,
/// `.switchMon`, `.notAlreadyOut`), `AlreadyOutText`, `HasMonFainted`, dalej [`switch_player_mon`].
///
/// # Uproszczenia
/// Kamień w Safari Zone (`SAFARI_ROCK`) — etap R56; STATS — [`stats_was_selected`].
///
/// # Errors
/// Soft reset w menu i tekstach.
async fn party_menu_or_rock_or_run(gb: &mut Gb) -> GameResult<bool> {
    crate::home::copy2::save_screen_tiles_to_buffer2(gb);
    if gb.r8(W_BATTLE_TYPE) == BATTLE_TYPE_SAFARI {
        gb.port.log("[R56] kamień w Safari Zone — kolejny etap");
        return Ok(false);
    }
    'party_menu_was_selected: loop {
        load_screen_tiles_from_buffer1(gb);
        gb.w8(crate::ram::W_PARTY_MENU_TYPE_OR_MESSAGE_ID, 0);
        gb.w8(crate::ram::W_MENU_ITEM_TO_SWAP, 0);
        let mut chosen = crate::home::pokemon::display_party_menu(gb).await?;
        loop {
            if !chosen {
                // .quitPartyMenu
                crate::home::clear_sprites::clear_sprites(gb);
                crate::home::palettes::gb_pal_white_out(gb);
                load_hud_tile_patterns(gb).await;
                crate::home::copy2::load_screen_tiles_from_buffer2(gb);
                crate::home::palettes::gb_pal_normal(gb);
                return Ok(false);
            }
            gb.wram.text_box_id = crate::hw::SWITCH_STATS_CANCEL_MENU_TEMPLATE;
            display_text_box_id(gb).await?;
            gb.wram.top_menu_item_y = 0x0C;
            gb.wram.top_menu_item_x = 0x0C;
            gb.wram.current_menu_item = 0;
            gb.wram.max_menu_item = 2;
            gb.wram.menu_watched_keys = PAD_B | PAD_A;
            gb.wram.last_menu_item = 0;
            let keys = handle_menu_input(gb).await?;
            let deselected = if keys & PAD_B != 0 {
                true
            } else {
                place_unfilled_arrow_menu_cursor(gb);
                match gb.wram.current_menu_item {
                    2 => {
                        chosen = false;
                        continue;
                    }
                    0 => {
                        if gb.wram.which_pokemon == gb.r8(W_PLAYER_MON_NUMBER) {
                            let src = far_text(gb, &["_AlreadyOutText"]);
                            print_text(gb, src).await?;
                            true
                        } else if has_mon_fainted(gb).await? {
                            true
                        } else {
                            gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 1);
                            crate::home::palettes::gb_pal_white_out(gb);
                            crate::home::clear_sprites::clear_sprites(gb);
                            load_hud_tile_patterns(gb).await;
                            load_screen_tiles_from_buffer1(gb);
                            crate::home::palettes::gb_pal_normal(gb);
                            switch_player_mon(gb).await?;
                            return Ok(true);
                        }
                    }
                    _ => {
                        stats_was_selected(gb).await?;
                        continue 'party_menu_was_selected;
                    }
                }
            };
            if deselected {
                // .partyMonDeselected
                gb.fill_mem(coord(11, 11), 6 * 20 + 9, SPACE);
                gb.w8(crate::ram::W_PARTY_MENU_TYPE_OR_MESSAGE_ID, 0);
                chosen = crate::home::pokemon::go_back_to_party_menu(gb).await?;
            }
        }
    }
}

/// STATS w menu drużyny w walce: dwie strony ekranu statusu, potem obrazek przeciwnika od nowa (zastępca albo
/// zmniejszony kształt przez animację strony `hWhoseTurn` — błąd oryginału: w turze gracza rysuje się po stronie
/// gracza).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `PartyMenuOrRockOrRun.partyMonWasSelected` (gałąź STATS, `.doEnemyMonAnimation`,
/// `.enemyMonPicReloaded`).
///
/// # Errors
/// Soft reset w czekaniu na przycisk.
async fn stats_was_selected(gb: &mut Gb) -> GameResult {
    gb.w8(crate::ram::W_MON_DATA_LOCATION, 0);
    clear_sprites(gb);
    crate::engine::pokemon::status_screen::status_screen(gb).await?;
    crate::engine::pokemon::status_screen::status_screen2(gb).await?;
    if gb.r8(crate::ram::W_ENEMY_BATTLE_STATUS2) & (1 << turn::HAS_SUBSTITUTE_UP) != 0 {
        crate::engine::battle::animations::animation_substitute(gb).await;
    } else if gb.r8(crate::ram::W_ENEMY_MON_MINIMIZED) != 0 {
        crate::engine::battle::animations::animation_minimize_mon(gb).await;
    } else {
        let species = gb.r8(crate::ram::W_ENEMY_MON_SPECIES);
        gb.wram.cur_party_species = species;
        gb.wram.cur_species = species;
        get_mon_header(gb);
        load_mon_front_sprite(gb, V_CHARS2).await;
    }
    Ok(())
}

/// Zmiana Pokémona gracza: „X enough! / OK! / good! Come back!”, 50 klatek, zmniejszanie obrazka, flagi
/// doświadczenia, dane z drużyny i wypuszczenie nowego Pokémona.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `SwitchPlayerMon` (`callfar RetreatMon`, `DelayFrames 50`,
/// `AnimateRetreatingPlayerMon`, `FlagActionPredef` × 2, `LoadBattleMonFromParty`, `SendOutMon`,
/// `SaveScreenTilesToBuffer1`, `wCurrentMenuItem = 2`).
///
/// # Errors
/// Soft reset w tekstach.
async fn switch_player_mon(gb: &mut Gb) -> GameResult {
    crate::engine::battle::common_text::retreat_mon(gb).await?;
    delay_frames(gb, 50).await;
    animate_retreating_player_mon(gb).await;
    let which = gb.wram.which_pokemon;
    gb.w8(W_PLAYER_MON_NUMBER, which);
    for flags in [W_PARTY_GAIN_EXP_FLAGS, W_PARTY_FOUGHT_CURRENT_ENEMY_FLAGS] {
        flag_set(gb, flags, which);
    }
    load_battle_mon_from_party(gb);
    send_out_mon(gb).await?;
    save_screen_tiles_to_buffer1(gb);
    gb.wram.current_menu_item = 2;
    Ok(())
}

/// Obrazek Pokémona gracza maleje w dwóch krokach (5×5, 3×3) i znika; zostaje kafelek Poké Balla $4C w (5, 11).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `AnimateRetreatingPlayerMon` (`ClearScreenArea` 7×7, `CopyDownscaledMonTiles`,
/// `DelayFrames 4`, `Delay3`, `.clearScreenArea`).
async fn animate_retreating_player_mon(gb: &mut Gb) {
    clear_screen_area(gb, coord(1, 5), 7, 7);
    gb.w8(W_DOWNSCALED_MON_SIZE, 0);
    gb.w8(H_FF8B, 0); // hBaseTileID
    copy_downscaled_mon_tiles(gb, coord(3, 7), 0, 0);
    delay_frames(gb, 4).await;
    clear_screen_area(gb, coord(1, 5), 7, 7);
    gb.w8(W_DOWNSCALED_MON_SIZE, 1);
    gb.w8(H_FF8B, 0);
    copy_downscaled_mon_tiles(gb, coord(4, 9), 1, 0);
    delay3(gb).await;
    clear_screen_area(gb, coord(1, 5), 7, 7);
    poke(gb, coord(5, 11), 0x4C);
    clear_screen_area(gb, coord(1, 5), 7, 7);
}

/// Ustawia menu dwuwierszowe w kolumnie `x` (wiersz $0E, 2 pozycje) z obserwowanymi klawiszami `keys`.
fn set_menu(gb: &mut Gb, x: u8, keys: u8) {
    gb.wram.top_menu_item_y = 0x0E;
    gb.wram.top_menu_item_x = x;
    gb.wram.max_menu_item = 1;
    gb.wram.menu_watched_keys = keys;
}

/// Próba ucieczki (szybkość gracza spod adresu `speed`: `wBattleMonSpeed` z menu walki, `wPartyMon1Speed` po
/// omdleniu — błąd oryginału): zawsze z ducha, Safari i walki przez kabel; z dzikim Pokémonem — gdy szybszy albo
/// los ≤ szybkość × 32 / (szybkość przeciwnika / 4 mod 256) + 30 × (próby − 1); z trenerem — nigdy.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `TryRunningFromBattle` (`.trainerBattle`, `.compareWithRandomValue`,
/// `.canEscape`, `.playSound`).
///
/// # Uproszczenia
/// Walka przez kabel — nie ma walk przez kabel.
///
/// # Errors
/// Soft reset w tekście.
pub(crate) async fn try_running_from_battle(gb: &mut Gb, speed: u16) -> GameResult<bool> {
    let can_escape = 'check: {
        if is_ghost_battle(gb) || gb.r8(W_BATTLE_TYPE) == BATTLE_TYPE_SAFARI {
            break 'check true;
        }
        if gb.r8(W_IS_IN_BATTLE) != 1 {
            let src = far_text(gb, &["_NoRunningText"]);
            print_text(gb, src).await?;
            gb.w8(W_FORCE_PLAYER_TO_CHOOSE_MON, 1);
            save_screen_tiles_to_buffer1(gb);
            return Ok(false);
        }
        let attempts = gb.r8(W_NUM_RUN_ATTEMPTS).wrapping_add(1);
        gb.w8(W_NUM_RUN_ATTEMPTS, attempts);
        let player = gb.r16be(speed);
        let enemy = gb.r16be(W_ENEMY_MON_SPEED);
        gb.w16be(H_ENEMY_SPEED, enemy);
        load_screen_tiles_from_buffer1(gb);
        if player >= enemy {
            break 'check true;
        }
        let divisor = (enemy >> 2) & 0xFF;
        if divisor == 0 {
            break 'check true;
        }
        let quotient = ((u32::from(player) * 32) & 0xFFFF) / u32::from(divisor);
        if quotient > 0xFF {
            break 'check true;
        }
        let mut q = u8::try_from(quotient).unwrap_or(0xFF);
        for _ in 1..attempts {
            match q.checked_add(30) {
                Some(v) => q = v,
                None => break 'check true,
            }
        }
        let random = battle_random(gb);
        q >= random
    };
    if !can_escape {
        gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 1);
        let src = far_text(gb, &["_CantEscapeText"]);
        print_text(gb, src).await?;
        gb.w8(W_FORCE_PLAYER_TO_CHOOSE_MON, 1);
        save_screen_tiles_to_buffer1(gb);
        return Ok(false);
    }
    gb.w8(W_BATTLE_RESULT, 2);
    play_sound_wait_for_current(gb, Sfx::Run).await;
    let src = far_text(gb, &["_GotAwayText"]);
    print_text(gb, src).await?;
    wait_for_sound_to_finish(gb).await;
    save_screen_tiles_to_buffer1(gb);
    Ok(true)
}
