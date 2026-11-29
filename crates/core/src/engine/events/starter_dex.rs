//! `engine/events/starter_dex.asm`: strona Pokédexu startera w laboratorium (ETAP R8b).

use crate::engine::menus::pokedex::show_pokedex_data;
use crate::exec::GameResult;
use crate::mem::Gb;

/// Strona Pokédexu z tymczasowo „złapanymi” BULBASAUREM, IVYSAUREM, CHARMANDEREM i SQUIRTLE'EM.
///
/// # Źródło asm
/// `engine/events/starter_dex.asm` → `StarterDex` (`wPokedexOwned` = bity numerów 1, 2, 4, 7; `ShowPokedexData`;
/// `wPokedexOwned = 0`).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn starter_dex(gb: &mut Gb) -> GameResult {
    gb.wram.pokedex_owned[0] = 1 << 0 | 1 << 1 | 1 << 3 | 1 << 6;
    show_pokedex_data(gb).await?;
    gb.wram.pokedex_owned[0] = 0;
    Ok(())
}
