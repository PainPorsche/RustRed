//! `engine/movie/title2.asm`: przewijanie Pokémona na ekranie tytułowym i podskok Poké Balla (ETAP R7a).

use crate::home::vblank::vblank_interrupt;
use crate::mem::Gb;

/// Linia, od której przewija się pas z Pokémonem (`ld l, $48`).
const SCROLL_TOP: u8 = 0x48;
/// Linia końca pasa (`ld l, $88`).
const SCROLL_BOTTOM: u8 = 0x88;
/// Bajt Y wpisu OAM Poké Balla w ręce Reda (`wShadowOAMSprite10YCoord`).
const BALL_Y: usize = 10 * 4;
/// Indeks tabeli `TitleScroll_In`, `TitleScroll_Out`, `TitleScroll_WaitBall` w [`crate::data::IntroData`].
const SCROLL_IN: usize = 0;
/// `TitleScroll_Out`.
const SCROLL_OUT: usize = 1;
/// `TitleScroll_WaitBall`.
const SCROLL_WAIT_BALL: usize = 2;

/// Przewija pas z Pokémonem: `d = 0` — z `TitleScroll_Out` od `rSCX = 0` (wjazd), inaczej z `TitleScroll_In` od $88.
///
/// # Źródło asm
/// `engine/movie/title2.asm` → `TitleScroll` (zamiana nazw tabel jak w asm: „in” dla `d ≠ 0`).
pub async fn title_scroll(gb: &mut Gb, d: u8) {
    if d == 0 {
        title_scroll_(gb, SCROLL_OUT, 0x00, 0).await;
    } else {
        title_scroll_(gb, SCROLL_IN, 0x88, 0).await;
    }
}

/// Wykonuje tabelę przewijania: bajt `$sd` = prędkość `s`, liczba klatek `d`; co klatkę `rSCX = x` dla linii
/// $48–$87, `x += s`, i pozycja Poké Balla z `TitleBallYTable[e]`.
///
/// # Źródło asm
/// `engine/movie/title2.asm` → `_TitleScroll`, `.ScrollBetween` (czekanie na `rLY = l`, `rSCX = h`, czekanie, aż
/// `rLY ≠ h`), `GetTitleBallY`.
///
/// # Zgodność ze sprzętem
/// Każdy obrót czeka na linię $48 — pierwszy jeszcze w tej klatce (kod rusza zaraz po VBlank), każdy następny
/// w kolejnej: między obrotami przychodzi VBlank (trace: 18 obrotów = 17 klatek).
///
/// # Uproszczenia
/// Port nie zna `rLY`: zapisy `rSCX` w trakcie klatki trafiają do [`crate::mem::Io::raster_scx`] (obraz), a czas —
/// do modelu „pierwszy obrót bez VBlank”.
async fn title_scroll_(gb: &mut Gb, table: usize, d: u8, e: u8) {
    let steps = gb.data.intro.title_scroll.get(table).cloned().unwrap_or_default();
    let (mut x, mut e) = (d, e);
    let mut first = true;
    for step in steps {
        let speed = step >> 4;
        for _ in 0..(step & 0x0F) {
            if !first {
                vblank_interrupt(gb).await;
            }
            first = false;
            scroll_between(gb, x, SCROLL_TOP);
            scroll_between(gb, 0, SCROLL_BOTTOM);
            x = x.wrapping_add(speed);
            e = get_title_ball_y(gb, e);
        }
    }
}

/// Zapis `rSCX = h` w linii `l` (efekt rastrowy).
///
/// # Źródło asm
/// `engine/movie/title2.asm` → `_TitleScroll.ScrollBetween`; `engine/movie/title.asm` →
/// `ScrollTitleScreenGameVersion` (ta sama procedura).
pub fn scroll_between(gb: &mut Gb, h: u8, l: u8) {
    gb.io.raster_scx.push((l, h));
    gb.io.scx = h;
}

/// Pozycja Poké Balla z `TitleBallYTable[e]`; zero kończy (bez zmiany `e`), inaczej Y piłki i `e + 1`.
///
/// # Źródło asm
/// `engine/movie/title2.asm` → `GetTitleBallY`.
fn get_title_ball_y(gb: &mut Gb, e: u8) -> u8 {
    let y = gb
        .data
        .intro
        .title_ball_y
        .get(usize::from(e))
        .copied()
        .unwrap_or(0);
    if y == 0 {
        return e;
    }
    gb.wram.shadow_oam[BALL_Y] = y;
    e.wrapping_add(1)
}

/// Po zjeździe startera Poké Ball w ręce Reda podskakuje (`TitleScroll_WaitBall` z `e = 1`).
///
/// # Źródło asm
/// `engine/movie/title2.asm` → `TitleScreenAnimateBallIfStarterOut` (`STARTER1–3`, `jp _TitleScroll`).
pub async fn title_screen_animate_ball_if_starter_out(gb: &mut Gb) {
    let species = gb.wram.options_text_speed_cursor_x; // wTitleMonSpecies
    if gb.data.intro.starters.contains(&species) {
        title_scroll_(gb, SCROLL_WAIT_BALL, 0, 1).await;
    }
}
