//! `engine/movie/oak_speech/oak_speech2.asm`: wybór imion gracza i rywala, przesuwanie obrazka (ETAP R7b).

use std::rc::Rc;

use crate::engine::menus::naming_screen::{NamingTarget, display_naming_screen};
use crate::engine::movie::oak_speech::oak_speech::{far_text, intro_display_pic_centered_or_upper_right};
use crate::exec::GameResult;
use crate::home::copy2::clear_screen;
use crate::home::delay::delay_frames;
use crate::home::palettes::delay3;
use crate::home::text::{
    Src, clear_screen_area, coord, peek, place_string, poke, print_text, text_box_border,
};
use crate::home::update_sprites::update_sprites;
use crate::home::window::handle_menu_input;
use crate::hw::{NAME_LENGTH, NAME_PLAYER_SCREEN, NAME_RIVAL_SCREEN, PAD_A, ch};
use crate::mem::Gb;

/// Długość kopii `GetDefaultName` (`NAME_BUFFER_LENGTH`).
const NAME_BUFFER_LENGTH: usize = 20;

/// Czyje imię wybiera gracz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Who {
    /// Gracz (`wPlayerName`, `RedPicFront`, `YourNameIsText`).
    Player,
    /// Rywal (`wRivalName`, `Rival1Pic`, `HisNameIsText`).
    Rival,
}

/// Wybór imienia gracza: lista (NEW NAME, RED, ASH, JACK) albo ekran wpisywania, potem „Right! So your name is…”.
///
/// # Źródło asm
/// `engine/movie/oak_speech/oak_speech2.asm` → `ChoosePlayerName` (`OakSpeechSlidePicRight`,
/// `DisplayIntroNameTextBox` z `DefaultNamesPlayer`; imię z listy: `GetDefaultName`, `OakSpeechSlidePicLeft`;
/// NEW NAME: `DisplayNamingScreen` aż imię nie jest puste, `ClearScreen`, `Delay3`, `RedPicFront` na środku;
/// `YourNameIsText`).
///
/// # Uproszczenia
/// Brak.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn choose_player_name(gb: &mut Gb) -> GameResult {
    choose_name(gb, Who::Player).await
}

/// Wybór imienia rywala: lista (NEW NAME, BLUE, GARY, JOHN) albo ekran wpisywania, potem „…His name is…”.
///
/// # Źródło asm
/// `engine/movie/oak_speech/oak_speech2.asm` → `ChooseRivalName` (jak `ChoosePlayerName`: `DefaultNamesRival`,
/// `NAME_RIVAL_SCREEN`, `Rival1Pic`, `HisNameIsText`).
///
/// # Uproszczenia
/// Brak.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn choose_rival_name(gb: &mut Gb) -> GameResult {
    choose_name(gb, Who::Rival).await
}

/// Wspólna część `ChoosePlayerName` i `ChooseRivalName`.
async fn choose_name(gb: &mut Gb, who: Who) -> GameResult {
    oak_speech_slide_pic_right(gb).await;
    let names = match who {
        Who::Player => gb.data.oak_speech.player_names.clone(),
        Who::Rival => gb.data.oak_speech.rival_names.clone(),
    };
    display_intro_name_text_box(gb, &names.join("<NEXT>")).await?;
    let item = gb.wram.current_menu_item;
    if item == 0 {
        loop {
            gb.wram.naming_screen_type = match who {
                Who::Player => NAME_PLAYER_SCREEN,
                Who::Rival => NAME_RIVAL_SCREEN,
            };
            let target = match who {
                Who::Player => NamingTarget::PlayerName,
                Who::Rival => NamingTarget::RivalName,
            };
            display_naming_screen(gb, target).await?;
            if gb.wram.string_buffer[0] != ch::TERMINATOR {
                break;
            }
        }
        clear_screen(gb).await;
        delay3(gb).await;
        let pic = match who {
            Who::Player => "RedPicFront",
            Who::Rival => "Rival1Pic",
        };
        // `c` = 0 po `Delay3` (`DelayFrames` kończy na zerze) — obrazek na środku.
        intro_display_pic_centered_or_upper_right(gb, pic, false).await;
    } else {
        get_default_name(gb, who, item);
        oak_speech_slide_pic_left(gb, who).await;
    }
    let text = match who {
        Who::Player => "_YourNameIsText",
        Who::Rival => "_HisNameIsText",
    };
    print_text(gb, far_text(gb, &[text])).await
}

