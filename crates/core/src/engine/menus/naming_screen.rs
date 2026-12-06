//! `engine/menus/naming_screen.asm`: ekran wpisywania imienia gracza i rywala (`DisplayNamingScreen`, ETAP R7b).

use std::rc::Rc;

use crate::engine::gfx::mon_icons::{
    animate_party_mon_force_speed1, load_mon_party_sprite_gfx, write_mon_party_sprite_oam_by_species,
};
use crate::exec::GameResult;
use crate::home::clear_sprites::clear_sprites;
use crate::home::copy2::{clear_screen, copy_video_data_double};
use crate::home::joypad2::joypad_low_sensitivity;
use crate::home::load_font::{load_hp_bar_and_status_tile_patterns, load_text_box_tile_patterns};
use crate::home::names::get_mon_name;
use crate::home::palettes::{delay3, gb_pal_normal, gb_pal_white_out_with_delay3, run_palette_command};
use crate::home::text::{Src, clear_screen_area, coord, peek, place_string, poke, text_box_border};
use crate::home::update_sprites::update_sprites;
use crate::home::window::{erase_menu_cursor, place_menu_cursor};
use crate::hw::{
    BIT_NO_TEXT_DELAY, NAME_LENGTH, NAME_MON_SCREEN, PAD_A, PAD_B, PAD_DOWN, PAD_LEFT, PAD_RIGHT, PAD_SELECT,
    PAD_START, PAD_UP, PLAYER_NAME_LENGTH, ch,
};
use crate::mem::{Gb, V_CHARS1};

/// Kafelek podkreślenia (`$76`) i podniesionego podkreślenia (`$77`) pod wpisywanym imieniem.
const UNDERSCORE: u8 = 0x76;
/// Patrz [`UNDERSCORE`].
const RAISED_UNDERSCORE: u8 = 0x77;
/// Kolumna i wiersz pola „ED” (`wTopMenuItemX = $11`, `wCurrentMenuItem = 5`).
const ED_COLUMN: u8 = 0x11;
/// Patrz [`ED_COLUMN`].
const ED_ROW: u8 = 5;
/// Wiersz przełącznika wielkości liter.
const CASE_ROW: u8 = 6;

/// Dokąd trafia imię zatwierdzone na ekranie (`hl` przy `DisplayNamingScreen`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamingTarget {
    /// `wPlayerName`.
    PlayerName,
    /// `wRivalName`.
    RivalName,
    /// Przezwisko Pokémona pod adresem GB (`wPartyMonNicks` + n × `NAME_LENGTH`).
    Address(u16),
}

/// Gdzie wraca pętla po przycisku (`.namingScreenButtonFunctions`: adres powrotu).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Return {
    /// `.dPadReturnPoint`: tylko kursor.
    DPad,
    /// `.ABStartReturnPoint`: zatwierdzenie albo imię i podkreślenia.
    AbStart,
    /// `.selectReturnPoint`: alfabet od nowa.
    Select,
}

/// Napis z `charmap` jako źródło dla `PlaceString`.
fn fixed(gb: &Gb, text: &str) -> Src {
    Src::Bytes(Rc::from(gb.data.text.encode(text).unwrap_or_default()), 0)
}

