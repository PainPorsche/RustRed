//! `engine/menus/swap_items.asm`: zamiana pozycji listy przedmiotów klawiszem SELECT (ETAP R20).

use crate::home::delay::delay_frames;
use crate::home::list_menu::ITEMLISTMENU;
use crate::mem::Gb;
use crate::ram::{
    H_SWAP_ITEM_ID, H_SWAP_ITEM_QUANTITY, W_LIST_COUNT, W_LIST_POINTER, W_LIST_SCROLL_OFFSET,
    W_MENU_ITEM_TO_SWAP,
};

/// Pierwsze SELECT zapamiętuje pozycję (`wMenuItemToSwap`, od 1), drugie zamienia pary przedmiotów; dwa takie same
/// przedmioty łączą się (do 99, reszta zostaje w pierwszej pozycji).
///
/// # Źródło asm
/// `engine/menus/swap_items.asm` → `HandleItemListSwapping` (`.swapItems`, `.swapSameItemType`,
/// `.combineItemSlots`, `.moveItemsUpLoop`, `.afterMovingItemsUp`, `.done`; `DelayFrames 20` po każdym SELECT).
///
/// # Zgodność ze sprzętem
/// Jak w asm: przy łączeniu `wMaxMenuItem` zmienia się tylko, gdy zostaje jedna pozycja, a `wMenuItemToSwap` jest
/// zmniejszane o 1 przed zamianą (indeks od 0).
pub async fn handle_item_list_swapping(gb: &mut Gb) {
    if gb.wram.list_menu_id != ITEMLISTMENU {
        return;
    }
    let list = u16::from_le_bytes([gb.r8(W_LIST_POINTER), gb.r8(W_LIST_POINTER + 1)]);
    let entries = list.wrapping_add(1);
    let current = gb
        .wram
        .current_menu_item
        .wrapping_add(gb.r8(W_LIST_SCROLL_OFFSET));
    let hl = entries.wrapping_add(u16::from(current) * 2);
    if gb.r8(hl) == 0xFF {
        return; // CANCEL
    }
    let first = gb.r8(W_MENU_ITEM_TO_SWAP);
    if first == 0 {
        gb.w8(W_MENU_ITEM_TO_SWAP, current.wrapping_add(1));
        delay_frames(gb, 20).await;
        return;
    }
    if first == current.wrapping_add(1) {
        return;
    }
    let first = first - 1;
    gb.w8(W_MENU_ITEM_TO_SWAP, first);
    delay_frames(gb, 20).await;
    let de = entries.wrapping_add(u16::from(first) * 2);
    let (id_first, id_second) = (gb.r8(de), gb.r8(hl));
    if id_first != id_second {
        let quantity_second = gb.r8(hl.wrapping_add(1));
        gb.w8(H_SWAP_ITEM_ID, id_second);
        gb.w8(H_SWAP_ITEM_QUANTITY, quantity_second);
        gb.w8(hl, id_first);
        let quantity_first = gb.r8(de.wrapping_add(1));
        gb.w8(hl.wrapping_add(1), quantity_first);
        gb.w8(de.wrapping_add(1), quantity_second);
        gb.w8(de, id_second);
        gb.w8(W_MENU_ITEM_TO_SWAP, 0);
        return;
    }
    // .swapSameItemType
    let sum = gb.r8(de.wrapping_add(1)).wrapping_add(gb.r8(hl.wrapping_add(1)));
    if sum >= 100 {
        gb.w8(de.wrapping_add(1), sum - 99);
        gb.w8(hl.wrapping_add(1), 99);
        gb.w8(W_MENU_ITEM_TO_SWAP, 0);
        return;
    }
    // .combineItemSlots
    gb.w8(hl.wrapping_add(1), sum);
    let count = gb.r8(list).wrapping_sub(1);
    gb.w8(list, count);
    gb.w8(W_LIST_COUNT, count);
    if count == 1 {
        gb.wram.max_menu_item = 1;
    }
    // .moveItemsUpLoop
    let mut to = de;
    let mut from = de.wrapping_add(2);
    for _ in 0..100 {
        let id = gb.r8(from);
        gb.w8(to, id);
        if id == 0xFF {
            break;
        }
        let quantity = gb.r8(from.wrapping_add(1));
        gb.w8(to.wrapping_add(1), quantity);
        from = from.wrapping_add(2);
        to = to.wrapping_add(2);
    }
    gb.w8(W_LIST_SCROLL_OFFSET, 0);
    gb.wram.current_menu_item = 0;
    gb.w8(W_MENU_ITEM_TO_SWAP, 0);
}
