//! `home/hidden_events.asm`, `engine/events/hidden_events/bookshelves.asm`, `engine/events/card_key.asm`:
//! A przy ukrytym obiekcie, półce albo drzwiach na kartę (ETAP R5).

use crate::data::HiddenFunction;
use crate::engine::events::hidden_items::{hidden_coins, hidden_items};
use crate::engine::overworld::hidden_events::check_for_hidden_event;
use crate::exec::GameResult;
use crate::home::text::{coord, peek};
use crate::home::text_script::print_predef_text_id;
use crate::home::window::enable_auto_text_box_drawing;
use crate::hw::{BIT_NO_AUTO_TEXT_BOX, PAD_A, SPRITE_FACING_UP, sprite1};
use crate::mem::Gb;

/// A w `OverworldLoop`: ukryty obiekt, potem półka/rzeźba, potem drzwi na kartę; wynik w `hItemAlreadyFound`
/// (0 = coś obsłużono, `$FF` = nic).
///
/// # Źródło asm
/// `home/hidden_events.asm` → `CheckForHiddenEventOrBookshelfOrCardKeyDoor` (`.hiddenEventNotFound`,
/// `.nothingFound`, `.done`).
///
/// # Uproszczenia
/// Procedury ukrytych obiektów bez portu (zob. `other_hidden_event`) — komunikat w konsoli, A uznane za obsłużone
/// (jak po wykonaniu procedury).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn check_for_hidden_event_or_bookshelf_or_card_key_door(gb: &mut Gb) -> GameResult {
    if gb.hram.joy_held & PAD_A == 0 {
        gb.hram.item_already_found = 0xFF;
        return Ok(());
    }
    if let Some(function) = check_for_hidden_event(gb) {
        match function {
            HiddenFunction::PredefText(id) => {
                enable_auto_text_box_drawing(gb);
                print_predef_text_id(gb, id).await?;
            }
            HiddenFunction::Other(name) if name == "HiddenItems" => Box::pin(hidden_items(gb)).await?,
            HiddenFunction::Other(name) if name == "HiddenCoins" => Box::pin(hidden_coins(gb)).await?,
            HiddenFunction::Other(name) if name == "OpenPokemonCenterPC" => {
                open_pokemon_center_pc(gb).await?;
            }
            HiddenFunction::Other(name) => Box::pin(other_hidden_event(gb, &name)).await?,
        }
        gb.hram.item_already_found = 0;
        return Ok(());
    }
    print_bookshelf_text(gb).await?;
    gb.hram.item_already_found = if gb.hram.interacted_with_bookshelf == 0 {
        0
    } else {
        0xFF
    };
    Ok(())
}

/// Procedury ukrytych obiektów z własną logiką (ETAP R43, R44); pozostałe — komunikat w konsoli.
///
/// # Źródło asm
/// `engine/events/hidden_events/{gym_statues,bench_guys,magazines,oaks_lab_posters}.asm`,
/// `scripts/PokemonMansion1F.asm` → `Mansion1Script_Switches`; ETAP R44:
/// `engine/events/hidden_events/{route_15_binoculars,museum_fossils,bills_house_pc,school_notebooks,school_blackboard}.asm`.
///
/// # Uproszczenia
/// Automaty w Game Corner, quiz na Cinnabar, kosze w Vermilion, gra Safari, przełączniki Mansion 2F–B1F, Game Boye
/// w klubie kablowym — kroki fabuły.
///
/// # Errors
/// Soft reset w tekstach.
async fn other_hidden_event(gb: &mut Gb, name: &str) -> GameResult {
    use crate::engine::events::hidden_events::{
        bench_guys, bills_house_pc, gym_statues, magazines, museum_fossils, oaks_lab_posters,
        route_15_binoculars, school_blackboard, school_notebooks,
    };
    match name {
        "GymStatues" => gym_statues::gym_statues(gb).await,
        "PrintBenchGuyText" => bench_guys::print_bench_guy_text(gb).await,
        "PrintMagazinesText" => magazines::print_magazines_text(gb).await,
        "DisplayOakLabRightPoster" => oaks_lab_posters::display_oak_lab_right_poster(gb).await,
        "Mansion1Script_Switches" => crate::scripts::pokemon_mansion_1f::mansion1_script_switches(gb).await,
        // ETAP R44.
        "Route15GateLeftBinoculars" => route_15_binoculars::route_15_gate_left_binoculars(gb).await,
        "AerodactylFossil" => museum_fossils::aerodactyl_fossil(gb).await,
        "KabutopsFossil" => museum_fossils::kabutops_fossil(gb).await,
        "BillsHousePC" => bills_house_pc::bills_house_pc(gb).await,
        "PrintNotebookText" => school_notebooks::print_notebook_text(gb).await,
        "PrintBlackboardLinkCableText" => school_blackboard::print_blackboard_link_cable_text(gb).await,
        _ => {
            gb.port.log(&format!("[A] ukryty obiekt: {name} — kolejny etap"));
            Ok(())
        }
    }
}

/// Komputer w Centrum Pokémon (gracz patrzy w górę).
///
/// # Źródło asm
/// `engine/events/hidden_events/pokecenter_pc.asm` → `OpenPokemonCenterPC` (`1 << BIT_NO_AUTO_TEXT_BOX`,
/// `PokemonCenterPCText` → `script_pokecenter_pc`).
///
/// # Errors
/// Soft reset w menu i tekstach.
async fn open_pokemon_center_pc(gb: &mut Gb) -> GameResult {
    if gb.wram.spr1(sprite1::FACING_DIRECTION) != SPRITE_FACING_UP {
        return Ok(());
    }
    enable_auto_text_box_drawing(gb);
    gb.wram.auto_text_box_drawing_control = 1 << BIT_NO_AUTO_TEXT_BOX;
    let Some(id) = gb.data.text.predef_id("PokemonCenterPCText") else {
        return Ok(());
    };
    print_predef_text_id(gb, id).await
}

/// Tekst półki albo rzeźby przed graczem patrzącym w górę (kafelek (8, 7) ekranu i tileset w `BookshelfTileIDs`).
///
/// # Źródło asm
/// `engine/events/hidden_events/bookshelves.asm` → `PrintBookshelfText` (`.loop`, `.noMatch` → `PrintCardKeyText`).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn print_bookshelf_text(gb: &mut Gb) -> GameResult {
    if gb.wram.spr1(sprite1::FACING_DIRECTION) == SPRITE_FACING_UP {
        let (tileset, tile) = (gb.wram.cur_map_tileset, peek(gb, coord(8, 7)));
        let shelf = gb
            .data
            .text
            .bookshelves
            .iter()
            .find(|b| b.tileset == tileset && b.tile == tile)
            .copied();
        if let Some(shelf) = shelf {
            enable_auto_text_box_drawing(gb);
            print_predef_text_id(gb, shelf.text).await?;
            gb.hram.interacted_with_bookshelf = 0;
            return Ok(());
        }
    }
    gb.hram.interacted_with_bookshelf = 0xFF;
    print_card_key_text(gb);
    Ok(())
}

/// Drzwi na kartę w Silph Co.
///
/// # Źródło asm
/// `engine/events/card_key.asm` → `PrintCardKeyText` (poza mapami z `SilphCoMapList` — od razu powrót).
///
/// # Uproszczenia
/// W Silph Co (poza zakresem PyRed po ETAPIE 5) — komunikat w konsoli.
pub fn print_card_key_text(gb: &mut Gb) {
    if gb.data.text.card_key_maps.contains(&gb.wram.cur_map) {
        gb.port.log("[A] drzwi na kartę (Silph Co) — kolejny etap");
    }
}
