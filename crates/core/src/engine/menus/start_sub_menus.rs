//! `engine/menus/start_sub_menus.asm`: pozycje menu START (ETAP R5: `POKéMON` przy pustej drużynie, OPTION; ETAP R22:
//! menu drużyny, ekran statusu, zamiana kolejności; ETAP R23: torba — USE i TOSS, Softboiled; ETAP R40: karta
//! trenera).

use crate::engine::menus::main_menu::display_option_menu;
use crate::exec::GameResult;
use crate::home::copy2::{clear_screen, load_screen_tiles_from_buffer2};
use crate::home::load_font::load_text_box_tile_patterns;
use std::rc::Rc;

use crate::home::print_num::{LEADING_ZEROES, LEFT_ALIGN, print_number};
use crate::home::text::{Src, coord, place_string};
use crate::home::update_sprites::update_sprites;
use crate::mem::Gb;

/// Jak menu START kończy się po pozycji podmenu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartSubMenuExit {
    /// `RedisplayStartMenu` — menu START od nowa.
    Redisplay,
    /// `CloseStartMenu` (przedmiot z `UsableItems_CloseMenu`).
    CloseStartMenu,
    /// Menu już zamknięte przez `CloseTextDisplay` (ruch pola z menu drużyny, ETAP R41).
    Closed,
}

/// Pozycja menu START po wybraniu i sposób wyjścia z niej ([`StartSubMenuExit`]).
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `StartMenu_Pokemon` (`wPartyCount = 0` → `RedisplayStartMenu`),
/// `StartMenu_Option` (`hAutoBGTransferEnabled = 0`, `ClearScreen`, `UpdateSprites`, `DisplayOptionMenu`,
/// `LoadScreenTilesFromBuffer2`, `LoadTextBoxTilePatterns`, `UpdateSprites`); `POKéMON` — [`start_menu_pokemon`],
/// ITEM — [`start_menu_item`]; `StartMenu_Pokedex` (`ShowPokedexMenu`, `LoadScreenTilesFromBuffer2`, `Delay3`,
/// `LoadGBPal`, `UpdateSprites`; ETAP R27).
///
/// # Uproszczenia
/// Karta trenera — [`start_menu_trainer_info`] (ETAP R40). SAVE — [`start_menu_save_reset`] (wołane wprost z menu
/// START).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn start_sub_menu(gb: &mut Gb, item: u8) -> GameResult<StartSubMenuExit> {
    match item {
        0 => {
            // StartMenu_Pokedex (ETAP R27).
            crate::engine::menus::pokedex::show_pokedex_menu(gb).await?;
            load_screen_tiles_from_buffer2(gb);
            crate::home::palettes::delay3(gb).await;
            crate::home::fade::load_gb_pal(gb);
            update_sprites(gb);
        }
        1 => {
            if start_menu_pokemon(gb).await? {
                return Ok(StartSubMenuExit::Closed);
            }
        }
        2 => {
            return Ok(if start_menu_item(gb).await? {
                StartSubMenuExit::CloseStartMenu
            } else {
                StartSubMenuExit::Redisplay
            });
        }
        5 => {
            gb.hram.auto_bg_transfer_enabled = 0;
            clear_screen(gb).await;
            update_sprites(gb);
            display_option_menu(gb, crate::engine::menus::main_menu::OPTION_LAG_FROM_START_MENU).await?;
            load_screen_tiles_from_buffer2(gb);
            load_text_box_tile_patterns(gb).await;
            update_sprites(gb);
        }
        _ => start_menu_trainer_info(gb).await?,
    }
    Ok(StartSubMenuExit::Redisplay)
}

/// Karta trenera z menu START: zdjęcie gracza, imię, pieniądze, czas gry i odznaki; A albo B wraca do menu.
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `StartMenu_TrainerInfo` (`GBPalWhiteOut`, `ClearScreen`, `UpdateSprites`,
/// `hTileAnimations` = 0, `DrawTrainerInfo`, `predef DrawBadges`, `GBPalNormal`, `WaitForTextScrollButtonPress`,
/// `GBPalWhiteOut`, `LoadFontTilePatterns`, `LoadScreenTilesFromBuffer2`, `ReloadMapData`, `LoadGBPal`,
/// `jp RedisplayStartMenu`).
///
/// # Zgodność ze sprzętem
/// `WaitForTextScrollButtonPress` miga ▼ w (18, 16) — na karcie to prawa krawędź ramki odznak, więc co kilkanaście
/// klatek pojawia się tam strzałka (jak na Game Boyu).
///
/// # Uproszczenia
/// Palety Super Game Boya (`SET_PAL_TRAINER_CARD`, `RunDefaultPaletteCommand`) pominięte.
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn start_menu_trainer_info(gb: &mut Gb) -> GameResult {
    crate::home::palettes::gb_pal_white_out(gb);
    clear_screen(gb).await;
    update_sprites(gb);
    let tile_animations = gb.hram.tile_animations;
    gb.hram.tile_animations = 0;
    draw_trainer_info(gb).await?;
    crate::engine::menus::draw_badges::draw_badges(gb);
    crate::home::palettes::gb_pal_normal(gb);
    crate::home::text::wait_for_text_scroll_button_press(gb).await?;
    crate::home::palettes::gb_pal_white_out(gb);
    crate::home::load_font::load_font_tile_patterns(gb).await;
    load_screen_tiles_from_buffer2(gb);
    crate::home::reload_tiles::reload_map_data(gb);
    crate::home::fade::load_gb_pal(gb);
    gb.hram.tile_animations = tile_animations;
    Ok(())
}

/// Kafelek spacji (`' '`).
const SPACE: u8 = 0x7F;
/// Kafelek tła karty (`vChars1` $57).
const TRAINER_CARD_BACKGROUND: u8 = 0xD7;
/// Kafelek dwukropka (`vChars1` $56).
const COLON: u8 = 0xD6;
/// Kafelek kółka (`vChars2` $76, `CircleTile`).
const CIRCLE: u8 = 0x76;
/// `<NEXT>`: następna linia `PlaceString`.
const NEXT: u8 = 0x4E;
/// `MONEY_SIGN` (`PrintBCDNumber`).
const MONEY_SIGN: u8 = 0x20;
/// `LEADING_ZEROES` w `PrintBCDNumber` (bit 7 — w asm „pomijaj zera wiodące”).
const BCD_LEADING_ZEROES: u8 = 0x80;
/// `LEFT_ALIGN` w `PrintBCDNumber`.
const BCD_LEFT_ALIGN: u8 = 0x40;

/// Napis z `charmap` (fragmenty) z `<NEXT>` między nimi i `@` na końcu.
fn card_text(gb: &Gb, parts: &[&str]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            bytes.push(NEXT);
        }
        bytes.extend(gb.data.text.encode(part).unwrap_or_default());
    }
    bytes.push(crate::hw::ch::TERMINATOR);
    bytes
}

