//! `home/overworld.asm` (część druga): warpy, przejścia między mapami i wczytywanie mapy (ETAP R4).
//!
//! `CheckWarpsNoCollision`, `CheckWarpsCollision`, `WarpFound1/2`, `CheckMapConnections`, `PlayMapChangeSound`,
//! `CheckIfInOutsideMap`, `ExtraWarpCheck`, `EnterMap`, `LoadMapData`, `LoadMapHeader`, `CopyMapConnectionHeader`,
//! `IgnoreInputForHalfSecond`, `LoadDestinationWarpPosition`, `RunMapScript`. Pętla chodzenia jest w
//! [`crate::home::overworld`]; procedury zwracają [`Next`] — etykietę, do której asm skacze (`jp`).

use crate::data::ConnectionDirection;
use crate::engine::overworld::clear_variables::clear_variables_on_enter_map;
use crate::engine::overworld::player_animations::is_player_standing_on_warp_pad_or_hole;
use crate::engine::overworld::player_state::{
    is_player_facing_edge_of_map, is_player_standing_on_door_tile_or_warp_tile,
    is_warp_tile_in_front_of_player,
};
use crate::engine::overworld::tilesets::load_tileset_header;
use crate::exec::GameResult;
use crate::home::copy2::copy_video_data;
use crate::home::fade::gb_fade_out_to_black;
use crate::home::joypad::joypad;
use crate::home::npc_movement::run_npc_movement_script;
use crate::home::overworld::{
    copy_map_blocks_and_strips, event_displacement, fill_overworld_background, load_current_map_view,
    load_tile_block_map,
};
use crate::home::update_sprites::update_sprites;
use crate::home::vblank::vblank_interrupt;
use crate::hw::{
    BIT_BATTLE_OVER_OR_BLACKOUT, BIT_CUR_MAP_LOADED_1, BIT_CUR_MAP_LOADED_2, BIT_DISABLE_JOYPAD,
    BIT_DUNGEON_WARP, BIT_EXITING_DOOR, BIT_FLY_WARP, BIT_FORCED_WARP, BIT_ITEM, BIT_NO_NPC_FACE_PLAYER,
    BIT_NO_PREVIOUS_MAP, BIT_STANDING_ON_DOOR, BIT_STANDING_ON_WARP, BIT_STRENGTH_ACTIVE, BIT_TRAINER,
    BIT_UNKNOWN_5_1, BIT_UNKNOWN_5_2, BIT_WILD_ENCOUNTER_COOLDOWN, EAST_F, LAST_MAP, NORTH_F, PAD_BUTTONS,
    PAD_CTRL_PAD, SOUTH_F, WEST_F, sprite1, sprite2,
};
use crate::mem::{Gb, SCREEN_HEIGHT, SCREEN_WIDTH, V_BG_MAP0, W_OVERWORLD_MAP};

/// Etykieta, od której pętla chodzenia działa dalej (cel `jp` w asm).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    /// `OverworldLoop`: dwa `DelayFrame`.
    OverworldLoop,
    /// `OverworldLoopLessDelay`: jeden `DelayFrame` (po wejściu na sąsiednią mapę).
    LessDelay,
    /// `EnterMap`: wczytanie mapy, potem `OverworldLoop`.
    EnterMap,
}

/// Długość `map_connection_struct` w bajtach.
const CONNECTION_LEN: usize = 11;

/// Nagłówek połączenia z `wNorthConnectionHeader` … (indeks: 0 = północ, 1 = południe, 2 = zachód, 3 = wschód).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnectionHeader {
    /// `…ConnectedMap` ($FF = brak połączenia).
    pub map: u8,
    /// `…ConnectionStripSrc` (w porcie: przesunięcie w blokach sąsiedniej mapy).
    pub strip_src: u16,
    /// `…ConnectionStripDest` (adres w `wOverworldMap`).
    pub strip_dest: u16,
    /// `…ConnectionStripLength`.
    pub strip_length: u8,
    /// `…ConnectedMapWidth`.
    pub width: u8,
    /// `…ConnectedMapYAlignment`.
    pub y_align: u8,
    /// `…ConnectedMapXAlignment`.
    pub x_align: u8,
    /// `…ConnectedMapViewPointer` (adres w `wOverworldMap`).
    pub view_pointer: u16,
}

impl ConnectionHeader {
    /// Odczyt nagłówka `index` (0–3) z WRAM.
    #[must_use]
    pub fn read(gb: &Gb, index: usize) -> Self {
        let at = |i: usize| {
            gb.wram
                .map_connection_headers
                .get(index * CONNECTION_LEN + i)
                .copied()
                .unwrap_or(0xFF)
        };
        let word = |i: usize| u16::from_le_bytes([at(i), at(i + 1)]);
        Self {
            map: at(0),
            strip_src: word(1),
            strip_dest: word(3),
            strip_length: at(5),
            width: at(6),
            y_align: at(7),
            x_align: at(8),
            view_pointer: word(9),
        }
    }

