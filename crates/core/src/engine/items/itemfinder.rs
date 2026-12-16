//! `engine/items/itemfinder.asm`: ukryty przedmiot w pobliżu gracza (ETAP R37).

use crate::engine::events::hidden_items::flag;
use crate::mem::Gb;
use crate::ram::W_OBTAINED_HIDDEN_ITEMS_FLAGS;

/// Czy na bieżącej mapie jest nieodkryty ukryty przedmiot w zasięgu ekranu gracza (4 pola w górę i w dół, 4 w lewo,
/// 5 w prawo); `true` = carry.
///
/// # Źródło asm
/// `engine/items/itemfinder.asm` → `HiddenItemNear` (`.loop`), `Sub5ClampTo0`.
///
/// # Zgodność ze sprzętem
/// Porównanie `Sub5ClampTo0 < współrzędna` jest ostre, więc przedmiotu w wierszu albo kolumnie 0 urządzenie nie
/// wykrywa — jak w oryginale.
#[must_use]
pub fn hidden_item_near(gb: &Gb) -> bool {
    let (y, x) = (gb.wram.y_coord, gb.wram.x_coord);
    gb.data
        .overworld
        .hidden_item_coords
        .iter()
        .zip(0_u8..)
        .filter(|([map, ..], _)| *map == gb.wram.cur_map)
        .any(|([_, d, e], index)| {
            !flag(gb, W_OBTAINED_HIDDEN_ITEMS_FLAGS, index)
                && sub5_clamp_to_0(y) < *d
                && y.wrapping_add(4) >= *d
                && sub5_clamp_to_0(x) < *e
                && x.wrapping_add(5) >= *e
        })
}

/// `value` − 5, najmniej 0 (wynik od `$F0` w górę to 0).
///
/// # Źródło asm
/// `engine/items/itemfinder.asm` → `Sub5ClampTo0`.
const fn sub5_clamp_to_0(value: u8) -> u8 {
    let result = value.wrapping_sub(5);
    if result < 0xF0 { result } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::{DivModel, tests::test_data};
    use std::rc::Rc;

    #[test]
    fn zasieg_i_zebrany_przedmiot() {
        let mut data = test_data();
        data.overworld.hidden_item_coords = vec![[9, 20, 20], [7, 10, 10], [7, 0, 30]];
        let mut gb = Gb::after_init(Rc::default(), Rc::new(data), DivModel::default());
        gb.wram.cur_map = 7;
        let mut near = |y: u8, x: u8| {
            (gb.wram.y_coord, gb.wram.x_coord) = (y, x);
            hidden_item_near(&gb)
        };
        for (y, x, want) in [
            (10, 10, true),
            (14, 10, true),
            (15, 10, false),
            (6, 10, true),
            (5, 10, false),
            (10, 14, true),
            (10, 15, false),
            (10, 5, true),
            (10, 4, false),
            (2, 30, false), // wiersz 0
            (20, 20, false),
        ] {
            assert_eq!(near(y, x), want, "({x}, {y})");
        }
        (gb.wram.y_coord, gb.wram.x_coord) = (10, 10);
        gb.w8(W_OBTAINED_HIDDEN_ITEMS_FLAGS, 1 << 1);
        assert!(!hidden_item_near(&gb));
    }
}
