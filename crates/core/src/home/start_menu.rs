//! `home/start_menu.asm`: menu START (ETAP R5).

use crate::engine::menus::draw_start_menu::draw_start_menu;
use crate::engine::menus::start_sub_menus::{StartSubMenuExit, start_sub_menu};
use crate::exec::GameResult;
use crate::home::copy2::save_screen_tiles_to_buffer2;
use crate::home::joypad::joypad;
use crate::home::load_font::load_text_box_tile_patterns;
use crate::home::text_script::close_text_display;
use crate::home::window::{erase_menu_cursor, handle_menu_input, place_unfilled_arrow_menu_cursor};
use crate::hw::{EVENT_GOT_POKEDEX, PAD_A, PAD_B, PAD_DOWN, PAD_START, PAD_UP};
use crate::mem::Gb;

/// Menu START: rysowanie, kursor z zawijaniem, wybór pozycji, zamknięcie.
///
/// # Źródło asm
/// `home/start_menu.asm` → `DisplayStartMenu`, `RedisplayStartMenu` (`.loop`, `.checkIfDownPressed`,
/// `.buttonPressed`), `CloseStartMenu`.
///
/// # Zgodność ze sprzętem
/// Zawijanie góra/dół robi ta procedura (nie `HandleMenuInput`); wybór zapisany w
/// `wBattleAndStartSavedMenuItem`; B/START zamyka (czeka, aż A nie jest nowo wciśnięte, wczytuje ramki
/// tekstu — 4 klatki — i `CloseTextDisplay`).
///
/// # Uproszczenia
/// Dźwięk `SFX_START_MENU`, licznik kroków Safari — pominięte; pozycje z kolejnych etapów: [`start_sub_menu`].
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn display_start_menu(gb: &mut Gb) -> GameResult {
    gb.wram.walk_bike_surf_state_copy = gb.wram.walk_bike_surf_state;
    loop {
        // RedisplayStartMenu
        draw_start_menu(gb).await?;
        // Dłuższe menu (z POKéDEX) kończy klatkę: VBlank przerywa `UpdateSprites` (ETAP R26, trace `pokedex`).
        crate::home::update_sprites::update_sprites_split(gb).await;
        let b = loop {
            let b = handle_menu_input(gb).await?;
            let pokedex = gb.wram.event(EVENT_GOT_POKEDEX);
            if b & PAD_UP != 0 {
                if gb.wram.current_menu_item == 0 && gb.wram.last_menu_item == 0 {
                    gb.wram.current_menu_item = if pokedex { 6 } else { 5 };
                    erase_menu_cursor(gb);
                }
                continue;
            }
            if b & PAD_DOWN != 0 {
                if gb.wram.current_menu_item == if pokedex { 7 } else { 6 } {
                    gb.wram.current_menu_item = 0;
                    erase_menu_cursor(gb);
                }
                continue;
            }
            break b;
        };
        place_unfilled_arrow_menu_cursor(gb);
        gb.wram.battle_and_start_saved_menu_item = gb.wram.current_menu_item;
        if b & (PAD_B | PAD_START) != 0 {
            break;
        }
        save_screen_tiles_to_buffer2(gb);
        let item = gb.wram.current_menu_item + u8::from(!gb.wram.event(EVENT_GOT_POKEDEX));
        if item >= 6 {
            break; // EXIT
        }
        if item == 4 {
            // StartMenu_SaveReset kończy przez `HoldTextDisplayOpen`, nie przez `CloseStartMenu` (ETAP R29).
            return crate::engine::menus::start_sub_menus::start_menu_save_reset(gb).await;
        }
        match start_sub_menu(gb, item).await? {
            StartSubMenuExit::Redisplay => {}
            StartSubMenuExit::CloseStartMenu => break, // przedmiot z `UsableItems_CloseMenu`
            StartSubMenuExit::Closed => return Ok(()), // ruch pola: `CloseTextDisplay` już był (ETAP R41)
        }
    }
    close_start_menu(gb).await
}

/// Zamyka menu START.
///
/// # Źródło asm
/// `home/start_menu.asm` → `CloseStartMenu` (pętla `Joypad` do puszczenia nowego A, `LoadTextBoxTilePatterns`,
/// `CloseTextDisplay`).
///
/// # Errors
/// Soft reset z `Joypad`.
async fn close_start_menu(gb: &mut Gb) -> GameResult {
    loop {
        joypad(gb).await?;
        if gb.hram.joy_pressed & PAD_A == 0 {
            break;
        }
    }
    load_text_box_tile_patterns(gb).await;
    close_text_display(gb).await;
    Ok(())
}
