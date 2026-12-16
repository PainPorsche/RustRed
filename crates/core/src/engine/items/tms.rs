//! `engine/items/tms.asm`: ceny TM (`GetMachinePrice`; ETAP R36).

use crate::home::item::is_item_hm;
use crate::mem::Gb;
use crate::ram::{H_ITEM_PRICE, W_CUR_ITEM};

/// Cena TM `wCurItem` (3 bajty BCD) do `hItemPrice`; przy HM nic się nie zmienia.
///
/// # Źródło asm
/// `engine/items/tms.asm` → `GetMachinePrice` (`.highNybbleIsPrice`); `data/items/tm_prices.asm` →
/// `TechnicalMachinePrices`.
///
/// # Zgodność ze sprzętem
/// Jak w asm: cena w tysiącach to starszy półbajt środkowego bajtu. HM nie mają ceny (`ret c`) — w `hItemPrice`
/// zostaje poprzednia wartość.
pub fn get_machine_price(gb: &mut Gb) {
    let item = gb.r8(W_CUR_ITEM);
    if is_item_hm(item) {
        return;
    }
    let index = item.wrapping_sub(crate::engine::items::item_effects::TM01);
    let prices = &gb.data.battle.items.tm_prices;
    let thousands = prices.get(usize::from(index)).copied().unwrap_or(0);
    gb.copy_bytes_to(H_ITEM_PRICE, &[0, thousands << 4, 0]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::items::item_effects::{HM01, TM01};
    use crate::mem::{DivModel, tests::test_data};
    use std::rc::Rc;

    #[test]
    fn cena_tm_w_tysiacach_a_hm_bez_zmian() {
        let mut data = test_data();
        data.battle.items.tm_prices = vec![3, 2, 5];
        let mut gb = Gb::after_init(Rc::default(), Rc::new(data), DivModel::default());
        let cena = |gb: &mut Gb, item| {
            gb.w8(W_CUR_ITEM, item);
            get_machine_price(gb);
            [0, 1, 2].map(|i| gb.r8(H_ITEM_PRICE + i))
        };
        assert_eq!(cena(&mut gb, TM01 + 2), [0, 0x50, 0]);
        assert_eq!(cena(&mut gb, HM01), [0, 0x50, 0]);
        assert_eq!(cena(&mut gb, TM01), [0, 0x30, 0]);
        assert_eq!(cena(&mut gb, 0xFF), [0, 0, 0]);
    }
}
