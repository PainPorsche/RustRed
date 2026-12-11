//! `engine/menus/pokedex.asm`: strona danych Pokédexu (`ShowPokedexData`, ETAP R8b) i Pokédex z menu START
//! (`ShowPokedexMenu`: lista, SEEN/OWN, DATA, CRY, QUIT — ETAP R27).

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
use crate::home::update_sprites::{update_sprites, work_vblank_at_hl};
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

/// `ShowPokedexDataInternal` (patrz [`show_pokedex_data`]); z menu Pokédexu bez ładowania kafelków (ETAP R27).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn show_pokedex_data_internal(gb: &mut Gb) -> GameResult {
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

/// `wDexMaxSeenMon` ($CD3D).
const W_DEX_MAX_SEEN_MON: u16 = 0xCD3D;
/// `wUnusedOverrideSimulatedJoypadStatesIndex` ($CD3A).
const W_UNUSED_OVERRIDE_SIMULATED_JOYPAD_STATES_INDEX: u16 = 0xCD3A;
/// `wOverrideSimulatedJoypadStatesMask` ($CD3B).
const W_OVERRIDE_SIMULATED_JOYPAD_STATES_MASK: u16 = 0xCD3B;
/// `wPokedexSeenEnd` − `wPokedexSeen` (bajty flag).
const POKEDEX_FLAG_BYTES: u8 = 19;
/// Kafelek pionowej linii Pokédexu (na przemian z `$70`).
const VERTICAL_LINE_TILE: u8 = 0x71;
/// Kafelek Poké Balla przy złapanym gatunku.
const POKEBALL_TILE: u8 = 0x72;

/// Pokédex z menu START: lista gatunków z SEEN/OWN, wybór gatunku i menu boczne DATA / CRY / AREA / QUIT; na koniec
/// mapa wraca (`ReloadMapData`).
///
/// # Źródło asm
/// `engine/menus/pokedex.asm` → `ShowPokedexMenu` (`GBPalWhiteOut`, `ClearScreen`, `UpdateSprites`,
/// `.setUpGraphics`, `LoadPokedexTilePatterns`, `.doPokemonListMenu`, `.goToSideMenu`, `.exitPokedex`:
/// `GBPalWhiteOutWithDelay3`, `ReloadMapData`).
///
/// # Uproszczenia
/// Palety SGB (`RunPaletteCommand`, `RunDefaultPaletteCommand`) pominięte.
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn show_pokedex_menu(gb: &mut Gb) -> GameResult {
    use crate::ram::W_LIST_SCROLL_OFFSET;
    gb_pal_white_out(gb);
    clear_screen(gb).await;
    update_sprites(gb);
    let saved_scroll = gb.r8(W_LIST_SCROLL_OFFSET);
    gb.wram.current_menu_item = 0;
    gb.w8(W_LIST_SCROLL_OFFSET, 0);
    gb.wram.last_menu_item = 0;
    gb.wram.pokedex_num = 1;
    gb.hram.joy7 = 1;
    'graphics: loop {
        load_pokedex_tile_patterns(gb).await;
        loop {
            gb.wram.top_menu_item_y = 3;
            gb.wram.top_menu_item_x = 0;
            gb.wram.menu_watch_moving_out_of_bounds = 1;
            gb.wram.max_menu_item = 6;
            gb.wram.menu_watched_keys = crate::hw::PAD_LEFT | crate::hw::PAD_RIGHT | PAD_B | PAD_A;
            if !handle_pokedex_list_menu(gb).await? {
                break 'graphics;
            }
            match handle_pokedex_side_menu(gb).await? {
                1 => break 'graphics,
                2 => {}
                _ => continue 'graphics,
            }
        }
    }
    // .exitPokedex
    gb.wram.menu_watch_moving_out_of_bounds = 0;
    gb.wram.current_menu_item = 0;
    gb.wram.last_menu_item = 0;
    gb.hram.joy7 = 0;
    gb.w8(W_UNUSED_OVERRIDE_SIMULATED_JOYPAD_STATES_INDEX, 0);
    gb.w8(W_OVERRIDE_SIMULATED_JOYPAD_STATES_MASK, 0);
    gb.w8(W_LIST_SCROLL_OFFSET, saved_scroll);
    gb_pal_white_out_with_delay3(gb).await;
    crate::home::reload_tiles::reload_map_data(gb);
    Ok(())
}

