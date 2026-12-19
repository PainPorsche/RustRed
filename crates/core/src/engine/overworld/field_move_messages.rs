//! `engine/overworld/field_move_messages.asm`: tekst STRENGTH z krzykiem Pokémona (ETAP R41), `IsSurfingAllowed` (ETAP R42).

use crate::exec::GameResult;
use crate::mem::Gb;

/// STRENGTH z menu drużyny: `BIT_STRENGTH_ACTIVE`, „X used STRENGTH.” z krzykiem i „X can move boulders.”.
///
/// # Źródło asm
/// `engine/overworld/field_move_messages.asm` → `PrintStrengthText`, `UsedStrengthText` (`text_asm`: `PlayCry`
/// gatunku `wCurPartySpecies`, `Delay3`, `TextScriptEnd`), `CanMoveBouldersText`.
///
/// # Uproszczenia
/// Krzyk tylko jako czas (dźwięk nie gra).
///
/// # Errors
/// Soft reset w tekstach.
pub async fn print_strength_text(gb: &mut Gb) -> GameResult {
    gb.wram.status_flags1 |= 1 << crate::engine::overworld::push_boulder::BIT_STRENGTH_ACTIVE;
    crate::engine::battle::effects::print_far(gb, &["_UsedStrengthText"]).await?;
    // `text_asm` wykonuje się jeszcze w `TextCommandProcessor` (flagi opóźnienia liter jak w trakcie tekstu).
    let saved = gb.wram.letter_printing_delay_flags;
    gb.wram.letter_printing_delay_flags =
        (saved | (1 << crate::hw::BIT_TEXT_DELAY)) ^ gb.hram.clear_letter_printing_delay_flags;
    let species = gb.wram.cur_party_species;
    crate::home::pokemon::play_cry(gb, species).await;
    crate::home::palettes::delay3(gb).await;
    gb.wram.letter_printing_delay_flags = saved;
    crate::engine::battle::effects::print_far(gb, &["_CanMoveBouldersText"]).await
}

/// `wStatusFlags1`, bit `BIT_SURF_ALLOWED`.
pub const BIT_SURF_ALLOWED: u8 = 1;
/// `EVENT_SEAFOAM4_BOULDER1_DOWN_HOLE` (dalej `…BOULDER2…`).
const EVENT_SEAFOAM4_BOULDER1_DOWN_HOLE: u16 = 0x9D0;

/// Czy wolno użyć SURF (`BIT_SURF_ALLOWED` w `wStatusFlags1`): nie na Cycling Road („Cycling is fun! Forget
/// `SURFing`!”) i nie na schodach Seafoam Islands B4F (7, 11), dopóki oba głazy nie wpadną do dziur („The current is
/// much too fast!”).
///
/// # Źródło asm
/// `engine/overworld/field_move_messages.asm` → `IsSurfingAllowed` (`.forcedToRideBike`,
/// `SeafoamIslandsB4FStairsCoords`, `CurrentTooFastText`, `CyclingIsFunText`; ETAP R42).
///
/// # Errors
/// Soft reset w tekstach.
pub async fn is_surfing_allowed(gb: &mut Gb) -> GameResult {
    gb.wram.status_flags1 |= 1 << BIT_SURF_ALLOWED;
    if gb.wram.status_flags6 & (1 << crate::engine::battle::consts::BIT_ALWAYS_ON_BIKE) != 0 {
        gb.wram.status_flags1 &= !(1 << BIT_SURF_ALLOWED);
        return crate::engine::battle::effects::print_far(gb, &["_CyclingIsFunText"]).await;
    }
    if gb.wram.cur_map != crate::engine::overworld::player_state::SEAFOAM_ISLANDS_B4F {
        return Ok(());
    }
    if gb.wram.event(EVENT_SEAFOAM4_BOULDER1_DOWN_HOLE)
        && gb.wram.event(EVENT_SEAFOAM4_BOULDER1_DOWN_HOLE + 1)
    {
        return Ok(());
    }
    if !crate::home::map_objects::are_player_coords_in_array(gb, &[(11, 7)]) {
        return Ok(());
    }
    gb.wram.status_flags1 &= !(1 << BIT_SURF_ALLOWED);
    crate::engine::battle::effects::print_far(gb, &["_CurrentTooFastText"]).await
}
