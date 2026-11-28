//! `engine/play_time.asm`: licznik czasu gry i `CountDownIgnoreInputBitReset`.

use crate::hw::{BIT_DISABLE_JOYPAD, BIT_GAME_TIMER_COUNTING, BIT_UNKNOWN_5_1, BIT_UNKNOWN_5_2};
use crate::mem::Gb;

/// Liczy czas gry (klatki → sekundy → minuty → godziny), wołane z VBlank.
///
/// # Źródło asm
/// `engine/play_time.asm` → `TrackPlayTime`.
///
/// # Zgodność ze sprzętem
/// Najpierw `CountDownIgnoreInputBitReset`; potem, gdy ustawiony `BIT_GAME_TIMER_COUNTING` i licznik nie jest
/// zatrzymany (`wPlayTimeMaxed == 0`): klatki do 60, sekundy do 60, minuty do 60, godziny do 255 — przy 255
/// `wPlayTimeMaxed = $FF` (godziny zostają na 255).
///
/// # Uproszczenia
/// Brak.
pub fn track_play_time(gb: &mut Gb) {
    count_down_ignore_input_bit_reset(gb);
    let w = &mut gb.wram;
    if w.status_flags6 & (1 << BIT_GAME_TIMER_COUNTING) == 0 || w.play_time_maxed != 0 {
        return;
    }
    w.play_time_frames = w.play_time_frames.wrapping_add(1);
    if w.play_time_frames != 60 {
        return;
    }
    w.play_time_frames = 0;
    w.play_time_seconds = w.play_time_seconds.wrapping_add(1);
    if w.play_time_seconds != 60 {
        return;
    }
    w.play_time_seconds = 0;
    w.play_time_minutes = w.play_time_minutes.wrapping_add(1);
    if w.play_time_minutes != 60 {
        return;
    }
    w.play_time_minutes = 0;
    w.play_time_hours = w.play_time_hours.wrapping_add(1);
    if w.play_time_hours == 0xFF {
        w.play_time_maxed = 0xFF;
    }
}

/// Odlicza `wIgnoreInputCounter` i po dojściu do zera włącza z powrotem joypad.
///
/// # Źródło asm
/// `engine/play_time.asm` → `CountDownIgnoreInputBitReset`.
///
/// # Zgodność ze sprzętem
/// Licznik 0 zmienia się na $FF (więc 0 „odlicza” 256 klatek), inaczej `dec`. Gdy wynik to 0: czyści
/// `BIT_UNKNOWN_5_1`, `BIT_UNKNOWN_5_2`, `BIT_DISABLE_JOYPAD` w `wStatusFlags5`, a jeśli joypad był wyłączony —
/// zeruje `hJoyPressed` i `hJoyHeld`. PyRed czyścił tylko `BIT_DISABLE_JOYPAD` (poprawione).
///
/// # Uproszczenia
/// Brak.
pub fn count_down_ignore_input_bit_reset(gb: &mut Gb) {
    let counter = gb.wram.ignore_input_counter;
    let counter = if counter == 0 { 0xFF } else { counter - 1 };
    gb.wram.ignore_input_counter = counter;
    if counter != 0 {
        return;
    }
    let flags = gb.wram.status_flags5;
    let was_disabled = flags & (1 << BIT_DISABLE_JOYPAD) != 0;
    gb.wram.status_flags5 = flags & !(1 << BIT_UNKNOWN_5_1 | 1 << BIT_UNKNOWN_5_2 | 1 << BIT_DISABLE_JOYPAD);
    if was_disabled {
        gb.hram.joy_pressed = 0;
        gb.hram.joy_held = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::tests::test_gb;

    #[test]
    fn czas_gry_przechodzi_przez_minute() {
        let mut gb = test_gb();
        gb.wram.status_flags6 = 1 << BIT_GAME_TIMER_COUNTING;
        for _ in 0..60 * 60 {
            track_play_time(&mut gb);
        }
        assert_eq!(
            (
                gb.wram.play_time_minutes,
                gb.wram.play_time_seconds,
                gb.wram.play_time_frames
            ),
            (1, 0, 0)
        );
    }

    #[test]
    fn czas_gry_zatrzymuje_sie_na_255_godzinach() {
        let mut gb = test_gb();
        gb.wram.status_flags6 = 1 << BIT_GAME_TIMER_COUNTING;
        gb.wram.play_time_hours = 254;
        gb.wram.play_time_minutes = 59;
        gb.wram.play_time_seconds = 59;
        gb.wram.play_time_frames = 59;
        track_play_time(&mut gb);
        assert_eq!((gb.wram.play_time_hours, gb.wram.play_time_maxed), (255, 0xFF));
        track_play_time(&mut gb);
        assert_eq!(gb.wram.play_time_frames, 0);
    }

    #[test]
    fn bez_bitu_licznika_czas_stoi() {
        let mut gb = test_gb();
        track_play_time(&mut gb);
        assert_eq!(gb.wram.play_time_frames, 0);
    }

    #[test]
    fn ignorowanie_wejscia_przez_30_klatek() {
        let mut gb = test_gb();
        gb.wram.ignore_input_counter = 30;
        gb.wram.status_flags5 = 1 << BIT_DISABLE_JOYPAD | 1 << BIT_UNKNOWN_5_1 | 1 << 7;
        gb.hram.joy_held = 0xFF;
        for _ in 0..29 {
            count_down_ignore_input_bit_reset(&mut gb);
        }
        assert_ne!(gb.wram.status_flags5 & (1 << BIT_DISABLE_JOYPAD), 0);
        count_down_ignore_input_bit_reset(&mut gb);
        assert_eq!(gb.wram.status_flags5, 1 << 7);
        assert_eq!(gb.hram.joy_held, 0);
        // Licznik 0 → $FF przy następnym wywołaniu.
        count_down_ignore_input_bit_reset(&mut gb);
        assert_eq!(gb.wram.ignore_input_counter, 0xFF);
    }
}
