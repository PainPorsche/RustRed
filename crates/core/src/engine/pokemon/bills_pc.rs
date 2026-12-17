//! `engine/pokemon/bills_pc.asm`: menu komputera i PC Billa — pudełka z Pokémonami (ETAP R38).

use std::rc::Rc;

use crate::engine::menus::players_pc::using_generic_pc;
use crate::engine::menus::save::change_box;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::engine::pokemon::add_mon::{BOX_TO_PARTY, PARTY_TO_BOX, move_mon};
use crate::engine::pokemon::remove_mon::remove_pokemon;
use crate::engine::pokemon::status_screen::{status_screen, status_screen2};
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound, wait_for_sound_to_finish_oracle};
use crate::home::copy2::{
    copy_video_data, load_screen_tiles_from_buffer1_split, load_screen_tiles_from_buffer2_split,
    save_screen_tiles_to_buffer1_split, save_screen_tiles_to_buffer2,
};
use crate::home::list_menu::{PCPOKEMONLISTMENU, display_list_menu_id};
use crate::home::load_font::{load_hp_bar_and_status_tile_patterns, load_text_box_tile_patterns};
use crate::home::palettes::delay3;
use crate::home::pokemon::start_cry;
use crate::home::text::{Src, coord, place_string, poke, print_text, text_box_border_oracle};
use crate::home::update_sprites::update_sprites_split;
use crate::home::window::{handle_menu_input, place_unfilled_arrow_menu_cursor};
use crate::home::yes_no::yes_no_choice;
use crate::hw::{
    BIT_NO_MENU_BUTTON_SOUND, BIT_NO_TEXT_DELAY, EVENT_GOT_POKEDEX, EVENT_MET_BILL, PAD_A, PAD_B,
    PARTY_LENGTH, ch,
};
use crate::mem::{Gb, V_CHARS2};
use crate::ram::{
    W_BOX_COUNT, W_BOX_MON_NICKS, W_BOX_NUM_STRING, W_CURRENT_BOX_NUM, W_LIST_POINTER, W_LIST_SCROLL_OFFSET,
    W_MOVE_MON_TYPE, W_NAME_BUFFER, W_NAME_LIST_TYPE, W_NUM_HOF_TEAMS, W_PARENT_MENU_ITEM, W_PARTY_COUNT,
    W_PLAYER_MON_NUMBER, W_PLAYER_NAME, W_PRINT_ITEM_PRICES, W_REMOVE_MON_FROM_BOX,
};

/// `MONSTER_NAME` (`wNameListType`).
const MONSTER_NAME: u8 = 1;
/// `MONS_PER_BOX`.
pub(crate) const MONS_PER_BOX: u8 = 20;
/// `BOX_NUM_MASK`.
pub(crate) const BOX_NUM_MASK: u8 = 0x7F;
/// `BOX_DATA` (`wMonDataLocation`).
pub(crate) const BOX_DATA: u8 = 2;

/// Napis w znakach gry (zakończony `@` w `text`).
pub(crate) fn fixed(gb: &Gb, text: &str) -> Src {
    Src::Bytes(Rc::from(gb.data.text.encode(text).unwrap_or_default()), 0)
}

