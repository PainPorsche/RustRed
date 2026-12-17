//! `engine/menus/players_pc.asm`: PC gracza — przedmioty w PC (ETAP R38).

use std::rc::Rc;

use crate::engine::items::inventory::{Inventory, add_item_to_inventory, remove_item_from_inventory};
use crate::engine::items::item_effects::toss_item_;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound, wait_for_sound_to_finish_oracle};
use crate::home::copy2::{load_screen_tiles_from_buffer2_split, save_screen_tiles_to_buffer1_split};
use crate::home::item::{is_item_hm, is_key_item};
use crate::home::list_menu::{ITEMLISTMENU, display_choose_quantity_menu, display_list_menu_id};
use crate::home::text::{Src, coord, place_string, print_text, text_box_border_oracle};
use crate::home::update_sprites::update_sprites_split;
use crate::home::window::{handle_menu_input, place_unfilled_arrow_menu_cursor};
use crate::hw::{BIT_NO_MENU_BUTTON_SOUND, BIT_NO_TEXT_DELAY, BIT_USING_GENERIC_PC, PAD_A, PAD_B};
use crate::mem::Gb;
use crate::ram::{
    W_BAG_SAVED_MENU_ITEM, W_CUR_ITEM, W_IS_KEY_ITEM, W_LIST_POINTER, W_LIST_SCROLL_OFFSET, W_NAME_LIST_TYPE,
    W_NUM_BAG_ITEMS, W_NUM_BOX_ITEMS, W_PARENT_MENU_ITEM, W_PLAYER_MON_NUMBER, W_PRINT_ITEM_PRICES,
};

/// `ITEM_NAME` (`wNameListType`).
const ITEM_NAME: u8 = 4;

/// PC gracza: WITHDRAW ITEM, DEPOSIT ITEM, TOSS ITEM i LOG OFF. W domu (bez `BIT_USING_GENERIC_PC`) z dźwiękami
/// włączenia i wyłączenia oraz „`<PLAYER>` turned on the PC.”.
///
/// # Źródło asm
/// `engine/menus/players_pc.asm` → `PlayerPC`, `PlayerPCMenu`, `ExitPlayerPC` (`.next`), `PlayersPCMenuEntries`.
///
/// # Zgodność ze sprzętem
/// Ekran pod menu pochodzi z `wTileMapBackup2` (zapisuje go wywołujący). `BIT_NO_TEXT_DELAY` zeruje każda lista
/// przedmiotów, więc po pierwszej liście teksty znów mają opóźnienie liter — jak w oryginale.
///
/// # Errors
/// Soft reset w menu i tekstach.
pub async fn player_pc(gb: &mut Gb) -> GameResult {
    gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
    gb.w8(W_NAME_LIST_TYPE, ITEM_NAME);
    save_screen_tiles_to_buffer1_split(gb).await;
    gb.w8(W_BAG_SAVED_MENU_ITEM, 0);
    gb.w8(W_PARENT_MENU_ITEM, 0);
    if !using_generic_pc(gb) {
        play_sound(gb, Sfx::TurnOnPc);
        print(gb, "_TurnedOnPC2Text").await?;
    }
    loop {
        // PlayerPCMenu
        gb.wram.current_menu_item = gb.r8(W_PARENT_MENU_ITEM);
        gb.wram.misc_flags |= 1 << BIT_NO_MENU_BUTTON_SOUND;
        load_screen_tiles_from_buffer2_split(gb, true).await;
        text_box_border_oracle(gb, coord(0, 0), 8, 14).await;
        update_sprites_split(gb).await;
        let entries = "WITHDRAW ITEM<NEXT>DEPOSIT ITEM<NEXT>TOSS ITEM<NEXT>LOG OFF@";
        let entries = Src::Bytes(Rc::from(gb.data.text.encode(entries).unwrap_or_default()), 0);
        place_string(gb, entries, coord(2, 2)).await?;
        gb.wram.top_menu_item_y = 2;
        gb.wram.top_menu_item_x = 1;
        gb.wram.max_menu_item = 3;
        gb.wram.menu_watched_keys = PAD_A | PAD_B;
        gb.wram.last_menu_item = 0;
        gb.w8(W_LIST_SCROLL_OFFSET, 0);
        gb.wram.menu_watch_moving_out_of_bounds = 0;
        gb.w8(W_PLAYER_MON_NUMBER, 0);
        print(gb, "_WhatDoYouWantText").await?;
        if handle_menu_input(gb).await? & PAD_B != 0 {
            break;
        }
        place_unfilled_arrow_menu_cursor(gb);
        let item = gb.wram.current_menu_item;
        gb.w8(W_PARENT_MENU_ITEM, item);
        match item {
            0 => player_pc_withdraw(gb).await?,
            1 => player_pc_deposit(gb).await?,
            2 => player_pc_toss(gb).await?,
            _ => break,
        }
    }
    // ExitPlayerPC
    if !using_generic_pc(gb) {
        play_sound(gb, Sfx::TurnOffPc);
        wait_for_sound_to_finish_oracle(gb).await;
    }
    gb.wram.misc_flags &= !(1 << BIT_NO_MENU_BUTTON_SOUND);
    load_screen_tiles_from_buffer2_split(gb, true).await;
    gb.w8(W_LIST_SCROLL_OFFSET, 0);
    gb.w8(W_BAG_SAVED_MENU_ITEM, 0);
    gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 0;
    Ok(())
}

