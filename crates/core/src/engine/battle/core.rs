//! `engine/battle/core.asm`: `CopyUncompressedPicToHL` (ETAP R7a: Pokémon na ekranie tytułowym).

use crate::engine::battle::animations::write_tile;
use crate::mem::Gb;

/// Wpisuje do `wTileMap` od `hl` numery kafelków obrazka 7×7 kolumnami: `a`, `a + 1`, … w dół, potem w prawo.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `CopyUncompressedPicToHL` (`lb bc, 7, 7`, `.loop`, `.innerLoop`).
///
/// # Uproszczenia
/// Gałąź `.flipped` (`wSpriteFlipped`, obrazki odbite w walce) — R9.
pub fn copy_uncompressed_pic_to_hl(gb: &mut Gb, hl: u16, a: u8) {
    let mut tile = a;
    for column in 0..7_u16 {
        for row in 0..7_u16 {
            write_tile(gb, hl.wrapping_add(row * 20).wrapping_add(column), tile);
            tile = tile.wrapping_add(1);
        }
    }
}
