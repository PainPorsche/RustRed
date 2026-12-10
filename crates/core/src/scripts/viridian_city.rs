//! `scripts/ViridianCity.asm`: Viridian City — starzec na drodze przed Pokédexem i zamknięta sala (ETAP R26).

use crate::engine::text_asm::print_far;
use crate::exec::GameResult;
use crate::home::map_objects::start_simulating_joypad_states;
use crate::home::palettes::delay3;
use crate::home::text_script::display_text_id;
use crate::home::window::enable_auto_text_box_drawing;
use crate::hw::{
    EVENT_BEAT_VIRIDIAN_GYM_GIOVANNI, EVENT_GOT_POKEDEX, EVENT_VIRIDIAN_GYM_OPEN, PAD_DOWN,
    SPRITE_FACING_DOWN, sprite1,
};
use crate::mem::Gb;
use crate::scripts::text_id;

/// `SCRIPT_VIRIDIANCITY_PLAYER_MOVING_DOWN`.
pub const SCRIPT_VIRIDIANCITY_PLAYER_MOVING_DOWN: u8 = 3;
/// `~(1 << BIT_EARTHBADGE)`: wszystkie odznaki poza ostatnią.
const ALL_BADGES_BUT_EARTH: u8 = 0x7F;

/// Skrypt Viridian City: `wViridianCityCurScript` wybiera krok.
///
/// # Źródło asm
/// `scripts/ViridianCity.asm` → `ViridianCity_Script` (`EnableAutoTextBoxDrawing`, `CallFunctionInTable`),
/// `ViridianCityDefaultScript` (`ViridianCityCheckGymOpenScript`: siedem odznak otwiera salę
/// `EVENT_VIRIDIAN_GYM_OPEN`, inaczej na (32, 8) „The GYM's doors are locked…” i krok w dół;
/// `ViridianCityCheckGotPokedexScript`: bez `EVENT_GOT_POKEDEX` na (19, 9) „You can't go through here!” i krok
/// w dół), `ViridianCityPlayerMovingDownScript` (po kroku `Delay3`, powrót do kroku 0).
///
/// # Uproszczenia
/// Kroki 1 i 2 (`ViridianCityOldManStartCatchTrainingScript`, `…EndCatchTrainingScript` — pokaz łapania
/// z `BATTLE_TYPE_OLD_MAN`) uruchamia tylko tekst starca po kawie (`ViridianCityOldManText`), który przyjdzie
/// razem z tym pokazem w kolejnym etapie; tu nic nie robią.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn viridian_city_script(gb: &mut Gb) -> GameResult {
    enable_auto_text_box_drawing(gb);
    match gb.read_symbol("wViridianCityCurScript").unwrap_or(0) {
        0 => {
            check_gym_open_script(gb).await?;
            check_got_pokedex_script(gb).await?;
        }
        SCRIPT_VIRIDIANCITY_PLAYER_MOVING_DOWN => {
            if gb.wram.simulated_joypad_states_index != 0 {
                return Ok(());
            }
            delay3(gb).await;
            gb.write_symbol("wViridianCityCurScript", 0);
        }
        _ => {}
    }
    Ok(())
}

/// `ViridianCityCheckGymOpenScript`.
async fn check_gym_open_script(gb: &mut Gb) -> GameResult {
    if gb.wram.event(EVENT_VIRIDIAN_GYM_OPEN) {
        return Ok(());
    }
    if gb.wram.obtained_badges[0] == ALL_BADGES_BUT_EARTH {
        gb.wram.set_event(EVENT_VIRIDIAN_GYM_OPEN, true);
        return Ok(());
    }
    if gb.wram.y_coord != 8 || gb.wram.x_coord != 32 {
        return Ok(());
    }
    turn_back(gb, "ViridianCityGymLockedText").await
}

