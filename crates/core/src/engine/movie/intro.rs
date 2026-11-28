//! `engine/movie/intro.asm`: `PlayIntro` — ekran copyright, logo Game Freak i walka Nidorino z Gengarem (ETAP R7a).

use crate::engine::battle::animations::copy_tile_ids_from_list;
use crate::engine::movie::splash::animate_shooting_star;
use crate::engine::movie::title::load_copyright_and_text_box_tiles;
use crate::exec::GameResult;
use crate::home::clear_sprites::clear_sprites;
use crate::home::copy2::clear_screen;
use crate::home::delay::delay_frames;
use crate::home::fade::gb_fade_out_to_white;
use crate::home::lcd::{disable_lcd, enable_lcd};
use crate::home::overworld::check_for_user_interruption;
use crate::home::palettes::{delay3, run_palette_command};
use crate::home::text::coord;
use crate::home::vblank::delay_frame;
use crate::hw::{LCDC_BG_9C00, LCDC_WIN_ON, OAM_PRIO};
use crate::mem::{Gb, V_CHARS1, V_CHARS2};

/// `ldpal a, SHADE_BLACK, SHADE_DARK, SHADE_LIGHT, SHADE_WHITE` = %11100100.
const INTRO_PALETTE: u8 = 0b1110_0100;
/// Kafelek czarnego paska (`IntroPlaceBlackTiles`: `ld a, 1`).
const BLACK_TILE: u8 = 1;
/// Liczba wpisów OAM Nidorino (6 × 6 kafelków).
const NIDORINO_OAM: usize = 36;
/// Wymiary listy `GengarIntroTiles1–3` (`TileIDListPointerTable`: 7 × 7).
const GENGAR_SIDE: u8 = 7;

/// Kierunek `IntroMoveMon` (`const_def -1`: `MOVE_NIDORINO_RIGHT`, `MOVE_GENGAR_RIGHT`, `MOVE_GENGAR_LEFT`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MoveMon {
    /// Nidorino w prawo (OAM o 2 piksele) i tło o 2 w prawo.
    NidorinoRight,
    /// Gengar w prawo: `hSCX` − 2.
    GengarRight,
    /// Gengar w lewo: `hSCX` + 2.
    GengarLeft,
}

/// Całe intro po włączeniu konsoli: copyright, logo Game Freak, walka, ściemnienie do bieli.
///
/// # Źródło asm
/// `engine/movie/intro.asm` → `PlayIntro` (`hJoyHeld = 0`, `hAutoBGTransferEnabled = 1`, `PlayShootingStar`,
/// `PlayIntroScene`, `GBFadeOutToWhite`, `hSCX = 0`, `hAutoBGTransferEnabled = 0`, `ClearSprites`, `DelayFrame`).
///
/// # Uproszczenia
/// Muzyka i dźwięki (`PlaySound`) nie są odtwarzane.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn play_intro(gb: &mut Gb) -> GameResult {
    gb.hram.joy_held = 0;
    gb.hram.auto_bg_transfer_enabled = 1;
    play_shooting_star(gb).await?;
    play_intro_scene(gb).await?;
    gb_fade_out_to_white(gb).await;
    gb.hram.scx = 0;
    gb.hram.auto_bg_transfer_enabled = 0;
    clear_sprites(gb);
    delay_frame(gb).await;
    Ok(())
}

