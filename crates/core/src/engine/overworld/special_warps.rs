//! `engine/overworld/special_warps.asm`: `PrepareForSpecialWarp`, `LoadSpecialWarpData` (ETAP R7b: nowa gra;
//! ETAP R10: warp ucieczki po porażce i warp lotu; ETAP R41: warp lochu).

use crate::engine::battle::consts::BIT_ESCAPE_WARP;
use crate::engine::overworld::tilesets::load_tileset_header;
use crate::home::overworld::event_displacement;
use crate::hw::{BIT_DEBUG_MODE, BIT_DUNGEON_WARP, BIT_FLY_OR_DUNGEON_WARP, PALLET_TOWN};
use crate::mem::Gb;

/// Przygotowuje warp specjalny: pozycja i tileset z `NewGameWarp`, nagłówek tilesetu i `wLastMap`.
///
/// # Źródło asm
/// `engine/overworld/special_warps.asm` → `PrepareForSpecialWarp` (`LoadSpecialWarpData`, `predef LoadTilesetHeader`,
/// `res BIT_FLY_OR_DUNGEON_WARP`, `.setNewGameMatWarp`: `wLastMap = PALLET_TOWN`, chyba że `wStatusFlags3` ≠ 0 —
/// wtedy trafia tam wartość `wStatusFlags3`, jak w oryginale).
///
/// # Zgodność ze sprzętem
/// `wLastMap` zostaje bez zmian przy `BIT_DUNGEON_WARP`.
///
/// # Uproszczenia
/// Port zna warp nowej gry, ucieczki (porażka, Escape Rope, DIG, TELEPORT), lotu i lochu; `TradeCenter`/`Colosseum`
/// i `PrepareNewGameDebug` (`BIT_DEBUG_MODE`) — bez kabla i trybu debugowania.
pub async fn prepare_for_special_warp(gb: &mut Gb) {
    load_special_warp_data(gb);
    // ETAP R12: po porażce praca przed `LoadTilesetHeader` bywa dłuższa niż klatka (wyrocznia `# pc`; w grze bez).
    crate::home::update_sprites::work_vblank_at(gb, "LoadTilesetHeader", false).await;
    load_tileset_header(gb);
    let fly = gb.wram.status_flags6 & (1 << BIT_FLY_OR_DUNGEON_WARP) != 0;
    gb.wram.status_flags6 &= !(1 << BIT_FLY_OR_DUNGEON_WARP);
    let b = if fly { gb.wram.destination_map } else { PALLET_TOWN };
    let a = if gb.wram.status_flags3 == 0 {
        b
    } else {
        gb.wram.status_flags3
    };
    if gb.wram.status_flags6 & (1 << BIT_DUNGEON_WARP) == 0 {
        gb.wram.last_map = a;
    }
}

/// Kopiuje `NewGameWarp` (albo punkt lądowania z `FlyWarpDataPtr`) do `wCurMap`,
/// `wCurrentTileBlockMapViewPointer`, `wYCoord`, `wXCoord`, `wYBlockCoord`, `wXBlockCoord` i `wCurMapTileset`;
/// zeruje przesunięcia od warpu specjalnego, `wDestinationWarpID = $FF`.
///
/// # Źródło asm
/// `engine/overworld/special_warps.asm` → `LoadSpecialWarpData` (gałąź `NewGameWarp`, `.copyWarpData`: 7 bajtów
/// `special_warp_spec` i tileset, `.notNewGameWarp`: `BIT_ESCAPE_WARP` → `wLastBlackoutMap`, inaczej
/// `wDestinationMap`, `.usedFlyWarp`, `.copyWarpData2`: 6 bajtów `fly_warp`, tileset `OVERWORLD`, `.done`),
/// `data/maps/special_warps.asm` → `NewGameWarp`, `FlyWarpDataPtr`.
///
/// # Uproszczenia
/// Mapy spoza `FlyWarpDataPtr` i `DungeonWarpList` (oryginał czyta dalej ROM bez końca listy) — pozycja bez zmian.
fn load_special_warp_data(gb: &mut Gb) {
    let debug_or_fly = gb.wram.status_flags6 & ((1 << BIT_DEBUG_MODE) | (1 << BIT_FLY_OR_DUNGEON_WARP)) != 0;
    if debug_or_fly {
        load_fly_or_dungeon_warp(gb);
        return;
    }
    {
        let [map, x, y, tileset] = gb.data.oak_speech.new_game_warp;
        let width = gb.data.map(map).map_or(0, |m| m.width);
        let w = &mut gb.wram;
        w.cur_map = map;
        w.current_tile_block_map_view_pointer = event_displacement(width, x, y);
        w.y_coord = y;
        w.x_coord = x;
        w.y_block_coord = y & 1;
        w.x_block_coord = x & 1;
        w.cur_map_tileset = tileset;
    }
    gb.wram.y_offset_since_last_special_warp = 0;
    gb.wram.x_offset_since_last_special_warp = 0;
    gb.wram.destination_warp_id = 0xFF;
}

