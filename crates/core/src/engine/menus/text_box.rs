//! `engine/menus/text_box.asm`: `DisplayTextBoxID_` dla ramek z tabel (ETAP R9a).

use crate::exec::GameResult;
use crate::home::text::{Src, coord, place_string, text_box_border};
use crate::hw::BIT_NO_TEXT_DELAY;
use crate::mem::Gb;

/// Rysuje ramkę `wTextBoxID` z `TextBoxCoordTable` albo ramkę z napisem z `TextBoxTextAndCoordTable`.
///
/// # Źródło asm
/// `home/textbox.asm` → `DisplayTextBoxID`; `engine/menus/text_box.asm` → `DisplayTextBoxID_` (`.coordTableMatch`,
/// `.textAndCoordTableMatch`: `PlaceString` z `BIT_NO_TEXT_DELAY`, potem `UpdateSprites`), `GetTextBoxIDCoords`.
///
/// # Uproszczenia
/// `TWO_OPTION_MENU` jest w osobnej procedurze portu ([`crate::home::yes_no::display_two_option_menu`]);
/// `TextBoxFunctionTable`: [`display_money_box`], [`do_buy_sell_quit_menu`] (ETAP R27),
/// [`display_field_move_mon_menu`]; nieobsługiwane id nic nie rysuje (jak brak dopasowania w asm).
///
/// # Errors
/// Soft reset z `PlaceString`.
pub async fn display_text_box_id(gb: &mut Gb) -> GameResult {
    display_text_box_id_split(gb, false).await
}

/// [`display_text_box_id`]; przy `split` `UpdateSprites` po napisie może przerwać VBlank (wyrocznia w testach, D57
/// w grze — ramki sklepu, ETAP R27).
async fn display_text_box_id_split(gb: &mut Gb, split: bool) -> GameResult {
    let id = gb.wram.text_box_id;
    if id == crate::engine::menus::start_sub_menus::FIELD_MOVE_MON_MENU {
        return display_field_move_mon_menu(gb).await;
    }
    if id == MONEY_BOX {
        return display_money_box(gb).await;
    }
    if id == BUY_SELL_QUIT_MENU {
        return do_buy_sell_quit_menu(gb).await;
    }
    let Some(text_box) = gb.data.text.text_boxes.iter().find(|b| b.id == id).cloned() else {
        return Ok(());
    };
    let [x1, y1, x2, y2] = text_box.corners;
    let width = x2.wrapping_sub(x1).wrapping_sub(1);
    let height = y2.wrapping_sub(y1).wrapping_sub(1);
    text_box_border(gb, coord(x1, y1), height, width);
    if let Some((text, x, y)) = text_box.text {
        let saved = gb.wram.status_flags5;
        gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
        place_string(gb, Src::Text(text, 0), coord(x, y)).await?;
        gb.wram.status_flags5 = saved;
        if split {
            crate::home::update_sprites::update_sprites_split(gb).await;
        } else {
            crate::home::update_sprites::update_sprites(gb);
        }
    }
    Ok(())
}

/// `MONEY_BOX` (`wTextBoxID`, `TextBoxFunctionTable`).
pub const MONEY_BOX: u8 = 0x13;
/// `BUY_SELL_QUIT_MENU` (`wTextBoxID`, `TextBoxFunctionTable`).
pub const BUY_SELL_QUIT_MENU: u8 = 0x15;
/// `MONEY_BOX_TEMPLATE` (`TextBoxTextAndCoordTable`: ramka 11,0–19,2 z „MONEY”).
const MONEY_BOX_TEMPLATE: u8 = 0x0F;
/// `BUY_SELL_QUIT_MENU_TEMPLATE` (`TextBoxTextAndCoordTable`: ramka 0,0–10,6 z „BUY / SELL / QUIT”).
const BUY_SELL_QUIT_MENU_TEMPLATE: u8 = 0x0E;
/// `wChosenMenuItem` ($D12D).
const W_CHOSEN_MENU_ITEM: u16 = 0xD12D;

