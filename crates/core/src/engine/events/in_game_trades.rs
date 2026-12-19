//! `engine/events/in_game_trades.asm`: wymiany z NPC (ETAP R43).

use std::rc::Rc;

use crate::exec::GameResult;
use crate::home::copy2::{clear_screen, load_screen_tiles_from_buffer2, save_screen_tiles_to_buffer2};
use crate::home::delay::delay_frames;
use crate::home::fade::load_gb_pal;
use crate::home::names::get_mon_name;
use crate::home::palettes::{delay3, gb_pal_white_out_with_delay3};
use crate::home::pokemon::display_party_menu;
use crate::home::text::{Src, print_text};
use crate::home::yes_no::yes_no_choice;
use crate::hw::{NAME_LENGTH, ch};
use crate::mem::Gb;
use crate::ram::{
    W_COMPLETED_IN_GAME_TRADE_FLAGS, W_CUR_ENEMY_LEVEL, W_IN_GAME_TRADE_GIVE_MON_NAME,
    W_IN_GAME_TRADE_GIVE_MON_SPECIES, W_IN_GAME_TRADE_MON_NICK, W_IN_GAME_TRADE_RECEIVE_MON_NAME,
    W_IN_GAME_TRADE_RECEIVE_MON_SPECIES, W_IN_GAME_TRADE_TEXT_POINTER_TABLE_INDEX,
    W_IN_GAME_TRADE_TEXT_POINTER_TABLE_POINTER, W_LINK_ENEMY_TRAINER_NAME, W_MON_DATA_LOCATION,
    W_PARTY_MENU_TYPE_OR_MESSAGE_ID, W_PARTY_MON1_LEVEL, W_PARTY_MON1_OTID, W_REMOVE_MON_FROM_BOX,
    W_TRADED_ENEMY_MON_OT, W_TRADED_ENEMY_MON_OTID, W_TRADED_ENEMY_MON_SPECIES, W_TRADED_PLAYER_MON_OT,
    W_TRADED_PLAYER_MON_OTID, W_TRADED_PLAYER_MON_SPECIES, W_WHICH_TRADE,
};

/// `TRADETEXT_WANNA_TRADE`.
const TRADETEXT_WANNA_TRADE: u8 = 0;
/// `TRADETEXT_NO_TRADE`.
const TRADETEXT_NO_TRADE: u8 = 1;
/// `TRADETEXT_WRONG_MON`.
const TRADETEXT_WRONG_MON: u8 = 2;
/// `TRADETEXT_THANKS`.
const TRADETEXT_THANKS: u8 = 3;
/// `TRADETEXT_AFTER_TRADE`.
const TRADETEXT_AFTER_TRADE: u8 = 4;
/// Teksty `TradeTextPointers1–3` w kolejności `TRADETEXT_*` (z numerem zestawu w miejscu `{}`).
const TRADE_TEXTS: [&str; 5] = ["WannaTrade", "NoTrade", "WrongMon", "Thanks", "AfterTrade"];
/// Adresy ROM `TradeTextPointers1–3` (bank $1C pokered `3c81434`; zgodność z `pokered.sym` sprawdza test
/// w `rustred-asm`) — `DoInGameTradeDialogue` wpisuje je do `wInGameTradeTextPointerTablePointer`.
pub const TRADE_TEXT_POINTERS: [u16; 3] = [0x5D6A, 0x5D74, 0x5D7E];
/// `PARTYMON_STRUCT_LENGTH`.
const PARTYMON_STRUCT_LENGTH: u16 = 44;
/// `wPartyMonOT` ($D273).
const W_PARTY_MON_OT: u16 = 0xD273;
/// `wPartyMonNicks` ($D2B5).
const W_PARTY_MON_NICKS: u16 = 0xD2B5;
/// `TX_SOUND_GET_KEY_ITEM` (`sound_get_key_item`).
const TX_SOUND_GET_KEY_ITEM: u8 = 0x11;
/// `TX_PAUSE` (`text_pause`).
const TX_PAUSE: u8 = 0x0A;

