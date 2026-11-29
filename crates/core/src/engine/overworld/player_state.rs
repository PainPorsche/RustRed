//! `engine/overworld/player_state.asm`: kafelek i pozycja przed graczem.

use crate::hw::{SPRITE_FACING_DOWN, SPRITE_FACING_LEFT, SPRITE_FACING_RIGHT, SPRITE_FACING_UP, sprite1};
use crate::mem::Gb;

/// Kafelek i pole przed graczem: zwraca (`d` = Y, `e` = X, `c` = kafelek) i zapisuje `wTileInFrontOfPlayer`.
///
/// # Źródło asm
/// `engine/overworld/player_state.asm` → `_GetTileAndCoordsInFrontOfPlayer` (`predef
/// GetTileAndCoordsInFrontOfPlayer`): kafelki `wTileMap` (8, 11) w dół, (8, 7) w górę, (6, 9) w lewo, (10, 9) w prawo.
///
/// # Zgodność ze sprzętem
/// Współrzędne 8-bitowe z przekręceniem (`inc d`/`dec d`). Przy kierunku spoza czterech wartości kafelkiem jest
/// sam kierunek (rejestr `a` w `.storeTile`) — jak w oryginale.
///
/// # Uproszczenia
/// Brak.
pub fn get_tile_and_coords_in_front_of_player(gb: &mut Gb) -> (u8, u8, u8) {
    let (mut d, mut e) = (gb.wram.y_coord, gb.wram.x_coord);
    let facing = gb.wram.spr1(sprite1::FACING_DIRECTION);
    let tile = |x, y| gb.wram.tile(x, y).unwrap_or(0);
    let c = match facing {
        SPRITE_FACING_DOWN => {
            d = d.wrapping_add(1);
            tile(8, 11)
        }
        SPRITE_FACING_UP => {
            d = d.wrapping_sub(1);
            tile(8, 7)
        }
        SPRITE_FACING_LEFT => {
            e = e.wrapping_sub(1);
            tile(6, 9)
        }
        SPRITE_FACING_RIGHT => {
            e = e.wrapping_add(1);
            tile(10, 9)
        }
        other => other,
    };
    gb.wram.tile_in_front_of_player = c;
    (d, e, c)
}

/// Czy gracz patrzy na brzeg mapy (stoi na skrajnym polu w kierunku patrzenia).
///
/// # Źródło asm
/// `engine/overworld/player_state.asm` → `IsPlayerFacingEdgeOfMap` (`.facingDown`: `2 × wCurMapHeight − 1 == Y` …).
#[must_use]
pub fn is_player_facing_edge_of_map(gb: &Gb) -> bool {
    let (y, x) = (gb.wram.y_coord, gb.wram.x_coord);
    match gb.wram.spr1(sprite1::FACING_DIRECTION) >> 2 {
        0 => gb.wram.cur_map_height.wrapping_mul(2).wrapping_sub(1) == y,
        1 => y == 0,
        2 => x == 0,
        3 => gb.wram.cur_map_width.wrapping_mul(2).wrapping_sub(1) == x,
        // `srl a` z innego kierunku skacze poza tabelę `dw` (dowolny kod w ROM-ie) — tu: nie.
        _ => false,
    }
}

/// Czy przed graczem jest kafelek „dywanu” warpu (dla kierunku patrzenia).
///
/// # Źródło asm
/// `engine/overworld/player_state.asm` → `IsWarpTileInFrontOfPlayer`, `IsSSAnneBowWarpTileInFrontOfPlayer`
/// (`WarpTileListPointers` z `data/tilesets/warp_carpet_tile_ids.asm`).
#[must_use]
pub fn is_warp_tile_in_front_of_player(gb: &mut Gb) -> bool {
    get_tile_and_coords_in_front_of_player(gb);
    let tile = gb.wram.tile_in_front_of_player;
    if gb
        .data
        .map_by_label("SSAnneBow")
        .is_some_and(|m| m.id == gb.wram.cur_map)
    {
        return tile == 0x15;
    }
    let facing = usize::from(gb.wram.spr1(sprite1::FACING_DIRECTION) >> 2);
    gb.data
        .overworld
        .warp_carpet_tiles
        .get(facing)
        .is_some_and(|list| list.contains(&tile))
}

/// Czy gracz stoi na drzwiach albo kafelku warpu; kafelek warpu gasi `BIT_STANDING_ON_WARP`.
///
/// # Źródło asm
/// `engine/overworld/player_state.asm` → `IsPlayerStandingOnDoorTileOrWarpTile` (`WarpTileIDPointers`).
///
/// # Zgodność ze sprzętem
/// C = 1 (warp) dla drzwi i dla kafelka warpu; w drugim przypadku bit „stoi na warpie” jest zerowany, jak w asm.
pub fn is_player_standing_on_door_tile_or_warp_tile(gb: &mut Gb) -> bool {
    if crate::engine::overworld::doors::is_player_standing_on_door_tile(gb) {
        return true;
    }
    let tile = gb.wram.tile(8, 9).unwrap_or(0);
    let warp = gb
        .data
        .tileset(gb.wram.cur_map_tileset)
        .is_some_and(|t| t.warp_tiles.contains(&tile));
    if warp {
        gb.wram.movement_flags &= !(1 << crate::hw::BIT_STANDING_ON_WARP);
    }
    warp
}

/// Czy gracz stoi na warpie (po walce): ustawia `wDestinationWarpID`, `hWarpDestinationMap`
/// i `BIT_STANDING_ON_WARP`.
///
/// # Źródło asm
/// `engine/overworld/player_state.asm` → `IsPlayerStandingOnWarp` (`.loop`, `.nextWarp1`, `.nextWarp2`).
///
/// # Uproszczenia
/// Brak.
pub fn is_player_standing_on_warp(gb: &mut Gb) {
    let count = usize::from(gb.wram.number_of_warps);
    for i in 0..count {
        let entry = gb
            .wram
            .warp_entries
            .get(i * 4..i * 4 + 4)
            .map(|e| [e[0], e[1], e[2], e[3]]);
        let Some([y, x, warp, map]) = entry else {
            return;
        };
        if y == gb.wram.y_coord && x == gb.wram.x_coord {
            gb.wram.destination_warp_id = warp;
            gb.hram.warp_destination_map = map;
            gb.wram.movement_flags |= 1 << crate::hw::BIT_STANDING_ON_WARP;
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::tests::test_gb;

    #[test]
    fn kafelek_przed_graczem_w_kazdym_kierunku() {
        let mut gb = test_gb();
        gb.wram.y_coord = 5;
        gb.wram.x_coord = 0;
        gb.wram.set_tile(8, 11, 0x11);
        gb.wram.set_tile(8, 7, 0x22);
        gb.wram.set_tile(6, 9, 0x33);
        gb.wram.set_tile(10, 9, 0x44);
        for (facing, expected) in [
            (0x0, (6, 0, 0x11)),
            (0x4, (4, 0, 0x22)),
            (0x8, (5, 0xFF, 0x33)),
            (0xC, (5, 1, 0x44)),
        ] {
            gb.wram.set_spr1(sprite1::FACING_DIRECTION, facing);
            assert_eq!(get_tile_and_coords_in_front_of_player(&mut gb), expected);
            assert_eq!(gb.wram.tile_in_front_of_player, expected.2);
        }
        gb.wram.set_spr1(sprite1::FACING_DIRECTION, 0x3);
        assert_eq!(get_tile_and_coords_in_front_of_player(&mut gb).2, 0x3);
    }
}
