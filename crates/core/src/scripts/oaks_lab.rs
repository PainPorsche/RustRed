//! `scripts/OaksLab.asm`: laboratorium Oaka — wejście za Oakiem, rozmowa z rywalem, mowa o wyborze Pokémona
//! (ETAP R8a), wybór startera, starter rywala i wyzwanie (ETAP R8b), walka z rywalem i jego wyjście (ETAP R24).

use crate::engine::events::heal_party::heal_party;
use crate::engine::events::starter_dex::starter_dex;
use crate::engine::items::inventory::remove_item_from_inventory;
use crate::engine::overworld::pathfinding::{calc_position_of_player_relative_to_npc, find_path_to_player};
use crate::engine::overworld::toggleable_objects::{toggle_index, toggle_object};
use crate::engine::overworld::trainer_sight::{
    H_SPRITE_MAP_X_COORD, H_SPRITE_MAP_Y_COORD, H_SPRITE_SCREEN_X_COORD, H_SPRITE_SCREEN_Y_COORD,
    get_sprite_position1, set_sprite_position1,
};
use crate::engine::pokemon::add_mon::add_party_mon;
use crate::exec::GameResult;
use crate::home::delay::delay_frames;
use crate::home::give::give_item;
use crate::home::map_objects::{
    decode_rle_list, is_item_in_bag, set_sprite_facing_direction_and_delay, start_simulating_joypad_states,
};
use crate::home::names::get_mon_name;
use crate::home::palettes::delay3;
use crate::home::pathfinding::{
    W_NPC_MOVEMENT_DIRECTIONS, W_NPC_MOVEMENT_DIRECTIONS2, move_sprite, read_list,
};
use crate::home::reload_tiles::reload_map_data;
use crate::home::text::{Src, print_text};
use crate::home::text_script::{TEXT_POINTERS2, display_text_id};
use crate::home::tilemap::fill_memory;
use crate::home::trainers::{
    BIT_PRINT_END_BATTLE_TEXT, BIT_TALKED_TO_TRAINER, save_end_battle_text_pointers,
};
use crate::home::vblank::delay_frame;
use crate::home::window::enable_auto_text_box_drawing;
use crate::home::yes_no::yes_no_choice;
use crate::hw::{
    BIT_GOT_STARTER, BIT_NO_AUTO_TEXT_BOX, BIT_NO_BATTLES, BIT_NO_MAP_MUSIC, BIT_NO_TEXT_DELAY,
    BIT_SCRIPTED_NPC_MOVEMENT, EVENT_1ST_ROUTE22_RIVAL_BATTLE, EVENT_2ND_ROUTE22_RIVAL_BATTLE,
    EVENT_BATTLED_RIVAL_IN_OAKS_LAB, EVENT_BEAT_ROUTE22_RIVAL_1ST_BATTLE, EVENT_FOLLOWED_OAK_INTO_LAB,
    EVENT_FOLLOWED_OAK_INTO_LAB_2, EVENT_GOT_POKEBALLS_FROM_OAK, EVENT_GOT_POKEDEX, EVENT_GOT_STARTER,
    EVENT_OAK_APPEARED_IN_PALLET, EVENT_OAK_ASKED_TO_CHOOSE_MON, EVENT_OAK_GOT_PARCEL,
    EVENT_PALLET_AFTER_GETTING_POKEBALLS, EVENT_PALLET_AFTER_GETTING_POKEBALLS_2,
    EVENT_ROUTE22_RIVAL_WANTS_BATTLE, NPC_CHANGE_FACING, NPC_MOVEMENT_DOWN, NPC_MOVEMENT_LEFT,
    NPC_MOVEMENT_RIGHT, NPC_MOVEMENT_UP, PAD_CTRL_PAD, PAD_SELECT, PAD_START, PAD_UP, PLAYER_DIR_UP,
    SPRITE_FACING_DOWN, SPRITE_FACING_LEFT, SPRITE_FACING_RIGHT, SPRITE_FACING_UP, sprite1, sprite2,
};
use crate::mem::Gb;
use crate::scripts::text_id;
use crate::scripts::viridian_mart::OAKS_PARCEL;