/// Rysuje menu komputera: SOMEONE's/BILL's PC, PC gracza, PROF.OAK's PC (po Pokédexie), PKMN LEAGUE (po Hall of
/// Fame) i LOG OFF; ustawia zmienne menu.
///
/// # Źródło asm
/// `engine/pokemon/bills_pc.asm` → `DisplayPCMainMenu` (`.leaguePCAvailable`, `.noOaksPC`, `.next`, `.metBill`,
/// `.next2`, `.noLeaguePC`, `.noOaksPC2`, `.next3`).
///
/// # Errors
/// Soft reset z `PlaceString`.
pub async fn display_pc_main_menu(gb: &mut Gb) -> GameResult {
    gb.hram.auto_bg_transfer_enabled = 0;
    save_screen_tiles_to_buffer2(gb);
    let league = gb.r8(W_NUM_HOF_TEAMS) != 0;
    let pokedex = gb.wram.event(EVENT_GOT_POKEDEX);
    let height = if league {
        10
    } else if pokedex {
        8
    } else {
        6
    };
    text_box_border_oracle(gb, coord(0, 0), height, 14).await;
    update_sprites_split(gb).await;
    gb.wram.max_menu_item = 3;
    let first = if gb.wram.event(EVENT_MET_BILL) {
        "BILL's PC@"
    } else {
        "SOMEONE's PC@"
    };
    let first = fixed(gb, first);
    place_string(gb, first, coord(2, 2)).await?;
    let placed = place_string(gb, Src::Ram(W_PLAYER_NAME), coord(2, 4)).await?;
    let players = fixed(gb, "'s PC@");
    place_string(gb, players, placed.bc).await?;
    let log_off_row = if pokedex {
        let oaks = fixed(gb, "PROF.OAK's PC@");
        place_string(gb, oaks, coord(2, 6)).await?;
        if league {
            gb.wram.max_menu_item = 4;
            let text = fixed(gb, "<PKMN>LEAGUE@");
            place_string(gb, text, coord(2, 8)).await?;
            10
        } else {
            8
        }
    } else {
        gb.wram.max_menu_item = 2;
        6
    };
    let log_off = fixed(gb, "LOG OFF@");
    place_string(gb, log_off, coord(2, log_off_row)).await?;
    gb.wram.menu_watched_keys = PAD_A | PAD_B;
    gb.wram.top_menu_item_y = 2;
    gb.wram.top_menu_item_x = 1;
    gb.wram.current_menu_item = 0;
    gb.wram.last_menu_item = 0;
    gb.hram.auto_bg_transfer_enabled = 1;
    Ok(())
}

/// PC Billa: WITHDRAW, DEPOSIT, RELEASE, CHANGE BOX i SEE YA!, z numerem bieżącego pudełka.
///
/// # Źródło asm
/// `engine/pokemon/bills_pc.asm` → `BillsPC_`, `BillsPCMenu` (`.singleDigitBoxNum`, `.next`), `ExitBillsPC`
/// (`.next`), `BillsPCChangeBox`, `BillsPCMenuText`, `BoxNoPCText`.
///
/// # Uproszczenia
/// Dźwięki tylko jako czas. Wejście bez menu komputera (`BIT_USING_GENERIC_PC` = 0, `script_bills_pc`) działa, ale
/// w Pokémon Red żaden obiekt go nie używa (`UnusedOpenBillsPC`).
///
/// # Errors
/// Soft reset w menu i tekstach.
pub async fn bills_pc_(gb: &mut Gb) -> GameResult {
    gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
    gb.w8(W_PARENT_MENU_ITEM, 0);
    gb.w8(W_NAME_LIST_TYPE, MONSTER_NAME);
    load_hp_bar_and_status_tile_patterns(gb).await;
    let saved_scroll = gb.r8(W_LIST_SCROLL_OFFSET);
    if !using_generic_pc(gb) {
        play_sound(gb, Sfx::TurnOnPc);
        print(gb, "_SwitchOnText").await?;
    }
    loop {
        if bills_pc_menu(gb).await? & PAD_B != 0 {
            break;
        }
        place_unfilled_arrow_menu_cursor(gb);
        let item = gb.wram.current_menu_item;
        gb.w8(W_PARENT_MENU_ITEM, item);
        match item {
            0 => bills_pc_withdraw(gb).await?,
            1 => bills_pc_deposit(gb).await?,
            2 => bills_pc_release(gb).await?,
            3 => change_box(gb).await?,
            _ => break,
        }
    }
    // ExitBillsPC
    if !using_generic_pc(gb) {
        load_text_box_tile_patterns(gb).await;
        play_sound(gb, Sfx::TurnOffPc);
        wait_for_sound_to_finish_oracle(gb).await;
    }
    gb.wram.misc_flags &= !(1 << BIT_NO_MENU_BUTTON_SOUND);
    load_screen_tiles_from_buffer2_split(gb, true).await;
    gb.w8(W_LIST_SCROLL_OFFSET, saved_scroll);
    gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
    Ok(())
}

