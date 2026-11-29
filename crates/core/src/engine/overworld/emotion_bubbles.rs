//! `engine/overworld/emotion_bubbles.asm`: dymek nad sprite'em („!”, „?”, uśmiech) — ETAP R8a.

use crate::home::copy2::copy_video_data;
use crate::home::delay::delay_frames;
use crate::home::oam::write_oam_block;
use crate::home::update_sprites::update_sprites;
use crate::home::vblank::delay_frame;
use crate::hw::{BIT_LEDGE_OR_FISHING, sprite1};
use crate::mem::{Gb, V_CHARS1};

/// Dymek `wWhichEmotionBubble` nad sprite'em `wEmotionBubbleSpriteIndex` przez 60 klatek.
///
/// # Źródło asm
/// `engine/overworld/emotion_bubbles.asm` → `EmotionBubble` (`CopyVideoData` 4 kafelki do `vChars1` $78,
/// `wUpdateSpritesEnabled = $FF` na czas dymku, przesunięcie `wShadowOAM` o 16 bajtów w przód — $90 bajtów od
/// końca, przy cieniu skoku od wpisu 35 — `WriteOAMBlock` wpis 0 nad sprite'em (Y, X + 8), `DelayFrames(60)`,
/// przywrócenie `wUpdateSpritesEnabled`, `DelayFrame`, `UpdateSprites`).
///
/// # Uproszczenia
/// Brak.
pub async fn emotion_bubble(gb: &mut Gb) {
    let which = usize::from(gb.wram.which_emotion_bubble);
    let tiles: Vec<_> = gb
        .data
        .overworld
        .emotion_bubbles
        .iter()
        .skip(which * 4)
        .take(4)
        .copied()
        .collect();
    copy_video_data(gb, V_CHARS1 + 0x78, &tiles).await;
    let saved = gb.wram.update_sprites_enabled;
    gb.wram.update_sprites_enabled = 0xFF;
    // Kopia od końca: $90 bajtów kończących się na atrybutach wpisu 35 (albo 31) → 16 bajtów dalej.
    let last: usize = if gb.wram.movement_flags & (1 << BIT_LEDGE_OR_FISHING) == 0 {
        35 * 4 + 3
    } else {
        31 * 4 + 3
    };
    for i in 0..0x90_usize {
        let Some(src) = last.checked_sub(i) else { break };
        let value = gb.wram.shadow_oam.get(src).copied().unwrap_or(0);
        if let Some(dst) = gb.wram.shadow_oam.get_mut(src + 16) {
            *dst = value;
        }
    }
    let offset = gb.wram.emotion_bubble_sprite_index.rotate_left(4);
    let y = gb.wram.spr1(offset.wrapping_add(sprite1::Y_PIXELS));
    let x = gb
        .wram
        .spr1(offset.wrapping_add(sprite1::X_PIXELS))
        .wrapping_add(8);
    let block = gb.data.overworld.emotion_bubble_oam.clone();
    write_oam_block(gb, 0, y, x, &block);
    delay_frames(gb, 60).await;
    gb.wram.update_sprites_enabled = saved;
    delay_frame(gb).await;
    update_sprites(gb);
}
