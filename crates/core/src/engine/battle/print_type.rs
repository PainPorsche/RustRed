//! `engine/battle/print_type.asm`: nazwy typów Pokémona (ETAP R22).

use crate::exec::GameResult;
use crate::home::text::{Src, place_string};
use crate::hw::ch;
use crate::mem::Gb;

/// Typy gatunku `wCurSpecies` od `hl`: pierwszy, a drugi dwa wiersze niżej — przy jednym typie napis „TYPE2/”
/// (wiersz wyżej, kolumna wcześniej) zamazany spacjami.
///
/// # Źródło asm
/// `engine/battle/print_type.asm` → `PrintMonType` (`GetMonHeader`, `wMonHType1`, `wMonHType2`), `PrintType`,
/// `PrintType_`, `EraseType2Text`; `data/types/names.asm` → `TypeNames`.
///
/// # Errors
/// Soft reset z `PlaceString`.
pub async fn print_mon_type(gb: &mut Gb, hl: u16) -> GameResult {
    crate::home::pokemon::get_mon_header(gb);
    let type1 = gb.wram.mon_header.get(6).copied().unwrap_or(0);
    let type2 = gb.wram.mon_header.get(7).copied().unwrap_or(0);
    print_type(gb, type1, hl).await?;
    if type1 == type2 {
        gb.fill_mem(hl.wrapping_add(0x13), 6, ch::SPACE);
        return Ok(());
    }
    print_type(gb, type2, hl.wrapping_add(40)).await
}

/// Nazwa typu `a` od `hl`.
///
/// # Źródło asm
/// `engine/battle/print_type.asm` → `PrintType_`.
///
/// # Errors
/// Soft reset z `PlaceString`.
async fn print_type(gb: &mut Gb, a: u8, hl: u16) -> GameResult {
    let name = gb
        .data
        .battle
        .type_names
        .get(usize::from(a))
        .cloned()
        .unwrap_or_default();
    let mut bytes = gb.data.text.encode(&name).unwrap_or_default();
    bytes.push(ch::TERMINATOR);
    place_string(gb, Src::Bytes(std::rc::Rc::from(bytes), 0), hl).await?;
    Ok(())
}
