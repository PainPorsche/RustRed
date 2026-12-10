//! `home/count_set_bits.asm`: `CountSetBits` (ETAP R26 — liczba złapanych gatunków w rozmowie z Oakiem).

use crate::mem::Gb;

/// Liczy ustawione bity w `len` bajtach od adresu `hl`; wynik w `wNumSetBits` i jako wartość.
///
/// # Źródło asm
/// `home/count_set_bits.asm` → `CountSetBits` (`.loop`, `.innerLoop`, wynik w `wNumSetBits` — ten sam bajt co
/// `wNamedObjectIndex`).
///
/// # Zgodność ze sprzętem
/// Licznik 8-bitowy jak rejestr C (zawija się).
///
/// # Uproszczenia
/// Brak.
pub fn count_set_bits(gb: &mut Gb, hl: u16, len: u8) -> u8 {
    let count = (0..u16::from(len)).fold(0_u8, |c, i| {
        let bits = u8::try_from(gb.r8(hl.wrapping_add(i)).count_ones()).unwrap_or(0);
        c.wrapping_add(bits)
    });
    gb.w8(crate::ram::W_NAMED_OBJECT_INDEX, count); // wNumSetBits
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::{DivModel, tests::test_data};
    use std::rc::Rc;

    #[test]
    fn liczy_bity_pokedexu() {
        let mut gb = Gb::after_init(Rc::default(), Rc::new(test_data()), DivModel::default());
        gb.wram.pokedex_owned[0] = 0b1000_0001;
        gb.wram.pokedex_owned[18] = 0xFF;
        assert_eq!(count_set_bits(&mut gb, crate::ram::W_POKEDEX_OWNED, 19), 10);
        assert_eq!(gb.r8(crate::ram::W_NAMED_OBJECT_INDEX), 10); // wNumSetBits
    }
}
