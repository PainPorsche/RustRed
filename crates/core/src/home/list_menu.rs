//! `home/list_menu.asm`: menu listy (`DisplayListMenuID`, `PrintListMenuEntries`, `ExitListMenu`; ETAP R20).

use crate::engine::menus::text_box::display_text_box_id;
use crate::engine::pokemon::bills_pc::BOX_DATA;
use crate::exec::GameResult;
use crate::home::delay::delay_frames;
use crate::home::palettes::delay3;
use crate::home::text::{Src, clear_screen_area, coord, place_string, poke};
use crate::home::window::{handle_menu_input, place_menu_cursor, place_unfilled_arrow_menu_cursor};
use crate::hw::{BIT_NO_TEXT_DELAY, PAD_A, PAD_B, PAD_DOWN, PAD_SELECT, ch};
use crate::mem::Gb;
use crate::ram::{
    W_BOX_MON_NICKS, W_CUR_ITEM, W_LIST_COUNT, W_LIST_POINTER, W_LIST_SCROLL_OFFSET, W_LOADED_MON,
    W_LOADED_MON_LEVEL, W_MAX_ITEM_QUANTITY, W_MENU_ITEM_TO_SWAP, W_NAME_BUFFER, W_NAMED_OBJECT_INDEX,
    W_PARTY_COUNT, W_PARTY_MON_NICKS, W_PRINT_ITEM_PRICES, W_STRING_BUFFER,
};

/// `ITEMLISTMENU` (`wListMenuID`: torba i sprzedaż w sklepie).
pub const ITEMLISTMENU: u8 = 3;
/// `LIST_MENU_BOX` (`wTextBoxID`).
const LIST_MENU_BOX: u8 = 0x0D;
/// `CHOSE_MENU_ITEM` (`wMenuExitMethod`).
const CHOSE_MENU_ITEM: u8 = 1;
/// `CANCELLED_MENU` (`wMenuExitMethod`).
const CANCELLED_MENU: u8 = 2;
/// `wChosenMenuItem` ($D12D).
const W_CHOSEN_MENU_ITEM: u16 = 0xD12D;
/// `wTempByteValue` ($D11E; ilość przedmiotu dla `PrintNumber`).
const W_TEMP_BYTE_VALUE: u16 = 0xD11E;

/// Adres listy z `wListPointer` (little endian).
fn list_pointer(gb: &Gb) -> u16 {
    u16::from_le_bytes([gb.r8(W_LIST_POINTER), gb.r8(W_LIST_POINTER + 1)])
}