/// Zdjęcie gracza w prawym górnym rogu, grafika karty (ramki, imiona i twarze liderów, numery odznak, dwukropek,
/// tło), dwie ramki, „BADGES”, imię, pieniądze i czas gry.
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `DrawTrainerInfo` (`predef DisplayPicCenteredOrUpperRight` z `RedPicFront`,
/// `DisableLCD`, `TrainerInfo_DrawVerticalLine`, `CopyData` `vChars2` $07 → $00 ($1C kafelków),
/// `TrainerInfo_FarCopyData`, `FarCopyData2`, `EnableLCD`, `TrainerInfo_DrawTextBox`, `TrainerInfo_BadgesText`,
/// `TrainerInfo_NameMoneyTimeText`, `PlaceString`, `PrintBCDNumber`, `PrintNumber`).
///
/// # Zgodność ze sprzętem
/// Zdjęcie 7 × 7 od (15, 1) wychodzi za prawą krawędź i zawija się do kolumn 0–1 kolejnego wiersza — stąd
/// czyszczenie tych kolumn spacjami; kopia kafelków o 7 w lewo przesuwa obrazek o kolumnę. `BlankLeaderNames` jest
/// kopiowane razem z kółkiem leżącym za nim w ROM-ie ($17 kafelków).
///
/// # Errors
/// Soft reset z `Joypad` w `PrintLetterDelay` cyfr pieniędzy.
async fn draw_trainer_info(gb: &mut Gb) -> GameResult {
    use crate::mem::{V_CHARS1, V_CHARS2};
    if let Some(pic) = gb.data.oak_speech.pic("RedPicFront").cloned() {
        crate::home::pics::load_trainer_card_pic(gb, &pic, V_CHARS2).await;
        gb.hram.start_tile_id = 0;
        crate::engine::battle::core::copy_uncompressed_pic_to_hl(gb, coord(15, 1), 0);
    }
    crate::home::lcd::disable_lcd(gb);
    trainer_info_draw_vertical_line(gb, coord(0, 2), SPACE);
    trainer_info_draw_vertical_line(gb, coord(1, 2), SPACE);
    for i in 0..0x1C_usize {
        let from = usize::from(V_CHARS2) + 7 + i;
        if let Some(tile) = gb.vram.tiles.get(from).copied() {
            gb.vram
                .write_tiles(V_CHARS2 + u16::try_from(i).unwrap_or(0), &[tile]);
        }
    }
    let card = gb.data.trainer_card.clone();
    gb.vram
        .write_tiles(V_CHARS2 + 0x77, card.text_box.get(..8).unwrap_or(&[]));
    gb.vram.write_tiles(V_CHARS2 + 0x60, &card.leader_names);
    gb.vram.write_tiles(V_CHARS1 + 0x58, &card.badge_numbers);
    gb.vram.write_tiles(V_CHARS2 + 0x20, &card.faces_and_badges);
    if let Some(colon) = gb.data.text.text_box_tiles.get(13).copied() {
        gb.vram.write_tiles(V_CHARS1 + 0x56, &[colon]);
    }
    gb.vram
        .write_tiles(V_CHARS1 + 0x57, card.text_box.get(8..9).unwrap_or(&[]));
    crate::home::lcd::enable_lcd(gb);
    trainer_info_draw_text_box(gb, coord(0, 0), 18, 1);
    trainer_info_draw_text_box(gb, coord(1, 10), 16, 3);
    trainer_info_draw_vertical_line(gb, coord(0, 10), TRAINER_CARD_BACKGROUND);
    trainer_info_draw_vertical_line(gb, coord(19, 10), TRAINER_CARD_BACKGROUND);
    let mut badges = vec![CIRCLE];
    badges.extend(gb.data.text.encode("BADGES").unwrap_or_default());
    badges.extend([CIRCLE, crate::hw::ch::TERMINATOR]);
    place_string(gb, Src::Bytes(Rc::from(badges), 0), coord(6, 9)).await?;
    let labels = card_text(gb, &["NAME/", "MONEY/", "TIME/"]);
    place_string(gb, Src::Bytes(Rc::from(labels), 0), coord(2, 2)).await?;
    place_string(gb, Src::Ram(crate::ram::W_PLAYER_NAME), coord(7, 2)).await?;
    crate::home::print_bcd::print_bcd_number(
        gb,
        crate::ram::W_PLAYER_MONEY,
        coord(8, 4),
        3 | BCD_LEADING_ZEROES | BCD_LEFT_ALIGN | MONEY_SIGN,
    )
    .await?;
    let hours = u32::from(gb.wram.play_time_hours);
    let hl = print_number(gb, coord(9, 6), hours, 3, LEFT_ALIGN);
    gb.w8(hl, COLON);
    let minutes = u32::from(gb.wram.play_time_minutes);
    print_number(gb, hl.wrapping_add(1), minutes, 2, LEADING_ZEROES);
    Ok(())
}

/// Ramka karty o wysokości 6 od `hl`: szerokość `width` + 2 kafelki; `next_row` = odległość od końca wiersza ramki
/// do początku następnego (zapisane w `wTrainerInfoTextBox…`).
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `DrawTrainerInfo` (`wTrainerInfoTextBoxWidthPlus1`,
/// `wTrainerInfoTextBoxWidth`, `wTrainerInfoTextBoxNextRowOffset`), `TrainerInfo_DrawTextBox`,
/// `TrainerInfo_DrawHorizontalEdge`, `TrainerInfo_NextTextBoxRow`.
///
/// # Zgodność ze sprzętem
/// Odległość 0 w `TrainerInfo_NextTextBoxRow` to 256 kafelków (pętla `dec a` do zera).
fn trainer_info_draw_text_box(gb: &mut Gb, hl: u16, width: u8, next_row: u8) {
    use crate::ram::{
        W_TRAINER_INFO_TEXT_BOX_NEXT_ROW_OFFSET, W_TRAINER_INFO_TEXT_BOX_WIDTH,
        W_TRAINER_INFO_TEXT_BOX_WIDTH_PLUS1,
    };
    gb.w8(W_TRAINER_INFO_TEXT_BOX_WIDTH_PLUS1, width.wrapping_add(1));
    gb.w8(W_TRAINER_INFO_TEXT_BOX_WIDTH, width);
    gb.w8(W_TRAINER_INFO_TEXT_BOX_NEXT_ROW_OFFSET, next_row);
    let next = |gb: &Gb, hl: u16| {
        let offset = gb.r8(W_TRAINER_INFO_TEXT_BOX_NEXT_ROW_OFFSET).wrapping_sub(1);
        hl.wrapping_add(u16::from(offset)).wrapping_add(1)
    };
    let mut hl = trainer_info_draw_horizontal_edge(gb, hl, 0x79, 0x7A, 0x7B);
    hl = next(gb, hl);
    let plus1 = u16::from(gb.r8(W_TRAINER_INFO_TEXT_BOX_WIDTH_PLUS1));
    for _ in 0..6 {
        gb.w8(hl, 0x7C);
        hl = hl.wrapping_add(plus1);
        gb.w8(hl, 0x78);
        hl = next(gb, hl);
    }
    trainer_info_draw_horizontal_edge(gb, hl, 0x7D, 0x77, 0x7E);
}

/// Krawędź pozioma ramki karty: róg `corner`, `wTrainerInfoTextBoxWidth` kafelków `edge`, róg `end`; zwraca adres
/// drugiego rogu.
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `TrainerInfo_DrawHorizontalEdge`.
///
/// # Zgodność ze sprzętem
/// Szerokość 0 to 256 kafelków (pętla `dec c` do zera).
fn trainer_info_draw_horizontal_edge(gb: &mut Gb, hl: u16, corner: u8, edge: u8, end: u8) -> u16 {
    gb.w8(hl, corner);
    let mut hl = hl.wrapping_add(1);
    let width = gb.r8(crate::ram::W_TRAINER_INFO_TEXT_BOX_WIDTH).wrapping_sub(1);
    for _ in 0..=width {
        gb.w8(hl, edge);
        hl = hl.wrapping_add(1);
    }
    gb.w8(hl, end);
    hl
}

/// Pionowa linia 8 kafelków `tile` od `hl` w dół.
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `TrainerInfo_DrawVerticalLine`.
fn trainer_info_draw_vertical_line(gb: &mut Gb, hl: u16, tile: u8) {
    for row in 0..8 {
        gb.w8(hl.wrapping_add(row * 20), tile);
    }
}

/// SAVE z menu START: menu zapisu, przywrócenie ekranu i zamknięcie okna po puszczeniu A.
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `StartMenu_SaveReset` (`predef SaveMenu`, `LoadScreenTilesFromBuffer2`,
/// `jp HoldTextDisplayOpen`).
///
/// # Uproszczenia
/// Kabel link nie jest modelowany (`BIT_LINK_CONNECTED` → `jp Init` nie występuje).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn start_menu_save_reset(gb: &mut Gb) -> GameResult {
    crate::engine::menus::save::save_menu(gb).await?;
    load_screen_tiles_from_buffer2(gb);
    crate::home::text_script::hold_text_display_open(gb).await
}

/// `BICYCLE` (`wCurItem`).
const BICYCLE: u8 = 0x06;
/// `POTION` (Softboiled działa jak mikstura).
const POTION: u8 = 0x14;
/// `USE_TOSS_MENU_TEMPLATE` (`wTextBoxID`).
const USE_TOSS_MENU_TEMPLATE: u8 = 0x06;
/// `LINK_STATE_IN_CABLE_CLUB` (`wLinkState`).
const LINK_STATE_IN_CABLE_CLUB: u8 = 0x01;
/// `BIT_ALWAYS_ON_BIKE` w `wStatusFlags6`.
const BIT_ALWAYS_ON_BIKE: u8 = 5;
/// `UsableItems_CloseMenu`: przedmioty zamykające menu START po udanym użyciu (Escape Rope, Itemfinder, Poké Flute,
/// wędki).
const USABLE_ITEMS_CLOSE_MENU: [u8; 6] = [0x1D, 0x47, 0x49, 0x4C, 0x4D, 0x4E];
/// `UsableItems_PartyMenu`: przedmioty, których użycie pokazuje menu drużyny.
const USABLE_ITEMS_PARTY_MENU: [u8; 35] = [
    0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25,
    0x26, 0x27, 0x28, 0x2F, 0x34, 0x35, 0x36, 0x3C, 0x3D, 0x3E, 0x41, 0x42, 0x43, 0x44, 0x4F, 0x50, 0x51,
    0x52,
];

/// ITEM z menu START: lista torby, podmenu USE / TOSS, użycie przedmiotu (z menu drużyny albo bez) i wyrzucenie;
/// `true` = zamknij menu START (udane użycie przedmiotu z `UsableItems_CloseMenu`).
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `StartMenu_Item` (`.notInCableClubRoom`, `.exitMenu`, `.choseItem`,
/// `.useOrTossItem`, `.notBicycle`, `.useItem_closeMenu`, `.useItem_partyMenu`, `.partyMenuNotDisplayed`,
/// `.tossItem`, `.skipAskingQuantity`, `.tossZeroItems`), `ItemMenuLoop`, `CannotUseItemsHereText`,
/// `CannotGetOffHereText`; `data/items/use_party.asm`, `data/items/use_overworld.asm`; `home/item.asm` → `TossItem`;
/// `home/tilemap.asm` → `LoadScreenTilesFromBuffer2DisableBGTransfer`.
///
/// # Zgodność ze sprzętem
/// Lista torby przez [`crate::home::list_menu::display_list_menu_id`] (jak w walce); pozycja kursora zapamiętana
/// w `wBagSavedMenuItem`. Wyjście z menu drużyny po użyciu przedmiotu zaczyna torbę od nowa bez
/// `ItemMenuLoop` (ekran przywraca `RestoreScreenTilesAndReloadTilePatterns`).
///
/// # Uproszczenia
/// Paleta Super Game Boya (`RunDefaultPaletteCommand`) pominięta.
///
/// # Errors
/// Soft reset w menu i tekstach.
pub async fn start_menu_item(gb: &mut Gb) -> GameResult<bool> {
    use crate::ram::{
        W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, W_BAG_SAVED_MENU_ITEM, W_CUR_ITEM, W_LIST_POINTER,
        W_MENU_ITEM_TO_SWAP, W_NAMED_OBJECT_INDEX, W_NUM_BAG_ITEMS, W_PRINT_ITEM_PRICES, W_PSEUDO_ITEM_ID,
    };
    let mut item_menu_loop = false;
    loop {
        if item_menu_loop {
            // ItemMenuLoop: `LoadScreenTilesFromBuffer2DisableBGTransfer`.
            gb.hram.auto_bg_transfer_enabled = 0;
            load_screen_tiles_from_buffer2_no_transfer(gb);
        }
        item_menu_loop = true;
        if gb.wram.link_state == LINK_STATE_IN_CABLE_CLUB {
            print_far(gb, "_CannotUseItemsHereText").await?;
            exit_item_menu(gb).await;
            return Ok(false);
        }
        let [lo, hi] = W_NUM_BAG_ITEMS.to_le_bytes();
        gb.w8(W_LIST_POINTER, lo);
        gb.w8(W_LIST_POINTER + 1, hi);
        gb.w8(W_PRINT_ITEM_PRICES, 0);
        gb.wram.list_menu_id = crate::home::list_menu::ITEMLISTMENU;
        gb.wram.current_menu_item = gb.r8(W_BAG_SAVED_MENU_ITEM);
        let chosen = crate::home::list_menu::display_list_menu_id(gb).await?;
        gb.w8(W_BAG_SAVED_MENU_ITEM, gb.wram.current_menu_item);
        if !chosen {
            exit_item_menu(gb).await;
            return Ok(false);
        }
        // .choseItem
        for row in [4_u8, 6, 8, 10] {
            crate::home::text::poke(gb, coord(5, row), crate::hw::ch::SPACE);
        }
        crate::home::window::place_unfilled_arrow_menu_cursor(gb);
        gb.w8(W_MENU_ITEM_TO_SWAP, 0);
        let item = gb.r8(W_CUR_ITEM);
        if item != BICYCLE {
            gb.wram.text_box_id = USE_TOSS_MENU_TEMPLATE;
            crate::engine::menus::text_box::display_text_box_id(gb).await?;
            gb.wram.top_menu_item_y = 11;
            gb.wram.top_menu_item_x = 14;
            gb.wram.current_menu_item = 0;
            gb.wram.max_menu_item = 1;
            gb.wram.menu_watched_keys = crate::hw::PAD_A | crate::hw::PAD_B;
            gb.wram.last_menu_item = 0;
            let keys = crate::home::window::handle_menu_input(gb).await?;
            crate::home::window::place_unfilled_arrow_menu_cursor(gb);
            if keys & crate::hw::PAD_B != 0 {
                continue;
            }
        }
        // .useOrTossItem
        gb.w8(W_NAMED_OBJECT_INDEX, item);
        crate::home::names::get_item_name(gb);
        crate::engine::battle::core::turn::copy_to_string_buffer_vblank(gb).await;
        if item == BICYCLE {
            if gb.wram.status_flags6 & (1 << BIT_ALWAYS_ON_BIKE) != 0 {
                print_far(gb, "_CannotGetOffHereText").await?;
                continue;
            }
            gb.w8(W_PSEUDO_ITEM_ID, 0);
            crate::engine::items::item_effects::use_item_(gb).await?;
            if gb.r8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN) == 0 {
                continue;
            }
            return Ok(true);
        }
        if gb.wram.current_menu_item != 0 {
            // .tossItem
            crate::home::item::is_key_item(gb);
            let key = gb.r8(crate::ram::W_IS_KEY_ITEM) != 0;
            let hm = crate::home::item::is_item_hm(gb.r8(W_CUR_ITEM));
            if !key && !hm && !crate::home::list_menu::display_choose_quantity_menu(gb).await? {
                continue; // .tossZeroItems
            }
            crate::engine::items::item_effects::toss_item_(gb, W_NUM_BAG_ITEMS).await?;
            continue;
        }
        // use item
        gb.w8(W_PSEUDO_ITEM_ID, 0);
        let party_menu = item >= crate::engine::items::item_effects::HM01
            || (!USABLE_ITEMS_CLOSE_MENU.contains(&item) && USABLE_ITEMS_PARTY_MENU.contains(&item));
        if !party_menu {
            crate::engine::items::item_effects::use_item_(gb).await?;
            if USABLE_ITEMS_CLOSE_MENU.contains(&item) && gb.r8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN) != 0 {
                return Ok(true); // CloseStartMenu
            }
            continue;
        }
        // .useItem_partyMenu
        let saved = gb.wram.update_sprites_enabled;
        crate::engine::items::item_effects::use_item_(gb).await?;
        let not_displayed = gb.r8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN) == 2;
        if !not_displayed {
            crate::home::palettes::gb_pal_white_out_with_delay3(gb).await;
            restore_screen_tiles_and_reload_tile_patterns(gb).await;
        }
        gb.wram.update_sprites_enabled = saved;
        item_menu_loop = not_displayed;
    }
}