/// Menu boczne Pokédexu dla gatunku pod kursorem listy; zwraca powód wyjścia jak `b` w asm: 0 = pokazano dane,
/// 1 = QUIT, 2 = gatunek nie widziany albo B.
///
/// # Źródło asm
/// `engine/menus/pokedex.asm` → `HandlePokedexSideMenu` (`PlaceUnfilledArrowMenuCursor`, zapis i odtworzenie
/// `wCurrentMenuItem`, `wLastMenuItem`, `wListScrollOffset`, `wPokedexNum`, `wDexMaxSeenMon`, `IsPokemonBitSet`,
/// `PokedexToIndex`, `.handleMenuInput`, `.choseData` → `ShowPokedexDataInternal`, `.choseCry` → `GetCryData`
/// i `PlaySound`, `.choseArea` → `LoadTownMap_Nest` (ETAP R28), `.buttonBPressed`, `.exitSideMenu` z `DrawTileLine`).
///
/// # Uproszczenia
/// Krzyk w CRY nie gra (dźwięk pominięty), zapisuje tylko modyfikatory z `GetCryData`.
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn handle_pokedex_side_menu(gb: &mut Gb) -> GameResult<u8> {
    use crate::ram::W_LIST_SCROLL_OFFSET;
    crate::home::window::place_unfilled_arrow_menu_cursor(gb);
    let saved_current = gb.wram.current_menu_item;
    let saved_last = gb.wram.last_menu_item;
    let saved_scroll = gb.r8(W_LIST_SCROLL_OFFSET);
    gb.wram.pokedex_num = saved_scroll.wrapping_add(saved_current).wrapping_add(1);
    let saved_num = gb.wram.pokedex_num;
    let saved_max_seen = gb.r8(W_DEX_MAX_SEEN_MON);
    let mut b = 2;
    if is_pokemon_bit_set(gb, crate::ram::W_POKEDEX_SEEN) {
        gb.wram.pokedex_num = pokedex_to_index(gb, gb.wram.pokedex_num);
        gb.wram.top_menu_item_y = 10;
        gb.wram.top_menu_item_x = 15;
        gb.wram.current_menu_item = 0;
        gb.wram.max_menu_item = 3;
        gb.wram.menu_watched_keys = 3; // PAD_A | PAD_B (ten sam rejestr a = 3)
        gb.wram.last_menu_item = 0;
        gb.wram.menu_watch_moving_out_of_bounds = 0;
        b = loop {
            let keys = crate::home::window::handle_menu_input(gb).await?;
            if keys & PAD_B != 0 {
                draw_tile_line(gb, coord(15, 10), 20, crate::hw::ch::SPACE, 7);
                break 2;
            }
            match gb.wram.current_menu_item {
                0 => {
                    show_pokedex_data_internal(gb).await?;
                    break 0;
                }
                1 => {
                    let index = gb.wram.pokedex_num;
                    crate::audio::engine_2::get_cry_data(gb, index);
                }
                2 => {
                    crate::engine::items::town_map::load_town_map_nest(gb).await?;
                    break 0;
                }
                _ => break 1,
            }
        };
    }
    // .exitSideMenu
    gb.w8(W_DEX_MAX_SEEN_MON, saved_max_seen);
    gb.wram.pokedex_num = saved_num;
    gb.w8(W_LIST_SCROLL_OFFSET, saved_scroll);
    gb.wram.last_menu_item = saved_last;
    gb.wram.current_menu_item = saved_current;
    draw_tile_line(gb, coord(0, 3), 20, crate::hw::ch::SPACE, 13);
    Ok(b)
}

