//! `engine/movie/title.asm`: ekran copyright i ekran tytułowy (ETAP R7a).

use std::rc::Rc;

use crate::engine::menus::main_menu::{MainMenuChoice, continue_game, main_menu, start_new_game};
use crate::engine::movie::title2::{scroll_between, title_screen_animate_ball_if_starter_out, title_scroll};
use crate::exec::GameResult;
use crate::home::clear_sprites::clear_sprites;
use crate::home::copy2::{
    clear_screen, copy_video_data, load_screen_tiles_from_buffer1, load_screen_tiles_from_buffer2,
    save_screen_tiles_to_buffer1, save_screen_tiles_to_buffer2,
};
use crate::home::delay::delay_frames;
use crate::home::fade::load_gb_pal;
use crate::home::lcd::{disable_lcd, enable_lcd};
use crate::home::load_font::{load_font_tile_patterns, load_text_box_tile_patterns};
use crate::home::overworld::check_for_user_interruption;
use crate::home::palettes::{
    delay3, gb_pal_normal, gb_pal_white_out, gb_pal_white_out_with_delay3, run_palette_command,
};
use crate::home::pokemon::{load_front_sprite_by_mon_index, play_cry};
use crate::home::random::random;
use crate::home::text::{Src, coord, place_string};
use crate::home::vblank::{delay_frame, vblank_interrupt};
use crate::hw::ch;
use crate::mem::{Gb, V_CHARS1, V_CHARS2};

/// `vTitleLogo2` ($9310) jako indeks kafelka VRAM.
const V_TITLE_LOGO2: u16 = V_CHARS2 + 0x31;
/// Wiersz `rLY`, od którego wjeżdża napis wersji (`ld l, 64`).
const VERSION_TOP: u8 = 64;
/// Wiersz końca napisu wersji (`ld l, 80`).
const VERSION_BOTTOM: u8 = 80;
/// Przerwania `VBlank` w `WaitForSoundToFinish` po dźwięku `SFX_INTRO_WHOOSH` (golden trace, D49).
const WHOOSH_FRAMES: u8 = 1;
/// Kafelki logo Pokémon w pierwszej części (`PokemonLogoGraphics`, $60 kafelków do `vTitleLogo`).
const LOGO_FIRST_CHUNK: usize = 0x60;

/// Napis z kodu (`db …, "@"`) jako źródło `PlaceString`.
fn bytes(data: &[u8]) -> Src {
    Src::Bytes(Rc::from(data), 0)
}

/// Kafelki ramek tekstu i napisy copyright (3 linie od (2, 7)).
///
/// # Źródło asm
/// `engine/movie/title.asm` → `LoadCopyrightAndTextBoxTiles` (`hWY = 0`, `ClearScreen`, `LoadTextBoxTilePatterns`),
/// `LoadCopyrightTiles` (`CopyVideoData` 28 kafelków `NintendoCopyrightLogoGraphics`…`GameFreakLogoGraphicsEnd` do
/// `vChars2` $60, `PlaceString` `CopyrightTextString`).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`] (nie występuje w `PlaceString` bez `<PROMPT>`).
pub async fn load_copyright_and_text_box_tiles(gb: &mut Gb) -> GameResult {
    gb.hram.wy = 0;
    clear_screen(gb).await;
    load_text_box_tile_patterns(gb).await;
    let intro = gb.data.intro.clone();
    copy_video_data(gb, V_CHARS2 + 0x60, &intro.copyright).await;
    place_string(gb, bytes(&intro.copyright_text), coord(2, 7)).await?;
    Ok(())
}

/// Imiona debugowe, zerowanie flag, ekran tytułowy z menu głównym i — po NEW GAME — nowa gra.
///
/// # Źródło asm
/// `engine/movie/title.asm` → `PrepareTitleScreen` (`CopyDebugName` × 2 — po 11 bajtów od `"NINTEN@"` i `"SONY@"`,
/// `hWY = 0`, `wLetterPrintingDelayFlags = 0`, `wStatusFlags6/7` i `wElite4Flags` = 0), dalej `DisplayTitleScreen`
/// i `MainMenu` (B w menu wraca do `DisplayTitleScreen`).
///
/// # Uproszczenia
/// `CopyDebugName` kopiuje 11 bajtów, więc za `"SONY@"` trafia 6 bajtów kodu ROM-u (`LoadMonData_`) — port wpisuje
/// tam zera (D50; imiona i tak nadpisuje `PrepareOakSpeech`).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn prepare_title_screen(gb: &mut Gb) -> GameResult {
    prepare_title_screen_names(gb);
    title_screen_and_main_menu(gb, false).await
}