/// Rozmowa z NPC wymiany `wWhichTrade`: propozycja i YES/NO, wybór Pokémona, wymiana z animacją, podziękowanie;
/// po wymianie — tekst po wymianie.
///
/// # Źródło asm
/// `engine/events/in_game_trades.asm` → `DoInGameTradeDialogue` (`SaveScreenTilesToBuffer2`, `TradeMons`,
/// `InGameTrade_GetMonName`, `FlagAction` na `wCompletedInGameTradeFlags`, `YesNoChoice`, `InGameTrade_DoTrade`,
/// `TradedForText`, `.printText`).
///
/// # Zgodność ze sprzętem
/// `wInGameTradeTextPointerTablePointer` dostaje adres ROM tabeli tekstów ([`TRADE_TEXT_POINTERS`]); tekst wybiera
/// się po tym adresie.
///
/// # Errors
/// Soft reset w tekstach i menu.
pub async fn do_in_game_trade_dialogue(gb: &mut Gb) -> GameResult {
    save_screen_tiles_to_buffer2(gb);
    let which = gb.r8(W_WHICH_TRADE);
    let Some(trade) = gb.data.map_events.trades.get(usize::from(which)).cloned() else {
        return Ok(());
    };
    gb.w8(W_IN_GAME_TRADE_GIVE_MON_SPECIES, trade.give);
    gb.w8(W_IN_GAME_TRADE_RECEIVE_MON_SPECIES, trade.get);
    let mut nick = gb.data.text.encode(&trade.nickname).unwrap_or_default();
    nick.resize(usize::from(NAME_LENGTH), ch::TERMINATOR);
    gb.copy_bytes_to(W_IN_GAME_TRADE_MON_NICK, &nick);
    let pointer = TRADE_TEXT_POINTERS
        .get(usize::from(trade.dialog_set))
        .copied()
        .unwrap_or(TRADE_TEXT_POINTERS[0]);
    gb.copy_bytes_to(W_IN_GAME_TRADE_TEXT_POINTER_TABLE_POINTER, &pointer.to_le_bytes());
    in_game_trade_get_mon_name(gb, trade.give, W_IN_GAME_TRADE_GIVE_MON_NAME);
    in_game_trade_get_mon_name(gb, trade.get, W_IN_GAME_TRADE_RECEIVE_MON_NAME);
    if flag(gb, which) {
        gb.w8(W_IN_GAME_TRADE_TEXT_POINTER_TABLE_INDEX, TRADETEXT_AFTER_TRADE);
        return print_trade_text(gb).await;
    }
    gb.w8(W_IN_GAME_TRADE_TEXT_POINTER_TABLE_INDEX, TRADETEXT_WANNA_TRADE);
    print_trade_text(gb).await?;
    gb.w8(W_IN_GAME_TRADE_TEXT_POINTER_TABLE_INDEX, TRADETEXT_NO_TRADE);
    yes_no_choice(gb).await?;
    if gb.wram.current_menu_item != 0 {
        return print_trade_text(gb).await;
    }
    if Box::pin(in_game_trade_do_trade(gb)).await? {
        let text = gb.data.text.index("_TradedForText").unwrap_or(0);
        let [lo, hi] = text.to_le_bytes();
        // `TradedForText`: `text_far _TradedForText`, `sound_get_key_item`, `text_pause`, `text_end`.
        let src = Src::Bytes(
            Rc::from(vec![0x17, lo, hi, 0x00, TX_SOUND_GET_KEY_ITEM, TX_PAUSE, 0x50]),
            0,
        );
        Box::pin(print_text(gb, src)).await?;
    }
    print_trade_text(gb).await
}

/// `.printText`: tekst `wInGameTradeTextPointerTableIndex` z zestawu wymiany.
async fn print_trade_text(gb: &mut Gb) -> GameResult {
    let pointer = u16::from_le_bytes([
        gb.r8(W_IN_GAME_TRADE_TEXT_POINTER_TABLE_POINTER),
        gb.r8(W_IN_GAME_TRADE_TEXT_POINTER_TABLE_POINTER + 1),
    ]);
    let Some(set) = TRADE_TEXT_POINTERS.iter().position(|p| *p == pointer) else {
        return Ok(());
    };
    let index = gb.r8(W_IN_GAME_TRADE_TEXT_POINTER_TABLE_INDEX);
    let Some(name) = TRADE_TEXTS.get(usize::from(index)) else {
        return Ok(());
    };
    let label = format!("_{name}{}Text", set + 1);
    crate::engine::text_asm::print_far(gb, &label).await.map(|_| ())
}

/// Bit wymiany `which` w `wCompletedInGameTradeFlags` (`FlagAction` z `FLAG_TEST`).
fn flag(gb: &Gb, which: u8) -> bool {
    let byte = gb.r8(W_COMPLETED_IN_GAME_TRADE_FLAGS.wrapping_add(u16::from(which >> 3)));
    byte & (1 << (which & 7)) != 0
}

/// `InGameTrade_GetMonName`: nazwa gatunku `species` do `dest` (11 bajtów z `wNameBuffer`).
fn in_game_trade_get_mon_name(gb: &mut Gb, species: u8, dest: u16) {
    gb.wram.pokedex_num = species; // wNamedObjectIndex
    get_mon_name(gb);
    let name = gb.wram.name_buffer;
    gb.copy_bytes_to(dest, name.get(..usize::from(NAME_LENGTH)).unwrap_or_default());
}

