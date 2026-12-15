//! `engine/movie/oak_speech/oak_speech.asm`: przemowa Oaka (`OakSpeech`, `PrepareOakSpeech`, `FadeInIntroPic`,
//! `MovePicLeft`, `IntroDisplayPicCenteredOrUpperRight`) — ETAP R7b.

use std::rc::Rc;

use crate::engine::battle::core::copy_uncompressed_pic_to_hl;
use crate::engine::items::inventory::{Inventory, add_item_to_inventory};
use crate::engine::menus::main_menu::init_options;
use crate::engine::movie::oak_speech::init_player_data::init_player_data2;
use crate::engine::movie::oak_speech::oak_speech2::{choose_player_name, choose_rival_name};
use crate::engine::overworld::special_warps::prepare_for_special_warp;
use crate::exec::GameResult;
use crate::home::copy2::{clear_screen, copy_video_data};
use crate::home::delay::delay_frames;
use crate::home::fade::{gb_fade_in_from_white, gb_fade_out_to_white};
use crate::home::load_font::load_text_box_tile_patterns;
use crate::home::pics::load_pic;
use crate::home::pokemon::load_flipped_front_sprite_by_mon_index;
use crate::home::reset_player_sprite::reset_player_sprite_data;
use crate::home::text::{Src, clear_screen_area, coord, print_text};
use crate::home::tilemap::fill_memory;
use crate::home::vblank::{delay_frame, vblank_interrupt};
use crate::hw::{BIT_DEBUG_MODE, ch};
use crate::mem::{Gb, V_CHARS2};
use crate::story::IntroStage;

/// `wPlayerName` — początek obszaru zerowanego przez `PrepareOakSpeech` (do `wBoxDataEnd`).
const W_PLAYER_NAME: u16 = 0xD158;
/// `wBoxDataEnd`.
const W_BOX_DATA_END: u16 = 0xDEE2;
/// `wSpriteDataStart`.
const W_SPRITE_DATA_START: u16 = 0xC100;
/// `wSpriteDataEnd`.
const W_SPRITE_DATA_END: u16 = 0xC300;
/// Bajty `FillMemory` od `wPlayerName` zapisane przed kolejnymi przerwaniami `VBlank`: pętla trwa 40 cykli na bajt
/// (3466 bajtów ≈ 2 klatki), zaczyna się tuż po `VBlank` z `LoadTextBoxTilePatterns`. Golden trace przemowy
/// widzi w obu przerwaniach wyzerowane imiona i opcje, a jeszcze nie przywrócone `wOptions` (D53).
const FILL_VBLANK_AFTER: [u16; 2] = [1600, 3355];

/// Tekst `label: text_far _X / text_end` (w porcie `text_far` = $17, numer tekstu, $00); `$hh` = bajt polecenia.
#[must_use]
pub fn far_text(gb: &Gb, parts: &[&str]) -> Src {
    let mut bytes = Vec::new();
    for part in parts {
        if let Some(word) = part
            .strip_prefix('$')
            .and_then(|b| u8::from_str_radix(b, 16).ok())
        {
            bytes.push(word);
        } else if let Some(index) = gb.data.text.index(part) {
            let [lo, hi] = index.to_le_bytes();
            bytes.extend([0x17, lo, hi, 0x00]);
        }
    }
    bytes.push(ch::TERMINATOR);
    Src::Bytes(Rc::from(bytes), 0)
}

