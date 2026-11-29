//! `engine/overworld/tilesets.asm`: `LoadTilesetHeader`.

use crate::home::overworld_maps::load_destination_warp_position;
use crate::mem::Gb;

/// Dane tilesetu do WRAM i — po zmianie tilesetu albo w lochu — pozycja z warpu docelowego.
///
/// # Źródło asm
/// `engine/overworld/tilesets.asm` → `LoadTilesetHeader` (kopia 11 bajtów z `Tilesets`, `hTileAnimations`,
/// `hMovingBGTilesCounter1 = 0`, `DungeonTilesets`,
/// `hPreviousTileset`, `LoadDestinationWarpPosition`, `wYBlockCoord/wXBlockCoord = współrzędna & 1`).
///
/// # Zgodność ze sprzętem
/// Pozycja z warpu tylko, gdy tileset jest na liście lochów albo różni się od poprzedniego, a `wDestinationWarpID`
/// ≠ $FF — dlatego przejście przez połączenie map z tym samym tilesetem nie zmienia współrzędnych.
///
/// # Uproszczenia
/// Wskaźniki tilesetu (grafika, bloki, kolizje, lada) nie są w modelu — silnik czyta je
/// z danych po `wCurMapTileset`; do WRAM trafia `wGrassTile`.
pub fn load_tileset_header(gb: &mut Gb) {
    let tileset = gb.wram.cur_map_tileset;
    gb.wram.grass_tile = gb
        .data
        .tileset(tileset)
        .and_then(|t| t.grass_tile)
        .unwrap_or(0xFF);
    gb.hram.tile_animations = gb.data.tileset(tileset).map_or(0, |t| t.animations);
    gb.hram.moving_bg_tiles_counter1 = 0;
    let dungeon = gb.data.overworld.dungeon_tilesets.contains(&tileset);
    if !dungeon && tileset == gb.hram.warp_destination_map {
        return; // hPreviousTileset
    }
    let warp = gb.wram.destination_warp_id;
    if warp == 0xFF {
        return;
    }
    load_destination_warp_position(gb, warp);
    gb.wram.y_block_coord = gb.wram.y_coord & 1;
    gb.wram.x_block_coord = gb.wram.x_coord & 1;
}