/// Zapisuje 11 bajtów imienia (`CopyData` `NAME_LENGTH`) do `wPlayerName` albo `wRivalName`.
fn store_name(gb: &mut Gb, who: Who, name: &[u8]) {
    let target = match who {
        Who::Player => &mut gb.wram.player_name,
        Who::Rival => &mut gb.wram.rival_name,
    };
    for (slot, byte) in target.iter_mut().zip(name).take(usize::from(NAME_LENGTH)) {
        *slot = *byte;
    }
}

/// Bajty list imion tak, jak leżą w ROM-ie: `DefaultNamesPlayerList`, `DefaultNamesRivalList`, `LinkMenuEmptyText`;
/// drugi wynik — przesunięcie listy rywala.
fn name_lists_rom(gb: &Gb) -> (Vec<u8>, usize) {
    let data = &gb.data.oak_speech;
    let encode = |names: &[String]| {
        let text = names.iter().fold(String::new(), |mut text, name| {
            text.push_str(name);
            text.push('@');
            text
        });
        gb.data.text.encode(&text).unwrap_or_default()
    };
    let mut rom = encode(&data.player_names);
    let rival_offset = rom.len();
    rom.extend(encode(&data.rival_names));
    rom.push(ch::TERMINATOR); // LinkMenuEmptyText (`text_end`)
    (rom, rival_offset)
}

/// Kopiuje imię numer `a` z listy (20 bajtów od jego początku) do `wNameBuffer`.
///
/// # Źródło asm
/// `engine/movie/oak_speech/oak_speech2.asm` → `GetDefaultName` (szukanie `a`-tego napisu do `@`, `CopyData`
/// `NAME_BUFFER_LENGTH` bajtów); listy z `data/player/names_list.asm`.
///
/// # Zgodność ze sprzętem
/// Kopia obejmuje 20 bajtów, więc za imieniem trafiają do bufora następne imiona z ROM-u (jak w oryginale).
///
/// # Uproszczenia
/// Za `LinkMenuEmptyText` port ma zera zamiast dalszych bajtów kodu (nikt ich nie czyta, imię kończy `@`).
fn get_default_name(gb: &mut Gb, who: Who, a: u8) {
    let (rom, rival_offset) = name_lists_rom(gb);
    let list = rom
        .get(if who == Who::Rival { rival_offset } else { 0 }..)
        .unwrap_or(&[]);
    let mut start = 0;
    for _ in 0..a {
        start = list
            .iter()
            .skip(start)
            .position(|b| *b == ch::TERMINATOR)
            .map_or(list.len(), |p| start + p + 1);
    }
    let bytes = list.get(start..).unwrap_or(&[]);
    for (slot, byte) in gb
        .wram
        .name_buffer
        .iter_mut()
        .zip(bytes.iter().chain(std::iter::repeat(&0)))
        .take(NAME_BUFFER_LENGTH)
    {
        *slot = *byte;
    }
}