/// Czy PC otwarto z menu komputera w Centrum (`BIT_USING_GENERIC_PC` w `wMiscFlags`).
pub(crate) const fn using_generic_pc(gb: &Gb) -> bool {
    gb.wram.misc_flags & (1 << BIT_USING_GENERIC_PC) != 0
}

/// Początek pozycji menu: kursor listy na początek; `false`, gdy lista pod `list` jest pusta (`empty` — tekst).
async fn list_not_empty(gb: &mut Gb, list: u16, empty: &str) -> GameResult<bool> {
    gb.wram.current_menu_item = 0;
    gb.w8(W_LIST_SCROLL_OFFSET, 0);
    if gb.r8(list) != 0 {
        return Ok(true);
    }
    print(gb, empty).await?;
    Ok(false)
}

/// Tekst pytania i lista przedmiotów spod `list`; `true` = wybrany przedmiot.
async fn choose_item(gb: &mut Gb, question: &str, list: u16) -> GameResult<bool> {
    print(gb, question).await?;
    let [lo, hi] = list.to_le_bytes();
    gb.w8(W_LIST_POINTER, lo);
    gb.w8(W_LIST_POINTER + 1, hi);
    gb.w8(W_PRINT_ITEM_PRICES, 0);
    gb.wram.list_menu_id = ITEMLISTMENU;
    display_list_menu_id(gb).await
}

/// Ilość wybranego przedmiotu w `wItemQuantity`: 1 dla kluczowego (`hm` — także dla HM), inaczej pytanie `how_many`
/// i wybór; `false` = B.
async fn choose_quantity(gb: &mut Gb, how_many: &str, hm: bool) -> GameResult<bool> {
    is_key_item(gb);
    gb.wram.item_quantity = 1;
    if gb.r8(W_IS_KEY_ITEM) != 0 || (hm && is_item_hm(gb.r8(W_CUR_ITEM))) {
        return Ok(true);
    }
    print(gb, how_many).await?;
    display_choose_quantity_menu(gb).await
}

/// DEPOSIT ITEM: przedmioty z plecaka do PC (50 miejsc), do wyjścia z listy.
///
/// # Źródło asm
/// `engine/menus/players_pc.asm` → `PlayerPCDeposit` (`.loop`, `.next`, `.roomAvailable`).
///
/// # Errors
/// Soft reset w menu i tekstach.
async fn player_pc_deposit(gb: &mut Gb) -> GameResult {
    if !list_not_empty(gb, W_NUM_BAG_ITEMS, "_NothingToDepositText").await? {
        return Ok(());
    }
    while choose_item(gb, "_WhatToDepositText", W_NUM_BAG_ITEMS).await? {
        if !choose_quantity(gb, "_DepositHowManyText", false).await? {
            continue;
        }
        if add_item_to_inventory(gb, Inventory::Box) {
            move_item(gb, W_NUM_BAG_ITEMS, "_ItemWasStoredText").await?;
        } else {
            print(gb, "_NoRoomToStoreText").await?;
        }
    }
    Ok(())
}

/// WITHDRAW ITEM: przedmioty z PC do plecaka (20 miejsc), do wyjścia z listy.
///
/// # Źródło asm
/// `engine/menus/players_pc.asm` → `PlayerPCWithdraw` (`.loop`, `.next`, `.roomAvailable`).
///
/// # Errors
/// Soft reset w menu i tekstach.
async fn player_pc_withdraw(gb: &mut Gb) -> GameResult {
    if !list_not_empty(gb, W_NUM_BOX_ITEMS, "_NothingStoredText").await? {
        return Ok(());
    }
    while choose_item(gb, "_WhatToWithdrawText", W_NUM_BOX_ITEMS).await? {
        if !choose_quantity(gb, "_WithdrawHowManyText", false).await? {
            continue;
        }
        if add_item_to_inventory(gb, Inventory::Bag) {
            move_item(gb, W_NUM_BOX_ITEMS, "_WithdrewItemText").await?;
        } else {
            print(gb, "_CantCarryMoreText").await?;
        }
    }
    Ok(())
}

/// `.roomAvailable`: przedmiot znika z listy `from`, `SFX_WITHDRAW_DEPOSIT` i tekst `done`.
async fn move_item(gb: &mut Gb, from: u16, done: &str) -> GameResult {
    remove_item_from_inventory(gb, from);
    wait_for_sound_to_finish_oracle(gb).await;
    play_sound(gb, Sfx::WithdrawDeposit);
    wait_for_sound_to_finish_oracle(gb).await;
    print(gb, done).await
}

/// TOSS ITEM: wyrzucanie przedmiotów z PC (kluczowych i HM nie wolno), do wyjścia z listy.
///
/// # Źródło asm
/// `engine/menus/players_pc.asm` → `PlayerPCToss` (`.loop`, `.next`); `home/item.asm` → `TossItem`.
///
/// # Errors
/// Soft reset w menu i tekstach.
async fn player_pc_toss(gb: &mut Gb) -> GameResult {
    if !list_not_empty(gb, W_NUM_BOX_ITEMS, "_NothingStoredText").await? {
        return Ok(());
    }
    while choose_item(gb, "_WhatToTossText", W_NUM_BOX_ITEMS).await? {
        if choose_quantity(gb, "_TossHowManyText", true).await? {
            toss_item_(gb, W_NUM_BOX_ITEMS).await?;
        }
    }
    Ok(())
}

/// Tekst `text_far` + `text_end` w ramce dialogu.
async fn print(gb: &mut Gb, label: &str) -> GameResult {
    let src = far_text(gb, &[label]);
    print_text(gb, src).await
}