/// `OAKSLAB_RIVAL` (`object_const_def` w `data/maps/objects/OaksLab.asm`).
const OAKSLAB_RIVAL: u8 = 1;
/// `OAKSLAB_CHARMANDER_POKE_BALL`.
const OAKSLAB_CHARMANDER_POKE_BALL: u8 = 2;
/// `OAKSLAB_SQUIRTLE_POKE_BALL`.
const OAKSLAB_SQUIRTLE_POKE_BALL: u8 = 3;
/// `OAKSLAB_BULBASAUR_POKE_BALL`.
const OAKSLAB_BULBASAUR_POKE_BALL: u8 = 4;
/// `OAKSLAB_OAK1`: Oak przy stole.
const OAKSLAB_OAK1: u8 = 5;
/// `OAKSLAB_OAK2`: Oak wchodzący z gracza.
const OAKSLAB_OAK2: u8 = 8;
/// `OakEntryMovement`: Oak idzie 3 kroki w górę.
const OAK_ENTRY_MOVEMENT: [u8; 3] = [NPC_MOVEMENT_UP; 3];
/// `OaksLabRivalStartsExitScript.RivalExitMovement`: obrót i 5 kroków w dół (pierwszy bajt nadpisuje potem
/// kierunek zależny od pozycji gracza).
const RIVAL_EXIT_MOVEMENT: [u8; 6] = [
    NPC_CHANGE_FACING,
    NPC_MOVEMENT_DOWN,
    NPC_MOVEMENT_DOWN,
    NPC_MOVEMENT_DOWN,
    NPC_MOVEMENT_DOWN,
    NPC_MOVEMENT_DOWN,
];
/// `OAKSLAB_POKEDEX1`.
const OAKSLAB_POKEDEX1: u8 = 6;
/// `OAKSLAB_POKEDEX2`.
const OAKSLAB_POKEDEX2: u8 = 7;
/// `SCRIPT_OAKSLAB_RIVAL_ARRIVES_AT_OAKS_REQUEST`.
const SCRIPT_OAKSLAB_RIVAL_ARRIVES_AT_OAKS_REQUEST: u8 = 15;
/// `SCRIPT_OAKSLAB_OAK_GIVES_POKEDEX`.
const SCRIPT_OAKSLAB_OAK_GIVES_POKEDEX: u8 = 16;
/// `SCRIPT_OAKSLAB_RIVAL_LEAVES_WITH_POKEDEX`.
const SCRIPT_OAKSLAB_RIVAL_LEAVES_WITH_POKEDEX: u8 = 17;
/// `SCRIPT_OAKSLAB_NOOP`.
const SCRIPT_OAKSLAB_NOOP: u8 = 18;
/// `SCRIPT_PALLETTOWN_DAISY`.
const SCRIPT_PALLETTOWN_DAISY: u8 = 5;
/// `VIRIDIANCITY_OLD_MAN_SLEEPY` (`TOGGLE_LYING_OLD_MAN`).
const VIRIDIANCITY_OLD_MAN_SLEEPY: u8 = 5;
/// `VIRIDIANCITY_OLD_MAN` (`TOGGLE_OLD_MAN`).
const VIRIDIANCITY_OLD_MAN: u8 = 7;
/// `ROUTE22_RIVAL1` (`TOGGLE_ROUTE_22_RIVAL_1`).
const ROUTE22_RIVAL1: u8 = 1;
/// `POKE_BALL`.
const POKE_BALL: u8 = 0x04;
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
/// Kroki 8–11 (ETAP R8b): `OaksLabChoseStarterScript` (rywal idzie do Poké Balla — droga zależy od startera
/// gracza i jego pozycji), `OaksLabRivalChoosesStarterScript` („I'll take this one!”, `HideObject`, „received”,
/// `EVENT_GOT_STARTER`), `OaksLabRivalChallengesPlayerScript` (gracz w `wYCoord` = 6: rywal patrzy w dół, „I'll
/// take you on!”, droga do gracza z `FindPathToPlayer`), `OaksLabRivalStartBattleScript`.
///
/// Kroki 11–14 (ETAP R24): `OaksLabRivalStartBattleScript` (`OPP_RIVAL1`, numer drużyny ze startera rywala,
/// `GetSpritePosition1`, `SaveEndBattleTextPointers`, `BIT_TALKED_TO_TRAINER` i `BIT_PRINT_END_BATTLE_TEXT`),
/// `OaksLabRivalEndBattleScript` (`SetSpritePosition1`, rywal w dół, `HealParty`,
/// `EVENT_BATTLED_RIVAL_IN_OAKS_LAB`), `OaksLabRivalStartsExitScript` (20 klatek, „Smell you later!”,
/// `.RivalExitMovement` z pierwszym krokiem w prawo albo w lewo), `OaksLabPlayerWatchRivalExitScript` (gracz
/// patrzy za rywalem, `HideObject`, krok `SCRIPT_OAKSLAB_NOOP`).
///
/// Kroki 15–17 (ETAP R26): `OaksLabRivalArrivesAtOaksRequestScript` („Gramps!”, `OaksLabCalcRivalMovementScript`,
/// `ShowObject` rywala, droga w górę z `wNPCMovementDirections2`), `OaksLabOakGivesPokedexScript` (rozmowa,
/// `OaksLabRivalFaceUpOakFaceDownScript`, Pokédexy znikają ze stołu, `EVENT_GOT_POKEDEX`, `EVENT_OAK_GOT_PARCEL`,
/// starzec w Viridian City wstaje, rywal wraca tą samą drogą w dół), `OaksLabRivalLeavesWithPokedexScript`
/// (`HideObject` rywala, zdarzenia rywala na Route 22, `ShowObject` `TOGGLE_ROUTE_22_RIVAL_1`, Pallet Town na krok
/// Daisy); `OaksLabLoadTextPointers2Script` (po `EVENT_PALLET_AFTER_GETTING_POKEBALLS_2`).
///
/// # Uproszczenia
/// Muzyka pominięta (`PlayMusic`, `SFX_STOP_ALL_MUSIC`, `Music_RivalAlternateStart`, `PlayDefaultMusic`).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
#[allow(clippy::too_many_lines)] // jedna tablica `OaksLab_ScriptPointers` (kroki 0–18)
pub async fn oaks_lab_script(gb: &mut Gb) -> GameResult {
    if gb.wram.event(EVENT_PALLET_AFTER_GETTING_POKEBALLS_2) {
        gb.wram.cur_map_text_ptr = TEXT_POINTERS2; // OaksLabLoadTextPointers2Script
    }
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
        8 => {
            chose_starter_script(gb);
            next(gb, 9);
        }
        9 => {
            if gb.wram.status_flags5 & (1 << BIT_SCRIPTED_NPC_MOVEMENT) != 0 {
                return Ok(());
            }
            rival_chooses_starter_script(gb, lab).await?;
            next(gb, 10);
        }
        10 => {
            if gb.wram.y_coord != 6 {
                return Ok(());
            }
            set_sprite_facing_direction_and_delay(gb, OAKSLAB_RIVAL, SPRITE_FACING_DOWN).await;
            gb.wram.player_moving_direction = PLAYER_DIR_UP;
            gb.hram.text_id = text_id(gb, "OaksLabRivalIllTakeYouOnText");
            display_text_id(gb).await?;
            let mut pos = calc_position_of_player_relative_to_npc(gb, OAKSLAB_RIVAL.rotate_left(4), 1);
            pos.y_distance = pos.y_distance.wrapping_sub(1);
            find_path_to_player(gb, pos);
            gb.write_symbol("hSpriteIndex", OAKSLAB_RIVAL);
            let path = read_list(gb, W_NPC_MOVEMENT_DIRECTIONS2);
            move_sprite(gb, OAKSLAB_RIVAL, &path);
            next(gb, 11);
        }
        11 => {
            if gb.wram.status_flags5 & (1 << BIT_SCRIPTED_NPC_MOVEMENT) != 0 {
                return Ok(());
            }
            rival_start_battle_script(gb);
            next(gb, 12);
        }
        12 => {
            // OaksLabRivalEndBattleScript
            gb.wram.joy_ignore = PAD_CTRL_PAD;
            gb.wram.player_moving_direction = PLAYER_DIR_UP;
            crate::home::update_sprites::update_sprites_split(gb).await;
            gb.wram.sprite_index = OAKSLAB_RIVAL;
            set_sprite_position1(gb);
            set_sprite_facing_direction_and_delay(gb, OAKSLAB_RIVAL, SPRITE_FACING_DOWN).await;
            heal_party(gb);
            gb.wram.set_event(EVENT_BATTLED_RIVAL_IN_OAKS_LAB, true);
            next(gb, 13);
        }
        13 => {
            // OaksLabRivalStartsExitScript (muzyka pominięta)
            delay_frames(gb, 20).await;
            gb.hram.text_id = text_id(gb, "OaksLabRivalSmellYouLaterText");
            display_text_id(gb).await?;
            gb.write_symbol("hSpriteIndex", OAKSLAB_RIVAL);
            move_sprite(gb, OAKSLAB_RIVAL, &RIVAL_EXIT_MOVEMENT);
            let first = if gb.wram.x_coord == 4 {
                NPC_MOVEMENT_RIGHT
            } else {
                NPC_MOVEMENT_LEFT
            };
            gb.write_address(W_NPC_MOVEMENT_DIRECTIONS, first);
            next(gb, 14);
        }
        14 => {
            // OaksLabPlayerWatchRivalExitScript
            if gb.wram.status_flags5 & (1 << BIT_SCRIPTED_NPC_MOVEMENT) != 0 {
                let steps = gb.read_symbol("wNPCNumScriptedSteps").unwrap_or(0);
                let facing = match steps {
                    5 if gb.wram.x_coord == 4 => SPRITE_FACING_RIGHT,
                    5 => SPRITE_FACING_LEFT,
                    4 => SPRITE_FACING_DOWN,
                    _ => return Ok(()),
                };
                gb.wram.set_spr1(sprite1::FACING_DIRECTION, facing);
                return Ok(());
            }
            if let Some(index) = toggle_index(gb, lab, OAKSLAB_RIVAL) {
                gb.wram.toggleable_object_index = index; // TOGGLE_OAKS_LAB_RIVAL
                toggle_object(gb, false).await;
            }
            gb.wram.joy_ignore = 0;
            next(gb, SCRIPT_OAKSLAB_NOOP);
        }
        SCRIPT_OAKSLAB_RIVAL_ARRIVES_AT_OAKS_REQUEST => {
            rival_arrives_at_oaks_request_script(gb, lab).await?;
            next(gb, SCRIPT_OAKSLAB_OAK_GIVES_POKEDEX);
        }
        SCRIPT_OAKSLAB_OAK_GIVES_POKEDEX => {
            if gb.wram.status_flags5 & (1 << BIT_SCRIPTED_NPC_MOVEMENT) != 0 {
                return Ok(());
            }
            oak_gives_pokedex_script(gb, lab).await?;
            next(gb, SCRIPT_OAKSLAB_RIVAL_LEAVES_WITH_POKEDEX);
        }
        SCRIPT_OAKSLAB_RIVAL_LEAVES_WITH_POKEDEX => {
            if gb.wram.status_flags5 & (1 << BIT_SCRIPTED_NPC_MOVEMENT) != 0 {
                return Ok(());
            }
            rival_leaves_with_pokedex_script(gb, lab).await;
            next(gb, SCRIPT_OAKSLAB_NOOP);
        }
        _ => {}
    }
    Ok(())
}