/// Ramka „MONEY” z pieniędzmi gracza (`¥` i do 6 cyfr bez zer wiodących) w prawym górnym rogu.
///
/// # Źródło asm
/// `engine/menus/text_box.asm` → `DisplayMoneyBox` (`BIT_NO_TEXT_DELAY`, `MONEY_BOX_TEMPLATE`, `ClearScreenArea`
/// 13,1 × 6, `PrintBCDNumber` `wPlayerMoney` z `LEADING_ZEROES | MONEY_SIGN`).
///
/// # Errors
/// Soft reset z `PlaceString`.
pub async fn display_money_box(gb: &mut Gb) -> GameResult {
    gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
    gb.wram.text_box_id = MONEY_BOX_TEMPLATE;
    Box::pin(display_text_box_id_split(gb, true)).await?;
    crate::home::text::clear_screen_area(gb, coord(13, 1), 1, 6);
    let money = Gb::address_of("wPlayerMoney").unwrap_or(0xD347);
    crate::home::print_bcd::print_bcd_number(gb, money, coord(12, 1), 3 | 0x80 | 0x20).await?;
    gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
    Ok(())
}

/// Menu „BUY / SELL / QUIT” sklepu: `wMenuExitMethod` = `CHOSE_MENU_ITEM` (BUY, SELL) albo `CANCELLED_MENU`
/// (QUIT, B), `wChosenMenuItem` = pozycja kursora.
///
/// # Źródło asm
/// `engine/menus/text_box.asm` → `DoBuySellQuitMenu` (`.pressedA`, `.quit`).
///
/// # Errors
/// Soft reset z `HandleMenuInput`.
pub async fn do_buy_sell_quit_menu(gb: &mut Gb) -> GameResult {
    use crate::hw::{PAD_A, PAD_B};
    gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
    gb.w8(W_CHOSEN_MENU_ITEM, 0);
    gb.wram.text_box_id = BUY_SELL_QUIT_MENU_TEMPLATE;
    Box::pin(display_text_box_id_split(gb, true)).await?;
    gb.wram.menu_watched_keys = PAD_A | PAD_B;
    gb.wram.max_menu_item = 2;
    gb.wram.top_menu_item_y = 1;
    gb.wram.top_menu_item_x = 1;
    gb.wram.current_menu_item = 0;
    gb.wram.last_menu_item = 0;
    gb.wram.menu_watch_moving_out_of_bounds = 0;
    gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
    let keys = crate::home::window::handle_menu_input(gb).await?;
    crate::home::window::place_unfilled_arrow_menu_cursor(gb);
    let item = gb.wram.current_menu_item;
    gb.w8(W_CHOSEN_MENU_ITEM, item);
    gb.wram.menu_exit_method = if keys & PAD_A != 0 && item != gb.wram.max_menu_item {
        1 // CHOSE_MENU_ITEM
    } else {
        2 // CANCELLED_MENU
    };
    Ok(())
}

/// `FieldMoveDisplayData`: (numer ruchu, numer nazwy w `FieldMoveNames`, kolumna przed pierwszą literą nazwy).
const FIELD_MOVE_DISPLAY_DATA: [(u8, u8, u8); 9] = [
    (0x0F, 1, 0x0C), // CUT
    (0x13, 2, 0x0C), // FLY
    (0xB4, 3, 0x0C), // ANIM_B4 (nieużywany)
    (0x39, 4, 0x0C), // SURF
    (0x46, 5, 0x0A), // STRENGTH
    (0x94, 6, 0x0C), // FLASH
    (0x5B, 7, 0x0C), // DIG
    (0x64, 8, 0x0A), // TELEPORT
    (0x87, 9, 0x08), // SOFTBOILED
];
/// `FieldMoveNames` (indeks = numer nazwy − 1).
const FIELD_MOVE_NAMES: [&str; 9] = [
    "CUT",
    "FLY",
    "",
    "SURF",
    "STRENGTH",
    "FLASH",
    "DIG",
    "TELEPORT",
    "SOFTBOILED",
];

