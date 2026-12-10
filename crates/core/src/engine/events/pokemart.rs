//! `engine/events/pokemart.asm`: sklep — „BUY / SELL / QUIT”, kupno i sprzedaż przedmiotów (ETAP R27).

use crate::engine::items::inventory::{Inventory, add_item_to_inventory, remove_item_from_inventory};
use crate::engine::math::bcd::{H_MONEY, add_bcd, sub_bcd};
use crate::engine::menus::text_box::{BUY_SELL_QUIT_MENU, MONEY_BOX, display_text_box_id};
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound_wait_for_current, wait_for_sound_to_finish_oracle};
use crate::home::compare::string_cmp;
use crate::home::copy2::{load_screen_tiles_from_buffer1, save_screen_tiles_to_buffer1};
use crate::home::list_menu::{
    H_HALVE_ITEM_PRICES, ITEMLISTMENU, PRICEDITEMLISTMENU, display_choose_quantity_menu, display_list_menu_id,
};
use crate::home::text::{Src, coord, print_text};
use crate::mem::Gb;
use crate::ram::{
    W_CUR_ITEM, W_IS_KEY_ITEM, W_LIST_POINTER, W_LIST_SCROLL_OFFSET, W_MAX_ITEM_QUANTITY, W_NAME_BUFFER,
    W_NAMED_OBJECT_INDEX, W_NUM_BAG_ITEMS, W_PRINT_ITEM_PRICES, W_SAVED_LIST_SCROLL_OFFSET, W_STRING_BUFFER,
};

/// `TX_SCRIPT_MART` (pierwszy bajt tekstu sprzedawcy, makro `script_mart`).
pub const TX_SCRIPT_MART: u8 = 0xFE;
/// `wItemList` ($CF7B: liczba przedmiotów, przedmioty, $FF).
const W_ITEM_LIST: u16 = 0xCF7B;
/// `wItemListPointer` ($D128, adres ROM asortymentu — big endian, jak zapisuje `LoadItemList`).
const W_ITEM_LIST_POINTER: u16 = 0xD128;
/// `wBoughtOrSoldItemInMart` ($CF0A).
const W_BOUGHT_OR_SOLD_ITEM_IN_MART: u16 = 0xCF0A;
/// `wPlayerMonNumber` ($CC2F).
const W_PLAYER_MON_NUMBER: u16 = 0xCC2F;
/// `wInitListType` ($D11B).
const W_INIT_LIST_TYPE: u16 = 0xD11B;
/// `wNameListType` ($D0B6).
const W_NAME_LIST_TYPE: u16 = 0xD0B6;
/// `wUnusedNamePointer` ($CF8D).
const W_UNUSED_NAME_POINTER: u16 = 0xCF8D;
/// `wItemPrices` ($CF8F).
const W_ITEM_PRICES: u16 = 0xCF8F;
/// `wChosenMenuItem` ($D12D).
const W_CHOSEN_MENU_ITEM: u16 = 0xD12D;
/// `wPlayerMoney` ($D347, 3 bajty BCD).
const W_PLAYER_MONEY: u16 = 0xD347;
/// `ItemPrices` (adres w ROM-ie, bank 1; [`crate::home::item::get_item_price`] rozpoznaje go w `wItemPrices`).
const ITEM_PRICES: u16 = 0x4608;
/// `ItemNames` (adres w ROM-ie, bank 1).
const ITEM_NAMES: u16 = 0x472B;
/// `ITEM_NAME` (`wNameListType`).
const ITEM_NAME: u8 = 4;
/// `INIT_BAG_ITEM_LIST` (`wInitListType`).
const INIT_BAG_ITEM_LIST: u8 = 2;
/// `INIT_OTHER_ITEM_LIST` (`wInitListType`).
const INIT_OTHER_ITEM_LIST: u8 = 3;
/// `CANCELLED_MENU` (`wMenuExitMethod`).
const CANCELLED_MENU: u8 = 2;
/// `CHOSE_SECOND_ITEM` (`wMenuExitMethod`).
const CHOSE_SECOND_ITEM: u8 = 2;
/// `TWO_OPTION_MENU` (`wTextBoxID`).
const TWO_OPTION_MENU: u8 = 0x14;

