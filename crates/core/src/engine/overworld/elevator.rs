//! `engine/overworld/elevator.asm`: drżenie windy po wyborze piętra (ETAP R43).

use crate::home::audio::{Sfx, play_default_music, play_sound, wait_for_sound_to_finish};
use crate::home::delay::delay_frames;
use crate::home::palettes::delay3;
use crate::mem::Gb;

/// Dwa przerysowania wiersza (bez widocznego skutku), 100 × 2 klatki przesuwania tła o piksel w górę i w dół,
/// dzwonek `SFX_SAFARI_ZONE_PA` do końca, `UpdateSprites`, muzyka mapy.
///
/// # Źródło asm
/// `engine/overworld/elevator.asm` → `ShakeElevator` (`.shakeLoop`, `.musicLoop`), `ShakeElevatorRedrawRow`.
///
/// # Zgodność ze sprzętem
/// `ShakeElevatorRedrawRow` kopiuje wiersze 0–1 `wTileMap` do `vBGMap0` wiersz nad widokiem i 18 wierszy niżej —
/// jak w asm, choć nic z tego nie widać.
///
/// # Uproszczenia
/// Dźwięk nie gra: `SFX_COLLISION` (`PlayMusic`) bez czasu, dzwonek — czas z tabeli [`Sfx::frames`].
pub async fn shake_elevator(gb: &mut Gb) {
    shake_elevator_redraw_row(gb, 0u16.wrapping_sub(0x20)).await;
    shake_elevator_redraw_row(gb, 18 * 0x20).await;
    delay3(gb).await;
    gb.sound_end = gb.frame; // SFX_STOP_ALL_MUSIC
    let d = gb.hram.scy;
    let mut e: u8 = 1;
    for _ in 0..100 {
        e ^= 0xFE;
        gb.hram.scy = d.wrapping_add(e);
        delay_frames(gb, 2).await;
    }
    gb.hram.scy = d;
    gb.sound_end = gb.frame; // SFX_STOP_ALL_MUSIC
    play_sound(gb, Sfx::SafariZonePa);
    wait_for_sound_to_finish(gb).await;
    crate::home::update_sprites::update_sprites(gb);
    play_default_music(gb).await;
}

/// Przesuwa na chwilę `wMapViewVRAMPointer` o `de`, zleca przerysowanie górnego wiersza widoku i czeka 3 klatki.
///
/// # Źródło asm
/// `engine/overworld/elevator.asm` → `ShakeElevatorRedrawRow` (`and $3`, `or HIGH(vBGMap0)`,
/// `ScheduleNorthRowRedraw`, `Delay3`).
async fn shake_elevator_redraw_row(gb: &mut Gb, de: u16) {
    let saved = gb.wram.map_view_vram_pointer;
    let [low, high] = saved.wrapping_add(de).to_le_bytes();
    gb.wram.map_view_vram_pointer = u16::from_le_bytes([low, (high & 0x03) | 0x98]);
    crate::home::overworld::schedule_north_row_redraw(gb);
    gb.wram.map_view_vram_pointer = saved;
    delay3(gb).await;
}
