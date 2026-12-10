//! `engine/items/get_bag_item_quantity.asm`: `GetQuantityOfItemInBag` (ETAP R26).

use crate::mem::Gb;

/// Liczba sztuk przedmiotu `item` w plecaku (0, gdy go nie ma).
///
/// # Źródło asm
/// `engine/items/get_bag_item_quantity.asm` → `GetQuantityOfItemInBag` (`.loop` po parach od `wNumBagItems + 1`
/// do `$FF`, `.notInBag`).
///
/// # Zgodność ze sprzętem
/// Jak w asm: liczba pozycji (`wNumBagItems`) nie jest sprawdzana — koniec listy wyznacza `$FF`.
///
/// # Uproszczenia
/// Brak.
#[must_use]
pub fn get_quantity_of_item_in_bag(gb: &Gb, item: u8) -> u8 {
    let pairs = gb.wram.bag_items.chunks(2);
    for pair in pairs {
        match *pair {
            [0xFF, ..] | [] => break,
            [id, quantity] if id == item => return quantity,
            _ => {}
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::{DivModel, tests::test_data};
    use std::rc::Rc;

    #[test]
    fn ilosc_przedmiotu_do_konca_listy() {
        let mut gb = Gb::after_init(Rc::default(), Rc::new(test_data()), DivModel::default());
        gb.wram.bag_items[..7].copy_from_slice(&[0x14, 3, 0x46, 1, 0xFF, 0x04, 5]);
        assert_eq!(get_quantity_of_item_in_bag(&gb, 0x46), 1);
        assert_eq!(get_quantity_of_item_in_bag(&gb, 0x14), 3);
        // Za `$FF` lista się kończy.
        assert_eq!(get_quantity_of_item_in_bag(&gb, 0x04), 0);
        assert!(crate::home::map_objects::is_item_in_bag(&gb, 0x46));
    }
}