/// `ShowObject`/`HideObject` obiektu `object` mapy `map` (globalny numer `TOGGLE_*` z `ToggleableObjectStates`).
async fn toggle(gb: &mut Gb, map: u8, object: u8, show: bool) {
    if let Some(index) = toggle_index(gb, map, object) {
        gb.wram.toggleable_object_index = index;
        toggle_object(gb, show).await;
    }
}

/// Numer mapy o etykiecie `label` (0, gdy brak).
fn map_id(gb: &Gb, label: &str) -> u8 {
    gb.data.map_by_label(label).map_or(0, |m| m.id)
}

/// `wNPCMovementDirections2`: `count` razy `direction` i `$FF`, potem `MoveSprite` rywala z tej listy.
fn move_rival(gb: &mut Gb, count: u8, direction: u8) {
    fill_memory(gb, W_NPC_MOVEMENT_DIRECTIONS2, u16::from(count), direction);
    gb.write_address(W_NPC_MOVEMENT_DIRECTIONS2.wrapping_add(u16::from(count)), 0xFF);
    gb.write_symbol("hSpriteIndex", OAKSLAB_RIVAL);
    let path = read_list(gb, W_NPC_MOVEMENT_DIRECTIONS2);
    move_sprite(gb, OAKSLAB_RIVAL, &path);
}

