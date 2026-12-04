//! `engine/movie/evolution.asm`: animacja ewolucji (ETAP R16).

use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound};
use crate::home::delay::delay_frames;
use crate::home::joypad2::joypad_low_sensitivity;
use crate::home::palettes::{delay3, run_palette_command};
use crate::home::pokemon::{get_mon_header, load_flipped_front_sprite_by_mon_index, play_cry};
use crate::home::text::{coord, peek, poke};
use crate::home::vblank::delay_frame;
use crate::hw::PAD_B;
use crate::mem::Gb;
use crate::ram::{
    W_CHANNEL_SOUND_IDS, W_CUR_PARTY_SPECIES, W_CUR_SPECIES, W_EVO_CANCELLED, W_EVO_MON_TILE_OFFSET,
    W_EVO_NEW_SPECIES, W_EVO_OLD_SPECIES, W_FORCE_EVOLUTION, W_LOW_HEALTH_ALARM,
    W_WHOLE_SCREEN_PALETTE_MON_SPECIES,
};

/// `PIC_SIZE` (49 kafelków 7×7).
const PIC_TILES: usize = 49;
/// Kafelek obrazka z tyłu (`vBackPic` = `vFrontPic` + `$31` kafelków).
const BACK_PIC_OFFSET: u8 = 0x31;

/// Animacja ewolucji `wEvoOldSpecies` → `wEvoNewSpecies`: obrazki obu gatunków, krzyk, 80 klatek, przemiana tam
/// i z powrotem (B przerywa, gdy `wForceEvolution` = 0), krzyk gatunku końcowego; `true` (carry), gdy przerwana.
///
/// # Źródło asm
/// `engine/movie/evolution.asm` → `EvolveMon` (`.animLoop`, `.done`, `.evolutionCancelled`),
/// `EvolutionSetWholeScreenPalette`, `Evolution_LoadPic`, `Evolution_BackAndForthAnim`, `Evolution_ChangeMonPic`,
/// `Evolution_CheckForCancel`.
///
/// # Zgodność ze sprzętem
/// Obrazek nowego gatunku leży w `vBackPic` (kopia `vFrontPic` przez `CopyVideoData`), a przemiana dodaje do numerów
/// kafelków w `wTileMap` ±`$31`. Pętla animacji: `b` = 1…8 przemian po `c` = 16, 14, …, 2 klatek czekania na B.
///
/// # Uproszczenia
/// Muzyka (`MUSIC_SAFARI_ZONE`, `SFX_STOP_ALL_MUSIC`) i palety SGB pominięte; `SFX_TINK` tylko jako czas
/// ([`crate::home::audio`]). Czas dekompresji odbitego obrazka w testach z wyroczni `# pc`, w grze z tabeli
/// ([`crate::home::pics::load_pic`]); krzyki z tabeli pomiaru (D66).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn evolve_mon(gb: &mut Gb) -> GameResult<bool> {
    let saved_party_species = gb.r8(W_CUR_PARTY_SPECIES);
    let saved_species = gb.r8(W_CUR_SPECIES);
    gb.w8(W_LOW_HEALTH_ALARM, 0);
    gb.w8(W_CHANNEL_SOUND_IDS + 4, 0);
    stop_all_sounds(gb);
    gb.hram.auto_bg_transfer_enabled = 1;
    play_sound(gb, Sfx::Tink);
    delay3(gb).await;
    gb.hram.auto_bg_transfer_enabled = 0;
    gb.hram.tile_animations = 0;
    let old = gb.r8(W_EVO_OLD_SPECIES);
    gb.w8(W_WHOLE_SCREEN_PALETTE_MON_SPECIES, old);
    run_palette_command(gb);
    let new = gb.r8(W_EVO_NEW_SPECIES);
    evolution_load_pic(gb, new).await;
    let first = usize::from(crate::mem::V_CHARS2);
    let tiles: Vec<_> = (first..first + PIC_TILES)
        .map(|i| gb.vram.tiles.get(i).copied().unwrap_or([0; 64]))
        .collect();
    crate::home::copy2::copy_video_data(gb, crate::engine::battle::core::V_BACK_PIC, &tiles).await;
    let old = gb.r8(W_EVO_OLD_SPECIES);
    evolution_load_pic(gb, old).await;
    gb.hram.auto_bg_transfer_enabled = 1;
    let old = gb.r8(W_EVO_OLD_SPECIES);
    play_cry(gb, old).await;
    delay_frames(gb, 80).await;
    run_palette_command(gb);
    let mut cancelled = false;
    let (mut b, mut c) = (1_u8, 16_u8);
    loop {
        if evolution_check_for_cancel(gb, c).await? {
            cancelled = true;
            break;
        }
        for _ in 0..b {
            evolution_change_mon_pic(gb, BACK_PIC_OFFSET).await;
            evolution_change_mon_pic(gb, BACK_PIC_OFFSET.wrapping_neg()).await;
        }
        b = b.wrapping_add(1);
        c = c.wrapping_sub(2);
        if c == 0 {
            break;
        }
    }
    let species = if cancelled {
        gb.w8(W_EVO_CANCELLED, 1);
        gb.r8(W_EVO_OLD_SPECIES)
    } else {
        gb.w8(W_EVO_CANCELLED, 0);
        evolution_change_mon_pic(gb, BACK_PIC_OFFSET).await;
        gb.r8(W_EVO_NEW_SPECIES)
    };
    gb.w8(W_WHOLE_SCREEN_PALETTE_MON_SPECIES, species);
    stop_all_sounds(gb);
    play_cry(gb, species).await;
    run_palette_command(gb);
    gb.w8(W_CUR_SPECIES, saved_species);
    gb.w8(W_CUR_PARTY_SPECIES, saved_party_species);
    Ok(gb.r8(W_EVO_CANCELLED) != 0)
}

