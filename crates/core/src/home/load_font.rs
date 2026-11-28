//! `home/load_font.asm`: czcionka i kafelki ramek tekstu w VRAM (ETAP R5).

use crate::home::copy2::{copy_video_data, copy_video_data_double_tiles};
use crate::mem::{Gb, V_CHARS1, V_CHARS2};

/// Kopiuje czcionkę (128 kafelków 1bpp) do `vFont` = kafelki $80–$FF.
///
/// # Źródło asm
/// `home/load_font.asm` → `LoadFontTilePatterns` (LCD włączony: `CopyVideoDataDouble`, 17 klatek; wyłączony:
/// od razu).
///
/// # Zgodność ze sprzętem
/// `vFont` ($8800) to te same bajty co kafelki sprite'ów $80–$FF — czcionka nadpisuje górną połowę grafik
/// sprite'ów (gracza też), dlatego `CloseTextDisplay` wczytuje je od nowa.
///
/// # Uproszczenia
/// Brak (stan LCD: bit `B_LCDC_ENABLE` w `rLCDC`, [`crate::mem::Io::lcd_on`]).
pub async fn load_font_tile_patterns(gb: &mut Gb) {
    let font = gb.data.text.font.clone();
    if gb.io.lcd_on() {
        copy_video_data_double_tiles(gb, V_CHARS1, &font).await;
    } else {
        gb.vram.write_tiles(V_CHARS1, &font);
    }
}

/// Kopiuje kafelki ramek tekstu (32 kafelki) do `vChars2` od $60.
///
/// # Źródło asm
/// `home/load_font.asm` → `LoadTextBoxTilePatterns` (LCD włączony: `CopyVideoData`, 5 klatek; wyłączony: od razu).
///
/// # Uproszczenia
/// Brak.
pub async fn load_text_box_tile_patterns(gb: &mut Gb) {
    let tiles = gb.data.text.text_box_tiles.clone();
    if gb.io.lcd_on() {
        copy_video_data(gb, V_CHARS2 + 0x60, &tiles).await;
    } else {
        load_text_box_tile_patterns_now(gb);
    }
}

/// Kopia kafelków ramek bez klatek (LCD wyłączony, np. w `LoadMapData`).
pub fn load_text_box_tile_patterns_now(gb: &mut Gb) {
    let tiles = gb.data.text.text_box_tiles.clone();
    gb.vram.write_tiles(V_CHARS2 + 0x60, &tiles);
}

/// Kopiuje kafelki pasków HP i statusów (`HpBarAndStatusGraphics`) do `vChars2` od $62.
///
/// # Źródło asm
/// `home/load_font.asm` → `LoadHpBarAndStatusTilePatterns` (LCD włączony: `CopyVideoData`; wyłączony:
/// `FarCopyData2` od razu).
///
/// # Uproszczenia
/// Brak.
pub async fn load_hp_bar_and_status_tile_patterns(gb: &mut Gb) {
    let tiles = gb.data.oak_speech.hp_bar_status.clone();
    if gb.io.lcd_on() {
        copy_video_data(gb, V_CHARS2 + 0x62, &tiles).await;
    } else {
        gb.vram.write_tiles(V_CHARS2 + 0x62, &tiles);
    }
}
