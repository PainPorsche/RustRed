//! `scripts/PalletTown.asm`: Oak zatrzymuje gracza na północy Pallet Town i prowadzi go do laboratorium (ETAP R8a).

use crate::engine::overworld::pathfinding::{calc_position_of_player_relative_to_npc, find_path_to_player};
use crate::engine::overworld::toggleable_objects::{toggle_index, toggle_object};
use crate::exec::GameResult;
use crate::home::map_objects::set_sprite_facing_direction_and_delay;
use crate::home::palettes::delay3;
use crate::home::pathfinding::{W_NPC_MOVEMENT_DIRECTIONS2, move_sprite, read_list};
use crate::home::text_script::display_text_id;
use crate::home::window::enable_auto_text_box_drawing;
use crate::hw::{
    BIT_SCRIPTED_NPC_MOVEMENT, EVENT_DAISY_WALKING, EVENT_ENTERED_BLUES_HOUSE, EVENT_FOLLOWED_OAK_INTO_LAB,
    EVENT_GOT_POKEBALLS_FROM_OAK, EVENT_GOT_TOWN_MAP, EVENT_OAK_APPEARED_IN_PALLET,
    EVENT_PALLET_AFTER_GETTING_POKEBALLS, EVENT_PALLET_AFTER_GETTING_POKEBALLS_2, PAD_BUTTONS, PAD_CTRL_PAD,
    PAD_SELECT, PAD_START, PALLET_TOWN, PLAYER_DIR_DOWN, SPRITE_FACING_UP, sprite1,
};
use crate::mem::Gb;
use crate::scripts::text_id;

/// `PALLETTOWN_OAK` (pierwszy obiekt mapy, `object_const_def`).
const PALLETTOWN_OAK: u8 = 1;
/// Obiekty Daisy w domu rywala: `BLUESHOUSE_DAISY_SITTING` (1) i `BLUESHOUSE_DAISY_WALKING` (2).
const BLUESHOUSE_DAISY: [u8; 2] = [1, 2];

