//! Kod asm za poleceniem `text_asm` w tekstach obsługiwanych od ETAPU R5 (półki, telewizor i mama w domu Reda).

use crate::exec::GameResult;
use crate::home::text::{Src, coord, peek, print_text};
use crate::hw::{BIT_GOT_STARTER, MANSION, SPRITE_FACING_UP, sprite1};
use crate::mem::Gb;

/// Wykonuje kod asm tekstu `index`; `false`, gdy dla tego tekstu nie ma jeszcze portu.
///
/// # Źródło asm
/// - `engine/events/hidden_events/book_or_sculpture.asm` → `BookOrSculptureText` (`PokemonBooksText`, w Celadon
///   Mansion przy kafelku $38 w (8, 6) `DiglettSculptureText`).
/// - `scripts/RedsHouse1F.asm` → `RedsHouse1FTVText` (patrząc w górę film, inaczej „zła strona”),
///   `RedsHouse1FMomText` (przed starterem `.WakeUpText`; leczenie po starterze — ETAP R26).
/// - `scripts/PalletTown.asm` → `PalletTownOakText` (przed dojściem: „Hey! Wait!” bez czekania na przycisk,
///   10 klatek, dymek „!” nad graczem, gracz patrzy w dół; po dojściu `.ItsUnsafeText`) — ETAP R8a.
/// - `scripts/OaksLab.asm` → `OaksLabRivalText` (przed wyborem), teksty `PrintText` z lokalnym `.Text`
///   (`OaksLabRivalFedUpWithWaitingText`, `OaksLabOakChooseMonText`, `OaksLabRivalWhatAboutMeText`,
///   `OaksLabOakBePatientText`, `OaksLabOakDontGoAwayYetText`) — ETAP R8a.
///
/// - `scripts/OaksLab.asm` → Poké Balle ze starterami ([`crate::scripts::oaks_lab::poke_ball_text`]),
///   `OaksLabRivalText` po starterze, `OaksLabRivalIllTakeThisOneText`, `OaksLabRivalReceivedMonText`
///   (z `sound_get_key_item`), `OaksLabRivalIllTakeYouOnText` — ETAP R8b; `OaksLabRivalSmellYouLaterText` — ETAP R24.
///
/// - ETAP R26: `scripts/RedsHouse1F.asm` → `RedsHouse1FMomText` po starterze
///   ([`crate::scripts::reds_house_1f::reds_house_1f_mom_heal_script`]); `scripts/OaksLab.asm` → `OaksLabOak1Text`
///   ([`crate::scripts::oaks_lab::oak1_text`]), `OaksLabPokedexText`, `OaksLabGirlText`, `OaksLabScientistText`;
///   `scripts/ViridianCity.asm` → `ViridianCityOldManSleepyText` (krok w dół, `SCRIPT_VIRIDIANCITY_PLAYER_MOVING_DOWN`),
///   `ViridianCityGirlText` (`EVENT_GOT_POKEDEX`), `ViridianCityGambler1Text` (odznaki, Giovanni),
///   `ViridianCityYoungster2Text` (`YesNoChoice`). Starzec po kawie (pokaz łapania) i TM42 rybaka (nazwy TM) —
///   kolejne etapy.
///
/// - `scripts/<Mapa>.asm` → teksty trenerów `text_asm` + `ld hl, …TrainerHeaderN` + `call TalkToTrainer`
///   ([`crate::home::trainers::talk_to_trainer`]) — ETAP R25.
///
/// - ETAP R37: `home/overworld_text.asm` → `PickUpItemText`; `engine/events/hidden_items.asm` →
///   `FoundHiddenItemText`; `scripts/PewterPokecenter.asm` → `PewterPokecenterJigglypuffText`;
///   `scripts/MtMoonPokecenter.asm` → `MtMoonPokecenterMagikarpSalesmanText`.
///
/// Oba kończą się `jp TextScriptEnd` (koniec przetwarzania tekstu).
///
/// # Errors
/// Soft reset z `Joypad`.
#[allow(clippy::too_many_lines)] // jedna tabela etykiet `text_asm`
pub async fn run(gb: &mut Gb, index: u16) -> GameResult<bool> {
    if let Some(header) = crate::home::trainers::talk_header(gb, index) {
        Box::pin(crate::home::trainers::talk_to_trainer(gb, header)).await?;
        return Ok(true);
    }
    let name = gb
        .data
        .text
        .names
        .get(usize::from(index))
        .cloned()
        .unwrap_or_default();
    if Box::pin(crate::engine::events::in_game_trades::trade_npc_text(gb, &name)).await? {
        return Ok(true);
    }
    if let Some(done) = Box::pin(crate::scripts::viridian_city::viridian_city_text(gb, &name)).await? {
        return Ok(done);
    }
    // ETAP R44: bramy z pomocnikami Oaka, tabliczki Fuchsia City, teksty predef ukrytych zdarzeń.
    if let Some(done) = Box::pin(crate::scripts::route_gates::route_gate_text(gb, &name)).await? {
        return Ok(done);
    }
    if let Some(done) = Box::pin(crate::scripts::fuchsia_city::fuchsia_city_text(gb, &name)).await? {
        return Ok(done);
    }
    if Box::pin(hidden_event_text(gb, &name)).await? {
        return Ok(true);
    }
    let label = match name.as_str() {
        "BookOrSculptureText" => {
            if gb.wram.cur_map_tileset == MANSION && peek(gb, coord(8, 6)) == 0x38 {
                "DiglettSculptureText"
            } else {
                "PokemonBooksText"
            }
        }
        "RedsHouse1FMomText" if gb.wram.status_flags4 & (1 << BIT_GOT_STARTER) != 0 => {
            Box::pin(crate::scripts::reds_house_1f::reds_house_1f_mom_heal_script(gb)).await?;
            return Ok(true);
        }
        "PickUpItemText" => {
            Box::pin(crate::engine::events::pick_up_item::pick_up_item(gb)).await?;
            return Ok(true);
        }
        "FoundHiddenItemText" => {
            Box::pin(crate::engine::events::hidden_items::found_hidden_item_text(gb)).await?;
            return Ok(true);
        }
        "PewterPokecenterJigglypuffText" => {
            Box::pin(crate::scripts::pewter_pokecenter::jigglypuff_text(gb)).await?;
            return Ok(true);
        }
        "MtMoonPokecenterMagikarpSalesmanText" => {
            Box::pin(crate::scripts::mt_moon_pokecenter::magikarp_salesman_text(gb)).await?;
            return Ok(true);
        }
        "TownMapText" => {
            Box::pin(crate::engine::events::hidden_events::town_map::town_map_text(gb)).await?;
            return Ok(true);
        }
        "IndigoPlateauStatues" => {
            Box::pin(
                crate::engine::events::hidden_events::indigo_plateau_statues::indigo_plateau_statues(gb),
            )
            .await?;
            return Ok(true);
        }
        "CeladonMartElevatorText" => {
            Box::pin(crate::scripts::celadon_mart_elevator::celadon_mart_elevator_text(
                gb,
            ))
            .await?;
            return Ok(true);
        }
        "PokemonMansion1FSwitchText" => {
            Box::pin(crate::scripts::pokemon_mansion_1f::pokemon_mansion_1f_switch_text(gb)).await?;
            return Ok(true);
        }
        "OaksLabOak1Text" => {
            Box::pin(crate::scripts::oaks_lab::oak1_text(gb)).await?;
            return Ok(true);
        }
        "RedsHouse1FMomText" => "_RedsHouse1FMomWakeUpText",
        "RedsHouse1FTVText" => {
            if gb.wram.spr1(sprite1::FACING_DIRECTION) == SPRITE_FACING_UP {
                "_RedsHouse1FTVStandByMeMovieText"
            } else {
                "_RedsHouse1FTVWrongSideText"
            }
        }
        "PalletTownOakText" => return pallet_town_oak_text(gb).await,
        "OaksLabRivalText" if gb.wram.event(crate::hw::EVENT_FOLLOWED_OAK_INTO_LAB_2) => {
            if gb.wram.event(crate::hw::EVENT_GOT_STARTER) {
                "_OaksLabRivalMyPokemonLooksStrongerText"
            } else {
                "_OaksLabRivalGoAheadAndChooseText"
            }
        }
        "OaksLabCharmanderPokeBallText" | "OaksLabSquirtlePokeBallText" | "OaksLabBulbasaurPokeBallText" => {
            let ball = match name.as_str() {
                "OaksLabCharmanderPokeBallText" => 2,
                "OaksLabSquirtlePokeBallText" => 3,
                _ => 4,
            };
            Box::pin(crate::scripts::oaks_lab::poke_ball_text(gb, ball)).await?;
            return Ok(true);
        }
        "OaksLabRivalReceivedMonText" => {
            let Some(text) = gb.data.text.index("_OaksLabRivalReceivedMonText") else {
                return Ok(false);
            };
            let [lo, hi] = text.to_le_bytes();
            // `text_far` + `sound_get_key_item` + `text_end`.
            let src = Src::Bytes(std::rc::Rc::from(vec![0x17, lo, hi, 0x00, 0x11, 0x50]), 0);
            Box::pin(print_text(gb, src)).await?;
            return Ok(true);
        }
        "OaksLabRivalText" => "_OaksLabRivalGrampsIsntAroundText",
        "OaksLabRivalFedUpWithWaitingText"
        | "OaksLabOakChooseMonText"
        | "OaksLabRivalWhatAboutMeText"
        | "OaksLabOakBePatientText"
        | "OaksLabOakDontGoAwayYetText"
        | "OaksLabRivalIllTakeThisOneText"
        | "OaksLabRivalIllTakeYouOnText"
        | "OaksLabRivalSmellYouLaterText"
        | "OaksLabPokedexText"
        | "OaksLabGirlText"
        | "OaksLabScientistText" => {
            let far_label = format!("_{name}");
            return print_far(gb, &far_label).await;
        }
        _ => return Ok(false),
    };
    let Some(text) = gb.data.text.index(label) else {
        return Ok(false);
    };
    let src = if label.starts_with('_') {
        far(text)
    } else {
        Src::Text(text, 0)
    };
    Box::pin(print_text(gb, src)).await?;
    Ok(true)
}