/// `StartMenu_Item.exitMenu`: ekran z bufora 2, ramki tekstu, sprite'y (dalej `RedisplayStartMenu`).
async fn exit_item_menu(gb: &mut Gb) {
    load_screen_tiles_from_buffer2(gb);
    load_text_box_tile_patterns(gb).await;
    update_sprites(gb);
}

/// Kopia `wTileMapBackup2` do `wTileMap` bez czekania na klatkę (`LoadScreenTilesFromBuffer2DisableBGTransfer`).
fn load_screen_tiles_from_buffer2_no_transfer(gb: &mut Gb) {
    gb.wram.tile_map = gb.wram.tile_map_backup2;
}

/// Tekst `text_far` + `text_end` w ramce dialogu.
async fn print_far(gb: &mut Gb, label: &str) -> GameResult {
    let src = crate::engine::movie::oak_speech::oak_speech::far_text(gb, &[label]);
    crate::home::text::print_text(gb, src).await
}

/// Zastępuje spacjami 6 miejsc kursora menu drużyny w kolumnie 0 (wiersze 1, 3, …, 11).
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `ErasePartyMenuCursors`.
pub fn erase_party_menu_cursors(gb: &mut Gb) {
    for row in 0..6_u8 {
        crate::home::text::poke(gb, crate::home::text::coord(0, 1 + row * 2), crate::hw::ch::SPACE);
    }
}