/// Walka Nidorino z Gengarem; A/START albo UP+SELECT+B ją skraca.
///
/// # Źródło asm
/// `engine/movie/intro.asm` → `PlayIntroScene` (kolejne `IntroCopyTiles`, `IntroMoveMon`, `AnimateIntroNidorino`
/// i `CheckForUserInterruption` z `ret c`; po `IntroMoveMon` przy „raise”, „slash” i drugim ruchu Gengara w lewo
/// wyniku przerwania nie ma sprawdzania — jak w asm).
///
/// # Uproszczenia
/// `RunPaletteCommand` (SGB) i dźwięki pominięte.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
async fn play_intro_scene(gb: &mut Gb) -> GameResult {
    run_palette_command(gb);
    gb.io.bgp = INTRO_PALETTE;
    gb.io.obp0 = INTRO_PALETTE;
    gb.io.obp1 = INTRO_PALETTE;
    gb.hram.scx = 0;
    intro_copy_tiles(gb, 0);
    gb.wram.base_coord_x = 0;
    gb.wram.base_coord_y = 80;
    init_intro_nidorino_oam(gb, 6, 6);
    if intro_move_mon(gb, 80 / 2, MoveMon::NidorinoRight).await? {
        return Ok(());
    }
    let frame2 = gb.data.intro.nidorino_frame_len;
    let frame3 = frame2.wrapping_mul(2);
    // hip, hop
    gb.wram.intro_nidorino_base_tile = 0;
    animate_intro_nidorino(gb, 1).await;
    animate_intro_nidorino(gb, 2).await;
    if check_for_user_interruption(gb, 10).await? {
        return Ok(());
    }
    // hip, hop
    animate_intro_nidorino(gb, 1).await;
    animate_intro_nidorino(gb, 2).await;
    if check_for_user_interruption(gb, 30).await? {
        return Ok(());
    }
    // raise
    intro_copy_tiles(gb, 1);
    intro_move_mon(gb, 8 / 2, MoveMon::GengarLeft).await?;
    if check_for_user_interruption(gb, 30).await? {
        return Ok(());
    }
    // slash
    intro_copy_tiles(gb, 2);
    intro_move_mon(gb, 16 / 2, MoveMon::GengarRight).await?;
    // hip
    gb.wram.intro_nidorino_base_tile = frame2;
    animate_intro_nidorino(gb, 3).await;
    if check_for_user_interruption(gb, 30).await? {
        return Ok(());
    }
    intro_move_mon(gb, 8 / 2, MoveMon::GengarLeft).await?;
    intro_copy_tiles(gb, 0);
    if check_for_user_interruption(gb, 60).await? {
        return Ok(());
    }
    // hip, hop
    gb.wram.intro_nidorino_base_tile = 0;
    animate_intro_nidorino(gb, 4).await;
    animate_intro_nidorino(gb, 5).await;
    if check_for_user_interruption(gb, 20).await? {
        return Ok(());
    }
    gb.wram.intro_nidorino_base_tile = frame2;
    animate_intro_nidorino(gb, 6).await;
    if check_for_user_interruption(gb, 30).await? {
        return Ok(());
    }
    // lunge
    gb.wram.intro_nidorino_base_tile = frame3;
    animate_intro_nidorino(gb, 7).await;
    Ok(())
}

/// Odtwarza animację Nidorino `index`: przesunięcie OAM o (ΔY, ΔX) i 5 klatek na krok.
///
/// # Źródło asm
/// `engine/movie/intro.asm` → `AnimateIntroNidorino` (do `ANIMATION_END`, `UpdateIntroNidorinoOAM` z `c = 6 * 6`,
/// `ld c, 5` / `call DelayFrames`).
async fn animate_intro_nidorino(gb: &mut Gb, index: usize) {
    let steps = gb
        .data
        .intro
        .nidorino_animations
        .get(index)
        .cloned()
        .unwrap_or_default();
    for (dy, dx) in steps {
        gb.wram.base_coord_y = dy;
        gb.wram.base_coord_x = dx;
        update_intro_nidorino_oam(gb, NIDORINO_OAM);
        delay_frames(gb, 5).await;
    }
}

