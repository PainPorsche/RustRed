//! `home/give.asm`: `GiveItem` (ETAP R26 — paczka Oaka w Viridian Mart, TM42 w Viridian City).

use crate::engine::items::inventory::{Inventory, add_item_to_inventory};
use crate::mem::Gb;

/// Daje graczowi `quantity` sztuk przedmiotu `item` do plecaka i kopiuje jego nazwę do `wStringBuffer`; `true`
/// (carry) = się udało.
///
/// # Źródło asm
/// `home/give.asm` → `GiveItem` (`wNamedObjectIndex`, `wCurItem`, `wItemQuantity`, `AddItemToInventory`
/// z `wNumBagItems`, `GetItemName`, `CopyToStringBuffer`).
///
/// # Zgodność ze sprzętem
/// Pełny plecak: brak nazwy w `wStringBuffer` i wynik `false` (jak `ret nc`).
///
/// # Uproszczenia
/// Brak.
pub async fn give_item(gb: &mut Gb, item: u8, quantity: u8) -> bool {
    gb.w8(crate::ram::W_NAMED_OBJECT_INDEX, item);
    gb.wram.cur_party_species = item; // wCurItem — ten sam bajt
    gb.wram.item_quantity = quantity;
    if !add_item_to_inventory(gb, Inventory::Bag) {
        return false;
    }
    crate::home::names::get_item_name(gb);
    crate::engine::battle::core::turn::copy_to_string_buffer_vblank(gb).await;
    true
}
