//! `engine/battle/animations.asm`: `CopyTileIDsFromList`, `CopyTileIDs` (ETAP R7a: Gengar w intro).

use crate::mem::Gb;

/// Wpisuje do `wTileMap` od adresu `hl` prostokąt `rows` × `columns` numerów kafelków z listy `tiles`, każdy
/// powiększony o `base` (`hBaseTileID`), i włącza `hAutoBGTransferEnabled`.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `CopyTileIDsFromList` (`hBaseTileID = c`, `GetTileIDList`), `CopyTileIDs`
/// (`.rowLoop`, `.columnLoop`, `ld a, $1` / `ldh [hAutoBGTransferEnabled], a`); wymiary z `TileIDListPointerTable`
/// (`data/tilemaps.asm`).
///
/// # Uproszczenia
/// Lista i wymiary przychodzą gotowe (w oryginale numer `TILEMAP_*` w rejestrze `b`); kafelki poza `wTileMap`
/// są pomijane.
pub fn copy_tile_ids_from_list(gb: &mut Gb, hl: u16, base: u8, tiles: &[u8], rows: u8, columns: u8) {
    *gb.hram.down_arrow_blink_count1() = base; // hBaseTileID ($FF8B)
    let mut source = tiles.iter();
    for row in 0..u16::from(rows) {
        for column in 0..u16::from(columns) {
            let tile = source.next().copied().unwrap_or(0).wrapping_add(base);
            write_tile(gb, hl.wrapping_add(row * 20).wrapping_add(column), tile);
        }
    }
    gb.hram.auto_bg_transfer_enabled = 1;
}

/// Zapis bajtu `wTileMap` pod adresem GB (poza buforem — bez zmian).
pub fn write_tile(gb: &mut Gb, address: u16, tile: u8) {
    let index = address.wrapping_sub(crate::home::text::W_TILE_MAP);
    if let Some(slot) = gb.wram.tile_map.get_mut(usize::from(index)) {
        *slot = tile;
    }
}
