//! `home/tilemap.asm`: `FillMemory` (ETAP R7b).

use crate::mem::Gb;

/// Wypełnia `len` bajtów od adresu `hl` wartością `a`.
///
/// # Źródło asm
/// `home/tilemap.asm` → `FillMemory` (`ld [hli], a` do wyzerowania `bc`).
///
/// # Uproszczenia
/// Zapisywane są tylko bajty zmiennych, które są w modelu pamięci ([`crate::mem::SYMBOLS`]); reszty port nie ma
/// i nikt jej nie czyta.
pub fn fill_memory(gb: &mut Gb, hl: u16, len: u16, a: u8) {
    for offset in 0..len {
        gb.write_address(hl.wrapping_add(offset), a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::{DivModel, tests::test_data};
    use std::rc::Rc;

    #[test]
    fn zeruje_zakres_i_zostawia_reszte() {
        let mut gb = Gb::after_init(Rc::default(), Rc::new(test_data()), DivModel::default());
        gb.wram.player_name = [1; 11];
        gb.wram.party_count = 5;
        fill_memory(&mut gb, 0xD158, 11, 0); // wPlayerName
        assert_eq!(gb.wram.player_name, [0; 11]);
        assert_eq!(gb.wram.party_count, 5); // wPartyCount ($D163) tuż za zakresem
    }
}