/// Menu listy `wListMenuID` z `wListPointer`; `true` = wybrana pozycja (`wCurItem`, `wWhichPokemon` = indeks,
/// `wMaxItemQuantity`, nazwa w `wStringBuffer`), `false` = B albo CANCEL (w asm ustawiony carry).
///
/// # Źródło asm
/// `home/list_menu.asm` → `DisplayListMenuID` (`hJoy7 = 1`, `BIT_NO_TEXT_DELAY`, `LIST_MENU_BOX`,
/// `.setMenuVariables`, `DelayFrames 10`), `DisplayListMenuIDLoop` (`PrintListMenuEntries`, `Delay3`,
/// `LoadGBPal`, `HandleMenuInput`, `PlaceMenuCursor`, `.buttonAPressed`, `.storeChosenEntry`, `.checkOtherKeys`),
/// `ExitListMenu`; `engine/menus/swap_items.asm` → `HandleItemListSwapping`; `home/item_price.asm` → `GetItemPrice`.
///
/// # Uproszczenia
/// Listy przedmiotów (`ITEMLISTMENU`, `PRICEDITEMLISTMENU` — sklep, ETAP R27) i Pokémonów w PC (`PCPOKEMONLISTMENU`,
/// ETAP R38); lista ruchów (`MOVESLISTMENU`) i pokaz starca — kolejne etapy. Przełączanie banków ROM pominięte.
///
/// # Errors
/// Soft reset w menu.
pub async fn display_list_menu_id(gb: &mut Gb) -> GameResult<bool> {
    gb.hram.auto_bg_transfer_enabled = 0;
    gb.hram.joy7 = 1;
    gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
    gb.w8(W_MENU_ITEM_TO_SWAP, 0);
    gb.w8(W_LIST_COUNT, 0);
    let count = gb.r8(list_pointer(gb));
    gb.w8(W_LIST_COUNT, count);
    gb.wram.text_box_id = LIST_MENU_BOX;
    display_text_box_id(gb).await?;
    // ETAP R40: przy wielu NPC (laboratorium Oaka) VBlank przerywa `UpdateSprites` — w testach miejsce z trace'u.
    if gb.sprite_interrupts.is_some() {
        crate::home::update_sprites::update_sprites_split(gb).await;
    } else {
        crate::home::update_sprites::update_sprites(gb);
    }
    gb.wram.menu_watch_moving_out_of_bounds = 1;
    gb.wram.max_menu_item = if count < 2 { count } else { 2 };
    gb.wram.top_menu_item_y = 4;
    gb.wram.top_menu_item_x = 5;
    gb.wram.menu_watched_keys = PAD_A | PAD_B | PAD_SELECT;
    delay_frames(gb, 10).await;
    loop {
        gb.hram.auto_bg_transfer_enabled = 0;
        print_list_menu_entries(gb).await?;
        gb.hram.auto_bg_transfer_enabled = 1;
        // ETAP R20: VBlank bywa po wydruku, przed `Delay3` (`DisplayListMenuIDLoop` +10; wyrocznia `# pc`; w grze
        // bez).
        let after_print = crate::home::update_sprites::oracle(gb).is_some_and(|(label, _, regs)| {
            label == "DisplayListMenuIDLoop" && regs.is_none_or(|(_, _, offset)| offset >= 8)
        });
        if after_print {
            crate::home::update_sprites::work_vblank(gb, false).await;
        }
        delay3(gb).await;
        crate::home::fade::load_gb_pal(gb);
        let keys = handle_menu_input(gb).await?;
        place_menu_cursor(gb);
        if keys & PAD_A != 0 {
            return Ok(button_a_pressed(gb));
        }
        if keys & PAD_B != 0 {
            exit_list_menu(gb);
            return Ok(false);
        }
        if keys & PAD_SELECT != 0 {
            crate::engine::menus::swap_items::handle_item_list_swapping(gb).await;
            continue;
        }
        let scroll = gb.r8(W_LIST_SCROLL_OFFSET);
        if keys & PAD_DOWN != 0 {
            if gb.r8(W_LIST_COUNT) >= scroll.wrapping_add(3) {
                gb.w8(W_LIST_SCROLL_OFFSET, scroll.wrapping_add(1));
            }
        } else if scroll != 0 {
            gb.w8(W_LIST_SCROLL_OFFSET, scroll - 1);
        }
    }
}

/// `DisplayListMenuIDLoop.buttonAPressed`: CANCEL albo pusta lista → [`exit_list_menu`], inaczej wybrany przedmiot.
fn button_a_pressed(gb: &mut Gb) -> bool {
    place_unfilled_arrow_menu_cursor(gb);
    gb.wram.menu_exit_method = 1;
    gb.w8(W_CHOSEN_MENU_ITEM, 1);
    gb.wram.menu_watch_moving_out_of_bounds = 0;
    let index = gb
        .wram
        .current_menu_item
        .wrapping_add(gb.r8(W_LIST_SCROLL_OFFSET));
    let count = gb.r8(W_LIST_COUNT);
    if count == 0 || count.wrapping_sub(1) < index {
        exit_list_menu(gb);
        return false;
    }
    gb.wram.which_pokemon = index;
    let items = gb.wram.list_menu_id == ITEMLISTMENU;
    let stride = if items { 2 } else { 1 };
    let entry = list_pointer(gb)
        .wrapping_add(1)
        .wrapping_add(u16::from(index) * stride);
    let item = gb.r8(entry);
    gb.w8(W_CUR_ITEM, item); // wCurListMenuItem (= wCurPartySpecies)
    if gb.wram.list_menu_id == PCPOKEMONLISTMENU {
        let nick = nicks(gb).wrapping_add(u16::from(index).wrapping_mul(11));
        gb.copy_mem(nick, W_NAME_BUFFER, 11); // GetPartyMonName
    } else {
        crate::home::item::get_item_price(gb);
        if items {
            let quantity = gb.r8(entry.wrapping_add(1));
            gb.w8(W_MAX_ITEM_QUANTITY, quantity);
        }
        gb.w8(W_NAMED_OBJECT_INDEX, item);
        crate::home::names::get_list_item_name(gb, item);
    }
    // .storeChosenEntry: `CopyToStringBuffer` (do `@` włącznie).
    for i in 0..20_u16 {
        let byte = gb.r8(W_NAME_BUFFER + i);
        gb.w8(W_STRING_BUFFER + i, byte);
        if byte == ch::TERMINATOR {
            break;
        }
    }
    gb.wram.menu_exit_method = CHOSE_MENU_ITEM;
    gb.w8(W_CHOSEN_MENU_ITEM, gb.wram.current_menu_item);
    gb.hram.joy7 = 0;
    gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
    true
}