/// `BillsPCMenu`: rysuje menu i czeka na wybór; zwraca przyciski (`hJoy5`).
async fn bills_pc_menu(gb: &mut Gb) -> GameResult<u8> {
    gb.wram.current_menu_item = gb.r8(W_PARENT_MENU_ITEM);
    let pokeball = gb.data.pokemon.pokeball_tile.clone();
    copy_video_data(gb, V_CHARS2 + 0x78, &pokeball).await;
    load_screen_tiles_from_buffer2_split(gb, false).await;
    text_box_border_oracle(gb, coord(0, 0), 10, 12).await;
    let entries = "WITHDRAW <PKMN><NEXT>DEPOSIT <PKMN><NEXT>RELEASE <PKMN><NEXT>CHANGE BOX<NEXT>SEE YA!@";
    let entries = fixed(gb, entries);
    place_string(gb, entries, coord(2, 2)).await?;
    gb.wram.top_menu_item_y = 2;
    gb.wram.top_menu_item_x = 1;
    gb.wram.max_menu_item = 4;
    gb.wram.menu_watched_keys = PAD_A | PAD_B;
    gb.wram.last_menu_item = 0;
    gb.wram.party_and_bills_pc_saved_menu_item[0] = 0;
    gb.w8(W_LIST_SCROLL_OFFSET, 0);
    gb.wram.menu_watch_moving_out_of_bounds = 0;
    gb.w8(W_PLAYER_MON_NUMBER, 0);
    print(gb, "_WhatText").await?;
    text_box_border_oracle(gb, coord(9, 14), 2, 9).await;
    let digits = box_number(gb);
    place_box_number(gb, digits, coord(18, 16));
    let text = fixed(gb, "BOX No.@");
    place_string(gb, text, coord(10, 16)).await?;
    gb.hram.auto_bg_transfer_enabled = 1;
    delay3(gb).await;
    handle_menu_input(gb).await
}

/// Numer bieżącego pudełka (od 1) jako znaki: dziesiątki (`None` dla 1–9) i jedności.
///
/// # Źródło asm
/// `engine/pokemon/bills_pc.asm` → `BillsPCMenu.singleDigitBoxNum` (`BOX_NUM_MASK`, `cp 9`, `sub 9`).
pub(crate) fn box_number(gb: &Gb) -> (Option<u8>, u8) {
    let number = gb.r8(W_CURRENT_BOX_NUM) & BOX_NUM_MASK;
    if number < 9 {
        (None, (ch::DIGIT_0 + 1).wrapping_add(number))
    } else {
        (Some(ch::DIGIT_0 + 1), ch::DIGIT_0.wrapping_add(number - 9))
    }
}

/// Wpisuje numer pudełka z jednościami w `hl` (dziesiątki kafelek w lewo).
pub(crate) fn place_box_number(gb: &mut Gb, (tens, ones): (Option<u8>, u8), hl: u16) {
    if let Some(tens) = tens {
        poke(gb, hl.wrapping_sub(1), tens);
    }
    poke(gb, hl, ones);
}