    /// Zapis nagłówka `index` do WRAM.
    fn write(self, gb: &mut Gb, index: usize) {
        let [src_lo, src_hi] = self.strip_src.to_le_bytes();
        let [dest_lo, dest_hi] = self.strip_dest.to_le_bytes();
        let [view_lo, view_hi] = self.view_pointer.to_le_bytes();
        let bytes = [
            self.map,
            src_lo,
            src_hi,
            dest_lo,
            dest_hi,
            self.strip_length,
            self.width,
            self.y_align,
            self.x_align,
            view_lo,
            view_hi,
        ];
        let start = index * CONNECTION_LEN;
        if let Some(slot) = gb
            .wram
            .map_connection_headers
            .get_mut(start..start + CONNECTION_LEN)
        {
            slot.copy_from_slice(&bytes);
        }
    }
}

/// Numer tilesetu po nazwie z `tileset_headers.asm` (np. `Plateau`).
fn tileset_id(gb: &Gb, name: &str) -> Option<u8> {
    gb.data
        .tilesets
        .iter()
        .position(|t| t.name == name)
        .and_then(|i| u8::try_from(i).ok())
}

/// Numer mapy po etykiecie.
fn map_id(gb: &Gb, label: &str) -> Option<u8> {
    gb.data.map_by_label(label).map(|m| m.id)
}

/// Czy gracz jest na mapie „zewnętrznej” (miasto, trasa).
///
/// # Źródło asm
/// `home/overworld.asm` → `CheckIfInOutsideMap` (tileset `OVERWORLD` = 0 albo `PLATEAU`).
#[must_use]
pub fn check_if_in_outside_map(gb: &Gb) -> bool {
    let tileset = gb.wram.cur_map_tileset;
    tileset == 0 || Some(tileset) == tileset_id(gb, "Plateau")
}

/// Dodatkowy warunek warpu: brzeg mapy w kierunku patrzenia albo „dywan” przed graczem.
///
/// # Źródło asm
/// `home/overworld.asm` → `ExtraWarpCheck` (funkcja 1 = `IsPlayerFacingEdgeOfMap`, funkcja 2 =
/// `IsWarpTileInFrontOfPlayer`; wybór po mapie i tilesecie).
///
/// # Zgodność ze sprzętem
/// Te same mapy i tilesety co w asm (`SS_ANNE_3F` → funkcja 1; Rocket Hideout B1F/B2F/B4F, Rock Tunnel 1F oraz tilesety
/// `OVERWORLD`, `SHIP`, `SHIP_PORT`, `PLATEAU` → funkcja 2; reszta → funkcja 1).
#[must_use]
pub fn extra_warp_check(gb: &mut Gb) -> bool {
    let map = Some(gb.wram.cur_map);
    let function2 = if map == map_id(gb, "SSAnne3F") {
        false
    } else if [
        "RocketHideoutB1F",
        "RocketHideoutB2F",
        "RocketHideoutB4F",
        "RockTunnel1F",
    ]
    .iter()
    .any(|label| map == map_id(gb, label))
    {
        true
    } else {
        let tileset = Some(gb.wram.cur_map_tileset);
        tileset == Some(0)
            || ["Ship", "ShipPort", "Plateau"]
                .iter()
                .any(|name| tileset == tileset_id(gb, name))
    };
    if function2 {
        is_warp_tile_in_front_of_player(gb)
    } else {
        is_player_facing_edge_of_map(gb)
    }
}

/// Wejście na warp po kroku bez kolizji (albo przejście na sąsiednią mapę).
///
/// # Źródło asm
/// `home/overworld.asm` → `CheckWarpsNoCollision`, `CheckWarpsNoCollisionLoop`, `CheckWarpsNoCollisionRetry1/2`,
/// `ContinueCheckWarpsNoCollisionLoop`.
///
/// # Zgodność ze sprzętem
/// Dla warpu na pozycji gracza: `BIT_STANDING_ON_WARP`, potem drzwi albo kafelek warpu → warp od razu; w innym razie
/// `ExtraWarpCheck` i — bez `BIT_FORCED_WARP` — **dodatkowe wywołanie `Joypad`**: warp tylko przy trzymanym kierunku.
/// Bez warpu → `CheckMapConnections`.
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn check_warps_no_collision(gb: &mut Gb) -> GameResult<Next> {
    let count = gb.wram.number_of_warps;
    if count == 0 {
        return Ok(check_map_connections(gb).await);
    }
    let (d, e) = (gb.wram.y_coord, gb.wram.x_coord);
    for index in 0..count {
        let at = usize::from(index) * 4;
        let entry = |gb: &Gb, i: usize| gb.wram.warp_entries.get(at + i).copied().unwrap_or(0);
        if entry(gb, 0) != d || entry(gb, 1) != e {
            continue;
        }
        gb.wram.movement_flags |= 1 << BIT_STANDING_ON_WARP;
        let take = if is_player_standing_on_door_tile_or_warp_tile(gb) {
            true
        } else if extra_warp_check(gb) {
            if gb.wram.status_flags7 & (1 << BIT_FORCED_WARP) != 0 {
                true
            } else {
                joypad(gb).await?;
                gb.hram.joy_held & PAD_CTRL_PAD != 0
            }
        } else {
            false
        };
        if take {
            // WarpFound1
            gb.wram.destination_warp_id = entry(gb, 2);
            gb.hram.warp_destination_map = entry(gb, 3);
            return Ok(warp_found2(gb, index).await);
        }
    }
    Ok(check_map_connections(gb).await)
}

