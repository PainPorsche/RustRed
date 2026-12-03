//! `home/names.asm`: `GetMonName` (ETAP R8b); `home/pokemon.asm` → `GetPartyMonName` (ETAP R16).

use crate::hw::ch;
use crate::mem::Gb;

/// Nazwa gatunku `wNamedObjectIndex` do `wNameBuffer` (10 znaków dopełnionych `@` i `@` na końcu).
///
/// # Źródło asm
/// `home/names.asm` → `GetMonName` (`MonsterNames`, `NAME_LENGTH − 1` bajtów, `wNameBuffer + 10 = '@'`).
pub fn get_mon_name(gb: &mut Gb) {
    let index = usize::from(gb.wram.pokedex_num.wrapping_sub(1)); // wNamedObjectIndex
    let name = gb.data.pokemon.names.get(index).cloned().unwrap_or_default();
    let bytes = gb.data.text.encode(&name).unwrap_or_default();
    for (i, slot) in gb.wram.name_buffer.iter_mut().take(11).enumerate() {
        *slot = bytes.get(i).copied().unwrap_or(ch::TERMINATOR);
    }
}

/// `GetPartyMonName` z `wPartyMonNicks`: przezwisko Pokémona `which` do `wNameBuffer` (`NAME_LENGTH` bajtów).
///
/// # Źródło asm
/// `home/pokemon.asm` → `GetPartyMonName` (`SkipFixedLengthTextEntries`, `CopyData`).
pub fn get_party_mon_name(gb: &mut Gb, which: u8) {
    let from = crate::ram::W_PARTY_MON_NICKS.wrapping_add(u16::from(which).wrapping_mul(11));
    gb.copy_mem(from, crate::ram::W_NAME_BUFFER, 11);
}
