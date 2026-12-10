//! `engine/events/heal_party.asm`: `HealParty` — leczenie drużyny po porażce (ETAP R10).

use crate::mem::Gb;
use crate::ram::{W_BUFFER, W_NORMAL_MAX_PP_LIST, W_PARTY_MON1_HP, W_USING_PP_UP, W_WHICH_POKEMON};

/// `wPartyCount`.
const W_PARTY_COUNT: u16 = 0xD163;
/// `wPartySpecies` (lista zakończona `$FF`).
const W_PARTY_SPECIES: u16 = 0xD164;
/// `wMoveData` (ten sam bajt co `wNameBuffer`, D63).
const W_MOVE_DATA: u16 = 0xCD6D;
/// `PARTYMON_STRUCT_LENGTH`.
const PARTYMON_STRUCT_LENGTH: u16 = 44;
/// `MON_STATUS - MON_HP`.
const STATUS_FROM_HP: u16 = 3;
/// `MON_MOVES - MON_HP`.
const MOVES_FROM_HP: u16 = 7;
/// `MON_PP - MON_HP`.
const PP_FROM_HP: u16 = 28;
/// `MON_MAXHP - MON_HP`.
const MAX_HP_FROM_HP: u16 = 33;
/// `PP_UP_MASK`.
const PP_UP_MASK: u8 = 0xC0;
/// Bajt `MOVE_PP` w rekordzie `Moves`.
const MOVE_PP: usize = 5;

/// Leczy całą drużynę: status, PP (z zachowaniem liczby PP Up, potem bonus) i HP do maksimum.
///
/// # Źródło asm
/// `engine/events/heal_party.asm` → `HealParty` (`.healmon`, `.pp`, `.nextmove`, `.done`, `.ppup`);
/// `engine/items/item_effects.asm` → `RestoreBonusPP`, `AddBonusPP`; `engine/pokemon/add_mon.asm` → `LoadMovePPs`.
///
/// # Zgodność ze sprzętem
/// Dane ruchu trafiają przez `FarCopyData` do `wMoveData` (bank w `wBuffer`); przy pustym ruchu wskaźnik ruchów
/// nie przesuwa się, jak w oryginale (kolejne ruchy też są puste).
///
/// # Uproszczenia
/// `Divide` w `AddBonusPP` liczony od razu (bez zapisu `hDividend`/`hQuotient` w HRAM).
pub fn heal_party(gb: &mut Gb) {
    let mut species = W_PARTY_SPECIES;
    let mut hp = W_PARTY_MON1_HP;
    for _ in 0..=255_u16 {
        if gb.r8(species) == 0xFF {
            break;
        }
        species = species.wrapping_add(1);
        gb.w8(hp.wrapping_add(STATUS_FROM_HP), 0);
        let mut de = hp;
        for _ in 0..4 {
            let id = gb.r8(de.wrapping_add(MOVES_FROM_HP));
            if id == 0 {
                continue;
            }
            let pp_at = de.wrapping_add(PP_FROM_HP);
            let base = copy_move_data(gb, id);
            de = de.wrapping_add(1);
            let value = (gb.r8(pp_at) & PP_UP_MASK).wrapping_add(base);
            gb.w8(pp_at, value);
        }
        let max = hp.wrapping_add(MAX_HP_FROM_HP);
        gb.w8(hp, gb.r8(max));
        gb.w8(hp.wrapping_add(1), gb.r8(max.wrapping_add(1)));
        hp = hp.wrapping_add(PARTYMON_STRUCT_LENGTH);
    }
    gb.w8(W_WHICH_POKEMON, 0);
    gb.w8(W_USING_PP_UP, 0);
    let count = gb.r8(W_PARTY_COUNT);
    // `dec b; jr nz` — przy `wPartyCount` = 0 pętla wykonuje się 256 razy.
    let n = if count == 0 { 256 } else { u16::from(count) };
    for _ in 0..n {
        restore_bonus_pp(gb);
        let which = gb.r8(W_WHICH_POKEMON).wrapping_add(1);
        gb.w8(W_WHICH_POKEMON, which);
    }
}

/// `FarCopyData` rekordu ruchu `id` z `Moves` do `wMoveData`; zwraca `MOVE_PP`.
fn copy_move_data(gb: &mut Gb, id: u8) -> u8 {
    let data = gb
        .data
        .pokemon
        .moves
        .get(usize::from(id.wrapping_sub(1)))
        .copied()
        .unwrap_or_default();
    gb.w8(W_BUFFER, gb.data.pokemon.moves_bank);
    gb.copy_bytes_to(W_MOVE_DATA, &data);
    data.get(MOVE_PP).copied().unwrap_or(0)
}

/// Dodaje bonus PP z PP Up do PP ruchów Pokémona `wWhichPokemon` (poza użyciem PP Up — wszystkie ruchy).
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `RestoreBonusPP` (`LoadMovePPs` do `wNormalMaxPPList`, `.loop`,
/// `.skipMenuItemIDCheck`, `.nextMove`), `AddBonusPP` (⌊PP / 5⌋, najwyżej 7, za każde PP Up).
///
/// # Uproszczenia
/// Jak w [`heal_party`]: `Divide` bez zapisu w HRAM. Ścieżka użycia PP Up (`wUsingPPUp` = 1) przyjdzie z użyciem PP Up (R29).
fn restore_bonus_pp(gb: &mut Gb) {
    let which = u16::from(gb.r8(W_WHICH_POKEMON));
    let moves = W_PARTY_MON1_HP
        .wrapping_add(MOVES_FROM_HP)
        .wrapping_add(which.wrapping_mul(PARTYMON_STRUCT_LENGTH));
    // LoadMovePPs: de = wNormalMaxPPList - 1, `inc de` przed zapisem.
    for i in 0..4 {
        let id = gb.r8(moves.wrapping_add(i));
        let value = if id == 0 { 0 } else { copy_move_data(gb, id) };
        gb.w8(W_NORMAL_MAX_PP_LIST.wrapping_add(i), value);
    }
    let pp = moves.wrapping_add(PP_FROM_HP - MOVES_FROM_HP);
    for i in 0..4 {
        let at = pp.wrapping_add(i);
        let current = gb.r8(at);
        let ups = (current & PP_UP_MASK) >> 6;
        if ups == 0 {
            continue;
        }
        let bonus = (gb.r8(W_NORMAL_MAX_PP_LIST.wrapping_add(i)) / 5).min(7);
        let mut value = current;
        for _ in 0..ups {
            value = value.wrapping_add(bonus);
        }
        gb.w8(at, value);
    }
}
