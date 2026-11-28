//! `engine/overworld/turn_sprite.asm`: NPC, z którym gracz rozmawia (ETAP R6).

use crate::hw::{sprite1, sprite2};
use crate::mem::Gb;

/// Zatrzymuje sprite `hCurrentSpriteOffset` na czas rozmowy: najdłuższe opóźnienie, klatka 0, kierunek w obrazie.
///
/// # Źródło asm
/// `engine/overworld/turn_sprite.asm` → `UpdateSpriteFacingOffsetAndDelayMovement`.
///
/// # Zgodność ze sprzętem
/// Działa na `hCurrentSpriteOffset` z ostatniej pętli `_UpdateSprites` (zwykle slot 15), a nie na NPC z rozmowy —
/// tak jak w oryginale; NPC obraca się przez `MakeNPCFacePlayer` w `UpdateSprites` z `DisplayTextIDInit`.
///
/// # Uproszczenia
/// Brak.
pub fn update_sprite_facing_offset_and_delay_movement(gb: &mut Gb) {
    let offset = gb.hram.current_sprite_offset;
    gb.wram
        .set_spr2(offset.wrapping_add(sprite2::MOVEMENT_DELAY), 0x7F);
    let facing = gb.wram.spr1(offset.wrapping_add(sprite1::FACING_DIRECTION));
    gb.wram
        .set_spr1(offset.wrapping_add(sprite1::ANIM_FRAME_COUNTER), 0);
    gb.wram
        .set_spr1(offset.wrapping_add(sprite1::INTRA_ANIM_FRAME_COUNTER), 0);
    let image = gb.wram.spr1(offset.wrapping_add(sprite1::IMAGE_INDEX)) | facing;
    gb.wram.set_spr1(offset.wrapping_add(sprite1::IMAGE_INDEX), image);
    gb.wram.set_spr1(offset.wrapping_add(sprite1::MOVEMENT_STATUS), 2);
}
