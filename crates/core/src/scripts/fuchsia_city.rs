//! `scripts/FuchsiaCity.asm`: tabliczki z Pokémonami Safari i skamieliną — strona Pokédexu (ETAP R44).

use crate::engine::events::display_pokedex::display_pokedex;
use crate::engine::text_asm::print_far;
use crate::exec::GameResult;
use crate::hw::{EVENT_GOT_DOME_FOSSIL, EVENT_GOT_HELIX_FOSSIL};
use crate::mem::Gb;

/// Kod `text_asm` tabliczek Fuchsia City; `None` dla innych tekstów.
///
/// # Źródło asm
/// `scripts/FuchsiaCity.asm` → `FuchsiaCityChanseySignText`, `…VoltorbSignText`, `…KangaskhanSignText`,
/// `…SlowpokeSignText`, `…LaprasSignText` (`PrintText`, `DisplayPokedex`), `FuchsiaCityFossilSignText`
/// (`EVENT_GOT_DOME_FOSSIL` → OMANYTE, `EVENT_GOT_HELIX_FOSSIL` → KABUTO, inaczej `.UndeterminedText`).
///
/// # Errors
/// Soft reset w tekście i na stronie Pokédexu.
pub async fn fuchsia_city_text(gb: &mut Gb, name: &str) -> GameResult<Option<bool>> {
    let (label, species) = match name {
        "FuchsiaCityChanseySignText" => ("_FuchsiaCityChanseySignText", "CHANSEY"),
        "FuchsiaCityVoltorbSignText" => ("_FuchsiaCityVoltorbSignText", "VOLTORB"),
        "FuchsiaCityKangaskhanSignText" => ("_FuchsiaCityKangaskhanSignText", "KANGASKHAN"),
        "FuchsiaCitySlowpokeSignText" => ("_FuchsiaCitySlowpokeSignText", "SLOWPOKE"),
        "FuchsiaCityLaprasSignText" => ("_FuchsiaCityLaprasSignText", "LAPRAS"),
        "FuchsiaCityFossilSignText" => {
            if gb.wram.event(EVENT_GOT_DOME_FOSSIL) {
                ("_FuchsiaCityFossilSignOmanyteText", "OMANYTE")
            } else if gb.wram.event(EVENT_GOT_HELIX_FOSSIL) {
                ("_FuchsiaCityFossilSignKabutoText", "KABUTO")
            } else {
                print_far(gb, "_FuchsiaCityFossilSignUndeterminedText").await?;
                return Ok(Some(true));
            }
        }
        _ => return Ok(None),
    };
    print_far(gb, label).await?;
    let species = crate::home::pokemon::species_by_name(gb, species);
    display_pokedex(gb, species).await?;
    Ok(Some(true))
}
