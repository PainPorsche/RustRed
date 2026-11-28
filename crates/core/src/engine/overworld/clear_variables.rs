//! `engine/overworld/clear_variables.asm`: `ClearVariablesOnEnterMap`.

use crate::mem::Gb;

/// Zerowanie zmiennych przy wejściu na mapę.
///
/// # Źródło asm
/// `engine/overworld/clear_variables.asm` → `ClearVariablesOnEnterMap`.
///
/// # Zgodność ze sprzętem
/// `wStepCounter = 0`, `hJoyPressed = hJoyReleased = hJoyHeld = 0`.
///
/// # Uproszczenia
/// `hWY/rWY = 144` (okno), `hAutoBGTransferEnabled`, zmienne walk, wymian i kart (`wLoneAttackNo`,
/// `wActionResultOrTookBattleTurn`, `wCardKeyDoorY/X`, `wWhichTrade` …) nie są jeszcze w modelu.
pub fn clear_variables_on_enter_map(gb: &mut Gb) {
    gb.wram.step_counter = 0;
    gb.hram.joy_pressed = 0;
    gb.hram.joy_released = 0;
    gb.hram.joy_held = 0;
}
