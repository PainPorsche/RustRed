//! `scripts/ViridianGym.asm`: strzałki obracające gracza i trenerzy sali w Viridian City (ETAP R44; Giovanni
//! i odznaka — w kroku fabuły).

use crate::engine::overworld::spinners::load_spinner_arrow_tiles;
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound};
use crate::home::map_objects::{decode_arrow_movement_rle, start_simulating_joypad_states};
use crate::home::trainers::{
    check_fighting_map_trainers, display_enemy_trainer_text_and_start_battle, end_cur_map_script_in_table,
    end_trainer_battle, execute_cur_map_script_in_table,
};
use crate::hw::BIT_SPINNING;
use crate::mem::Gb;
use crate::ram::{W_CUR_MAP_SCRIPT, W_GYM_CITY_NAME, W_GYM_LEADER_NAME};

/// `SCRIPT_VIRIDIANGYM_GIOVANNI_POST_BATTLE`.
const SCRIPT_GIOVANNI_POST_BATTLE: u8 = 3;
/// `SCRIPT_VIRIDIANGYM_PLAYER_SPINNING`.
const SCRIPT_PLAYER_SPINNING: u8 = 4;
/// `PAD_BUTTONS | PAD_CTRL_PAD`.
const ALL_KEYS: u8 = 0xFF;
/// `GYM_CITY_LENGTH`.
const GYM_CITY_LENGTH: usize = 17;
/// `NAME_LENGTH`.
const NAME_LENGTH: usize = 11;
/// Bajty kodu za `.LeaderName` (`ViridianGymResetScripts`: `xor a` = $AF, `ld [nn], a` = $EA) — `CopyData`
/// nazwy lidera czyta `NAME_LENGTH` bajtów, więcej niż „GIOVANNI@”.
const BYTES_AFTER_LEADER_NAME: [u8; 2] = [0xAF, 0xEA];

/// Skrypt mapy: nazwy miasta i lidera, `EnableAutoTextBoxDrawing`, krok `wViridianGymCurScript`.
///
/// # Źródło asm
/// `scripts/ViridianGym.asm` → `ViridianGym_Script` (`LoadGymLeaderAndCityName`, `ExecuteCurMapScriptInTable`
/// z `ViridianGym_ScriptPointers`): `ViridianGymDefaultScript`, `DisplayEnemyTrainerTextAndStartBattle`,
/// `EndTrainerBattle`, `ViridianGymPlayerSpinningScript`.
///
/// # Uproszczenia
/// `ViridianGymGiovanniPostBattle` (odznaka, TM27) — krok fabuły; do tego czasu komunikat w konsoli.
///
/// # Errors
/// Soft reset w tekście trenera.
pub async fn viridian_gym_script(gb: &mut Gb) -> GameResult {
    load_gym_leader_and_city_name(gb, "VIRIDIAN CITY@", "GIOVANNI@");
    crate::home::window::enable_auto_text_box_drawing(gb);
    let step = execute_cur_map_script_in_table(gb, "wViridianGymCurScript");
    match step {
        0 => viridian_gym_default_script(gb).await,
        1 => Box::pin(display_enemy_trainer_text_and_start_battle(gb)).await?,
        2 => end_trainer_battle(gb),
        SCRIPT_GIOVANNI_POST_BATTLE => gb
            .port
            .log("[skrypt] ViridianGymGiovanniPostBattle — krok fabuły"),
        SCRIPT_PLAYER_SPINNING => viridian_gym_player_spinning_script(gb).await,
        _ => {}
    }
    end_cur_map_script_in_table(gb, "wViridianGymCurScript");
    Ok(())
}