/// `PCPOKEMONLISTMENU` (`wListMenuID`: Pokémony z drużyny albo z pudełka w PC Billa; ETAP R38).
pub const PCPOKEMONLISTMENU: u8 = 0;

/// Czy lista Pokémonów (`PCPOKEMONLISTMENU`) pokazuje drużynę (młodszy bajt `wListPointer` = `LOW(wPartyCount)`).
fn party_list(gb: &Gb) -> bool {
    gb.r8(W_LIST_POINTER) == W_PARTY_COUNT.to_le_bytes()[0]
}

/// Przezwiska listy Pokémonów: `wPartyMonNicks` albo `wBoxMonNicks`.
fn nicks(gb: &Gb) -> u16 {
    if party_list(gb) {
        W_PARTY_MON_NICKS
    } else {
        W_BOX_MON_NICKS
    }
}

/// Wpis listy Pokémonów: przezwisko w `hl`, poziom wiersz niżej (8 kolumn w prawo); `b` = wiersze do końca (4–1).
///
/// # Źródło asm
/// `home/list_menu.asm` → `PrintListMenuEntries` (`.pokemonPCMenu`, `.getPokemonName`, `.placeNameString`,
/// `.next`, `.skipCopyingLevel`); `home/pokemon.asm` → `GetPartyMonName`; `LoadMonData`.
///
/// # Zgodność ze sprzętem
/// `wWhichPokemon` zostaje numerem Pokémona (przed wpisem — licznik wierszy). VBlank w kopiach w testach z wyroczni.
async fn print_pokemon_entry(gb: &mut Gb, hl: u16, b: u8) -> GameResult {
    let species = gb.r8(W_NAMED_OBJECT_INDEX);
    let index = gb.r8(W_LIST_SCROLL_OFFSET).wrapping_add(4 - b);
    let nick = nicks(gb).wrapping_add(u16::from(index).wrapping_mul(11));
    let bytes: Vec<u8> = (0..11).map(|i| gb.r8(nick.wrapping_add(i))).collect();
    crate::home::update_sprites::copy_data_split_from(gb, Some(nick), W_NAME_BUFFER, &bytes).await;
    place_string(gb, Src::Ram(W_NAME_BUFFER), hl).await?;
    let party = party_list(gb);
    gb.wram.mon_data_location = if party { 0 } else { BOX_DATA };
    gb.wram.which_pokemon = index;
    crate::engine::pokemon::evos_moves::load_mon_data_split(gb).await;
    if !party {
        let level = gb.r8(W_LOADED_MON + 3); // wLoadedMonBoxLevel
        gb.w8(W_LOADED_MON_LEVEL, level);
    }
    let level = gb.r8(W_LOADED_MON_LEVEL);
    crate::engine::battle::core::print_level(gb, hl.wrapping_add(20 + 8), level);
    gb.w8(W_NAMED_OBJECT_INDEX, species);
    Ok(())
}

/// `PRICEDITEMLISTMENU` (`wListMenuID`: kupno i sprzedaż w sklepie).
pub const PRICEDITEMLISTMENU: u8 = 2;
/// `hItemPrice` (3 bajty BCD).
const H_ITEM_PRICE: u16 = 0xFF8B;
/// `hHalveItemPrices` (≠ 0: połowa ceny przy sprzedaży).
pub const H_HALVE_ITEM_PRICES: u16 = 0xFF8E;

