//! `engine/items/item_effects.asm`: witaminy i Rare Candy poza walką (`ItemUseMedicine.useVitamin`,
//! `.useRareCandy`; ETAP R23).

use super::RARE_CANDY;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound};
use crate::home::text::print_text;
use crate::mem::Gb;
use crate::ram::{
    W_CUR_ENEMY_LEVEL, W_CUR_ITEM, W_CUR_SPECIES, W_FORCE_EVOLUTION, W_MON_DATA_LOCATION, W_NUM_BAG_ITEMS,
    W_PARTY_MENU_TYPE_OR_MESSAGE_ID, W_POKEDEX_NUM, W_STRING_BUFFER,
};

/// `HP_UP` (pierwsza witamina).
const HP_UP: u8 = 0x23;
/// `MON_LEVEL`.
const MON_LEVEL: u16 = 33;
/// `MON_EXP`.
const MON_EXP: u16 = 14;
/// `MON_HP`.
const MON_HP: u16 = 1;
/// `MON_HP_EXP`.
const MON_HP_EXP: u16 = 17;
/// `MON_MAXHP`.
const MON_MAXHP: u16 = 34;
/// `MAX_LEVEL`.
const MAX_LEVEL: u8 = 100;
/// `RARE_CANDY_MSG`.
const RARE_CANDY_MSG: u8 = 0xF8;
/// `STAT_NAME_LENGTH`.
const STAT_NAME_LENGTH: usize = 10;
/// `VitaminStats` (`data/battle/stat_names.asm`).
const VITAMIN_STATS: [&str; 5] = ["HEALTH", "ATTACK", "DEFENSE", "SPEED", "SPECIAL"];

/// Witamina (`HP_UP`, `PROTEIN`, `IRON`, `CARBOS`, `CALCIUM`) albo Rare Candy na Pokémona `which` (struktura pod
/// `mon`) wybranego w menu drużyny.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUseMedicine.useVitamin` (`GetMonHeader`, `GetPartyMonName`, `.noCarry2`,
/// `.noCarry3`, `.statNameLoop`, `.gotStatName`, `.vitaminNoEffect`, `.recalculateStats`), `.useRareCandy`,
/// `VitaminStatRoseText`, `VitaminNoEffectText`, `RemoveUsedItem`; `data/battle/stat_names.asm` → `VitaminStats`.
///
/// # Zgodność ze sprzętem
/// Jak w asm: witamina dodaje 2560 punktów doświadczenia statystyki (starszy bajt + 10, gdy był < 100) i liczy
/// statystyki od nowa; brak efektu nie zeruje `wActionResultOrTookBattleTurn` (przedmiot zostaje, menu drużyny
/// znika jak po użyciu). `wPokedexNum` dostaje numer gatunku (nie numer Pokédexu).
///
/// # Uproszczenia
/// `CopyData` nazwy statystyki kopiuje `STAT_NAME_LENGTH` bajtów — za „SPECIAL@” w ROM-ie leży kod, port wpisuje
/// zera. Dźwięk tylko jako czas.
///
/// # Errors
/// Soft reset w tekstach i menu.
pub(super) async fn use_vitamin(gb: &mut Gb, mon: u16, which: u8) -> GameResult {
    let species = gb.r8(mon);
    gb.w8(W_CUR_SPECIES, species);
    gb.w8(W_POKEDEX_NUM, species);
    let level = gb.r8(mon + MON_LEVEL);
    gb.w8(W_CUR_ENEMY_LEVEL, level);
    crate::home::pokemon::get_mon_header(gb);
    crate::home::names::get_party_mon_name(gb, which);
    let item = gb.r8(W_CUR_ITEM);
    if item == RARE_CANDY {
        return use_rare_candy(gb, mon, which, species).await;
    }
    let stat = item.wrapping_sub(HP_UP);
    let at = mon + MON_HP_EXP + u16::from(stat) * 2;
    let msb = gb.r8(at);
    if msb >= 100 {
        return vitamin_no_effect(gb).await;
    }
    gb.w8(at, msb + 10);
    crate::engine::pokemon::evos_moves::calc_stats(gb, mon, true).await;
    let mut name = VITAMIN_STATS
        .get(usize::from(stat))
        .and_then(|n| gb.data.text.encode(n))
        .unwrap_or_default();
    name.push(crate::hw::ch::TERMINATOR);
    name.resize(STAT_NAME_LENGTH, 0);
    for (i, byte) in (0..).zip(name) {
        gb.w8(W_STRING_BUFFER + i, byte);
    }
    play_sound(gb, Sfx::HealAilment);
    let src = far_text(gb, &["_VitaminStatRoseText"]);
    print_text(gb, src).await?;
    remove_used_item(gb);
    Ok(())
}

