//! `engine/events/hidden_events/indigo_plateau_statues.asm`: posągi na Indigo Plateau (ETAP R43).

use crate::engine::text_asm::print_far;
use crate::exec::GameResult;
use crate::mem::Gb;

/// Posąg: pierwszy tekst, potem drugi przy nieparzystym `wXCoord`, trzeci przy parzystym.
///
/// # Źródło asm
/// `engine/events/hidden_events/indigo_plateau_statues.asm` → `IndigoPlateauStatues` (`bit 0, a`).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn indigo_plateau_statues(gb: &mut Gb) -> GameResult {
    print_far(gb, "_IndigoPlateauStatuesText1").await?;
    let label = if gb.wram.x_coord & 1 != 0 {
        "_IndigoPlateauStatuesText2"
    } else {
        "_IndigoPlateauStatuesText3"
    };
    print_far(gb, label).await?;
    Ok(())
}