/// `OaksLabRivalArrivesAtOaksRequestScript`: „Gramps!”, rywal pojawia się w drzwiach i idzie w górę.
async fn rival_arrives_at_oaks_request_script(gb: &mut Gb, lab: u8) -> GameResult {
    gb.hram.joy_held = 0;
    enable_auto_text_box_drawing(gb);
    gb.hram.text_id = text_id(gb, "OaksLabRivalGrampsText");
    display_text_id(gb).await?;
    calc_rival_movement_script(gb);
    toggle(gb, lab, OAKSLAB_RIVAL, true).await; // TOGGLE_OAKS_LAB_RIVAL
    let count = gb.wram.npc_movement_directions2_index;
    gb.write_symbol("wSavedNPCMovementDirections2Index", count);
    move_rival(gb, count, NPC_MOVEMENT_UP);
    Ok(())
}

/// `OaksLabCalcRivalMovementScript`: pozycja rywala w drzwiach i liczba kroków w górę zależne od pozycji gracza
/// (pod Oakiem, nad nim, z lewej albo z prawej).
fn calc_rival_movement_script(gb: &mut Gb) {
    let (steps, screen_x, map_y) = match gb.wram.y_coord {
        3 => (4, 0x30, 11),
        1 => (2, 0x30, 9),
        _ => (3, if gb.wram.x_coord == 4 { 0x40 } else { 0x20 }, 10),
    };
    gb.write_address(H_SPRITE_SCREEN_Y_COORD, 0x7C);
    gb.write_address(H_SPRITE_MAP_X_COORD, 8);
    gb.wram.npc_movement_directions2_index = steps;
    gb.write_address(H_SPRITE_SCREEN_X_COORD, screen_x);
    gb.write_address(H_SPRITE_MAP_Y_COORD, map_y);
    gb.wram.sprite_index = OAKSLAB_RIVAL;
    set_sprite_position1(gb);
}