/// `.vitaminNoEffect`: „It won't have any effect.” i biała paleta.
async fn vitamin_no_effect(gb: &mut Gb) -> GameResult {
    let src = far_text(gb, &["_VitaminNoEffectText"]);
    print_text(gb, src).await?;
    crate::home::palettes::gb_pal_white_out(gb);
    Ok(())
}

/// `RemoveUsedItem`: jedna sztuka `wCurItem` (indeks `wWhichPokemon`) z torby.
pub(super) fn remove_used_item(gb: &mut Gb) {
    gb.wram.item_quantity = 1;
    crate::engine::items::inventory::remove_item_from_inventory(gb, W_NUM_BAG_ITEMS);
}

/// Rare Candy: poziom + 1, doświadczenie minimalne dla poziomu, statystyki od nowa, HP + przyrost max HP, menu
/// drużyny z „X grew to level N!”, ramka statystyk, nauka ruchu i ewolucja.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUseMedicine.useRareCandy`; `engine/pokemon/experience.asm` →
/// `CalcExperience`; `engine/menus/party_menu.asm` → `RareCandyText`; `engine/pokemon/status_screen.asm` →
/// `PrintStatsBox` (`LEVEL_UP_STATS_BOX`); `engine/pokemon/evos_moves.asm` → `LearnMoveFromLevelUp`,
/// `TryEvolvingMon`.
///
/// # Zgodność ze sprzętem
/// Jak w asm: `wForceEvolution` = 0 przed `TryEvolvingMon` (ewolucja tylko z bitu `wCanEvolveFlags` tego
/// Pokémona), `wUpdateSpritesEnabled` = 1 po ewolucji.
///
/// # Uproszczenia
/// `hExperience` (HRAM) nie jest zapisywane — doświadczenie trafia od razu do struktury Pokémona.
///
/// # Errors
/// Soft reset w tekstach, menu i ewolucji.
async fn use_rare_candy(gb: &mut Gb, mon: u16, which: u8, species: u8) -> GameResult {
    let level = gb.r8(mon + MON_LEVEL);
    if level == MAX_LEVEL {
        return vitamin_no_effect(gb).await;
    }
    let level = level.wrapping_add(1);
    gb.w8(mon + MON_LEVEL, level);
    gb.w8(W_CUR_ENEMY_LEVEL, level);
    let growth = gb.wram.mon_header[19];
    let exp = crate::engine::pokemon::add_mon::calc_experience(gb, growth, level);
    let [_, e0, e1, e2] = exp.to_be_bytes();
    gb.w8(mon + MON_EXP, e0);
    gb.w8(mon + MON_EXP + 1, e1);
    gb.w8(mon + MON_EXP + 2, e2);
    let saved_which = gb.wram.which_pokemon;
    let saved_item = gb.r8(W_CUR_ITEM);
    let old_max = gb.r16be(mon + MON_MAXHP);
    crate::engine::pokemon::evos_moves::calc_stats(gb, mon, true).await;
    let gained = gb.r16be(mon + MON_MAXHP).wrapping_sub(old_max);
    let hp = gb.r16be(mon + MON_HP).wrapping_add(gained);
    gb.w16be(mon + MON_HP, hp);
    gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, RARE_CANDY_MSG);
    crate::engine::menus::party_menu::redraw_party_menu_(gb).await?;
    gb.wram.which_pokemon = which;
    gb.w8(W_POKEDEX_NUM, species);
    gb.w8(W_MON_DATA_LOCATION, 0);
    crate::engine::pokemon::evos_moves::load_mon_data(gb, which);
    crate::engine::pokemon::status_screen::print_stats_box(
        gb,
        crate::engine::pokemon::status_screen::LEVEL_UP_STATS_BOX,
    )
    .await?;
    crate::home::text::wait_for_text_scroll_button_press(gb).await?;
    gb.w8(W_MON_DATA_LOCATION, 0);
    crate::engine::pokemon::evos_moves::learn_move_from_level_up(gb).await?;
    gb.w8(W_FORCE_EVOLUTION, 0);
    crate::engine::pokemon::evos_moves::try_evolving_mon(gb).await?;
    gb.wram.update_sprites_enabled = 1;
    gb.w8(W_CUR_ITEM, saved_item);
    gb.wram.which_pokemon = saved_which;
    remove_used_item(gb);
    Ok(())
}
