//! `engine/menus/pokedex.asm`: strona danych Pokédexu (`ShowPokedexData`, ETAP R8b).

use std::rc::Rc;

use crate::exec::GameResult;
use crate::home::copy2::{clear_screen, copy_video_data};
use crate::home::fade::load_gb_pal;
use crate::home::joypad2::joypad_low_sensitivity;
use crate::home::load_font::{load_hp_bar_and_status_tile_patterns, load_text_box_tile_patterns};
use crate::home::names::get_mon_name;
use crate::home::palettes::{delay3, gb_pal_normal, gb_pal_white_out, gb_pal_white_out_with_delay3};
use crate::home::pokemon::{
    get_mon_header, index_to_pokedex, load_flipped_front_sprite_by_mon_index, play_cry,
};
use crate::home::print_num::{LEADING_ZEROES, print_number};
use crate::home::text::{Src, coord, peek, place_string, poke, text_command_processor};
use crate::home::update_sprites::update_sprites;
use crate::home::vblank::delay_frame;
use crate::hw::{PAD_A, PAD_B};
use crate::mem::{Gb, V_CHARS2};

/// `BIT_NO_AUDIO_FADE_OUT` w `wStatusFlags2`.
const BIT_NO_AUDIO_FADE_OUT: u8 = 1;
/// `PokedexDataDividerLine`: linia oddzielająca opis od danych.
const DIVIDER_LINE: [u8; 21] = [
    0x68, 0x69, 0x6B, 0x69, 0x6B, 0x69, 0x6B, 0x69, 0x6B, 0x6B, 0x6B, 0x6B, 0x69, 0x6B, 0x69, 0x6B, 0x69,
    0x6B, 0x69, 0x6A, 0x50,
];

/// Napis z `charmap` jako źródło dla `PlaceString`.
fn fixed(gb: &Gb, text: &str) -> Src {
    Src::Bytes(Rc::from(gb.data.text.encode(text).unwrap_or_default()), 0)
}

/// Kafelki Pokédexu do `vChars2` od `$60` i Poké Ball do `$72`.
///
/// # Źródło asm
/// `engine/gfx/load_pokedex_tiles.asm` → `LoadPokedexTilePatterns` (`LoadHpBarAndStatusTilePatterns`,
/// `CopyVideoData` `PokedexTileGraphics`, `PokeballTileGraphics` — 1 kafelek).
pub async fn load_pokedex_tile_patterns(gb: &mut Gb) {
    load_hp_bar_and_status_tile_patterns(gb).await;
    let dex = gb.data.pokemon.pokedex_tiles.clone();
    copy_video_data(gb, V_CHARS2 + 0x60, &dex).await;
    let ball = gb.data.pokemon.pokeball_tile.clone();
    copy_video_data(gb, V_CHARS2 + 0x72, &ball).await;
}

/// Strona Pokédexu gatunku `wPokedexNum`: ramka, nazwa, gatunek, numer, obrazek, krzyk, a dla złapanych wzrost,
/// waga i opis; czeka na A albo B.
///
/// # Źródło asm
/// `engine/menus/pokedex.asm` → `ShowPokedexData` (`GBPalWhiteOutWithDelay3`, `ClearScreen`, `UpdateSprites`,
/// `LoadPokedexTilePatterns`) i `ShowPokedexDataInternal` (ramka `DrawTileLine`, `PokedexDataDividerLine`,
/// `HeightWeightText`, `GetMonName`, wpis z `PokedexEntryPointers`, `№.` + `PrintNumber`, `IsPokemonBitSet`,
/// `Delay3`, `GBPalNormal`, `GetMonHeader`, `LoadFlippedFrontSpriteByMonIndex` w (1, 1), `PlayCry`, wzrost
/// i waga przez `PrintNumber` z kropką dziesiętną, opis `TextCommandProcessor` z `hClearLetterPrintingDelayFlags
/// = %10`, `.waitForButtonPress`, `GBPalWhiteOut`, `ClearScreen`, `LoadTextBoxTilePatterns`, `GBPalNormal`).
///
/// # Uproszczenia
/// Palety SGB (`RunPaletteCommand`), głośność (`rAUDVOL`) i dźwięk pominięte.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn show_pokedex_data(gb: &mut Gb) -> GameResult {
    gb_pal_white_out_with_delay3(gb).await;
    clear_screen(gb).await;
    update_sprites(gb);
    load_pokedex_tile_patterns(gb).await;
    show_pokedex_data_internal(gb).await
}