/// `PrepareTitleScreen` do `DisplayTitleScreen`: imiona debugowe i zerowanie flag.
pub(crate) fn prepare_title_screen_names(gb: &mut Gb) {
    let debug = gb.data.text.encode("NINTEN@SONY@").unwrap_or_default();
    for (slot, byte) in gb
        .wram
        .player_name
        .iter_mut()
        .zip(debug.iter().chain(std::iter::repeat(&0)))
    {
        *slot = *byte;
    }
    let rival = debug.get(7..).unwrap_or(&[]);
    for (slot, byte) in gb
        .wram
        .rival_name
        .iter_mut()
        .zip(rival.iter().chain(std::iter::repeat(&0)))
    {
        *slot = *byte;
    }
    gb.hram.wy = 0;
    gb.wram.letter_printing_delay_flags = 0;
    gb.wram.status_flags6 = 0;
    gb.wram.status_flags7 = 0;
    gb.wram.elite4_flags = 0;
}

/// `DisplayTitleScreen` i `MainMenu` w pętli (B w menu wraca do tytułu); `from_menu` = pierwszy obrót od razu od
/// menu głównego (etap „Menu” kolejki kroków gry, ETAP R32).
pub(crate) async fn title_screen_and_main_menu(gb: &mut Gb, mut from_menu: bool) -> GameResult {
    loop {
        if !std::mem::take(&mut from_menu) {
            display_title_screen(gb).await?;
        }
        match main_menu(gb).await? {
            MainMenuChoice::NewGame => return start_new_game(gb).await,
            MainMenuChoice::Continue => return continue_game(gb).await,
            MainMenuChoice::Title => {}
        }
    }
}

