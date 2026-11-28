//! `home/map_objects.asm`: `StartSimulatingJoypadStates`.

use crate::hw::{BIT_SCRIPTED_MOVEMENT_STATE, sprite2};
use crate::mem::Gb;

/// Włącza symulowanie przycisków przez grę.
///
/// # Źródło asm
/// `home/map_objects.asm` → `StartSimulatingJoypadStates` (`wOverrideSimulatedJoypadStatesMask = 0`,
/// `wSpritePlayerStateData2MovementByte1 = 0`, `set BIT_SCRIPTED_MOVEMENT_STATE, [wStatusFlags5]`).
///
/// # Zgodność ze sprzętem
/// Bez klatek.
///
/// # Uproszczenia
/// Brak.
pub fn start_simulating_joypad_states(gb: &mut Gb) {
    gb.wram.override_simulated_joypad_states_mask = 0;
    gb.wram.set_spr2(sprite2::MOVEMENT_BYTE1, 0);
    gb.wram.status_flags5 |= 1 << BIT_SCRIPTED_MOVEMENT_STATE;
}
