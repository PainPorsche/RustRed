//! `engine/movie/splash.asm`: spadająca gwiazda nad logo Game Freak (ETAP R7a).

use crate::exec::GameResult;
use crate::home::copy2::copy_video_data;
use crate::home::overworld::check_for_user_interruption;
use crate::mem::{Gb, V_CHARS1};

/// Y schowanego sprite'a (`SCREEN_HEIGHT_PX + OAM_Y_OFS`).
const HIDDEN_Y: u8 = 160;
/// Y, przy którym duża gwiazda kończy lot (`lb bc, $a0, $4`).
const BIG_STAR_END_Y: u8 = 0xA0;
/// Pierwszy wpis OAM logo Game Freak (`wShadowOAMSprite24`).
const LOGO_SPRITE: usize = 24;
/// Pierwszy wpis OAM nowej fali gwiazdek (`wShadowOAMSprite20`).
const WAVE_SPRITE: usize = 20;
/// Ostatni wpis OAM gwiazdek (`wShadowOAMSprite23`).
const LAST_STAR_SPRITE: usize = 23;
/// Najwięcej przesuwanych gwiazdek (`cp 24`).
const MAX_SMALL_STARS: u8 = 24;

/// Grafika gwiazd do `vChars1` i wpisy OAM logo oraz dużej gwiazdy; palety sprite'ów.
///
/// # Źródło asm
/// `engine/movie/splash.asm` → `LoadShootingStarGraphics` (`rOBP0 = $F9`, `rOBP1 = $A4`, trzy `CopyVideoData`
/// po 1 kafelku — 3 klatki, `CopyData` OAM logo do `wShadowOAMSprite24` i gwiazdy do `wShadowOAM`).
async fn load_shooting_star_graphics(gb: &mut Gb) {
    gb.io.obp0 = 0xF9;
    gb.io.obp1 = 0xA4;
    let intro = gb.data.intro.clone();
    for (offset, tile) in (0x20_u16..).zip(&intro.star_tiles) {
        copy_video_data(gb, V_CHARS1 + offset, std::slice::from_ref(tile)).await;
    }
    let oam = gb.wram.shadow_oam.as_chunks_mut::<4>().0;
    for (slot, entry) in oam.iter_mut().skip(LOGO_SPRITE).zip(&intro.gamefreak_logo_oam) {
        *slot = *entry;
    }
    for (slot, entry) in oam.iter_mut().zip(&intro.shooting_star_oam) {
        *slot = *entry;
    }
}

/// Duża gwiazda leci w lewo w dół, logo miga 3 razy, spadają 4 fale małych gwiazdek; `true` = przerwane przez gracza.
///
/// # Źródło asm
/// `engine/movie/splash.asm` → `AnimateShootingStar` (`.bigStarLoop` do Y = $A0, `.clearOAMLoop`,
/// `.flashLogoLoop` z `rrc` × 2 na `rOBP0`, `.initSmallStarsOAMLoop` × 24, `.smallStarsLoop` × 6 z
/// `wMoveDownSmallStarsOAMCount` += 6 do 24, przesunięcie OAM o 4 wpisy), `MoveDownSmallStars`.
///
/// # Uproszczenia
/// Dźwięk spadającej gwiazdy pominięty.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn animate_shooting_star(gb: &mut Gb) -> GameResult<bool> {
    load_shooting_star_graphics(gb).await;
    loop {
        for entry in gb.wram.shadow_oam.as_chunks_mut::<4>().0.iter_mut().take(4) {
            entry[0] = entry[0].wrapping_add(4);
            entry[1] = entry[1].wrapping_sub(4);
        }
        if check_for_user_interruption(gb, 1).await? {
            return Ok(true);
        }
        if gb.wram.shadow_oam[0] == BIG_STAR_END_Y {
            break;
        }
    }
    for entry in gb.wram.shadow_oam.as_chunks_mut::<4>().0.iter_mut().take(4) {
        entry[0] = HIDDEN_Y;
    }
    for _ in 0..3 {
        gb.io.obp0 = gb.io.obp0.rotate_right(2);
        if check_for_user_interruption(gb, 10).await? {
            return Ok(true);
        }
    }
    let star = gb.data.intro.small_star_oam;
    for entry in gb.wram.shadow_oam.as_chunks_mut::<4>().0.iter_mut().take(24) {
        *entry = star;
    }
    gb.wram.options_text_speed_cursor_x = 0; // wMoveDownSmallStarsOAMCount
    let waves = gb.data.intro.small_star_waves.clone();
    for wave in &waves {
        let oam = gb.wram.shadow_oam.as_chunks_mut::<4>().0;
        for (slot, &(y, x)) in oam.iter_mut().skip(WAVE_SPRITE).zip(wave) {
            slot[0] = y;
            slot[1] = x;
        }
        // Pełna fala (4 wpisy, bez `-1`) zwiększa liczbę przesuwanych gwiazdek.
        let count = gb.wram.options_text_speed_cursor_x;
        if wave.len() == 4 && count != MAX_SMALL_STARS {
            gb.wram.options_text_speed_cursor_x = count.wrapping_add(6);
        }
        let interrupted = move_down_small_stars(gb).await?;
        gb.wram.shadow_oam.copy_within(4 * 4..4 * 24, 0);
        if interrupted {
            return Ok(true);
        }
    }
    Ok(false)
}

/// 8 razy: gwiazdki o 1 piksel w dół (od `wShadowOAMSprite23` wstecz, `wMoveDownSmallStarsOAMCount` wpisów),
/// miganie dolnej gwiazdki (`rOBP1` xor %10100000) i `CheckForUserInterruption(3)`; `true` = przerwane.
///
/// # Źródło asm
/// `engine/movie/splash.asm` → `MoveDownSmallStars`.
///
/// # Zgodność ze sprzętem
/// Liczba 0 dałaby 256 obrotów pętli (`dec c`); w grze tu nie występuje (pierwsza fala ustawia 6).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
async fn move_down_small_stars(gb: &mut Gb) -> GameResult<bool> {
    for _ in 0..8 {
        let count = usize::from(gb.wram.options_text_speed_cursor_x);
        for k in 0..count.min(LAST_STAR_SPRITE + 1) {
            if let Some(y) = gb.wram.shadow_oam.get_mut((LAST_STAR_SPRITE - k) * 4) {
                *y = y.wrapping_add(1);
            }
        }
        gb.io.obp1 ^= 0b1010_0000;
        if check_for_user_interruption(gb, 3).await? {
            return Ok(true);
        }
    }
    Ok(false)
}
