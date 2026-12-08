//! `engine/overworld/auto_movement.asm`: `PlayerStepOutFromDoor`, skrypt ruchu Oaka w Pallet Town (ETAP R8a).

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

/// `RLEList_ProfOakWalkToLab`: kroki Oaka do laboratorium (kierunek, liczba).
const RLE_PROF_OAK_WALK_TO_LAB: [(u8, u8); 6] = [
    (crate::hw::NPC_MOVEMENT_DOWN, 5),
    (crate::hw::NPC_MOVEMENT_LEFT, 1),
    (crate::hw::NPC_MOVEMENT_DOWN, 5),
    (crate::hw::NPC_MOVEMENT_RIGHT, 3),
    (crate::hw::NPC_MOVEMENT_UP, 1),
    (crate::hw::NPC_CHANGE_FACING, 1),
];
/// `RLEList_PlayerWalkToLab`: przyciski gracza za Oakiem (od końca listy).
const RLE_PLAYER_WALK_TO_LAB: [(u8, u8); 5] = [
    (crate::hw::PAD_UP, 2),
    (crate::hw::PAD_RIGHT, 3),
    (PAD_DOWN, 5),
    (crate::hw::PAD_LEFT, 1),
    (PAD_DOWN, 6),
];

/// Krok skryptu ruchu Oaka w Pallet Town (`wNPCMovementScriptFunctionNum`).
///
/// # Źródło asm
/// `engine/overworld/auto_movement.asm` → `PalletMovementScriptPointerTable`: `PalletMovementScript_OakMoveLeft`
/// (gracz na prawym polu ścieżki: Oak `wXCoord − 10` kroków w lewo, `MoveSprite`; inaczej od razu krok 3),
/// `PalletMovementScript_PlayerMoveLeft` (po ruchu Oaka gracz tyle samo w lewo —
/// `ConvertNPCMovementDirectionsToJoypadMasks`), `PalletMovementScript_WaitAndWalkToLab`,
/// `PalletMovementScript_WalkToLab` (`RLEList_PlayerWalkToLab` do symulowanych przycisków, `RLEList_ProfOakWalkToLab`
/// do `wNPCMovementDirections2`, Oak jako `wNPCMovementScriptSpriteOffset`), `PalletMovementScript_Done`
/// (`HideObject` Oaka, `EndNPCMovementScript`).
///
/// # Uproszczenia
/// Muzyka (`BIT_NO_MAP_MUSIC` ustawiany, ale dźwięku nie ma).
pub fn pallet_movement_script(gb: &mut Gb) {
    use crate::home::map_objects::decode_rle_list;
    use crate::home::pathfinding::{W_NPC_MOVEMENT_DIRECTIONS2, move_sprite, read_list};
    use crate::hw::{
        BIT_INIT_SCRIPTED_MOVEMENT, BIT_NO_MAP_MUSIC, BIT_SCRIPTED_NPC_MOVEMENT, NPC_MOVEMENT_LEFT,
    };
    let end = Gb::address_of("wSimulatedJoypadStatesEnd").unwrap_or(0xCCD3);
    match gb.wram.npc_movement_script_function_num {
        0 => {
            let steps = gb.wram.x_coord.wrapping_sub(10);
            gb.write_symbol("wNumStepsToTake", steps);
            if steps == 0 {
                gb.wram.npc_movement_script_function_num = 3;
            } else {
                crate::home::tilemap::fill_memory(
                    gb,
                    W_NPC_MOVEMENT_DIRECTIONS2,
                    u16::from(steps),
                    NPC_MOVEMENT_LEFT,
                );
                gb.write_address(W_NPC_MOVEMENT_DIRECTIONS2.wrapping_add(u16::from(steps)), 0xFF);
                let sprite = gb.wram.sprite_index;
                gb.write_symbol("hSpriteIndex", sprite);
                let list = read_list(gb, W_NPC_MOVEMENT_DIRECTIONS2);
                move_sprite(gb, sprite, &list);
                gb.wram.npc_movement_script_function_num = 1;
            }
            gb.wram.status_flags7 |= 1 << BIT_NO_MAP_MUSIC;
            gb.wram.joy_ignore = PAD_SELECT | PAD_START | PAD_CTRL_PAD;
        }
        1 => {
            if gb.wram.status_flags5 & (1 << BIT_SCRIPTED_NPC_MOVEMENT) != 0 {
                return;
            }
            let steps = gb.read_symbol("wNumStepsToTake").unwrap_or(0);
            gb.wram.simulated_joypad_states_index = steps;
            crate::engine::overworld::pathfinding::convert_npc_movement_directions_to_joypad_masks(gb, steps);
            start_simulating_joypad_states(gb);
            gb.wram.npc_movement_script_function_num = 2;
        }
        2 | 3 => {
            if gb.wram.npc_movement_script_function_num == 2 && gb.wram.simulated_joypad_states_index != 0 {
                return;
            }
            gb.wram.override_simulated_joypad_states_mask = 0;
            gb.wram.npc_movement_script_sprite_offset = gb.wram.sprite_index.rotate_left(4);
            gb.wram.set_spr2(crate::hw::sprite2::MOVEMENT_BYTE1, 0);
            let count = decode_rle_list(gb, end, &RLE_PLAYER_WALK_TO_LAB);
            gb.wram.simulated_joypad_states_index = count.wrapping_sub(1);
            decode_rle_list(gb, W_NPC_MOVEMENT_DIRECTIONS2, &RLE_PROF_OAK_WALK_TO_LAB);
            gb.wram.status_flags4 &= !(1 << BIT_INIT_SCRIPTED_MOVEMENT);
            gb.wram.status_flags5 |= 1 << BIT_SCRIPTED_MOVEMENT_STATE;
            gb.wram.npc_movement_script_function_num = 4;
        }
        4 => {
            if gb.wram.simulated_joypad_states_index != 0 {
                return;
            }
            if let Some(index) =
                crate::engine::overworld::toggleable_objects::toggle_index(gb, crate::hw::PALLET_TOWN, 1)
            {
                gb.wram.toggleable_object_index = index; // TOGGLE_PALLET_TOWN_OAK
                crate::engine::overworld::toggleable_objects::hide_object(gb);
            }
            gb.wram.status_flags5 &= !(1 << BIT_SCRIPTED_MOVEMENT_STATE);
            gb.wram.status_flags4 &= !(1 << BIT_INIT_SCRIPTED_MOVEMENT);
            crate::home::npc_movement::end_npc_movement_script(gb);
        }
        _ => {}
    }
}

