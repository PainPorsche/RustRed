//! `engine/items/inventory.asm`: `AddItemToInventory_` (ETAP R7b), `RemoveItemFromInventory_` (ETAP R20).

use crate::hw::{BAG_ITEM_CAPACITY, PC_ITEM_CAPACITY};
use crate::mem::Gb;

/// Dokąd trafia przedmiot w [`add_item_to_inventory`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inventory {
    /// Plecak (`wNumBagItems`).
    Bag,
    /// PC (`wNumBoxItems`).
    Box,
}

/// Dodaje `wItemQuantity` sztuk przedmiotu `wCurItem` do plecaka albo PC; `true` = się udało.
///
/// # Źródło asm
/// `home/inventory.asm` → `AddItemToInventory` (przełączenie banku); `engine/items/inventory.asm` →
/// `AddItemToInventory_` (pojemność `BAG_ITEM_CAPACITY`/`PC_ITEM_CAPACITY`, szukanie przedmiotu, dopisanie pary
/// z $FF na końcu, łączenie ilości do 99 i reszta w nowym miejscu).
///
/// # Zgodność ze sprzętem
/// Jak w asm: przy pełnej liście nadwyżka ponad 99 przepada, a `wItemQuantity` zostaje przywrócone.
///
/// # Uproszczenia
/// Brak.
pub fn add_item_to_inventory(gb: &mut Gb, inventory: Inventory) -> bool {
    let quantity = gb.wram.item_quantity;
    let item = gb.wram.cur_party_species; // wCurItem — ten sam bajt
    let (count, list, capacity): (&mut u8, &mut [u8], u8) = match inventory {
        Inventory::Bag => (
            &mut gb.wram.num_bag_items,
            &mut gb.wram.bag_items,
            BAG_ITEM_CAPACITY,
        ),
        Inventory::Box => (
            &mut gb.wram.num_box_items,
            &mut gb.wram.box_items,
            PC_ITEM_CAPACITY,
        ),
    };
    let mut add = quantity;
    let mut room = count.wrapping_sub(capacity) != 0; // `sub d` — zero, gdy lista pełna
    let mut index = 0_usize;
    let success = loop {
        // `.notAtEndOfInventory`: para (przedmiot, ilość) pod `index`, chyba że lista pusta albo koniec.
        let at_end = (*count == 0 && index == 0) || list.get(index).is_none_or(|b| *b == 0xFF);
        if at_end {
            // `.addNewItem`
            if !room {
                break false;
            }
            *count = count.wrapping_add(1);
            let slot = usize::from(*count).saturating_sub(1) * 2;
            for (offset, value) in [(0, item), (1, add), (2, 0xFF)] {
                if let Some(byte) = list.get_mut(slot + offset) {
                    *byte = value;
                }
            }
            break true;
        }
        if list.get(index) == Some(&item) {
            // `.increaseItemQuantity`
            let existing = list.get(index + 1).copied().unwrap_or(0);
            let total = existing.wrapping_add(add);
            if total < 100 {
                if let Some(byte) = list.get_mut(index + 1) {
                    *byte = total;
                }
                break true;
            }
            add = total - 99;
            if !room {
                break false;
            }
            if let Some(byte) = list.get_mut(index + 1) {
                *byte = 99;
            }
            room = count.wrapping_sub(capacity) != 0;
        }
        index += 2;
    };
    gb.wram.item_quantity = quantity;
    success
}

