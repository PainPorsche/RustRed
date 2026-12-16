//! `engine/menus/main_menu.asm`: menu główne (`MainMenu`, ETAP R7a) i menu OPTION (`DisplayOptionMenu`).

use crate::exec::GameResult;
use crate::home::copy2::clear_screen;
use crate::home::count_set_bits::count_set_bits;
use crate::home::delay::delay_frames;
use crate::home::joypad::joypad;
use crate::home::joypad2::joypad_low_sensitivity;
use crate::home::load_font::{load_font_tile_patterns, load_text_box_tile_patterns};
use crate::home::overworld::overworld_loop;
use crate::home::overworld_maps::enter_map;
use crate::home::palettes::{delay3, gb_pal_white_out_with_delay3, run_palette_command};
use crate::home::print_num::{LEADING_ZEROES, print_number};
use crate::home::reset_player_sprite::reset_player_sprite_data;
use crate::home::text::{Src, coord, place_string, poke, text_box_border};
use crate::home::update_sprites::update_sprites;
use crate::home::vblank::{delay_frame, vblank_interrupt};
use crate::home::window::handle_menu_input;
use crate::home::window::{erase_menu_cursor, place_menu_cursor, place_unfilled_arrow_menu_cursor};
use crate::hw::{
    BIT_BATTLE_ANIMATION, BIT_BATTLE_SHIFT, BIT_DEBUG_MODE, BIT_FAST_TEXT_DELAY, BIT_GAME_TIMER_COUNTING,
    BIT_LINK_CONNECTED, BIT_NO_TEXT_DELAY, PAD_A, PAD_B, PAD_DOWN, PAD_LEFT, PAD_SELECT, PAD_START, PAD_UP,
    TEXT_DELAY_FAST, TEXT_DELAY_MEDIUM, TEXT_DELAY_SLOW, ch,
};
use crate::mem::Gb;

/// `TextSpeedOptionData`: X kursora → opóźnienie liter (ostatni wpis = domyślny X).
const TEXT_SPEED_OPTION_DATA: [(u8, u8); 3] = [
    (14, TEXT_DELAY_SLOW),
    (7, TEXT_DELAY_MEDIUM),
    (1, TEXT_DELAY_FAST),
];

/// Napis OPTION, po którym przychodzi VBlank, gdy OPTION otwiera menu START (D42).
pub const OPTION_LAG_FROM_START_MENU: usize = 2;
/// To samo dla OPTION z menu głównego (D51).
const OPTION_LAG_FROM_MAIN_MENU: usize = 4;

/// Napis z `charmap` jako źródło dla `PlaceString`.
fn fixed(gb: &Gb, text: &str) -> Src {
    Src::Bytes(
        std::rc::Rc::from(gb.data.text.encode(text).unwrap_or_default()),
        0,
    )
}

/// Wybór w menu głównym.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainMenuChoice {
    /// B — powrót do ekranu tytułowego (`jp nz, DisplayTitleScreen`).
    Title,
    /// NEW GAME (`jp z, StartNewGame`).
    NewGame,
    /// CONTINUE potwierdzone A na ekranie informacji — wywołujący wchodzi na mapę ([`continue_game`]).
    Continue,
}

