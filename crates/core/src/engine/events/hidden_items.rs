//! `engine/events/hidden_items.asm`: ukryte przedmioty i monety (ETAP R37).

use crate::engine::items::get_bag_item_quantity::get_quantity_of_item_in_bag;
use crate::engine::math::bcd::add_bcd;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound, wait_for_sound_to_finish, wait_for_sound_to_finish_oracle};
use crate::home::give::give_item;
use crate::home::text::{print_text, wait_for_text_scroll_button_press};
use crate::home::text_script::print_predef_text_id;
use crate::home::window::enable_auto_text_box_drawing;
use crate::mem::Gb;
use crate::ram::{
    H_COINS, H_UNUSED_COINS_BYTE, W_HIDDEN_EVENT_FUNCTION_ARGUMENT, W_HIDDEN_ITEM_OR_COINS_INDEX,
    W_NAMED_OBJECT_INDEX, W_OBTAINED_HIDDEN_COINS_FLAGS, W_OBTAINED_HIDDEN_ITEMS_FLAGS, W_PLAYER_COINS,
};

/// `COIN_CASE`.
const COIN_CASE: u8 = 0x45;
/// `COIN` — argument `HiddenCoins` to `COIN` + liczba monet.
const COIN: u8 = 0x3B;

/// Ukryty przedmiot przed graczem: raz zebrany nie pojawia się ponownie.
///
/// # Źródło asm
/// `engine/events/hidden_items.asm` → `HiddenItems` (`tx_pre_jump FoundHiddenItemText`).
///
/// # Errors
/// Soft reset w tekście.
pub async fn hidden_items(gb: &mut Gb) -> GameResult {
    let data = gb.data.clone();
    let index = find_hidden_item_or_coins_index(gb, &data.overworld.hidden_item_coords);
    gb.w8(W_HIDDEN_ITEM_OR_COINS_INDEX, index);
    if flag(gb, W_OBTAINED_HIDDEN_ITEMS_FLAGS, index) {
        return Ok(());
    }
    enable_auto_text_box_drawing(gb);
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 1;
    let item = gb.r8(W_HIDDEN_EVENT_FUNCTION_ARGUMENT);
    gb.w8(W_NAMED_OBJECT_INDEX, item);
    crate::home::names::get_item_name(gb);
    print_predef(gb, "FoundHiddenItemText").await
}

/// Część `text_asm` tekstu „found X!”: przedmiot do plecaka, flaga i dźwięk; przy pełnym plecaku po przycisku
/// „no more room for other items!”.
///
/// # Źródło asm
/// `engine/events/hidden_items.asm` → `FoundHiddenItemText` (`.bagFull`), `HiddenItemBagFullText`.
///
/// # Errors
/// Soft reset w tekście.
pub async fn found_hidden_item_text(gb: &mut Gb) -> GameResult {
    let item = gb.r8(W_HIDDEN_EVENT_FUNCTION_ARGUMENT);
    if give_item(gb, item, 1).await {
        let index = gb.r8(W_HIDDEN_ITEM_OR_COINS_INDEX);
        set_flag(gb, W_OBTAINED_HIDDEN_ITEMS_FLAGS, index);
        wait_for_sound_to_finish(gb).await;
        play_sound(gb, Sfx::GetItem2);
        wait_for_sound_to_finish_oracle(gb).await;
        return Ok(());
    }
    wait_for_text_scroll_button_press(gb).await?;
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 0;
    let src = far_text(gb, &["_HiddenItemBagFullText"]);
    Box::pin(print_text(gb, src)).await
}

/// Ukryte monety (z `COIN CASE` w plecaku): 10, 20 albo 100 sztuk; przy 9999 monetach „Oops! Dropped some coins!”.
///
/// # Źródło asm
/// `engine/events/hidden_items.asm` → `HiddenCoins` (`.bcd10`, `.bcd20`, `.bcd100`, `.bcdDone`, `.roomInCoinCase`,
/// `.done`), `FoundHiddenCoinsText`, `DroppedHiddenCoinsText`.
///
/// # Zgodność ze sprzętem
/// 40 monet daje 20 (literówka w oryginale, `.bcd40` nigdy nie użyte).
///
/// # Errors
/// Soft reset w tekście.
pub async fn hidden_coins(gb: &mut Gb) -> GameResult {
    if get_quantity_of_item_in_bag(gb, COIN_CASE) == 0 {
        return Ok(());
    }
    let data = gb.data.clone();
    let index = find_hidden_item_or_coins_index(gb, &data.overworld.hidden_coin_coords);
    gb.w8(W_HIDDEN_ITEM_OR_COINS_INDEX, index);
    if flag(gb, W_OBTAINED_HIDDEN_COINS_FLAGS, index) {
        return Ok(());
    }
    gb.w8(H_UNUSED_COINS_BYTE, 0);
    let coins = match gb.r8(W_HIDDEN_EVENT_FUNCTION_ARGUMENT).wrapping_sub(COIN) {
        10 => [0x00, 0x10],
        20 | 40 => [0x00, 0x20],
        _ => [0x01, 0x00],
    };
    gb.copy_bytes_to(H_COINS, &coins);
    add_bcd(gb, W_PLAYER_COINS + 1, H_COINS + 1, 2);
    set_flag(gb, W_OBTAINED_HIDDEN_COINS_FLAGS, index);
    enable_auto_text_box_drawing(gb);
    let text = if gb.wram.player_coins == [0x99, 0x99] {
        "DroppedHiddenCoinsText"
    } else {
        "FoundHiddenCoinsText"
    };
    print_predef(gb, text).await
}