/// DEPOSIT: Pokémon z drużyny na koniec bieżącego pudełka (nie ostatni i nie do pełnego pudełka).
///
/// # Źródło asm
/// `engine/pokemon/bills_pc.asm` → `BillsPCDeposit` (`.partyLargeEnough`, `.boxNotFull`, `.singleDigitBoxNum`).
///
/// # Errors
/// Soft reset w menu i tekstach.
async fn bills_pc_deposit(gb: &mut Gb) -> GameResult {
    if gb.r8(W_PARTY_COUNT) == 1 {
        return print(gb, "_CantDepositLastMonText").await;
    }
    if gb.r8(W_BOX_COUNT) == MONS_PER_BOX {
        return print(gb, "_BoxFullText").await;
    }
    if !display_mon_list_menu(gb, W_PARTY_COUNT).await? || !display_deposit_withdraw_menu(gb).await? {
        return Ok(());
    }
    start_cry(gb, gb.wram.cur_party_species).await;
    gb.w8(W_MOVE_MON_TYPE, PARTY_TO_BOX);
    move_mon(gb).await;
    gb.w8(W_REMOVE_MON_FROM_BOX, 0);
    remove_pokemon(gb).await;
    wait_for_sound_to_finish_oracle(gb).await;
    let (tens, ones) = box_number(gb);
    let mut digits: Vec<u8> = tens.into_iter().collect();
    digits.extend([ones, ch::TERMINATOR]);
    gb.copy_bytes_to(W_BOX_NUM_STRING, &digits);
    print(gb, "_MonWasStoredText").await
}

/// WITHDRAW: Pokémon z bieżącego pudełka na koniec drużyny, ze statystykami liczonymi od nowa.
///
/// # Źródło asm
/// `engine/pokemon/bills_pc.asm` → `BillsPCWithdraw` (`.boxNotEmpty`, `.partyNotFull`).
///
/// # Errors
/// Soft reset w menu i tekstach.
async fn bills_pc_withdraw(gb: &mut Gb) -> GameResult {
    if gb.r8(W_BOX_COUNT) == 0 {
        return print(gb, "_NoMonText").await;
    }
    if gb.r8(W_PARTY_COUNT) == PARTY_LENGTH {
        return print(gb, "_CantTakeMonText").await;
    }
    if !display_mon_list_menu(gb, W_BOX_COUNT).await? || !display_deposit_withdraw_menu(gb).await? {
        return Ok(());
    }
    let nick = W_BOX_MON_NICKS + u16::from(gb.wram.which_pokemon) * 11;
    gb.copy_mem(nick, W_NAME_BUFFER, 11);
    start_cry(gb, gb.wram.cur_party_species).await;
    gb.w8(W_MOVE_MON_TYPE, BOX_TO_PARTY);
    move_mon(gb).await;
    gb.w8(W_REMOVE_MON_FROM_BOX, 1);
    remove_pokemon(gb).await;
    wait_for_sound_to_finish_oracle(gb).await;
    print(gb, "_MonIsTakenOutText").await
}

/// RELEASE: wypuszcza Pokémona z bieżącego pudełka po pytaniu YES/NO (NO wraca do listy).
///
/// # Źródło asm
/// `engine/pokemon/bills_pc.asm` → `BillsPCRelease` (`.loop`).
///
/// # Errors
/// Soft reset w menu i tekstach.
async fn bills_pc_release(gb: &mut Gb) -> GameResult {
    if gb.r8(W_BOX_COUNT) == 0 {
        return print(gb, "_NoMonText").await;
    }
    loop {
        if !display_mon_list_menu(gb, W_BOX_COUNT).await? {
            return Ok(());
        }
        print(gb, "_OnceReleasedText").await?;
        yes_no_choice(gb).await?;
        if gb.wram.current_menu_item == 0 {
            break;
        }
    }
    gb.w8(W_REMOVE_MON_FROM_BOX, 1);
    remove_pokemon(gb).await;
    wait_for_sound_to_finish_oracle(gb).await;
    start_cry(gb, gb.wram.cur_party_species).await; // PlayCry: krzyk i czekanie na jego koniec
    wait_for_sound_to_finish_oracle(gb).await;
    print(gb, "_MonWasReleasedText").await
}