/// `ViridianCityCheckGotPokedexScript`.
async fn check_got_pokedex_script(gb: &mut Gb) -> GameResult {
    if gb.wram.event(EVENT_GOT_POKEDEX) || gb.wram.y_coord != 9 || gb.wram.x_coord != 19 {
        return Ok(());
    }
    turn_back(gb, "ViridianCityOldManSleepyText").await
}

/// Tekst, `hJoyHeld = 0`, krok w dół i `SCRIPT_VIRIDIANCITY_PLAYER_MOVING_DOWN`.
async fn turn_back(gb: &mut Gb, label: &str) -> GameResult {
    gb.hram.text_id = text_id(gb, label);
    display_text_id(gb).await?;
    gb.hram.joy_held = 0;
    viridian_city_move_player_down_script(gb);
    gb.write_symbol("wViridianCityCurScript", SCRIPT_VIRIDIANCITY_PLAYER_MOVING_DOWN);
    Ok(())
}

/// Gracz robi krok w dół (symulowany przycisk), twarzą w dół, bez blokady przycisków.
///
/// # Źródło asm
/// `scripts/ViridianCity.asm` → `ViridianCityMovePlayerDownScript`.
pub fn viridian_city_move_player_down_script(gb: &mut Gb) {
    start_simulating_joypad_states(gb);
    gb.wram.simulated_joypad_states_index = 1;
    gb.write_symbol("wSimulatedJoypadStatesEnd", PAD_DOWN);
    gb.wram.set_spr1(sprite1::FACING_DIRECTION, SPRITE_FACING_DOWN);
    gb.wram.joy_ignore = 0;
}

/// Kod `text_asm` tekstów Viridian City; `None`, gdy `name` nie jest jednym z nich.
///
/// # Źródło asm
/// `scripts/ViridianCity.asm` → `ViridianCityOldManSleepyText` („private property”, krok w dół,
/// `SCRIPT_VIRIDIANCITY_PLAYER_MOVING_DOWN`), `ViridianCityGirlText` (`EVENT_GOT_POKEDEX`),
/// `ViridianCityGambler1Text` (siedem odznak albo `EVENT_BEAT_VIRIDIAN_GYM_GIOVANNI`), `ViridianCityYoungster2Text`
/// (`YesNoChoice`).
///
/// # Uproszczenia
/// Starzec po kawie (`ViridianCityOldManText`, pokaz łapania) i rybak z TM42 (nazwy TM) — kolejne etapy.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn viridian_city_text(gb: &mut Gb, name: &str) -> GameResult<Option<bool>> {
    let label = match name {
        "ViridianCityOldManSleepyText" => {
            print_far(gb, "_ViridianCityOldManSleepyPrivatePropertyText").await?;
            viridian_city_move_player_down_script(gb);
            gb.write_symbol("wViridianCityCurScript", SCRIPT_VIRIDIANCITY_PLAYER_MOVING_DOWN);
            return Ok(Some(true));
        }
        "ViridianCityGirlText" if gb.wram.event(EVENT_GOT_POKEDEX) => "_ViridianCityGirlWhenIGoShopText",
        "ViridianCityGirlText" => "_ViridianCityGirlHasntHadHisCoffeeYetText",
        "ViridianCityGambler1Text"
            if gb.wram.obtained_badges[0] == ALL_BADGES_BUT_EARTH
                || gb.wram.event(EVENT_BEAT_VIRIDIAN_GYM_GIOVANNI) =>
        {
            "_ViridianCityGambler1GymLeaderReturnedText"
        }
        "ViridianCityGambler1Text" => "_ViridianCityGambler1GymAlwaysClosedText",
        "ViridianCityYoungster2Text" => {
            print_far(gb, "_ViridianCityYoungster2YouWantToKnowAboutText").await?;
            crate::home::yes_no::yes_no_choice(gb).await?;
            if gb.wram.current_menu_item == 0 {
                "ViridianCityYoungster2CaterpieAndWeedleDescriptionText"
            } else {
                "ViridianCityYoungster2OkThenText"
            }
        }
        _ => return Ok(None),
    };
    print_far(gb, label).await.map(Some)
}
