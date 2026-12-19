//! `engine/events/display_pokedex.asm` i `home/map_objects.asm` → `DisplayPokedex`: strona Pokédexu z mapy
//! (tabliczki w Fuchsia City, lista PC Billa; ETAP R44).

use crate::engine::menus::pokedex::show_pokedex_data;
use crate::exec::GameResult;
use crate::home::delay::delay_frames;
use crate::home::pokemon::index_to_pokedex;
use crate::home::reload_tiles::reload_map_data;
use crate::hw::BIT_NO_TEXT_DELAY;
use crate::mem::Gb;

/// Strona Pokédexu gatunku `species` (numer wewnętrzny) poza walką; gatunek trafia do „widzianych”.
///
/// # Źródło asm
/// `home/map_objects.asm` → `DisplayPokedex` (`wPokedexNum = a`, `farjp`); `engine/events/display_pokedex.asm` →
/// `_DisplayPokedex` (`BIT_NO_TEXT_DELAY` na czas `ShowPokedexData`, `ReloadMapData`, 10 klatek, `IndexToPokedex`,
/// `FlagActionPredef` z `FLAG_SET` na `wPokedexSeen`, `wDoNotWaitForButtonPressAfterDisplayingText = 1`).
///
/// # Zgodność ze sprzętem
/// Numer gatunku spoza Pokédexu (0) ustawia bit `$FF` — w asm poza tablicą `wPokedexSeen`; port go pomija.
///
/// # Errors
/// Soft reset na stronie Pokédexu.
pub async fn display_pokedex(gb: &mut Gb, species: u8) -> GameResult {
    gb.wram.pokedex_num = species;
    gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
    Box::pin(show_pokedex_data(gb)).await?;
    gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
    reload_map_data(gb);
    delay_frames(gb, 10).await;
    let dex = index_to_pokedex(gb, gb.wram.pokedex_num);
    gb.wram.pokedex_num = dex;
    let bit = dex.wrapping_sub(1);
    if let Some(byte) = gb.wram.pokedex_seen.get_mut(usize::from(bit / 8)) {
        *byte |= 1 << (bit % 8);
    }
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 1;
    Ok(())
}
