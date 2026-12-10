//! `engine/overworld/trainer_sight.asm`: zapamiętanie i przywrócenie pozycji sprite'a trenera na czas walki
//! (ETAP R24), wzrok trenera i podejście do gracza (ETAP R25).

use crate::home::pathfinding::{W_NPC_MOVEMENT_DIRECTIONS2, calc_difference, move_sprite_};
use crate::hw::{
    BIT_SEEN_BY_TRAINER, NPC_MOVEMENT_DOWN, NPC_MOVEMENT_LEFT, NPC_MOVEMENT_RIGHT, NPC_MOVEMENT_UP,
    SPRITE_FACING_DOWN, SPRITE_FACING_LEFT, SPRITE_FACING_RIGHT, SPRITE_FACING_UP, sprite1, sprite2,
};
use crate::mem::Gb;
use crate::ram::{
    W_TRAINER_ENGAGE_DISTANCE, W_TRAINER_FACING_DIRECTION, W_TRAINER_SCREEN_X, W_TRAINER_SCREEN_Y,
    W_TRAINER_SPRITE_OFFSET,
};

/// Stała pozycja gracza na ekranie: Y w pikselach sprite'a.
const PLAYER_SCREEN_Y: u8 = 0x3C;
/// Stała pozycja gracza na ekranie: X w pikselach sprite'a.
const PLAYER_SCREEN_X: u8 = 0x40;

/// `hSpriteScreenYCoord` ($FFEB).
pub const H_SPRITE_SCREEN_Y_COORD: u16 = 0xFFEB;
/// `hSpriteScreenXCoord` ($FFEC).
pub const H_SPRITE_SCREEN_X_COORD: u16 = 0xFFEC;
/// `hSpriteMapYCoord` ($FFED).
pub const H_SPRITE_MAP_Y_COORD: u16 = 0xFFED;
/// `hSpriteMapXCoord` ($FFEE).
pub const H_SPRITE_MAP_X_COORD: u16 = 0xFFEE;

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

/// Trener `wSpriteIndex` podchodzi do gracza: lista kroków w `wNPCMovementDirections2` (o pole krótsza niż
/// odległość) i `MoveSprite_`; trener tuż obok gracza nie rusza się.
///
/// # Źródło asm
/// `engine/overworld/trainer_sight.asm` → `TrainerWalkUpToPlayer` (`CalcDifference`, `FillMemory`, `$FF`,
/// `jp MoveSprite_`).
pub fn trainer_walk_up_to_player(gb: &mut Gb) {
    gb.w8(W_TRAINER_SPRITE_OFFSET, gb.wram.sprite_index.rotate_left(4));
    read_trainer_screen_position(gb);
    let (screen, player, direction) = match gb.r8(W_TRAINER_FACING_DIRECTION) {
        SPRITE_FACING_DOWN => (W_TRAINER_SCREEN_Y, PLAYER_SCREEN_Y, NPC_MOVEMENT_DOWN),
        SPRITE_FACING_UP => (W_TRAINER_SCREEN_Y, PLAYER_SCREEN_Y, NPC_MOVEMENT_UP),
        SPRITE_FACING_LEFT => (W_TRAINER_SCREEN_X, PLAYER_SCREEN_X, NPC_MOVEMENT_LEFT),
        _ => (W_TRAINER_SCREEN_X, PLAYER_SCREEN_X, NPC_MOVEMENT_RIGHT),
    };
    let (distance, _) = calc_difference(player, gb.r8(screen));
    if distance == 0x10 {
        return; // trener stoi tuż obok gracza
    }
    let steps = distance.rotate_left(4).wrapping_sub(1);
    // `FillMemory` z `bc = steps` (przy 0 — 65536 bajtów; zasięg wzroku daje co najmniej 1).
    crate::home::tilemap::fill_memory(gb, W_NPC_MOVEMENT_DIRECTIONS2, u16::from(steps), direction);
    gb.write_address(W_NPC_MOVEMENT_DIRECTIONS2.wrapping_add(u16::from(steps)), 0xFF);
    let sprite = gb.wram.sprite_index;
    gb.write_symbol("hSpriteIndex", sprite);
    let list = crate::home::pathfinding::read_list(gb, W_NPC_MOVEMENT_DIRECTIONS2);
    move_sprite_(gb, sprite, &list);
}

