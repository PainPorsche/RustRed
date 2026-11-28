//! `engine/overworld/auto_movement.asm`: `PlayerStepOutFromDoor`.

use crate::engine::overworld::doors::is_player_standing_on_door_tile;
use crate::home::map_objects::start_simulating_joypad_states;
use crate::hw::{
    BIT_EXITING_DOOR, BIT_SCRIPTED_MOVEMENT_STATE, BIT_STANDING_ON_DOOR, BIT_UNKNOWN_5_1, PAD_CTRL_PAD,
    PAD_DOWN, PAD_SELECT, PAD_START, sprite1,
};
use crate::mem::Gb;

/// Po warpie na drzwi: jeden symulowany krok w dół; inaczej koniec symulacji.
///
/// # Źródło asm
/// `engine/overworld/auto_movement.asm` → `PlayerStepOutFromDoor`.
///
/// # Zgodność ze sprzętem
/// Na drzwiach: `wJoyIgnore = SELECT|START|krzyżak`, `BIT_EXITING_DOOR`, jeden stan `PAD_DOWN`,
/// `IMAGEINDEX = 0`, `StartSimulatingJoypadStates`. Poza drzwiami: zerowanie symulacji i bitów drzwi.
pub fn player_step_out_from_door(gb: &mut Gb) {
    gb.wram.status_flags5 &= !(1 << BIT_UNKNOWN_5_1);
    if is_player_standing_on_door_tile(gb) {
        gb.wram.joy_ignore = PAD_SELECT | PAD_START | PAD_CTRL_PAD;
        gb.wram.movement_flags |= 1 << BIT_EXITING_DOOR;
        gb.wram.simulated_joypad_states_index = 1;
        gb.wram.simulated_joypad_states[0] = PAD_DOWN;
        gb.wram.set_spr1(sprite1::IMAGE_INDEX, 0);
        start_simulating_joypad_states(gb);
    } else {
        gb.wram.unused_override_simulated_joypad_states_index = 0;
        gb.wram.simulated_joypad_states_index = 0;
        gb.wram.simulated_joypad_states[0] = 0;
        gb.wram.movement_flags &= !((1 << BIT_STANDING_ON_DOOR) | (1 << BIT_EXITING_DOOR));
        gb.wram.status_flags5 &= !(1 << BIT_SCRIPTED_MOVEMENT_STATE);
    }
}