/// `PrintPredefTextID` tekstu `label`.
async fn print_predef(gb: &mut Gb, label: &str) -> GameResult {
    match gb.data.text.predef_id(label) {
        Some(id) => print_predef_text_id(gb, id).await,
        None => Ok(()),
    }
}

/// Numer wpisu tabeli `coords` (mapa, Y, X) dla `wCurMap`, `wHiddenEventY` i `wHiddenEventX`; `$FF`, gdy go nie ma.
///
/// # Źródło asm
/// `engine/events/hidden_items.asm` → `FindHiddenItemOrCoinsIndex`.
fn find_hidden_item_or_coins_index(gb: &Gb, coords: &[[u8; 3]]) -> u8 {
    let want = [
        gb.wram.cur_map,
        gb.wram.options_cancel_cursor_x, // wHiddenEventY
        gb.wram.hidden_event_x,
    ];
    coords
        .iter()
        .position(|entry| *entry == want)
        .and_then(|i| u8::try_from(i).ok())
        .unwrap_or(0xFF)
}

/// `FlagActionPredef` z `FLAG_TEST`.
#[must_use]
pub fn flag(gb: &Gb, flags: u16, index: u8) -> bool {
    gb.r8(flags + u16::from(index >> 3)) & (1 << (index & 7)) != 0
}

/// `FlagActionPredef` z `FLAG_SET`.
fn set_flag(gb: &mut Gb, flags: u16, index: u8) {
    let at = flags + u16::from(index >> 3);
    gb.w8(at, gb.r8(at) | 1 << (index & 7));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec::{Step, Task};
    use crate::mem::{DivModel, tests::test_data};
    use std::rc::Rc;

    /// Gra z jednym wpisem tabel na mapie 7, w polu (3, 4), z `COIN CASE` w plecaku.
    fn gb(argument: u8) -> Gb {
        let mut data = test_data();
        data.overworld.hidden_item_coords = vec![[7, 9, 9], [7, 4, 3]];
        data.overworld.hidden_coin_coords = vec![[7, 4, 3]];
        let mut gb = Gb::after_init(Rc::default(), Rc::new(data), DivModel::default());
        gb.wram.cur_map = 7;
        gb.wram.options_cancel_cursor_x = 4;
        gb.wram.hidden_event_x = 3;
        gb.wram.bag_items[..3].copy_from_slice(&[COIN_CASE, 1, 0xFF]);
        gb.w8(W_HIDDEN_EVENT_FUNCTION_ARGUMENT, argument);
        gb
    }

    #[test]
    fn numer_wpisu_po_mapie_y_x() {
        let gb = gb(0);
        let data = gb.data.clone();
        assert_eq!(
            find_hidden_item_or_coins_index(&gb, &data.overworld.hidden_item_coords),
            1
        );
        assert_eq!(find_hidden_item_or_coins_index(&gb, &[[7, 3, 4]]), 0xFF);
    }

    #[test]
    fn monety_raz_i_czterdziesci_jako_dwadziescia() {
        for (argument, coins) in [(10, [0, 0x10]), (20, [0, 0x20]), (40, [0, 0x20]), (100, [1, 0])] {
            let mut gb = gb(COIN + argument);
            let mut task = Task::new(async {
                hidden_coins(&mut gb).await?;
                // `wHiddenItemOrCoinsIndex` to ten sam bajt co X; `CheckForHiddenEvent` wpisuje go przy każdym A.
                gb.wram.hidden_event_x = 3;
                hidden_coins(&mut gb).await // drugi raz: flaga, bez monet
            });
            assert_eq!(task.step(), Step::Finished(Ok(())));
            drop(task);
            assert_eq!(gb.wram.player_coins, coins, "{argument}");
        }
        // Bez COIN CASE nic się nie dzieje.
        let mut gb = gb(COIN + 10);
        gb.wram.bag_items[0] = 0xFF;
        let mut task = Task::new(hidden_coins(&mut gb));
        assert_eq!(task.step(), Step::Finished(Ok(())));
        drop(task);
        assert_eq!(gb.wram.player_coins, [0, 0]);
    }
}
