//! `engine/overworld/dust_smoke.asm`: kurz spod popchniętego głazu (ETAP R41).

use crate::engine::battle::animations::{
    W_COORD_ADJUSTMENT_AMOUNT, adjust_oam_block_x_pos2, adjust_oam_block_y_pos2,
};
use crate::engine::overworld::cut::{
    W_WHICH_ANIMATION_OFFSETS, write_cut_or_boulder_dust_animation_oam_block,
};
use crate::hw::sprite1;
use crate::mem::{Gb, V_CHARS1};

/// Kurz dwa pola przed graczem: cztery kafelki dymu w `vChars1` od $7C, blok OAM 9, 8 kroków po 3 klatki
/// (rozchodzenie w kierunku pchania, miganie `rOBP1`), potem grafika gracza od nowa.
///
/// # Źródło asm
/// `engine/overworld/dust_smoke.asm` → `AnimateBoulderDust` (`.loop`, `.returnAddress`),
/// `GetMoveBoulderDustFunctionPointer`, `MoveBoulderDustFunctionPointerTable`, `LoadSmokeTileFourTimes`,
/// `LoadSmokeTile`.
pub async fn animate_boulder_dust(gb: &mut Gb) {
    gb.w8(W_WHICH_ANIMATION_OFFSETS, 1);
    let saved = gb.wram.update_sprites_enabled;
    gb.wram.update_sprites_enabled = 0xFF;
    gb.io.obp1 = 0b1110_0100;
    let smoke = gb.data.overworld.smoke_tile;
    for i in 0..4 {
        crate::home::copy2::copy_video_data(gb, V_CHARS1 + 0x7C + i, &[smoke]).await;
    }
    write_cut_or_boulder_dust_animation_oam_block(gb);
    for _ in 0..8 {
        // `MoveBoulderDustFunctionPointerTable`: (przesunięcie, `AdjustOAMBlockXPos`?) dla w dół, w górę, w lewo,
        // w prawo.
        let (amount, horizontal) = match gb.wram.spr1(sprite1::FACING_DIRECTION) >> 2 {
            0 => (0xFF, false),
            1 => (1, false),
            2 => (1, true),
            _ => (0xFF, true),
        };
        gb.w8(W_COORD_ADJUSTMENT_AMOUNT, amount);
        if horizontal {
            adjust_oam_block_x_pos2(gb, 36, 4);
        } else {
            adjust_oam_block_y_pos2(gb, 36, 4);
        }
        gb.io.obp1 ^= 0b0110_0100;
        crate::home::palettes::delay3(gb).await;
    }
    gb.wram.update_sprites_enabled = saved;
    crate::home::overworld_maps::load_player_sprite_graphics(gb).await;
}