/// Ekran tytułowy: odbijające się logo, wjazd napisu wersji i kolejne Pokémony do przerwania przez gracza.
///
/// # Źródło asm
/// `engine/movie/title.asm` → `DisplayTitleScreen` (grafiki przy wyłączonym LCD, kafelki logo, `DrawPlayerCharacter`,
/// Poké Ball, copyright w wierszu 17, `SaveScreenTilesToBuffer2`, `EnableLCD`, `LoadTitleMonSprite(STARTER1)`,
/// `TitleScreenCopyTileMapToVRAM`, `.bouncePokemonLogoLoop`, `DelayFrames(36)`, `.scrollTitleScreenGameVersionLoop`,
/// `.awaitUserInterruptionLoop`, `.finishedWaiting`: `PlayCry`, `GBPalWhiteOutWithDelay3`, `ClearScreen`, `LoadGBPal`).
///
/// # Zgodność ze sprzętem
/// Napis wersji wjeżdża efektem rastrowym (`rSCX` dla linii 64–79), jedna klatka na krok o 4 piksele, pierwszy krok
/// w klatce po `DelayFrames(36)` (trace: 28 kroków = 27 przerwań `VBlank`).
///
/// # Uproszczenia
/// Dźwięki i muzyka pominięte; czekanie na koniec dźwięku (`WaitForSoundToFinish`) i krzyku — z golden trace'ów
/// (D49). UP+SELECT+B (`DoClearSaveDialogue`, kasowanie zapisu) — ETAP R29, tu menu główne jak zwykle.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
#[allow(clippy::too_many_lines)] // jedna procedura `DisplayTitleScreen` z asm
pub async fn display_title_screen(gb: &mut Gb) -> GameResult {
    gb_pal_white_out(gb);
    gb.hram.auto_bg_transfer_enabled = 1;
    gb.hram.tile_animations = 0;
    gb.hram.scx = 0;
    gb.hram.scy = 0x40;
    gb.hram.wy = 0x90;
    clear_screen(gb).await;
    disable_lcd(gb);
    load_font_tile_patterns(gb).await;
    let intro = gb.data.intro.clone();
    let (logo, gamefreak) = intro
        .copyright
        .split_at(intro.copyright_logo_len.min(intro.copyright.len()));
    gb.vram
        .write_tiles(V_TITLE_LOGO2 + 16, logo.get(..5).unwrap_or(logo));
    gb.vram
        .write_tiles(V_TITLE_LOGO2 + 16 + 5, gamefreak.get(..9).unwrap_or(gamefreak));
    let (first, second) = intro
        .pokemon_logo
        .split_at(LOGO_FIRST_CHUNK.min(intro.pokemon_logo.len()));
    gb.vram.write_tiles(V_CHARS1, first); // vTitleLogo
    gb.vram
        .write_tiles(V_TITLE_LOGO2, second.get(..0x10).unwrap_or(second));
    gb.vram.write_tiles(V_CHARS2 + 0x60, &intro.version);
    clear_both_bg_maps(gb);
    let mut tile = 0x80_u8;
    for row in 1..7 {
        for column in 2..18 {
            gb.wram.set_tile(column, row, tile);
            tile = tile.wrapping_add(1);
        }
    }
    for (column, tile) in (2..18).zip(0x31_u8..) {
        gb.wram.set_tile(column, 7, tile);
    }
    draw_player_character(gb);
    gb.wram.shadow_oam[10 * 4] = 0x74; // Poké Ball w ręce: Y wpisu wShadowOAMSprite10
    for (column, tile) in (2..).zip(&intro.title_copyright_tiles) {
        gb.wram.set_tile(column, 17, *tile);
    }
    save_screen_tiles_to_buffer2(gb);
    load_screen_tiles_from_buffer2(gb);
    enable_lcd(gb);
    let starter = intro.starters[0];
    gb.wram.options_text_speed_cursor_x = starter; // wTitleMonSpecies
    load_title_mon_sprite(gb, starter).await;
    title_screen_copy_tile_map_to_vram(gb, 0x9B).await; // HIGH(vBGMap0 + $300)
    save_screen_tiles_to_buffer1(gb);
    gb.hram.wy = 0x40;
    load_screen_tiles_from_buffer2(gb);
    title_screen_copy_tile_map_to_vram(gb, 0x98).await;
    run_palette_command(gb);
    gb_pal_normal(gb);
    gb.io.obp0 = 0b1110_0100;

    for &(d, e) in &intro.logo_y_scrolls {
        for _ in 0..e {
            delay_frame(gb).await;
            gb.hram.scy = gb.hram.scy.wrapping_add(d);
        }
    }
    load_screen_tiles_from_buffer1(gb);
    delay_frames(gb, 36).await;

    print_game_version_on_title_screen(gb).await?;
    gb.hram.wy = 144; // SCREEN_HEIGHT_PX
    let mut d = 144_u8;
    loop {
        if d != 144 {
            vblank_interrupt(gb).await; // następna linia 64 jest już w kolejnej klatce
        }
        scroll_between(gb, d, VERSION_TOP); // ScrollTitleScreenGameVersion
        scroll_between(gb, 0, VERSION_BOTTOM);
        d = d.wrapping_add(4);
        if d == 0 {
            break;
        }
    }
    title_screen_copy_tile_map_to_vram(gb, 0x9C).await; // HIGH(vBGMap1)
    load_screen_tiles_from_buffer2(gb);
    print_game_version_on_title_screen(gb).await?;
    delay3(gb).await;
    for _ in 0..WHOOSH_FRAMES {
        vblank_interrupt(gb).await; // WaitForSoundToFinish (SFX_INTRO_WHOOSH)
    }
    // wUnusedFlag = 0 ($CC5B, bajt bez znaczenia dla gry — poza modelem)

    loop {
        if check_for_user_interruption(gb, 200).await? {
            break;
        }
        title_screen_scroll_in_mon(gb).await;
        if check_for_user_interruption(gb, 1).await? {
            break;
        }
        title_screen_animate_ball_if_starter_out(gb).await;
        title_screen_pick_new_mon(gb).await;
    }
    play_cry(gb, gb.wram.options_text_speed_cursor_x).await;
    gb_pal_white_out_with_delay3(gb).await;
    clear_sprites(gb);
    gb.hram.wy = 0;
    gb.hram.auto_bg_transfer_enabled = 1;
    clear_screen(gb).await;
    title_screen_copy_tile_map_to_vram(gb, 0x98).await;
    title_screen_copy_tile_map_to_vram(gb, 0x9C).await;
    delay3(gb).await;
    load_gb_pal(gb);
    // UP+SELECT+B → DoClearSaveDialogue (R34); `_DEBUG` + SELECT → DebugMenu (tylko wersja debug).
    Ok(())
}