/// `FIELD_MOVE_MON_MENU` (`wTextBoxID`).
pub const FIELD_MOVE_MON_MENU: u8 = 0x04;
/// `SWAP_MONS_PARTY_MENU`.
const SWAP_MONS_PARTY_MENU: u8 = 4;
/// Numery bitów odznak w `wObtainedBadges`.
mod badge {
    /// `BIT_BOULDERBADGE`.
    pub const BOULDER: u8 = 0;
    /// `BIT_CASCADEBADGE`.
    pub const CASCADE: u8 = 1;
    /// `BIT_THUNDERBADGE`.
    pub const THUNDER: u8 = 2;
    /// `BIT_RAINBOWBADGE`.
    pub const RAINBOW: u8 = 3;
    /// `BIT_SOULBADGE`.
    pub const SOUL: u8 = 4;
}

/// `POKéMON` z menu START: menu drużyny, podmenu z ruchami pola, STATS, SWITCH i CANCEL, ekran statusu i zamiana
/// kolejności; `false` = powrót do `RedisplayStartMenu`, `true` = ruch pola zamknął menu (`CloseTextDisplay`).
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `StartMenu_Pokemon` (`.loop`, `.checkIfPokemonChosen`, `.exitMenu`,
/// `.chosePokemon`, `.adjustMenuVariablesLoop`, `.storeMenuVariables`, `.choseSwitch`, `.choseStats`,
/// `.choseOutOfBattleMove`, `.goBackToMap`, `.newBadgeRequired`), `SwitchPartyMon_InitVarOrSwapData`.
///
/// # Uproszczenia
/// Bez odznaki „No! A new BADGE is required.” jak na Game Boyu. CUT, STRENGTH, FLASH, DIG, TELEPORT (ETAP R41),
/// FLY i SURF (ETAP R42) i SOFTBOILED (ETAP R23) — jak na Game Boyu.
///
/// # Errors
/// Soft reset w menu i tekstach.
pub async fn start_menu_pokemon(gb: &mut Gb) -> GameResult<bool> {
    use crate::ram::{W_MENU_ITEM_TO_SWAP, W_PARTY_MENU_TYPE_OR_MESSAGE_ID};
    if gb.wram.party_count == 0 {
        return Ok(false);
    }
    'start: loop {
        gb.w8(W_MENU_ITEM_TO_SWAP, 0);
        gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, 0);
        gb.wram.update_sprites_enabled = 0;
        let mut chosen = crate::home::pokemon::display_party_menu(gb).await?;
        loop {
            if !chosen {
                // .exitMenu
                crate::home::palettes::gb_pal_white_out_with_delay3(gb).await;
                restore_screen_tiles_and_reload_tile_patterns(gb).await;
                crate::home::fade::load_gb_pal(gb);
                return Ok(false);
            }
            let (keys, max, item) = field_move_mon_menu(gb).await?;
            let go_back = if keys & crate::hw::PAD_B != 0 {
                true
            } else if item == max {
                chosen = false;
                continue;
            } else if item == max.wrapping_sub(1) {
                // .choseSwitch
                if gb.wram.party_count < 2 {
                    continue 'start;
                }
                switch_party_mon_init_var_or_swap_data(gb);
                gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, SWAP_MONS_PARTY_MENU);
                chosen = crate::home::pokemon::go_back_to_party_menu(gb).await?;
                false
            } else if item == max.wrapping_sub(2) {
                // .choseStats
                crate::home::clear_sprites::clear_sprites(gb);
                gb.w8(crate::ram::W_MON_DATA_LOCATION, 0);
                crate::engine::pokemon::status_screen::status_screen(gb).await?;
                crate::engine::pokemon::status_screen::status_screen2(gb).await?;
                crate::home::reload_tiles::reload_map_data(gb);
                continue 'start;
            } else {
                match chose_out_of_battle_move(gb, item).await? {
                    FieldMoveExit::Loop => true,
                    FieldMoveExit::GoBackToMap => {
                        // .goBackToMap
                        restore_screen_tiles_and_reload_tile_patterns(gb).await;
                        crate::home::text_script::close_text_display(gb).await;
                        return Ok(true);
                    }
                    FieldMoveExit::CloseTextDisplay => {
                        crate::home::text_script::close_text_display(gb).await;
                        return Ok(true);
                    }
                    FieldMoveExit::Restart => continue 'start,
                }
            };
            if go_back {
                // .loop
                gb.w8(W_MENU_ITEM_TO_SWAP, 0);
                gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, 0);
                chosen = crate::home::pokemon::go_back_to_party_menu(gb).await?;
            }
        }
    }
}