/// Ramka „NAME” z listą imion `names` (napis `charmap` z `<NEXT>`) i menu z samym A.
///
/// # Źródło asm
/// `engine/movie/oak_speech/oak_speech2.asm` → `DisplayIntroNameTextBox` (`TextBoxBorder` (0, 0) 10×9, „NAME@”
/// od (3, 0), lista od (2, 2), `UpdateSprites`, `wCurrentMenuItem = wLastMenuItem = 0`, `wTopMenuItemX = 1`,
/// `wMenuWatchedKeys = PAD_A`, `wTopMenuItemY = 2`, `wMaxMenuItem = 3`, `jp HandleMenuInput`).
///
/// # Uproszczenia
/// Brak.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
async fn display_intro_name_text_box(gb: &mut Gb, names: &str) -> GameResult {
    text_box_border(gb, coord(0, 0), 0x0A, 0x09);
    let encode = |text: &str| Src::Bytes(Rc::from(gb.data.text.encode(text).unwrap_or_default()), 0);
    let (title, list) = (encode("NAME@"), encode(&format!("{names}@")));
    place_string(gb, title, coord(3, 0)).await?;
    place_string(gb, list, coord(2, 2)).await?;
    update_sprites(gb);
    gb.wram.current_menu_item = 0;
    gb.wram.last_menu_item = 0;
    gb.wram.top_menu_item_x = 1;
    gb.wram.menu_watched_keys = PAD_A;
    gb.wram.top_menu_item_y = 2;
    gb.wram.max_menu_item = 3;
    handle_menu_input(gb).await?;
    Ok(())
}

/// Przesuwa obrazek (6 × 20 + 5 kafelków od (5, 4)) o 6 kafelków w prawo, kafelek co 3 klatki.
///
/// # Źródło asm
/// `engine/movie/oak_speech/oak_speech2.asm` → `OakSpeechSlidePicRight`, `OakSpeechSlidePicCommon`.
async fn oak_speech_slide_pic_right(gb: &mut Gb) {
    oak_speech_slide_pic_common(gb, coord(5, 4), false).await;
}

/// Czyści ramkę z listą imion, kopiuje imię z `wNameBuffer` i przesuwa obrazek o 6 kafelków w lewo.
///
/// # Źródło asm
/// `engine/movie/oak_speech/oak_speech2.asm` → `OakSpeechSlidePicLeft` (`ClearScreenArea` (0, 0) 12×11,
/// `DelayFrames(10)`, `CopyData` `NAME_LENGTH` bajtów z `wNameBuffer`, `Delay3`, `OakSpeechSlidePicCommon` od
/// (12, 4)).
async fn oak_speech_slide_pic_left(gb: &mut Gb, who: Who) {
    clear_screen_area(gb, coord(0, 0), 12, 11);
    delay_frames(gb, 10).await;
    let name = gb.wram.name_buffer;
    store_name(gb, who, &name);
    delay3(gb).await;
    oak_speech_slide_pic_common(gb, coord(12, 4), true).await;
}

/// Przesuwa obszar 6 × 20 + 5 kafelków `wTileMap` o kafelek, 6 razy, z `Delay3` po każdym kroku.
///
/// # Źródło asm
/// `engine/movie/oak_speech/oak_speech2.asm` → `OakSpeechSlidePicCommon` (`hSlideDirection`, `hSlideAmount = 6`,
/// `hSlidingRegionSize = 6 × SCREEN_WIDTH + 5`; w prawo od końca obszaru, w lewo od początku z zerem w ostatnim
/// kafelku; `hAutoBGTransferEnabled = 0` na czas kopii, potem 1 i `Delay3`).
///
/// # Uproszczenia
/// Zmienne `hSlide*` (bajty robocze HRAM) są lokalne.
async fn oak_speech_slide_pic_common(gb: &mut Gb, hl: u16, left: bool) {
    let size: u16 = 6 * 20 + 5;
    let mut start = if left { hl } else { hl.wrapping_add(size) };
    for _ in 0..6 {
        let mut at = start;
        for _ in 0..size {
            gb.hram.auto_bg_transfer_enabled = 0;
            if left {
                let tile = peek(gb, at);
                poke(gb, at.wrapping_sub(1), tile);
                at = at.wrapping_add(1);
            } else {
                let tile = peek(gb, at);
                poke(gb, at.wrapping_add(1), tile);
                at = at.wrapping_sub(1);
            }
        }
        if left {
            poke(gb, at.wrapping_sub(1), 0);
        }
        gb.hram.auto_bg_transfer_enabled = 1;
        delay3(gb).await;
        start = if left {
            start.wrapping_sub(1)
        } else {
            start.wrapping_add(1)
        };
    }
}