/// Wybór Pokémona i wymiana: `true` = wymiana zrobiona (`TRADETEXT_THANKS`), `false` = odmowa albo zły gatunek
/// (w asm carry, numer tekstu w `wInGameTradeTextPointerTableIndex`).
///
/// # Źródło asm
/// `engine/events/in_game_trades.asm` → `InGameTrade_DoTrade` (`NORMAL_PARTY_MENU`, `wUpdateSpritesEnabled = $FF`,
/// `DisplayPartyMenu`, `InGameTrade_RestoreScreen`, `ConnectCableText`, `LoadHpBarAndStatusTilePatterns`,
/// `InGameTrade_PrepareTradeData`, `InternalClockTradeAnim`, `RemovePokemon`, `AddPartyMon` z
/// `wMonDataLocation = $80` (bez imienia), `InGameTrade_CopyDataToReceivedMon`, `InGameTrade_CheckForTradeEvo`,
/// `RedrawMapView`).
///
/// # Errors
/// Soft reset w tekstach i menu.
async fn in_game_trade_do_trade(gb: &mut Gb) -> GameResult<bool> {
    gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, 0); // NORMAL_PARTY_MENU
    gb.wram.update_sprites_enabled = 0xFF;
    let chosen = display_party_menu(gb).await?;
    in_game_trade_restore_screen(gb).await;
    let failed = if !chosen {
        Some(TRADETEXT_NO_TRADE)
    } else if gb.wram.cur_party_species != gb.r8(W_IN_GAME_TRADE_GIVE_MON_SPECIES) {
        Some(TRADETEXT_WRONG_MON)
    } else {
        None
    };
    if let Some(text) = failed {
        gb.w8(W_IN_GAME_TRADE_TEXT_POINTER_TABLE_INDEX, text);
        return Ok(false);
    }
    let which_pokemon = gb.wram.which_pokemon;
    let level = gb.r8(W_PARTY_MON1_LEVEL.wrapping_add(u16::from(which_pokemon) * PARTYMON_STRUCT_LENGTH));
    gb.w8(W_CUR_ENEMY_LEVEL, level);
    let which = gb.r8(W_WHICH_TRADE);
    let at = W_COMPLETED_IN_GAME_TRADE_FLAGS.wrapping_add(u16::from(which >> 3));
    let flags = gb.r8(at) | 1 << (which & 7);
    gb.w8(at, flags);
    crate::engine::text_asm::print_far(gb, "_ConnectCableText").await?;
    crate::home::load_font::load_hp_bar_and_status_tile_patterns(gb).await;
    in_game_trade_prepare_trade_data(gb);
    Box::pin(crate::engine::movie::trade::internal_clock_trade_anim(gb)).await?;
    gb.w8(W_CUR_ENEMY_LEVEL, level);
    gb.wram.which_pokemon = which_pokemon;
    gb.wram.cur_party_species = gb.r8(W_IN_GAME_TRADE_RECEIVE_MON_SPECIES);
    gb.w8(W_MON_DATA_LOCATION, 0);
    gb.w8(W_REMOVE_MON_FROM_BOX, 0);
    crate::engine::pokemon::remove_mon::remove_pokemon(gb).await;
    gb.w8(W_MON_DATA_LOCATION, 0x80); // bez wpisywania imienia
    Box::pin(crate::engine::pokemon::add_mon::add_party_mon(gb)).await?;
    in_game_trade_copy_data_to_received_mon(gb);
    Box::pin(crate::engine::events::evolve_trade::in_game_trade_check_for_trade_evo(gb)).await?;
    clear_screen(gb).await;
    in_game_trade_restore_screen(gb).await;
    crate::engine::overworld::update_map::redraw_map_view(gb).await;
    gb.w8(W_IN_GAME_TRADE_TEXT_POINTER_TABLE_INDEX, TRADETEXT_THANKS);
    Ok(true)
}

/// Mapa z powrotem po menu drużyny albo animacji.
///
/// # Źródło asm
/// `engine/events/in_game_trades.asm` → `InGameTrade_RestoreScreen` (`GBPalWhiteOutWithDelay3`,
/// `RestoreScreenTilesAndReloadTilePatterns`, `ReloadTilesetTilePatterns`, `LoadScreenTilesFromBuffer2`, `Delay3`,
/// `LoadGBPal`, 10 klatek, `LoadWildData`).
async fn in_game_trade_restore_screen(gb: &mut Gb) {
    gb_pal_white_out_with_delay3(gb).await;
    crate::engine::menus::start_sub_menus::restore_screen_tiles_and_reload_tile_patterns(gb).await;
    crate::home::reload_tiles::reload_tileset_tile_patterns(gb);
    load_screen_tiles_from_buffer2(gb);
    delay3(gb).await;
    load_gb_pal(gb);
    delay_frames(gb, 10).await;
    crate::engine::overworld::wild_mons::load_wild_data(gb);
}