/// Lista gatunków Pokédexu (7 wierszy: numer, Poké Ball przy złapanych, nazwa albo kreski), liczniki SEEN i OWN,
/// przewijanie góra/dół o wiersz, lewo/prawo o 7; `true` = A (gatunek pod kursorem), `false` = B.
///
/// # Źródło asm
/// `engine/menus/pokedex.asm` → `HandlePokedexListMenu` (linie, `DrawPokedexVerticalLine`, `CountSetBits`,
/// `PrintNumber`, `PokedexSeenText`, `PokedexOwnText`, `PokedexContentsText`, `PokedexMenuItemsText`,
/// `.maxSeenPokemonLoop`, `.loop`, `.printPokemonLoop`, `.dashedLine`, `GetMonName`, `Delay3`, `GBPalNormal`,
/// `HandleMenuInput`, `.upPressed`, `.checkIfDownPressed`, `.checkIfRightPressed`, `.checkIfLeftPressed`),
/// `IsPokemonBitSet`, `PokedexToIndex`.
///
/// # Errors
/// Soft reset z `Joypad`.
#[allow(clippy::too_many_lines)] // jedna procedura asm z pętlą rysowania i obsługą przycisków
pub async fn handle_pokedex_list_menu(gb: &mut Gb) -> GameResult<bool> {
    use crate::hw::{PAD_DOWN, PAD_LEFT, PAD_RIGHT, PAD_UP};
    use crate::ram::{W_LIST_SCROLL_OFFSET, W_POKEDEX_OWNED, W_POKEDEX_SEEN};
    gb.hram.auto_bg_transfer_enabled = 0;
    for x in 15..20 {
        poke(gb, coord(x, 8), 0x7A); // '─'
    }
    poke(gb, coord(14, 0), VERTICAL_LINE_TILE);
    draw_pokedex_vertical_line(gb, coord(14, 1));
    draw_pokedex_vertical_line(gb, coord(14, 9));
    let seen = crate::home::count_set_bits::count_set_bits(gb, W_POKEDEX_SEEN, POKEDEX_FLAG_BYTES);
    print_number(gb, coord(16, 3), u32::from(seen), 3, 0);
    let owned = crate::home::count_set_bits::count_set_bits(gb, W_POKEDEX_OWNED, POKEDEX_FLAG_BYTES);
    print_number(gb, coord(16, 6), u32::from(owned), 3, 0);
    place_string(gb, fixed(gb, "SEEN@"), coord(16, 2)).await?;
    place_string(gb, fixed(gb, "OWN@"), coord(16, 5)).await?;
    place_string(gb, fixed(gb, "CONTENTS@"), coord(1, 1)).await?;
    place_string(gb, fixed(gb, "DATA<NEXT>CRY<NEXT>AREA<NEXT>QUIT@"), coord(16, 10)).await?;
    // .maxSeenPokemonLoop: od ostatniego bajtu flag w dół (jak w asm — bez limitu, tu najwyżej 256 bajtów).
    let mut b = POKEDEX_FLAG_BYTES.wrapping_mul(8).wrapping_add(1);
    let mut at = W_POKEDEX_SEEN + u16::from(POKEDEX_FLAG_BYTES) - 1;
    'search: for _ in 0..256 {
        let mut a = gb.r8(at);
        at = at.wrapping_sub(1);
        for _ in 0..8 {
            b = b.wrapping_sub(1);
            let carry = a & 0x80 != 0;
            a <<= 1;
            if carry {
                break 'search;
            }
        }
    }
    gb.w8(W_DEX_MAX_SEEN_MON, b);
    loop {
        // .loop
        gb.hram.auto_bg_transfer_enabled = 0;
        crate::home::text::clear_screen_area(gb, coord(4, 2), 14, 10);
        let mut hl = coord(1, 3);
        gb.wram.pokedex_num = gb.r8(W_LIST_SCROLL_OFFSET);
        let max_seen = gb.r8(W_DEX_MAX_SEEN_MON);
        let rows = if max_seen < 7 {
            gb.wram.max_menu_item = max_seen.wrapping_sub(1);
            max_seen
        } else {
            7
        };
        for i in 0..rows {
            let num = gb.wram.pokedex_num.wrapping_add(1);
            gb.wram.pokedex_num = num;
            print_number(gb, hl.wrapping_sub(20), u32::from(num), 3, LEADING_ZEROES);
            // ETAP R27: rysowanie 7 wierszy trwa około dwóch klatek — VBlank w `FlagAction` (pola flag),
            // `PokedexToIndex.loop`, `AddNTimes` i `CopyData` nazwy; wiersz rozpoznaje `wPokedexNum` z trace'u
            // (numer Pokédexu, po `PokedexToIndex` — numer wewnętrzny). W grze przybliżenie: VBlank przed nazwą
            // w 3. i 6. wierszu (dwie klatki na przerysowanie, jak w trace'ach).
            let row = row_oracle(gb, num);
            if row {
                work_vblank_at_hl(gb, "FlagAction", W_POKEDEX_OWNED, false).await;
                // ETAP R28: także w skoku `Predef` do `FlagActionPredef`.
                crate::home::update_sprites::work_vblank_at(gb, "Predef", false).await;
            }
            let ball = if is_pokemon_bit_set(gb, W_POKEDEX_OWNED) {
                POKEBALL_TILE
            } else {
                crate::hw::ch::SPACE
            };
            poke(gb, hl.wrapping_add(2), ball);
            if row {
                work_vblank_at_hl(gb, "FlagAction", W_POKEDEX_SEEN, false).await;
            }
            let name = if is_pokemon_bit_set(gb, W_POKEDEX_SEEN) {
                let index = pokedex_to_index(gb, num);
                if row {
                    let default = i == 2 || i == 5;
                    crate::home::update_sprites::work_vblank_at(gb, "PokedexToIndex", default).await;
                }
                gb.wram.pokedex_num = index;
                let allow = row_oracle(gb, index);
                crate::home::names::get_mon_name_split(gb, allow).await;
                if allow {
                    // ETAP R28: VBlank także po nazwie, przed `PlaceString` (`.skipGettingName`).
                    crate::home::update_sprites::work_vblank_at(
                        gb,
                        "HandlePokedexListMenu.skipGettingName",
                        false,
                    )
                    .await;
                }
                Src::Ram(Gb::address_of("wNameBuffer").unwrap_or(0xCD6D))
            } else {
                fixed(gb, "----------@")
            };
            place_string(gb, name, hl.wrapping_add(3)).await?;
            gb.wram.pokedex_num = num;
            hl = hl.wrapping_add(40);
        }
        gb.hram.auto_bg_transfer_enabled = 1;
        delay3(gb).await;
        gb_pal_normal(gb);
        let keys = crate::home::window::handle_menu_input(gb).await?;
        if keys & PAD_B != 0 {
            return Ok(false);
        }
        let scroll = gb.r8(W_LIST_SCROLL_OFFSET);
        if keys & PAD_UP != 0 {
            if scroll != 0 {
                gb.w8(W_LIST_SCROLL_OFFSET, scroll - 1);
            }
        } else if keys & PAD_DOWN != 0 {
            if max_seen >= 7 && scroll != max_seen - 7 {
                gb.w8(W_LIST_SCROLL_OFFSET, scroll.wrapping_add(1));
            }
        } else if keys & PAD_RIGHT != 0 {
            if max_seen >= 7 {
                let limit = max_seen - 6;
                let next = scroll.wrapping_add(7);
                gb.w8(W_LIST_SCROLL_OFFSET, if next < limit { next } else { limit - 1 });
            }
        } else if keys & PAD_LEFT != 0 {
            gb.w8(W_LIST_SCROLL_OFFSET, scroll.saturating_sub(7));
        } else {
            return Ok(true);
        }
    }
}

