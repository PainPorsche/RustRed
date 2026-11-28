//! `home/reset_player_sprite.asm`: `ResetPlayerSpriteData` (ETAP R7b).

use crate::hw::{sprite1, sprite2};
use crate::mem::Gb;

/// Zeruje dane sprite'a gracza i ustawia obraz 1 na środku ekranu (Y = $3C, X = $40).
///
/// # Źródło asm
/// `home/reset_player_sprite.asm` → `ResetPlayerSpriteData` (`ResetPlayerSpriteData_ClearSpriteData` dla
/// `wSpriteStateData1` i `wSpriteStateData2` — po 16 bajtów, `wSpritePlayerStateData1PictureID = 1`,
/// `wSpritePlayerStateData2ImageBaseOffset = 1`, `wSpritePlayerStateData1YPixels = $3C`, `…XPixels = $40`).
///
/// # Uproszczenia
/// Brak.
pub fn reset_player_sprite_data(gb: &mut Gb) {
    for offset in 0..16 {
        gb.wram.set_spr1(offset, 0);
        gb.wram.set_spr2(offset, 0);
    }
    gb.wram.set_spr1(sprite1::PICTURE_ID, 1);
    gb.wram.set_spr2(sprite2::IMAGE_BASE_OFFSET, 1);
    gb.wram.set_spr1(sprite1::Y_PIXELS, 0x3C);
    gb.wram.set_spr1(sprite1::X_PIXELS, 0x40);
}