/// `SFX_STOP_ALL_MUSIC` przez `PlaySound`: koniec bieżącego efektu.
fn stop_all_sounds(gb: &mut Gb) {
    gb.sound_end = gb.sound_end.min(gb.frame);
    crate::audio::engine_2::audio2_play_sound(gb, crate::audio::engine_2::SFX_STOP_ALL_MUSIC);
}

/// `Evolution_LoadPic`: nagłówek gatunku `species` (`wCurPartySpecies`, `wCurSpecies`) i odbity obrazek z przodu
/// w (7, 2).
async fn evolution_load_pic(gb: &mut Gb, species: u8) {
    gb.w8(W_CUR_PARTY_SPECIES, species);
    gb.w8(W_CUR_SPECIES, species);
    get_mon_header(gb);
    load_flipped_front_sprite_by_mon_index(gb, coord(7, 2)).await;
}

/// `Evolution_ChangeMonPic`: do kafelków 7×7 od (7, 2) dodaje `offset` (`wEvoMonTileOffset`), potem `Delay3`.
async fn evolution_change_mon_pic(gb: &mut Gb, offset: u8) {
    gb.w8(W_EVO_MON_TILE_OFFSET, offset);
    gb.hram.auto_bg_transfer_enabled = 0;
    for row in 0..7_u8 {
        for column in 0..7_u8 {
            let at = coord(7 + column, 2 + row);
            let tile = peek(gb, at).wrapping_add(offset);
            poke(gb, at, tile);
        }
    }
    gb.hram.auto_bg_transfer_enabled = 1;
    delay3(gb).await;
}

/// `Evolution_CheckForCancel`: `c` klatek (`DelayFrame`, `JoypadLowSensitivity`); `true` po B, gdy ewolucja nie jest
/// wymuszona (`wForceEvolution` = 0).
async fn evolution_check_for_cancel(gb: &mut Gb, c: u8) -> GameResult<bool> {
    for _ in 0..c {
        delay_frame(gb).await;
        joypad_low_sensitivity(gb).await?;
        if gb.hram.joy5 & PAD_B != 0 && gb.r8(W_FORCE_EVOLUTION) == 0 {
            return Ok(true);
        }
    }
    Ok(false)
}
