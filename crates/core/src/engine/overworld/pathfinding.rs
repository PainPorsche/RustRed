//! `engine/overworld/pathfinding.asm`: położenie gracza względem NPC, droga NPC do gracza, kroki NPC jako przyciski
//! (ETAP R8a).

use crate::home::pathfinding::{W_NPC_MOVEMENT_DIRECTIONS2, calc_difference, divide_bytes};
use crate::hw::{
    BIT_PLAYER_LOWER_X, BIT_PLAYER_LOWER_Y, NPC_MOVEMENT_DOWN, NPC_MOVEMENT_LEFT, NPC_MOVEMENT_RIGHT,
    NPC_MOVEMENT_UP, PAD_DOWN, PAD_LEFT, PAD_RIGHT, PAD_UP, sprite1,
};
use crate::mem::Gb;

/// Położenie gracza względem NPC (`hNPCPlayerYDistance`, `hNPCPlayerXDistance` w krokach,
/// `hNPCPlayerRelativePosFlags`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RelativePos {
    /// Odległość w pionie w krokach.
    pub y_distance: u8,
    /// Odległość w poziomie w krokach.
    pub x_distance: u8,
    /// Bity `BIT_PLAYER_LOWER_Y`, `BIT_PLAYER_LOWER_X`.
    pub flags: u8,
}

/// Odległość gracza od NPC `npc_offset` (`hNPCSpriteOffset` = numer × $10) w krokach i strony (z punktu widzenia
/// NPC albo — przy `perspective` ≠ 0 — gracza).
///
/// # Źródło asm
/// `engine/overworld/pathfinding.asm` → `CalcPositionOfPlayerRelativeToNPC` (`CalcDifference` pozycji na ekranie,
/// `DivideBytes` przez 16, odwrócenie flag przy `hNPCPlayerRelativePosPerspective`).
///
/// # Zgodność ze sprzętem
/// `hDividend2` (ten sam bajt co `hIsToggleableObjectOff`) zostaje z odległością w poziomie w pikselach.
pub fn calc_position_of_player_relative_to_npc(gb: &mut Gb, npc_offset: u8, perspective: u8) -> RelativePos {
    let player_y = gb.wram.spr1(sprite1::Y_PIXELS);
    let player_x = gb.wram.spr1(sprite1::X_PIXELS);
    let mut flags = 0;
    let (dy, npc_north) = calc_difference(gb.wram.spr1(npc_offset.wrapping_add(sprite1::Y_PIXELS)), player_y);
    if npc_north {
        flags |= 1 << BIT_PLAYER_LOWER_Y;
    }
    let y_distance = divide_bytes(dy, 16);
    let (dx, npc_west) = calc_difference(gb.wram.spr1(npc_offset.wrapping_add(sprite1::X_PIXELS)), player_x);
    if npc_west {
        flags |= 1 << BIT_PLAYER_LOWER_X;
    }
    gb.hram.is_toggleable_object_off = dx; // hDividend2
    let x_distance = divide_bytes(dx, 16);
    if perspective != 0 {
        flags = !flags & 3;
    }
    RelativePos {
        y_distance,
        x_distance,
        flags,
    }
}

/// Droga NPC do gracza do `wNPCMovementDirections2` (zakończona $FF): na zmianę skraca większą z odległości.
///
/// # Źródło asm
/// `engine/overworld/pathfinding.asm` → `FindPathToPlayer` (`hFindPathFlags`, `hFindPathYProgress`,
/// `hFindPathXProgress`, `.yDistanceGreater`, `.playerIsLeftOfNPC`, `.playerIsAboveNPC`).
///
/// # Zgodność ze sprzętem
/// Przy równych odległościach wybierany jest krok w poziomie (`cp d` / `jr c`).
///
/// # Uproszczenia
/// Zmienne robocze `hFindPath*` są lokalne.
pub fn find_path_to_player(gb: &mut Gb, pos: RelativePos) {
    let (mut y_progress, mut x_progress) = (0_u8, 0_u8);
    let mut at = W_NPC_MOVEMENT_DIRECTIONS2;
    loop {
        let (d, _) = calc_difference(pos.y_distance, y_progress);
        let (e, _) = calc_difference(pos.x_distance, x_progress);
        if d == 0 && e == 0 {
            break;
        }
        let direction = if e >= d {
            x_progress = x_progress.wrapping_add(1);
            if pos.flags & (1 << BIT_PLAYER_LOWER_X) != 0 {
                NPC_MOVEMENT_LEFT
            } else {
                NPC_MOVEMENT_RIGHT
            }
        } else {
            y_progress = y_progress.wrapping_add(1);
            if pos.flags & (1 << BIT_PLAYER_LOWER_Y) != 0 {
                NPC_MOVEMENT_UP
            } else {
                NPC_MOVEMENT_DOWN
            }
        };
        gb.write_address(at, direction);
        at = at.wrapping_add(1);
    }
    gb.write_address(at, 0xFF);
}

/// Pierwsze `count` kroków z `wNPCMovementDirections2`, od końca, jako przyciski do `wSimulatedJoypadStatesEnd`.
///
/// # Źródło asm
/// `engine/overworld/pathfinding.asm` → `ConvertNPCMovementDirectionsToJoypadMasks` (`wNPCMovementDirections2Index
/// = count`), `ConvertNPCMovementDirectionToJoypadMask` (`NPCMovementDirectionsToJoypadMasksTable`, inny bajt → $FF).
pub fn convert_npc_movement_directions_to_joypad_masks(gb: &mut Gb, count: u8) {
    gb.wram.npc_movement_directions2_index = count;
    let end = crate::mem::Gb::address_of("wSimulatedJoypadStatesEnd").unwrap_or(0xCCD3);
    for i in 0..u16::from(count) {
        let source = W_NPC_MOVEMENT_DIRECTIONS2
            .wrapping_add(u16::from(count))
            .wrapping_sub(1)
            .wrapping_sub(i);
        let mask = match gb.read_address(source).unwrap_or(0xFF) {
            NPC_MOVEMENT_UP => PAD_UP,
            NPC_MOVEMENT_DOWN => PAD_DOWN,
            NPC_MOVEMENT_LEFT => PAD_LEFT,
            NPC_MOVEMENT_RIGHT => PAD_RIGHT,
            _ => 0xFF,
        };
        gb.write_address(end.wrapping_add(i), mask);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::tests::test_gb;

    #[test]
    fn droga_najpierw_wieksza_odleglosc() {
        let mut gb = test_gb();
        // 2 kroki w górę, 1 w lewo: najpierw pion (2 > 1), potem po równo — poziom.
        let pos = RelativePos {
            y_distance: 2,
            x_distance: 1,
            flags: (1 << BIT_PLAYER_LOWER_Y) | (1 << BIT_PLAYER_LOWER_X),
        };
        find_path_to_player(&mut gb, pos);
        let path: Vec<u8> = (0..4)
            .map(|i| gb.read_address(W_NPC_MOVEMENT_DIRECTIONS2 + i).unwrap())
            .collect();
        assert_eq!(path, [NPC_MOVEMENT_UP, NPC_MOVEMENT_LEFT, NPC_MOVEMENT_UP, 0xFF]);
        convert_npc_movement_directions_to_joypad_masks(&mut gb, 3);
        let end = crate::mem::Gb::address_of("wSimulatedJoypadStatesEnd").unwrap();
        let masks: Vec<u8> = (0..3).map(|i| gb.read_address(end + i).unwrap()).collect();
        assert_eq!(masks, [PAD_UP, PAD_LEFT, PAD_UP]);
    }
}