/// `OaksLabRivalFaceUpOakFaceDownScript` (Oak = `OAKSLAB_OAK2`, ukryty — jak w asm).
async fn rival_face_up_oak_face_down_script(gb: &mut Gb) {
    set_sprite_facing_direction_and_delay(gb, OAKSLAB_RIVAL, SPRITE_FACING_UP).await;
    set_sprite_facing_direction_and_delay(gb, OAKSLAB_OAK2, SPRITE_FACING_DOWN).await;
}

/// `DisplayTextID` tekstu mapy o etykiecie `label`.
async fn show_text(gb: &mut Gb, label: &str) -> GameResult {
    gb.hram.text_id = text_id(gb, label);
    display_text_id(gb).await
}

/// `OaksLabOakGivesPokedexScript`: rozmowa o Pokédexie, Pokédexy znikają, rywal odchodzi.
async fn oak_gives_pokedex_script(gb: &mut Gb, lab: u8) -> GameResult {
    enable_auto_text_box_drawing(gb);
    gb.wram.joy_ignore = PAD_SELECT | PAD_START | PAD_CTRL_PAD;
    for label in [
        "OaksLabRivalWhatDidYouCallMeForText",
        "OaksLabOakIHaveARequestText",
        "OaksLabOakMyInventionPokedexText",
    ] {
        rival_face_up_oak_face_down_script(gb).await;
        show_text(gb, label).await?;
        delay_frame(gb).await;
    }
    show_text(gb, "OaksLabOakGotPokedexText").await?;
    delay3(gb).await;
    toggle(gb, lab, OAKSLAB_POKEDEX1, false).await; // TOGGLE_POKEDEX_1
    toggle(gb, lab, OAKSLAB_POKEDEX2, false).await; // TOGGLE_POKEDEX_2
    rival_face_up_oak_face_down_script(gb).await;
    show_text(gb, "OaksLabOakThatWasMyDreamText").await?;
    set_sprite_facing_direction_and_delay(gb, OAKSLAB_RIVAL, SPRITE_FACING_RIGHT).await;
    delay3(gb).await;
    show_text(gb, "OaksLabRivalLeaveItAllToMeText").await?;
    gb.wram.set_event(EVENT_GOT_POKEDEX, true);
    gb.wram.set_event(EVENT_OAK_GOT_PARCEL, true);
    let viridian = map_id(gb, "ViridianCity");
    toggle(gb, viridian, VIRIDIANCITY_OLD_MAN_SLEEPY, false).await; // TOGGLE_LYING_OLD_MAN
    toggle(gb, viridian, VIRIDIANCITY_OLD_MAN, true).await; // TOGGLE_OLD_MAN
    let count = gb.read_symbol("wSavedNPCMovementDirections2Index").unwrap_or(0);
    move_rival(gb, count, NPC_MOVEMENT_DOWN);
    Ok(())
}

/// `OaksLabRivalLeavesWithPokedexScript`: rywal znika, czeka na gracza na Route 22, Daisy w Pallet Town.
async fn rival_leaves_with_pokedex_script(gb: &mut Gb, lab: u8) {
    toggle(gb, lab, OAKSLAB_RIVAL, false).await; // TOGGLE_OAKS_LAB_RIVAL
    gb.wram.set_event(EVENT_1ST_ROUTE22_RIVAL_BATTLE, true);
    gb.wram.set_event(EVENT_2ND_ROUTE22_RIVAL_BATTLE, false);
    gb.wram.set_event(EVENT_ROUTE22_RIVAL_WANTS_BATTLE, true);
    let route22 = map_id(gb, "Route22");
    toggle(gb, route22, ROUTE22_RIVAL1, true).await; // TOGGLE_ROUTE_22_RIVAL_1
    gb.write_symbol("wPalletTownCurScript", SCRIPT_PALLETTOWN_DAISY);
    gb.wram.joy_ignore = 0;
}