/// Warp po kolizji (gracz stoi na warpie i idzie w ścianę, np. wyjście z budynku przez dolną krawędź).
///
/// # Źródło asm
/// `home/overworld.asm` → `CheckWarpsCollision`.
///
/// # Zgodność ze sprzętem
/// Pierwszy warp o pozycji gracza → `WarpFound2`; bez dopasowania → `OverworldLoop`.
pub async fn check_warps_collision(gb: &mut Gb) -> Next {
    let (y, x) = (gb.wram.y_coord, gb.wram.x_coord);
    for index in 0..gb.wram.number_of_warps {
        let at = usize::from(index) * 4;
        let entry = |i: usize| gb.wram.warp_entries.get(at + i).copied().unwrap_or(0);
        if entry(0) == y && entry(1) == x {
            gb.wram.destination_warp_id = entry(2);
            gb.hram.warp_destination_map = entry(3);
            return warp_found2(gb, index).await;
        }
    }
    Next::OverworldLoop
}

/// Zmiana mapy po warpie: `wLastMap`, nowa `wCurMap`, dźwięk/ściemnienie, wyjście z drzwi, pół sekundy bez wejścia.
///
/// # Źródło asm
/// `home/overworld.asm` → `WarpFound2` (`.indoorMaps`, `.goBackOutside`, `.done`), `IgnoreInputForHalfSecond`.
///
/// # Zgodność ze sprzętem
/// - Z mapy zewnętrznej: `wLastMap = wCurMap`; Rock Tunnel 1F — `wMapPalOffset = 6` i `GBFadeOutToBlack`.
/// - Z wnętrza: `LAST_MAP` → `wCurMap = wLastMap` (dźwięk, potem `wMapPalOffset = 0`); pad teleportu →
///   `BIT_FLY_WARP`; inaczej dźwięk i zgaszenie bitów drzwi.
/// - `PlayMapChangeSound` ściemnia ekran (`GBFadeOutToBlack`, 32 klatki), gdy `wMapPalOffset == 0`.
///
/// # Uproszczenia
/// Dźwięki i animacja padu teleportu (`LeaveMapAnim`) — późniejsze etapy.
async fn warp_found2(gb: &mut Gb, index: u8) -> Next {
    gb.wram.warped_from_which_warp = index;
    gb.wram.warped_from_which_map = gb.wram.cur_map;
    if check_if_in_outside_map(gb) {
        gb.wram.last_map = gb.wram.cur_map;
        gb.wram.cur_map = gb.hram.warp_destination_map;
        if Some(gb.wram.cur_map) == map_id(gb, "RockTunnel1F") {
            gb.wram.map_pal_offset = 6;
            gb_fade_out_to_black(gb).await;
        }
        play_map_change_sound(gb).await;
    } else if gb.hram.warp_destination_map == LAST_MAP {
        gb.wram.cur_map = gb.wram.last_map;
        play_map_change_sound(gb).await;
        gb.wram.map_pal_offset = 0;
    } else {
        gb.wram.cur_map = gb.hram.warp_destination_map;
        is_player_standing_on_warp_pad_or_hole(gb);
        if gb.wram.standing_on_warp_pad_or_hole == 1 {
            gb.wram.status_flags6 |= 1 << BIT_FLY_WARP;
        } else {
            play_map_change_sound(gb).await;
        }
        gb.wram.movement_flags &= !((1 << BIT_STANDING_ON_DOOR) | (1 << BIT_EXITING_DOOR));
    }
    gb.wram.movement_flags |= 1 << BIT_STANDING_ON_DOOR;
    ignore_input_for_half_second(gb);
    Next::EnterMap
}

/// Dźwięk zmiany mapy i ściemnienie.
///
/// # Źródło asm
/// `home/overworld.asm` → `PlayMapChangeSound` (`SFX_GO_INSIDE`/`SFX_GO_OUTSIDE` po kafelku (8, 8);
/// `GBFadeOutToBlack`, gdy `wMapPalOffset == 0`).
///
/// # Uproszczenia
/// Sam dźwięk pominięty (dźwięk poza zakresem).
async fn play_map_change_sound(gb: &mut Gb) {
    if gb.wram.map_pal_offset == 0 {
        gb_fade_out_to_black(gb).await;
    }
}

/// Pół sekundy bez reakcji na przyciski po warpie.
///
/// # Źródło asm
/// `home/overworld.asm` → `IgnoreInputForHalfSecond` (`wIgnoreInputCounter = 30`, bity `BIT_DISABLE_JOYPAD`,
/// `BIT_UNKNOWN_5_2`, `BIT_UNKNOWN_5_1`; odlicza `CountDownIgnoreInputBitReset` w `TrackPlayTime`).
pub fn ignore_input_for_half_second(gb: &mut Gb) {
    gb.wram.ignore_input_counter = 30;
    gb.wram.status_flags5 |= (1 << BIT_DISABLE_JOYPAD) | (1 << BIT_UNKNOWN_5_2) | (1 << BIT_UNKNOWN_5_1);
}

