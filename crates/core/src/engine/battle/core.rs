//! `engine/battle/core.asm`: `CopyUncompressedPicToHL` (ETAP R7a: Pokémon na ekranie tytułowym).

use crate::engine::battle::animations::write_tile;
use crate::mem::Gb;

/// Wpisuje do `wTileMap` od `hl` numery kafelków obrazka 7×7 kolumnami: `a`, `a + 1`, … w dół, potem w prawo
/// (przy `wSpriteFlipped` — od prawej kolumny w lewo).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `CopyUncompressedPicToHL` (`lb bc, 7, 7`, `.loop`, `.innerLoop`, `.flipped`:
/// start 6 kolumn w prawo, `dec hl` po kolumnie); `CopyUncompressedPicToTilemap` (`hStartTileID`).
///
/// # Uproszczenia
/// Brak.
pub fn copy_uncompressed_pic_to_hl(gb: &mut Gb, hl: u16, a: u8) {
    let flipped = gb.wram.sprite_flipped != 0;
    let mut tile = a;
    for column in 0..7_u16 {
        let x = if flipped { 6 - column } else { column };
        for row in 0..7_u16 {
            write_tile(gb, hl.wrapping_add(row * 20).wrapping_add(x), tile);
            tile = tile.wrapping_add(1);
        }
    }
}