/// Część `text_asm` tekstów predef ukrytych zdarzeń (ETAP R44); `false` dla innych tekstów.
///
/// # Źródło asm
/// `engine/events/hidden_events/school_notebooks.asm` → `ViridianSchoolNotebook`;
/// `engine/events/hidden_events/school_blackboard.asm` → `ViridianSchoolBlackboard`, `LinkCableHelp`;
/// `engine/events/hidden_events/bills_house_pc.asm` → `BillsHousePokemonList`, `BillsHouseInitiatedText`.
///
/// # Errors
/// Soft reset w tekstach i menu.
async fn hidden_event_text(gb: &mut Gb, name: &str) -> GameResult<bool> {
    use crate::engine::events::hidden_events::{bills_house_pc, school_blackboard, school_notebooks};
    match name {
        "ViridianSchoolNotebook" => school_notebooks::viridian_school_notebook(gb).await?,
        "ViridianSchoolBlackboard" => school_blackboard::viridian_school_blackboard(gb).await?,
        "LinkCableHelp" => school_blackboard::link_cable_help(gb).await?,
        "BillsHousePokemonList" => bills_house_pc::bills_house_pokemon_list(gb).await?,
        "BillsHouseInitiatedText" => bills_house_pc::bills_house_initiated_text(gb).await,
        _ => return Ok(false),
    }
    Ok(true)
}

