//! `engine/overworld/push_boulder.asm`: STRENGTH — pchanie głazu przed graczem i kurz po przesunięciu (ETAP R41).

use crate::engine::overworld::player_state::{
    W_BOULDER_SPRITE_INDEX, W_TILE_IN_FRONT_OF_BOULDER_AND_BOULDER_COLLISION_RESULT,
    check_for_collision_when_pushing_boulder,
};
use crate::home::audio::{Sfx, play_sound};
use crate::hw::{
    BIT_FACE_PLAYER, BIT_SCRIPTED_NPC_MOVEMENT, NPC_MOVEMENT_DOWN, NPC_MOVEMENT_LEFT, NPC_MOVEMENT_RIGHT,
    NPC_MOVEMENT_UP, PAD_CTRL_PAD, PAD_DOWN, PAD_LEFT, PAD_RIGHT, PAD_UP, SPRITE_FACING_LEFT,
    SPRITE_FACING_RIGHT, SPRITE_FACING_UP, sprite1,
};
use crate::mem::Gb;

/// `wStatusFlags1`, bit `BIT_STRENGTH_ACTIVE`.
pub const BIT_STRENGTH_ACTIVE: u8 = 0;
/// `wMiscFlags`, bit `BIT_BOULDER_DUST`.
pub const BIT_BOULDER_DUST: u8 = 1;
/// `wMiscFlags`, bit `BIT_TRIED_PUSH_BOULDER`.
const BIT_TRIED_PUSH_BOULDER: u8 = 6;
/// `wMiscFlags`, bit `BIT_PUSHED_BOULDER`.
pub const BIT_PUSHED_BOULDER: u8 = 7;
/// `BOULDER_MOVEMENT_BYTE_2`.
const BOULDER_MOVEMENT_BYTE_2: u8 = 0x10;

/// Bajt ruchu 2 sprite'a `index` (`wMapSpriteData`, numer od 1) — adres.
///
/// # Źródło asm
/// `home/map_objects.asm` → `GetSpriteMovementByte2Pointer`.
fn sprite_movement_byte2_address(index: u8) -> u16 {
    0xD4E4_u16.wrapping_add(u16::from(index.wrapping_sub(1)).wrapping_mul(2))
}

/// Przy aktywnej STRENGTH: głaz przed graczem rusza o pole w kierunku patrzenia (`MoveSprite`, `SFX_PUSH_BOULDER`,
/// `BIT_BOULDER_DUST`) — dopiero przy drugiej próbie, z przytrzymanym kierunkiem i bez kolizji za głazem.
///
/// # Źródło asm
/// `engine/overworld/push_boulder.asm` → `TryPushingBoulder` (`.pushBoulderUp`, `.pushBoulderLeft`,
/// `.pushBoulderRight`, `.done`, `Push*MovementData`), `ResetBoulderPushFlags`.
///
/// # Zgodność ze sprzętem
/// `IsSpriteInFrontOfPlayer` zapisuje też `wPlayerDirection` i ustawia głazowi `BIT_FACE_PLAYER`, który zaraz jest
/// kasowany — jak w oryginale. Numer sprite'a w `hSpriteIndex` (= `hTextID`).
pub fn try_pushing_boulder(gb: &mut Gb) {
    if gb.wram.status_flags1 & (1 << BIT_STRENGTH_ACTIVE) == 0
        || gb.wram.misc_flags & (1 << BIT_BOULDER_DUST) != 0
    {
        return;
    }
    gb.hram.text_id = 0;
    crate::home::overworld::is_sprite_in_front_of_player(gb, 0x10);
    let index = gb.hram.text_id;
    gb.w8(W_BOULDER_SPRITE_INDEX, index);
    if index == 0 {
        reset_boulder_push_flags(gb);
        return;
    }
    let status = index.rotate_left(4) | sprite1::MOVEMENT_STATUS;
    let value = gb.wram.spr1(status) & !(1 << BIT_FACE_PLAYER);
    gb.wram.set_spr1(status, value);
    if gb.r8(sprite_movement_byte2_address(index)) != BOULDER_MOVEMENT_BYTE_2 {
        reset_boulder_push_flags(gb);
        return;
    }
    let tried = gb.wram.misc_flags & (1 << BIT_TRIED_PUSH_BOULDER) != 0;
    gb.wram.misc_flags |= 1 << BIT_TRIED_PUSH_BOULDER;
    if !tried || gb.hram.joy_held & PAD_CTRL_PAD == 0 {
        return;
    }
    check_for_collision_when_pushing_boulder(gb);
    if gb.r8(W_TILE_IN_FRONT_OF_BOULDER_AND_BOULDER_COLLISION_RESULT) != 0 {
        reset_boulder_push_flags(gb);
        return;
    }
    let held = gb.hram.joy_held;
    let (button, step) = match gb.wram.spr1(sprite1::FACING_DIRECTION) {
        SPRITE_FACING_UP => (PAD_UP, NPC_MOVEMENT_UP),
        SPRITE_FACING_LEFT => (PAD_LEFT, NPC_MOVEMENT_LEFT),
        SPRITE_FACING_RIGHT => (PAD_RIGHT, NPC_MOVEMENT_RIGHT),
        _ => (PAD_DOWN, NPC_MOVEMENT_DOWN),
    };
    if held & button == 0 {
        return;
    }
    crate::home::pathfinding::move_sprite(gb, index, &[step]);
    play_sound(gb, Sfx::PushBoulder);
    gb.wram.misc_flags |= 1 << BIT_BOULDER_DUST;
}

/// Po przesunięciu głazu (gdy skończył się ruch skryptowy): kurz, wyzerowane przyciski, `BIT_PUSHED_BOULDER`
/// (sprawdza go skrypt mapy — dziury Seafoam), głaz znów `BOULDER_MOVEMENT_BYTE_2`, `SFX_CUT`.
///
/// # Źródło asm
/// `engine/overworld/push_boulder.asm` → `DoBoulderDustAnimation` (`AnimateBoulderDust`, `DiscardButtonPresses`,
/// `ResetBoulderPushFlags`).
pub async fn do_boulder_dust_animation(gb: &mut Gb) {
    if gb.wram.status_flags5 & (1 << BIT_SCRIPTED_NPC_MOVEMENT) != 0 {
        return;
    }
    crate::engine::overworld::dust_smoke::animate_boulder_dust(gb).await;
    gb.hram.joy_held = 0;
    gb.hram.joy_pressed = 0;
    gb.hram.joy_released = 0;
    gb.wram.joy_ignore = 0;
    reset_boulder_push_flags(gb);
    gb.wram.misc_flags |= 1 << BIT_PUSHED_BOULDER;
    let index = gb.r8(W_BOULDER_SPRITE_INDEX);
    gb.hram.text_id = index;
    gb.w8(sprite_movement_byte2_address(index), BOULDER_MOVEMENT_BYTE_2);
    play_sound(gb, Sfx::Cut);
}

/// `ResetBoulderPushFlags`: kasuje `BIT_BOULDER_DUST` i `BIT_TRIED_PUSH_BOULDER`.
fn reset_boulder_push_flags(gb: &mut Gb) {
    gb.wram.misc_flags &= !((1 << BIT_BOULDER_DUST) | (1 << BIT_TRIED_PUSH_BOULDER));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adres_bajtu_ruchu_2() {
        assert_eq!(sprite_movement_byte2_address(1), 0xD4E4);
        assert_eq!(sprite_movement_byte2_address(3), 0xD4E8);
    }
}