/// Lista Pokémonów spod `list` (`wPartyCount` albo `wBoxCount`) z zapamiętaną pozycją kursora; `true` = wybrany.
///
/// # Źródło asm
/// `engine/pokemon/bills_pc.asm` → `DisplayMonListMenu`.
///
/// # Errors
/// Soft reset w menu.
async fn display_mon_list_menu(gb: &mut Gb, list: u16) -> GameResult<bool> {
    let [lo, hi] = list.to_le_bytes();
    gb.w8(W_LIST_POINTER, lo);
    gb.w8(W_LIST_POINTER + 1, hi);
    gb.w8(W_PRINT_ITEM_PRICES, 0);
    gb.wram.list_menu_id = PCPOKEMONLISTMENU;
    gb.w8(W_NAME_LIST_TYPE, MONSTER_NAME);
    gb.wram.current_menu_item = gb.wram.party_and_bills_pc_saved_menu_item[0];
    let chosen = display_list_menu_id(gb).await?;
    gb.wram.party_and_bills_pc_saved_menu_item[0] = gb.wram.current_menu_item;
    Ok(chosen)
}

/// Podmenu DEPOSIT albo WITHDRAW (wg `wParentMenuItem`), STATS i CANCEL; `true` = odłóż albo weź. STATS pokazuje
/// ekran statusu i wraca do podmenu.
///
/// # Źródło asm
/// `engine/pokemon/bills_pc.asm` → `DisplayDepositWithdrawMenu` (`.loop`, `.choseDepositWithdraw`, `.viewStats`,
/// `.next2`), `DepositPCText`, `WithdrawPCText`, `StatsCancelPCText`.
///
/// # Uproszczenia
/// Paleta Super Game Boya (`RunDefaultPaletteCommand`) pominięta.
///
/// # Errors
/// Soft reset w menu i na ekranie statusu.
async fn display_deposit_withdraw_menu(gb: &mut Gb) -> GameResult<bool> {
    text_box_border_oracle(gb, coord(9, 10), 6, 9).await;
    let deposit = gb.r8(W_PARENT_MENU_ITEM) != 0;
    let first = fixed(gb, if deposit { "DEPOSIT@" } else { "WITHDRAW@" });
    place_string(gb, first, coord(11, 12)).await?;
    let rest = fixed(gb, "STATS<NEXT>CANCEL@");
    place_string(gb, rest, coord(11, 14)).await?;
    gb.wram.top_menu_item_y = 12;
    gb.wram.top_menu_item_x = 10;
    gb.wram.current_menu_item = 0;
    gb.wram.max_menu_item = 2;
    gb.wram.menu_watched_keys = PAD_A | PAD_B;
    gb.wram.last_menu_item = 0;
    gb.w8(W_LIST_SCROLL_OFFSET, 0);
    gb.wram.menu_watch_moving_out_of_bounds = 0;
    gb.w8(W_PLAYER_MON_NUMBER, 0);
    gb.wram.party_and_bills_pc_saved_menu_item[0] = 0;
    loop {
        if handle_menu_input(gb).await? & PAD_B != 0 {
            return Ok(false);
        }
        match gb.wram.current_menu_item {
            0 => return Ok(true),
            1 => {}
            _ => return Ok(false),
        }
        // .viewStats
        save_screen_tiles_to_buffer1_split(gb).await;
        gb.wram.mon_data_location = if deposit { 0 } else { BOX_DATA };
        status_screen(gb).await?;
        status_screen2(gb).await?;
        load_screen_tiles_from_buffer1_split(gb).await;
        crate::home::reload_tiles::reload_tileset_tile_patterns(gb);
        crate::home::fade::load_gb_pal(gb);
    }
}

/// Tekst `text_far` + `text_end` w ramce dialogu.
async fn print(gb: &mut Gb, label: &str) -> GameResult {
    let src = far_text(gb, &[label]);
    print_text(gb, src).await
}
