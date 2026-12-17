//! `home/reload_tiles.asm`: `ReloadMapData` (ETAP R8b).

use crate::home::lcd::{disable_lcd, enable_lcd};
use crate::home::load_font::load_text_box_tile_patterns_now;
use crate::home::overworld::load_current_map_view;
use crate::home::overworld_maps::load_tileset_tile_pattern_data;
use crate::mem::Gb;

/// Przy wyłączonym LCD ładuje ponownie kafelki ramek, widok mapy i grafikę tilesetu.
///
/// # Źródło asm
/// `home/reload_tiles.asm` → `ReloadMapData` (`DisableLCD`, `LoadTextBoxTilePatterns`, `LoadCurrentMapView`,
/// `LoadTilesetTilePatternData`, `EnableLCD`).
///
/// # Zgodność ze sprzętem
/// Bez klatek (LCD wyłączony — kopie od razu, VBlank nie przychodzi).
///
/// # Uproszczenia
/// Przełączanie banku ROM pominięte.
pub fn reload_map_data(gb: &mut Gb) {
    disable_lcd(gb);
    load_text_box_tile_patterns_now(gb);
    load_current_map_view(gb);
    load_tileset_tile_pattern_data(gb);
    enable_lcd(gb);
}

/// Przy wyłączonym LCD ładuje ponownie grafikę tilesetu mapy (po ekranie statusu z PC; ETAP R38).
///
/// # Źródło asm
/// `home/reload_tiles.asm` → `ReloadTilesetTilePatterns` (`DisableLCD`, `LoadTilesetTilePatternData`, `EnableLCD`).
///
/// # Uproszczenia
/// Przełączanie banku ROM pominięte.
pub fn reload_tileset_tile_patterns(gb: &mut Gb) {
    disable_lcd(gb);
    load_tileset_tile_pattern_data(gb);
    enable_lcd(gb);
}