/// Wejście na sąsiednią mapę, gdy gracz wyszedł poza brzeg.
///
/// # Źródło asm
/// `home/overworld.asm` → `CheckMapConnections` (`.checkEastMap`, `.checkNorthMap`, `.checkSouthMap`,
/// `.pointerAdjustmentLoop1/2`, `.loadNewMap`, `.didNotEnterConnectedMap`).
///
/// # Zgodność ze sprzętem
/// Nowe współrzędne z wyrównania połączenia, wskaźnik widoku z `…ConnectedMapViewPointer` przesunięty o połowę
/// współrzędnej (wiersze `szerokość + 6` dla zachodu/wschodu, kolumny dla północy/południa); potem `LoadMapHeader`,
/// `InitMapSprites`, `LoadTileBlockMap` i `OverworldLoopLessDelay` (jedna klatka). Widok ekranu się nie zmienia — pasek sąsiedniej mapy
/// był już w ramce. Wczytanie nie mieści się w klatce: VBlank przychodzi po wypełnieniu bufora ramką, a przed kopią
/// bloków (golden trace: oba kierunki Pallet Town ↔ Route 1).
///
/// # Uproszczenia
/// Muzyka i paleta SGB (`RunPaletteCommand`) — późniejsze etapy.
pub async fn check_map_connections(gb: &mut Gb) -> Next {
    let (x, y) = (gb.wram.x_coord, gb.wram.y_coord);
    let horizontal = |gb: &mut Gb, header: ConnectionHeader| {
        gb.wram.cur_map = header.map;
        gb.wram.x_coord = header.x_align;
        let c = gb.wram.y_coord.wrapping_add(header.y_align);
        gb.wram.y_coord = c;
        let mut hl = header.view_pointer;
        let row = u16::from(header.width.wrapping_add(6)); // MAP_BORDER * 2
        for _ in 0..(c >> 1) {
            hl = hl.wrapping_add(row);
        }
        gb.wram.current_tile_block_map_view_pointer = hl;
    };
    let vertical = |gb: &mut Gb, header: ConnectionHeader| {
        gb.wram.cur_map = header.map;
        gb.wram.y_coord = header.y_align;
        let c = gb.wram.x_coord.wrapping_add(header.x_align);
        gb.wram.x_coord = c;
        gb.wram.current_tile_block_map_view_pointer = header.view_pointer.wrapping_add(u16::from(c >> 1));
    };
    if x == 0xFF {
        horizontal(gb, ConnectionHeader::read(gb, 2));
    } else if x == gb.wram.current_map_width2 {
        horizontal(gb, ConnectionHeader::read(gb, 3));
    } else if y == 0xFF {
        vertical(gb, ConnectionHeader::read(gb, 0));
    } else if y == gb.wram.current_map_height2 {
        vertical(gb, ConnectionHeader::read(gb, 1));
    } else {
        return Next::OverworldLoop;
    }
    // .loadNewMap: VBlank przychodzi po wypełnieniu wOverworldMap ramką, przed kopią bloków (klatka lag, D32)
    load_map_header(gb);
    // InitMapSprites: ten sam zestaw sprite'ów — tylko sloty VRAM w IMAGEBASEOFFSET, bez kopii grafiki.
    crate::engine::overworld::map_sprites::init_map_sprites_now(gb);
    fill_overworld_background(gb);
    vblank_interrupt(gb).await;
    copy_map_blocks_and_strips(gb);
    Next::LessDelay
}

/// Wczytanie mapy po warpie i wejście do pętli chodzenia.
///
/// # Źródło asm
/// `home/overworld.asm` → `EnterMap` (do `OverworldLoop`).
///
/// # Zgodność ze sprzętem
/// `wJoyIgnore = $FF` na czas wczytania, `LoadMapData` (4 klatki na grafikę gracza po włączeniu LCD),
/// `ClearVariablesOnEnterMap`, 3 kroki bez walk po walce, `ResetUsingStrengthOutOfBattleBit`, `UpdateSprites`, bity
/// `wCurrentMapScriptFlags`, `wJoyIgnore = 0`.
///
/// # Uproszczenia
/// Po walce `MapEntryAfterBattle` (warp pod graczem, rozjaśnienie z bieli). `EnterMapAnim` po warpie lotu albo lochu
/// (ETAP R39: ucieczka; lot — ETAP R42), `CheckForceBikeOrSurf` (ETAP R42).
pub async fn enter_map(gb: &mut Gb) {
    gb.wram.joy_ignore = PAD_BUTTONS | PAD_CTRL_PAD;
    load_map_data(gb).await;
    clear_variables_on_enter_map(gb);
    if gb.wram.status_flags2 & (1 << BIT_WILD_ENCOUNTER_COOLDOWN) != 0 {
        gb.wram.number_of_no_random_battle_steps_left = 3;
    }
    let after_battle = gb.wram.status_flags4 & (1 << BIT_BATTLE_OVER_OR_BLACKOUT) != 0;
    gb.wram.status_flags4 &= !(1 << BIT_BATTLE_OVER_OR_BLACKOUT);
    if after_battle {
        // MapEntryAfterBattle
        crate::engine::overworld::player_state::is_player_standing_on_warp(gb);
        if gb.wram.map_pal_offset == 0 {
            crate::home::fade::gb_fade_in_from_white(gb).await;
        } else {
            crate::home::fade::load_gb_pal(gb);
        }
    } else {
        gb.wram.status_flags1 &= !(1 << BIT_STRENGTH_ACTIVE); // ResetUsingStrengthOutOfBattleBit
    }
    if gb.wram.status_flags6 & ((1 << BIT_FLY_WARP) | (1 << BIT_DUNGEON_WARP)) != 0 {
        gb.wram.status_flags6 &= !(1 << BIT_FLY_WARP);
        crate::engine::overworld::player_animations::enter_map_anim(gb).await;
        update_sprites(gb);
    }
    crate::engine::overworld::player_state::check_force_bike_or_surf(gb).await;
    gb.wram.status_flags3 &= !(1 << BIT_NO_NPC_FACE_PLAYER);
    update_sprites(gb);
    gb.wram.current_map_script_flags |= (1 << BIT_CUR_MAP_LOADED_1) | (1 << BIT_CUR_MAP_LOADED_2);
    gb.wram.joy_ignore = 0;
}

