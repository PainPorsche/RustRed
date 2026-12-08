//! `scripts/OaksLab.asm`: laboratorium Oaka — wejście za Oakiem, rozmowa z rywalem, mowa o wyborze Pokémona
//! (ETAP R8a), wybór startera, starter rywala i wyzwanie (ETAP R8b), walka z rywalem i jego wyjście (ETAP R24).

use crate::engine::events::heal_party::heal_party;
use crate::engine::events::starter_dex::starter_dex;
use crate::engine::overworld::pathfinding::{calc_position_of_player_relative_to_npc, find_path_to_player};
use crate::engine::overworld::toggleable_objects::{toggle_index, toggle_object};
use crate::engine::overworld::trainer_sight::{get_sprite_position1, set_sprite_position1};
use crate::engine::pokemon::add_mon::add_party_mon;
use crate::exec::GameResult;
use crate::home::delay::delay_frames;
use crate::home::map_objects::{
    decode_rle_list, set_sprite_facing_direction_and_delay, start_simulating_joypad_states,
};
use crate::home::names::get_mon_name;
use crate::home::palettes::delay3;
use crate::home::pathfinding::{
    W_NPC_MOVEMENT_DIRECTIONS, W_NPC_MOVEMENT_DIRECTIONS2, move_sprite, read_list,
};
use crate::home::reload_tiles::reload_map_data;
use crate::home::text::{Src, print_text};
use crate::home::text_script::display_text_id;
use crate::home::trainers::{
    BIT_PRINT_END_BATTLE_TEXT, BIT_TALKED_TO_TRAINER, save_end_battle_text_pointers,
};
use crate::home::yes_no::yes_no_choice;
use crate::hw::{
    BIT_GOT_STARTER, BIT_NO_AUTO_TEXT_BOX, BIT_NO_BATTLES, BIT_NO_MAP_MUSIC, BIT_NO_TEXT_DELAY,
    BIT_SCRIPTED_NPC_MOVEMENT, EVENT_BATTLED_RIVAL_IN_OAKS_LAB, EVENT_FOLLOWED_OAK_INTO_LAB,
    EVENT_FOLLOWED_OAK_INTO_LAB_2, EVENT_GOT_STARTER, EVENT_OAK_APPEARED_IN_PALLET,
    EVENT_OAK_ASKED_TO_CHOOSE_MON, EVENT_PALLET_AFTER_GETTING_POKEBALLS_2, NPC_CHANGE_FACING,
    NPC_MOVEMENT_DOWN, NPC_MOVEMENT_LEFT, NPC_MOVEMENT_RIGHT, NPC_MOVEMENT_UP, PAD_CTRL_PAD, PAD_SELECT,
    PAD_START, PAD_UP, PLAYER_DIR_UP, SPRITE_FACING_DOWN, SPRITE_FACING_LEFT, SPRITE_FACING_RIGHT,
    SPRITE_FACING_UP, sprite1, sprite2,
};
use crate::mem::Gb;
use crate::scripts::text_id;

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
/// `SCRIPT_OAKSLAB_NOOP`.
const SCRIPT_OAKSLAB_NOOP: u8 = 18;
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
/// # Uproszczenia
/// Muzyka pominięta (`PlayMusic`, `Music_RivalAlternateStart`, `PlayDefaultMusic`); `OaksLabLoadTextPointers2Script`
/// i kroki 15–17 (paczka, Pokédex) — R26.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
#[allow(clippy::too_many_lines)] // jedna tablica `OaksLab_ScriptPointers` (kroki 0–14)
pub async fn oaks_lab_script(gb: &mut Gb) -> GameResult {
    let _ = gb.wram.event(EVENT_PALLET_AFTER_GETTING_POKEBALLS_2); // OaksLabLoadTextPointers2Script — R26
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
        _ => {}
    }
    Ok(())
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

/// `PrintText` tekstu `text_far label` + `text_end`.
async fn print_far(gb: &mut Gb, label: &str) -> GameResult {
    if let Some(text) = gb.data.text.index(label) {
        let [lo, hi] = text.to_le_bytes();
        let src = Src::Bytes(std::rc::Rc::from(vec![0x17, lo, hi, 0x00, 0x50]), 0);
        Box::pin(print_text(gb, src)).await?;
    }
    Ok(())
}