/// Podmenu Pokémona w menu drużyny z menu START: ramka od dołu ekranu, nazwy ruchów pola (po dwa wiersze w górę na
/// każdy) i „STATS / SWITCH / CANCEL”; kolumna kursora do `hFieldMoveMonMenuTopMenuItemX`.
///
/// # Źródło asm
/// `engine/menus/text_box.asm` → `DisplayFieldMoveMonMenu` (`.fieldMovesExist`, `.textBoxHeightLoop`,
/// `.calcFirstFieldMoveYLoop`, `.printNamesLoop`, `.donePrintingNames`), `GetMonFieldMoves`, `PokemonMenuEntries`;
/// `data/moves/field_moves.asm`, `data/moves/field_move_names.asm`.
///
/// # Zgodność ze sprzętem
/// `PlaceString` bez `BIT_NO_TEXT_DELAY` (litery bez opóźnienia, bo poza `PrintText`).
///
/// # Errors
/// Soft reset z `PlaceString`.
pub async fn display_field_move_mon_menu(gb: &mut Gb) -> GameResult {
    use crate::ram::{
        H_FIELD_MOVE_MON_MENU_TOP_MENU_ITEM_X, W_FIELD_MOVES, W_FIELD_MOVES_LEFTMOST_X_COORD,
        W_NUM_FIELD_MOVES,
    };
    gb.fill_mem(W_FIELD_MOVES, 5, 0);
    gb.w8(W_FIELD_MOVES_LEFTMOST_X_COORD, 12);
    get_mon_field_moves(gb);
    let count = gb.r8(W_NUM_FIELD_MOVES);
    let entries = encoded_lines(gb, &["STATS", "SWITCH", "CANCEL"]);
    if count == 0 {
        text_box_border(gb, coord(11, 11), 5, 7);
        crate::home::update_sprites::update_sprites(gb);
        gb.w8(H_FIELD_MOVE_MON_MENU_TOP_MENU_ITEM_X, 12);
        place_string(gb, entries, coord(13, 12)).await?;
        return Ok(());
    }
    let left = gb.r8(W_FIELD_MOVES_LEFTMOST_X_COORD);
    let e = left.wrapping_sub(1);
    let rows = 2 * u16::from(count) + 1;
    let hl = coord(0, 11).wrapping_add(u16::from(e)).wrapping_sub(rows * 20);
    let b = 5_u8.wrapping_add(u8::try_from(rows).unwrap_or(0));
    text_box_border(gb, hl, b, 18_u8.wrapping_sub(e));
    crate::home::update_sprites::update_sprites(gb);
    let mut at = coord(0, 12)
        .wrapping_add(u16::from(left) + 1)
        .wrapping_sub(u16::from(count) * 40);
    gb.w8(W_NUM_FIELD_MOVES, 0);
    for i in 0..4_u16 {
        let index = gb.r8(W_FIELD_MOVES + i);
        if index == 0 {
            break;
        }
        let name = FIELD_MOVE_NAMES
            .get(usize::from(index.wrapping_sub(1)))
            .copied()
            .unwrap_or("");
        let src = encoded_lines(gb, &[name]);
        place_string(gb, src, at).await?;
        at = at.wrapping_add(40);
    }
    gb.w8(H_FIELD_MOVE_MON_MENU_TOP_MENU_ITEM_X, left);
    place_string(gb, entries, coord(0, 12).wrapping_add(u16::from(left) + 1)).await?;
    Ok(())
}

/// Ruchy pola Pokémona `wWhichPokemon` z drużyny do `wFieldMoves` (numery nazw), ich liczba i najmniejsza kolumna.
///
/// # Źródło asm
/// `engine/menus/text_box.asm` → `GetMonFieldMoves` (`.nextMove`, `.fieldMoveLoop`, `.foundFieldMove`).
fn get_mon_field_moves(gb: &mut Gb) {
    use crate::ram::{
        W_FIELD_MOVES, W_FIELD_MOVES_LEFTMOST_X_COORD, W_LAST_FIELD_MOVE_ID, W_NUM_FIELD_MOVES, W_PARTY_MONS,
    };
    let moves = W_PARTY_MONS + u16::from(gb.wram.which_pokemon) * 44 + 8;
    let mut out = W_FIELD_MOVES;
    for i in 0..4_u16 {
        let id = gb.r8(moves + i);
        if id == 0 {
            break;
        }
        let Some(&(_, name, column)) = FIELD_MOVE_DISPLAY_DATA.iter().find(|(m, ..)| *m == id) else {
            continue;
        };
        gb.w8(W_LAST_FIELD_MOVE_ID, id);
        gb.w8(out, name);
        out = out.wrapping_add(1);
        let count = gb.r8(W_NUM_FIELD_MOVES).wrapping_add(1);
        gb.w8(W_NUM_FIELD_MOVES, count);
        if column <= gb.r8(W_FIELD_MOVES_LEFTMOST_X_COORD) {
            gb.w8(W_FIELD_MOVES_LEFTMOST_X_COORD, column);
        }
    }
}

/// Wiersze w znakach gry rozdzielone `<NEXT>`, zakończone `@`.
fn encoded_lines(gb: &Gb, lines: &[&str]) -> Src {
    let mut bytes = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            bytes.push(crate::hw::ch::NEXT);
        }
        bytes.extend(gb.data.text.encode(line).unwrap_or_default());
    }
    bytes.push(crate::hw::ch::TERMINATOR);
    Src::Bytes(std::rc::Rc::from(bytes), 0)
}