/// Skrypt Pallet Town: `wPalletTownCurScript` wybiera krok.
///
/// # Źródło asm
/// `scripts/PalletTown.asm` → `PalletTown_Script` (`EVENT_GOT_POKEBALLS_FROM_OAK` →
/// `EVENT_PALLET_AFTER_GETTING_POKEBALLS`, `EnableAutoTextBoxDrawing`), `PalletTownDefaultScript` (gracz w `wYCoord`
/// = 1 przed wejściem do laboratorium: patrzy w dół, `wJoyIgnore`, `EVENT_OAK_APPEARED_IN_PALLET`),
/// `PalletTownOakHeyWaitScript` (tekst „Hey! Wait!”, `ShowObject` Oaka), `PalletTownOakWalksToPlayerScript` (Oak
/// patrzy w górę, `CalcPositionOfPlayerRelativeToNPC`, `FindPathToPlayer` o krok krótszy, `MoveSprite`),
/// `PalletTownOakNotSafeComeWithMeScript` (po dojściu: tekst „It's unsafe!”, skrypt ruchu 1 —
/// `PalletMovementScriptPointerTable`), `PalletTownPlayerFollowsOakScript`, `PalletTownDaisyScript`,
/// `PalletTownNoopScript`.
///
/// # Uproszczenia
/// Muzyka (`MUSIC_MEET_PROF_OAK`) pominięta.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn pallet_town_script(gb: &mut Gb) -> GameResult {
    if gb.wram.event(EVENT_GOT_POKEBALLS_FROM_OAK) {
        gb.wram.set_event(EVENT_PALLET_AFTER_GETTING_POKEBALLS, true);
    }
    enable_auto_text_box_drawing(gb);
    let current = gb.read_symbol("wPalletTownCurScript").unwrap_or(0);
    let next = |gb: &mut Gb, n: u8| {
        gb.write_symbol("wPalletTownCurScript", n);
    };
    match current {
        0 => {
            if gb.wram.event(EVENT_FOLLOWED_OAK_INTO_LAB) || gb.wram.y_coord != 1 {
                return Ok(());
            }
            gb.hram.joy_held = 0;
            gb.wram.player_moving_direction = PLAYER_DIR_DOWN;
            gb.wram.joy_ignore = PAD_SELECT | PAD_START | PAD_CTRL_PAD;
            gb.wram.set_event(EVENT_OAK_APPEARED_IN_PALLET, true);
            next(gb, 1);
        }
        1 => {
            gb.wram.oak_walked_to_player = 0;
            gb.hram.text_id = text_id(gb, "PalletTownOakText");
            display_text_id(gb).await?;
            gb.wram.joy_ignore = PAD_BUTTONS | PAD_CTRL_PAD;
            if let Some(index) = toggle_index(gb, PALLET_TOWN, PALLETTOWN_OAK) {
                gb.wram.toggleable_object_index = index;
                toggle_object(gb, true).await;
            }
            next(gb, 2);
        }
        2 => {
            set_sprite_facing_direction_and_delay(gb, PALLETTOWN_OAK, SPRITE_FACING_UP).await;
            delay3(gb).await;
            gb.wram.y_coord = 1;
            let mut pos = calc_position_of_player_relative_to_npc(gb, PALLETTOWN_OAK.rotate_left(4), 1);
            pos.y_distance = pos.y_distance.wrapping_sub(1); // `dec [hl]` — Oak staje pod graczem
            find_path_to_player(gb, pos);
            gb.write_symbol("hSpriteIndex", PALLETTOWN_OAK);
            let path = read_list(gb, W_NPC_MOVEMENT_DIRECTIONS2);
            move_sprite(gb, PALLETTOWN_OAK, &path);
            gb.wram.joy_ignore = PAD_BUTTONS | PAD_CTRL_PAD;
            next(gb, 3);
        }
        3 => {
            if gb.wram.status_flags5 & (1 << BIT_SCRIPTED_NPC_MOVEMENT) != 0 {
                return Ok(());
            }
            gb.wram.set_spr1(sprite1::FACING_DIRECTION, 0); // SPRITE_FACING_DOWN
            gb.wram.oak_walked_to_player = 1;
            gb.wram.joy_ignore = PAD_SELECT | PAD_START | PAD_CTRL_PAD;
            gb.hram.text_id = text_id(gb, "PalletTownOakText");
            display_text_id(gb).await?;
            gb.wram.joy_ignore = PAD_BUTTONS | PAD_CTRL_PAD;
            gb.wram.sprite_index = PALLETTOWN_OAK;
            gb.wram.npc_movement_script_function_num = 0;
            gb.wram.npc_movement_script_pointer_table_num = 1;
            gb.wram.npc_movement_script_bank = 0; // hLoadedROMBank — port nie ma banków
            next(gb, 4);
        }
        4 => {
            if gb.wram.npc_movement_script_pointer_table_num == 0 {
                next(gb, 5);
            }
        }
        5 => {
            if !gb.wram.event(EVENT_DAISY_WALKING)
                && gb.wram.event(EVENT_GOT_TOWN_MAP)
                && gb.wram.event(EVENT_ENTERED_BLUES_HOUSE)
            {
                gb.wram.set_event(EVENT_DAISY_WALKING, true);
                let blues_house = gb.data.map_by_label("BluesHouse").map_or(0xFF, |m| m.id);
                if let Some(index) = toggle_index(gb, blues_house, BLUESHOUSE_DAISY[0]) {
                    gb.wram.toggleable_object_index = index; // TOGGLE_DAISY_SITTING
                    toggle_object(gb, false).await;
                }
                if let Some(index) = toggle_index(gb, blues_house, BLUESHOUSE_DAISY[1]) {
                    gb.wram.toggleable_object_index = index; // TOGGLE_DAISY_WALKING
                    toggle_object(gb, true).await;
                }
                return Ok(());
            }
            if gb.wram.event(EVENT_GOT_POKEBALLS_FROM_OAK) {
                gb.wram.set_event(EVENT_PALLET_AFTER_GETTING_POKEBALLS_2, true);
            }
        }
        _ => {}
    }
    Ok(())
}