/// Losuje innego Pokémona z `TitleMons` i wysuwa obecnego w lewo.
///
/// # Źródło asm
/// `engine/movie/title.asm` → `TitleScreenPickNewMon` (`TitleScreenCopyTileMapToVRAM(vBGMap0)`, `.loop`: `Random`
/// & $F aż do innego gatunku, `LoadTitleMonSprite`, `hWY = $90`, `TitleScroll` z `d = 1`).
async fn title_screen_pick_new_mon(gb: &mut Gb) {
    title_screen_copy_tile_map_to_vram(gb, 0x98).await;
    let species = loop {
        // Przed `call Random` flaga C = 0 (`and a` w `DelayFrame`, potem `cp [hl]` z równością).
        let index = usize::from(random(gb, false) & 0x0F);
        let candidate = gb.data.intro.title_mons.get(index).copied().unwrap_or(0);
        if candidate != gb.wram.options_text_speed_cursor_x {
            break candidate;
        }
    };
    gb.wram.options_text_speed_cursor_x = species;
    load_title_mon_sprite(gb, species).await;
    gb.hram.wy = 0x90;
    title_scroll(gb, 1).await;
}

/// Wsuwa Pokémona z prawej i pokazuje okno od góry (`hWY = 0`).
///
/// # Źródło asm
/// `engine/movie/title.asm` → `TitleScreenScrollInMon` (`TitleScroll` z `d = 0`).
async fn title_screen_scroll_in_mon(gb: &mut Gb) {
    title_scroll(gb, 0).await;
    gb.hram.wy = 0;
}

/// Grafika Reda z ekranu tytułowego do `vSprites` i 35 wpisów OAM (7 wierszy × 5 kafelków od (Y $60, X $5A)).
///
/// # Źródło asm
/// `engine/movie/title.asm` → `DrawPlayerCharacter` (`FarCopyData2`, `ClearSprites`, `wPlayerCharacterOAMTile`).
fn draw_player_character(gb: &mut Gb) {
    let player = gb.data.intro.player.clone();
    gb.vram.write_tiles(0, &player);
    clear_sprites(gb);
    gb.wram.options_text_speed_cursor_x = 0; // wPlayerCharacterOAMTile
    let mut slot = 0_usize;
    let mut y = 0x60_u8;
    for _ in 0..7 {
        let mut x = 0x5A_u8;
        for _ in 0..5 {
            let tile = gb.wram.options_text_speed_cursor_x;
            if let Some(entry) = gb.wram.shadow_oam.as_chunks_mut::<4>().0.get_mut(slot) {
                entry[0] = y;
                entry[1] = x;
                entry[2] = tile;
            }
            x = x.wrapping_add(8);
            gb.wram.options_text_speed_cursor_x = tile.wrapping_add(1);
            slot += 1;
        }
        y = y.wrapping_add(8);
    }
}

/// Wypełnia obie mapy tła spacjami.
///
/// # Źródło asm
/// `engine/movie/title.asm` → `ClearBothBGMaps` (`2 * TILEMAP_AREA` bajtów `' '`).
fn clear_both_bg_maps(gb: &mut Gb) {
    gb.vram.bg_map0.fill(ch::SPACE);
    gb.vram.bg_map1.fill(ch::SPACE);
}

/// Pokémon z ekranu tytułowego: obrazek do `vFrontPic` i kafelki od (5, 10).
///
/// # Źródło asm
/// `engine/movie/title.asm` → `LoadTitleMonSprite` (`wCurPartySpecies`, `wCurSpecies`, `hlcoord 5, 10`,
/// `GetMonHeader`, `LoadFrontSpriteByMonIndex`).
///
/// # Uproszczenia
/// `GetMonHeader` (`wMonHeader`) nie jest modelowany — wymiary obrazka pochodzą z PNG.
async fn load_title_mon_sprite(gb: &mut Gb, species: u8) {
    gb.wram.cur_party_species = species;
    gb.wram.cur_species = species;
    load_front_sprite_by_mon_index(gb, coord(5, 10)).await;
}

/// Ustawia mapę docelową `AutoBgMapTransfer` (`hAutoBGTransferDest + 1 = a`) i czeka 3 klatki.
///
/// # Źródło asm
/// `engine/movie/title.asm` → `TitleScreenCopyTileMapToVRAM` (`jp Delay3`).
async fn title_screen_copy_tile_map_to_vram(gb: &mut Gb, a: u8) {
    gb.hram.auto_bg_transfer_dest = (gb.hram.auto_bg_transfer_dest & 0x00FF) | (u16::from(a) << 8);
    delay3(gb).await;
}

/// Napis „Red Version” (kafelki z `Version_GFX`) od (7, 8).
///
/// # Źródło asm
/// `engine/movie/title.asm` → `PrintGameVersionOnTitleScreen` (`VersionOnTitleScreenText`).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`] (nie występuje).
async fn print_game_version_on_title_screen(gb: &mut Gb) -> GameResult {
    let text = gb.data.intro.version_text.clone();
    place_string(gb, bytes(&text), coord(7, 8)).await?;
    Ok(())
}
