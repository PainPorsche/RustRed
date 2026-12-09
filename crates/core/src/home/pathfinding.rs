//! `home/pathfinding.asm`: `MoveSprite`, `CalcDifference`, `DivideBytes` (ETAP R8a).

use crate::home::map_objects::set_sprite_movement_bytes_to_ff;
use crate::hw::{BIT_SCRIPTED_NPC_MOVEMENT, sprite2};
use crate::mem::Gb;

/// `wNPCMovementDirections`.
pub const W_NPC_MOVEMENT_DIRECTIONS: u16 = 0xCC5B;
/// `wNPCMovementDirections2`.
pub const W_NPC_MOVEMENT_DIRECTIONS2: u16 = 0xCC97;

/// Zleca sprite'owi `sprite` (`hSpriteIndex`) kroki z listy `list` (kopiowanej do $FF włącznie; bez $FF na końcu —
/// dopisywane).
///
/// # Źródło asm
/// `home/pathfinding.asm` → `MoveSprite` (`SetSpriteMovementBytesToFF`, dalej [`move_sprite_`]).
///
/// # Zgodność ze sprzętem
/// Same dane — kroki wykonuje `UpdateNPCSprite` w kolejnych klatkach.
///
/// # Uproszczenia
/// Źródło (`de`: stała w ROM-ie albo `wNPCMovementDirections2`) podaje wywołujący jako listę ([`read_list`]).
pub fn move_sprite(gb: &mut Gb, sprite: u8, list: &[u8]) {
    set_sprite_movement_bytes_to_ff(gb, sprite);
    move_sprite_(gb, sprite, list);
}

/// [`move_sprite`] bez `SetSpriteMovementBytesToFF` (podejście trenera, ETAP R25).
///
/// # Źródło asm
/// `home/pathfinding.asm` → `MoveSprite_` (bajt ruchu 1 = 0, kopia do `wNPCMovementDirections`,
/// `wNPCNumScriptedSteps` = liczba bajtów z $FF, `set BIT_SCRIPTED_NPC_MOVEMENT`,
/// `wOverrideSimulatedJoypadStatesMask = wSimulatedJoypadStatesEnd = 0`, `wJoyIgnore = $FF`,
/// `wUnusedOverrideSimulatedJoypadStatesIndex = $FF`).
///
/// # Uproszczenia
/// Jak [`move_sprite`].
pub fn move_sprite_(gb: &mut Gb, sprite: u8, list: &[u8]) {
    gb.wram
        .set_spr2(sprite.wrapping_shl(4) | sprite2::MOVEMENT_BYTE1, 0);
    let mut count = 0_u8;
    for &value in list.iter().chain(std::iter::once(&0xFF)) {
        gb.write_address(W_NPC_MOVEMENT_DIRECTIONS.wrapping_add(u16::from(count)), value);
        count = count.wrapping_add(1);
        if value == 0xFF {
            break;
        }
    }
    gb.wram.npc_num_scripted_steps = count;
    gb.wram.status_flags5 |= 1 << BIT_SCRIPTED_NPC_MOVEMENT;
    gb.wram.override_simulated_joypad_states_mask = 0;
    gb.write_symbol("wSimulatedJoypadStatesEnd", 0);
    gb.wram.joy_ignore = 0xFF;
    gb.wram.unused_override_simulated_joypad_states_index = 0xFF;
}

/// Lista bajtów od adresu `at` do $FF (bez $FF), najwyżej 255.
#[must_use]
pub fn read_list(gb: &Gb, at: u16) -> Vec<u8> {
    (0..255_u16)
        .map(|i| gb.read_address(at.wrapping_add(i)).unwrap_or(0xFF))
        .take_while(|b| *b != 0xFF)
        .collect()
}

/// |a − b| i czy a < b.
///
/// # Źródło asm
/// `home/pathfinding.asm` → `CalcDifference`.
#[must_use]
pub const fn calc_difference(a: u8, b: u8) -> (u8, bool) {
    if a >= b { (a - b, false) } else { (b - a, true) }
}

/// Iloraz całkowity `dividend / divisor` (0 dla dzielnej 0).
///
/// # Źródło asm
/// `home/pathfinding.asm` → `DivideBytes` (odejmowanie w pętli).
#[must_use]
pub const fn divide_bytes(dividend: u8, divisor: u8) -> u8 {
    if dividend == 0 || divisor == 0 {
        return 0;
    }
    dividend / divisor
}
