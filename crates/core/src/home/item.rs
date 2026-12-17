//! `home/item.asm`, `home/item_price.asm`: przedmioty kluczowe i ceny (ETAP R20).

use crate::engine::items::item_effects::{HM01, TM01};
use crate::mem::Gb;
use crate::ram::{H_ITEM_PRICE, W_BOX_COUNT, W_BUFFER, W_CUR_ITEM, W_IS_KEY_ITEM, W_ITEM_PRICES};

/// Adres `KeyItemFlags` w ROM-ie (`$03:6799`, `pokered.sym`) — źródło kopii w wyroczni `# pc`.
const KEY_ITEM_FLAGS_ADDRESS: u16 = 0x6799;

/// Adres `ItemPrices` w ROM-ie (`$01:4608`, `pokered.sym`) — `wItemPrices` ustawia `InitList` (sklep).
const ITEM_PRICES_ADDRESS: u16 = 0x4608;

/// `true` dla HM (od `HM01` do `TM01` − 1).
///
/// # Źródło asm
/// `home/item.asm` → `IsItemHM` (carry dla HM).
#[must_use]
pub const fn is_item_hm(item: u8) -> bool {
    item >= HM01 && item < TM01
}

/// `wIsKeyItem` = 1 dla przedmiotu kluczowego (`KeyItemFlags`) albo HM, inaczej 0.
///
/// # Źródło asm
/// `home/item.asm` → `IsKeyItem`; `engine/items/item_effects.asm` → `IsKeyItem_` (`CopyData` 15 bajtów
/// `KeyItemFlags` do `wBuffer`, `FlagActionPredef`, `.checkIfItemIsHM`); `home/item.asm` → `IsItemHM`.
///
/// # Zgodność ze sprzętem
/// Kopia 15 bajtów nadpisuje `wBuffer` (unia z `wHPBarMaxHP`…): 11 bajtów flag i 4 bajty kodu, który w ROM-ie leży
/// za tablicą (`SendNewMonToBox`: `ld de, wBoxCount`, `ld a, [de]`).
pub fn is_key_item(gb: &mut Gb) {
    gb.w8(W_IS_KEY_ITEM, 1);
    let item = gb.r8(W_CUR_ITEM);
    if item < HM01 {
        let mut bytes = gb.data.battle.items.key_item_flags.clone();
        let [lo, hi] = W_BOX_COUNT.to_le_bytes();
        bytes.extend([0x11, lo, hi, 0x1A]);
        bytes.resize(15, 0);
        gb.copy_bytes_to(W_BUFFER, &bytes);
        let bit = usize::from(item.wrapping_sub(1));
        let set = bytes.get(bit / 8).is_some_and(|b| b & (1 << (bit % 8)) != 0);
        if set {
            return;
        }
    } else if item < TM01 {
        return; // `IsItemHM`: HM (od `HM01` do `TM01` − 1)
    }
    gb.w8(W_IS_KEY_ITEM, 0);
}

/// [`is_key_item`] z możliwym VBlank (tylko w testach, z wyroczni `# pc`, gdy `allow`): przed kopią flag, w kopii
/// flag do `wBuffer`
/// (`CopyData` z HL i DE) albo w `FlagActionPredef` (`Predef`, `GetPredefRegisters`, `FlagAction`; C = numer
/// przedmiotu − 1).
///
/// # Źródło asm
/// Jak [`is_key_item`].
pub async fn is_key_item_split(gb: &mut Gb, allow: bool) {
    let item = gb.r8(W_CUR_ITEM);
    if item >= HM01 || !allow {
        is_key_item(gb);
        return;
    }
    let mut bytes = gb.data.battle.items.key_item_flags.clone();
    let [lo, hi] = W_BOX_COUNT.to_le_bytes();
    bytes.extend([0x11, lo, hi, 0x1A]);
    bytes.resize(15, 0);
    gb.w8(W_IS_KEY_ITEM, 1);
    // ETAP R39: VBlank także przed kopią flag (`IsKeyItem_` + 12, `push af`; trace `przedmioty_walka`).
    if crate::home::update_sprites::oracle(gb).is_some_and(|(label, ..)| label == "IsKeyItem_") {
        crate::home::update_sprites::work_vblank(gb, false).await;
    }
    crate::home::update_sprites::copy_data_split_from(gb, Some(KEY_ITEM_FLAGS_ADDRESS), W_BUFFER, &bytes)
        .await;
    let flag = crate::home::update_sprites::oracle(gb).is_some_and(|(label, _, regs)| {
        matches!(
            label,
            "Predef" | "GetPredefPointer" | "GetPredefRegisters" | "FlagActionPredef" | "FlagAction"
        ) && regs.is_none_or(|(bc, _, _)| bc.to_be_bytes()[1] == item.wrapping_sub(1))
    });
    if flag {
        crate::home::update_sprites::work_vblank(gb, false).await;
    }
    is_key_item(gb);
}

/// Cena przedmiotu `wCurItem` (3 bajty BCD) do `hItemPrice` z tabeli pod `wItemPrices`.
///
/// # Źródło asm
/// `home/item_price.asm` → `GetItemPrice` (`wItemPrices`, `.loop`, `hItemPrice`).
///
/// # Uproszczenia
/// `hItemPrice` zapisywane tylko, gdy `wItemPrices` wskazuje `ItemPrices` (ustawia go `InitList` w sklepie); poza
/// sklepem wskaźnik jest zerem i asm czyta bajty z początku ROM-u — port ich nie ma i `hItemPrice` nie zmienia
/// (bajty `$FF8B`–`$FF8D` są potem nadpisywane przed odczytem).
pub fn get_item_price(gb: &mut Gb) {
    let pointer = u16::from_le_bytes([gb.r8(W_ITEM_PRICES), gb.r8(W_ITEM_PRICES + 1)]);
    let item = gb.r8(W_CUR_ITEM);
    if item >= HM01 {
        crate::engine::items::tms::get_machine_price(gb);
        return;
    }
    if pointer != ITEM_PRICES_ADDRESS {
        return;
    }
    let price = gb
        .data
        .battle
        .items
        .prices
        .get(usize::from(item.wrapping_sub(1)))
        .copied()
        .unwrap_or_default();
    gb.copy_bytes_to(H_ITEM_PRICE, &price);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `IsItemHM`: HM01–HM05 tak, TM01 i zwykłe przedmioty nie.
    #[test]
    fn hm_tylko_od_hm01_do_hm05() {
        assert!(is_item_hm(HM01));
        assert!(is_item_hm(HM01 + 4));
        assert!(!is_item_hm(TM01));
        assert!(!is_item_hm(0x14)); // POTION
        assert!(!is_item_hm(0xFF));
    }
}
