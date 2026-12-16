//! `scripts/PewterPokecenter.asm`: śpiewający JIGGLYPUFF (ETAP R37).

use crate::exec::GameResult;
use crate::home::audio::wait_for_sound_to_finish;
use crate::home::delay::delay_frames;
use crate::hw::{SPRITE_FACING_DOWN, SPRITE_FACING_LEFT, SPRITE_FACING_RIGHT, SPRITE_FACING_UP, sprite1};
use crate::mem::Gb;
use crate::ram::W_JIGGLYPUFF_FACING_DIRECTIONS;

/// `wSprite03StateData1ImageIndex`.
const JIGGLYPUFF_IMAGE_INDEX: u8 = 0x30 | sprite1::IMAGE_INDEX;
/// Klatki `Music_JigglypuffSong` — suma nut kanału 1 (tempo 144) i klatka na start.
const MUSIC_JIGGLYPUFF_SONG_FRAMES: u64 = 397;

/// JIGGLYPUFF śpiewa i obraca się co 24 klatki, dopóki gra piosenka.
///
/// # Źródło asm
/// `scripts/PewterPokecenter.asm` → `PewterPokecenterJigglypuffText` (`.findMatchingFacingDirectionLoop`,
/// `.spinMovementLoop`, `.FacingDirections`).
///
/// # Uproszczenia
/// Muzyka nie gra: koniec piosenki z sumy nut (17 obrotów po 24 klatki).
///
/// # Errors
/// Soft reset w tekście.
pub async fn jigglypuff_text(gb: &mut Gb) -> GameResult {
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 1;
    crate::engine::text_asm::print_far(gb, "_PewterPokecenterJigglypuffText").await?;
    delay_frames(gb, 32).await;
    let mut directions = [
        SPRITE_FACING_DOWN,
        SPRITE_FACING_LEFT,
        SPRITE_FACING_UP,
        SPRITE_FACING_RIGHT,
    ]
    .map(|facing| 0x30 | facing);
    gb.copy_bytes_to(W_JIGGLYPUFF_FACING_DIRECTIONS, &directions);
    let image = gb.wram.spr1(JIGGLYPUFF_IMAGE_INDEX);
    let at = directions.iter().position(|d| *d == image).unwrap_or(0);
    let end = gb.frame.saturating_add(MUSIC_JIGGLYPUFF_SONG_FRAMES);
    loop {
        let facing = directions.get(at).copied().unwrap_or(0x30);
        gb.wram.set_spr1(JIGGLYPUFF_IMAGE_INDEX, facing);
        directions.rotate_left(1);
        gb.w8(W_JIGGLYPUFF_FACING_DIRECTIONS - 1, directions[3]);
        gb.copy_bytes_to(W_JIGGLYPUFF_FACING_DIRECTIONS, &directions);
        delay_frames(gb, 24).await;
        if gb.frame >= end {
            break;
        }
    }
    delay_frames(gb, 48).await;
    wait_for_sound_to_finish(gb).await; // PlayDefaultMusic
    Ok(())
}