/// Kopiuje nazwę miasta (`GYM_CITY_LENGTH` bajtów od `city`) i lidera (`NAME_LENGTH` bajtów od `leader`) do
/// `wGymCityName` i `wGymLeaderName`.
///
/// # Źródło asm
/// `home/trainers.asm` → `LoadGymLeaderAndCityName` (2 × `CopyData`).
///
/// # Zgodność ze sprzętem
/// `CopyData` kopiuje stałą liczbę bajtów: za „VIRIDIAN CITY@” trafiają pierwsze bajty `.LeaderName`, za
/// „GIOVANNI@” — bajty kodu `ViridianGymResetScripts`.
pub fn load_gym_leader_and_city_name(gb: &mut Gb, city: &str, leader: &str) {
    let city = gb.data.text.encode(city).unwrap_or_default();
    let leader = gb.data.text.encode(leader).unwrap_or_default();
    let rom: Vec<u8> = city
        .iter()
        .chain(&leader)
        .chain(&BYTES_AFTER_LEADER_NAME)
        .copied()
        .collect();
    let city_bytes: Vec<u8> = rom
        .iter()
        .copied()
        .chain(std::iter::repeat(0))
        .take(GYM_CITY_LENGTH)
        .collect();
    let leader_bytes: Vec<u8> = rom
        .iter()
        .skip(city.len())
        .copied()
        .chain(std::iter::repeat(0))
        .take(NAME_LENGTH)
        .collect();
    gb.copy_bytes_to(W_GYM_CITY_NAME, &city_bytes);
    gb.copy_bytes_to(W_GYM_LEADER_NAME, &leader_bytes);
}

/// Gracz na polu strzałki: ruch symulowanymi przyciskami, `BIT_SPINNING`, dźwięk, blokada przycisków i krok
/// wirowania; poza strzałkami — wzrok trenerów.
///
/// # Źródło asm
/// `scripts/ViridianGym.asm` → `ViridianGymDefaultScript` (`DecodeArrowMovementRLE` z
/// `ViridianGymArrowTilePlayerMovement`, `jp z, CheckFightingMapTrainers`, `StartSimulatingJoypadStates`,
/// `SFX_ARROW_TILES`, `wJoyIgnore`, `SCRIPT_VIRIDIANGYM_PLAYER_SPINNING`).
pub async fn viridian_gym_default_script(gb: &mut Gb) {
    if arrow_tile_movement(gb, "ViridianGym") {
        start_simulating_joypad_states(gb);
        gb.wram.movement_flags |= 1 << BIT_SPINNING;
        play_sound(gb, Sfx::ArrowTiles);
        gb.wram.joy_ignore = ALL_KEYS;
        gb.w8(W_CUR_MAP_SCRIPT, SCRIPT_PLAYER_SPINNING);
    } else {
        Box::pin(check_fighting_map_trainers(gb)).await;
    }
}

/// Rozwija ruch strzałki mapy `map` spod gracza; `true`, gdy gracz stoi na strzałce.
#[must_use]
pub fn arrow_tile_movement(gb: &mut Gb, map: &str) -> bool {
    let arrows = gb
        .data
        .map_events
        .arrow_movements
        .iter()
        .find(|(name, _)| name == map)
        .map_or_else(Vec::new, |(_, a)| a.clone());
    let (y, x) = (gb.wram.y_coord, gb.wram.x_coord);
    decode_arrow_movement_rle(gb, y, x, &arrows) != 0xFF
}

/// Wirowanie: dopóki są symulowane przyciski — kolejna klatka strzałek; potem odblokowanie przycisków i krok 0.
///
/// # Źródło asm
/// `scripts/ViridianGym.asm` → `ViridianGymPlayerSpinningScript` (`wSimulatedJoypadStatesIndex`, `wJoyIgnore = 0`,
/// `res BIT_SPINNING`, `SCRIPT_VIRIDIANGYM_DEFAULT`, `.ViridianGymLoadSpinnerArrow` → `LoadSpinnerArrowTiles`).
pub async fn viridian_gym_player_spinning_script(gb: &mut Gb) {
    if gb.wram.simulated_joypad_states_index != 0 {
        load_spinner_arrow_tiles(gb).await;
        return;
    }
    gb.wram.joy_ignore = 0;
    gb.wram.movement_flags &= !(1 << BIT_SPINNING);
    gb.w8(W_CUR_MAP_SCRIPT, 0);
}