/// Ekran wpisywania imienia: alfabet, kursor, litery do `wStringBuffer`; START albo ED zatwierdza i kopiuje
/// 11 bajtów do `target`.
///
/// # Źródło asm
/// `engine/menus/naming_screen.asm` → `DisplayNamingScreen` (`BIT_NO_TEXT_DELAY`, `GBPalWhiteOutWithDelay3`,
/// `ClearScreen`, `UpdateSprites`, `RunPaletteCommand`, `LoadHpBarAndStatusTilePatterns`, `LoadEDTile`,
/// `LoadMonPartySpriteGfx`, ramka (0, 4) 18×9, `PrintNamingText`, menu: Y = 3, X = 1, pozycja 1, wszystkie
/// przyciski, `wMaxMenuItem = 7`; `wStringBuffer = "@"`, `wNamingScreenSubmitName = wAlphabetCase = 0`,
/// `wAnimCounter = 0`; `.selectReturnPoint` (`PrintAlphabet`, `GBPalNormal`), `.ABStartReturnPoint`
/// (`PrintNicknameAndUnderscores`), `.dPadReturnPoint` (`PlaceMenuCursor`), `.inputLoop`
/// (`AnimatePartyMon_ForceSpeed1`, `JoypadLowSensitivity`, przycisk od bitu 7), `.submitNickname`: w walce
/// `LoadHudTilePatterns`, poza walką `LoadTextBoxTilePatterns`).
///
/// # Zgodność ze sprzętem
/// Przyciski sprawdzane od DOWN do A — przy kilku naraz liczy się pierwszy z tej kolejności. Pętla trwa klatkę
/// (`DelayFrame` w animacji ikony).
///
/// # Uproszczenia
/// Znaki dakuten/handakuten (tylko w wersji japońskiej) i HUD walki (`LoadHudTilePatterns`) — etapy walk; dźwięk `SFX_PRESS_AB` pominięty.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn display_naming_screen(gb: &mut Gb, target: NamingTarget) -> GameResult {
    gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
    gb_pal_white_out_with_delay3(gb).await;
    clear_screen(gb).await;
    update_sprites(gb);
    run_palette_command(gb);
    load_hp_bar_and_status_tile_patterns(gb).await;
    load_ed_tile(gb).await;
    load_mon_party_sprite_gfx(gb).await;
    text_box_border(gb, coord(0, 4), 9, 18);
    print_naming_text(gb).await?;
    gb.wram.top_menu_item_y = 3;
    gb.wram.top_menu_item_x = 1;
    gb.wram.last_menu_item = 1;
    gb.wram.current_menu_item = 1;
    gb.wram.menu_watched_keys = 0xFF;
    gb.wram.max_menu_item = 7;
    gb.wram.string_buffer[0] = ch::TERMINATOR;
    gb.wram.naming_screen_submit_name = 0;
    gb.wram.alphabet_case = 0;
    gb.wram.anim_counter = 0;
    let mut next = Return::Select;
    loop {
        if next == Return::Select {
            print_alphabet(gb).await?;
            gb_pal_normal(gb);
            next = Return::AbStart;
        }
        if next == Return::AbStart {
            if gb.wram.naming_screen_submit_name != 0 {
                break;
            }
            print_nickname_and_underscores(gb).await?;
        }
        place_menu_cursor(gb);
        // `.inputLoop`
        let pressed = loop {
            let item = gb.wram.current_menu_item;
            animate_party_mon_force_speed1(gb).await;
            gb.wram.current_menu_item = item;
            joypad_low_sensitivity(gb).await?;
            if gb.hram.joy_pressed != 0 {
                break gb.hram.joy_pressed;
            }
        };
        next = handle_button(gb, pressed);
    }
    // `.submitNickname`
    let name = gb.wram.string_buffer;
    match target {
        NamingTarget::PlayerName | NamingTarget::RivalName => {
            let dest = if target == NamingTarget::PlayerName {
                &mut gb.wram.player_name
            } else {
                &mut gb.wram.rival_name
            };
            for (slot, byte) in dest.iter_mut().zip(name).take(usize::from(NAME_LENGTH)) {
                *slot = byte;
            }
        }
        NamingTarget::Address(address) => {
            for (i, byte) in (0..u16::from(NAME_LENGTH)).zip(name) {
                gb.write_address(address.wrapping_add(i), byte);
            }
        }
    }
    gb_pal_white_out_with_delay3(gb).await;
    clear_screen(gb).await;
    clear_sprites(gb);
    run_palette_command(gb); // RunDefaultPaletteCommand
    gb_pal_normal(gb);
    gb.wram.anim_counter = 0;
    gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
    if gb.wram.is_in_battle == 0 {
        load_text_box_tile_patterns(gb).await;
    } else {
        // Przezwisko złapanego Pokémona (ETAP R21).
        crate::engine::battle::core::load_hud_tile_patterns(gb).await;
    }
    Ok(())
}

/// Obsługa jednego przycisku z `.namingScreenButtonFunctions`; zwraca miejsce powrotu.
fn handle_button(gb: &mut Gb, pressed: u8) -> Return {
    for button in [
        PAD_DOWN, PAD_UP, PAD_LEFT, PAD_RIGHT, PAD_START, PAD_SELECT, PAD_B, PAD_A,
    ] {
        if pressed & button == 0 {
            continue;
        }
        return match button {
            PAD_DOWN => {
                pressed_down(gb);
                Return::DPad
            }
            PAD_UP => {
                pressed_up(gb);
                Return::DPad
            }
            PAD_LEFT => {
                pressed_left(gb);
                Return::DPad
            }
            PAD_RIGHT => {
                pressed_right(gb);
                Return::DPad
            }
            PAD_START => {
                gb.wram.naming_screen_submit_name = 1;
                Return::AbStart
            }
            PAD_SELECT => {
                gb.wram.alphabet_case ^= 1;
                Return::Select
            }
            PAD_B => {
                pressed_b(gb);
                Return::AbStart
            }
            _ => pressed_a(gb),
        };
    }
    Return::DPad
}