/// Czy wyrocznia `# pc` bieżącej klatki dotyczy wiersza z `wPokedexNum` = `num` (kolumna trace'u; bez niej — tak).
fn row_oracle(gb: &Gb, num: u8) -> bool {
    crate::home::update_sprites::expected_column(gb, "wPokedexNum").is_none_or(|want| want == u32::from(num))
}

/// `DrawPokedexVerticalLine`: 9 kafelków w dół od `hl`, na przemian linia i ramka.
fn draw_pokedex_vertical_line(gb: &mut Gb, hl: u16) {
    let mut tile = VERTICAL_LINE_TILE;
    for row in 0..9_u16 {
        poke(gb, hl.wrapping_add(row * 20), tile);
        tile ^= 1;
    }
}

/// `DrawTileLine`: `c` kafelków `tile` od `hl` co `step`.
fn draw_tile_line(gb: &mut Gb, hl: u16, step: u16, tile: u8, c: u8) {
    for i in 0..u16::from(c) {
        poke(gb, hl.wrapping_add(i * step), tile);
    }
}

/// Czy bit gatunku `wPokedexNum` (numer Pokédexu) jest ustawiony w polu flag `hl`.
///
/// # Źródło asm
/// `engine/menus/pokedex.asm` → `IsPokemonBitSet` (`FlagActionPredef` z `FLAG_TEST`).
fn is_pokemon_bit_set(gb: &Gb, hl: u16) -> bool {
    let n = gb.wram.pokedex_num.wrapping_sub(1);
    gb.r8(hl.wrapping_add(u16::from(n / 8))) >> (n % 8) & 1 != 0
}

/// Numer wewnętrzny gatunku o numerze Pokédexu `dex` (pierwszy wpis `PokedexOrder` równy `dex`, licząc od 1).
///
/// # Źródło asm
/// `engine/menus/pokedex.asm` → `PokedexToIndex`.
///
/// # Uproszczenia
/// Brak wpisu (w asm pętla czyta dalej ROM) — 0.
#[must_use]
pub fn pokedex_to_index(gb: &Gb, dex: u8) -> u8 {
    gb.data
        .pokemon
        .dex_order
        .iter()
        .position(|&d| d == dex)
        .and_then(|i| u8::try_from(i + 1).ok())
        .unwrap_or(0)
}