/// Czyści dane gracza i sprite'ów (zachowuje opcje i `wStatusFlags6`), ustawia opcje domyślne, gdy gracz nie
/// otworzył OPTION, i wpisuje imiona debugowe.
///
/// # Źródło asm
/// `engine/movie/oak_speech/oak_speech.asm` → `PrepareOakSpeech` (`FillMemory` `wPlayerName`…`wBoxDataEnd`
/// i `wSpriteDataStart`…`wSpriteDataEnd`, przywrócenie `wStatusFlags6`, `wOptions`, `wLetterPrintingDelayFlags`,
/// `InitOptions` przy `wOptionsInitialized = 0`, `CopyData` po `NAME_LENGTH` bajtów z `DebugNewGamePlayerName`
/// i `DebugNewGameRivalName`).
///
/// # Zgodność ze sprzętem
/// Zerowanie trwa prawie 2 klatki — w trakcie przychodzą 2 przerwania `VBlank` (`FILL_VBLANK_AFTER`).
/// `CopyData` kopiuje 11 bajtów, więc za „NINTEN@” trafia „SONY” (następny napis w ROM-ie), a za „SONY@” — bajty
/// kodu `LoadMonData_`; port wpisuje tam zera (jak D50). Imiona nadpisuje potem wybór w przemowie.
///
/// # Uproszczenia
/// Miejsca przerwań z czasu pętli, nie z licznika cykli (D53). Błąd z `BIT_ALWAYS_ON_BIKE` z wczytanego zapisu
/// (`wStatusFlags6` zachowany) występuje jak w oryginale (ETAP R29).
pub async fn prepare_oak_speech(gb: &mut Gb) {
    let (delay_flags, options, flags6) = (
        gb.wram.letter_printing_delay_flags,
        gb.wram.options,
        gb.wram.status_flags6,
    );
    let mut done = 0;
    for cut in FILL_VBLANK_AFTER {
        fill_memory(gb, W_PLAYER_NAME + done, cut - done, 0);
        vblank_interrupt(gb).await;
        done = cut;
    }
    fill_memory(gb, W_PLAYER_NAME + done, W_BOX_DATA_END - W_PLAYER_NAME - done, 0);
    fill_memory(
        gb,
        W_SPRITE_DATA_START,
        W_SPRITE_DATA_END - W_SPRITE_DATA_START,
        0,
    );
    gb.wram.status_flags6 = flags6;
    gb.wram.options = options;
    gb.wram.letter_printing_delay_flags = delay_flags;
    if gb.wram.options_initialized == 0 {
        init_options(gb);
    }
    let [player, rival] = gb.data.oak_speech.debug_names.clone();
    let encode = |name: &str| gb.data.text.encode(&format!("{name}@")).unwrap_or_default();
    let (player, rival) = (encode(&player), encode(&rival));
    // Bajty w ROM-ie: „NINTEN@SONY@”, potem kod (zera).
    let rom: Vec<u8> = player.iter().chain(&rival).copied().collect();
    for (slot, byte) in gb
        .wram
        .player_name
        .iter_mut()
        .zip(rom.iter().chain(std::iter::repeat(&0)))
    {
        *slot = *byte;
    }
    for (slot, byte) in gb
        .wram
        .rival_name
        .iter_mut()
        .zip(rival.iter().chain(std::iter::repeat(&0)))
    {
        *slot = *byte;
    }
}

/// Przemowa profesora Oaka od NEW GAME do zmniejszenia Reda: obrazki, teksty, wybór imion.
///
/// # Źródło asm
/// `engine/movie/oak_speech/oak_speech.asm` → `OakSpeech` (`ClearScreen`, `LoadTextBoxTilePatterns`,
/// `PrepareOakSpeech`, `InitPlayerData2`, `AddItemToInventory` (POTION do PC), `wDestinationMap = wDefaultMap`,
/// `PrepareForSpecialWarp`, `hTileAnimations = 0`; Oak + `FadeInIntroPic` + `OakSpeechText1`; Nidorino odbity +
/// `MovePicLeft` + `OakSpeechText2` z krzykiem; Red + `MovePicLeft` + `IntroducePlayerText` + `ChoosePlayerName`;
/// rywal + `FadeInIntroPic` + `IntroduceRivalText` + `ChooseRivalName`; `.skipSpeech`: Red, `GBFadeInFromWhite`,
/// `OakSpeechText3` przy `wStatusFlags3 = 0`, `DelayFrames(4)`, `RedSprite` do `vSprites` (12 kafelków),
/// `ShrinkPic1`, `DelayFrames(4)`, `ShrinkPic2`, `ResetPlayerSpriteData`, `DelayFrames(20)`, `ClearScreenArea`
/// (6, 5) 7×7, `LoadTextBoxTilePatterns`, `wUpdateSpritesEnabled = 1`, `DelayFrames(50)`, `GBFadeOutToWhite`,
/// `ClearScreen`).
///
/// # Zgodność ze sprzętem
/// Od `wUpdateSpritesEnabled = 1` VBlank rysuje małego Reda (sprite gracza z `ResetPlayerSpriteData`).
///
/// # Uproszczenia
/// Muzyka (`MUSIC_ROUTES2`, wyciszenie przed `Music_PalletTown`) i dźwięki (`SFX_SHRINK`) — etap dźwięku; czas
/// krzyku i dekompresji z tabel (D49). `GetMonHeader` nie jest modelowane (obrazek wybiera `wCurPartySpecies`).
/// Bezpośrednie przełączenia banku ROM (błąd z komentarza w asm) nic nie zmieniają i są pominięte.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn oak_speech(gb: &mut Gb) -> GameResult {
    oak_speech_from(gb, IntroStage::Oak).await
}