/// Wczytanie mapy przy wyłączonym LCD: nagłówek, bloki, widok, BG map, grafika gracza.
///
/// # Źródło asm
/// `home/overworld.asm` → `LoadMapData` (`DisableLCD`, `wMapViewVRAMPointer = vBGMap0`, `hSCX = hSCY = 0`,
/// `wWalkCounter = 0`, `LoadMapHeader`, `LoadTileBlockMap`, `LoadCurrentMapView`, `.vramCopyLoop`,
/// `wUpdateSpritesEnabled = 1`, `EnableLCD`, `LoadPlayerSpriteGraphics`).
///
/// # Zgodność ze sprzętem
/// Do `EnableLCD` bez klatek (LCD wyłączony, VBlank nie przychodzi); potem `LoadPlayerSpriteGraphics` kopiuje 2 × 12
/// kafelków przez `CopyVideoData` — 4 klatki.
///
/// # Uproszczenia
/// Czas pracy przy wyłączonym LCD nie jest odtwarzany (po stronie hosta nowa mapa pojawia się od razu po
/// ściemnieniu); paleta SGB i muzyka — późniejsze etapy.
pub async fn load_map_data(gb: &mut Gb) {
    gb.io.lcdc &= !crate::hw::LCDC_ON; // DisableLCD
    load_map_data_lcd_off(gb);
    gb.io.lcdc |= crate::hw::LCDC_ON; // EnableLCD
    load_player_sprite_graphics(gb).await;
}

/// Część `LoadMapData` przy wyłączonym LCD (do `EnableLCD`), bez klatek — używa jej też narzędzie hosta
/// [`crate::tools::place_player`].
pub fn load_map_data_lcd_off(gb: &mut Gb) {
    gb.wram.map_view_vram_pointer = V_BG_MAP0;
    gb.hram.scy = 0;
    gb.hram.scx = 0;
    gb.wram.walk_counter = 0;
    gb.wram.walk_bike_surf_state_copy = 0;
    gb.wram.sprite_set_id = 0;
    crate::home::load_font::load_text_box_tile_patterns_now(gb); // LoadTextBoxTilePatterns przy wyłączonym LCD
    load_map_header(gb);
    // InitMapSprites przy wyłączonym LCD: bez BIT_FONT_LOADED wszystkie grafiki idą od razu (FarCopyData2).
    crate::engine::overworld::map_sprites::init_map_sprites_now(gb);
    load_tile_block_map(gb);
    load_tileset_tile_pattern_data(gb);
    load_current_map_view(gb);
    copy_tile_map_to_bg_map(gb);
    gb.wram.update_sprites_enabled = 1;
}

/// Kopiuje grafikę tilesetu bieżącej mapy do `vTileset` (`vChars2`, kafelki tła $00–$5F) od razu.
///
/// # Źródło asm
/// `home/overworld.asm` → `LoadTilesetTilePatternData` (`FarCopyData2` z `wTilesetGfxPtr`, $600 bajtów).
///
/// # Zgodność ze sprzętem
/// Zawsze 96 kafelków ($600 bajtów): przy mniejszym tilesecie dalsze kafelki to kolejne bajty ROM-u (blockset
/// `.bst` i następne grafiki sekcji) — tak je składa loader danych.
///
/// # Uproszczenia
/// Tileset na samym końcu sekcji dostaje tylko bajty tej sekcji (dalszej zawartości ROM-u port nie ma).
pub fn load_tileset_tile_pattern_data(gb: &mut Gb) {
    let tiles: Vec<_> = gb
        .data
        .tileset(gb.wram.cur_map_tileset)
        .map_or_else(Vec::new, |t| t.tiles.iter().take(0x60).copied().collect());
    gb.vram.write_tiles(crate::mem::V_CHARS2, &tiles);
}

