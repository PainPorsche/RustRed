//! `engine/items/inventory.asm`: `AddItemToInventory_` (ETAP R7b).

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
}