/// Kod `text_asm` Oaka przy stole (`OaksLabOak1Text`): tekst zależny od postępu gry, oddanie paczki.
///
/// # Źródło asm
/// `scripts/OaksLab.asm` → `OaksLabOak1Text` (`CountSetBits` `wPokedexOwned`, `.already_got_poke_balls`,
/// `.check_for_poke_balls` z `IsItemInBag`, `.give_poke_balls` z `CheckAndSetEvent EVENT_GOT_POKEBALLS_FROM_OAK`
/// i `GiveItem` 5 × `POKE_BALL`, `.check_got_parcel`, `.got_parcel`: `.DeliverParcelText` z `sound_get_key_item`,
/// `OaksLabScript_RemoveParcel`, krok `SCRIPT_OAKSLAB_RIVAL_ARRIVES_AT_OAKS_REQUEST`).
///
/// # Uproszczenia
/// Ocena Pokédexu (`DisplayDexRating` po „How is your #DEX coming?”) — razem z Pokédexem z menu START w R27.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn oak1_text(gb: &mut Gb) -> GameResult {
    let owned = crate::home::count_set_bits::count_set_bits(gb, crate::ram::W_POKEDEX_OWNED, 19);
    let already = gb.wram.event(EVENT_PALLET_AFTER_GETTING_POKEBALLS)
        || (owned >= 2 && gb.wram.event(EVENT_GOT_POKEDEX));
    if already {
        print_far(gb, "_OaksLabOak1HowIsYourPokedexComingText").await?;
        gb.wram.do_not_wait_for_button_press_after_displaying_text = 1;
        gb.port.log("[R27] DisplayDexRating — kolejny etap");
        return Ok(());
    }
    if is_item_in_bag(gb, POKE_BALL) {
        return print_far(gb, "_OaksLabOak1ComeSeeMeSometimesText").await;
    }
    if gb.wram.event(EVENT_BEAT_ROUTE22_RIVAL_1ST_BATTLE) {
        if gb.wram.event(EVENT_GOT_POKEBALLS_FROM_OAK) {
            return print_far(gb, "_OaksLabOak1ComeSeeMeSometimesText").await;
        }
        gb.wram.set_event(EVENT_GOT_POKEBALLS_FROM_OAK, true);
        give_item(gb, POKE_BALL, 5).await;
        return print_far_sound(
            gb,
            "_OaksLabOak1ReceivedPokeballsText",
            Some("_OaksLabGivePokeballsExplanationText"),
        )
        .await;
    }
    if gb.wram.event(EVENT_GOT_POKEDEX) {
        return print_far(gb, "_OaksLabOak1PokemonAroundTheWorldText").await;
    }
    if gb.wram.event(EVENT_BATTLED_RIVAL_IN_OAKS_LAB) {
        if !is_item_in_bag(gb, OAKS_PARCEL) {
            return print_far(gb, "_OaksLabOak1RaiseYourYoungPokemonText").await;
        }
        print_far_sound(
            gb,
            "_OaksLabOak1DeliverParcelText",
            Some("_OaksLabOak1ParcelThanksText"),
        )
        .await?;
        remove_parcel(gb);
        gb.write_symbol("wOaksLabCurScript", SCRIPT_OAKSLAB_RIVAL_ARRIVES_AT_OAKS_REQUEST);
        return Ok(());
    }
    if gb.wram.status_flags4 & (1 << BIT_GOT_STARTER) != 0 {
        print_far(gb, "_OaksLabOak1YourPokemonCanFightText").await
    } else {
        print_far(gb, "_OaksLabOak1WhichPokemonDoYouWantText").await
    }
}

/// `OaksLabScript_RemoveParcel`: zabiera paczkę z plecaka (`wWhichPokemon` = pozycja, 1 sztuka).
fn remove_parcel(gb: &mut Gb) {
    let Some(position) = gb
        .wram
        .bag_items
        .chunks(2)
        .take_while(|pair| pair.first() != Some(&0xFF))
        .position(|pair| pair.first() == Some(&OAKS_PARCEL))
    else {
        return;
    };
    gb.wram.which_pokemon = u8::try_from(position).unwrap_or(0);
    gb.wram.item_quantity = 1;
    let list = Gb::address_of("wNumBagItems").unwrap_or(0xD31D);
    remove_item_from_inventory(gb, list);
}

/// `OaksLabChoseStarterScript`: rywal idzie do Poké Balla ze starterem silniejszym od startera gracza.
fn chose_starter_script(gb: &mut Gb) {
    let starter = gb.wram.player_starter;
    let below_table = gb.wram.y_coord == 4;
    let (d, r, u) = (NPC_MOVEMENT_DOWN, NPC_MOVEMENT_RIGHT, NPC_MOVEMENT_UP);
    let path: &[u8] = if starter == species_named(gb, "CHARMANDER") {
        if below_table {
            &[d, d, r, r, r, u]
        } else {
            &[d, r, r, r]
        }
    } else if starter == species_named(gb, "SQUIRTLE") {
        if below_table {
            &[d, d, r, r, r, r, u]
        } else {
            &[d, r, r, r, r]
        }
    } else if gb.wram.x_coord == 9 {
        // Rywal jest poza ekranem: pozycja ustawiona ręcznie, potem tylko krok w prawo.
        let offset = OAKSLAB_RIVAL << 4;
        gb.wram.set_spr1(offset | sprite1::Y_PIXELS, 0x4C);
        gb.wram.set_spr1(offset | sprite1::X_PIXELS, 0);
        gb.wram.set_spr2(offset | sprite2::MAP_Y, 8);
        gb.wram.set_spr2(offset | sprite2::MAP_X, 9);
        &[r]
    } else {
        &[d, r, r]
    };
    gb.write_symbol("hSpriteIndex", OAKSLAB_RIVAL);
    move_sprite(gb, OAKSLAB_RIVAL, path);
}