/// Kopiuje `wTileMap` do `vBGMap0` od `wMapViewVRAMPointer` (20×18 kafelków, wiersze co 32, zawinięcie mapy).
///
/// # Źródło asm
/// `home/overworld.asm` → `LoadMapData.vramCopyLoop` (tam zawsze od `vBGMap0`).
pub fn copy_tile_map_to_bg_map(gb: &mut Gb) {
    let base = usize::from(gb.wram.map_view_vram_pointer.wrapping_sub(V_BG_MAP0) & 0x3FF);
    let (base_row, base_col) = (base / 32, base % 32);
    for row in 0..SCREEN_HEIGHT {
        for col in 0..SCREEN_WIDTH {
            let tile = gb.wram.tile(col, row).unwrap_or(0);
            let at = ((base_row + row) % 32) * 32 + (base_col + col) % 32;
            if let Some(slot) = gb.vram.bg_map0.get_mut(at) {
                *slot = tile;
            }
        }
    }
}

/// Grafika gracza do kafelków sprite'ów według `wWalkBikeSurfState`: pieszo, na rowerze albo na wodzie; rower poza
/// `IsBikeRidingAllowed` i Surf na mapie bez animacji kafelków (`hTileAnimations` = 0) zmieniają stan na pieszo.
///
/// # Źródło asm
/// `home/overworld.asm` → `LoadPlayerSpriteGraphics` (`.ridingBike`, `.startWalking`, `.determineGraphics`),
/// `LoadWalkingPlayerSpriteGraphics`, `LoadBikePlayerSpriteGraphics`, `LoadSurfingPlayerSpriteGraphics`,
/// `LoadPlayerSpriteGraphicsCommon` (12 kafelków od $00 i 12 od $80 — 2 × `CopyVideoData`, 4 klatki).
pub async fn load_player_sprite_graphics(gb: &mut Gb) {
    let sprite = player_sprite_for_state(gb);
    let (first, second) = sprite.split_at(sprite.len().min(12));
    copy_video_data(gb, 0x00, first).await;
    copy_video_data(gb, 0x80, second).await;
}

/// `LoadWalkingPlayerSpriteGraphics`: grafika pieszo bez względu na stan (2 × `CopyVideoData`, 4 klatki; ETAP R42).
///
/// # Źródło asm
/// `home/overworld.asm` → `LoadWalkingPlayerSpriteGraphics`.
pub async fn load_walking_player_sprite_graphics(gb: &mut Gb) {
    let sprite = gb.data.overworld.player_sprite.clone();
    let (first, second) = sprite.split_at(sprite.len().min(12));
    copy_video_data(gb, 0x00, first).await;
    copy_video_data(gb, 0x80, second).await;
}

/// Grafika gracza dla stanu z `LoadPlayerSpriteGraphics` (z poprawką stanu na pieszo).
fn player_sprite_for_state(gb: &mut Gb) -> Vec<crate::data::Tile> {
    let state = gb.wram.walk_bike_surf_state;
    let keep = if state == 1 {
        crate::home::overworld::is_bike_riding_allowed(gb)
    } else {
        gb.hram.tile_animations != 0
    };
    if !keep {
        gb.wram.walk_bike_surf_state = 0;
        gb.wram.walk_bike_surf_state_copy = 0;
    }
    match gb.wram.walk_bike_surf_state {
        1 => gb.data.travel.bike_sprite.clone(),
        2 => gb.data.travel.surf_sprite.clone(),
        _ => gb.data.overworld.player_sprite.clone(),
    }
}

/// To samo co [`load_player_sprite_graphics`], ale od razu, bez klatek (narzędzie hosta).
pub fn load_player_sprite_graphics_now(gb: &mut Gb) {
    let sprite = player_sprite_for_state(gb);
    for (i, tile) in sprite.into_iter().enumerate().take(24) {
        let index = if i < 12 { i } else { 0x80 + i - 12 };
        if let Some(slot) = gb.vram.tiles.get_mut(index) {
            *slot = tile;
        }
    }
}

/// NPC mapy do slotów 1–15 i `wMapSpriteData`/`wMapSpriteExtraData` (`.loadSpriteLoop` w `LoadMapHeader`).
fn load_sprite_data(gb: &mut Gb, objects: &[crate::data::ObjectEvent]) {
    for (k, object) in objects.iter().take(15).enumerate() {
        let offset = u8::try_from(k + 1).unwrap_or(0) << 4;
        gb.wram.set_spr1(offset | sprite1::PICTURE_ID, object.sprite);
        gb.wram.set_spr2(offset | sprite2::MAP_Y, object.y);
        gb.wram.set_spr2(offset | sprite2::MAP_X, object.x);
        gb.wram
            .set_spr2(offset | sprite2::MOVEMENT_BYTE1, object.movement1);
        if let Some(pair) = gb.wram.map_sprite_data.get_mut(2 * k..2 * k + 2) {
            pair.copy_from_slice(&[object.movement2, object.text & 0x3F]);
        }
        let extra = if object.text & (1 << BIT_TRAINER) != 0 {
            object.extra
        } else if object.text & (1 << BIT_ITEM) != 0 {
            [object.extra[0], 0]
        } else {
            [0, 0]
        };
        if let Some(pair) = gb.wram.map_sprite_extra_data.get_mut(2 * k..2 * k + 2) {
            pair.copy_from_slice(&extra);
        }
    }
}