/// Przesuwa `c` wpisów OAM o (`wBaseCoordY`, `wBaseCoordX`) i nadaje kolejne kafelki od `wIntroNidorinoBaseTile`.
///
/// # Źródło asm
/// `engine/movie/intro.asm` → `UpdateIntroNidorinoOAM`.
fn update_intro_nidorino_oam(gb: &mut Gb, c: usize) {
    let (dy, dx) = (gb.wram.base_coord_y, gb.wram.base_coord_x);
    let mut tile = gb.wram.intro_nidorino_base_tile;
    for entry in gb.wram.shadow_oam.as_chunks_mut::<4>().0.iter_mut().take(c) {
        entry[0] = entry[0].wrapping_add(dy);
        entry[1] = entry[1].wrapping_add(dx);
        entry[2] = tile;
        tile = tile.wrapping_add(1);
    }
}

/// Układa Nidorino z `b` kolumn po `c` kafelków od (`wBaseCoordX`, `wBaseCoordY` + 8), z `OAM_PRIO`.
///
/// # Źródło asm
/// `engine/movie/intro.asm` → `InitIntroNidorinoOAM` (`wBaseCoordX` += 8 po każdej kolumnie).
fn init_intro_nidorino_oam(gb: &mut Gb, b: u8, c: u8) {
    let mut tile = 0_u8;
    let mut slot = 0_usize;
    for _ in 0..b {
        let mut y = gb.wram.base_coord_y;
        for _ in 0..c {
            y = y.wrapping_add(8);
            if let Some(entry) = gb.wram.shadow_oam.as_chunks_mut::<4>().0.get_mut(slot) {
                *entry = [y, gb.wram.base_coord_x, tile, OAM_PRIO];
            }
            slot += 1;
            tile = tile.wrapping_add(1);
        }
        gb.wram.base_coord_x = gb.wram.base_coord_x.wrapping_add(8);
    }
}

/// Przesuwa Pokémona `d` razy o 2 piksele, z `CheckForUserInterruption(2)` po każdym ruchu; `true` = przerwane.
///
/// # Źródło asm
/// `engine/movie/intro.asm` → `IntroMoveMon` (`.moveNidorinoRight`: `wBaseCoordX = 2`, `wBaseCoordY = 0`,
/// `UpdateIntroNidorinoOAM` i dalej jak `.moveGengarLeft`: `hSCX + 2`; Gengar w prawo: `hSCX − 2`).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
async fn intro_move_mon(gb: &mut Gb, d: u8, direction: MoveMon) -> GameResult<bool> {
    let mut d = d;
    loop {
        gb.hram.scx = match direction {
            MoveMon::NidorinoRight => {
                gb.wram.base_coord_x = 2;
                gb.wram.base_coord_y = 0;
                update_intro_nidorino_oam(gb, NIDORINO_OAM);
                gb.hram.scx.wrapping_add(2)
            }
            MoveMon::GengarLeft => gb.hram.scx.wrapping_add(2),
            MoveMon::GengarRight => gb.hram.scx.wrapping_sub(2),
        };
        if check_for_user_interruption(gb, 2).await? {
            return Ok(true);
        }
        d = d.wrapping_sub(1);
        if d == 0 {
            return Ok(false);
        }
    }
}

/// Wpisuje Gengara (`TILEMAP_GENGAR_INTRO_1 + index`) w `wTileMap` od (13, 7).
///
/// # Źródło asm
/// `engine/movie/intro.asm` → `IntroCopyTiles` (`hlcoord 13, 7`), `CopyTileIDsFromList_ZeroBaseTileID` (`c = 0`).
fn intro_copy_tiles(gb: &mut Gb, index: usize) {
    let tiles = gb
        .data
        .intro
        .gengar_tilemaps
        .get(index)
        .cloned()
        .unwrap_or_default();
    copy_tile_ids_from_list(gb, coord(13, 7), 0, &tiles, GENGAR_SIDE, GENGAR_SIDE);
}

