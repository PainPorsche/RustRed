//! `home/init.asm`: `SoftReset`, `Init`, `ClearVram`, `StopAllSounds` — włączenie konsoli (ETAP R7a).

use crate::engine::gfx::palettes::load_sgb;
use crate::engine::movie::intro::play_intro;
use crate::engine::movie::title::{prepare_title_screen_names, title_screen_and_main_menu};
use crate::exec::GameResult;
use crate::home::clear_sprites::clear_sprites;
use crate::home::delay::delay_frames;
use crate::home::lcd::disable_lcd;
use crate::home::palettes::{gb_pal_normal, gb_pal_white_out};
use crate::hw::{LCDC_DEFAULT, LCDC_ON, ch};
use crate::mem::{Gb, Hram, Io, Vram, Wram};

/// `hSoftReset` po `Init`: tyle klatek trzeba trzymać A+B+START+SELECT.
const SOFT_RESET_FRAMES: u8 = 16;
/// `CONNECTION_NOT_ESTABLISHED` (`constants/serial_constants.asm`).
const CONNECTION_NOT_ESTABLISHED: u8 = 0xFF;
/// Y okna poza ekranem (`ld a, 144` w `Init`).
const WINDOW_OFF_SCREEN: u8 = 144;

/// Soft reset (A+B+START+SELECT): wycisza dźwięk, wybiela palety, czeka 32 klatki i zaczyna od `Init`.
///
/// # Źródło asm
/// `home/init.asm` → `SoftReset` (`StopAllSounds`, `GBPalWhiteOut`, `ld c, 32` / `call DelayFrames`, dalej `Init`).
///
/// # Uproszczenia
/// Dźwięk nie jest modelowany (`StopAllSounds`).
///
/// # Errors
/// Kolejny [`crate::exec::Interrupt::SoftReset`] w trakcie intro i menu (gracz znów trzyma A+B+START+SELECT).
pub async fn soft_reset(gb: &mut Gb) -> GameResult {
    gb_pal_white_out(gb);
    delay_frames(gb, 32).await;
    init(gb).await
}

/// Wykonuje grę po wyniku `result` dalej przez kolejne soft resety (A+B+START+SELECT), na tej samej pamięci —
/// SRAM (zapis) zostaje jak na Game Boyu.
///
/// # Źródło asm
/// `home/init.asm` → `SoftReset` (wołany z `Joypad`).
///
/// # Errors
/// Każdy wynik inny niż soft reset (koniec gry nie występuje).
pub async fn soft_reset_loop(gb: &mut Gb, mut result: GameResult) -> GameResult {
    while result == Err(crate::exec::Interrupt::SoftReset) {
        gb.port
            .log("Soft reset (A+B+START+SELECT) — powrót do ekranu tytułowego.");
        result = soft_reset(gb).await;
    }
    result
}

/// Włączenie konsoli: czyszczenie pamięci, `LoadSGB`, intro, ekran tytułowy, menu główne i nowa gra.
///
/// # Źródło asm
/// `home/init.asm` → `Init` (zerowanie `rIF`…`rOBP1`, `LCDC_ON` + `DisableLCD`, czyszczenie WRAM0 ($C000–$DFFF), `ClearVram`,
/// `FillMemory` HRAM, `ClearSprites`, `hTileAnimations = 0`, `hWY = rWY = 144`, `rWX = 7`,
/// `hSerialConnectionStatus = CONNECTION_NOT_ESTABLISHED`, `ClearBgMap` obu map, `rLCDC = LCDC_DEFAULT`,
/// `hSoftReset = 16`, `LoadSGB`, `hAutoBGTransferDest = vBGMap1`, `wUpdateSpritesEnabled = $FF`, `PlayIntro`,
/// `DisableLCD`, `ClearVram`, `GBPalNormal`, `ClearSprites`, `rLCDC = LCDC_DEFAULT`, `jp PrepareTitleScreen`).
///
/// # Zgodność ze sprzętem
/// Do `ei` przerwania są wyłączone, a LCD — wyłączony, więc pierwszą klatką jest VBlank w `CheckSGB` (golden trace
/// od włączenia konsoli zaczyna się w `Init`).
///
/// # Uproszczenia
/// Rejestry bez modelu (`rIF`, `rIE`, `rSB`, `rSC`, `rTMA`, `rTAC`, `rSTAT`), kod DMA w HRAM
/// (`WriteDMACodeToHRAM`), numer banku ROM i dźwięk (`StopAllSounds`, `wAudioROMBank`) są pominięte. Czyszczona
/// jest cała WRAM $C000–$DFFF (w trybie DMG sekcja `WRAM0` ma 8 KiB — potwierdza to trace `wczytaj` po soft
/// resecie, ETAP R29) i HRAM; SRAM zostaje.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`] (A+B+START+SELECT w trakcie intro, tytułu albo menu).
pub async fn init(gb: &mut Gb) -> GameResult {
    init_to_title_screen(gb).await?;
    title_screen_and_main_menu(gb, false).await
}

