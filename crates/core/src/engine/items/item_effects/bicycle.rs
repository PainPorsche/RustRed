//! `ItemUseBicycle` (ETAP R42): wsiadanie na rower i zsiadanie.

use super::{item_use_failed, item_use_reload_overworld_data};
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::text::print_text;
use crate::mem::Gb;

/// BICYCLE z torby: na rowerze — zsiadanie („got off the BICYCLE.”), pieszo — wsiadanie tam, gdzie
/// `IsBikeRidingAllowed` („got on the BICYCLE!”), inaczej „No cycling allowed here.”; w walce i na wodzie „This isn't
/// the time…”.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUseBicycle` (`.tryToGetOnBike`, `.printText`), `NoCyclingAllowedHere`,
/// `GotOnBicycleText`, `GotOffBicycleText`.
///
/// # Zgodność ze sprzętem
/// Przed tekstem `ItemUseReloadOverworldData` (widok mapy i sprite'y) i `PlayDefaultMusic` (czekanie na koniec
/// efektu); wsiadanie zeruje `hJoyHeld`. Grafikę roweru wczytuje dopiero `CloseTextDisplay` po zamknięciu menu.
///
/// # Uproszczenia
/// Muzyka roweru nie gra.
///
/// # Errors
/// Soft reset w tekście.
pub(super) async fn item_use_bicycle(gb: &mut Gb) -> GameResult {
    if gb.r8(crate::ram::W_IS_IN_BATTLE) != 0 {
        return item_use_failed(gb, "_ItemUseNotTimeText").await;
    }
    let state = gb.wram.walk_bike_surf_state;
    gb.wram.walk_bike_surf_state_copy = state;
    if state == 2 {
        return item_use_failed(gb, "_ItemUseNotTimeText").await;
    }
    let text = if state == 1 {
        item_use_reload_overworld_data(gb).await;
        gb.wram.walk_bike_surf_state = 0;
        crate::home::audio::play_default_music(gb).await;
        ["_GotOffBicycleText1", "$05", "_GotOffBicycleText2"]
    } else {
        if !crate::home::overworld::is_bike_riding_allowed(gb) {
            return item_use_failed(gb, "_NoCyclingAllowedHereText").await;
        }
        item_use_reload_overworld_data(gb).await;
        gb.hram.joy_held = 0;
        gb.wram.walk_bike_surf_state = 1;
        crate::home::audio::play_default_music(gb).await;
        ["_GotOnBicycleText1", "$05", "_GotOnBicycleText2"]
    };
    let src = far_text(gb, &text);
    print_text(gb, src).await
}
