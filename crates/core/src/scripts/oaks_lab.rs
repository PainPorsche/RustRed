//! `scripts/OaksLab.asm`: laboratorium Oaka — wejście za Oakiem, rozmowa z rywalem i mowa o wyborze Pokémona
//! (ETAP R8a; wybór startera i dalej — R8b).

use crate::engine::overworld::toggleable_objects::{toggle_index, toggle_object};
use crate::exec::GameResult;
use crate::home::map_objects::{
    decode_rle_list, set_sprite_facing_direction_and_delay, start_simulating_joypad_states,
};
use crate::home::palettes::delay3;
use crate::home::pathfinding::move_sprite;
use crate::home::text_script::display_text_id;
use crate::hw::{
    BIT_NO_AUTO_TEXT_BOX, BIT_NO_BATTLES, BIT_NO_MAP_MUSIC, BIT_SCRIPTED_NPC_MOVEMENT,
    EVENT_FOLLOWED_OAK_INTO_LAB, EVENT_FOLLOWED_OAK_INTO_LAB_2, EVENT_OAK_APPEARED_IN_PALLET,
    EVENT_OAK_ASKED_TO_CHOOSE_MON, EVENT_PALLET_AFTER_GETTING_POKEBALLS_2, NPC_MOVEMENT_UP, PAD_CTRL_PAD,
    PAD_SELECT, PAD_START, PAD_UP, PLAYER_DIR_UP, SPRITE_FACING_DOWN, SPRITE_FACING_UP,
};
use crate::mem::Gb;
use crate::scripts::text_id;

/// `OAKSLAB_RIVAL` (`object_const_def` w `data/maps/objects/OaksLab.asm`).
const OAKSLAB_RIVAL: u8 = 1;
/// `OAKSLAB_OAK1`: Oak przy stole.
const OAKSLAB_OAK1: u8 = 5;
/// `OAKSLAB_OAK2`: Oak wchodzący z gracza.
const OAKSLAB_OAK2: u8 = 8;
/// `OakEntryMovement`: Oak idzie 3 kroki w górę.
const OAK_ENTRY_MOVEMENT: [u8; 3] = [NPC_MOVEMENT_UP; 3];
/// `PlayerEntryMovementRLE`: gracz 8 razy w górę.
const PLAYER_ENTRY_MOVEMENT_RLE: [(u8, u8); 1] = [(PAD_UP, 8)];

