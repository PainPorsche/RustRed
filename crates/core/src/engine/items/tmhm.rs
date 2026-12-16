//! `engine/items/tmhm.asm`: nauka ruchu z TM i HM — czy Pokémon go zna i czy może się go nauczyć (ETAP R36).

use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::pokemon::get_mon_header;
use crate::home::text::print_text;
use crate::mem::Gb;
use crate::ram::{W_CUR_PARTY_SPECIES, W_CUR_SPECIES, W_MOVE_NUM, W_PARTY_MON1_MOVES, W_TEMP_TMHM};

/// `wMonHLearnset` w `wMonHeader`.
const LEARNSET: usize = 20;

/// Sprawdza, czy Pokémon `wWhichPokemon` zna już ruch `wMoveNum`; jeśli tak — „X knows Y!” i `true` (w asm carry).
///
/// # Źródło asm
/// `engine/items/tmhm.asm` → `CheckIfMoveIsKnown` (`.loop`, `.alreadyKnown`), `AlreadyKnowsText`.
///
/// # Errors
/// Soft reset w tekście.
pub async fn check_if_move_is_known(gb: &mut Gb) -> GameResult<bool> {
    let moves = W_PARTY_MON1_MOVES.wrapping_add(u16::from(gb.wram.which_pokemon).wrapping_mul(44));
    let id = gb.r8(W_MOVE_NUM);
    if !(0..4).any(|i| gb.r8(moves.wrapping_add(i)) == id) {
        return Ok(false);
    }
    let src = far_text(gb, &["_AlreadyKnowsText"]);
    print_text(gb, src).await?;
    Ok(true)
}

/// Czy gatunek `wCurPartySpecies` może się nauczyć ruchu `wMoveNum` z TM albo HM (bit w `wMonHLearnset`).
///
/// # Źródło asm
/// `engine/items/tmhm.asm` → `CanLearnTM` (`GetMonHeader`, `.findTMloop`, `.TMfoundLoop`, `FlagActionPredef`
/// z `FLAG_TEST`); `data/moves/tmhm_moves.asm` → `TechnicalMachines`.
///
/// # Uproszczenia
/// Ruch spoza tabeli: asm szuka dalej w ROM-ie, port zwraca `false` (wywołania zawsze podają ruch maszyny).
pub fn can_learn_tm(gb: &mut Gb) -> bool {
    let species = gb.r8(W_CUR_PARTY_SPECIES);
    gb.w8(W_CUR_SPECIES, species);
    get_mon_header(gb);
    let id = gb.r8(W_MOVE_NUM);
    let Some(bit) = gb.data.battle.items.machine_moves.iter().position(|m| *m == id) else {
        return false;
    };
    let byte = gb.wram.mon_header.get(LEARNSET + bit / 8).copied();
    byte.is_some_and(|b| b & (1 << (bit % 8)) != 0)
}

/// Zamienia numer maszyny w `wTempTMHM` (TM od 1, HM od 51) na numer ruchu.
///
/// # Źródło asm
/// `engine/items/tmhm.asm` → `TMToMove`.
pub fn tm_to_move(gb: &mut Gb) {
    let index = usize::from(gb.r8(W_TEMP_TMHM).wrapping_sub(1));
    let id = gb.data.battle.items.machine_moves.get(index).copied();
    gb.w8(W_TEMP_TMHM, id.unwrap_or(0));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::BaseStats;
    use crate::mem::{DivModel, tests::test_data};
    use std::rc::Rc;

    #[test]
    fn numer_maszyny_na_ruch_i_flaga_gatunku() {
        let mut data = test_data();
        data.battle.items.machine_moves = (100..155).collect();
        data.pokemon.dex_order = vec![1];
        data.pokemon.base_stats = vec![BaseStats {
            tmhm: [0b10, 0, 0, 0, 0, 0, 0b0100_0000],
            ..BaseStats::default()
        }];
        let mut gb = Gb::after_init(Rc::default(), Rc::new(data), DivModel::default());
        gb.w8(W_CUR_PARTY_SPECIES, 1);
        for (machine, id, can) in [(2, 101, true), (1, 100, false), (51, 150, false), (55, 154, true)] {
            gb.w8(W_TEMP_TMHM, machine);
            tm_to_move(&mut gb);
            assert_eq!(gb.r8(W_TEMP_TMHM), id);
            gb.w8(W_MOVE_NUM, id);
            assert_eq!(can_learn_tm(&mut gb), can, "maszyna {machine}");
        }
        gb.w8(W_MOVE_NUM, 1);
        assert!(!can_learn_tm(&mut gb));
    }
}