/// Sprzedawca: „Hi there!”, asortyment ze skryptu `script_mart` do `wItemList`, sklep i zamknięcie okna jak po
/// tekście.
///
/// # Źródło asm
/// `home/text_script.asm` → `DisplayPokemartDialogue` (`PokemartGreetingText`, `LoadItemList`,
/// `PRICEDITEMLISTMENU`, `homecall DisplayPokemartDialogue_`, `jp AfterDisplayingTextID`), `LoadItemList`.
///
/// # Uproszczenia
/// `wItemListPointer` (adres ROM asortymentu, którego nikt nie czyta) — zero.
///
/// # Errors
/// Soft reset w menu i tekstach.
pub async fn display_pokemart_dialogue(gb: &mut Gb, script: &[u8]) -> GameResult {
    print_far(gb, "_PokemartGreetingText").await?;
    // LoadItemList: bajty od liczby przedmiotów do $FF włącznie.
    gb.wram.update_sprites_enabled = 1;
    gb.w8(W_ITEM_LIST_POINTER, 0);
    gb.w8(W_ITEM_LIST_POINTER + 1, 0);
    let mut at = W_ITEM_LIST;
    for &byte in script.iter().skip(1).take(64) {
        gb.w8(at, byte);
        at = at.wrapping_add(1);
        if byte == 0xFF {
            break;
        }
    }
    gb.wram.list_menu_id = PRICEDITEMLISTMENU;
    display_pokemart_dialogue_(gb).await?;
    crate::home::text_script::after_displaying_text_id(gb).await
}

