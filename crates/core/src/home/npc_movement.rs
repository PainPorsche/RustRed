//! `home/npc_movement.asm`: `IsPlayerCharacterBeingControlledByGame`, `RunNPCMovementScript`.

use crate::engine::overworld::auto_movement::player_step_out_from_door;
use crate::hw::{BIT_EXITING_DOOR, BIT_SCRIPTED_MOVEMENT_STATE, BIT_STANDING_ON_DOOR};
use crate::mem::Gb;

/// Czy gracz jest sterowany przez grę (skrypt NPC, wychodzenie z drzwi, symulowane przyciski).
///
/// # Źródło asm
/// `home/npc_movement.asm` → `IsPlayerCharacterBeingControlledByGame` (flaga Z: `true` = „nz”).
///
/// # Zgodność ze sprzętem
/// Ta sama kolejność sprawdzeń co w asm.
///
/// # Uproszczenia
/// Brak.
#[must_use]
pub fn is_player_character_being_controlled_by_game(gb: &Gb) -> bool {
    gb.wram.npc_movement_script_pointer_table_num != 0
        || gb.wram.movement_flags & (1 << BIT_EXITING_DOOR) != 0
        || gb.wram.status_flags5 & (1 << BIT_SCRIPTED_MOVEMENT_STATE) != 0
}

/// Skrypt ruchu: po warpie wyjście z drzwi.
///
/// # Źródło asm
/// `home/npc_movement.asm` → `RunNPCMovementScript` (`bit/res BIT_STANDING_ON_DOOR` → `PlayerStepOutFromDoor`).
///
/// # Uproszczenia
/// Skrypty ruchu NPC (`wNPCMovementScriptPointerTableNum` ≠ 0: Oak w Pallet Town, muzeum i sala w Pewter) —
/// późniejsze etapy.
pub fn run_npc_movement_script(gb: &mut Gb) {
    let on_door = gb.wram.movement_flags & (1 << BIT_STANDING_ON_DOOR) != 0;
    gb.wram.movement_flags &= !(1 << BIT_STANDING_ON_DOOR);
    if on_door {
        player_step_out_from_door(gb);
    }
}