/// Podmenu wybranego Pokémona (ruchy pola, STATS, SWITCH, CANCEL) i wybór w nim; zwraca (przyciski, najwyższy
/// numer pozycji, wybrana pozycja). Ekran wraca z bufora 1.
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `StartMenu_Pokemon.chosePokemon` (`SaveScreenTilesToBuffer1`,
/// `DisplayTextBoxID`, `.adjustMenuVariablesLoop`, `.storeMenuVariables`, `HandleMenuInput`,
/// `LoadScreenTilesFromBuffer1`).
///
/// # Errors
/// Soft reset w menu.
async fn field_move_mon_menu(gb: &mut Gb) -> GameResult<(u8, u8, u8)> {
    crate::home::copy2::save_screen_tiles_to_buffer1(gb);
    gb.wram.text_box_id = FIELD_MOVE_MON_MENU;
    crate::engine::menus::text_box::display_text_box_id(gb).await?;
    let (mut b, mut c) = (2_u8, 12_u8);
    for i in 0..4_u16 {
        if gb.r8(crate::ram::W_FIELD_MOVES + i) == 0 {
            break;
        }
        b = b.wrapping_add(1);
        c = c.wrapping_sub(2);
    }
    gb.wram.top_menu_item_y = c;
    gb.wram.top_menu_item_x = gb.r8(crate::ram::H_FIELD_MOVE_MON_MENU_TOP_MENU_ITEM_X);
    gb.wram.current_menu_item = 0;
    gb.wram.max_menu_item = b;
    gb.wram.menu_watched_keys = crate::hw::PAD_A | crate::hw::PAD_B;
    gb.wram.last_menu_item = 0;
    let keys = crate::home::window::handle_menu_input(gb).await?;
    crate::home::copy2::load_screen_tiles_from_buffer1(gb);
    Ok((keys, b, gb.wram.current_menu_item))
}

/// Wyjście z ruchu pola w menu drużyny.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FieldMoveExit {
    /// `.loop` — z powrotem do menu drużyny.
    Loop,
    /// `.goBackToMap` — ekran z bufora 2 i `CloseTextDisplay`.
    GoBackToMap,
    /// `jp CloseTextDisplay` (CUT).
    CloseTextDisplay,
    /// `jp StartMenu_Pokemon` (FLY bez wyboru miasta).
    Restart,
}

