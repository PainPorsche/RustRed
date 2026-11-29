//! `home/names.asm`: `GetMonName` (ETAP R8b).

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