/// Nagłówek mapy `wCurMap` z danych: tileset, wymiary, połączenia, blok obramowania, warpy, tileset (`LoadTilesetHeader`).
///
/// # Źródło asm
/// `home/overworld.asm` → `LoadMapHeader` (`.copyFixedHeaderLoop`, `CopyMapConnectionHeader`, `.loadWarpData`,
/// `.loadSignData`, `.zeroSpriteDataLoop`, `.disableSpriteEntriesLoop`, `.loadSpriteLoop`, `.finishUp`),
/// `MarkTownVisitedAndLoadToggleableObjects` na początku.
///
/// # Zgodność ze sprzętem
/// `hPreviousTileset` = poprzedni tileset (ten sam bajt co `hWarpDestinationMap` — nadpisuje cel warpu);
/// `BIT_NO_PREVIOUS_MAP` w `wCurMapTileset` kończy procedurę od razu. Połączenia: `$FF` w czterech nagłówkach,
/// potem dane z makra `connection`. `wCurrentMapHeight2/Width2` = 2 × wymiary. Sloty NPC 1–15 wyzerowane,
/// `IMAGEINDEX = $FF`, potem NPC z `object_event`: obraz, pozycja (+4), bajt ruchu 1, `wMapSpriteData` (ruch 2,
/// tekst bez flag) i `wMapSpriteExtraData` (trener / przedmiot / zera).
///
/// # Uproszczenia
/// Bez muzyki. Bajty
/// `…ConnectionStripSrc` zawierają przesunięcie w blokach zamiast adresu ROM. Brak mapy w danych — tylko część
/// do `ret nz`.
pub fn load_map_header(gb: &mut Gb) {
    crate::engine::overworld::toggleable_objects::mark_town_visited_and_load_toggleable_objects(gb);
    let b = gb.wram.cur_map_tileset;
    let tileset = b & !(1 << BIT_NO_PREVIOUS_MAP);
    gb.wram.cur_map_tileset = tileset;
    gb.hram.warp_destination_map = tileset; // hPreviousTileset
    if b & (1 << BIT_NO_PREVIOUS_MAP) != 0 {
        return;
    }
    let data = gb.data.clone();
    let Some(map) = data.map(gb.wram.cur_map) else {
        return;
    };
    gb.wram.cur_map_tileset = map.tileset;
    // `.copyFirstMapHeaderBytes`: `wCurMapTextPtr` z nagłówka — pierwsza tabela tekstów (ETAP R26).
    gb.wram.cur_map_text_ptr = 0;
    gb.wram.cur_map_height = map.height;
    gb.wram.cur_map_width = map.width;
    let mut flags = 0;
    for index in 0..4 {
        ConnectionHeader {
            map: 0xFF,
            ..ConnectionHeader::read(gb, index)
        }
        .write(gb, index);
    }
    for connection in &map.connections {
        let (index, bit) = match connection.direction {
            ConnectionDirection::North => (0, NORTH_F),
            ConnectionDirection::South => (1, SOUTH_F),
            ConnectionDirection::West => (2, WEST_F),
            ConnectionDirection::East => (3, EAST_F),
        };
        flags |= 1 << bit;
        ConnectionHeader {
            map: connection.map,
            strip_src: connection.source,
            strip_dest: W_OVERWORLD_MAP.wrapping_add(connection.dest),
            strip_length: connection.length,
            width: connection.connected_width,
            y_align: connection.y_align,
            x_align: connection.x_align,
            view_pointer: W_OVERWORLD_MAP.wrapping_add(connection.window),
        }
        .write(gb, index);
    }
    gb.wram.cur_map_connections = flags;
    gb.wram.map_background_tile = map.border_block;
    gb.wram.number_of_warps = u8::try_from(map.warps.len()).unwrap_or(0);
    // .loadSignData: (Y, X) i numer tekstu każdej tabliczki.
    gb.wram.num_signs = u8::try_from(map.signs.len().min(16)).unwrap_or(0);
    for (i, sign) in map.signs.iter().take(16).enumerate() {
        if let Some(pair) = gb.wram.sign_coords.get_mut(2 * i..2 * i + 2) {
            pair.copy_from_slice(&[sign.y, sign.x]);
        }
        if let Some(id) = gb.wram.sign_text_ids.get_mut(i) {
            *id = sign.text_id;
        }
    }
    for (slot, warp) in gb
        .wram
        .warp_entries
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(&map.warps)
    {
        *slot = *warp;
    }
    if gb.wram.status_flags4 & (1 << BIT_BATTLE_OVER_OR_BLACKOUT) == 0 {
        gb.wram.num_sprites = map.object_count;
        if let (Some(data1), Some(data2)) = (
            gb.wram.sprite_state_data1.get_mut(0x10..),
            gb.wram.sprite_state_data2.get_mut(0x10..),
        ) {
            data1.fill(0);
            data2.fill(0);
        }
        for n in 1..16_u8 {
            gb.wram.set_spr1((n << 4) | sprite1::IMAGE_INDEX, 0xFF);
        }
        load_sprite_data(gb, &map.objects);
    }
    load_tileset_header(gb);
    crate::engine::overworld::wild_mons::load_wild_data(gb);
    gb.wram.current_map_height2 = gb.wram.cur_map_height.wrapping_mul(2);
    gb.wram.current_map_width2 = gb.wram.cur_map_width.wrapping_mul(2);
}