/// [`oak_speech`] od etapu `from` (kolejka kroków gry, ETAP R32): [`IntroStage::PlayerName`] — od obrazka gracza
/// i wyboru jego imienia, [`IntroStage::RivalName`] — od obrazka rywala; inne etapy — od początku.
///
/// # Uproszczenia
/// Narzędzie hosta: pominięte części przemowy nie zmieniają stanu gry (tylko ekran i tekst).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn oak_speech_from(gb: &mut Gb, from: IntroStage) -> GameResult {
    clear_screen(gb).await;
    load_text_box_tile_patterns(gb).await;
    prepare_oak_speech(gb).await;
    init_player_data2(gb);
    // `InitializeToggleableObjectsFlags` (`FlagAction` dla ok. 230 obiektów) i zerowanie sprite'ów kończą się już
    // po następnym przerwaniu `VBlank` (golden trace: numer gracza ustawiony, PC jeszcze puste — D53).
    vblank_interrupt(gb).await;
    gb.wram.cur_party_species = gb.data.oak_speech.potion; // wCurItem
    gb.wram.item_quantity = 1;
    add_item_to_inventory(gb, Inventory::Box);
    gb.wram.destination_map = gb.wram.default_map;
    prepare_for_special_warp(gb).await;
    gb.hram.tile_animations = 0;
    if gb.wram.status_flags6 & (1 << BIT_DEBUG_MODE) == 0 {
        if from != IntroStage::PlayerName && from != IntroStage::RivalName {
            intro_display_pic_centered_or_upper_right(gb, "ProfOakPic", false).await;
            fade_in_intro_pic(gb).await;
            print_text(gb, far_text(gb, &["_OakSpeechText1"])).await?;
            gb_fade_out_to_white(gb).await;
            clear_screen(gb).await;
            let nidorino = gb.data.oak_speech.nidorino;
            gb.wram.cur_species = nidorino;
            gb.wram.cur_party_species = nidorino;
            load_flipped_front_sprite_by_mon_index(gb, coord(6, 4)).await;
            move_pic_left(gb).await;
            let text2 = far_text(gb, &["_OakSpeechText2A", "$14", "_OakSpeechText2B"]);
            print_text(gb, text2).await?;
            gb_fade_out_to_white(gb).await;
            clear_screen(gb).await;
        }
        if from != IntroStage::RivalName {
            intro_display_pic_centered_or_upper_right(gb, "RedPicFront", false).await;
            move_pic_left(gb).await;
            print_text(gb, far_text(gb, &["_IntroducePlayerText"])).await?;
            choose_player_name(gb).await?;
            gb_fade_out_to_white(gb).await;
            clear_screen(gb).await;
        }
        intro_display_pic_centered_or_upper_right(gb, "Rival1Pic", false).await;
        fade_in_intro_pic(gb).await;
        print_text(gb, far_text(gb, &["_IntroduceRivalText"])).await?;
        choose_rival_name(gb).await?;
    }
    gb_fade_out_to_white(gb).await;
    clear_screen(gb).await;
    intro_display_pic_centered_or_upper_right(gb, "RedPicFront", false).await;
    gb_fade_in_from_white(gb).await;
    if gb.wram.status_flags3 == 0 {
        print_text(gb, far_text(gb, &["_OakSpeechText3"])).await?;
    }
    delay_frames(gb, 4).await;
    let red = gb.data.oak_speech.red_sprite.clone();
    copy_video_data(gb, 0, &red).await; // vSprites
    intro_display_pic_centered_or_upper_right(gb, "ShrinkPic1", false).await;
    delay_frames(gb, 4).await;
    intro_display_pic_centered_or_upper_right(gb, "ShrinkPic2", false).await;
    reset_player_sprite_data(gb);
    delay_frames(gb, 20).await;
    clear_screen_area(gb, coord(6, 5), 7, 7);
    load_text_box_tile_patterns(gb).await;
    gb.wram.update_sprites_enabled = 1;
    delay_frames(gb, 50).await;
    gb_fade_out_to_white(gb).await;
    clear_screen(gb).await;
    Ok(())
}