/// Ekran copyright (180 klatek), czarne paski, logo Game Freak ze spadającą gwiazdą.
///
/// # Źródło asm
/// `engine/movie/intro.asm` → `PlayShootingStar` (`LoadCopyrightAndTextBoxTiles`, `rBGP`, `DelayFrames(180)`,
/// `ClearScreen`, `DisableLCD`, `wCurOpponent = 0`, `IntroDrawBlackBars`, `LoadIntroGraphics`, `EnableLCD`,
/// `res B_LCDC_WINDOW` / `set B_LCDC_BG_MAP`, `DelayFrames(64)`, `AnimateShootingStar`, bez przerwania
/// `DelayFrames(40)`, `IntroClearMiddleOfScreen`, `ClearSprites`, `Delay3`).
///
/// # Uproszczenia
/// Muzyka walki (`MUSIC_INTRO_BATTLE`) i palety SGB pominięte.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
async fn play_shooting_star(gb: &mut Gb) -> GameResult {
    run_palette_command(gb);
    load_copyright_and_text_box_tiles(gb).await?;
    gb.io.bgp = INTRO_PALETTE;
    delay_frames(gb, 180).await;
    clear_screen(gb).await;
    disable_lcd(gb);
    gb.wram.cur_opponent = 0;
    intro_draw_black_bars(gb);
    load_intro_graphics(gb);
    enable_lcd(gb);
    gb.io.lcdc &= !LCDC_WIN_ON;
    gb.io.lcdc |= LCDC_BG_9C00;
    delay_frames(gb, 64).await;
    if !animate_shooting_star(gb).await? {
        delay_frames(gb, 40).await;
    }
    intro_clear_middle_of_screen(gb);
    clear_sprites(gb);
    delay3(gb).await;
    Ok(())
}

/// Czyści `vBGMap1` (32 × 18 kafelków zerami) i rysuje czarne paski: po 4 wiersze na górze i od wiersza 14,
/// w `wTileMap` i w `vBGMap1`.
///
/// # Źródło asm
/// `engine/movie/intro.asm` → `IntroDrawBlackBars`, `IntroClearScreen`, `IntroClearCommon`, `IntroPlaceBlackTiles`.
fn intro_draw_black_bars(gb: &mut Gb) {
    if let Some(map) = gb.vram.bg_map1.get_mut(..32 * 18) {
        map.fill(0);
    }
    for start in [0, 14 * 20] {
        if let Some(rows) = gb.wram.tile_map.get_mut(start..start + 20 * 4) {
            rows.fill(BLACK_TILE);
        }
    }
    for start in [0, 14 * 32] {
        if let Some(rows) = gb.vram.bg_map1.get_mut(start..start + 32 * 4) {
            rows.fill(BLACK_TILE);
        }
    }
}

/// Zeruje `wTileMap` między paskami (wiersze 4–13).
///
/// # Źródło asm
/// `engine/movie/intro.asm` → `IntroClearMiddleOfScreen` (`hlcoord 0, 4`, `SCREEN_WIDTH * 10` bajtów).
fn intro_clear_middle_of_screen(gb: &mut Gb) {
    if let Some(rows) = gb.wram.tile_map.get_mut(4 * 20..14 * 20) {
        rows.fill(0);
    }
}

/// Grafiki walki i logo Game Freak do VRAM (LCD wyłączony, od razu).
///
/// # Źródło asm
/// `engine/movie/intro.asm` → `LoadIntroGraphics` (`FarCopyData2`: Gengar → `vChars2`, `GameFreakIntro` za nim
/// i do `vChars1`, Nidorino → `vChars0`).
fn load_intro_graphics(gb: &mut Gb) {
    let intro = gb.data.intro.clone();
    gb.vram.write_tiles(V_CHARS2, &intro.gengar);
    let after = u16::try_from(intro.gengar.len()).unwrap_or(0);
    gb.vram
        .write_tiles(V_CHARS2.wrapping_add(after), &intro.gamefreak_intro);
    gb.vram.write_tiles(V_CHARS1, &intro.gamefreak_intro);
    gb.vram.write_tiles(0, &intro.nidorino);
}