/// `wDungeonWarpDataEntrySize` ($D12F): krok tabeli `DungeonWarpData` (6).
const W_DUNGEON_WARP_DATA_ENTRY_SIZE: u16 = 0xD12F;

/// `.copyWarpData2`: wskaźnik widoku (`event_displacement`), Y, X i połówki bloków punktu `fly_warp` mapy `map`.
fn set_warp_spot(gb: &mut Gb, map: u8, x: u8, y: u8) {
    let width = gb.data.map(map).map_or(0, |m| m.width);
    let w = &mut gb.wram;
    w.current_tile_block_map_view_pointer = event_displacement(width, x, y);
    w.y_coord = y;
    w.x_coord = x;
    w.y_block_coord = y & 1;
    w.x_block_coord = x & 1;
}

/// `.notNewGameWarp`: warp lochu (dziura: `wDungeonWarpDestinationMap`, punkt z `DungeonWarpList`/`DungeonWarpData`),
/// ucieczki (`wLastBlackoutMap`) albo lotu (`wDestinationMap`) do punktu z `FlyWarpDataPtr`.
///
/// # Źródło asm
/// `engine/overworld/special_warps.asm` → `LoadSpecialWarpData.notNewGameWarp`, `.usedDungeonWarp`,
/// `.dungeonWarpListLoop`, `.matchedDungeonWarpID`, `.otherDestination`, `.usedFlyWarp`, `.flyWarpDataPtrLoop`,
/// `.foundFlyWarpMatch`, `.copyWarpData2`, `.done`.
///
/// # Uproszczenia
/// Jak w [`load_special_warp_data`].
fn load_fly_or_dungeon_warp(gb: &mut Gb) {
    if gb.wram.status_flags6 & (1 << BIT_DUNGEON_WARP) != 0 {
        // .usedDungeonWarp (ETAP R41)
        gb.wram.status_flags3 &= !(1 << crate::hw::BIT_ON_DUNGEON_WARP);
        let map = gb.r8(crate::engine::overworld::hidden_events::W_DUNGEON_WARP_DESTINATION_MAP);
        let which = gb.r8(crate::engine::overworld::hidden_events::W_WHICH_DUNGEON_WARP);
        gb.wram.cur_map = map;
        gb.w8(W_DUNGEON_WARP_DATA_ENTRY_SIZE, 6);
        let spot = gb
            .data
            .overworld
            .dungeon_warps
            .iter()
            .find(|(m, id, ..)| *m == map && *id == which)
            .map(|(_, _, x, y)| (*x, *y));
        if let Some((x, y)) = spot {
            set_warp_spot(gb, map, x, y);
        }
        gb.wram.cur_map_tileset = 0; // OVERWORLD
    } else {
        let escape = gb.wram.status_flags6 & (1 << BIT_ESCAPE_WARP) != 0;
        gb.wram.status_flags6 &= !(1 << BIT_ESCAPE_WARP);
        let map = if escape {
            gb.r8(crate::ram::W_LAST_BLACKOUT_MAP)
        } else {
            gb.wram.destination_map
        };
        gb.wram.cur_map = map;
        let spot = gb
            .data
            .overworld
            .fly_warps
            .iter()
            .find(|(id, ..)| *id == map)
            .copied();
        if let Some((_, x, y)) = spot {
            set_warp_spot(gb, map, x, y);
        }
        gb.wram.cur_map_tileset = 0; // OVERWORLD
    }
    gb.wram.y_offset_since_last_special_warp = 0;
    gb.wram.x_offset_since_last_special_warp = 0;
    gb.wram.destination_warp_id = 0xFF;
}