/// Wybór ilości (×01 … `wMaxItemQuantity`, góra/dół z zawijaniem) w ramce w (15, 9), a w sklepie
/// (`PRICEDITEMLISTMENU`) w (7, 9) z ceną razy ilość (połowa przy sprzedaży) w `hMoney`; `true` = A (ilość
/// w `wItemQuantity`), `false` = B.
///
/// # Źródło asm
/// `home/list_menu.asm` → `DisplayChooseQuantityMenu` (`.drawTextBox`, `.printInitialQuantity`,
/// `.waitForKeyPressLoop`, `.incrementQuantity`, `.decrementQuantity`, `.handleNewQuantity`, `.printPrice`,
/// `.addLoop` z `AddBCDPredef`, `DivideBCDPredef3` przy `hHalveItemPrices`, `.skipHalvingPrice`, `.printQuantity`,
/// `.buttonAPressed`, `.buttonBPressed`), `InitialQuantityText`, `SpacesBetweenQuantityAndPriceText`.
///
/// # Zgodność ze sprzętem
/// Pętla oczekiwania nie ma `DelayFrame` — `JoypadLowSensitivity` czyta przyciski wiele razy na klatkę, a nowe
/// wciśnięcie (`hJoyPressed`) widać w pierwszym odczycie po przerwaniu `VBlank`, a kolejne odczyty w tej samej klatce je
/// zerują — port czyta dwa razy na klatkę.
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn display_choose_quantity_menu(gb: &mut Gb) -> GameResult<bool> {
    use crate::home::print_num::LEADING_ZEROES;
    use crate::hw::PAD_UP;
    let priced = gb.wram.list_menu_id == PRICEDITEMLISTMENU;
    let (corner, width, start) = if priced {
        (coord(7, 9), 11, coord(8, 10))
    } else {
        (coord(15, 9), 3, coord(16, 10))
    };
    crate::home::text::text_box_border(gb, corner, 1, width);
    let mut text = gb.data.text.encode("×01").unwrap_or_default();
    text.push(ch::TERMINATOR);
    place_string(gb, Src::Bytes(std::rc::Rc::from(text), 0), start).await?;
    gb.wram.item_quantity = 0;
    let mut step: i8 = 1;
    loop {
        if step > 0 {
            // .incrementQuantity
            let quantity = gb.wram.item_quantity.wrapping_add(1);
            gb.wram.item_quantity = if quantity == gb.r8(W_MAX_ITEM_QUANTITY).wrapping_add(1) {
                1
            } else {
                quantity
            };
        } else if step < 0 {
            // .decrementQuantity
            let quantity = gb.wram.item_quantity.wrapping_sub(1);
            gb.wram.item_quantity = if quantity == 0 {
                gb.r8(W_MAX_ITEM_QUANTITY)
            } else {
                quantity
            };
        }
        if step != 0 {
            // .handleNewQuantity → .printPrice → .printQuantity
            let at = if priced {
                print_price(gb).await?;
                coord(9, 10)
            } else {
                coord(17, 10)
            };
            let value = u32::from(gb.wram.item_quantity);
            crate::home::print_num::print_number(gb, at, value, 2, LEADING_ZEROES);
        }
        // .waitForKeyPressLoop
        crate::home::joypad2::joypad_low_sensitivity(gb).await?;
        let pressed = gb.hram.joy_pressed;
        if pressed & PAD_A != 0 {
            gb.w8(W_MENU_ITEM_TO_SWAP, 0);
            return Ok(true);
        }
        if pressed & PAD_B != 0 {
            gb.w8(W_MENU_ITEM_TO_SWAP, 0);
            return Ok(false);
        }
        step = if pressed & PAD_UP != 0 {
            1
        } else if pressed & PAD_DOWN != 0 {
            -1
        } else {
            crate::home::joypad2::joypad_low_sensitivity(gb).await?; // kolejne obroty w tej samej klatce
            crate::home::vblank::delay_frame(gb).await;
            0
        };
    }
}