/// `text_far` + `text_end` (lokalne etykiety `.StandByMeMovieText` itd. w skryptach map).
fn far(index: u16) -> Src {
    let [lo, hi] = index.to_le_bytes();
    Src::Bytes(std::rc::Rc::from(vec![0x17, lo, hi, 0x00, 0x50]), 0)
}

/// `PrintText` tekstu `text_far label` (`false`, gdy etykiety nie ma).
pub(crate) async fn print_far(gb: &mut Gb, label: &str) -> GameResult<bool> {
    let Some(text) = gb.data.text.index(label) else {
        return Ok(false);
    };
    Box::pin(print_text(gb, far(text))).await?;
    Ok(true)
}

/// `PrintText` tekstu o etykiecie `label` (`Src::Text`; ETAP R44); brak etykiety — komunikat w konsoli.
pub(crate) async fn print_label(gb: &mut Gb, label: &str) -> GameResult {
    let Some(text) = gb.data.text.index(label) else {
        gb.port.log(&format!("[tekst] brak {label}"));
        return Ok(());
    };
    Box::pin(print_text(gb, Src::Text(text, 0))).await
}

/// `PalletTownOakText`: „Hey! Wait! Don't go out!” z dymkiem „!” albo „It's unsafe!”.
async fn pallet_town_oak_text(gb: &mut Gb) -> GameResult<bool> {
    if gb.wram.oak_walked_to_player != 0 {
        return print_far(gb, "_PalletTownOakItsUnsafeText").await;
    }
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 1;
    if !print_far(gb, "_PalletTownOakHeyWaitDontGoOutText").await? {
        return Ok(false);
    }
    // `text_asm` za `text_far` w `.HeyWaitDontGoOutText`.
    crate::home::delay::delay_frames(gb, 10).await;
    gb.wram.emotion_bubble_sprite_index = 0; // gracz
    gb.wram.which_emotion_bubble = 0; // EXCLAMATION_BUBBLE
    Box::pin(crate::engine::overworld::emotion_bubbles::emotion_bubble(gb)).await;
    gb.wram.player_moving_direction = crate::hw::PLAYER_DIR_DOWN;
    Ok(true)
}
