//! `engine/overworld/movement.asm`: `UpdatePlayerSprite`.

use crate::engine::overworld::sprite_collisions::detect_collision_between_sprites;
use crate::hw::{
    BIT_FONT_LOADED, BIT_SPINNING, OAM_PRIO, PLAYER_DIR_DOWN, PLAYER_DIR_LEFT, PLAYER_DIR_RIGHT,
    PLAYER_DIR_UP, SPRITE_FACING_DOWN, SPRITE_FACING_LEFT, SPRITE_FACING_RIGHT, SPRITE_FACING_UP, sprite1,
    sprite2,
};
use crate::mem::Gb;

/// Pierwszy kafelek, który nie należy do mapy (`MAP_TILESET_SIZE` w `movement.asm`).
const MAP_TILESET_SIZE: u8 = 0x60;

/// Kierunek, klatka animacji, obraz i priorytet trawy sprite'a gracza.
///
/// # Źródło asm
/// `engine/overworld/movement.asm` → `UpdatePlayerSprite` (`.checkIfTextBoxInFrontOfSprite`, `.disableSprite`,
/// `.lowerLeftTileIsMapTile`, `.moving`, `.notMoving`, `.calcImageIndex`, `.skipSpriteAnim`).
///
/// # Zgodność ze sprzętem
/// - Licznik `SPRITESTATEDATA2_WALKANIMATIONCOUNTER` ≠ 0 albo kafelek pod graczem ≥ $60 (okno tekstu) chowa
///   sprite (`IMAGEINDEX = $FF`).
/// - Klatka animacji co 4 wywołania (`INTRAANIMFRAMECOUNTER` 0–3, `ANIMFRAMECOUNTER` 0–3), także przy chodzeniu
///   w miejscu (kierunek ustawiony, kolizja).
/// - Trawa: `SPRITESTATEDATA2_GRASSPRIORITY = OAM_PRIO`, gdy kafelek pod graczem (`hTilePlayerStandingOn`) to
///   `wGrassTile`. W gałęzi `.moving` `hTilePlayerStandingOn` pochodzi z tego wywołania — w trakcie kroku zmienia
///   się, gdy pod lewym dolnym rogiem sprite'a (8, 9) pojawi się trawa (już w 3. klatce kroku; zgodne z trace'em).
///
/// # Uproszczenia
/// Brak.
pub fn update_player_sprite(gb: &mut Gb) {
    let w = &mut gb.wram;
    let counter = w.spr2(sprite2::WALK_ANIMATION_COUNTER);
    if counter != 0 {
        if counter != 0xFF {
            w.set_spr2(sprite2::WALK_ANIMATION_COUNTER, counter - 1);
        }
        w.set_spr1(sprite1::IMAGE_INDEX, 0xFF);
        return;
    }
    let standing = w.tile(8, 9).unwrap_or(0);
    gb.hram.tile_player_standing_on = standing;
    if standing >= MAP_TILESET_SIZE {
        gb.wram.set_spr1(sprite1::IMAGE_INDEX, 0xFF);
        return;
    }
    detect_collision_between_sprites(gb);
    let w = &mut gb.wram;
    let mut animate = true;
    if w.walk_counter == 0 {
        let dir = w.player_moving_direction;
        let facing = if dir & PLAYER_DIR_DOWN != 0 {
            Some(SPRITE_FACING_DOWN)
        } else if dir & PLAYER_DIR_UP != 0 {
            Some(SPRITE_FACING_UP)
        } else if dir & PLAYER_DIR_LEFT != 0 {
            Some(SPRITE_FACING_LEFT)
        } else if dir & PLAYER_DIR_RIGHT != 0 {
            Some(SPRITE_FACING_RIGHT)
        } else {
            None
        };
        match facing {
            Some(facing) => {
                w.set_spr1(sprite1::FACING_DIRECTION, facing);
                if w.font_loaded & (1 << BIT_FONT_LOADED) != 0 {
                    animate = false; // .notMoving
                }
            }
            None => animate = false, // .notMoving
        }
        if !animate {
            w.set_spr1(sprite1::INTRA_ANIM_FRAME_COUNTER, 0);
            w.set_spr1(sprite1::ANIM_FRAME_COUNTER, 0);
        }
    }
    let mut skip_image = false;
    if animate {
        // .moving
        if w.movement_flags & (1 << BIT_SPINNING) != 0 {
            skip_image = true;
        } else {
            let offset = gb.hram.current_sprite_offset;
            let intra = w
                .spr1(offset.wrapping_add(sprite1::INTRA_ANIM_FRAME_COUNTER))
                .wrapping_add(1);
            w.set_spr1(offset.wrapping_add(sprite1::INTRA_ANIM_FRAME_COUNTER), intra);
            if intra == 4 {
                w.set_spr1(offset.wrapping_add(sprite1::INTRA_ANIM_FRAME_COUNTER), 0);
                let frame = w
                    .spr1(offset.wrapping_add(sprite1::ANIM_FRAME_COUNTER))
                    .wrapping_add(1)
                    & 3;
                w.set_spr1(offset.wrapping_add(sprite1::ANIM_FRAME_COUNTER), frame);
            }
        }
    }
    if !skip_image {
        // .calcImageIndex
        let image = w
            .spr1(sprite1::ANIM_FRAME_COUNTER)
            .wrapping_add(w.spr1(sprite1::FACING_DIRECTION));
        w.set_spr1(sprite1::IMAGE_INDEX, image);
    }
    // .skipSpriteAnim
    let grass = if gb.hram.tile_player_standing_on == gb.wram.grass_tile {
        OAM_PRIO
    } else {
        0
    };
    gb.wram.set_spr2(sprite2::GRASS_PRIORITY, grass);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::tests::test_gb;

    fn player() -> Gb {
        let mut gb = test_gb();
        gb.wram.set_spr1(sprite1::PICTURE_ID, 1);
        gb.wram.set_spr2(sprite2::IMAGE_BASE_OFFSET, 1);
        gb.wram.grass_tile = 0x52;
        gb
    }

    #[test]
    fn stojacy_gracz_ma_zerowe_liczniki() {
        let mut gb = player();
        gb.wram.set_spr1(sprite1::FACING_DIRECTION, SPRITE_FACING_LEFT);
        gb.wram.set_spr1(sprite1::ANIM_FRAME_COUNTER, 2);
        update_player_sprite(&mut gb);
        assert_eq!(gb.wram.spr1(sprite1::ANIM_FRAME_COUNTER), 0);
        assert_eq!(gb.wram.spr1(sprite1::IMAGE_INDEX), SPRITE_FACING_LEFT);
    }

    #[test]
    fn klatka_animacji_co_4_wywolania_i_trawa() {
        let mut gb = player();
        gb.wram.player_moving_direction = PLAYER_DIR_UP;
        gb.wram.set_tile(8, 9, 0x52);
        for _ in 0..4 {
            update_player_sprite(&mut gb);
        }
        assert_eq!(gb.wram.spr1(sprite1::FACING_DIRECTION), SPRITE_FACING_UP);
        assert_eq!(gb.wram.spr1(sprite1::ANIM_FRAME_COUNTER), 1);
        assert_eq!(gb.wram.spr1(sprite1::IMAGE_INDEX), SPRITE_FACING_UP + 1);
        assert_eq!(gb.wram.spr2(sprite2::GRASS_PRIORITY), OAM_PRIO);
    }

    #[test]
    fn okno_tekstu_chowa_sprite() {
        let mut gb = player();
        gb.wram.set_tile(8, 9, 0x79);
        update_player_sprite(&mut gb);
        assert_eq!(gb.wram.spr1(sprite1::IMAGE_INDEX), 0xFF);
    }
}