/// Ruch pola nr `item` z `wFieldMoves`: sprawdzenie odznaki (`wObtainedBadges`), potem CUT, STRENGTH, FLASH, DIG,
/// TELEPORT, SOFTBOILED, FLY (mapa lotu) i SURF (`IsSurfingAllowed`, `UseItem` z `SURFBOARD`; ETAP R42).
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `StartMenu_Pokemon.choseOutOfBattleMove` (`GetPartyMonName`,
/// `.outOfBattleMovePointers`, `.cut`, `.fly`, `.surf`, `.strength`, `.flash`, `.dig`, `.teleport`,
/// `.canTeleport`, `.newBadgeRequired`), teksty `_FlashLightsAreaText`, `_WarpToLastPokemonCenterText`,
/// `_CannotUseTeleportNowText`, `_NewBadgeRequiredText`.
///
/// # Zgodność ze sprzętem
/// TELEPORT działa tylko na mapie zewnętrznej (`CheckIfInOutsideMap`), DIG to Escape Rope jako `wPseudoItemID`.
///
/// # Errors
/// Soft reset w tekstach.
async fn chose_out_of_battle_move(gb: &mut Gb, item: u8) -> GameResult<FieldMoveExit> {
    use crate::ram::{W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, W_CUR_ITEM, W_PSEUDO_ITEM_ID};
    let which = gb.wram.which_pokemon;
    crate::home::names::get_party_mon_name(gb, which);
    let index = gb.r8(crate::ram::W_FIELD_MOVES + u16::from(item));
    let badges = gb.wram.obtained_badges[0];
    let needed = match index {
        1 => Some(badge::CASCADE),
        2 => Some(badge::THUNDER),
        3 | 4 => Some(badge::SOUL),
        5 => Some(badge::RAINBOW),
        6 => Some(badge::BOULDER),
        _ => None,
    };
    if let Some(bit) = needed
        && badges & (1 << bit) == 0
    {
        print_far(gb, "_NewBadgeRequiredText").await?;
        return Ok(FieldMoveExit::Loop);
    }
    match index {
        1 => {
            crate::engine::overworld::cut::used_cut(gb).await?;
            if gb.r8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN) == 0 {
                return Ok(FieldMoveExit::Loop);
            }
            Ok(FieldMoveExit::CloseTextDisplay)
        }
        2 => {
            // .fly
            if !crate::home::overworld_maps::check_if_in_outside_map(gb) {
                let which = gb.wram.which_pokemon;
                crate::home::names::get_party_mon_name(gb, which);
                print_far(gb, "_CannotFlyHereText").await?;
                return Ok(FieldMoveExit::Loop);
            }
            crate::engine::items::town_map::choose_fly_destination(gb).await?;
            if gb.wram.status_flags6 & (1 << crate::hw::BIT_FLY_WARP) != 0 {
                return Ok(FieldMoveExit::GoBackToMap);
            }
            crate::home::load_font::load_font_tile_patterns(gb).await;
            gb.wram.status_flags4 |= 1 << BIT_UNKNOWN_4_1;
            Ok(FieldMoveExit::Restart)
        }
        3 | 4 => {
            // .surf
            use crate::engine::overworld::field_move_messages::{BIT_SURF_ALLOWED, is_surfing_allowed};
            is_surfing_allowed(gb).await?;
            let allowed = gb.wram.status_flags1 & (1 << BIT_SURF_ALLOWED) != 0;
            gb.wram.status_flags1 &= !(1 << BIT_SURF_ALLOWED);
            if !allowed {
                return Ok(FieldMoveExit::Loop);
            }
            gb.w8(W_CUR_ITEM, SURFBOARD);
            gb.w8(W_PSEUDO_ITEM_ID, SURFBOARD);
            crate::engine::items::item_effects::use_item_(gb).await?;
            if gb.r8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN) == 0 {
                return Ok(FieldMoveExit::Loop);
            }
            crate::home::palettes::gb_pal_white_out_with_delay3(gb).await;
            Ok(FieldMoveExit::GoBackToMap)
        }
        5 => {
            crate::engine::overworld::field_move_messages::print_strength_text(gb).await?;
            crate::home::palettes::gb_pal_white_out_with_delay3(gb).await;
            Ok(FieldMoveExit::GoBackToMap)
        }
        6 => {
            gb.wram.map_pal_offset = 0;
            print_far(gb, "_FlashLightsAreaText").await?;
            crate::home::palettes::gb_pal_white_out_with_delay3(gb).await;
            Ok(FieldMoveExit::GoBackToMap)
        }
        7 => {
            gb.w8(W_CUR_ITEM, ESCAPE_ROPE);
            gb.w8(W_PSEUDO_ITEM_ID, ESCAPE_ROPE);
            crate::engine::items::item_effects::use_item_(gb).await?;
            if gb.r8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN) == 0 {
                return Ok(FieldMoveExit::Loop);
            }
            crate::home::palettes::gb_pal_white_out_with_delay3(gb).await;
            Ok(FieldMoveExit::GoBackToMap)
        }
        8 => teleport(gb).await,
        _ => {
            softboiled(gb).await?;
            Ok(FieldMoveExit::Loop)
        }
    }
}