/// Czy trener (`wTrainerSpriteOffset`, zasięg `wTrainerEngageDistance`) widzi gracza; tak — `BIT_SEEN_BY_TRAINER`,
/// `EngageMapTrainer` i `wTrainerSpriteOffset` = $FF, nie — 0.
///
/// # Źródło asm
/// `engine/overworld/trainer_sight.asm` → `TrainerEngage` (sprite poza ekranem: `IMAGEINDEX` = $FF; linia z graczem
/// w Y $3C albo X $40, `CheckSpriteCanSeePlayer`, `CheckPlayerIsInFrontOfSprite`).
pub fn trainer_engage(gb: &mut Gb) {
    let offset = gb.r8(W_TRAINER_SPRITE_OFFSET);
    let result = if gb.wram.spr1(offset.wrapping_add(sprite1::IMAGE_INDEX)) == 0xFF {
        0
    } else {
        let facing = gb.wram.spr1(offset.wrapping_add(sprite1::FACING_DIRECTION));
        gb.w8(W_TRAINER_FACING_DIRECTION, facing);
        read_trainer_screen_position(gb);
        let (y, x) = (gb.r8(W_TRAINER_SCREEN_Y), gb.r8(W_TRAINER_SCREEN_X));
        let distance = if y == PLAYER_SCREEN_Y {
            Some(calc_difference(x, PLAYER_SCREEN_X).0)
        } else if x == PLAYER_SCREEN_X {
            Some(calc_difference(y, PLAYER_SCREEN_Y).0)
        } else {
            None
        };
        match distance {
            Some(d) if d != 0 && check_sprite_can_see_player(gb, d) => {
                check_player_is_in_front_of_sprite(gb);
                if gb.r8(W_TRAINER_SPRITE_OFFSET) == 0 {
                    0
                } else {
                    gb.wram.misc_flags |= 1 << BIT_SEEN_BY_TRAINER;
                    crate::home::trainers::engage_map_trainer(gb);
                    crate::home::trainers::TRAINER_ENGAGES
                }
            }
            _ => 0,
        }
    };
    gb.w8(W_TRAINER_SPRITE_OFFSET, result);
}

/// Pozycja trenera na ekranie (`SPRITESTATEDATA1_YPIXELS`/`XPIXELS`) do `wTrainerScreenY`/`X`.
///
/// # Źródło asm
/// `engine/overworld/trainer_sight.asm` → `ReadTrainerScreenPosition`.
fn read_trainer_screen_position(gb: &mut Gb) {
    let offset = gb.r8(W_TRAINER_SPRITE_OFFSET);
    let y = gb.wram.spr1(offset.wrapping_add(sprite1::Y_PIXELS));
    let x = gb.wram.spr1(offset.wrapping_add(sprite1::X_PIXELS));
    gb.w8(W_TRAINER_SCREEN_Y, y);
    gb.w8(W_TRAINER_SCREEN_X, x);
}

/// Czy gracz jest w zasięgu (`distance` ≤ `wTrainerEngageDistance`) i na linii, w którą patrzy trener (może być
/// za jego plecami).
///
/// # Źródło asm
/// `engine/overworld/trainer_sight.asm` → `CheckSpriteCanSeePlayer`.
fn check_sprite_can_see_player(gb: &Gb, distance: u8) -> bool {
    if gb.r8(W_TRAINER_ENGAGE_DISTANCE) < distance {
        return false;
    }
    match gb.r8(W_TRAINER_FACING_DIRECTION) {
        SPRITE_FACING_DOWN | SPRITE_FACING_UP => gb.r8(W_TRAINER_SCREEN_X) == PLAYER_SCREEN_X,
        SPRITE_FACING_LEFT | SPRITE_FACING_RIGHT => gb.r8(W_TRAINER_SCREEN_Y) == PLAYER_SCREEN_Y,
        _ => false,
    }
}

/// Czy gracz jest przed trenerem (nie za plecami): `wTrainerSpriteOffset` = $FF albo 0; w Power Plant zawsze $FF.
///
/// # Źródło asm
/// `engine/overworld/trainer_sight.asm` → `CheckPlayerIsInFrontOfSprite` (Y = $FC — najwyższe pole — jako $0C).
fn check_player_is_in_front_of_sprite(gb: &mut Gb) {
    let power_plant = gb.data.map_by_label("PowerPlant").map(|m| m.id);
    let engage = if power_plant == Some(gb.wram.cur_map) {
        true
    } else {
        let offset = gb.r8(W_TRAINER_SPRITE_OFFSET);
        let mut y = gb.wram.spr1(offset.wrapping_add(sprite1::Y_PIXELS));
        if y == 0xFC {
            y = 0x0C;
        }
        gb.w8(W_TRAINER_SCREEN_Y, y);
        let x = gb.wram.spr1(offset.wrapping_add(sprite1::X_PIXELS));
        gb.w8(W_TRAINER_SCREEN_X, x);
        match gb.r8(W_TRAINER_FACING_DIRECTION) {
            SPRITE_FACING_DOWN => y < PLAYER_SCREEN_Y,
            SPRITE_FACING_UP => y >= PLAYER_SCREEN_Y,
            SPRITE_FACING_LEFT => x >= PLAYER_SCREEN_X,
            _ => x < PLAYER_SCREEN_X,
        }
    };
    gb.w8(W_TRAINER_SPRITE_OFFSET, if engage { 0xFF } else { 0 });
}