/// `DisplayChooseQuantityMenu.printPrice`: `hMoney` = `hItemPrice` × `wItemQuantity` (dodawanie BCD), połowa przy
/// `hHalveItemPrices`, napis od (12, 10): sześć spacji i cena z `¥`.
async fn print_price(gb: &mut Gb) -> GameResult {
    use crate::engine::math::bcd::{H_DIVIDE_BCD_DIVISOR, H_MONEY, add_bcd, divide_bcd};
    gb.copy_bytes_to(H_MONEY, &[0, 0, 0]);
    for i in 0..gb.wram.item_quantity {
        add_loop_vblank(gb, i).await;
        add_bcd(gb, H_MONEY + 2, H_ITEM_PRICE + 2, 3);
    }
    if gb.r8(H_HALVE_ITEM_PRICES) != 0 {
        gb.copy_bytes_to(H_DIVIDE_BCD_DIVISOR, &[0, 0, 2]);
        divide_bcd(gb);
        let quotient = [
            gb.r8(H_DIVIDE_BCD_DIVISOR),
            gb.r8(H_DIVIDE_BCD_DIVISOR + 1),
            gb.r8(H_DIVIDE_BCD_DIVISOR + 2),
        ];
        gb.copy_bytes_to(H_MONEY, &quotient);
    }
    let mut spaces = gb.data.text.encode("      ").unwrap_or_default();
    spaces.push(ch::TERMINATOR);
    place_string(gb, Src::Bytes(std::rc::Rc::from(spaces), 0), coord(12, 10)).await?;
    crate::home::print_bcd::print_bcd_number(gb, H_MONEY, coord(12, 10), 3 | 0x80 | 0x20).await?;
    Ok(())
}

/// Etykiety kodu jednego obrotu `.addLoop` (`predef AddBCDPredef`).
const ADD_LOOP_LABELS: [&str; 5] = [
    "DisplayChooseQuantityMenu.addLoop",
    "Predef",
    "GetPredefPointer",
    "GetPredefRegisters",
    "AddBCD",
];
/// Obroty `.addLoop` na klatkę w grze (≈ 960 cykli na obrót z `Predef`, 70 224 cykle na klatkę).
const ADD_LOOP_TURNS_PER_FRAME: u8 = 73;

/// VBlank przed obrotem `i` pętli `.addLoop` (cena razy ilość — przy dużej ilości pętla trwa ponad klatkę): w testach
/// z wyroczni `# pc` (etykiety [`ADD_LOOP_LABELS`]), w grze co [`ADD_LOOP_TURNS_PER_FRAME`] obrotów (ETAP R27).
async fn add_loop_vblank(gb: &mut Gb, i: u8) {
    if gb.vblank_labels.is_none() {
        if i % ADD_LOOP_TURNS_PER_FRAME == ADD_LOOP_TURNS_PER_FRAME - 1 {
            crate::home::vblank::vblank_interrupt(gb).await;
        }
        return;
    }
    let hit = crate::home::update_sprites::oracle(gb).is_some_and(|(label, ..)| {
        ADD_LOOP_LABELS
            .iter()
            .any(|x| label == *x || label.strip_prefix(x).is_some_and(|rest| rest.starts_with('.')))
    });
    if hit {
        crate::home::update_sprites::work_vblank(gb, false).await;
    }
}

/// Wyjście z menu listy bez wyboru (B albo CANCEL).
///
/// # Źródło asm
/// `home/list_menu.asm` → `ExitListMenu` (`wMenuWatchMovingOutOfBounds = CANCELLED_MENU` — rejestr `a` z poprzedniego
/// zapisu, jak w asm).
pub fn exit_list_menu(gb: &mut Gb) {
    gb.w8(W_CHOSEN_MENU_ITEM, gb.wram.current_menu_item);
    gb.wram.menu_exit_method = CANCELLED_MENU;
    gb.wram.menu_watch_moving_out_of_bounds = CANCELLED_MENU;
    gb.hram.joy7 = 0;
    gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
    gb.w8(W_MENU_ITEM_TO_SWAP, 0);
}