/// `.teleport`: poza mapą zewnętrzną „X can't use TELEPORT now.”, inaczej „Warp to the last #MON CENTER.”, warp
/// ucieczki (`BIT_FLY_WARP`, `BIT_ESCAPE_WARP`), 60 klatek i wybielenie ekranu.
///
/// # Errors
/// Soft reset w tekstach.
async fn teleport(gb: &mut Gb) -> GameResult<FieldMoveExit> {
    if !crate::home::overworld_maps::check_if_in_outside_map(gb) {
        let which = gb.wram.which_pokemon;
        crate::home::names::get_party_mon_name(gb, which);
        print_far(gb, "_CannotUseTeleportNowText").await?;
        return Ok(FieldMoveExit::Loop);
    }
    print_far(gb, "_WarpToLastPokemonCenterText").await?;
    gb.wram.status_flags6 |=
        (1 << crate::hw::BIT_FLY_WARP) | (1 << crate::engine::battle::consts::BIT_ESCAPE_WARP);
    gb.wram.status_flags4 |= 1 << BIT_UNKNOWN_4_1;
    gb.wram.status_flags4 &= !(1 << crate::hw::BIT_NO_BATTLES);
    crate::home::delay::delay_frames(gb, 60).await;
    crate::home::palettes::gb_pal_white_out_with_delay3(gb).await;
    Ok(FieldMoveExit::GoBackToMap)
}

/// `wStatusFlags4`, bit `BIT_UNKNOWN_4_1`.
const BIT_UNKNOWN_4_1: u8 = 1;
/// Numer przedmiotu `ESCAPE_ROPE`.
const ESCAPE_ROPE: u8 = 0x1D;
/// Numer przedmiotu `SURFBOARD`.
const SURFBOARD: u8 = 0x07;

/// SOFTBOILED z menu drużyny: przy HP większym niż 1/5 max HP użycie mikstury (`POTION` jako `wPseudoItemID`) na
/// innego Pokémona, inaczej „Not healthy enough.”.
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `StartMenu_Pokemon.softboiled` (`Divide` max HP przez 5,
/// `.notHealthyEnough`, `wPartyAndBillsPCSavedMenuItem` zachowany na czas `UseItem`), `_NotHealthyEnoughText`.
///
/// # Errors
/// Soft reset w tekstach i menu.
async fn softboiled(gb: &mut Gb) -> GameResult {
    use crate::ram::{
        H_DIVIDEND, H_DIVISOR, H_QUOTIENT, W_CUR_ITEM, W_PARTY_AND_BILLS_PC_SAVED_MENU_ITEM, W_PARTY_MONS,
        W_PSEUDO_ITEM_ID,
    };
    let mon = W_PARTY_MONS.wrapping_add(u16::from(gb.wram.which_pokemon) * 44);
    let max = gb.r16be(mon + 34);
    let [hi, lo] = max.to_be_bytes();
    gb.w8(H_DIVIDEND, hi);
    gb.w8(H_DIVIDEND + 1, lo);
    gb.w8(H_DIVISOR, 5);
    let fifth = max / 5;
    let [q_hi, q_lo] = fifth.to_be_bytes();
    gb.copy_bytes_to(H_QUOTIENT, &[0, 0, q_hi, q_lo]);
    gb.w8(H_DIVISOR, u8::try_from(max % 5).unwrap_or(0)); // hRemainder
    if fifth >= gb.r16be(mon + 1) {
        return print_far(gb, "_NotHealthyEnoughText").await;
    }
    let saved = gb.r8(W_PARTY_AND_BILLS_PC_SAVED_MENU_ITEM);
    gb.w8(W_CUR_ITEM, POTION);
    gb.w8(W_PSEUDO_ITEM_ID, POTION);
    crate::engine::items::item_effects::use_item_(gb).await?;
    gb.w8(W_PARTY_AND_BILLS_PC_SAVED_MENU_ITEM, saved);
    Ok(())
}

/// Przy `wMenuItemToSwap` = 0 zapamiętuje Pokémona do zamiany (`wWhichPokemon` + 1), inaczej zamienia gatunek,
/// strukturę, OT i przezwisko z Pokémonem `wCurrentMenuItem` (zamiana z samym sobą tylko kasuje wybór).
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `SwitchPartyMon_InitVarOrSwapData` (`.pickedMonsToSwap`,
/// `.swappingDifferentMons`; bufor `wSwitchPartyMonTempBuffer`, `hSwapTemp`).
pub fn switch_party_mon_init_var_or_swap_data(gb: &mut Gb) {
    use crate::ram::{
        H_SWAP_TEMP, W_MENU_ITEM_TO_SWAP, W_PARTY_MENU_TYPE_OR_MESSAGE_ID, W_PARTY_MON_NICKS, W_PARTY_MON_OT,
        W_PARTY_MONS, W_PARTY_SPECIES, W_SWAPPED_MENU_ITEM, W_SWITCH_PARTY_MON_TEMP_BUFFER,
    };
    let swap = gb.r8(W_MENU_ITEM_TO_SWAP);
    if swap == 0 {
        let which = gb.wram.which_pokemon;
        gb.w8(W_MENU_ITEM_TO_SWAP, which.wrapping_add(1));
        return;
    }
    gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, 0);
    let b = swap.wrapping_sub(1);
    let current = gb.wram.current_menu_item;
    gb.w8(W_SWAPPED_MENU_ITEM, current);
    if current == b {
        gb.w8(W_MENU_ITEM_TO_SWAP, 0);
        gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, 0);
        return;
    }
    gb.w8(W_MENU_ITEM_TO_SWAP, b);
    let (x, y) = (u16::from(current), u16::from(b));
    let first = gb.r8(W_PARTY_SPECIES + x);
    gb.w8(H_SWAP_TEMP, first);
    let second = gb.r8(W_PARTY_SPECIES + y);
    gb.w8(W_PARTY_SPECIES + x, second);
    gb.w8(W_PARTY_SPECIES + y, first);
    for (base, len) in [
        (W_PARTY_MONS, 44_u16),
        (W_PARTY_MON_OT, 11),
        (W_PARTY_MON_NICKS, 11),
    ] {
        gb.copy_mem(base + x * len, W_SWITCH_PARTY_MON_TEMP_BUFFER, len);
        gb.copy_mem(base + y * len, base + x * len, len);
        gb.copy_mem(W_SWITCH_PARTY_MON_TEMP_BUFFER, base + y * len, len);
    }
    gb.w8(W_SWAPPED_MENU_ITEM, b);
    gb.w8(W_MENU_ITEM_TO_SWAP, 0);
    gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, 0);
}

