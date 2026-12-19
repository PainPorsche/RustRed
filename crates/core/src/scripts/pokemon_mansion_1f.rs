//! `scripts/PokemonMansion1F.asm`: bramy przełączane ukrytym przełącznikiem (ETAP R43; reszta Pokémon Mansion — R61).

use crate::engine::overworld::update_map::replace_tile_block;
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound};
use crate::home::text_script::display_text_id;
use crate::home::yes_no::yes_no_choice;
use crate::hw::{BIT_CUR_MAP_LOADED_1, EVENT_MANSION_SWITCH_ON, SPRITE_FACING_UP, sprite1};
use crate::mem::Gb;
use crate::ram::W_NEW_TILE_BLOCK_ID;

/// Blok bramy poziomej.
const HORIZONTAL_GATE_BLOCK: u8 = 0x2D;
/// Blok pustej podłogi.
const EMPTY_FLOOR_BLOCK: u8 = 0x0E;
/// Blok (Y, X) bramy otwartej przy wyłączonym przełączniku.
const SWITCH_OFF_FLOOR: (u8, u8) = (6, 12);
/// Bloki (Y, X) bram zamkniętych przy wyłączonym przełączniku.
const SWITCH_OFF_GATES: [(u8, u8); 3] = [(3, 8), (8, 10), (13, 13)];

/// Skrypt mapy: podmiana bloków bram po wejściu albo po przełączniku, potem trenerzy.
///
/// # Źródło asm
/// `scripts/PokemonMansion1F.asm` → `PokemonMansion1F_Script` (`Mansion1CheckReplaceSwitchDoorBlocks`,
/// `EnableAutoTextBoxDrawing`, `ExecuteCurMapScriptInTable` z trzema krokami trenerów).
///
/// # Errors
/// Soft reset w tekście trenera.
pub async fn pokemon_mansion_1f_script(gb: &mut Gb) -> GameResult {
    mansion1_check_replace_switch_door_blocks(gb).await;
    Box::pin(crate::home::trainers::trainer_map_script(
        gb,
        "wPokemonMansion1FCurScript",
    ))
    .await
}

/// Po wczytaniu mapy (`BIT_CUR_MAP_LOADED_1`) zamyka albo otwiera bramy według `EVENT_MANSION_SWITCH_ON`.
///
/// # Źródło asm
/// `scripts/PokemonMansion1F.asm` → `Mansion1CheckReplaceSwitchDoorBlocks` (`.switchTurnedOn`),
/// `Mansion1LoadHorizontalGateBlock`, `Mansion1LoadEmptyFloorTileBlock`, `Mansion1ReplaceBlock`.
pub async fn mansion1_check_replace_switch_door_blocks(gb: &mut Gb) {
    let loaded = gb.wram.current_map_script_flags & (1 << BIT_CUR_MAP_LOADED_1) != 0;
    gb.wram.current_map_script_flags &= !(1 << BIT_CUR_MAP_LOADED_1);
    if !loaded {
        return;
    }
    let on = gb.wram.event(EVENT_MANSION_SWITCH_ON);
    let (floor, gates) = if on {
        (HORIZONTAL_GATE_BLOCK, EMPTY_FLOOR_BLOCK)
    } else {
        (EMPTY_FLOOR_BLOCK, HORIZONTAL_GATE_BLOCK)
    };
    replace_block(gb, SWITCH_OFF_FLOOR, floor).await;
    for at in SWITCH_OFF_GATES {
        replace_block(gb, at, gates).await;
    }
}

/// `wNewTileBlockID = block`, `predef ReplaceTileBlock` z (Y, X) = `at`.
async fn replace_block(gb: &mut Gb, (y, x): (u8, u8), block: u8) {
    gb.w8(W_NEW_TILE_BLOCK_ID, block);
    replace_tile_block(gb, y, x).await;
}

/// Ukryty przełącznik (gracz patrzy w górę): tekst `TEXT_POKEMONMANSION1F_SWITCH` przez `DisplayTextID`.
///
/// # Źródło asm
/// `scripts/PokemonMansion1F.asm` → `Mansion1Script_Switches` (`hJoyHeld = 0`, `hTextID`, `jp DisplayTextID`).
///
/// # Errors
/// Soft reset w tekście.
pub async fn mansion1_script_switches(gb: &mut Gb) -> GameResult {
    if gb.wram.spr1(sprite1::FACING_DIRECTION) != SPRITE_FACING_UP {
        return Ok(());
    }
    gb.hram.joy_held = 0;
    gb.hram.text_id = super::text_id(gb, "PokemonMansion1FSwitchText");
    Box::pin(display_text_id(gb)).await
}

/// Tekst przełącznika: „A secret switch! Press it?”, YES — „Who wouldn't?”, dźwięk i zmiana
/// `EVENT_MANSION_SWITCH_ON` (bramy zmieni skrypt mapy po zamknięciu tekstu), NO — „Not quite yet!”.
///
/// # Źródło asm
/// `scripts/PokemonMansion1F.asm` → `PokemonMansion1FSwitchText` (`YesNoChoice`,
/// `wDoNotWaitForButtonPressAfterDisplayingText = 1`, `set BIT_CUR_MAP_LOADED_1`, `SFX_GO_INSIDE`,
/// `CheckAndSetEvent` / `ResetEventReuseHL`).
///
/// # Errors
/// Soft reset w tekście i menu.
pub async fn pokemon_mansion_1f_switch_text(gb: &mut Gb) -> GameResult {
    crate::engine::text_asm::print_far(gb, "_PokemonMansion1FSwitchText").await?;
    if yes_no_choice(gb).await? {
        crate::engine::text_asm::print_far(gb, "_PokemonMansion1FSwitchNotPressedText").await?;
        return Ok(());
    }
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 1;
    gb.wram.current_map_script_flags |= 1 << BIT_CUR_MAP_LOADED_1;
    crate::engine::text_asm::print_far(gb, "_PokemonMansion1FSwitchPressedText").await?;
    play_sound(gb, Sfx::GoInside);
    let on = gb.wram.event(EVENT_MANSION_SWITCH_ON);
    gb.wram.set_event(EVENT_MANSION_SWITCH_ON, !on);
    Ok(())
}