/// `ShowPokedexDataInternal` (patrz [`show_pokedex_data`]).
async fn show_pokedex_data_internal(gb: &mut Gb) -> GameResult {
    gb.wram.status_flags2 |= 1 << BIT_NO_AUDIO_FADE_OUT;
    gb_pal_white_out(gb);
    clear_screen(gb).await;
    let species = gb.wram.pokedex_num;
    gb.wram.cur_party_species = species;
    let saved_animations = gb.hram.tile_animations;
    gb.hram.tile_animations = 0;
    for x in 0..20 {
        poke(gb, coord(x, 0), 0x64);
        poke(gb, coord(x, 17), 0x6F);
    }
    for y in 1..17 {
        poke(gb, coord(0, y), 0x66);
        poke(gb, coord(19, y), 0x67);
    }
    poke(gb, coord(0, 0), 0x63);
    poke(gb, coord(19, 0), 0x65);
    poke(gb, coord(0, 17), 0x6C);
    poke(gb, coord(19, 17), 0x6E);
    place_string(gb, Src::Bytes(Rc::from(DIVIDER_LINE.as_slice()), 0), coord(0, 9)).await?;
    let height_weight = fixed(gb, "HT  ?′??″<NEXT>WT   ???lb@");
    place_string(gb, height_weight, coord(9, 6)).await?;
    get_mon_name(gb);
    let name_buffer = Gb::address_of("wNameBuffer").unwrap_or(0xCD6D);
    place_string(gb, Src::Ram(name_buffer), coord(9, 2)).await?;
    let entry = gb
        .data
        .pokemon
        .dex_entries
        .get(usize::from(species.wrapping_sub(1)))
        .cloned()
        .unwrap_or_default();
    let species_name = fixed(gb, &format!("{}@", entry.species));
    place_string(gb, species_name, coord(9, 4)).await?;
    let dex = index_to_pokedex(gb, species);
    poke(gb, coord(2, 8), 0x74); // №
    poke(gb, coord(3, 8), 0xF2); // <DOT>
    print_number(gb, coord(4, 8), u32::from(dex), 3, LEADING_ZEROES);
    let owned = dex
        .checked_sub(1)
        .and_then(|n| {
            gb.wram
                .pokedex_owned
                .get(usize::from(n / 8))
                .map(|b| b >> (n % 8) & 1 != 0)
        })
        .unwrap_or(false);
    gb.wram.cur_species = species;
    delay3(gb).await;
    gb_pal_normal(gb);
    get_mon_header(gb);
    load_flipped_front_sprite_by_mon_index(gb, coord(1, 1)).await;
    play_cry(gb, species).await;
    if owned {
        let at = print_number(gb, coord(12, 6), u32::from(entry.feet), 2, 0);
        poke(gb, at, 0x60); // ′
        let at = print_number(gb, coord(15, 6), u32::from(entry.inches), 2, LEADING_ZEROES);
        poke(gb, at, 0x61); // ″
        print_number(gb, coord(11, 8), u32::from(entry.weight), 5, 0);
        let zero = gb
            .data
            .text
            .encode("0")
            .and_then(|b| b.first().copied())
            .unwrap_or(0xF6);
        if entry.weight < 10 {
            poke(gb, coord(14, 8), zero);
        }
        let last = peek(gb, coord(15, 8));
        poke(gb, coord(16, 8), last);
        poke(gb, coord(15, 8), 0xF2); // <DOT>
        if let Some(text) = gb.data.text.index(&entry.description) {
            gb.hram.clear_letter_printing_delay_flags = 0b10;
            Box::pin(text_command_processor(gb, Src::Text(text, 0), coord(1, 11))).await?;
            gb.hram.clear_letter_printing_delay_flags = 0;
        }
    }
    loop {
        joypad_low_sensitivity(gb).await?;
        if gb.hram.joy5 & (PAD_A | PAD_B) != 0 {
            break;
        }
        joypad_low_sensitivity(gb).await?; // kolejne obroty w tej samej klatce
        delay_frame(gb).await;
    }
    gb.hram.tile_animations = saved_animations;
    gb_pal_white_out(gb);
    clear_screen(gb).await;
    load_text_box_tile_patterns(gb).await;
    gb_pal_normal(gb);
    gb.wram.status_flags2 &= !(1 << BIT_NO_AUDIO_FADE_OUT);
    let _ = load_gb_pal; // rAUDVOL = $77 — dźwięk pominięty
    Ok(())
}