/// Zamiana kolejności dwóch Pokémonów w menu drużyny: dane, wyczyszczone wiersze i ikony obu wpisów (z dźwiękiem
/// `SFX_SWAP`), menu narysowane od nowa.
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `SwitchPartyMon`, `SwitchPartyMon_ClearGfx`; dalej
/// `engine/menus/party_menu.asm` → `RedrawPartyMenu_`.
///
/// # Errors
/// Soft reset w tekście.
pub async fn switch_party_mon(gb: &mut Gb) -> GameResult {
    switch_party_mon_init_var_or_swap_data(gb);
    let swapped = gb.r8(crate::ram::W_SWAPPED_MENU_ITEM);
    switch_party_mon_clear_gfx(gb, swapped).await;
    let current = gb.wram.current_menu_item;
    switch_party_mon_clear_gfx(gb, current).await;
    crate::engine::menus::party_menu::redraw_party_menu_(gb).await
}

/// Czyści dwa wiersze wpisu `a` w menu drużyny i chowa 4 sprite'y jego ikony, czeka na koniec dźwięku i gra
/// `SFX_SWAP`.
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `SwitchPartyMon_ClearGfx` (`.clearMonBGLoop`, `.clearMonOAMLoop`).
async fn switch_party_mon_clear_gfx(gb: &mut Gb, a: u8) {
    gb.fill_mem(coord(0, 0) + u16::from(a) * 40, 40, crate::hw::ch::SPACE);
    for i in 0..4_usize {
        if let Some(y) = gb.wram.shadow_oam.get_mut(usize::from(a) * 16 + i * 4) {
            *y = 160;
        }
    }
    crate::home::audio::wait_for_sound_to_finish_oracle(gb).await;
    crate::home::audio::play_sound(gb, crate::home::audio::Sfx::Swap);
}

/// Przywraca ekran z bufora 2 i grafiki mapy po menu pełnoekranowym.
///
/// # Źródło asm
/// `home/palettes.asm` → `RestoreScreenTilesAndReloadTilePatterns` (`ClearSprites`, `wUpdateSpritesEnabled = 1`,
/// `ReloadMapSpriteTilePatterns`, `LoadScreenTilesFromBuffer2`, `LoadTextBoxTilePatterns`, `Delay3`).
///
/// # Uproszczenia
/// Paleta Super Game Boya (`RunDefaultPaletteCommand`) pominięta.
pub async fn restore_screen_tiles_and_reload_tile_patterns(gb: &mut Gb) {
    crate::home::clear_sprites::clear_sprites(gb);
    gb.wram.update_sprites_enabled = 1;
    crate::home::reload_sprites::reload_map_sprite_tile_patterns(gb).await;
    load_screen_tiles_from_buffer2(gb);
    load_text_box_tile_patterns(gb).await;
    crate::home::palettes::delay3(gb).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::{DivModel, tests::test_data};
    use crate::ram::{
        W_MENU_ITEM_TO_SWAP, W_PARTY_MON_NICKS, W_PARTY_MON_OT, W_PARTY_MONS, W_PARTY_SPECIES,
        W_SWAPPED_MENU_ITEM,
    };
    use std::rc::Rc;

    /// Drużyna trzech Pokémonów: gatunek, pierwszy bajt struktury, OT i przezwisko = numer + 1.
    fn gb() -> Gb {
        let mut gb = Gb::after_init(Rc::default(), Rc::new(test_data()), DivModel::default());
        for i in 0..3_u16 {
            let value = u8::try_from(i + 1).unwrap();
            gb.w8(W_PARTY_SPECIES + i, value);
            gb.w8(W_PARTY_MONS + i * 44 + 43, value);
            gb.w8(W_PARTY_MON_OT + i * 11, value);
            gb.w8(W_PARTY_MON_NICKS + i * 11 + 10, value);
        }
        gb
    }

    #[test]
    fn zamiana_kolejnosci_przenosi_gatunek_strukture_ot_i_przezwisko() {
        let mut gb = gb();
        gb.wram.which_pokemon = 2;
        switch_party_mon_init_var_or_swap_data(&mut gb);
        assert_eq!(gb.r8(W_MENU_ITEM_TO_SWAP), 3);
        gb.wram.current_menu_item = 0;
        switch_party_mon_init_var_or_swap_data(&mut gb);
        assert_eq!(gb.r8(W_MENU_ITEM_TO_SWAP), 0);
        assert_eq!(gb.r8(W_SWAPPED_MENU_ITEM), 2);
        assert_eq!(gb.r8(W_PARTY_SPECIES), 3);
        assert_eq!(gb.r8(W_PARTY_SPECIES + 2), 1);
        assert_eq!(gb.r8(W_PARTY_MONS + 43), 3);
        assert_eq!(gb.r8(W_PARTY_MONS + 2 * 44 + 43), 1);
        assert_eq!(gb.r8(W_PARTY_MON_OT), 3);
        assert_eq!(gb.r8(W_PARTY_MON_NICKS + 2 * 11 + 10), 1);
        assert_eq!(gb.r8(W_PARTY_SPECIES + 1), 2);
    }

    /// `UsableItems_PartyMenu` i `UsableItems_CloseMenu` (ETAP R23): rozłączne, bez roweru, mikstury i witaminy
    /// pokazują menu drużyny.
    #[test]
    fn tabele_przedmiotow_z_menu_start() {
        assert!(
            USABLE_ITEMS_CLOSE_MENU
                .iter()
                .all(|i| !USABLE_ITEMS_PARTY_MENU.contains(i))
        );
        assert!(!USABLE_ITEMS_PARTY_MENU.contains(&BICYCLE));
        for item in [POTION, 0x0B, 0x23, 0x28, 0x35, 0x3C] {
            assert!(USABLE_ITEMS_PARTY_MENU.contains(&item), "{item:#04X}");
        }
        assert!(!USABLE_ITEMS_PARTY_MENU.contains(&0x04)); // POKé BALL
    }

    #[test]
    fn zamiana_z_samym_soba_kasuje_wybor() {
        let mut gb = gb();
        gb.wram.which_pokemon = 1;
        switch_party_mon_init_var_or_swap_data(&mut gb);
        gb.wram.current_menu_item = 1;
        switch_party_mon_init_var_or_swap_data(&mut gb);
        assert_eq!(gb.r8(W_MENU_ITEM_TO_SWAP), 0);
        assert_eq!(gb.r8(W_PARTY_SPECIES + 1), 2);
    }
}