/// Pozycja gracza z tabeli `warps_to` mapy docelowej: wskaźnik widoku, Y, X.
///
/// # Źródło asm
/// `home/overworld.asm` → `LoadDestinationWarpPosition` (4 bajty z makra `warp_to` = `event_displacement`).
///
/// # Uproszczenia
/// Numer warpu spoza tabeli (w oryginale czyta dalsze bajty ROM-u) nic nie zmienia (D28).
pub fn load_destination_warp_position(gb: &mut Gb, warp: u8) {
    let Some(target) = gb
        .data
        .map(gb.wram.cur_map)
        .and_then(|m| m.warps.get(usize::from(warp)).copied())
    else {
        return;
    };
    let [y, x, ..] = target;
    gb.wram.current_tile_block_map_view_pointer = event_displacement(gb.wram.cur_map_width, x, y);
    gb.wram.y_coord = y;
    gb.wram.x_coord = x;
}

/// Skrypt mapy wołany z `JoypadOverworld`: ruch skryptowy (wyjście z drzwi) i skrypt bieżącej mapy.
///
/// # Źródło asm
/// `home/overworld.asm` → `RunMapScript` (`TryPushingBoulder`, `RunNPCMovementScript`, skrypt z `wCurMapScriptPtr`).
///
/// # Uproszczenia
/// Skrypty map, których nie ma jeszcze w [`crate::scripts`] — kolejne etapy (głaz STRENGTH — ETAP R41).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`] (teksty w skryptach map).
pub async fn run_map_script(gb: &mut Gb) -> crate::exec::GameResult {
    crate::engine::overworld::push_boulder::try_pushing_boulder(gb);
    if gb.wram.misc_flags & (1 << crate::engine::overworld::push_boulder::BIT_BOULDER_DUST) != 0 {
        crate::engine::overworld::push_boulder::do_boulder_dust_animation(gb).await;
    }
    run_npc_movement_script(gb);
    crate::scripts::run_cur_map_script(gb).await
}

/// Krok wychodzący poza mapę bez połączenia w tym kierunku (uproszczenie D33).
#[must_use]
pub fn leaves_map_without_connection(gb: &Gb, direction: u8) -> bool {
    use crate::hw::{PLAYER_DIR_DOWN, PLAYER_DIR_LEFT, PLAYER_DIR_RIGHT, PLAYER_DIR_UP};
    let w = &gb.wram;
    let (y, x) = (u16::from(w.y_coord), u16::from(w.x_coord));
    let (height, width) = (u16::from(w.current_map_height2), u16::from(w.current_map_width2));
    let (leaves, index) = match direction {
        PLAYER_DIR_UP => (y == 0, 0),
        PLAYER_DIR_DOWN => (y + 1 >= height, 1),
        PLAYER_DIR_LEFT => (x == 0, 2),
        PLAYER_DIR_RIGHT => (x + 1 >= width, 3),
        _ => (false, 0),
    };
    leaves && ConnectionHeader::read(gb, index).map == 0xFF
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::tests::test_gb;

    #[test]
    fn naglowek_polaczenia_w_obie_strony() {
        let mut gb = test_gb();
        let header = ConnectionHeader {
            map: 12,
            strip_src: 150,
            strip_dest: 0xC6EB,
            strip_length: 10,
            width: 10,
            y_align: 35,
            x_align: 0,
            view_pointer: 0xC809,
        };
        header.write(&mut gb, 0);
        assert_eq!(ConnectionHeader::read(&gb, 0), header);
        assert_eq!(gb.read_symbol("wNorthConnectionHeader+9"), Some(0x09));
        assert_eq!(gb.read_symbol("wSouthConnectionHeader"), Some(0));
    }

    /// `CheckMapConnections` do końca (z klatką przerwania).
    fn run(gb: &mut Gb) -> Next {
        let mut result = Next::EnterMap;
        {
            let mut task = crate::exec::Task::new(async {
                result = check_map_connections(gb).await;
                Ok(())
            });
            while task.step() == crate::exec::Step::Running {}
        }
        result
    }

    #[test]
    fn wyjscie_na_polnoc_przesuwa_wskaznik_o_polowe_x() {
        let mut gb = test_gb();
        ConnectionHeader {
            map: 12,
            strip_src: 0,
            strip_dest: 0,
            strip_length: 0,
            width: 10,
            y_align: 35,
            x_align: 0,
            view_pointer: 0xC809,
        }
        .write(&mut gb, 0);
        gb.wram.x_coord = 10;
        gb.wram.y_coord = 0xFF;
        gb.wram.current_map_width2 = 20;
        gb.wram.current_map_height2 = 18;
        assert_eq!(run(&mut gb), Next::LessDelay);
        assert_eq!((gb.wram.cur_map, gb.wram.y_coord, gb.wram.x_coord), (12, 35, 10));
        assert_eq!(gb.wram.current_tile_block_map_view_pointer, 0xC809 + 5);
        gb.wram.x_coord = 3;
        gb.wram.y_coord = 3;
        assert_eq!(run(&mut gb), Next::OverworldLoop);
    }
}