/// `.pressedA`: ED zatwierdza, przełącznik zmienia wielkość liter, inaczej litera pod kursorem trafia do imienia.
fn pressed_a(gb: &mut Gb) -> Return {
    if gb.wram.current_menu_item == ED_ROW && gb.wram.top_menu_item_x == ED_COLUMN {
        gb.wram.naming_screen_submit_name = 1; // .pressedStart
        return Return::AbStart;
    }
    if gb.wram.current_menu_item == CASE_ROW && gb.wram.top_menu_item_x == 1 {
        gb.wram.alphabet_case ^= 1; // .pressedA_changedCase
        return Return::Select;
    }
    let letter = peek(gb, gb.wram.menu_cursor_location.wrapping_add(1));
    gb.wram.naming_screen_letter = letter;
    let length = calc_string_length(gb);
    let limit = if gb.wram.naming_screen_type >= NAME_MON_SCREEN {
        NAME_LENGTH - 1
    } else {
        PLAYER_NAME_LENGTH - 1
    };
    if usize::from(gb.wram.naming_screen_name_length) < usize::from(limit) {
        // `.addLetter`
        if let Some(slot) = gb.wram.string_buffer.get_mut(length) {
            *slot = letter;
        }
        if let Some(slot) = gb.wram.string_buffer.get_mut(length + 1) {
            *slot = ch::TERMINATOR;
        }
    }
    Return::AbStart
}

/// `.pressedB`: usuwa ostatnią literę.
fn pressed_b(gb: &mut Gb) {
    if gb.wram.naming_screen_name_length == 0 {
        return;
    }
    let length = calc_string_length(gb);
    if let Some(slot) = length
        .checked_sub(1)
        .and_then(|i| gb.wram.string_buffer.get_mut(i))
    {
        *slot = ch::TERMINATOR;
    }
}

/// `.pressedRight`: kolumna o 2 w prawo, z zawinięciem (nie w wierszu przełącznika).
fn pressed_right(gb: &mut Gb) {
    if gb.wram.current_menu_item == CASE_ROW {
        return;
    }
    let x = if gb.wram.top_menu_item_x == ED_COLUMN {
        1
    } else {
        gb.wram.top_menu_item_x.wrapping_add(2)
    };
    done(gb, x);
}

/// `.pressedLeft`: kolumna o 2 w lewo, z zawinięciem (nie w wierszu przełącznika).
fn pressed_left(gb: &mut Gb) {
    if gb.wram.current_menu_item == CASE_ROW {
        return;
    }
    let x = gb.wram.top_menu_item_x.wrapping_sub(1);
    done(gb, if x == 0 { ED_COLUMN } else { x.wrapping_sub(1) });
}

/// `.pressedUp`: wiersz wyżej; z pierwszego na przełącznik (kolumna 1).
fn pressed_up(gb: &mut Gb) {
    gb.wram.current_menu_item = gb.wram.current_menu_item.wrapping_sub(1);
    if gb.wram.current_menu_item != 0 {
        return;
    }
    gb.wram.current_menu_item = CASE_ROW;
    done(gb, 1);
}

/// `.pressedDown`: wiersz niżej; z przełącznika na pierwszy, na przełącznik zawsze kolumna 1.
fn pressed_down(gb: &mut Gb) {
    gb.wram.current_menu_item = gb.wram.current_menu_item.wrapping_add(1);
    if gb.wram.current_menu_item == CASE_ROW + 1 {
        gb.wram.current_menu_item = 1;
        done(gb, 1);
    } else if gb.wram.current_menu_item == CASE_ROW {
        done(gb, 1);
    }
}

/// `.done`: nowa kolumna kursora i `EraseMenuCursor`.
fn done(gb: &mut Gb, x: u8) {
    gb.wram.top_menu_item_x = x;
    erase_menu_cursor(gb);
}