/// Skrypt laboratorium Oaka: `wOaksLabCurScript` wybiera krok.
///
/// # Źródło asm
/// `scripts/OaksLab.asm` → `OaksLab_Script` (`wAutoTextBoxDrawingControl = 1 << BIT_NO_AUTO_TEXT_BOX`,
/// `wDoNotWaitForButtonPressAfterDisplayingText = 0`), `OaksLabDefaultScript` (po pojawieniu się Oaka w Pallet:
/// `ShowObject` Oaka przy wejściu), `OaksLabOakEntersLabScript` (`MoveSprite` `OakEntryMovement`),
/// `OaksLabToggleOaksScript` (po ruchu zamiana Oaka przy wejściu na Oaka przy stole), `OaksLabPlayerEntersLabScript`
/// (`PlayerEntryMovementRLE`, rywal i Oak patrzą w dół), `OaksLabFollowedOakScript` (po krokach gracza:
/// `EVENT_FOLLOWED_OAK_INTO_LAB(_2)`, rywal patrzy w górę), `OaksLabOakChooseMonSpeechScript` (4 teksty z `Delay3`,
/// `EVENT_OAK_ASKED_TO_CHOOSE_MON`), `OaksLabPlayerDontGoAwayScript` (gracz w `wYCoord` = 6: „Hey! Don't go away
/// yet!” i krok w górę), `OaksLabPlayerForcedToWalkBackScript`.
///
/// # Uproszczenia
/// Muzyka pominięta; `OaksLabLoadTextPointers2Script` (po Poké Ballach) i kroki od `OaksLabChoseStarterScript` —
/// R8b/R8c (tu nic się nie dzieje).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
#[allow(clippy::too_many_lines)] // jedna tablica `OaksLab_ScriptPointers` (kroki 0–7)
pub async fn oaks_lab_script(gb: &mut Gb) -> GameResult {
    let _ = gb.wram.event(EVENT_PALLET_AFTER_GETTING_POKEBALLS_2); // OaksLabLoadTextPointers2Script — R8c
    gb.wram.auto_text_box_drawing_control = 1 << BIT_NO_AUTO_TEXT_BOX;
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 0;
    let current = gb.read_symbol("wOaksLabCurScript").unwrap_or(0);
    let next = |gb: &mut Gb, n: u8| {
        gb.write_symbol("wOaksLabCurScript", n);
    };
    let lab = gb.wram.cur_map;
    match current {
        0 => {
            if !gb.wram.event(EVENT_OAK_APPEARED_IN_PALLET) || gb.wram.npc_movement_script_function_num != 0 {
                return Ok(());
            }
            if let Some(index) = toggle_index(gb, lab, OAKSLAB_OAK2) {
                gb.wram.toggleable_object_index = index; // TOGGLE_OAKS_LAB_OAK_2
                toggle_object(gb, true).await;
            }
            gb.wram.status_flags4 &= !(1 << BIT_NO_BATTLES);
            next(gb, 1);
        }
        1 => {
            gb.write_symbol("hSpriteIndex", OAKSLAB_OAK2);
            move_sprite(gb, OAKSLAB_OAK2, &OAK_ENTRY_MOVEMENT);
            next(gb, 2);
        }
        2 => {
            if gb.wram.status_flags5 & (1 << BIT_SCRIPTED_NPC_MOVEMENT) != 0 {
                return Ok(());
            }
            if let Some(index) = toggle_index(gb, lab, OAKSLAB_OAK2) {
                gb.wram.toggleable_object_index = index;
                toggle_object(gb, false).await;
            }
            if let Some(index) = toggle_index(gb, lab, OAKSLAB_OAK1) {
                gb.wram.toggleable_object_index = index; // TOGGLE_OAKS_LAB_OAK_1
                toggle_object(gb, true).await;
            }
            next(gb, 3);
        }
        3 => {
            delay3(gb).await;
            let end = Gb::address_of("wSimulatedJoypadStatesEnd").unwrap_or(0xCCD3);
            let count = decode_rle_list(gb, end, &PLAYER_ENTRY_MOVEMENT_RLE);
            gb.wram.simulated_joypad_states_index = count.wrapping_sub(1);
            start_simulating_joypad_states(gb);
            set_sprite_facing_direction_and_delay(gb, OAKSLAB_RIVAL, SPRITE_FACING_DOWN).await;
            set_sprite_facing_direction_and_delay(gb, OAKSLAB_OAK1, SPRITE_FACING_DOWN).await;
            next(gb, 4);
        }
        4 => {
            if gb.wram.simulated_joypad_states_index != 0 {
                return Ok(());
            }
            gb.wram.set_event(EVENT_FOLLOWED_OAK_INTO_LAB, true);
            gb.wram.set_event(EVENT_FOLLOWED_OAK_INTO_LAB_2, true);
            set_sprite_facing_direction_and_delay(gb, OAKSLAB_RIVAL, SPRITE_FACING_UP).await;
            crate::home::update_sprites::update_sprites_split(gb).await;
            gb.wram.status_flags7 &= !(1 << BIT_NO_MAP_MUSIC);
            next(gb, 5);
        }
        5 => {
            gb.wram.joy_ignore = PAD_SELECT | PAD_START | PAD_CTRL_PAD;
            let texts = [
                "OaksLabRivalFedUpWithWaitingText",
                "OaksLabOakChooseMonText",
                "OaksLabRivalWhatAboutMeText",
                "OaksLabOakBePatientText",
            ];
            for (i, label) in texts.into_iter().enumerate() {
                gb.hram.text_id = text_id(gb, label);
                display_text_id(gb).await?;
                if i < 3 {
                    delay3(gb).await;
                }
            }
            gb.wram.set_event(EVENT_OAK_ASKED_TO_CHOOSE_MON, true);
            gb.wram.joy_ignore = 0;
            next(gb, 6);
        }
        6 => {
            if gb.wram.y_coord != 6 {
                return Ok(());
            }
            set_sprite_facing_direction_and_delay(gb, OAKSLAB_OAK1, SPRITE_FACING_DOWN).await;
            set_sprite_facing_direction_and_delay(gb, OAKSLAB_RIVAL, SPRITE_FACING_DOWN).await;
            crate::home::update_sprites::update_sprites_split(gb).await;
            gb.hram.text_id = text_id(gb, "OaksLabOakDontGoAwayYetText");
            display_text_id(gb).await?;
            gb.wram.simulated_joypad_states_index = 1;
            gb.write_symbol("wSimulatedJoypadStatesEnd", PAD_UP);
            start_simulating_joypad_states(gb);
            gb.wram.player_moving_direction = PLAYER_DIR_UP;
            next(gb, 7);
        }
        7 => {
            if gb.wram.simulated_joypad_states_index != 0 {
                return Ok(());
            }
            delay3(gb).await;
            next(gb, 6);
        }
        _ => {}
    }
    Ok(())
}