/// Rozjaśnia obrazek sześcioma paletami `IntroFadePalettes`, po 10 klatek każda.
///
/// # Źródło asm
/// `engine/movie/oak_speech/oak_speech.asm` → `FadeInIntroPic` (`rBGP` z tabeli, `DelayFrames(10)`, 6 razy).
///
/// # Uproszczenia
/// Brak.
pub async fn fade_in_intro_pic(gb: &mut Gb) {
    let palettes = gb.data.oak_speech.fade_palettes.clone();
    for palette in palettes {
        gb.io.bgp = palette;
        delay_frames(gb, 10).await;
    }
}

/// Wsuwa obrazek z prawej: okno od `rWX` = 119 co klatkę o 8 pikseli w lewo do 7.
///
/// # Źródło asm
/// `engine/movie/oak_speech/oak_speech.asm` → `MovePicLeft` (`rWX = 119`, `DelayFrame`, `rBGP = %11100100`,
/// `.next`: `DelayFrame`, `rWX − 8`, koniec przy $FF).
///
/// # Uproszczenia
/// Brak.
pub async fn move_pic_left(gb: &mut Gb) {
    gb.io.wx = 119;
    delay_frame(gb).await;
    gb.io.bgp = 0b1110_0100;
    loop {
        delay_frame(gb).await;
        let wx = gb.io.wx.wrapping_sub(8);
        if wx == 0xFF {
            return;
        }
        gb.io.wx = wx;
    }
}

/// Rozpakowuje obrazek `label` do `vFrontPic` i wpisuje jego kafelki 7×7 na środku ekranu (6, 4) albo w prawym
/// górnym rogu (15, 1).
///
/// # Źródło asm
/// `engine/movie/oak_speech/oak_speech.asm` → `IntroDisplayPicCenteredOrUpperRight` (`UncompressSpriteFromDE`,
/// `CopyData` buforów 1–2 do 0–1, `InterlaceMergeSpriteBuffers` do `vFrontPic`, `hStartTileID = 0`,
/// `predef_jump CopyUncompressedPicToTilemap`).
///
/// # Zgodność ze sprzętem
/// Bez wyrównania (`LoadUncompressedSpriteData`): obrazki przemowy mają 7×7 kafelków, więc leżą w buforze tak samo.
///
/// # Uproszczenia
/// Czas dekompresji z tabeli zmierzonej w emulatorze (D49).
pub async fn intro_display_pic_centered_or_upper_right(gb: &mut Gb, label: &str, upper_right: bool) {
    let Some(pic) = gb.data.oak_speech.pic(label).cloned() else {
        return;
    };
    load_pic(gb, &pic, V_CHARS2).await; // vFrontPic
    let hl = if upper_right { coord(15, 1) } else { coord(6, 4) };
    gb.hram.start_tile_id = 0;
    copy_uncompressed_pic_to_hl(gb, hl, 0);
}