/// Kopiuje kafelek „ED” do `vFont` $70 (kafelek $F0).
///
/// # Źródło asm
/// `engine/menus/naming_screen.asm` → `LoadEDTile` (`CopyVideoDataDouble`, 1 kafelek; błąd z bankiem `"Home"` nic
/// nie zmienia).
async fn load_ed_tile(gb: &mut Gb) {
    if let Some(tile) = gb.data.oak_speech.ed_tile.first().copied() {
        copy_video_data_double(gb, V_CHARS1 + 0x70, tile).await;
    }
}

/// Alfabet 5 × 9 liter (co drugą kolumnę, co drugi wiersz od (2, 5)) i napis przełącznika pod nim.
///
/// # Źródło asm
/// `engine/menus/naming_screen.asm` → `PrintAlphabet` (`hAutoBGTransferEnabled = 0`, `LowerCaseAlphabet` przy
/// `wAlphabetCase` ≠ 0, `PlaceString` reszty, `hAutoBGTransferEnabled = 1`, `Delay3`);
/// `data/text/alphabets.asm`.
async fn print_alphabet(gb: &mut Gb) -> GameResult {
    gb.hram.auto_bg_transfer_enabled = 0;
    let index = usize::from(gb.wram.alphabet_case != 0);
    let text = gb
        .data
        .oak_speech
        .alphabets
        .get(index)
        .cloned()
        .unwrap_or_default();
    let bytes = gb.data.text.encode(&text).unwrap_or_default();
    let mut hl = coord(2, 5);
    let mut letters = bytes.iter();
    for _ in 0..5 {
        for _ in 0..9 {
            poke(gb, hl, letters.next().copied().unwrap_or(ch::TERMINATOR));
            hl = hl.wrapping_add(2);
        }
        hl = hl.wrapping_add(20 + 2);
    }
    let rest: Vec<u8> = letters.copied().collect();
    place_string(gb, Src::Bytes(Rc::from(rest), 0), hl).await?;
    gb.hram.auto_bg_transfer_enabled = 1;
    delay3(gb).await;
    Ok(())
}

/// Wpisywane imię od (10, 2) i podkreślenia pod nim; przy pełnym imieniu kursor skacze na ED.
///
/// # Źródło asm
/// `engine/menus/naming_screen.asm` → `PrintNicknameAndUnderscores` (`CalcStringLength` →
/// `wNamingScreenNameLength`, `ClearScreenArea` (10, 2) 1×10, `PlaceString`, 7 kafelków `$76` od (10, 3);
/// przy 7 literach `EraseMenuCursor`, X = $11, pozycja 5 i podniesione podkreślenie pod ostatnią literą,
/// inaczej pod następną).
async fn print_nickname_and_underscores(gb: &mut Gb) -> GameResult {
    let length = u8::try_from(calc_string_length(gb)).unwrap_or(u8::MAX);
    gb.wram.naming_screen_name_length = length;
    clear_screen_area(gb, coord(10, 2), 1, 10);
    let name = Src::Bytes(Rc::from(gb.wram.string_buffer.to_vec()), 0);
    place_string(gb, name, coord(10, 2)).await?;
    let mon = gb.wram.naming_screen_type >= NAME_MON_SCREEN;
    let max = if mon {
        NAME_LENGTH - 1
    } else {
        PLAYER_NAME_LENGTH - 1
    };
    for i in 0..u16::from(max) {
        poke(gb, coord(10, 3).wrapping_add(i), UNDERSCORE);
    }
    let raised = if length == max {
        erase_menu_cursor(gb);
        gb.wram.top_menu_item_x = ED_COLUMN;
        gb.wram.current_menu_item = ED_ROW;
        max - 1
    } else {
        length
    };
    poke(
        gb,
        coord(10, 3).wrapping_add(u16::from(raised)),
        RAISED_UNDERSCORE,
    );
    Ok(())
}

/// Długość napisu w `wStringBuffer` do `@`.
///
/// # Źródło asm
/// `engine/menus/naming_screen.asm` → `CalcStringLength`.
fn calc_string_length(gb: &Gb) -> usize {
    gb.wram
        .string_buffer
        .iter()
        .position(|b| *b == ch::TERMINATOR)
        .unwrap_or(gb.wram.string_buffer.len())
}