/// `OaksLabRivalChoosesStarterScript`: rywal bierze Poké Ball i dostaje startera.
async fn rival_chooses_starter_script(gb: &mut Gb, lab: u8) -> GameResult {
    gb.wram.joy_ignore = PAD_SELECT | PAD_START | PAD_CTRL_PAD;
    set_sprite_facing_direction_and_delay(gb, OAKSLAB_RIVAL, SPRITE_FACING_UP).await;
    gb.hram.text_id = text_id(gb, "OaksLabRivalIllTakeThisOneText");
    display_text_id(gb).await?;
    let ball = gb.read_symbol("wRivalStarterBallSpriteIndex").unwrap_or(0);
    if let Some(index) = toggle_index(gb, lab, ball) {
        gb.wram.toggleable_object_index = index;
        toggle_object(gb, false).await;
    }
    delay3(gb).await;
    let species = gb.read_symbol("wRivalStarterTemp").unwrap_or(0);
    gb.wram.rival_starter = species;
    gb.wram.cur_party_species = species;
    gb.wram.pokedex_num = species; // wNamedObjectIndex
    get_mon_name(gb);
    set_sprite_facing_direction_and_delay(gb, OAKSLAB_RIVAL, SPRITE_FACING_UP).await;
    gb.hram.text_id = text_id(gb, "OaksLabRivalReceivedMonText");
    display_text_id(gb).await?;
    gb.wram.set_event(EVENT_GOT_STARTER, true);
    gb.wram.joy_ignore = 0;
    Ok(())
}

/// `OaksLabRivalStartBattleScript`: rywal z drużyną zależną od jego startera, pozycja sprite'a zapamiętana,
/// teksty po walce i flagi rozmowy z trenerem.
fn rival_start_battle_script(gb: &mut Gb) {
    gb.wram.cur_opponent = crate::engine::battle::consts::OPP_RIVAL1;
    let rival = gb.wram.rival_starter;
    let number = if rival == species_named(gb, "SQUIRTLE") {
        1
    } else if rival == species_named(gb, "BULBASAUR") {
        2
    } else {
        3
    };
    gb.write_symbol("wTrainerNo", number);
    gb.wram.sprite_index = OAKSLAB_RIVAL;
    get_sprite_position1(gb);
    save_end_battle_text_pointers(
        gb,
        "_OaksLabRivalIPickedTheWrongPokemonText",
        "_OaksLabRivalAmIGreatOrWhatText",
    );
    gb.wram.status_flags3 |= 1 << BIT_TALKED_TO_TRAINER | 1 << BIT_PRINT_END_BATTLE_TEXT;
    gb.wram.joy_ignore = 0;
    gb.wram.player_moving_direction = PLAYER_DIR_UP;
}

/// Numer wewnętrzny gatunku o nazwie `name` (`MonsterNames`); 0, gdy nie ma.
fn species_named(gb: &Gb, name: &str) -> u8 {
    gb.data
        .pokemon
        .names
        .iter()
        .position(|n| n == name)
        .and_then(|i| u8::try_from(i + 1).ok())
        .unwrap_or(0)
}