/// [`init`] do `DisplayTitleScreen` (bez niego) — także `jp Init` po pytaniu o skasowanie zapisu (ETAP R38).
///
/// # Źródło asm
/// `home/init.asm` → `Init`; `engine/movie/title.asm` → `PrepareTitleScreen`.
///
/// # Errors
/// Soft reset w intro.
pub(crate) async fn init_to_title_screen(gb: &mut Gb) -> GameResult {
    init_until_intro(gb).await;
    play_intro(gb).await?;
    init_after_intro(gb);
    prepare_title_screen_names(gb);
    Ok(())
}

/// `Init` do `PlayIntro`: czyszczenie pamięci, `LoadSGB` i ustawienia ekranu (wspólne z etapami intro kolejki
/// kroków gry, ETAP R32).
pub(crate) async fn init_until_intro(gb: &mut Gb) {
    gb.io = Io {
        lcdc: LCDC_ON,
        ..Io::default()
    };
    disable_lcd(gb);
    // Cała pamięć od zera: `Init` czyści całą WRAM (sekcja WRAM0 w trybie DMG = $C000–$DFFF, ETAP R29).
    gb.wram = Wram {
        player_name: [0; 11],
        rival_name: [0; 11],
        sprite_set: [0; 11],
        ..Wram::default()
    };
    gb.ram_rest.fill(0);
    clear_vram(gb);
    gb.hram = Hram::default();
    gb.hram_rest.fill(0);
    clear_sprites(gb);
    gb.hram.wy = WINDOW_OFF_SCREEN;
    gb.io.wy = WINDOW_OFF_SCREEN;
    gb.io.wx = 7;
    gb.hram.serial_connection_status = CONNECTION_NOT_ESTABLISHED;
    gb.vram.bg_map0.fill(ch::SPACE); // ClearBgMap (vBGMap0)
    gb.vram.bg_map1.fill(ch::SPACE); // ClearBgMap (vBGMap1)
    gb.io.lcdc = LCDC_DEFAULT;
    gb.hram.soft_reset = SOFT_RESET_FRAMES;
    load_sgb(gb).await;
    gb.hram.auto_bg_transfer_dest = crate::mem::V_BG_MAP0 + 0x400; // HIGH(vBGMap1)
    gb.wram.update_sprites_enabled = 0xFF;
}

/// `Init` po `PlayIntro`, przed `jp PrepareTitleScreen`.
pub(crate) fn init_after_intro(gb: &mut Gb) {
    disable_lcd(gb);
    clear_vram(gb);
    gb_pal_normal(gb);
    clear_sprites(gb);
    gb.io.lcdc = LCDC_DEFAULT;
}

/// Zeruje całą pamięć obrazu ($8000–$9FFF).
///
/// # Źródło asm
/// `home/init.asm` → `ClearVram` (`FillMemory` zerami).
///
/// # Uproszczenia
/// OAM nie należy do VRAM — zostaje.
pub fn clear_vram(gb: &mut Gb) {
    let oam = gb.vram.oam;
    gb.vram = Vram {
        oam,
        ..Vram::default()
    };
}