/// Pętla sklepu: ramka pieniędzy i „BUY / SELL / QUIT”; kupno (lista z cenami, ilość z ceną, YES/NO, pieniądze,
/// torba, „Here you are!”), sprzedaż (torba, przedmioty kluczowe i HM nie do sprzedania, pół ceny, YES/NO),
/// „Thank you!” na koniec.
///
/// # Źródło asm
/// `engine/events/pokemart.asm` → `DisplayPokemartDialogue_` (`.loop`, `.sellMenu`, `.sellMenuLoop`,
/// `.confirmItemSale`, `.unsellableItem`, `.bagEmpty`, `.buyMenu`, `.buyMenuLoop`, `.returnToMainPokemartMenu`,
/// `.isThereEnoughMoney`, `.notEnoughMoney`, `.bagFull`, `.done`) i teksty `Pokemart…Text`; `home/inventory.asm` →
/// `AddAmountSoldToMoney`; `engine/items/subtract_paid_money.asm` → `SubtractAmountPaidFromMoney_`;
/// `engine/battle/misc.asm` → `InitList`.
///
/// # Zgodność ze sprzętem
/// Odtworzone martwe zapisy z asm (`InitList` i `wPrintItemPrices` przed listą, sprawdzenie NO po YES/NO). Przy
/// kupnie pieniądze porównywane dwa razy (`.isThereEnoughMoney`, potem `SubtractAmountPaidFromMoney`), a przedmiot
/// trafia do torby przed zapłatą — jak w oryginale.
///
/// # Uproszczenia
/// Ceny i nazwy TM (sklepy w Celadon) — jak w [`crate::home::item::get_item_price`]; `SFX_PURCHASE` jako czas.
///
/// # Errors
/// Soft reset w menu i tekstach.
#[allow(clippy::too_many_lines)] // jedna pętla jak `DisplayPokemartDialogue_`
pub async fn display_pokemart_dialogue_(gb: &mut Gb) -> GameResult {
    gb.w8(W_SAVED_LIST_SCROLL_OFFSET, gb.r8(W_LIST_SCROLL_OFFSET));
    crate::home::update_sprites::update_sprites_split(gb).await;
    gb.w8(W_BOUGHT_OR_SOLD_ITEM_IN_MART, 0);
    'main: loop {
        // .loop
        gb.w8(W_LIST_SCROLL_OFFSET, 0);
        gb.wram.current_menu_item = 0;
        gb.w8(W_PLAYER_MON_NUMBER, 0);
        gb.w8(W_PRINT_ITEM_PRICES, 1);
        show_text_box(gb, MONEY_BOX).await?;
        show_text_box(gb, BUY_SELL_QUIT_MENU).await?;
        if gb.wram.menu_exit_method == CANCELLED_MENU {
            break;
        }
        match gb.r8(W_CHOSEN_MENU_ITEM) {
            0 => {
                // .buyMenu
                gb.w8(W_PRINT_ITEM_PRICES, 1);
                init_list(gb, INIT_OTHER_ITEM_LIST);
                print_far(gb, "_PokemartBuyingGreetingText").await?;
                save_screen_tiles_to_buffer1(gb);
                loop {
                    // .buyMenuLoop
                    load_screen_tiles_from_buffer1(gb);
                    show_text_box(gb, MONEY_BOX).await?;
                    set_list_pointer(gb, W_ITEM_LIST);
                    gb.wram.current_menu_item = 0;
                    gb.w8(W_PRINT_ITEM_PRICES, 1);
                    gb.wram.list_menu_id = PRICEDITEMLISTMENU;
                    if !display_list_menu_id(gb).await? {
                        break;
                    }
                    gb.w8(W_MAX_ITEM_QUANTITY, 99);
                    gb.w8(H_HALVE_ITEM_PRICES, 0);
                    if !display_choose_quantity_menu(gb).await? {
                        continue;
                    }
                    gb.w8(W_NAMED_OBJECT_INDEX, gb.r8(W_CUR_ITEM));
                    crate::home::names::get_item_name(gb);
                    copy_to_string_buffer(gb);
                    print_far(gb, "_PokemartTellBuyPriceText").await?;
                    if !yes(gb).await? {
                        continue;
                    }
                    // buy item
                    if string_cmp(gb, W_PLAYER_MONEY, H_MONEY, 3) {
                        print_far(gb, "_PokemartNotEnoughMoneyText").await?;
                        break;
                    }
                    if !add_item_to_inventory(gb, Inventory::Bag) {
                        print_far(gb, "_PokemartItemBagFullText").await?;
                        break;
                    }
                    subtract_amount_paid_from_money(gb).await?;
                    gb.w8(W_BOUGHT_OR_SOLD_ITEM_IN_MART, 1);
                    play_sound_wait_for_current(gb, Sfx::Purchase).await;
                    wait_for_sound_to_finish_oracle(gb).await;
                    print_far(gb, "_PokemartBoughtItemText").await?;
                }
            }
            1 => {
                // .sellMenu
                gb.w8(W_PRINT_ITEM_PRICES, 0);
                init_list(gb, INIT_BAG_ITEM_LIST);
                if gb.r8(W_NUM_BAG_ITEMS) == 0 {
                    print_far(gb, "_PokemartItemBagEmptyText").await?;
                    save_screen_tiles_to_buffer1(gb);
                } else {
                    print_far(gb, "_PokemonSellingGreetingText").await?;
                    save_screen_tiles_to_buffer1(gb);
                    loop {
                        // .sellMenuLoop
                        load_screen_tiles_from_buffer1(gb);
                        show_text_box(gb, MONEY_BOX).await?;
                        set_list_pointer(gb, W_NUM_BAG_ITEMS);
                        gb.w8(W_PRINT_ITEM_PRICES, 0);
                        gb.wram.current_menu_item = 0;
                        gb.wram.list_menu_id = ITEMLISTMENU;
                        if !display_list_menu_id(gb).await? {
                            break;
                        }
                        // .confirmItemSale
                        crate::home::item::is_key_item(gb);
                        if gb.r8(W_IS_KEY_ITEM) != 0 || crate::home::item::is_item_hm(gb.r8(W_CUR_ITEM)) {
                            print_far(gb, "_PokemartUnsellableItemText").await?;
                            break;
                        }
                        gb.wram.list_menu_id = PRICEDITEMLISTMENU;
                        gb.w8(H_HALVE_ITEM_PRICES, PRICEDITEMLISTMENU);
                        if !display_choose_quantity_menu(gb).await? {
                            continue;
                        }
                        print_far(gb, "_PokemartTellSellPriceText").await?;
                        if !yes(gb).await? {
                            continue;
                        }
                        // sell item
                        gb.w8(W_BOUGHT_OR_SOLD_ITEM_IN_MART, 1);
                        add_amount_sold_to_money(gb).await?;
                        remove_item_from_inventory(gb, W_NUM_BAG_ITEMS);
                    }
                }
            }
            _ => break 'main,
        }
        // .returnToMainPokemartMenu
        load_screen_tiles_from_buffer1(gb);
        show_text_box(gb, MONEY_BOX).await?;
        print_far(gb, "_PokemartAnythingElseText").await?;
    }
    // .done
    print_far(gb, "_PokemartThankYouText").await?;
    gb.wram.update_sprites_enabled = 1;
    crate::home::update_sprites::update_sprites_split(gb).await;
    gb.w8(W_LIST_SCROLL_OFFSET, gb.r8(W_SAVED_LIST_SCROLL_OFFSET));
    Ok(())
}

