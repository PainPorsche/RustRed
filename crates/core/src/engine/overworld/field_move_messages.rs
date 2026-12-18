//! `engine/overworld/field_move_messages.asm`: tekst STRENGTH z krzykiem Pokémona (ETAP R41; `IsSurfingAllowed` — R42).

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
