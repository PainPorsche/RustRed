//! `home/reload_sprites.asm`: `ReloadMapSpriteTilePatterns` (ETAP R8b).

use crate::engine::overworld::map_sprites::init_map_sprites_now;
use crate::home::lcd::{disable_lcd, enable_lcd};
use crate::home::load_font::load_font_tile_patterns;
use crate::home::overworld_maps::load_player_sprite_graphics;
use crate::home::update_sprites::update_sprites;
use crate::hw::BIT_FONT_LOADED;
use crate::mem::Gb;

/// Ładuje ponownie grafiki sprite'ów mapy, gracza i czcionkę (po ekranie z inną grafiką, np. przezwisku).
///
/// # Źródło asm
/// `home/reload_sprites.asm` → `ReloadMapSpriteTilePatterns` (`res BIT_FONT_LOADED` na czas `InitMapSprites`,
/// `wSpriteSetID = 0`, `DisableLCD`, `InitMapSprites`, `EnableLCD`, `LoadPlayerSpriteGraphics`,
/// `LoadFontTilePatterns`, `UpdateSprites`).
pub async fn reload_map_sprite_tile_patterns(gb: &mut Gb) {
    let saved = gb.wram.font_loaded;
    gb.wram.font_loaded &= !(1 << BIT_FONT_LOADED);
    gb.wram.sprite_set_id = 0;
    disable_lcd(gb);
    init_map_sprites_now(gb);
    enable_lcd(gb);
    gb.wram.font_loaded = saved;
    load_player_sprite_graphics(gb).await;
    load_font_tile_patterns(gb).await;
    update_sprites(gb);
}
