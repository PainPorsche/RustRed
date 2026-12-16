//! `home/vblank.asm`: przerwanie VBlank i `DelayFrame`.

use crate::engine::gfx::sprite_oam::prepare_oam_data;
use crate::engine::play_time::track_play_time;
use crate::exec::yield_frame;
use crate::home::joypad::read_joypad;
use crate::home::random::random;
use crate::home::vcopy::{auto_bg_map_transfer, redraw_row_or_column, vblank_copy_bg_map};
use crate::mem::Gb;
use crate::render::render;

/// Czeka na następne przerwanie VBlank — jedna klatka.
///
/// # Źródło asm
/// `home/vblank.asm` → `DelayFrame` (`ld a, NOT_VBLANKED` / `ldh [hVBlankOccurred], a` / `halt` w pętli).
///
/// # Zgodność ze sprzętem
/// Trwa dokładnie jedną klatkę: ustawia `hVBlankOccurred = 1`, oddaje sterowanie, a po wznowieniu wykonuje
/// [`vblank`] (które zeruje `hVBlankOccurred`) i wraca do kodu gry.
///
/// W testach zgodności (ETAP R25): gdy VBlank tej klatki przyszedł w samym `DelayFrame`, przed `halt` (wyrocznia
/// `# pc K: DelayFrame`) — praca przed wywołaniem skończyła się tuż po przerwaniu — czeka o klatkę dłużej.
///
/// # Uproszczenia
/// Brak w części logicznej; czas pracy procesora w klatce nie jest modelowany (patrz [`crate::mem::DivModel`]) —
/// w grze bez dodatkowej klatki.
pub async fn delay_frame(gb: &mut Gb) {
    if crate::home::update_sprites::oracle(gb).is_some_and(|(label, _, regs)| {
        label == "DelayFrame"
            || (label == "DelayFrame.halt" && regs.is_some_and(|(_, _, offset)| offset == 0))
    }) {
        vblank_interrupt(gb).await;
    }
    gb.hram.vblank_occurred = 1;
    yield_frame().await;
    vblank(gb);
}

/// Przerwanie VBlank w środku długiej procedury (klatka „lag”): kod gry jest wstrzymany na klatkę, VBlank się
/// wykonuje, a potem kod biegnie dalej od tego samego miejsca.
///
/// # Źródło asm
/// Sprzęt: przerwanie VBlank (`IE`/`IF`, wektor $0040) przychodzi co 70 224 cykle niezależnie od kodu. Gdy procedura
/// między dwoma `DelayFrame` trwa dłużej niż klatka, `VBlank` wykonuje się w jej trakcie, a następny `DelayFrame`
/// czeka na kolejny VBlank — iteracja pętli trwa wtedy o klatkę dłużej.
///
/// # Zgodność ze sprzętem
/// Port nie liczy cykli procesora; miejsce przerwania pochodzi z golden trace'ów (np. kopia widoku w pierwszej
/// klatce kroku, [`crate::home::overworld::advance_player_sprite`]).
///
/// # Uproszczenia
/// `hVBlankOccurred` nie jest ustawiany (kod nie czeka w `halt`).
pub async fn vblank_interrupt(gb: &mut Gb) {
    yield_frame().await;
    vblank(gb);
}

