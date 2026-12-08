//! `engine/overworld/trainer_sight.asm`: zapamiętanie i przywrócenie pozycji sprite'a trenera na czas walki
//! (ETAP R24; widzenie trenerów `CheckTrainerSight` — ETAP R25).

use crate::hw::{sprite1, sprite2};
use crate::mem::Gb;

/// `hSpriteScreenYCoord` ($FFEB).
const H_SPRITE_SCREEN_Y_COORD: u16 = 0xFFEB;
/// `hSpriteScreenXCoord` ($FFEC).
const H_SPRITE_SCREEN_X_COORD: u16 = 0xFFEC;
/// `hSpriteMapYCoord` ($FFED).
const H_SPRITE_MAP_Y_COORD: u16 = 0xFFED;
/// `hSpriteMapXCoord` ($FFEE).
const H_SPRITE_MAP_X_COORD: u16 = 0xFFEE;

/// Pozycja sprite'a `wSpriteIndex` (piksele ekranu i pole mapy) do `hSprite…Coord`.
///
/// # Źródło asm
/// `engine/overworld/trainer_sight.asm` → `_GetSpritePosition1`; `home/trainers.asm` → `GetSpritePosition1`.
pub fn get_sprite_position1(gb: &mut Gb) {
    let offset = gb.wram.sprite_index.rotate_left(4);
    gb.write_symbol("hSpriteIndex", gb.wram.sprite_index);
    let values = [
        (H_SPRITE_SCREEN_Y_COORD, gb.wram.spr1(offset | sprite1::Y_PIXELS)),
        (H_SPRITE_SCREEN_X_COORD, gb.wram.spr1(offset | sprite1::X_PIXELS)),
        (H_SPRITE_MAP_Y_COORD, gb.wram.spr2(offset | sprite2::MAP_Y)),
        (H_SPRITE_MAP_X_COORD, gb.wram.spr2(offset | sprite2::MAP_X)),
    ];
    for (address, value) in values {
        gb.write_address(address, value);
    }
}

/// Przywraca pozycję sprite'a `wSpriteIndex` z `hSprite…Coord`.
///
/// # Źródło asm
/// `engine/overworld/trainer_sight.asm` → `_SetSpritePosition1`; `home/trainers.asm` → `SetSpritePosition1`.
pub fn set_sprite_position1(gb: &mut Gb) {
    let offset = gb.wram.sprite_index.rotate_left(4);
    gb.write_symbol("hSpriteIndex", gb.wram.sprite_index);
    let y = gb.read_address(H_SPRITE_SCREEN_Y_COORD).unwrap_or(0);
    let x = gb.read_address(H_SPRITE_SCREEN_X_COORD).unwrap_or(0);
    let map_y = gb.read_address(H_SPRITE_MAP_Y_COORD).unwrap_or(0);
    let map_x = gb.read_address(H_SPRITE_MAP_X_COORD).unwrap_or(0);
    gb.wram.set_spr1(offset | sprite1::Y_PIXELS, y);
    gb.wram.set_spr1(offset | sprite1::X_PIXELS, x);
    gb.wram.set_spr2(offset | sprite2::MAP_Y, map_y);
    gb.wram.set_spr2(offset | sprite2::MAP_X, map_x);
}
