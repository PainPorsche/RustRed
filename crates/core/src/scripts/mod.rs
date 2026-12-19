//! `scripts/*.asm`: skrypty map (`<Mapa>_Script`, wołane co obrót `OverworldLoop` przez `RunMapScript`).
//!
//! ETAP R7b: pokój Reda na start nowej gry; ETAP R8a: Pallet Town i początek laboratorium Oaka; ETAP R26: paczka
//! (Viridian Mart, Viridian City), Pokédex (laboratorium), leczenie u mamy (dom Reda); ETAP R37: Centra Pokémon;
//! ETAP R43: domy wymian, winda Celadon Mart, Pokémon Mansion 1F; ETAP R44: bramy z pomocnikami Oaka, Fuchsia City,
//! Viridian Gym (strzałki), szkoła w Viridian, dom Billa, muzeum.

pub mod celadon_mart_elevator;
pub mod fuchsia_city;
pub mod mt_moon_pokecenter;
pub mod museum_1f;
pub mod oaks_lab;
pub mod pallet_town;
pub mod pewter_pokecenter;
pub mod pokemon_mansion_1f;
pub mod reds_house_1f;
pub mod reds_house_2f;
pub mod route_gates;
pub mod seafoam_islands;
pub mod viridian_city;
pub mod viridian_gym;
pub mod viridian_mart;

use crate::data::MapText;
use crate::exec::GameResult;
use crate::mem::Gb;

/// Numer tekstu bieżącej mapy (`TEXT_*`, pozycja w `<Mapa>_TextPointers` od 1) o etykiecie `label`; 0, gdy brak.
#[must_use]
pub fn text_id(gb: &Gb, label: &str) -> u8 {
    gb.data
        .map(gb.wram.cur_map)
        .and_then(|m| {
            m.texts.iter().position(|t| {
                matches!(t, MapText::Text(i) if gb.data.text.names.get(usize::from(*i)).is_some_and(|n| n == label))
            })
        })
        .and_then(|i| u8::try_from(i + 1).ok())
        .unwrap_or(0)
}

/// Skrypt bieżącej mapy (`wCurMapScriptPtr`); mapy bez przeniesionego skryptu nic nie robią.
///
/// # Źródło asm
/// `home/overworld.asm` → `RunMapScript` (`SwitchToMapRomBank`, `jp hl` do `wCurMapScriptPtr`).
///
/// Mapy, których skrypt to sam `ExecuteCurMapScriptInTable` z trzema krokami trenerów (Viridian Forest, Route 3…;
/// ETAP R25), wykonują [`crate::home::trainers::trainer_map_script`].
///
/// Centra Pokémon (ETAP R37): `Serial_TryEstablishingExternallyClockedConnection` zeruje `hSerialReceiveData` (bez kabla
/// nic nie przychodzi), potem `EnableAutoTextBoxDrawing`.
///
/// # Uproszczenia
/// Skrypty pozostałych map (oraz `TryPushingBoulder`) — kolejne etapy.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`] (teksty w skryptach).
pub async fn run_cur_map_script(gb: &mut Gb) -> GameResult {
    let (label, trainer_script) = gb.data.map(gb.wram.cur_map).map_or_else(
        || (String::new(), None),
        |m| {
            let var = m.trainers.as_ref().and_then(|t| t.script_var.clone());
            (m.label.clone(), var)
        },
    );
    match label.as_str() {
        "RedsHouse2F" => reds_house_2f::reds_house_2f_script(gb),
        "PalletTown" => Box::pin(pallet_town::pallet_town_script(gb)).await?,
        "OaksLab" => Box::pin(oaks_lab::oaks_lab_script(gb)).await?,
        "ViridianCity" => Box::pin(viridian_city::viridian_city_script(gb)).await?,
        "ViridianMart" => Box::pin(viridian_mart::viridian_mart_script(gb)).await?,
        // ETAP R43: domy wymian (`Route2TradeHouse_Script` itd. — `jp EnableAutoTextBoxDrawing`).
        // ETAP R44: `jp EnableAutoTextBoxDrawing` (brama Route 2, Fuchsia City, szkoła, dom na dachu Celadon
        // Mansion) i `jp DisableAutoTextBoxDrawing` (bramy Route 11 i 15, piętro).
        "RedsHouse1F"
        | "Route2TradeHouse"
        | "CeruleanTradeHouse"
        | "VermilionTradeHouse"
        | "Route2Gate"
        | "FuchsiaCity"
        | "ViridianSchoolHouse"
        | "CeladonMansionRoofHouse" => {
            crate::home::window::enable_auto_text_box_drawing(gb);
        }
        "Route11Gate2F" | "Route15Gate2F" => crate::home::window::disable_auto_text_box_drawing(gb),
        "ViridianGym" => Box::pin(viridian_gym::viridian_gym_script(gb)).await?,
        "Museum1F" => museum_1f::museum_1f_script(gb),
        "BillsHouse" => {
            // `BillsHouse_Script`: `EnableAutoTextBoxDrawing`, `CallFunctionInTable` (`BillsHouseDefaultScript` =
            // `ret`; kroki z Billem-Pokémonem — krok fabuły).
            crate::home::window::enable_auto_text_box_drawing(gb);
            if gb.r8(crate::ram::W_BILLS_HOUSE_CUR_SCRIPT) != 0 {
                gb.port.log("[skrypt] BillsHouse: krok z Billem — krok fabuły");
            }
        }
        "CeladonMartElevator" => Box::pin(celadon_mart_elevator::celadon_mart_elevator_script(gb)).await,
        "PokemonMansion1F" => Box::pin(pokemon_mansion_1f::pokemon_mansion_1f_script(gb)).await?,
        "SeafoamIslands1F" | "SeafoamIslandsB1F" | "SeafoamIslandsB2F" => {
            Box::pin(seafoam_islands::seafoam_islands_script(gb, &label)).await;
        }
        _ if label.ends_with("Pokecenter") => {
            gb.w8(crate::ram::H_SERIAL_RECEIVE_DATA, 0);
            crate::home::window::enable_auto_text_box_drawing(gb);
        }
        _ => {
            if let Some(var) = trainer_script {
                Box::pin(crate::home::trainers::trainer_map_script(gb, &var)).await?;
            }
        }
    }
    Ok(())
}
