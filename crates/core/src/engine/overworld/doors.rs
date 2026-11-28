//! `engine/overworld/doors.asm`: `IsPlayerStandingOnDoorTile`.

use crate::mem::Gb;

/// Czy gracz stoi na kafelku drzwi bieżącego tilesetu (C = 1 → `true`).
///
/// # Źródło asm
/// `engine/overworld/doors.asm` → `IsPlayerStandingOnDoorTile` (`DoorTileIDPointers`, kafelek (8, 9)).
///
/// # Zgodność ze sprzętem
/// Tileset spoza `DoorTileIDPointers` nie ma drzwi.
#[must_use]
pub fn is_player_standing_on_door_tile(gb: &Gb) -> bool {
    let tile = gb.wram.tile(8, 9).unwrap_or(0);
    gb.data
        .tileset(gb.wram.cur_map_tileset)
        .is_some_and(|t| t.door_tiles.contains(&tile))
}