/// „YOUR NAME?” albo „RIVAL's NAME?” od (0, 1); przy przezwisku ikona, nazwa gatunku w (4, 1) i „NICKNAME?”
/// w (1, 3).
///
/// # Źródło asm
/// `engine/menus/naming_screen.asm` → `PrintNamingText` (`YourTextString` / `RivalsTextString`, potem
/// `NameTextString` za pierwszym napisem; przy `NAME_MON_SCREEN` `wMonPartySpriteSpecies`,
/// `WriteMonPartySpriteOAMBySpecies`, `GetMonName`, kafelek `'の'` za nazwą, `NicknameTextString`).
async fn print_naming_text(gb: &mut Gb) -> GameResult {
    if gb.wram.naming_screen_type >= NAME_MON_SCREEN {
        let species = gb.wram.cur_party_species;
        gb.write_symbol("wMonPartySpriteSpecies", species);
        write_mon_party_sprite_oam_by_species(gb, species);
        gb.wram.pokedex_num = species; // wNamedObjectIndex
        get_mon_name(gb);
        let name_buffer = Gb::address_of("wNameBuffer").unwrap_or(0xCD6D);
        let placed = place_string(gb, Src::Ram(name_buffer), coord(4, 1)).await?;
        poke(gb, placed.bc.wrapping_add(1), 0xC9); // 'の' — pusty kafelek w wersji angielskiej
        let src = fixed(gb, "NICKNAME?@");
        place_string(gb, src, coord(1, 3)).await?;
        return Ok(());
    }
    let first = if gb.wram.naming_screen_type == 0 {
        "YOUR @"
    } else {
        "RIVAL's @"
    };
    let src = fixed(gb, first);
    let placed = place_string(gb, src, coord(0, 1)).await?;
    let src = fixed(gb, "NAME?@");
    place_string(gb, src, placed.bc).await?;
    Ok(())
}

/// Pyta o przezwisko gatunku `wCurPartySpecies` (menu YES/NO); przy YES ekran wpisywania, a puste przezwisko albo
/// NO zostawia nazwę gatunku pod `dest`.
///
/// # Źródło asm
/// `engine/menus/naming_screen.asm` → `AskName` (`SaveScreenTilesToBuffer1`, `ClearScreenArea` górnego rogu
/// w walce z dzikim Pokémonem, `GetMonName`,
/// `DoYouWantToNicknameText`, `TWO_OPTION_MENU` w (14, 7), przy YES `wUpdateSpritesEnabled = 0`,
/// `DisplayNamingScreen` z `NAME_MON_SCREEN`, `ReloadMapSpriteTilePatterns`, `LoadScreenTilesFromBuffer1`;
/// `.declinedNickname`: kopia `wNameBuffer`).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn ask_name(gb: &mut Gb, dest: u16) -> GameResult {
    crate::home::copy2::save_screen_tiles_to_buffer1(gb);
    if gb.wram.is_in_battle == 1 {
        crate::home::text::clear_screen_area(gb, coord(0, 0), 4, 11);
    }
    gb.wram.pokedex_num = gb.wram.cur_party_species; // wNamedObjectIndex
    get_mon_name(gb);
    if let Some(text) = gb.data.text.index("_DoYouWantToNicknameText") {
        let [lo, hi] = text.to_le_bytes();
        let far = Src::Bytes(Rc::from(vec![0x17, lo, hi, 0x00, 0x50]), 0);
        crate::home::text::print_text(gb, far).await?;
    }
    gb.wram.text_box_id = 0x14; // TWO_OPTION_MENU
    let declined = crate::home::yes_no::display_two_option_menu(gb, coord(14, 7), 8, 15).await?;
    let mut keep_species_name = declined;
    if !declined {
        let saved = gb.wram.update_sprites_enabled;
        gb.wram.update_sprites_enabled = 0;
        gb.wram.naming_screen_type = NAME_MON_SCREEN;
        display_naming_screen(gb, NamingTarget::Address(dest)).await?;
        if gb.wram.is_in_battle == 0 {
            crate::home::reload_sprites::reload_map_sprite_tile_patterns(gb).await;
        }
        crate::home::copy2::load_screen_tiles_from_buffer1(gb);
        gb.wram.update_sprites_enabled = saved;
        keep_species_name = gb.wram.string_buffer[0] == ch::TERMINATOR;
    }
    if keep_species_name {
        let name = gb.wram.name_buffer;
        for (i, byte) in (0..u16::from(NAME_LENGTH)).zip(name) {
            gb.write_address(dest.wrapping_add(i), byte);
        }
    }
    Ok(())
}