/// `wEngagedTrainerClass` ($CD2D).
const W_ENGAGED_TRAINER_CLASS: u16 = 0xCD2D;
/// `wSpriteStateData2`.
const W_SPRITE_STATE_DATA2: u16 = 0xC200;
/// `wMapSpriteData`.
const W_MAP_SPRITE_DATA: u16 = 0xD4E4;

/// Po walce trener `wSpriteIndex` zostaje w miejscu (bajty ruchu `STAY` / `NONE`) — poza rywalem i Rocketami
/// w Pokémon Tower 7F.
///
/// # Źródło asm
/// `engine/overworld/auto_movement.asm` → `SetEnemyTrainerToStayAndFaceAnyDirection` (`RivalIDs`: porównanie
/// z `wEngagedTrainerClass`), `home/map_objects.asm` → `SetSpriteMovementBytesToFF`,
/// `GetSpriteMovementByte1Pointer`, `GetSpriteMovementByte2Pointer`.
pub fn set_enemy_trainer_to_stay_and_face_any_direction(gb: &mut Gb) {
    if gb.wram.cur_map == crate::hw::POKEMON_TOWER_7F {
        return;
    }
    let engaged = gb.r8(W_ENGAGED_TRAINER_CLASS);
    let rivals = [
        crate::engine::battle::consts::OPP_RIVAL1,
        crate::hw::OPP_ID_OFFSET.wrapping_add(crate::engine::battle::get_trainer_name::RIVAL2),
        crate::hw::OPP_ID_OFFSET.wrapping_add(crate::engine::battle::get_trainer_name::RIVAL3),
    ];
    if rivals.contains(&engaged) {
        return;
    }
    let index = gb.wram.sprite_index;
    gb.write_symbol("hSpriteIndex", index);
    gb.w8(
        W_SPRITE_STATE_DATA2 | u16::from(index.rotate_left(4).wrapping_add(6)),
        0xFF,
    ); // STAY
    let byte2 = W_MAP_SPRITE_DATA.wrapping_add(u16::from(index.wrapping_sub(1).wrapping_mul(2)));
    gb.w8(byte2, 0xFF); // NONE
}