/// `InGameTrade_TrainerString`: „<TRAINER>” dopełnione `@` do `NAME_LENGTH`.
fn trainer_string(gb: &Gb) -> Vec<u8> {
    let mut name = gb.data.text.encode("<TRAINER>").unwrap_or_default();
    name.resize(usize::from(NAME_LENGTH), ch::TERMINATOR);
    name
}

/// Dane animacji: gatunki, OT i ID gracza, „TRAINER” jako OT i imię przeciwnika, losowe ID przeciwnika.
///
/// # Źródło asm
/// `engine/events/in_game_trades.asm` → `InGameTrade_PrepareTradeData` (`InGameTrade_CopyData`, `Random`,
/// `hRandomAdd`/`hRandomSub` do `wTradedEnemyMonOTID`).
fn in_game_trade_prepare_trade_data(gb: &mut Gb) {
    gb.w8(
        W_TRADED_PLAYER_MON_SPECIES,
        gb.r8(W_IN_GAME_TRADE_GIVE_MON_SPECIES),
    );
    gb.w8(
        W_TRADED_ENEMY_MON_SPECIES,
        gb.r8(W_IN_GAME_TRADE_RECEIVE_MON_SPECIES),
    );
    let which = u16::from(gb.wram.which_pokemon);
    let ot: Vec<u8> = (0..u16::from(NAME_LENGTH))
        .map(|i| gb.r8(W_PARTY_MON_OT + which * u16::from(NAME_LENGTH) + i))
        .collect();
    gb.copy_bytes_to(W_TRADED_PLAYER_MON_OT, &ot);
    let trainer = trainer_string(gb);
    gb.copy_bytes_to(W_TRADED_ENEMY_MON_OT, &trainer);
    gb.copy_bytes_to(W_LINK_ENEMY_TRAINER_NAME, &trainer);
    let id_at = W_PARTY_MON1_OTID + which * PARTYMON_STRUCT_LENGTH;
    let id = [gb.r8(id_at), gb.r8(id_at + 1)];
    gb.copy_bytes_to(W_TRADED_PLAYER_MON_OTID, &id);
    crate::home::random::random(gb, false);
    let random = [gb.hram.random_add, gb.hram.random_sub];
    gb.copy_bytes_to(W_TRADED_ENEMY_MON_OTID, &random);
}

/// Przezwisko, OT „TRAINER” i ID otrzymanego Pokémona (ostatni w drużynie).
///
/// # Źródło asm
/// `engine/events/in_game_trades.asm` → `InGameTrade_CopyDataToReceivedMon`, `InGameTrade_GetReceivedMonPointer`.
fn in_game_trade_copy_data_to_received_mon(gb: &mut Gb) {
    let last = u16::from(gb.wram.party_count.wrapping_sub(1));
    let nick: Vec<u8> = (0..u16::from(NAME_LENGTH))
        .map(|i| gb.r8(W_IN_GAME_TRADE_MON_NICK + i))
        .collect();
    gb.copy_bytes_to(W_PARTY_MON_NICKS + last * u16::from(NAME_LENGTH), &nick);
    let trainer = trainer_string(gb);
    gb.copy_bytes_to(W_PARTY_MON_OT + last * u16::from(NAME_LENGTH), &trainer);
    let id = [gb.r8(W_TRADED_ENEMY_MON_OTID), gb.r8(W_TRADED_ENEMY_MON_OTID + 1)];
    gb.copy_bytes_to(W_PARTY_MON1_OTID + last * PARTYMON_STRUCT_LENGTH, &id);
}

/// Tekst NPC wymiany (`text_asm`, `ld a, TRADE_FOR_X`, `ld [wWhichTrade], a`, `predef DoInGameTradeDialogue`);
/// `false`, gdy `label` nie jest takim tekstem.
///
/// # Źródło asm
/// `scripts/Route2TradeHouse.asm` → `Route2TradeHouseGameboyKidText` i pięć tekstów o tym samym kodzie
/// (`CeruleanTradeHouse`, `VermilionTradeHouse`, `UndergroundPathRoute5`, `Route11Gate2F`, `Route18Gate2F`).
///
/// # Errors
/// Soft reset w tekstach i menu.
pub async fn trade_npc_text(gb: &mut Gb, label: &str) -> GameResult<bool> {
    let Some(which) = gb
        .data
        .map_events
        .trade_npcs
        .iter()
        .find(|(name, _)| name == label)
        .map(|(_, which)| *which)
    else {
        return Ok(false);
    };
    gb.w8(W_WHICH_TRADE, which);
    Box::pin(do_in_game_trade_dialogue(gb)).await?;
    Ok(true)
}