/// Obsługa przerwania VBlank — ta część, która zmienia stan gry i obraz.
///
/// # Źródło asm
/// `home/vblank.asm` → `VBlank`: `hSCX/hSCY` → `rSCX/rSCY`, `hWY` → `rWY` (bez `wDisableVBlankWYUpdate`),
/// `AutoBgMapTransfer`, `VBlankCopyBgMap`, `RedrawRowOrColumn`, `VBlankCopy`, `VBlankCopyDouble`
/// (`home/vcopy.asm`), OAM DMA (`hDMARoutine`: `wShadowOAM` → OAM), `PrepareOAMData`, `call Random`, zerowanie
/// `hVBlankOccurred`, `hFrameCounter--` (do zera), `TrackPlayTime`, `ReadJoypad` (gdy `hDisableJoypadPolling == 0`).
/// Host (poza asm): klatka LCD, stan mapy z paletą SGB (#25) i nakładka F1 (#13) — tylko odczyt pamięci gry.
///
/// # Zgodność ze sprzętem
/// Kolejność jak w asm. LCD pokazuje OAM skopiowany przez DMA **przed** `PrepareOAMData`, więc sprite'y są o klatkę
/// za stanem gry — tak jak na GB. Przed `call Random` flaga przeniesienia pochodzi z ostatniej instrukcji
/// `PrepareOAMData`, bo `Random_` używa `adc`.
///
/// # Uproszczenia
/// Pominięte: dźwięk
/// (`FadeOutAudio`, `Audio*_UpdateMusic`). W testach zgodności wynik `Random` pochodzi z golden trace'u
/// ([`crate::mem::RandomScript`], decyzja D11).
pub fn vblank(gb: &mut Gb) {
    gb.frame_full = false;
    gb.update_sprites_calls = 0;
    gb.calc_stat_calls = 0;
    gb.record_trace_row();
    if gb.port.lcd_enabled() {
        // LCD skończył rysować klatkę ze stanu sprzed tego VBlank.
        gb.port.present(render(gb));
        // Nakładka F1 (#13) policzona na końcu poprzedniego VBlank — dla tej samej klatki (narzędzie hosta).
        gb.port.present_debug();
        let in_game = gb.wram.status_flags6 & (1 << crate::hw::BIT_GAME_TIMER_COUNTING) != 0;
        gb.port.set_map_status(crate::port::MapStatus {
            map: gb.wram.cur_map,
            x: gb.wram.x_coord,
            y: gb.wram.y_coord,
            last_map: gb.wram.last_map,
            in_game,
            // #25 BEST: paleta SGB mapy (tylko odczyt; gra działa jak DMG; host używa jej tylko na mapie).
            sgb: crate::engine::gfx::palettes::sgb_colors(gb),
        });
        gb.port
            .set_progress(&gb.wram.event_flags, gb.wram.town_visited_flag);
    }
    gb.io.scx = gb.hram.scx;
    gb.io.scy = gb.hram.scy;
    gb.io.scx_line0 = gb.io.scx;
    gb.io.raster_scx.clear();
    if gb.wram.disable_vblank_wy_update == 0 {
        gb.io.wy = gb.hram.wy;
    }
    auto_bg_map_transfer(gb);
    vblank_copy_bg_map(gb);
    redraw_row_or_column(gb);
    for (tile, graphics) in std::mem::take(&mut gb.vram.pending_copy) {
        if let Some(slot) = gb.vram.tiles.get_mut(usize::from(tile)) {
            *slot = graphics;
        }
    }
    crate::home::vcopy::update_moving_bg_tiles(gb);
    gb.vram.oam = gb.wram.shadow_oam;
    let carry = prepare_oam_data(gb);
    random(gb, carry);
    if gb.hram.vblank_occurred != 0 {
        gb.hram.vblank_occurred = 0;
    }
    if gb.hram.frame_counter != 0 {
        gb.hram.frame_counter -= 1;
    }
    crate::home::audio::music_do_low_health_alarm(gb);
    crate::audio::engine_2::audio2_update_music(gb);
    track_play_time(gb);
    if gb.hram.disable_joypad_polling == 0 {
        read_joypad(gb);
    }
    if gb.port.lcd_enabled() && gb.port.debug_enabled() {
        // Po `hSCX` → `rSCX`: stan, z którego LCD narysuje następną klatkę (tylko odczyt pamięci gry).
        gb.port.set_debug_pending(crate::tools::debug_overlay(gb));
    }
    gb.frame = gb.frame.wrapping_add(1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec::{Step, Task};
    use crate::hw::PAD_A;
    use crate::mem::tests::test_gb;

    #[test]
    fn delay_frame_trwa_jedna_klatke_i_czyta_joypad() {
        let mut gb = test_gb();
        let port = gb.port.clone();
        gb.hram.frame_counter = 2;
        let mut task = Task::new(async move {
            delay_frame(&mut gb).await;
            assert_eq!(gb.hram.vblank_occurred, 0);
            assert_eq!(gb.hram.frame_counter, 1);
            assert_eq!(gb.hram.joy_input, PAD_A);
            assert_eq!(gb.frame, 1);
            Ok(())
        });
        assert_eq!(task.step(), Step::Running);
        port.press(PAD_A);
        assert_eq!(task.step(), Step::Finished(Ok(())));
    }

    #[test]
    fn wylaczone_odpytywanie_nie_czyta_joypada() {
        let mut gb = test_gb();
        gb.hram.disable_joypad_polling = 1;
        gb.port.press(PAD_A);
        vblank(&mut gb);
        assert_eq!(gb.hram.joy_input, 0);
    }
}