/// Ustawia listę przedmiotów dla menu listy: wskaźnik listy, typ nazw i cennik `ItemPrices`.
///
/// # Źródło asm
/// `engine/battle/misc.asm` → `InitList` (`.notBag`, `.done`).
///
/// # Uproszczenia
/// Tylko listy przedmiotów (torba i `wItemList`); listy Pokémonów i trenerów — kolejne etapy.
fn init_list(gb: &mut Gb, kind: u8) {
    gb.w8(W_INIT_LIST_TYPE, kind);
    let list = if kind == INIT_BAG_ITEM_LIST {
        W_NUM_BAG_ITEMS
    } else {
        W_ITEM_LIST
    };
    gb.w8(W_NAME_LIST_TYPE, ITEM_NAME);
    set_list_pointer(gb, list);
    let [lo, hi] = ITEM_NAMES.to_le_bytes();
    gb.w8(W_UNUSED_NAME_POINTER, lo);
    gb.w8(W_UNUSED_NAME_POINTER + 1, hi);
    let [lo, hi] = ITEM_PRICES.to_le_bytes();
    gb.w8(W_ITEM_PRICES, lo);
    gb.w8(W_ITEM_PRICES + 1, hi);
}

/// `wListPointer` = `list` (little endian).
fn set_list_pointer(gb: &mut Gb, list: u16) {
    let [lo, hi] = list.to_le_bytes();
    gb.w8(W_LIST_POINTER, lo);
    gb.w8(W_LIST_POINTER + 1, hi);
}

/// `wTextBoxID` = `id`, `DisplayTextBoxID`.
async fn show_text_box(gb: &mut Gb, id: u8) -> GameResult {
    gb.wram.text_box_id = id;
    display_text_box_id(gb).await
}

/// Menu YES/NO w (14, 7); `true` = YES.
async fn yes(gb: &mut Gb) -> GameResult<bool> {
    gb.wram.text_box_id = TWO_OPTION_MENU;
    crate::home::yes_no::display_two_option_menu(gb, coord(14, 7), 8, 15).await?;
    Ok(gb.wram.menu_exit_method != CHOSE_SECOND_ITEM && gb.r8(W_CHOSEN_MENU_ITEM) != 1)
}

/// Odejmuje `hMoney` od pieniędzy gracza i odświeża ramkę pieniędzy (przy braku pieniędzy nic nie robi).
///
/// # Źródło asm
/// `home/inventory.asm` → `SubtractAmountPaidFromMoney`; `engine/items/subtract_paid_money.asm` →
/// `SubtractAmountPaidFromMoney_` (`StringCmp`, `SubBCDPredef`, `MONEY_BOX`).
async fn subtract_amount_paid_from_money(gb: &mut Gb) -> GameResult {
    if string_cmp(gb, W_PLAYER_MONEY, H_MONEY, 3) {
        return Ok(());
    }
    sub_bcd(gb, W_PLAYER_MONEY + 2, H_MONEY + 2, 3);
    show_text_box(gb, MONEY_BOX).await
}

/// Dodaje `hMoney` do pieniędzy gracza, odświeża ramkę pieniędzy i gra `SFX_PURCHASE`.
///
/// # Źródło asm
/// `home/inventory.asm` → `AddAmountSoldToMoney` (`AddBCDPredef`, `MONEY_BOX`, `PlaySoundWaitForCurrent`,
/// `WaitForSoundToFinish`).
async fn add_amount_sold_to_money(gb: &mut Gb) -> GameResult {
    add_bcd(gb, W_PLAYER_MONEY + 2, H_MONEY + 2, 3);
    show_text_box(gb, MONEY_BOX).await?;
    play_sound_wait_for_current(gb, Sfx::Purchase).await;
    wait_for_sound_to_finish_oracle(gb).await;
    Ok(())
}

/// `CopyToStringBuffer` z `wNameBuffer` (do `@` włącznie).
fn copy_to_string_buffer(gb: &mut Gb) {
    for i in 0..20_u16 {
        let byte = gb.r8(W_NAME_BUFFER + i);
        gb.w8(W_STRING_BUFFER + i, byte);
        if byte == crate::hw::ch::TERMINATOR {
            break;
        }
    }
}

/// `PrintText` tekstu `text_far` + `text_end`.
async fn print_far(gb: &mut Gb, label: &str) -> GameResult {
    let src: Src = crate::engine::movie::oak_speech::oak_speech::far_text(gb, &[label]);
    print_text(gb, src).await
}
