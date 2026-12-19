//! `engine/events/hidden_events/route_15_binoculars.asm`: lornetka w bramie Route 15 (ETAP R44).

use crate::exec::GameResult;
use crate::home::text_script::print_predef_text_id;
use crate::home::window::enable_auto_text_box_drawing;
use crate::hw::{SPRITE_FACING_UP, sprite1};
use crate::mem::Gb;

/// Lornetka (gracz patrzy w górę): „Looked into the binoculars…”, krzyk ARTICUNO i jego obrazek w okienku.
///
/// # Źródło asm
/// `engine/events/hidden_events/route_15_binoculars.asm` → `Route15GateLeftBinoculars` (`EnableAutoTextBoxDrawing`,
/// `tx_pre Route15UpstairsBinocularsText`, `wCurPartySpecies = ARTICUNO`, `PlayCry`,
/// `jp DisplayMonFrontSpriteInBox`).
///
/// # Errors
/// Soft reset w tekście i okienku.
pub async fn route_15_gate_left_binoculars(gb: &mut Gb) -> GameResult {
    if gb.wram.spr1(sprite1::FACING_DIRECTION) != SPRITE_FACING_UP {
        return Ok(());
    }
    enable_auto_text_box_drawing(gb);
    if let Some(id) = gb.data.text.predef_id("Route15UpstairsBinocularsText") {
        print_predef_text_id(gb, id).await?;
    }
    let species = crate::home::pokemon::species_by_name(gb, "ARTICUNO");
    gb.wram.cur_party_species = species;
    crate::home::pokemon::play_cry_oracle(gb, species).await;
    super::museum_fossils::display_mon_front_sprite_in_box(gb).await
}
