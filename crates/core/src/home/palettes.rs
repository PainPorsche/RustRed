//! `home/palettes.asm`: `GBPalNormal`, `GBPalWhiteOut`, `Delay3`, `RunPaletteCommand`.

use crate::home::delay::delay_frames;
use crate::mem::Gb;

/// Ustawia normalne palety: `rBGP` i `rOBP0` (wartości z `GBPalNormal` w pokered).
///
/// # Źródło asm
/// `home/palettes.asm` → `GBPalNormal` (`ld a, %11100100` / `ldh [rBGP], a` / `ld a, %11010000` / `ldh [rOBP0], a`).
///
/// # Zgodność ze sprzętem
/// `rOBP1` zostaje bez zmian — jak w oryginale.
///
/// # Uproszczenia
/// Brak.
pub fn gb_pal_normal(gb: &mut Gb) {
    gb.io.bgp = gb.data.normal_palette.bgp;
    gb.io.obp0 = gb.data.normal_palette.obp0;
}

/// Wybiela wszystkie palety (`rBGP`, `rOBP0`, `rOBP1` = 0).
///
/// # Źródło asm
/// `home/palettes.asm` → `GBPalWhiteOut`.
///
/// # Uproszczenia
/// Brak.
pub fn gb_pal_white_out(gb: &mut Gb) {
    gb.io.bgp = 0;
    gb.io.obp0 = 0;
    gb.io.obp1 = 0;
}

/// Czeka 3 klatki (BG map jest kopiowana w VBlank w trzech częściach).
///
/// # Źródło asm
/// `home/palettes.asm` → `Delay3` (`ld c, 3` / `jp DelayFrames`).
///
/// # Uproszczenia
/// Brak.
pub async fn delay3(gb: &mut Gb) {
    delay_frames(gb, 3).await;
}

/// Polecenie palety SGB (`SET_PAL_*`); na DMG nic nie robi.
///
/// # Źródło asm
/// `home/palettes.asm` → `RunPaletteCommand`, `RunDefaultPaletteCommand` (`ld a, [wOnSGB]` / `and a` / `ret z`).
///
/// # Zgodność ze sprzętem
/// Port odtwarza Game Boya (DMG): `LoadSGB` zostawia `wOnSGB = 0`, więc procedura od razu wraca — jak na DMG.
///
/// # Uproszczenia
/// Palety SGB (`_RunPaletteCommand`) — na DMG nic nie robi; opcja #25 BEST (R34) koloruje obraz po stronie hosta
/// ([`crate::engine::gfx::palettes::set_pal_overworld`]).
pub const fn run_palette_command(_gb: &Gb) {}

/// Wybiela palety i czeka 3 klatki.
///
/// # Źródło asm
/// `home/palettes.asm` → `GBPalWhiteOutWithDelay3` (przechodzi do `Delay3`).
///
/// # Uproszczenia
/// Brak.
pub async fn gb_pal_white_out_with_delay3(gb: &mut Gb) {
    gb_pal_white_out(gb);
    delay3(gb).await;
}