/// Menu główne: wczytanie zapisu z SRAM, CONTINUE / NEW GAME / OPTION (bez zapisu NEW GAME / OPTION).
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `MainMenu` (`InitOptions`, `wOptionsInitialized = 0`, `wSaveFileStatus = 1`,
/// `CheckForPlayerNameInSRAM` → `TryLoadSaveFile`, `.mainMenuLoop`: `DelayFrames(20)`, `wLinkState = 0`,
/// `wPartyAndBillsPCSavedMenuItem…` = 0, `wDefaultMap = 0`, `res BIT_LINK_CONNECTED`, `ClearScreen`,
/// `RunDefaultPaletteCommand`, `LoadTextBoxTilePatterns`, `LoadFontTilePatterns`, ramka 13×6 z `ContinueText`
/// albo `.noSaveFile`: 13×4 z `NewGameText`, `UpdateSprites`, `HandleMenuInput` z A/B/START, `DelayFrames(20)`,
/// `inc b` bez zapisu, `.choseContinue`: `DisplayContinueGameInfo`, `set BIT_CUR_MAP_LOADED_1`, `.inputLoop` (A —
/// `.pressedA`, B — znów menu), `jp StartNewGame` albo `DisplayOptionMenu` i znów pętla).
///
/// # Zgodność ze sprzętem
/// `.inputLoop` kręci się bez `DelayFrame` — tu jeden obrót na klatkę (jak `HoldTextDisplayOpen`).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn main_menu(gb: &mut Gb) -> GameResult<MainMenuChoice> {
    init_options(gb);
    gb.wram.options_initialized = 0;
    gb.wram.save_file_status = 1;
    if crate::engine::menus::save::check_for_player_name_in_sram(gb) {
        crate::engine::menus::save::try_load_save_file(gb).await?;
    }
    loop {
        delay_frames(gb, 20).await;
        gb.wram.link_state = 0;
        // `wPartyAndBillsPCSavedMenuItem`, `wBagSavedMenuItem`, `wBattleAndStartSavedMenuItem`,
        // `wPlayerMoveListIndex` — 4 bajty po kolei.
        gb.wram.party_and_bills_pc_saved_menu_item = [0; 2];
        gb.wram.battle_and_start_saved_menu_item = 0;
        gb.wram.player_move_list_index = 0;
        gb.wram.default_map = 0;
        gb.wram.status_flags4 &= !(1 << BIT_LINK_CONNECTED);
        clear_screen(gb).await;
        run_palette_command(gb);
        load_text_box_tile_patterns(gb).await;
        load_font_tile_patterns(gb).await;
        gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
        let save = gb.wram.save_file_status != 1;
        if save {
            text_box_border(gb, coord(0, 0), 6, 13);
            place_string(gb, fixed(gb, "CONTINUE<NEXT>NEW GAME<NEXT>OPTION@"), coord(2, 2)).await?;
        } else {
            text_box_border(gb, coord(0, 0), 4, 13);
            place_string(gb, fixed(gb, "NEW GAME<NEXT>OPTION@"), coord(2, 2)).await?;
        }
        gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
        update_sprites(gb);
        gb.wram.current_menu_item = 0;
        gb.wram.last_menu_item = 0;
        gb.wram.menu_joypad_poll_count = 0;
        gb.wram.top_menu_item_x = 1;
        gb.wram.top_menu_item_y = 2;
        gb.wram.menu_watched_keys = PAD_A | PAD_B | PAD_START;
        gb.wram.max_menu_item = gb.wram.save_file_status;
        let a = handle_menu_input(gb).await?;
        if a & PAD_B != 0 {
            return Ok(MainMenuChoice::Title); // jp nz, DisplayTitleScreen
        }
        delay_frames(gb, 20).await;
        // Bez zapisu numer pozycji rośnie o 1, żeby numery były takie same jak z CONTINUE.
        let mut b = gb.wram.current_menu_item;
        if gb.wram.save_file_status != 2 {
            b = b.wrapping_add(1);
        }
        match b {
            0 => {
                display_continue_game_info(gb).await;
                gb.wram.current_map_script_flags |= 1 << crate::hw::BIT_CUR_MAP_LOADED_1;
                if continue_input_loop(gb).await? {
                    return Ok(MainMenuChoice::Continue);
                }
            }
            1 => return Ok(MainMenuChoice::NewGame), // jp z, StartNewGame
            _ => {
                display_option_menu(gb, OPTION_LAG_FROM_MAIN_MENU).await?;
                gb.wram.options_initialized = 1;
            }
        }
    }
}

