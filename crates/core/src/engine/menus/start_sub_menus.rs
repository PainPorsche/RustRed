//! `engine/menus/start_sub_menus.asm`: pozycje menu START (ETAP R5: `POKéMON` przy pustej drużynie, OPTION).

use crate::engine::menus::main_menu::display_option_menu;
use crate::exec::GameResult;
use crate::home::copy2::{clear_screen, load_screen_tiles_from_buffer2};
use crate::home::load_font::load_text_box_tile_patterns;
use crate::home::update_sprites::update_sprites;
use crate::mem::Gb;

/// Pozycja menu START po wybraniu: `true` = wróć do `RedisplayStartMenu`.
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `StartMenu_Pokemon` (`wPartyCount = 0` → `RedisplayStartMenu`),
/// `StartMenu_Option` (`hAutoBGTransferEnabled = 0`, `ClearScreen`, `UpdateSprites`, `DisplayOptionMenu`,
/// `LoadScreenTilesFromBuffer2`, `LoadTextBoxTilePatterns`, `UpdateSprites`).
///
/// # Uproszczenia
/// `POKéDEX`, `POKéMON` z drużyną, ITEM, karta trenera i SAVE — kolejne etapy (R8, R19): tu komunikat w konsoli
/// i powrót do menu (na Game Boyu otworzyłyby się ich ekrany).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn start_sub_menu(gb: &mut Gb, item: u8) -> GameResult {
    match item {
        1 if gb.wram.party_count == 0 => {}
        5 => {
            gb.hram.auto_bg_transfer_enabled = 0;
            clear_screen(gb).await;
            update_sprites(gb);
            display_option_menu(gb, crate::engine::menus::main_menu::OPTION_LAG_FROM_START_MENU).await?;
            load_screen_tiles_from_buffer2(gb);
            load_text_box_tile_patterns(gb).await;
            update_sprites(gb);
        }
        _ => {
            let name = ["POKéDEX", "POKéMON", "ITEM", "karta trenera", "SAVE"]
                .get(usize::from(item))
                .copied()
                .unwrap_or("?");
            gb.port.log(&format!("[MENU] {name} — kolejny etap (R8/R19)"));
        }
    }
    Ok(())
}