/// Zabiera `wItemQuantity` sztuk przedmiotu z pozycji `wWhichPokemon` listy pod `list` (`wNumBagItems` albo
/// `wNumBoxItems`); przy zerowej ilości pozycja znika, a pozycja menu listy wraca na początek.
///
/// # Źródło asm
/// `home/inventory.asm` → `RemoveItemFromInventory`; `engine/items/inventory.asm` → `RemoveItemFromInventory_`
/// (`wMaxItemQuantity` = nowa ilość, `.loop` przesuwa pary do `$FF`, zerowanie `wListScrollOffset`,
/// `wCurrentMenuItem`, `wBagSavedMenuItem`, `wSavedListScrollOffset`, `wListCount`, `wMaxMenuItem` przy ≥ 2).
///
/// # Zgodność ze sprzętem
/// Ilość odejmowana bez sprawdzenia (jak w asm: bajt się zawija).
pub fn remove_item_from_inventory(gb: &mut Gb, list: u16) {
    use crate::ram::{
        W_BAG_SAVED_MENU_ITEM, W_LIST_COUNT, W_LIST_SCROLL_OFFSET, W_MAX_ITEM_QUANTITY,
        W_SAVED_LIST_SCROLL_OFFSET,
    };
    let quantity_at = list
        .wrapping_add(2)
        .wrapping_add(u16::from(gb.wram.which_pokemon) * 2);
    let left = gb.r8(quantity_at).wrapping_sub(gb.wram.item_quantity);
    gb.w8(quantity_at, left);
    gb.w8(W_MAX_ITEM_QUANTITY, left);
    if left != 0 {
        return;
    }
    let mut hl = quantity_at.wrapping_sub(1);
    let mut de = hl.wrapping_add(2);
    // `.loop`: ograniczenie do długości torby/PC na wypadek braku `$FF`.
    for _ in 0..100 {
        let byte = gb.r8(de);
        de = de.wrapping_add(1);
        gb.w8(hl, byte);
        hl = hl.wrapping_add(1);
        if byte == 0xFF {
            break;
        }
    }
    gb.w8(W_LIST_SCROLL_OFFSET, 0);
    gb.wram.current_menu_item = 0;
    gb.w8(W_BAG_SAVED_MENU_ITEM, 0);
    gb.w8(W_SAVED_LIST_SCROLL_OFFSET, 0);
    let count = gb.r8(list).wrapping_sub(1);
    gb.w8(list, count);
    gb.w8(W_LIST_COUNT, count);
    if count >= 2 {
        gb.wram.max_menu_item = count;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::{DivModel, tests::test_data};
    use std::rc::Rc;

    fn gb() -> Gb {
        let mut gb = Gb::after_init(Rc::default(), Rc::new(test_data()), DivModel::default());
        gb.wram.box_items[0] = 0xFF;
        gb
    }

    #[test]
    fn mikstura_do_pustego_pc() {
        let mut gb = gb();
        gb.wram.cur_party_species = 20; // POTION
        gb.wram.item_quantity = 1;
        assert!(add_item_to_inventory(&mut gb, Inventory::Box));
        assert_eq!(gb.wram.num_box_items, 1);
        assert_eq!(gb.wram.box_items[..3], [20, 1, 0xFF]);
        // ten sam przedmiot: ilość rośnie
        gb.wram.item_quantity = 98;
        assert!(add_item_to_inventory(&mut gb, Inventory::Box));
        assert_eq!(gb.wram.box_items[..3], [20, 99, 0xFF]);
        // ponad 99: reszta w nowym miejscu
        gb.wram.item_quantity = 5;
        assert!(add_item_to_inventory(&mut gb, Inventory::Box));
        assert_eq!(gb.wram.num_box_items, 2);
        assert_eq!(gb.wram.box_items[..5], [20, 99, 20, 5, 0xFF]);
        assert_eq!(gb.wram.item_quantity, 5);
    }

    #[test]
    fn zabranie_ostatniej_sztuki_przesuwa_liste() {
        let mut gb = gb();
        gb.wram.num_bag_items = 3;
        gb.wram.bag_items[..7].copy_from_slice(&[20, 1, 11, 2, 4, 5, 0xFF]);
        gb.wram.which_pokemon = 1;
        gb.wram.item_quantity = 1;
        remove_item_from_inventory(&mut gb, crate::ram::W_NUM_BAG_ITEMS);
        assert_eq!(gb.wram.bag_items[..7], [20, 1, 11, 1, 4, 5, 0xFF]);
        remove_item_from_inventory(&mut gb, crate::ram::W_NUM_BAG_ITEMS);
        assert_eq!(gb.wram.num_bag_items, 2);
        assert_eq!(gb.wram.bag_items[..5], [20, 1, 4, 5, 0xFF]);
        assert_eq!(gb.r8(crate::ram::W_LIST_COUNT), 2);
        assert_eq!(gb.wram.max_menu_item, 2);
    }
}