/// Rysuje do 4 pozycji listy od `wListScrollOffset` (nazwa, cena przy `wPrintItemPrices`, ilość „×NN” poza
/// przedmiotami kluczowymi w `ITEMLISTMENU`, ▷ przy przedmiocie do zamiany), CANCEL na końcu listy albo ▼ pod czwartą
/// pozycją.
///
/// # Źródło asm
/// `home/list_menu.asm` → `PrintListMenuEntries` (`ClearScreenArea` 9 × 14, `.loop`, `.placeNameString`,
/// `.skipPrintingItemPrice`, `.skipPrintingItemQuantity`, `.nextListEntry`, `.printCancelMenuItem`), `ListMenuCancelText`; `home/item.asm` →
/// `IsKeyItem`.
///
/// # Uproszczenia
/// Lista ruchów (`MOVESLISTMENU`) — w Pokémon Red używa jej tylko PP Up/Ether (własne menu ruchów).
///
/// # Errors
/// Soft reset z `PlaceString`.
pub async fn print_list_menu_entries(gb: &mut Gb) -> GameResult {
    clear_screen_area(gb, coord(5, 3), 9, 14);
    let scroll = gb.r8(W_LIST_SCROLL_OFFSET);
    let items = gb.wram.list_menu_id == ITEMLISTMENU;
    let stride = if items { 2 } else { 1 };
    let mut de = list_pointer(gb)
        .wrapping_add(1)
        .wrapping_add(u16::from(scroll) * stride);
    let mut hl = coord(6, 4);
    let mut c = scroll.wrapping_mul(u8::try_from(stride).unwrap_or(2));
    for b in (1..=4_u8).rev() {
        gb.wram.which_pokemon = b;
        let item = gb.r8(de);
        gb.w8(W_NAMED_OBJECT_INDEX, item);
        if item == 0xFF {
            let mut cancel = gb.data.text.encode("CANCEL").unwrap_or_default();
            cancel.push(ch::TERMINATOR);
            place_string(gb, Src::Bytes(std::rc::Rc::from(cancel), 0), hl).await?;
            return Ok(());
        }
        if gb.wram.list_menu_id == PCPOKEMONLISTMENU {
            print_pokemon_entry(gb, hl, b).await?;
            de = de.wrapping_add(1);
            hl = hl.wrapping_add(40);
            continue;
        }
        // Wyrocznie VBlank w pracy jednego wpisu: rozstrzyga `wWhichPokemon` (= `b`) z trace'u.
        let allow = crate::home::update_sprites::expected_column(gb, "wWhichPokemon")
            .is_none_or(|want| want == u32::from(b));
        crate::home::names::get_item_name_split(gb, allow).await;
        place_string(gb, Src::Ram(W_NAME_BUFFER), hl).await?;
        if gb.r8(W_PRINT_ITEM_PRICES) != 0 {
            // Cena wiersz niżej, 5 kolumn w prawo (`GetItemPrice` z `wCurItem`).
            gb.w8(W_CUR_ITEM, item);
            crate::home::item::get_item_price(gb);
            crate::home::print_bcd::print_bcd_number(
                gb,
                H_ITEM_PRICE,
                hl.wrapping_add(20 + 5),
                3 | 0x80 | 0x20,
            )
            .await?;
        }
        de = de.wrapping_add(1);
        if !items {
            c = c.wrapping_add(1);
            hl = hl.wrapping_add(40);
            continue;
        }
        gb.w8(W_CUR_ITEM, item);
        crate::home::item::is_key_item_split(gb, allow).await;
        if gb.r8(crate::ram::W_IS_KEY_ITEM) == 0 {
            let at = hl.wrapping_add(20 + 8);
            poke(gb, at, ch::TIMES);
            let quantity = gb.r8(de);
            gb.w8(W_MAX_ITEM_QUANTITY, quantity);
            gb.w8(W_TEMP_BYTE_VALUE, quantity);
            crate::home::print_num::print_number_oracle(gb, at.wrapping_add(1), u32::from(quantity), 2, 0)
                .await;
            gb.w8(W_NAMED_OBJECT_INDEX, item);
        }
        de = de.wrapping_add(1);
        c = c.wrapping_add(2);
        let swap = gb.r8(W_MENU_ITEM_TO_SWAP);
        if swap != 0 && swap.wrapping_mul(2) == c {
            poke(gb, hl.wrapping_sub(1), ch::UNFILLED_ARROW);
        }
        hl = hl.wrapping_add(40);
    }
    poke(gb, hl.wrapping_sub(8), ch::DOWN_ARROW);
    Ok(())
}