/// Kod `text_asm` Poké Balli: `OaksLabCharmanderPokeBallText` (`ball` = 2), `…Squirtle…` (3), `…Bulbasaur…` (4).
///
/// # Źródło asm
/// `scripts/OaksLab.asm` → `OaksLab*PokeBallText` (starter rywala do `wRivalStarterTemp` i
/// `wRivalStarterBallSpriteIndex`), `OaksLabSelectedPokeBallScript` (po starterze `OaksLabLastMonScript`, przed
/// mową Oaka „Those are `POKé BALLs`”), `OaksLabShowPokeBallPokemonScript` (Oak w dół, rywal w prawo,
/// `BIT_NO_TEXT_DELAY`, `StarterDex`, `ReloadMapData`, 10 klatek), `OaksLabYouWant*Text` → `OaksLabMonChoiceMenu`
/// (`YesNoChoice`; YES: `wPlayerStarter`, `GetMonName`, `HideObject`, „energetic”, „received” z dźwiękiem,
/// `AddPartyMon` na poziomie 5, `BIT_GOT_STARTER`, `wJoyIgnore`, krok 8).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn poke_ball_text(gb: &mut Gb, ball: u8) -> GameResult {
    let (species, rival, rival_ball, you_want) = match ball {
        OAKSLAB_CHARMANDER_POKE_BALL => (
            "CHARMANDER",
            "SQUIRTLE",
            OAKSLAB_SQUIRTLE_POKE_BALL,
            "_OaksLabYouWantCharmanderText",
        ),
        OAKSLAB_SQUIRTLE_POKE_BALL => (
            "SQUIRTLE",
            "BULBASAUR",
            OAKSLAB_BULBASAUR_POKE_BALL,
            "_OaksLabYouWantSquirtleText",
        ),
        _ => (
            "BULBASAUR",
            "CHARMANDER",
            OAKSLAB_CHARMANDER_POKE_BALL,
            "_OaksLabYouWantBulbasaurText",
        ),
    };
    let rival_species = species_named(gb, rival);
    gb.write_symbol("wRivalStarterTemp", rival_species);
    gb.write_symbol("wRivalStarterBallSpriteIndex", rival_ball);
    let species = species_named(gb, species);
    gb.wram.cur_party_species = species;
    gb.wram.pokedex_num = species;
    gb.wram.sprite_index = ball;
    if gb.wram.event(EVENT_GOT_STARTER) {
        gb.wram
            .set_spr1(OAKSLAB_OAK1 << 4 | sprite1::FACING_DIRECTION, SPRITE_FACING_DOWN);
        print_far(gb, "_OaksLabLastMonText").await?;
        return Ok(());
    }
    if !gb.wram.event(EVENT_OAK_ASKED_TO_CHOOSE_MON) {
        print_far(gb, "_OaksLabThoseArePokeBallsText").await?;
        return Ok(());
    }
    gb.wram
        .set_spr1(OAKSLAB_OAK1 << 4 | sprite1::FACING_DIRECTION, SPRITE_FACING_DOWN);
    gb.wram.set_spr1(
        OAKSLAB_RIVAL << 4 | sprite1::FACING_DIRECTION,
        SPRITE_FACING_RIGHT,
    );
    gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
    starter_dex(gb).await?;
    gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
    reload_map_data(gb);
    delay_frames(gb, 10).await;
    print_far(gb, you_want).await?;
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 1;
    if yes_no_choice(gb).await? || gb.wram.current_menu_item != 0 {
        return Ok(());
    }
    gb.wram.player_starter = species;
    gb.wram.pokedex_num = species; // wNamedObjectIndex
    get_mon_name(gb);
    let lab = gb.wram.cur_map;
    if let Some(index) = toggle_index(gb, lab, ball) {
        gb.wram.toggleable_object_index = index; // TOGGLE_STARTER_BALL_1–3
        toggle_object(gb, false).await;
    }
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 1;
    print_far(gb, "_OaksLabMonEnergeticText").await?;
    if let Some(text) = gb.data.text.index("_OaksLabReceivedMonText") {
        let [lo, hi] = text.to_le_bytes();
        // `text_far` + `sound_get_key_item` + `text_end`.
        let src = Src::Bytes(std::rc::Rc::from(vec![0x17, lo, hi, 0x00, 0x11, 0x50]), 0);
        Box::pin(print_text(gb, src)).await?;
    }
    gb.wram.mon_data_location = 0; // PLAYER_PARTY_DATA
    gb.wram.cur_enemy_level = 5;
    gb.wram.pokedex_num = gb.wram.cur_party_species;
    Box::pin(add_party_mon(gb)).await?;
    gb.wram.status_flags4 |= 1 << BIT_GOT_STARTER;
    gb.wram.joy_ignore = PAD_SELECT | PAD_START | PAD_CTRL_PAD;
    gb.write_symbol("wOaksLabCurScript", 8);
    Ok(())
}

/// `PrintText` tekstu `text_far first` + `sound_get_key_item` [+ `text_far second`] + `text_end`.
async fn print_far_sound(gb: &mut Gb, first: &str, second: Option<&str>) -> GameResult {
    let Some(text) = gb.data.text.index(first) else {
        return Ok(());
    };
    let [lo, hi] = text.to_le_bytes();
    let mut bytes = vec![0x17, lo, hi, 0x00, 0x11];
    if let Some(text) = second.and_then(|label| gb.data.text.index(label)) {
        let [lo, hi] = text.to_le_bytes();
        bytes.extend([0x17, lo, hi, 0x00]);
    }
    bytes.push(0x50);
    Box::pin(print_text(gb, Src::Bytes(std::rc::Rc::from(bytes), 0))).await
}

/// `PrintText` tekstu `text_far label` + `text_end`.
async fn print_far(gb: &mut Gb, label: &str) -> GameResult {
    if let Some(text) = gb.data.text.index(label) {
        let [lo, hi] = text.to_le_bytes();
        let src = Src::Bytes(std::rc::Rc::from(vec![0x17, lo, hi, 0x00, 0x50]), 0);
        Box::pin(print_text(gb, src)).await?;
    }
    Ok(())
}