/// Czeka na A (`true`) albo B (`false`, powrót do menu) na ekranie informacji CONTINUE.
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `MainMenu.inputLoop` (`hJoyPressed = hJoyReleased = hJoyHeld = 0`, `Joypad`,
/// `hJoyHeld` bit A / B).
///
/// # Errors
/// Soft reset z `Joypad`.
async fn continue_input_loop(gb: &mut Gb) -> GameResult<bool> {
    loop {
        gb.hram.joy_pressed = 0;
        gb.hram.joy_released = 0;
        gb.hram.joy_held = 0;
        joypad(gb).await?;
        let held = gb.hram.joy_held;
        if held & PAD_A != 0 {
            return Ok(true);
        }
        if held & PAD_B != 0 {
            return Ok(false);
        }
        // Kolejne obroty w tej samej klatce: `hJoyLast` = stan przycisków, więc `hJoyPressed`/`hJoyReleased` = 0.
        gb.hram.joy_pressed = 0;
        gb.hram.joy_released = 0;
        gb.hram.joy_held = 0;
        joypad(gb).await?;
        delay_frame(gb).await;
    }
}

/// CONTINUE po A: wybielenie, kierunek gracza w dół, 10 klatek, (po Hall of Fame — warp do Pallet Town),
/// wejście na mapę i chodzenie (nie wraca, poza soft resetem).
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `MainMenu.pressedA` (`GBPalWhiteOutWithDelay3`, `ClearScreen`,
/// `wPlayerDirection = PLAYER_DIR_DOWN`, `DelayFrames(10)`, `wNumHoFTeams` i `wCurMap == HALL_OF_FAME` →
/// `wDestinationMap = 0`, `set BIT_FLY_OR_DUNGEON_WARP`, `PrepareForSpecialWarp`), `SpecialEnterMap`, dalej
/// `home/overworld.asm` → `EnterMap` i `OverworldLoop`.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn continue_game(gb: &mut Gb) -> GameResult {
    gb_pal_white_out_with_delay3(gb).await;
    clear_screen(gb).await;
    gb.wram.player_direction = crate::hw::PLAYER_DIR_DOWN;
    delay_frames(gb, 10).await;
    enter_saved_game(gb).await;
    overworld_loop(gb).await
}

/// `.pressedA` od `wNumHoFTeams` do `SpecialEnterMap` włącznie.
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `MainMenu.pressedA` (od `ld a, [wNumHoFTeams]`), `SpecialEnterMap`.
pub async fn enter_saved_game(gb: &mut Gb) {
    enter_saved_game_prepare(gb).await;
    enter_map(gb).await;
}

/// [`enter_saved_game`] bez `jp EnterMap` (przycisk launchera #3 wraca do pętli przez
/// [`crate::home::overworld_maps::Next::EnterMap`]).
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `MainMenu.pressedA` (od `ld a, [wNumHoFTeams]`), `SpecialEnterMap` bez
/// `jp EnterMap`.
pub async fn enter_saved_game_prepare(gb: &mut Gb) {
    if gb.r8(W_NUM_HOF_TEAMS) != 0 && gb.wram.cur_map == HALL_OF_FAME {
        gb.w8(W_DESTINATION_MAP, 0);
        gb.wram.status_flags6 |= 1 << crate::hw::BIT_FLY_OR_DUNGEON_WARP;
        crate::engine::overworld::special_warps::prepare_for_special_warp(gb).await;
    }
    special_enter_map_prepare(gb).await;
}

/// `wDestinationMap`.
const W_DESTINATION_MAP: u16 = 0xD71A;
/// `wNumHoFTeams`.
const W_NUM_HOF_TEAMS: u16 = 0xD5A2;
/// `HALL_OF_FAME` (numer mapy).
const HALL_OF_FAME: u8 = 0x76;
/// `wObtainedBadges`.
const W_OBTAINED_BADGES: u16 = 0xD356;
/// `wPokedexOwned`.
const W_POKEDEX_OWNED: u16 = 0xD2F7;
/// `wPokedexOwnedEnd - wPokedexOwned`.
const POKEDEX_OWNED_LEN: u8 = 19;
/// `wPlayTimeHours`.
const W_PLAY_TIME_HOURS: u16 = 0xDA41;
/// `wPlayTimeMinutes`.
const W_PLAY_TIME_MINUTES: u16 = 0xDA43;

/// Ekran informacji o zapisie przy CONTINUE: ramka w (4, 7), PLAYER, BADGES, `POKéDEX`, TIME, 30 klatek.
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `DisplayContinueGameInfo` (`hAutoBGTransferEnabled = 0`, `TextBoxBorder` 14×8,
/// `SaveScreenInfoText`, `wPlayerName`, `PrintNumBadges`, `PrintNumOwnedMons`, `PrintPlayTime`,
/// `hAutoBGTransferEnabled = 1`, `DelayFrames(30)`).
pub async fn display_continue_game_info(gb: &mut Gb) {
    gb.hram.auto_bg_transfer_enabled = 0;
    text_box_border(gb, coord(4, 7), 8, 14);
    save_screen_info(gb, 9).await;
    gb.hram.auto_bg_transfer_enabled = 1;
    delay_frames(gb, 30).await;
}

/// Ekran informacji przed zapisem (menu SAVE): ramka w (4, 0), PLAYER, BADGES, `POKéDEX`, TIME, 30 klatek.
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `PrintSaveScreenText` (`hAutoBGTransferEnabled = 0`, `TextBoxBorder` 14×8,
/// `LoadTextBoxTilePatterns`, `UpdateSprites`, napisy jak w `DisplayContinueGameInfo`, `DelayFrames(30)`).
///
/// # Errors
/// Bez błędów w praktyce (sygnatura jak inne procedury z napisami).
pub async fn print_save_screen_text(gb: &mut Gb) -> GameResult {
    gb.hram.auto_bg_transfer_enabled = 0;
    text_box_border(gb, coord(4, 0), 8, 14);
    load_text_box_tile_patterns(gb).await;
    update_sprites(gb);
    save_screen_info(gb, 2).await;
    gb.hram.auto_bg_transfer_enabled = 1;
    delay_frames(gb, 30).await;
    Ok(())
}

/// Napisy ekranu informacji od wiersza `y`: `SaveScreenInfoText`, imię, odznaki, złapane gatunki, czas gry.
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `SaveScreenInfoText`, `PrintNumBadges` (`CountSetBits` 1 bajtu, 2 cyfry),
/// `PrintNumOwnedMons` (19 bajtów, 3 cyfry), `PrintPlayTime` (godziny na 3 cyfrach, `$6D` = „:”, minuty
/// `LEADING_ZEROES` na 2).
async fn save_screen_info(gb: &mut Gb, y: u8) {
    let _ = place_string(
        gb,
        fixed(gb, "PLAYER<NEXT>BADGES    <NEXT>#DEX    <NEXT>TIME@"),
        coord(5, y),
    )
    .await;
    let _ = place_string(
        gb,
        Src::Ram(crate::engine::menus::save::W_PLAYER_NAME),
        coord(12, y),
    )
    .await;
    let badges = count_set_bits(gb, W_OBTAINED_BADGES, 1);
    print_number(gb, coord(17, y + 2), u32::from(badges), 2, 0);
    let owned = count_set_bits(gb, W_POKEDEX_OWNED, POKEDEX_OWNED_LEN);
    print_number(gb, coord(16, y + 4), u32::from(owned), 3, 0);
    let hours = gb.r8(W_PLAY_TIME_HOURS);
    let hl = print_number(gb, coord(13, y + 6), u32::from(hours), 3, 0);
    poke(gb, hl, 0x6D);
    let minutes = gb.r8(W_PLAY_TIME_MINUTES);
    print_number(gb, hl.wrapping_add(1), u32::from(minutes), 2, LEADING_ZEROES);
}

/// Nowa gra: przemowa Oaka, 20 klatek i wejście do pokoju Reda, potem chodzenie po mapie (nie wraca, poza soft
/// resetem).
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `StartNewGame` (`res BIT_DEBUG_MODE`), `StartNewGameDebug` (`OakSpeech`,
/// `DelayFrames(20)`), `SpecialEnterMap`, dalej `home/overworld.asm` → `EnterMap` i `OverworldLoop`.
///
/// # Uproszczenia
/// Jak w [`special_enter_map`].
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn start_new_game(gb: &mut Gb) -> GameResult {
    start_new_game_from(gb, crate::story::IntroStage::Oak).await
}

/// [`start_new_game`] z przemową Oaka od etapu `from` ([`crate::engine::movie::oak_speech::oak_speech::oak_speech_from`],
/// kolejka kroków gry, ETAP R32).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn start_new_game_from(gb: &mut Gb, from: crate::story::IntroStage) -> GameResult {
    gb.wram.status_flags6 &= !(1 << BIT_DEBUG_MODE);
    crate::engine::movie::oak_speech::oak_speech::oak_speech_from(gb, from).await?;
    delay_frames(gb, 20).await;
    special_enter_map(gb).await;
    overworld_loop(gb).await
}

/// Wejście na mapę po warpie specjalnym albo wczytaniu gry: zerowanie przycisków, licznik czasu, sprite gracza,
/// 20 klatek i `EnterMap`.
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `SpecialEnterMap` (`hJoyPressed = hJoyHeld = hJoy5 = 0`,
/// `wCableClubDestinationMap = 0` — ten sam bajt co `wStatusFlags3`, `set BIT_GAME_TIMER_COUNTING`,
/// `ResetPlayerSpriteData`, `DelayFrames(20)`, `wEnteringCableClub` → powrót, inaczej `jp EnterMap`).
///
/// # Uproszczenia
/// Klub kablowy (`wEnteringCableClub`) — poza planem 1.0 (D101); port zawsze wchodzi na mapę.
pub async fn special_enter_map(gb: &mut Gb) {
    special_enter_map_prepare(gb).await;
    enter_map(gb).await;
}

/// `SpecialEnterMap` do `jp EnterMap`: zerowanie przycisków, licznik czasu, sprite gracza i 20 klatek (ETAP R10:
/// `HandleBlackOut` wraca potem do pętli chodzenia przez [`crate::home::overworld_maps::Next::EnterMap`]).
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `SpecialEnterMap` (bez `jp EnterMap`).
///
/// # Uproszczenia
/// Jak w [`special_enter_map`].
pub async fn special_enter_map_prepare(gb: &mut Gb) {
    gb.hram.joy_pressed = 0;
    gb.hram.joy_held = 0;
    gb.hram.joy5 = 0;
    gb.wram.status_flags3 = 0; // wCableClubDestinationMap
    gb.wram.status_flags6 |= 1 << BIT_GAME_TIMER_COUNTING;
    reset_player_sprite_data(gb);
    delay_frames(gb, 20).await;
}

/// Domyślne opcje: TEXT SPEED MEDIUM, animacje i styl SHIFT; opóźnienie liter z TEXT SPEED.
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `InitOptions` (`wLetterPrintingDelayFlags = 1 << BIT_FAST_TEXT_DELAY`,
/// `wOptions = TEXT_DELAY_MEDIUM`).
pub fn init_options(gb: &mut Gb) {
    gb.wram.letter_printing_delay_flags = 1 << BIT_FAST_TEXT_DELAY;
    gb.wram.options = TEXT_DELAY_MEDIUM;
}

/// Ekran OPTION: TEXT SPEED, BATTLE ANIMATION, BATTLE STYLE, CANCEL; zapisuje `wOptions` po każdej zmianie.
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `DisplayOptionMenu` (`.loop`, `.getJoypadStateLoop`, `.downPressed`,
/// `.upPressed`, `.updateMenuVariables`, `.cursorInBattleAnimation`, `.cursorInBattleStyle`,
/// `.pressedLeftInTextSpeed`, `.pressedRightInTextSpeed`), `SetOptionsFromCursorPositions`,
/// `SetCursorPositionsFromOptions`.
///
/// # Zgodność ze sprzętem
/// `wLetterPrintingDelayFlags = 1 << BIT_FAST_TEXT_DELAY`; `Delay3` przed pętlą; pętla czeka na przycisk inny niż
/// SELECT (bez `DelayFrame` w asm — tu jeden obrót na klatkę); B/START albo A na CANCEL kończy.
///
/// Rysowanie ekranu zajmuje ponad resztę klatki procesora: VBlank przerywa je po napisie numer `lag_after`
/// (0 = TEXT SPEED … 4 = CANCEL). Miejsce zależy od tego, ile klatki zostało wywołującemu: z menu START — w napisie
/// BATTLE STYLE, między „SHIFT” a „SET” (`lag_after = 2`, D42), z menu głównego, zaraz po `DelayFrames(20)` — po
/// CANCEL (`lag_after = 4`, D51).
///
/// # Uproszczenia
/// Dźwięk `SFX_PRESS_AB` pominięty.
///
/// # Errors
/// Soft reset z `Joypad`.
#[allow(clippy::too_many_lines)] // jedna pętla `.loop` z asm
pub async fn display_option_menu(gb: &mut Gb, lag_after: usize) -> GameResult {
    for y in [0, 5, 10] {
        text_box_border(gb, coord(0, y), 3, 18);
    }
    // Rysowanie trwa w ROM-ie dłużej niż reszta klatki: VBlank przerywa je po napisie `lag_after` (golden trace'y
    // `menu_start` i `menu_glowne`, D42/D51).
    for (index, (x, y, text)) in [
        (1, 1, "TEXT SPEED<NEXT> FAST  MEDIUM SLOW@"),
        (1, 6, "BATTLE ANIMATION<NEXT> ON       OFF@"),
        (1, 11, "BATTLE STYLE<NEXT> SHIFT@"),
        (7, 13, "    SET@"),
        (2, 16, "CANCEL@"),
    ]
    .into_iter()
    .enumerate()
    {
        let src = fixed(gb, text);
        place_string(gb, src, coord(x, y)).await?;
        if index == lag_after {
            vblank_interrupt(gb).await;
        }
    }
    gb.wram.current_menu_item = 0;
    gb.wram.last_menu_item = 0;
    gb.wram.letter_printing_delay_flags = 1; // 1 << BIT_FAST_TEXT_DELAY
    gb.wram.options_cancel_cursor_x = 1;
    gb.wram.top_menu_item_y = 3;
    set_cursor_positions_from_options(gb);
    gb.wram.top_menu_item_x = gb.wram.options_text_speed_cursor_x;
    gb.hram.auto_bg_transfer_enabled = 1;
    delay3(gb).await;
    loop {
        place_menu_cursor(gb);
        set_options_from_cursor_positions(gb);
        let b = loop {
            joypad_low_sensitivity(gb).await?;
            let b = gb.hram.joy5;
            if b & !PAD_SELECT != 0 {
                break b;
            }
            joypad_low_sensitivity(gb).await?; // kolejne obroty w tej samej klatce
            delay_frame(gb).await;
        };
        if b & (PAD_B | PAD_START) != 0 {
            return Ok(());
        }
        let y = gb.wram.top_menu_item_y;
        if b & PAD_A != 0 {
            if y == 16 {
                return Ok(());
            }
            continue;
        }
        if b & (PAD_DOWN | PAD_UP) != 0 {
            let (step, cursor) = if b & PAD_DOWN != 0 {
                match y {
                    16 => (-13_i8, gb.wram.options_text_speed_cursor_x),
                    3 => (5, gb.wram.options_battle_anim_cursor_x),
                    8 => (5, gb.wram.options_battle_style_cursor_x),
                    _ => (3, gb.wram.options_cancel_cursor_x),
                }
            } else {
                match y {
                    8 => (-5, gb.wram.options_text_speed_cursor_x),
                    13 => (-5, gb.wram.options_battle_anim_cursor_x),
                    16 => (-3, gb.wram.options_battle_style_cursor_x),
                    _ => (13, gb.wram.options_cancel_cursor_x),
                }
            };
            gb.wram.top_menu_item_y = y.wrapping_add_signed(step);
            gb.wram.top_menu_item_x = cursor;
            place_unfilled_arrow_menu_cursor(gb);
            continue;
        }
        let new_x = match y {
            8 => {
                gb.wram.options_battle_anim_cursor_x ^= 0b1011; // `xor 1 ^ 10`
                gb.wram.options_battle_anim_cursor_x
            }
            13 => {
                gb.wram.options_battle_style_cursor_x ^= 0b1011; // `xor 1 ^ 10`
                gb.wram.options_battle_style_cursor_x
            }
            16 => continue,
            _ => {
                let x = gb.wram.options_text_speed_cursor_x;
                let x = if b & PAD_LEFT != 0 {
                    match x {
                        1 | 7 => 1,
                        _ => x.wrapping_sub(7),
                    }
                } else {
                    match x {
                        7 | 14 => 14,
                        _ => x.wrapping_add(6),
                    }
                };
                gb.wram.options_text_speed_cursor_x = x;
                x
            }
        };
        // .eraseOldMenuCursor
        gb.wram.top_menu_item_x = new_x;
        erase_menu_cursor(gb);
    }
}

/// `wOptions` z pozycji kursorów.
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `SetOptionsFromCursorPositions` (szuka X w `TextSpeedOptionData`; brak wpisu =
/// pętla w asm czyta dalej — tu wartość domyślna MEDIUM).
pub fn set_options_from_cursor_positions(gb: &mut Gb) {
    let x = gb.wram.options_text_speed_cursor_x;
    let mut d = TEXT_SPEED_OPTION_DATA
        .iter()
        .find(|(cx, _)| *cx == x)
        .map_or(TEXT_DELAY_MEDIUM, |(_, v)| *v);
    if gb.wram.options_battle_anim_cursor_x != 1 {
        d |= 1 << BIT_BATTLE_ANIMATION;
    }
    if gb.wram.options_battle_style_cursor_x != 1 {
        d |= 1 << BIT_BATTLE_SHIFT;
    }
    gb.wram.options = d;
}

/// Pozycje kursorów z `wOptions` i ▷ przy wybranych opcjach.
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `SetCursorPositionsFromOptions` (`IsInArray` na `TextSpeedOptionData + 1`;
/// nieznana prędkość → wpis końcowy X = 7), `.placeUnfilledRightArrow`.
pub fn set_cursor_positions_from_options(gb: &mut Gb) {
    let c = gb.wram.options;
    let speed = c & 0x3F;
    let x = TEXT_SPEED_OPTION_DATA
        .iter()
        .find(|(_, v)| *v == speed)
        .map_or(7, |(x, _)| *x);
    gb.wram.options_text_speed_cursor_x = x;
    poke(gb, coord(x, 3), ch::UNFILLED_ARROW);
    let anim = if c & (1 << BIT_BATTLE_ANIMATION) != 0 {
        10
    } else {
        1
    };
    gb.wram.options_battle_anim_cursor_x = anim;
    poke(gb, coord(anim, 8), ch::UNFILLED_ARROW);
    let style = if c & (1 << BIT_BATTLE_SHIFT) != 0 { 10 } else { 1 };
    gb.wram.options_battle_style_cursor_x = style;
    poke(gb, coord(style, 13), ch::UNFILLED_ARROW);
    poke(gb, coord(1, 16), ch::UNFILLED_ARROW);
}
