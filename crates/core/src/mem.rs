//! Pamięć gry: zmienne WRAM i HRAM nazwane jak etykiety w `ram/wram.asm` i `ram/hram.asm`, rejestry I/O.
//!
//! Każde pole ma w rustdoc pełną etykietę i adres z `pokered.sym` (pokered `3c81434`, `make red`). Tabela
//! [`SYMBOLS`] łączy etykiety z polami — z niej korzystają trace'y (porównanie z emulatorem) i później pliki `.sav`.
//! Zgodność adresów z lokalnym `pokered.sym` sprawdza test w crate `rustred-asm`.
//!
//! W modelu są tylko zmienne używane przez przeniesione procedury; kolejne etapy dopisują następne.

use std::rc::Rc;

use crate::data::GameData;
use crate::golden::{bg_window_hash, fnv1a};
use crate::hw::{CYCLES_PER_FRAME, DIV_PERIOD_CYCLES, VBLANK_START_CYCLE};
use crate::port::HostPort;

/// Szerokość ekranu w kafelkach (`SCREEN_WIDTH`).
pub const SCREEN_WIDTH: usize = 20;
/// Wysokość ekranu w kafelkach (`SCREEN_HEIGHT`).
pub const SCREEN_HEIGHT: usize = 18;
/// Szerokość bloku w kafelkach (`BLOCK_WIDTH`, `constants/gfx_constants.asm`).
pub const BLOCK_WIDTH: usize = 4;
/// Wysokość bloku w kafelkach (`BLOCK_HEIGHT`).
pub const BLOCK_HEIGHT: usize = 4;
/// Szerokość widoku w blokach (`SCREEN_BLOCK_WIDTH`).
pub const SCREEN_BLOCK_WIDTH: usize = 6;
/// Wysokość widoku w blokach (`SCREEN_BLOCK_HEIGHT`).
pub const SCREEN_BLOCK_HEIGHT: usize = 5;
/// Szerokość `wSurroundingTiles` w kafelkach (`SURROUNDING_WIDTH` = 24).
pub const SURROUNDING_WIDTH: usize = SCREEN_BLOCK_WIDTH * BLOCK_WIDTH;
/// Wysokość `wSurroundingTiles` w kafelkach (`SURROUNDING_HEIGHT` = 20).
pub const SURROUNDING_HEIGHT: usize = SCREEN_BLOCK_HEIGHT * BLOCK_HEIGHT;
/// Szerokość ramki wokół mapy w `wOverworldMap`, w blokach (`MAP_BORDER`, `constants/map_data_constants.asm`).
pub const MAP_BORDER: usize = 3;
/// Rozmiar bufora `wOverworldMap` (`ds 1300` w `ram/wram.asm`).
pub const OVERWORLD_MAP_SIZE: usize = 1300;
/// Adres `wOverworldMap` w WRAM (z `pokered.sym`) — `wCurrentTileBlockMapViewPointer` wskazuje do tego bufora.
pub const W_OVERWORLD_MAP: u16 = 0xC6E8;

/// Zmienne HRAM (`ram/hram.asm`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hram {
    /// `hSoftReset` ($FF8A): ile jeszcze klatek trzymania A+B+START+SELECT do soft resetu.
    pub soft_reset: u8,
    /// `hJoyLast` ($FFB1): stan przycisków z poprzedniego wywołania `Joypad`.
    pub joy_last: u8,
    /// `hJoyReleased` ($FFB2): przyciski puszczone od poprzedniego wywołania `Joypad`.
    pub joy_released: u8,
    /// `hJoyPressed` ($FFB3): przyciski nowo wciśnięte.
    pub joy_pressed: u8,
    /// `hJoyHeld` ($FFB4): przyciski trzymane (po masce `wJoyIgnore`).
    pub joy_held: u8,
    /// `hJoy5` ($FFB5): wynik `JoypadLowSensitivity`.
    pub joy5: u8,
    /// `hJoy6` ($FFB6): `JoypadLowSensitivity` — 0 = nie zgłaszaj nic, gdy trzymane A lub B.
    pub joy6: u8,
    /// `hJoy7` ($FFB7): `JoypadLowSensitivity` — 0 = tylko nowo wciśnięte, inaczej trzymane z opóźnieniem.
    pub joy7: u8,
    /// `hRandomAdd` ($FFD3): losowy bajt (suma z `rDIV`), zwracany przez `Random`.
    pub random_add: u8,
    /// `hRandomSub` ($FFD4): drugi losowy bajt (różnica z `rDIV`).
    pub random_sub: u8,
    /// `hFrameCounter` ($FFD5): zmniejszany w każdym VBlank, dopóki nie dojdzie do 0.
    pub frame_counter: u8,
    /// `hVBlankOccurred` ($FFD6): `DelayFrame` ustawia 1, VBlank zeruje.
    pub vblank_occurred: u8,
    /// `hJoyInput` ($FFF8): surowy stan przycisków z `ReadJoypad` (1 = wciśnięty).
    pub joy_input: u8,
    /// `hDisableJoypadPolling` ($FFF9): różne od 0 = VBlank nie woła `ReadJoypad`.
    pub disable_joypad_polling: u8,
    /// `hSCX` ($FFAE): przewinięcie tła X, kopiowane do `rSCX` w VBlank.
    pub scx: u8,
    /// `hSCY` ($FFAF): przewinięcie tła Y, kopiowane do `rSCY` w VBlank.
    pub scy: u8,
    /// `hRedrawRowOrColumnMode` ($FFD0): 0 = nic, 1 = kolumna (`REDRAW_COL`), 2 = wiersz (`REDRAW_ROW`).
    pub redraw_row_or_column_mode: u8,
    /// `hRedrawRowOrColumnDest` ($FFD1): adres w `vBGMap0`, od którego VBlank przerysuje wiersz albo kolumnę.
    pub redraw_row_or_column_dest: u16,
    /// `hTilePlayerStandingOn` ($FF93): kafelek pod graczem (`UpdatePlayerSprite`); `UpdateNonPlayerSprite` używa
    /// tego samego bajtu na `$10 × numer sprite'a`.
    pub tile_player_standing_on: u8,
    /// `hCurrentSpriteOffset` ($FFDA): przesunięcie bieżącego sprite'a w `wSpriteStateData1/2` (`$10 × numer`).
    pub current_sprite_offset: u8,
    /// `hTextID` ($FF8C): numer tekstu do pokazania (0 = brak; sprite lub tabliczka przed graczem).
    pub text_id: u8,
    /// `hWarpDestinationMap` = `hPreviousTileset` = `hMapStride` = … ($FF8B, bajt roboczy z 16 nazwami w unii
    /// HRAM): mapa docelowa warpu, od `LoadMapHeader` poprzedni tileset, w `LoadTileBlockMap` szerokość wiersza
    /// i paska. Zapisy z numerem banku ROM (`hROMBankTemp`) nie są modelowane (D28). W tekstach i menu ten sam
    /// bajt to `hDownArrowBlinkCount1` (licznik migania ▼), a `hTextID` ($FF8C) to `hDownArrowBlinkCount2`.
    pub warp_destination_map: u8,
    /// `hVRAMSlot` ($FF8D): miejsce w VRAM sprite'a ładowanego w `LoadMapSpriteTilePatterns`.
    pub vram_slot: u8,
    /// `hFourTileSpriteCount` ($FF8E): liczba wczytanych sprite'ów 4-kafelkowych.
    pub four_tile_sprite_count: u8,
    /// `hWY` ($FFB0): pozycja okna (`$90` = poza ekranem, 0 = okno na całym ekranie); VBlank kopiuje do `rWY`.
    pub wy: u8,
    /// `hAutoBGTransferEnabled` ($FFBA): czy VBlank kopiuje `wTileMap` do VRAM (po trzecinie na klatkę).
    pub auto_bg_transfer_enabled: u8,
    /// `hAutoBGTransferPortion` ($FFBB): która trzecina ekranu w następnym VBlank.
    pub auto_bg_transfer_portion: u8,
    /// `hAutoBGTransferDest` ($FFBC): adres mapy tła docelowej (`vBGMap0`/`vBGMap1`).
    pub auto_bg_transfer_dest: u16,
    /// `hVBlankCopyBGSource` ($FFC1): adres w `wTileMap` dla `VBlankCopyBgMap` (młodszy bajt 0 = nic do kopii).
    pub vblank_copy_bg_source: u16,
    /// `hVBlankCopyBGDest` ($FFC3): adres w VRAM dla `VBlankCopyBgMap`.
    pub vblank_copy_bg_dest: u16,
    /// `hVBlankCopyBGNumRows` ($FFC5): liczba wierszy.
    pub vblank_copy_bg_num_rows: u8,
    /// `hInteractedWithBookshelf` ($FFDB): 0 = pokazano tekst półki.
    pub interacted_with_bookshelf: u8,
    /// `hCoordsInFrontOfPlayerMatch` ($FFEA): 0 = współrzędne przed graczem się zgadzają.
    pub coords_in_front_of_player_match: u8,
    /// `hItemAlreadyFound` ($FFEB): 0 = A obsłużył ukryty obiekt albo półkę (koniec iteracji `OverworldLoop`).
    pub item_already_found: u8,
    /// `hSavedMapTextPtr` ($FFEC): zapisany `wCurMapTextPtr` na czas tekstu predef.
    pub saved_map_text_ptr: u16,
    /// `hDidntFindAnyHiddenEvent` ($FFEE): $FF = brak ukrytego obiektu przed graczem.
    pub didnt_find_any_hidden_event: u8,
    /// `hClearLetterPrintingDelayFlags` ($FFF4): maska zerowana w `wLetterPrintingDelayFlags` przez `TextCommandProcessor`.
    pub clear_letter_printing_delay_flags: u8,
    /// `hUILayoutFlags` ($FFF6): `BIT_SINGLE_SPACED_LINES`, `BIT_DOUBLE_SPACED_MENU`.
    pub ui_layout_flags: u8,
    /// `hIsToggleableObjectOff` ($FFE5, = `hDividend2`): wynik `IsObjectHidden`.
    pub is_toggleable_object_off: u8,
    /// `hTileAnimations` ($FFD7): animacja kafelków tilesetu (`TILEANIM_*`); intro i tytuł zerują.
    pub tile_animations: u8,
    /// `hSpriteVRAMSlotAndFacing` ($FFE9): slot VRAM i kierunek sprite'a w animacji ruchu skryptowego.
    pub sprite_vram_slot_and_facing: u8,
    /// `hMovingBGTilesCounter1` ($FFD8): klatki do następnego kroku animacji wody i kwiatów.
    pub moving_bg_tiles_counter1: u8,
    /// `hStartTileID` ($FFE1): pierwszy kafelek obrazka w `CopyUncompressedPicToHL`.
    pub start_tile_id: u8,
    /// `hSerialConnectionStatus` ($FFAA): `CONNECTION_NOT_ESTABLISHED` po `Init`.
    pub serial_connection_status: u8,
}

impl Hram {
    /// `hDownArrowBlinkCount1` — ten sam bajt co [`Hram::warp_destination_map`] ($FF8B).
    pub fn down_arrow_blink_count1(&mut self) -> &mut u8 {
        &mut self.warp_destination_map
    }

    /// `hDownArrowBlinkCount2` — ten sam bajt co [`Hram::text_id`] ($FF8C).
    pub fn down_arrow_blink_count2(&mut self) -> &mut u8 {
        &mut self.text_id
    }
}

/// Zmienne WRAM (`ram/wram.asm`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wram {
    /// `wTileMap` ($C3A0): bufor ekranu 20×18 numerów kafelków, kopiowany do BG map w VBlank.
    pub tile_map: [u8; SCREEN_WIDTH * SCREEN_HEIGHT],
    /// `wSurroundingTiles` ($C508): 6×5 bloków wokół gracza rozpisanych na 24×20 kafelków (`LoadCurrentMapView`).
    pub surrounding_tiles: [u8; SURROUNDING_WIDTH * SURROUNDING_HEIGHT],
    /// `wOverworldMap` ($C6E8): bloki bieżącej mapy z ramką `MAP_BORDER` bloków obramowania.
    pub overworld_map: [u8; OVERWORLD_MAP_SIZE],
    /// `wJoyIgnore` ($CD6B): maska przycisków ignorowanych w `hJoyHeld` i `hJoyPressed`.
    pub joy_ignore: u8,
    /// `wUpdateSpritesEnabled` ($CFCB): 1 = `PrepareOAMData` aktualizuje sprite'y.
    pub update_sprites_enabled: u8,
    /// `wIgnoreInputCounter` ($D13A): licznik `CountDownIgnoreInputBitReset`.
    pub ignore_input_counter: u8,
    /// `wMapPalOffset` ($D35D): przesunięcie palety dla ciemnych map (`LoadGBPal`).
    pub map_pal_offset: u8,
    /// `wCurMap` ($D35E): numer bieżącej mapy.
    pub cur_map: u8,
    /// `wCurrentTileBlockMapViewPointer` ($D35F): adres lewego górnego bloku widoku w `wOverworldMap`.
    pub current_tile_block_map_view_pointer: u16,
    /// `wYCoord` ($D361): pozycja gracza Y w krokach 16×16.
    pub y_coord: u8,
    /// `wXCoord` ($D362): pozycja gracza X w krokach 16×16.
    pub x_coord: u8,
    /// `wYBlockCoord` ($D363): która połowa bloku w pionie (0 albo 1).
    pub y_block_coord: u8,
    /// `wXBlockCoord` ($D364): która połowa bloku w poziomie (0 albo 1).
    pub x_block_coord: u8,
    /// `wCurMapTileset` ($D367): numer tilesetu bieżącej mapy.
    pub cur_map_tileset: u8,
    /// `wCurMapHeight` ($D368): wysokość mapy w blokach.
    pub cur_map_height: u8,
    /// `wCurMapWidth` ($D369): szerokość mapy w blokach.
    pub cur_map_width: u8,
    /// `wMapBackgroundTile` ($D3AD): blok obramowania mapy.
    pub map_background_tile: u8,
    /// `wStatusFlags5` ($D730): m.in. `BIT_DISABLE_JOYPAD`.
    pub status_flags5: u8,
    /// `wStatusFlags6` ($D732): m.in. `BIT_GAME_TIMER_COUNTING`.
    pub status_flags6: u8,
    /// `wPlayTimeHours` ($DA41).
    pub play_time_hours: u8,
    /// `wPlayTimeMaxed` ($DA42): $FF = licznik czasu zatrzymany na 255 godzinach.
    pub play_time_maxed: u8,
    /// `wPlayTimeMinutes` ($DA43).
    pub play_time_minutes: u8,
    /// `wPlayTimeSeconds` ($DA44).
    pub play_time_seconds: u8,
    /// `wPlayTimeFrames` ($DA45).
    pub play_time_frames: u8,
    /// `wSpriteStateData1` ($C100): 16 sprite'ów po $10 bajtów (gracz = sprite 0); pola `SPRITESTATEDATA1_*`.
    pub sprite_state_data1: [u8; 0x100],
    /// `wSpriteStateData2` ($C200): 16 sprite'ów po $10 bajtów; pola `SPRITESTATEDATA2_*`.
    pub sprite_state_data2: [u8; 0x100],
    /// `wShadowOAM` ($C300): 40 wpisów OAM (Y, X, kafelek, atrybuty) kopiowanych do OAM w VBlank (DMA).
    pub shadow_oam: [u8; 0xA0],
    /// `wRedrawRowOrColumnSrcTiles` ($CBFC): 40 kafelków wiersza (2 × 20) albo kolumny (18 × 2) do przerysowania.
    pub redraw_row_or_column_src_tiles: [u8; SCREEN_WIDTH * 2],
    /// `wSimulatedJoypadStatesEnd` ($CCD3) i następne bajty: symulowane stany przycisków (czytane od końca).
    pub simulated_joypad_states: [u8; 64],
    /// `wEventFlags` ($D747): flagi zdarzeń (`NUM_EVENTS` = $A00 bitów).
    pub event_flags: [u8; 320],
    /// `wCheckFor180DegreeTurn` ($CC4B): 1 = przy następnym kierunku sprawdź obrót w miejscu.
    pub check_for_180_degree_turn: u8,
    /// `wNPCMovementScriptPointerTableNum` ($CC57): ≠ 0 = trwa skrypt ruchu NPC (gracz sterowany przez grę).
    pub npc_movement_script_pointer_table_num: u8,
    /// `wSimulatedJoypadStatesIndex` ($CD38): ile symulowanych stanów przycisków zostało.
    pub simulated_joypad_states_index: u8,
    /// `wUnusedOverrideSimulatedJoypadStatesIndex` ($CD3A): zerowany po końcu symulacji, poza tym nieużywany.
    pub unused_override_simulated_joypad_states_index: u8,
    /// `wOverrideSimulatedJoypadStatesMask` ($CD3B): przyciski, które przerywają symulację.
    pub override_simulated_joypad_states_mask: u8,
    /// `wMiscFlags` ($CD60): m.in. `BIT_TURNING` (2).
    pub misc_flags: u8,
    /// `wTilePlayerStandingOn` ($CF0E): kafelek pod graczem (pary kafelków, Surf).
    pub tile_player_standing_on: u8,
    /// `wFontLoaded` ($CFC4): bit `BIT_FONT_LOADED` = czcionka w VRAM (otwarte okno tekstu).
    pub font_loaded: u8,
    /// `wWalkCounter` ($CFC5): klatki animacji kroku do końca (8 → 0).
    pub walk_counter: u8,
    /// `wTileInFrontOfPlayer` ($CFC6): kafelek przed graczem.
    pub tile_in_front_of_player: u8,
    /// `wIsInBattle` ($D057): 0 = brak walki.
    pub is_in_battle: u8,
    /// `wCurOpponent` ($D059): ≠ 0 = walka rozpocznie się w `OverworldLoop`.
    pub cur_opponent: u8,
    /// `wOutOfBattleBlackout` ($D12D): ≠ 0 = wszystkie Pokémony padły poza walką; ten sam bajt to `wChosenMenuItem`
    /// (wybrana pozycja menu dwóch opcji).
    pub out_of_battle_blackout: u8,
    /// `wStepCounter` ($D13B): licznik kroków (zmniejszany po każdym kroku).
    pub step_counter: u8,
    /// `wNumberOfNoRandomBattleStepsLeft` ($D13C): kroki bez dzikich walk po walce.
    pub number_of_no_random_battle_steps_left: u8,
    /// `wNumSprites` ($D4E1): liczba sprite'ów NPC na mapie.
    pub num_sprites: u8,
    /// `wYOffsetSinceLastSpecialWarp` ($D4E2).
    pub y_offset_since_last_special_warp: u8,
    /// `wXOffsetSinceLastSpecialWarp` ($D4E3).
    pub x_offset_since_last_special_warp: u8,
    /// `wMapViewVRAMPointer` ($D526): adres lewego górnego kafelka widoku w `vBGMap0`.
    pub map_view_vram_pointer: u16,
    /// `wPlayerMovingDirection` ($D528): kierunek ruchu (`PLAYER_DIR_*`; 0 = stoi).
    pub player_moving_direction: u8,
    /// `wPlayerLastStopDirection` ($D529): kierunek, w którym gracz ostatnio stanął.
    pub player_last_stop_direction: u8,
    /// `wPlayerDirection` ($D52A): kierunek wybrany krzyżakiem (`PLAYER_DIR_*`).
    pub player_direction: u8,
    /// `wGrassTile` ($D535): kafelek trawy bieżącego tilesetu ($FF = brak).
    pub grass_tile: u8,
    /// `wWalkBikeSurfState` ($D700): 0 = pieszo, 1 = rower, 2 = Surf.
    pub walk_bike_surf_state: u8,
    /// `wPlayerJumpingYScreenCoordsIndex` ($D714): klatka skoku z półki.
    pub player_jumping_y_screen_coords_index: u8,
    /// `wStatusFlags2` ($D72C): m.in. `BIT_WILD_ENCOUNTER_COOLDOWN`.
    pub status_flags2: u8,
    /// `wStatusFlags3` ($D72D): m.in. `BIT_WARP_FROM_CUR_SCRIPT`, `BIT_ON_DUNGEON_WARP`.
    pub status_flags3: u8,
    /// `wStatusFlags4` ($D72E): m.in. `BIT_NO_BATTLES`.
    pub status_flags4: u8,
    /// `wStatusFlags7` ($D733): m.in. `BIT_TRAINER_BATTLE`.
    pub status_flags7: u8,
    /// `wMovementFlags` ($D736): `BIT_STANDING_ON_DOOR`, `BIT_EXITING_DOOR`, `BIT_STANDING_ON_WARP`,
    /// `BIT_LEDGE_OR_FISHING`, `BIT_SPINNING`.
    pub movement_flags: u8,
    /// `wSafariZoneGameOver` ($DA46).
    pub safari_zone_game_over: u8,
    /// `wNorthConnectionHeader` … `wEastConnectionHeader` ($D371, 4 × 11 bajtów, `map_connection_struct`): mapa,
    /// źródło paska (w porcie przesunięcie w blokach sąsiedniej mapy zamiast adresu ROM), cel paska, długość, szerokość,
    /// wyrównanie Y i X, wskaźnik widoku.
    pub map_connection_headers: [u8; 44],
    /// `wWarpEntries` ($D3AF): do 32 warpów po 4 bajty (Y, X, warp docelowy, mapa docelowa).
    pub warp_entries: [u8; 128],
    /// `wCurrentMapScriptFlags` ($D126): m.in. `BIT_CUR_MAP_LOADED_1/2`.
    pub current_map_script_flags: u8,
    /// `wStandingOnWarpPadOrHole` ($CD5B): 1 = pad teleportu, 2 = dziura.
    pub standing_on_warp_pad_or_hole: u8,
    /// `wLastMap` ($D365): mapa zewnętrzna, do której prowadzą warpy `LAST_MAP`.
    pub last_map: u8,
    /// `wCurMapConnections` ($D370): bity `NORTH_F`, `SOUTH_F`, `WEST_F`, `EAST_F`.
    pub cur_map_connections: u8,
    /// `wNumberOfWarps` ($D3AE).
    pub number_of_warps: u8,
    /// `wDestinationWarpID` ($D42F): numer warpu docelowego ($FF = brak).
    pub destination_warp_id: u8,
    /// `wCurrentMapHeight2` ($D524): wysokość mapy w krokach (2 × bloki).
    pub current_map_height2: u8,
    /// `wCurrentMapWidth2` ($D525): szerokość mapy w krokach.
    pub current_map_width2: u8,
    /// `wStatusFlags1` ($D728): m.in. `BIT_STRENGTH_ACTIVE`.
    pub status_flags1: u8,
    /// `wWarpedFromWhichWarp` ($D73B).
    pub warped_from_which_warp: u8,
    /// `wWarpedFromWhichMap` ($D73C).
    pub warped_from_which_map: u8,
    /// `wTopMenuItemY` ($CC24): wiersz pierwszej pozycji menu.
    pub top_menu_item_y: u8,
    /// `wTopMenuItemX` ($CC25): kolumna kursora menu.
    pub top_menu_item_x: u8,
    /// `wCurrentMenuItem` ($CC26): wybrana pozycja menu.
    pub current_menu_item: u8,
    /// `wTileBehindCursor` ($CC27): kafelek zasłonięty przez ▶.
    pub tile_behind_cursor: u8,
    /// `wMaxMenuItem` ($CC28): najwyższy numer pozycji.
    pub max_menu_item: u8,
    /// `wMenuWatchedKeys` ($CC29): przyciski kończące `HandleMenuInput`.
    pub menu_watched_keys: u8,
    /// `wLastMenuItem` ($CC2A): poprzednia pozycja (do starcia ▶).
    pub last_menu_item: u8,
    /// `wBattleAndStartSavedMenuItem` ($CC2D): zapamiętana pozycja menu START.
    pub battle_and_start_saved_menu_item: u8,
    /// `wMenuCursorLocation` ($CC30): adres ▶ w `wTileMap`.
    pub menu_cursor_location: u16,
    /// `wMenuJoypadPollCount` ($CC34): limit odczytów w `HandleMenuInput` (1 = poddaj się).
    pub menu_joypad_poll_count: u8,
    /// `wMenuWatchMovingOutOfBounds` ($CC37): wyjście poza menu kończy `HandleMenuInput`.
    pub menu_watch_moving_out_of_bounds: u8,
    /// `wTextDest` ($CC3A): adres pisania tekstu w `wTileMap`.
    pub text_dest: u16,
    /// `wDoNotWaitForButtonPressAfterDisplayingText` ($CC3C): bez czekania na A/B po tekście.
    pub do_not_wait_for_button_press_after_displaying_text: u8,
    /// `wEnteringCableClub` ($CC47): wejście do Cable Club.
    pub entering_cable_club: u8,
    /// `wMenuWrappingEnabled` ($CC4A): zawijanie kursora.
    pub menu_wrapping_enabled: u8,
    /// `wOptionsTextSpeedCursorX` ($CD3D): kursor TEXT SPEED; ten sam bajt to `wHiddenEventFunctionArgument`.
    pub options_text_speed_cursor_x: u8,
    /// `wOptionsBattleAnimCursorX` ($CD3E): kursor BATTLE ANIMATION; ten sam bajt to `wHiddenEventFunctionRomBank`.
    pub options_battle_anim_cursor_x: u8,
    /// `wOptionsBattleStyleCursorX` ($CD3F): kursor BATTLE STYLE; ten sam bajt to `wHiddenEventIndex`.
    pub options_battle_style_cursor_x: u8,
    /// `wOptionsCancelCursorX` ($CD40): kursor CANCEL; ten sam bajt to `wHiddenEventY`.
    pub options_cancel_cursor_x: u8,
    /// `wHiddenEventX` ($CD41): X ukrytego obiektu.
    pub hidden_event_x: u8,
    /// `wTileMapBackup2` ($CD81): kopia `wTileMap` (`SaveScreenTilesToBuffer2`).
    pub tile_map_backup2: [u8; 360],
    /// `wAutoTextBoxDrawingControl` ($CF0C): `BIT_NO_AUTO_TEXT_BOX`.
    pub auto_text_box_drawing_control: u8,
    /// `wTextPredefFlag` ($CF11): `BIT_TEXT_PREDEF`: tekst z `TextPredefs`.
    pub text_predef_flag: u8,
    /// `wSpriteIndex` ($CF13): kopia `hTextID` w `DisplayTextID`.
    pub sprite_index: u8,
    /// `wListMenuID` ($CF94): rodzaj listy.
    pub list_menu_id: u8,
    /// `wAnimCounter` ($D08B): licznik animacji w menu.
    pub anim_counter: u8,
    /// `wPartyMenuAnimMonEnabled` ($D09B): = `wTownMapSpriteBlinkingEnabled`.
    pub party_menu_anim_mon_enabled: u8,
    /// `wDisableVBlankWYUpdate` ($D0A0): VBlank nie kopiuje `hWY` do `rWY`.
    pub disable_vblank_wy_update: u8,
    /// `wWalkBikeSurfStateCopy` ($D11A): kopia przy menu START.
    pub walk_bike_surf_state_copy: u8,
    /// `wTextBoxID` ($D125): rodzaj ramki `DisplayTextBoxID`.
    pub text_box_id: u8,
    /// `wLinkState` ($D12B): `LINK_STATE_*`.
    pub link_state: u8,
    /// `wPlayerName` ($D158): imię gracza (`@` = koniec).
    pub player_name: [u8; 11],
    /// `wPartyCount` ($D163): liczba Pokémonów w drużynie.
    pub party_count: u8,
    /// `wRivalName` ($D34A): imię rywala.
    pub rival_name: [u8; 11],
    /// `wOptions` ($D355): TEXT SPEED (bity 0–3), `BIT_BATTLE_ANIMATION`, `BIT_BATTLE_SHIFT`.
    pub options: u8,
    /// `wLetterPrintingDelayFlags` ($D358): `BIT_FAST_TEXT_DELAY`, `BIT_TEXT_DELAY`.
    pub letter_printing_delay_flags: u8,
    /// `wCurMapTextPtr` ($D36C): tabela tekstów mapy (tu: znacznik `TextPredefs`, patrz `PrintPredefTextID`).
    pub cur_map_text_ptr: u16,
    /// `wSpriteSet` ($D39D): bieżący zestaw sprite'ów mapy zewnętrznej.
    pub sprite_set: [u8; 11],
    /// `wSpriteSetID` ($D3A8): numer zestawu.
    pub sprite_set_id: u8,
    /// `wNumSigns` ($D4B0): liczba tabliczek mapy.
    pub num_signs: u8,
    /// `wSignCoords` ($D4B1): pary (Y, X) tabliczek.
    pub sign_coords: [u8; 32],
    /// `wSignTextIDs` ($D4D1): numery tekstów tabliczek.
    pub sign_text_ids: [u8; 16],
    /// `wMapSpriteData` ($D4E4): po 2 bajty na NPC — ruch 2 i numer tekstu (z flagami trenera/przedmiotu bez nich).
    pub map_sprite_data: [u8; 32],
    /// `wMapSpriteExtraData` ($D504): klasa i numer trenera albo przedmiot.
    pub map_sprite_extra_data: [u8; 32],
    /// `wToggleableObjectFlags` ($D5A6): bit na obiekt przełączany (1 = ukryty).
    pub toggleable_object_flags: [u8; 32],
    /// `wToggleableObjectList` ($D5CE): pary (numer sprite'a, indeks globalny) obiektów mapy, koniec $FF.
    pub toggleable_object_list: [u8; 33],
    /// `wCurSpriteMovement2` ($CF14): bajt ruchu 2 bieżącego NPC.
    pub cur_sprite_movement2: u8,
    /// `wNPCMovementScriptSpriteOffset` ($CF17): sprite ze skryptem ruchu (`DoScriptedNPCMovement`).
    pub npc_movement_script_sprite_offset: u8,
    /// `wTownVisitedFlag` ($D70B): odwiedzone miasta (lot).
    pub town_visited_flag: [u8; 2],
    /// `wOnSGB` ($CF1B): SGB wykryte (`LoadSGB`); na DMG 0, więc `RunPaletteCommand` nic nie robi.
    pub on_sgb: u8,
    /// `wCurPartySpecies` ($CF91): bieżący gatunek (np. Pokémon z ekranu tytułowego).
    pub cur_party_species: u8,
    /// `wCurSpecies` ($D0B5): gatunek, którego nagłówek czyta `GetMonHeader`.
    pub cur_species: u8,
    /// `wBaseCoordX` ($D081): X bazowy (OAM Nidorino w intro).
    pub base_coord_x: u8,
    /// `wBaseCoordY` ($D082): Y bazowy.
    pub base_coord_y: u8,
    /// `wSaveFileStatus` ($D088): 1 = brak zapisu, 2 = zapis jest (`MainMenu`).
    pub save_file_status: u8,
    /// `wOptionsInitialized` ($D08A): OPTION otwarte z menu głównego.
    pub options_initialized: u8,
    /// `wIntroNidorinoBaseTile` ($D09F): pierwszy kafelek klatki Nidorino w OAM.
    pub intro_nidorino_base_tile: u8,
    /// `wDefaultMap` ($D07C): mapa domyślna (zerowana w `MainMenu`).
    pub default_map: u8,
    /// `wPartyAndBillsPCSavedMenuItem` ($CC2B) i `wBagSavedMenuItem` ($CC2C): zapamiętane pozycje menu drużyny/PC
    /// i plecaka.
    pub party_and_bills_pc_saved_menu_item: [u8; 2],
    /// `wPlayerMoveListIndex` ($CC2E): pozycja na liście ruchów w walce.
    pub player_move_list_index: u8,
    /// `wElite4Flags` ($D734): flagi Elite Four (zerowane w `PrepareTitleScreen`).
    pub elite4_flags: u8,
    /// `wTwoOptionMenuID` ($D12C): rodzaj menu dwóch opcji (`YES_NO_MENU`…), bit 7 — druga opcja domyślnie.
    pub two_option_menu_id: u8,
    /// `wMenuExitMethod` ($D12E): `CHOSE_FIRST_ITEM` = 1, `CHOSE_SECOND_ITEM` = 2.
    pub menu_exit_method: u8,
    /// `wPartyMons` ($D16B): 6 × `party_struct` (44 bajty: gatunek, HP, poziom, status, typy, ruchy, OT, doświadczenie, EV, DV, PP, statystyki).
    pub party_mons: [u8; 264],
    /// `wPartyMonOT` ($D273): 6 imion trenera (po `NAME_LENGTH`).
    pub party_mon_ot: [u8; 66],
    /// `wPartyMonNicks` ($D2B5): 6 przezwisk.
    pub party_mon_nicks: [u8; 66],
    /// `wPokedexOwned` ($D2F7): flagi złapanych (bit = numer Pokédexu − 1).
    pub pokedex_owned: [u8; 19],
    /// `wPokedexSeen` ($D30A): flagi widzianych.
    pub pokedex_seen: [u8; 19],
    /// `wRivalStarter` ($D715): starter rywala.
    pub rival_starter: u8,
    /// `wPlayerStarter` ($D717): starter gracza.
    pub player_starter: u8,
    /// `wPokedexNum` ($D11E, też `wNamedObjectIndex`): numer Pokédexu albo obiektu do `GetName`.
    pub pokedex_num: u8,
    /// `wCurEnemyLevel` ($D127): poziom dodawanego Pokémona (`AddPartyMon`).
    pub cur_enemy_level: u8,
    /// `wMonHeader` ($D0B8): nagłówek gatunku z `BaseStats` (`GetMonHeader`).
    pub mon_header: [u8; 28],
    /// `wWhichPokemon` ($CF92): pozycja w drużynie.
    pub which_pokemon: u8,
    /// `wNPCMovementScriptFunctionNum` ($CF10): krok skryptu ruchu (`RunNPCMovementScript`).
    pub npc_movement_script_function_num: u8,
    /// `wNPCMovementScriptBank` ($CC58): bank ROM skryptu ruchu (port go nie używa).
    pub npc_movement_script_bank: u8,
    /// `wNPCNumScriptedSteps` ($CF0F): liczba kroków z `MoveSprite`.
    pub npc_num_scripted_steps: u8,
    /// `wNPCMovementDirections2Index` ($CD37): pozycja w `wNPCMovementDirections2` (`DoScriptedNPCMovement`).
    pub npc_movement_directions2_index: u8,
    /// `wScriptedNPCWalkCounter` ($CF18): klatki do następnego kroku NPC w `DoScriptedNPCMovement` (8 na krok).
    pub scripted_npc_walk_counter: u8,
    /// `wToggleableObjectIndex` ($CC4D): globalny numer obiektu dla `ShowObject`/`HideObject`.
    pub toggleable_object_index: u8,
    /// `wEmotionBubbleSpriteIndex` ($CD4F): sprite, nad którym jest dymek.
    pub emotion_bubble_sprite_index: u8,
    /// `wWhichEmotionBubble` ($CD50): rodzaj dymku (`EXCLAMATION_BUBBLE` = 0).
    pub which_emotion_bubble: u8,
    /// `wOakWalkedToPlayer` ($CF0D): Oak doszedł do gracza w Pallet Town (wybór tekstu).
    pub oak_walked_to_player: u8,
    /// `wRLEByteCount` ($CCD2): liczba bajtów zapisanych przez `DecodeRLEList`.
    pub rle_byte_count: u8,
    /// `wMovingBGTilesCounter2` ($D085): faza animacji wody (0–7) i kwiatów.
    pub moving_bg_tiles_counter2: u8,
    /// `wStringBuffer` ($CF4B): bufor napisu (ekran imienia: wpisywane imię).
    pub string_buffer: [u8; 20],
    /// `wNameBuffer` ($CD6D): bufor imienia (`GetDefaultName` kopiuje tu 20 bajtów z ROM-u).
    pub name_buffer: [u8; 20],
    /// `wSpriteFlipped` ($D0AA): obrazek z przodu odbity w poziomie (`LoadFlippedFrontSpriteByMonIndex`).
    pub sprite_flipped: u8,
    /// `wNumBagItems` ($D31D): liczba przedmiotów w plecaku.
    pub num_bag_items: u8,
    /// `wBagItems` ($D31E): pary (przedmiot, ilość) zakończone $FF.
    pub bag_items: [u8; 41],
    /// `wPlayerMoney` ($D347): pieniądze w BCD (3 bajty, od najstarszego).
    pub player_money: [u8; 3],
    /// `wObtainedBadges` ($D356) i `wUnusedObtainedBadges`: odznaki.
    pub obtained_badges: [u8; 2],
    /// `wPlayerID` ($D359): numer gracza (losowany w `InitPlayerData`).
    pub player_id: [u8; 2],
    /// `wNumBoxItems` ($D53A): liczba przedmiotów w PC.
    pub num_box_items: u8,
    /// `wBoxItems` ($D53B): pary (przedmiot, ilość) w PC zakończone $FF.
    pub box_items: [u8; 101],
    /// `wPlayerCoins` ($D5A4): żetony w BCD.
    pub player_coins: [u8; 2],
    /// `wGameProgressFlags` ($D5F0–$D6B7): numery skryptów map i inne postępy (zerowane w `InitPlayerData`).
    pub game_progress_flags: [u8; 200],
    /// `wDestinationMap` ($D71A): mapa docelowa warpu specjalnego.
    pub destination_map: u8,
    /// `wUnusedPlayerDataByte` ($D71B): `InitPlayerData` wpisuje $FF.
    pub unused_player_data_byte: u8,
    /// `wBoxCount` ($DA80): liczba Pokémonów w bieżącym pudełku.
    pub box_count: u8,
    /// `wBoxSpecies` ($DA81): gatunki w pudełku zakończone $FF.
    pub box_species: [u8; 21],
    /// `wPartySpecies` ($D164): gatunki w drużynie zakończone $FF.
    pub party_species: [u8; 7],
    /// `wMonDataLocation` ($CC49): skąd brać dane Pokémona (0 = drużyna).
    pub mon_data_location: u8,
    /// `wNPCMovementDirections` ($CC5B–$CCD1, 119 bajtów unii do `wRLEByteCount`): lista kroków `MoveSprite`; ta sama pamięć to
    /// `wMonPartySpritesSavedOAM` (kopia OAM ikon drużyny), `wNPCMovementDirections2` ($CC97) i `wNumStepsToTake`
    /// ($CCA1). Dalsze bajty listy (do $CD0E) leżą w `wSimulatedJoypadStatesEnd`.
    pub npc_movement_directions: [u8; 119],
    /// `wItemQuantity` ($CF96): ilość przedmiotu.
    pub item_quantity: u8,
    /// `wNamingScreenNameLength` ($CEE9): długość wpisywanego imienia.
    pub naming_screen_name_length: u8,
    /// `wNamingScreenSubmitName` ($CEEA): 1 = zatwierdź imię (START albo ED).
    pub naming_screen_submit_name: u8,
    /// `wAlphabetCase` ($CEEB): 0 = wielkie litery, 1 = małe.
    pub alphabet_case: u8,
    /// `wNamingScreenLetter` ($CEED): litera pod kursorem.
    pub naming_screen_letter: u8,
    /// `wNamingScreenType` ($D07D): `NAME_PLAYER_SCREEN`, `NAME_RIVAL_SCREEN`, `NAME_MON_SCREEN`.
    pub naming_screen_type: u8,
}

impl Default for Wram {
    #[allow(clippy::too_many_lines)] // jedno pole na zmienną WRAM
    fn default() -> Self {
        Self {
            tile_map: [0; SCREEN_WIDTH * SCREEN_HEIGHT],
            surrounding_tiles: [0; SURROUNDING_WIDTH * SURROUNDING_HEIGHT],
            overworld_map: [0; OVERWORLD_MAP_SIZE],
            joy_ignore: 0,
            update_sprites_enabled: 0,
            ignore_input_counter: 0,
            map_pal_offset: 0,
            cur_map: 0,
            current_tile_block_map_view_pointer: 0,
            y_coord: 0,
            x_coord: 0,
            y_block_coord: 0,
            x_block_coord: 0,
            cur_map_tileset: 0,
            cur_map_height: 0,
            cur_map_width: 0,
            map_background_tile: 0,
            status_flags5: 0,
            status_flags6: 0,
            play_time_hours: 0,
            play_time_maxed: 0,
            play_time_minutes: 0,
            play_time_seconds: 0,
            play_time_frames: 0,
            sprite_state_data1: [0; 0x100],
            sprite_state_data2: [0; 0x100],
            shadow_oam: [0; 0xA0],
            redraw_row_or_column_src_tiles: [0; SCREEN_WIDTH * 2],
            simulated_joypad_states: [0; 64],
            event_flags: [0; 320],
            check_for_180_degree_turn: 0,
            npc_movement_script_pointer_table_num: 0,
            simulated_joypad_states_index: 0,
            unused_override_simulated_joypad_states_index: 0,
            override_simulated_joypad_states_mask: 0,
            misc_flags: 0,
            tile_player_standing_on: 0,
            font_loaded: 0,
            walk_counter: 0,
            tile_in_front_of_player: 0,
            is_in_battle: 0,
            cur_opponent: 0,
            out_of_battle_blackout: 0,
            step_counter: 0,
            number_of_no_random_battle_steps_left: 0,
            num_sprites: 0,
            y_offset_since_last_special_warp: 0,
            x_offset_since_last_special_warp: 0,
            map_view_vram_pointer: 0,
            player_moving_direction: 0,
            player_last_stop_direction: 0,
            player_direction: 0,
            grass_tile: 0,
            walk_bike_surf_state: 0,
            player_jumping_y_screen_coords_index: 0,
            status_flags2: 0,
            status_flags3: 0,
            status_flags4: 0,
            status_flags7: 0,
            movement_flags: 0,
            safari_zone_game_over: 0,
            map_connection_headers: [0; 44],
            warp_entries: [0; 128],
            current_map_script_flags: 0,
            standing_on_warp_pad_or_hole: 0,
            last_map: 0,
            cur_map_connections: 0,
            number_of_warps: 0,
            destination_warp_id: 0,
            current_map_height2: 0,
            current_map_width2: 0,
            status_flags1: 0,
            warped_from_which_warp: 0,
            warped_from_which_map: 0,
            top_menu_item_y: 0,
            top_menu_item_x: 0,
            current_menu_item: 0,
            tile_behind_cursor: 0,
            max_menu_item: 0,
            menu_watched_keys: 0,
            last_menu_item: 0,
            battle_and_start_saved_menu_item: 0,
            menu_cursor_location: 0,
            menu_joypad_poll_count: 0,
            menu_watch_moving_out_of_bounds: 0,
            text_dest: 0,
            do_not_wait_for_button_press_after_displaying_text: 0,
            entering_cable_club: 0,
            menu_wrapping_enabled: 0,
            options_text_speed_cursor_x: 0,
            options_battle_anim_cursor_x: 0,
            options_battle_style_cursor_x: 0,
            options_cancel_cursor_x: 0,
            hidden_event_x: 0,
            tile_map_backup2: [0; 360],
            auto_text_box_drawing_control: 0,
            text_predef_flag: 0,
            sprite_index: 0,
            list_menu_id: 0,
            anim_counter: 0,
            party_menu_anim_mon_enabled: 0,
            disable_vblank_wy_update: 0,
            walk_bike_surf_state_copy: 0,
            text_box_id: 0,
            link_state: 0,
            player_name: [0x50; 11],
            party_count: 0,
            rival_name: [0x50; 11],
            options: 0,
            letter_printing_delay_flags: 0,
            cur_map_text_ptr: 0,
            sprite_set: [0x50; 11],
            sprite_set_id: 0,
            num_signs: 0,
            sign_coords: [0; 32],
            sign_text_ids: [0; 16],
            map_sprite_data: [0; 32],
            map_sprite_extra_data: [0; 32],
            toggleable_object_flags: [0; 32],
            toggleable_object_list: [0; 33],
            cur_sprite_movement2: 0,
            npc_movement_script_sprite_offset: 0,
            town_visited_flag: [0; 2],
            on_sgb: 0,
            cur_party_species: 0,
            cur_species: 0,
            base_coord_x: 0,
            base_coord_y: 0,
            save_file_status: 0,
            options_initialized: 0,
            intro_nidorino_base_tile: 0,
            default_map: 0,
            party_and_bills_pc_saved_menu_item: [0; 2],
            player_move_list_index: 0,
            elite4_flags: 0,
            two_option_menu_id: 0,
            menu_exit_method: 0,
            party_mons: [0; 264],
            party_mon_ot: [0; 66],
            party_mon_nicks: [0; 66],
            pokedex_owned: [0; 19],
            pokedex_seen: [0; 19],
            rival_starter: 0,
            player_starter: 0,
            pokedex_num: 0,
            cur_enemy_level: 0,
            mon_header: [0; 28],
            which_pokemon: 0,
            npc_movement_script_function_num: 0,
            npc_movement_script_bank: 0,
            npc_num_scripted_steps: 0,
            npc_movement_directions2_index: 0,
            scripted_npc_walk_counter: 0,
            toggleable_object_index: 0,
            emotion_bubble_sprite_index: 0,
            which_emotion_bubble: 0,
            oak_walked_to_player: 0,
            rle_byte_count: 0,
            moving_bg_tiles_counter2: 0,
            string_buffer: [0; 20],
            name_buffer: [0; 20],
            sprite_flipped: 0,
            num_bag_items: 0,
            bag_items: [0; 41],
            player_money: [0; 3],
            obtained_badges: [0; 2],
            player_id: [0; 2],
            num_box_items: 0,
            box_items: [0; 101],
            player_coins: [0; 2],
            game_progress_flags: [0; 200],
            destination_map: 0,
            unused_player_data_byte: 0,
            box_count: 0,
            box_species: [0; 21],
            party_species: [0; 7],
            mon_data_location: 0,
            npc_movement_directions: [0; 119],
            item_quantity: 0,
            naming_screen_name_length: 0,
            naming_screen_submit_name: 0,
            alphabet_case: 0,
            naming_screen_letter: 0,
            naming_screen_type: 0,
        }
    }
}

impl Wram {
    /// Bajt `wSpriteStateData1` pod przesunięciem `offset` (`$10 × sprite + pole`), jak `ld h, HIGH(wSpriteStateData1)`.
    #[must_use]
    pub fn spr1(&self, offset: u8) -> u8 {
        self.sprite_state_data1
            .get(usize::from(offset))
            .copied()
            .unwrap_or(0)
    }

    /// Zapis bajtu `wSpriteStateData1`.
    pub fn set_spr1(&mut self, offset: u8, value: u8) {
        if let Some(slot) = self.sprite_state_data1.get_mut(usize::from(offset)) {
            *slot = value;
        }
    }

    /// Bajt `wSpriteStateData2` pod przesunięciem `offset`.
    #[must_use]
    pub fn spr2(&self, offset: u8) -> u8 {
        self.sprite_state_data2
            .get(usize::from(offset))
            .copied()
            .unwrap_or(0)
    }

    /// Zapis bajtu `wSpriteStateData2`.
    pub fn set_spr2(&mut self, offset: u8, value: u8) {
        if let Some(slot) = self.sprite_state_data2.get_mut(usize::from(offset)) {
            *slot = value;
        }
    }

    /// Sprawdza flagę zdarzenia (`CheckEvent`): bit `index % 8` bajtu `wEventFlags + index / 8`.
    #[must_use]
    pub fn event(&self, index: u16) -> bool {
        self.event_flags
            .get(usize::from(index / 8))
            .is_some_and(|byte| byte & (1 << (index % 8)) != 0)
    }

    /// Ustawia (`SetEvent`) albo zeruje (`ResetEvent`) flagę zdarzenia `index`.
    pub fn set_event(&mut self, index: u16, on: bool) {
        if let Some(byte) = self.event_flags.get_mut(usize::from(index / 8)) {
            let mask = 1 << (index % 8);
            if on {
                *byte |= mask;
            } else {
                *byte &= !mask;
            }
        }
    }

    /// Kafelek `wTileMap` w kolumnie `x`, wierszu `y` (`coord`/`lda_coord`); `None` poza ekranem.
    #[must_use]
    pub fn tile(&self, x: usize, y: usize) -> Option<u8> {
        if x >= SCREEN_WIDTH {
            return None;
        }
        self.tile_map
            .get(y.checked_mul(SCREEN_WIDTH)?.checked_add(x)?)
            .copied()
    }

    /// Ustawia kafelek `wTileMap`; poza ekranem nic nie robi i zwraca `false`.
    pub fn set_tile(&mut self, x: usize, y: usize, tile: u8) -> bool {
        if x >= SCREEN_WIDTH {
            return false;
        }
        let Some(index) = y.checked_mul(SCREEN_WIDTH).and_then(|row| row.checked_add(x)) else {
            return false;
        };
        match self.tile_map.get_mut(index) {
            Some(slot) => {
                *slot = tile;
                true
            }
            None => false,
        }
    }
}

/// Rejestry I/O, które gra zapisuje i czyta.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Io {
    /// `rBGP` ($FF47): paleta tła.
    pub bgp: u8,
    /// `rOBP0` ($FF48): paleta sprite'ów 0.
    pub obp0: u8,
    /// `rOBP1` ($FF49): paleta sprite'ów 1.
    pub obp1: u8,
    /// `rSCY` ($FF42): przewinięcie tła Y widziane przez LCD.
    pub scy: u8,
    /// `rSCX` ($FF43): przewinięcie tła X widziane przez LCD.
    pub scx: u8,
    /// `rWY` ($FF4A): górna krawędź okna (`rWX` = 7); od 144 w górę okna nie widać.
    pub wy: u8,
    /// `rWX` ($FF4B): lewa krawędź okna + 7 (`MovePicLeft` przesuwa nim obrazek; zwykle 7).
    pub wx: u8,
    /// `rLCDC` ($FF40): LCD wł./wył. (`B_LCDC_ENABLE`), mapa okna i tła, blok kafelków tła, sprite'y, tło.
    /// `EnableLCD`/`DisableLCD` zmieniają tylko bit 7; od niego zależy, czy kopie do VRAM idą przez VBlank (klatki),
    /// czy od razu.
    pub lcdc: u8,
    /// `rSCX` na początku rysowanej klatki (po ostatnim VBlank) — punkt wyjścia efektów rastrowych.
    pub scx_line0: u8,
    /// Zapisy `rSCX` w trakcie rysowania klatki (linia `rLY`, wartość) — efekt rastrowy ekranu tytułowego
    /// (`ScrollTitleScreenGameVersion`, `_TitleScroll`); tylko do obrazu, czyszczone w VBlank.
    pub raster_scx: Vec<(u8, u8)>,
}

impl Io {
    /// Czy LCD jest włączony (`rLCDC` bit `B_LCDC_ENABLE`).
    #[must_use]
    pub fn lcd_on(&self) -> bool {
        self.lcdc & crate::hw::LCDC_ON != 0
    }
}

/// Adres `vBGMap0` (mapa tła 32×32 kafelki).
pub const V_BG_MAP0: u16 = 0x9800;

/// Liczba kafelków w VRAM ($8000–$97FF, po 16 bajtów).
pub const VRAM_TILES: usize = 384;
/// Indeks pierwszego kafelka `vChars1` ($8800).
pub const V_CHARS1: u16 = 128;
/// Indeks pierwszego kafelka `vChars2` ($9000).
pub const V_CHARS2: u16 = 256;

/// Pamięć obrazu (VRAM i OAM): kafelki, obie mapy tła i tablica sprite'ów widziana przez LCD.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vram {
    /// `vBGMap0` ($9800): 32×32 numerów kafelków tła; ekran to okno 20×18 przesunięte o `rSCX`/`rSCY`.
    pub bg_map0: [u8; 1024],
    /// `vBGMap1` ($9C00): druga mapa — okno (`rWY`), teksty i menu; w intro także tło (`B_LCDC_BG_MAP`).
    pub bg_map1: [u8; 1024],
    /// Kafelki $8000–$97FF jako indeksy kolorów 0–3; indeks = (adres − $8000) / 16: `vChars0` 0–127,
    /// `vChars1` 128–255, `vChars2` 256–383. Sprite `t` to kafelek `t`; kafelek tła `t` przy `LCDC_BLOCK21`
    /// to `t` dla `t` ≥ $80 i 256 + `t` poniżej — dlatego czcionka (`vFont` = `vChars1`) nadpisuje górną połowę
    /// grafik sprite'ów (stąd `InitMapSprites` w `CloseTextDisplay`).
    pub tiles: Vec<crate::data::Tile>,
    /// OAM ($FE00): 40 wpisów skopiowanych z `wShadowOAM` przez DMA w VBlank (`hDMARoutine`).
    pub oam: [u8; 0xA0],
    /// Kopie czekające na VBlank (`hVBlankCopySize/Dest`, `hVBlankCopyDoubleSize/Dest`; `CopyVideoData`,
    /// `CopyVideoDataDouble`): indeks kafelka VRAM i grafika (w oryginale źródło w ROM-ie).
    pub pending_copy: Vec<(u16, crate::data::Tile)>,
}

impl Default for Vram {
    fn default() -> Self {
        Self {
            bg_map0: [0; 1024],
            bg_map1: [0; 1024],
            tiles: vec![[0; 64]; VRAM_TILES],
            oam: [0; 0xA0],
            pending_copy: Vec::new(),
        }
    }
}

impl Vram {
    /// Kafelek sprite'a `id` (`vChars0`/`vChars1`).
    #[must_use]
    pub fn obj_tile(&self, id: u8) -> Option<&crate::data::Tile> {
        self.tiles.get(usize::from(id))
    }

    /// Kafelek tła `id` przy danym `rLCDC` (`LCDC_BLOCK01`: od $8000; `LCDC_BLOCK21`: $00–$7F z `vChars2`).
    #[must_use]
    pub fn bg_tile(&self, id: u8, lcdc: u8) -> Option<&crate::data::Tile> {
        let index = if lcdc & crate::hw::LCDC_BLOCK01 != 0 || id >= 0x80 {
            usize::from(id)
        } else {
            usize::from(V_CHARS2) + usize::from(id)
        };
        self.tiles.get(index)
    }

    /// Zapisuje kafelki od indeksu `first` od razu (LCD wyłączony: `FarCopyData2`, `CopyData` do VRAM); kafelki
    /// poza VRAM są pomijane.
    pub fn write_tiles(&mut self, first: u16, tiles: &[crate::data::Tile]) {
        for (index, tile) in (usize::from(first)..).zip(tiles) {
            if let Some(slot) = self.tiles.get_mut(index) {
                *slot = *tile;
            }
        }
    }

    /// Zapisuje bajt 2bpp pod adresem `$8000 + offset` (`offset` < $1800): zmienia jeden wiersz pikseli kafelka
    /// (stan startowy trace'u `start walka`).
    pub fn set_byte_2bpp(&mut self, offset: usize, value: u8) {
        let (tile, byte) = (offset / 16, offset % 16);
        let (row, plane) = (byte / 2, byte % 2);
        let Some(tile) = self.tiles.get_mut(tile) else {
            return;
        };
        for bit in 0..8 {
            let Some(pixel) = tile.get_mut(row * 8 + bit) else {
                return;
            };
            let mask = 1_u8 << plane;
            if value & (0x80 >> bit) != 0 {
                *pixel |= mask;
            } else {
                *pixel &= !mask;
            }
        }
    }

    /// Bajty 2bpp kafelków `range` w kolejności VRAM (do skrótów golden: `#vChars0`…).
    #[must_use]
    pub fn tiles_2bpp(&self, range: std::ops::Range<usize>) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(range.len() * 16);
        for tile in self.tiles.get(range).unwrap_or(&[]) {
            for row in tile.as_chunks::<8>().0 {
                let (mut low, mut high) = (0_u8, 0_u8);
                for (bit, color) in row.iter().enumerate() {
                    let mask = 0x80_u8 >> bit;
                    if color & 1 != 0 {
                        low |= mask;
                    }
                    if color & 2 != 0 {
                        high |= mask;
                    }
                }
                bytes.push(low);
                bytes.push(high);
            }
        }
        bytes
    }
}

/// Model rejestru `rDIV` ($FF04), który zwiększa się co 256 cykli procesora.
///
/// # Zgodność ze sprzętem
/// Na GB wartość `rDIV` w chwili odczytu zależy od dokładnej liczby cykli wykonanych od włączenia — tego port
/// wysokiego poziomu nie zna. Model liczy cykle z numeru klatki: odczyt w VBlank klatki `n` to
/// `n × 70 224 + 65 664 + offset` cykli, gdzie `offset` (ziarno) przybliża czas obsługi przerwania przed `Random`.
/// Dzięki temu losowość jest deterministyczna i powtarzalna, ale **nie** jest tą samą sekwencją co na GB.
/// Do porównań z emulatorem testy wstrzykują `hRandomAdd`/`hRandomSub` z golden trace'u (decyzja D11).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DivModel {
    /// Dodatkowe cykle od początku VBlank do pierwszego odczytu `rDIV` (ziarno losowości).
    pub offset: u64,
}

impl DivModel {
    /// Wartość `rDIV` po `extra_cycles` cyklach od początku VBlank klatki `frame`.
    #[must_use]
    pub fn read(&self, frame: u64, extra_cycles: u64) -> u8 {
        let cycle = frame
            .wrapping_mul(CYCLES_PER_FRAME)
            .wrapping_add(VBLANK_START_CYCLE)
            .wrapping_add(self.offset)
            .wrapping_add(extra_cycles);
        // DIV to 8 górnych bitów 16-bitowego licznika cykli: przekręca się co 65 536 cykli (zamierzone).
        ((cycle / DIV_PERIOD_CYCLES) & 0xFF) as u8
    }
}

/// Zapis wybranych kolumn w każdej klatce (trace): w chwili VBlank, zanim wykona się obsługa przerwania,
/// czyli w stanie, w jakim kod gry zostawił pamięć przed `DelayFrame`.
///
/// Kolumny to etykiety z `pokered.sym` (`wXCoord`, `wSpritePlayerStateData1+4`) albo skróty `#…`
/// ([`Gb::read_column`]) — te same co w golden trace'ach z emulatora.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Trace {
    /// Nazwy kolumn.
    pub columns: Vec<String>,
    /// Jeden wiersz na klatkę: wartości w kolejności [`Trace::columns`] (`None` = kolumny nie ma w modelu).
    pub rows: Vec<Vec<Option<u32>>>,
}

/// Wartości `hRandomAdd`/`hRandomSub` wstrzykiwane po każdym `Random` (tylko testy zgodności, D11).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RandomScript {
    /// Pary (`hRandomAdd`, `hRandomSub`) na kolejne wywołania `Random`.
    pub values: Vec<(u8, u8)>,
    /// Indeks następnej pary.
    pub next: usize,
    /// Klatka trace'u każdej pary (pusta, gdy nieznana): wyrocznia `VBlank` w pętlach z `Random` (ETAP R9b1).
    pub frames: Vec<usize>,
    /// Pary zapisane przez `Random_` przed `VBlank`, który przerwał `Random` (klatka, `hRandomAdd`, `hRandomSub`).
    pub interrupted: Vec<(usize, u8, u8)>,
}

impl Gb {
    /// W testach zgodności: następne `Random` należy do późniejszej klatki trace'u niż bieżąca — przed nim musi
    /// wypaść `VBlank` (pętla z `Random` w środku długiej pracy, np. `RandomizeDamage`). Poza testami `false`.
    #[must_use]
    pub fn random_needs_vblank(&self) -> bool {
        self.random_script.as_ref().is_some_and(|script| {
            script
                .frames
                .get(script.next)
                .is_some_and(|&frame| u64::try_from(frame).is_ok_and(|f| f > self.frame))
        })
    }

    /// W testach zgodności: gdy `VBlank` z [`Gb::random_needs_vblank`] przerywa samo `Random` (już po zapisie nowej
    /// pary przez `Random_`), wpisuje tę parę do `hRandomAdd`/`hRandomSub`; przerwane wywołanie zwróci potem wynik
    /// `Random` z `VBlank` (następna para listy).
    pub fn apply_random_interrupt(&mut self) {
        let frame = usize::try_from(self.frame).unwrap_or(usize::MAX);
        let pair = self
            .random_script
            .as_ref()
            .and_then(|script| script.interrupted.iter().find(|(key, _, _)| *key == frame))
            .map(|&(_, add, sub)| (add, sub));
        if let Some((add, sub)) = pair {
            self.hram.random_add = add;
            self.hram.random_sub = sub;
        }
    }
}

/// Cały stan Game Boya widziany przez procedury gry.
#[derive(Debug, Clone)]
pub struct Gb {
    /// Zmienne HRAM.
    pub hram: Hram,
    /// Zmienne WRAM.
    pub wram: Wram,
    /// Rejestry I/O.
    pub io: Io,
    /// Pamięć obrazu.
    pub vram: Vram,
    /// Model `rDIV`.
    pub div: DivModel,
    /// Liczba przerwań VBlank od startu (czas w klatkach).
    pub frame: u64,
    /// Port hosta (przyciski).
    pub port: Rc<HostPort>,
    /// Dane gry z pokered.
    pub data: Rc<GameData>,
    /// Rejestrator klatek (testy, golden trace); `None` = wyłączony.
    pub trace: Option<Trace>,
    /// Wstrzykiwanie losowości z golden trace'u; `None` = losowość z modelu `rDIV`.
    pub random_script: Option<RandomScript>,
    /// Klatka i liczba wywołań `Random_` w niej (ETAP R25): kolejne losowania w tej samej klatce czytają `rDIV`
    /// później (pętle losowania do skutku, np. `RandomizeDamage`).
    pub random_calls: (u64, u64),
    /// Klatka jest prawie wypełniona pracą procesora (po `CloseTextDisplay`: `LoadCurrentMapView` i `UpdateSprites`)
    /// — w grze kolejne `UpdateSprites` zaczyna się po VBlank ([`crate::home::update_sprites::update_sprites_split`], D57).
    /// Zeruje go każdy VBlank.
    pub frame_full: bool,
    /// Klatki z pracą przekraczającą klatkę z golden trace'u (numer wiersza, wywołania `UpdateSprites` przed VBlank,
    /// sprite przerwanego wywołania);
    /// `None` = przybliżenie [`Gb::frame_full`] (D57).
    pub sprite_interrupts: Option<Vec<crate::golden::SpriteInterrupt>>,
    /// Wywołania `UpdateSprites` od ostatniego VBlank (do porównania z [`Gb::sprite_interrupts`]).
    pub update_sprites_calls: u8,
    /// Klatki z przerwanym `LoadCurrentMapView` z golden trace'u (klatka „lag” kroku); `None` = heurystyka D32.
    pub view_interrupts: Option<Vec<(usize, u8)>>,
    /// Klatki z przerwanym `CalcStat` z golden trace'u (D60); `None` = przybliżenie w `AddPartyMon`.
    pub stat_interrupts: Option<Vec<(usize, u8)>>,
    /// Klatki z golden trace'u, w których VBlank przerwał pętlę `PrintLetterDelay` przed odczytem `hJoyInput`
    /// (ETAP R9b1); `None` = w grze pętla po VBlank zawsze czyta przyciski od nowa.
    pub joypad_interrupts: Option<Vec<usize>>,
    /// Zapisy `poke` po `start walka` z golden trace'u (ETAP R24): wiersz trace'u, adres, bajt — VBlank tego wiersza
    /// zapisuje bajt po zapisaniu wiersza, jak emulator przy przyciskach klatki; `None` w grze.
    pub trace_pokes: Option<Vec<(usize, u16, u8)>>,
    /// Procedura, w której VBlank przerwał pracę, dla klatek golden trace'u (ETAP R9b1; `None` w grze).
    pub vblank_labels: Option<std::collections::HashMap<usize, (String, u16)>>,
    /// Rejestry BC i DE oraz przesunięcie PC od etykiety kodu przerwanego przez VBlank z wyroczni `# pc` (ETAP R11;
    /// `None` w grze i w starszych trace'ach).
    pub vblank_regs: Option<std::collections::HashMap<usize, (u16, u16, u16)>>,
    /// Kolumny golden trace'u i ich wartości w chwili VBlank każdej klatki (ETAP R12; `None` w grze) — rozstrzygają
    /// miejsca VBlank o tej samej etykiecie i rejestrach (np. dzielenie długości paska HP gracza i przeciwnika,
    /// kolejne mnożniki typu w `AdjustDamageForMoveType`).
    pub vblank_expected: Option<(Vec<String>, Vec<Vec<u32>>)>,
    /// Wejścia w `CalcStat` od ostatniego VBlank (do porównania z [`Gb::stat_interrupts`]).
    pub calc_stat_calls: u8,
    /// VBlank wypada w środku następnego `_Joypad` (po `hJoyReleased`/`hJoyPressed`, przed `hJoyHeld`) — praca
    /// `AddPartyMon` przekroczyła klatkę (D60).
    pub vblank_in_next_joypad: bool,
    /// Numer klatki, w której kończy się ostatni efekt dźwiękowy (`PlaySound`, kanały 5–8) — model
    /// `WaitForSoundToFinish` z czasów zmierzonych w emulatorze (ETAP R9a, D49).
    pub sound_end: u64,
    /// Bajty WRAM ($C000–$DFFF) bez nazwanego pola w modelu — zmienne walki czytane po adresie (D63).
    pub ram_rest: Vec<u8>,
    /// Bajty HRAM ($FF80–$FFFE) bez nazwanego pola w modelu (D63).
    pub hram_rest: Vec<u8>,
    /// SRAM kartridża: 4 banki po 8 KiB ($A000–$BFFF), układ `ram/sram.asm` (ETAP R29). Przeżywa soft reset;
    /// host wczytuje i zapisuje go jako plik `.sav` (32 KiB, jak bateria Game Boya).
    pub sram: Vec<u8>,
}

/// Pole modelu do odczytu: bajt, słowo (little endian jak w pamięci GB) albo tablica.
enum FieldRef<'a> {
    /// Jeden bajt.
    U8(&'a u8),
    /// Dwa bajty (młodszy pod niższym adresem).
    U16(&'a u16),
    /// Tablica bajtów.
    Bytes(&'a [u8]),
}

/// Pole modelu do zapisu.
enum FieldMut<'a> {
    /// Jeden bajt.
    U8(&'a mut u8),
    /// Dwa bajty.
    U16(&'a mut u16),
    /// Tablica bajtów.
    Bytes(&'a mut [u8]),
}

impl FieldRef<'_> {
    /// Bajt pod przesunięciem `offset` od początku pola.
    fn byte(&self, offset: usize) -> Option<u8> {
        match self {
            Self::U8(v) => (offset == 0).then_some(**v),
            Self::U16(v) => v.to_le_bytes().get(offset).copied(),
            Self::Bytes(v) => v.get(offset).copied(),
        }
    }
}

impl FieldMut<'_> {
    /// Zapisuje bajt pod przesunięciem `offset`; `false` poza polem.
    fn set(self, offset: usize, value: u8) -> bool {
        match self {
            Self::U8(v) if offset == 0 => *v = value,
            Self::U16(v) => {
                let mut bytes = v.to_le_bytes();
                let Some(slot) = bytes.get_mut(offset) else {
                    return false;
                };
                *slot = value;
                *v = u16::from_le_bytes(bytes);
            }
            Self::Bytes(v) => match v.get_mut(offset) {
                Some(slot) => *slot = value,
                None => return false,
            },
            Self::U8(_) => return false,
        }
        true
    }
}

/// Zamiana pól na [`FieldRef`]/[`FieldMut`].
trait AsField {
    /// Odczyt.
    fn as_ref_field(&self) -> FieldRef<'_>;
    /// Zapis.
    fn as_mut_field(&mut self) -> FieldMut<'_>;
}

impl AsField for u8 {
    fn as_ref_field(&self) -> FieldRef<'_> {
        FieldRef::U8(self)
    }
    fn as_mut_field(&mut self) -> FieldMut<'_> {
        FieldMut::U8(self)
    }
}

impl AsField for u16 {
    fn as_ref_field(&self) -> FieldRef<'_> {
        FieldRef::U16(self)
    }
    fn as_mut_field(&mut self) -> FieldMut<'_> {
        FieldMut::U16(self)
    }
}

impl<const N: usize> AsField for [u8; N] {
    fn as_ref_field(&self) -> FieldRef<'_> {
        FieldRef::Bytes(self)
    }
    fn as_mut_field(&mut self) -> FieldMut<'_> {
        FieldMut::Bytes(self)
    }
}

/// Tabela etykieta → adres, długość → pole modelu. Jedno źródło dla [`SYMBOLS`] i dostępu po adresie.
macro_rules! symbols {
    ($($name:literal, $address:literal, $len:literal => $($field:ident).+;)*) => {
        /// Wszystkie zmienne modelu z adresami z `pokered.sym` (rejestry I/O z `constants/hardware.inc`).
        pub const SYMBOLS: &[Symbol] = &[$(Symbol { name: $name, address: $address, len: $len },)*];

        impl Gb {
            /// Pole modelu dla etykiety z [`SYMBOLS`].
            fn field(&self, name: &str) -> Option<FieldRef<'_>> {
                match name {
                    $($name => Some(self.$($field).+.as_ref_field()),)*
                    _ => None,
                }
            }

            /// Pole modelu do zapisu.
            fn field_mut(&mut self, name: &str) -> Option<FieldMut<'_>> {
                match name {
                    $($name => Some(self.$($field).+.as_mut_field()),)*
                    _ => None,
                }
            }
        }
    };
}

symbols! {
    "hSoftReset", 0xFF8A, 1 => hram.soft_reset;
    "hWarpDestinationMap", 0xFF8B, 1 => hram.warp_destination_map;
    "hTextID", 0xFF8C, 1 => hram.text_id;
    "hTilePlayerStandingOn", 0xFF93, 1 => hram.tile_player_standing_on;
    "hSCX", 0xFFAE, 1 => hram.scx;
    "hSCY", 0xFFAF, 1 => hram.scy;
    "hJoyLast", 0xFFB1, 1 => hram.joy_last;
    "hJoyReleased", 0xFFB2, 1 => hram.joy_released;
    "hJoyPressed", 0xFFB3, 1 => hram.joy_pressed;
    "hJoyHeld", 0xFFB4, 1 => hram.joy_held;
    "hJoy5", 0xFFB5, 1 => hram.joy5;
    "hJoy6", 0xFFB6, 1 => hram.joy6;
    "hJoy7", 0xFFB7, 1 => hram.joy7;
    "hRedrawRowOrColumnMode", 0xFFD0, 1 => hram.redraw_row_or_column_mode;
    "hRedrawRowOrColumnDest", 0xFFD1, 2 => hram.redraw_row_or_column_dest;
    "hRandomAdd", 0xFFD3, 1 => hram.random_add;
    "hRandomSub", 0xFFD4, 1 => hram.random_sub;
    "hFrameCounter", 0xFFD5, 1 => hram.frame_counter;
    "hVBlankOccurred", 0xFFD6, 1 => hram.vblank_occurred;
    "hCurrentSpriteOffset", 0xFFDA, 1 => hram.current_sprite_offset;
    "hJoyInput", 0xFFF8, 1 => hram.joy_input;
    "hDisableJoypadPolling", 0xFFF9, 1 => hram.disable_joypad_polling;
    "wSpriteStateData1", 0xC100, 256 => wram.sprite_state_data1;
    "wSpriteStateData2", 0xC200, 256 => wram.sprite_state_data2;
    "wShadowOAM", 0xC300, 160 => wram.shadow_oam;
    "wTileMap", 0xC3A0, 360 => wram.tile_map;
    "wSurroundingTiles", 0xC508, 480 => wram.surrounding_tiles;
    "wOverworldMap", 0xC6E8, 1300 => wram.overworld_map;
    "wRedrawRowOrColumnSrcTiles", 0xCBFC, 40 => wram.redraw_row_or_column_src_tiles;
    "wCheckFor180DegreeTurn", 0xCC4B, 1 => wram.check_for_180_degree_turn;
    "wStandingOnWarpPadOrHole", 0xCD5B, 1 => wram.standing_on_warp_pad_or_hole;
    "wNPCMovementScriptPointerTableNum", 0xCC57, 1 => wram.npc_movement_script_pointer_table_num;
    "wSimulatedJoypadStatesEnd", 0xCCD3, 64 => wram.simulated_joypad_states;
    "wSimulatedJoypadStatesIndex", 0xCD38, 1 => wram.simulated_joypad_states_index;
    "wUnusedOverrideSimulatedJoypadStatesIndex", 0xCD3A, 1 => wram.unused_override_simulated_joypad_states_index;
    "wOverrideSimulatedJoypadStatesMask", 0xCD3B, 1 => wram.override_simulated_joypad_states_mask;
    "wMiscFlags", 0xCD60, 1 => wram.misc_flags;
    "wJoyIgnore", 0xCD6B, 1 => wram.joy_ignore;
    "wTilePlayerStandingOn", 0xCF0E, 1 => wram.tile_player_standing_on;
    "wFontLoaded", 0xCFC4, 1 => wram.font_loaded;
    "wWalkCounter", 0xCFC5, 1 => wram.walk_counter;
    "wTileInFrontOfPlayer", 0xCFC6, 1 => wram.tile_in_front_of_player;
    "wUpdateSpritesEnabled", 0xCFCB, 1 => wram.update_sprites_enabled;
    "wIsInBattle", 0xD057, 1 => wram.is_in_battle;
    "wCurOpponent", 0xD059, 1 => wram.cur_opponent;
    "wOutOfBattleBlackout", 0xD12D, 1 => wram.out_of_battle_blackout;
    "wCurrentMapScriptFlags", 0xD126, 1 => wram.current_map_script_flags;
    "wIgnoreInputCounter", 0xD13A, 1 => wram.ignore_input_counter;
    "wStepCounter", 0xD13B, 1 => wram.step_counter;
    "wNumberOfNoRandomBattleStepsLeft", 0xD13C, 1 => wram.number_of_no_random_battle_steps_left;
    "wMapPalOffset", 0xD35D, 1 => wram.map_pal_offset;
    "wCurMap", 0xD35E, 1 => wram.cur_map;
    "wCurrentTileBlockMapViewPointer", 0xD35F, 2 => wram.current_tile_block_map_view_pointer;
    "wYCoord", 0xD361, 1 => wram.y_coord;
    "wXCoord", 0xD362, 1 => wram.x_coord;
    "wYBlockCoord", 0xD363, 1 => wram.y_block_coord;
    "wXBlockCoord", 0xD364, 1 => wram.x_block_coord;
    "wLastMap", 0xD365, 1 => wram.last_map;
    "wCurMapTileset", 0xD367, 1 => wram.cur_map_tileset;
    "wCurMapHeight", 0xD368, 1 => wram.cur_map_height;
    "wCurMapWidth", 0xD369, 1 => wram.cur_map_width;
    "wCurMapConnections", 0xD370, 1 => wram.cur_map_connections;
    "wNorthConnectionHeader", 0xD371, 44 => wram.map_connection_headers;
    "wMapBackgroundTile", 0xD3AD, 1 => wram.map_background_tile;
    "wNumberOfWarps", 0xD3AE, 1 => wram.number_of_warps;
    "wWarpEntries", 0xD3AF, 128 => wram.warp_entries;
    "wDestinationWarpID", 0xD42F, 1 => wram.destination_warp_id;
    "wNumSprites", 0xD4E1, 1 => wram.num_sprites;
    "wYOffsetSinceLastSpecialWarp", 0xD4E2, 1 => wram.y_offset_since_last_special_warp;
    "wXOffsetSinceLastSpecialWarp", 0xD4E3, 1 => wram.x_offset_since_last_special_warp;
    "wMapViewVRAMPointer", 0xD526, 2 => wram.map_view_vram_pointer;
    "wPlayerMovingDirection", 0xD528, 1 => wram.player_moving_direction;
    "wPlayerLastStopDirection", 0xD529, 1 => wram.player_last_stop_direction;
    "wPlayerDirection", 0xD52A, 1 => wram.player_direction;
    "wCurrentMapHeight2", 0xD524, 1 => wram.current_map_height2;
    "wCurrentMapWidth2", 0xD525, 1 => wram.current_map_width2;
    "wGrassTile", 0xD535, 1 => wram.grass_tile;
    "wWalkBikeSurfState", 0xD700, 1 => wram.walk_bike_surf_state;
    "wPlayerJumpingYScreenCoordsIndex", 0xD714, 1 => wram.player_jumping_y_screen_coords_index;
    "wStatusFlags1", 0xD728, 1 => wram.status_flags1;
    "wStatusFlags2", 0xD72C, 1 => wram.status_flags2;
    "wStatusFlags3", 0xD72D, 1 => wram.status_flags3;
    "wStatusFlags4", 0xD72E, 1 => wram.status_flags4;
    "wStatusFlags5", 0xD730, 1 => wram.status_flags5;
    "wStatusFlags6", 0xD732, 1 => wram.status_flags6;
    "wStatusFlags7", 0xD733, 1 => wram.status_flags7;
    "wMovementFlags", 0xD736, 1 => wram.movement_flags;
    "wWarpedFromWhichWarp", 0xD73B, 1 => wram.warped_from_which_warp;
    "wWarpedFromWhichMap", 0xD73C, 1 => wram.warped_from_which_map;
    "wEventFlags", 0xD747, 320 => wram.event_flags;
    "wPlayTimeHours", 0xDA41, 1 => wram.play_time_hours;
    "wPlayTimeMaxed", 0xDA42, 1 => wram.play_time_maxed;
    "wPlayTimeMinutes", 0xDA43, 1 => wram.play_time_minutes;
    "wPlayTimeSeconds", 0xDA44, 1 => wram.play_time_seconds;
    "wPlayTimeFrames", 0xDA45, 1 => wram.play_time_frames;
    "wSafariZoneGameOver", 0xDA46, 1 => wram.safari_zone_game_over;
    "rSCY", 0xFF42, 1 => io.scy;
    "rSCX", 0xFF43, 1 => io.scx;
    "rBGP", 0xFF47, 1 => io.bgp;
    "rOBP0", 0xFF48, 1 => io.obp0;
    "rOBP1", 0xFF49, 1 => io.obp1;
    "vBGMap0", 0x9800, 1024 => vram.bg_map0;
    "wTopMenuItemY", 0xCC24, 1 => wram.top_menu_item_y;
    "wTopMenuItemX", 0xCC25, 1 => wram.top_menu_item_x;
    "wCurrentMenuItem", 0xCC26, 1 => wram.current_menu_item;
    "wTileBehindCursor", 0xCC27, 1 => wram.tile_behind_cursor;
    "wMaxMenuItem", 0xCC28, 1 => wram.max_menu_item;
    "wMenuWatchedKeys", 0xCC29, 1 => wram.menu_watched_keys;
    "wLastMenuItem", 0xCC2A, 1 => wram.last_menu_item;
    "wBattleAndStartSavedMenuItem", 0xCC2D, 1 => wram.battle_and_start_saved_menu_item;
    "wMenuCursorLocation", 0xCC30, 2 => wram.menu_cursor_location;
    "wMenuJoypadPollCount", 0xCC34, 1 => wram.menu_joypad_poll_count;
    "wMenuWatchMovingOutOfBounds", 0xCC37, 1 => wram.menu_watch_moving_out_of_bounds;
    "wTextDest", 0xCC3A, 2 => wram.text_dest;
    "wDoNotWaitForButtonPressAfterDisplayingText", 0xCC3C, 1 => wram.do_not_wait_for_button_press_after_displaying_text;
    "wEnteringCableClub", 0xCC47, 1 => wram.entering_cable_club;
    "wMenuWrappingEnabled", 0xCC4A, 1 => wram.menu_wrapping_enabled;
    "wOptionsTextSpeedCursorX", 0xCD3D, 1 => wram.options_text_speed_cursor_x;
    "wOptionsBattleAnimCursorX", 0xCD3E, 1 => wram.options_battle_anim_cursor_x;
    "wOptionsBattleStyleCursorX", 0xCD3F, 1 => wram.options_battle_style_cursor_x;
    "wOptionsCancelCursorX", 0xCD40, 1 => wram.options_cancel_cursor_x;
    "wHiddenEventX", 0xCD41, 1 => wram.hidden_event_x;
    "wTileMapBackup2", 0xCD81, 360 => wram.tile_map_backup2;
    "wAutoTextBoxDrawingControl", 0xCF0C, 1 => wram.auto_text_box_drawing_control;
    "wTextPredefFlag", 0xCF11, 1 => wram.text_predef_flag;
    "wSpriteIndex", 0xCF13, 1 => wram.sprite_index;
    "wListMenuID", 0xCF94, 1 => wram.list_menu_id;
    "wAnimCounter", 0xD08B, 1 => wram.anim_counter;
    "wPartyMenuAnimMonEnabled", 0xD09B, 1 => wram.party_menu_anim_mon_enabled;
    "wDisableVBlankWYUpdate", 0xD0A0, 1 => wram.disable_vblank_wy_update;
    "wWalkBikeSurfStateCopy", 0xD11A, 1 => wram.walk_bike_surf_state_copy;
    "wTextBoxID", 0xD125, 1 => wram.text_box_id;
    "wLinkState", 0xD12B, 1 => wram.link_state;
    "wPlayerName", 0xD158, 11 => wram.player_name;
    "wPartyCount", 0xD163, 1 => wram.party_count;
    "wRivalName", 0xD34A, 11 => wram.rival_name;
    "wOptions", 0xD355, 1 => wram.options;
    "wLetterPrintingDelayFlags", 0xD358, 1 => wram.letter_printing_delay_flags;
    "wCurMapTextPtr", 0xD36C, 2 => wram.cur_map_text_ptr;
    "wSpriteSet", 0xD39D, 11 => wram.sprite_set;
    "wSpriteSetID", 0xD3A8, 1 => wram.sprite_set_id;
    "wNumSigns", 0xD4B0, 1 => wram.num_signs;
    "wSignCoords", 0xD4B1, 32 => wram.sign_coords;
    "wSignTextIDs", 0xD4D1, 16 => wram.sign_text_ids;
    "wMapSpriteData", 0xD4E4, 32 => wram.map_sprite_data;
    "wMapSpriteExtraData", 0xD504, 32 => wram.map_sprite_extra_data;
    "wToggleableObjectFlags", 0xD5A6, 32 => wram.toggleable_object_flags;
    "wToggleableObjectList", 0xD5CE, 33 => wram.toggleable_object_list;
    "wCurSpriteMovement2", 0xCF14, 1 => wram.cur_sprite_movement2;
    "wNPCMovementScriptSpriteOffset", 0xCF17, 1 => wram.npc_movement_script_sprite_offset;
    "wTownVisitedFlag", 0xD70B, 2 => wram.town_visited_flag;
    "hIsToggleableObjectOff", 0xFFE5, 1 => hram.is_toggleable_object_off;
    "hVRAMSlot", 0xFF8D, 1 => hram.vram_slot;
    "hFourTileSpriteCount", 0xFF8E, 1 => hram.four_tile_sprite_count;
    "hWY", 0xFFB0, 1 => hram.wy;
    "hAutoBGTransferEnabled", 0xFFBA, 1 => hram.auto_bg_transfer_enabled;
    "hAutoBGTransferPortion", 0xFFBB, 1 => hram.auto_bg_transfer_portion;
    "hAutoBGTransferDest", 0xFFBC, 2 => hram.auto_bg_transfer_dest;
    "hVBlankCopyBGSource", 0xFFC1, 2 => hram.vblank_copy_bg_source;
    "hVBlankCopyBGDest", 0xFFC3, 2 => hram.vblank_copy_bg_dest;
    "hVBlankCopyBGNumRows", 0xFFC5, 1 => hram.vblank_copy_bg_num_rows;
    "hInteractedWithBookshelf", 0xFFDB, 1 => hram.interacted_with_bookshelf;
    "hCoordsInFrontOfPlayerMatch", 0xFFEA, 1 => hram.coords_in_front_of_player_match;
    "hItemAlreadyFound", 0xFFEB, 1 => hram.item_already_found;
    "hSavedMapTextPtr", 0xFFEC, 2 => hram.saved_map_text_ptr;
    "hDidntFindAnyHiddenEvent", 0xFFEE, 1 => hram.didnt_find_any_hidden_event;
    "hClearLetterPrintingDelayFlags", 0xFFF4, 1 => hram.clear_letter_printing_delay_flags;
    "hUILayoutFlags", 0xFFF6, 1 => hram.ui_layout_flags;
    "rWY", 0xFF4A, 1 => io.wy;
    "rWX", 0xFF4B, 1 => io.wx;
    "vBGMap1", 0x9C00, 1024 => vram.bg_map1;
    "rLCDC", 0xFF40, 1 => io.lcdc;
    "hTileAnimations", 0xFFD7, 1 => hram.tile_animations;
    "hStartTileID", 0xFFE1, 1 => hram.start_tile_id;
    "hSerialConnectionStatus", 0xFFAA, 1 => hram.serial_connection_status;
    "wOnSGB", 0xCF1B, 1 => wram.on_sgb;
    "wCurPartySpecies", 0xCF91, 1 => wram.cur_party_species;
    "wCurSpecies", 0xD0B5, 1 => wram.cur_species;
    "wBaseCoordX", 0xD081, 1 => wram.base_coord_x;
    "wBaseCoordY", 0xD082, 1 => wram.base_coord_y;
    "wSaveFileStatus", 0xD088, 1 => wram.save_file_status;
    "wOptionsInitialized", 0xD08A, 1 => wram.options_initialized;
    "wIntroNidorinoBaseTile", 0xD09F, 1 => wram.intro_nidorino_base_tile;
    "wDefaultMap", 0xD07C, 1 => wram.default_map;
    "wPartyAndBillsPCSavedMenuItem", 0xCC2B, 2 => wram.party_and_bills_pc_saved_menu_item;
    "wPlayerMoveListIndex", 0xCC2E, 1 => wram.player_move_list_index;
    "wElite4Flags", 0xD734, 1 => wram.elite4_flags;
    "wTwoOptionMenuID", 0xD12C, 1 => wram.two_option_menu_id;
    "wMenuExitMethod", 0xD12E, 1 => wram.menu_exit_method;
    "wPartyMons", 0xD16B, 264 => wram.party_mons;
    "wPartyMonOT", 0xD273, 66 => wram.party_mon_ot;
    "wPartyMonNicks", 0xD2B5, 66 => wram.party_mon_nicks;
    "wPokedexOwned", 0xD2F7, 19 => wram.pokedex_owned;
    "wPokedexSeen", 0xD30A, 19 => wram.pokedex_seen;
    "wRivalStarter", 0xD715, 1 => wram.rival_starter;
    "wPlayerStarter", 0xD717, 1 => wram.player_starter;
    "wPokedexNum", 0xD11E, 1 => wram.pokedex_num;
    "wCurEnemyLevel", 0xD127, 1 => wram.cur_enemy_level;
    "wMonHeader", 0xD0B8, 28 => wram.mon_header;
    "wWhichPokemon", 0xCF92, 1 => wram.which_pokemon;
    "wNPCMovementScriptFunctionNum", 0xCF10, 1 => wram.npc_movement_script_function_num;
    "wNPCMovementScriptBank", 0xCC58, 1 => wram.npc_movement_script_bank;
    "wNPCNumScriptedSteps", 0xCF0F, 1 => wram.npc_num_scripted_steps;
    "wNPCMovementDirections2Index", 0xCD37, 1 => wram.npc_movement_directions2_index;
    "wScriptedNPCWalkCounter", 0xCF18, 1 => wram.scripted_npc_walk_counter;
    "wToggleableObjectIndex", 0xCC4D, 1 => wram.toggleable_object_index;
    "wEmotionBubbleSpriteIndex", 0xCD4F, 1 => wram.emotion_bubble_sprite_index;
    "wWhichEmotionBubble", 0xCD50, 1 => wram.which_emotion_bubble;
    "wOakWalkedToPlayer", 0xCF0D, 1 => wram.oak_walked_to_player;
    "wRLEByteCount", 0xCCD2, 1 => wram.rle_byte_count;
    "hSpriteVRAMSlotAndFacing", 0xFFE9, 1 => hram.sprite_vram_slot_and_facing;
    "wMovingBGTilesCounter2", 0xD085, 1 => wram.moving_bg_tiles_counter2;
    "hMovingBGTilesCounter1", 0xFFD8, 1 => hram.moving_bg_tiles_counter1;
    "wStringBuffer", 0xCF4B, 20 => wram.string_buffer;
    "wNameBuffer", 0xCD6D, 20 => wram.name_buffer;
    "wSpriteFlipped", 0xD0AA, 1 => wram.sprite_flipped;
    "wNumBagItems", 0xD31D, 1 => wram.num_bag_items;
    "wBagItems", 0xD31E, 41 => wram.bag_items;
    "wPlayerMoney", 0xD347, 3 => wram.player_money;
    "wObtainedBadges", 0xD356, 2 => wram.obtained_badges;
    "wPlayerID", 0xD359, 2 => wram.player_id;
    "wNumBoxItems", 0xD53A, 1 => wram.num_box_items;
    "wBoxItems", 0xD53B, 101 => wram.box_items;
    "wPlayerCoins", 0xD5A4, 2 => wram.player_coins;
    "wGameProgressFlags", 0xD5F0, 200 => wram.game_progress_flags;
    "wDestinationMap", 0xD71A, 1 => wram.destination_map;
    "wUnusedPlayerDataByte", 0xD71B, 1 => wram.unused_player_data_byte;
    "wBoxCount", 0xDA80, 1 => wram.box_count;
    "wBoxSpecies", 0xDA81, 21 => wram.box_species;
    "wPartySpecies", 0xD164, 7 => wram.party_species;
    "wMonDataLocation", 0xCC49, 1 => wram.mon_data_location;
    "wNPCMovementDirections", 0xCC5B, 119 => wram.npc_movement_directions;
    "wItemQuantity", 0xCF96, 1 => wram.item_quantity;
    "wNamingScreenNameLength", 0xCEE9, 1 => wram.naming_screen_name_length;
    "wNamingScreenSubmitName", 0xCEEA, 1 => wram.naming_screen_submit_name;
    "wAlphabetCase", 0xCEEB, 1 => wram.alphabet_case;
    "wNamingScreenLetter", 0xCEED, 1 => wram.naming_screen_letter;
    "wNamingScreenType", 0xD07D, 1 => wram.naming_screen_type;
}

/// Etykiety wskazujące do wnętrza pól z [`SYMBOLS`] (ta sama pamięć pod inną nazwą w `pokered.sym`).
pub const ALIASES: &[(&str, u16)] = &[
    ("wSpritePlayerStateData1", 0xC100),
    ("wSpritePlayerStateData2", 0xC200),
    ("wShadowOAMSprite00", 0xC300),
    ("wShadowOAMSprite36", 0xC390),
    ("hPreviousTileset", 0xFF8B),
    ("hDownArrowBlinkCount1", 0xFF8B),
    ("hDownArrowBlinkCount2", 0xFF8C),
    ("hSpriteIndex", 0xFF8C),
    ("wHiddenEventFunctionArgument", 0xCD3D),
    ("wHiddenEventFunctionRomBank", 0xCD3E),
    ("wHiddenEventIndex", 0xCD3F),
    ("wHiddenEventY", 0xCD40),
    ("wTownMapSpriteBlinkingEnabled", 0xD09B),
    ("wCutTile", 0xCD4D),
    ("wBoulderSpriteIndex", 0xD718),
    ("wTileInFrontOfBoulderAndBoulderCollisionResult", 0xD71C),
    ("wDungeonWarpDestinationMap", 0xD71D),
    ("wWhichDungeonWarp", 0xD71E),
    // ETAP R42: wędki i lot (unia od $CD3D).
    ("wRodResponse", 0xCD3D),
    ("wFlyAnimCounter", 0xCD3E),
    ("wFlyAnimBirdSpriteImageIndex", 0xCD3F),
    ("wSouthConnectionHeader", 0xD37C),
    ("wWestConnectionHeader", 0xD387),
    ("wEastConnectionHeader", 0xD392),
    // `wCableClubDestinationMap` to ten sam bajt co `wStatusFlags3` (unia w `ram/wram.asm`).
    ("wCableClubDestinationMap", 0xD72D),
    // Numery skryptów map leżą w `wGameProgressFlags`.
    ("wRedsHouse2FCurScript", 0xD60C),
    // Unia od $CC5B (`wNPCMovementDirections`).
    ("wMonPartySpritesSavedOAM", 0xCC5B),
    ("wRivalStarterTemp", 0xCD3D),
    ("wRivalStarterBallSpriteIndex", 0xCD3E),
    ("wNamedObjectIndex", 0xD11E),
    ("wChosenMenuItem", 0xD12D),
    ("wNPCMovementDirections2", 0xCC97),
    ("wNumStepsToTake", 0xCCA1),
    ("wPalletTownCurScript", 0xD5F1),
    ("wOaksLabCurScript", 0xD5F0),
    // ETAP R26: paczka, Pokédex.
    ("wViridianCityCurScript", 0xD5F4),
    ("wViridianMartCurScript", 0xD60D),
    ("wSavedNPCMovementDirections2Index", 0xD157),
    // ETAP R27: sklep i Pokédex.
    ("wBoughtOrSoldItemInMart", 0xCF0A),
    ("wDexMaxSeenMon", 0xCD3D),
    ("hSpriteFacingDirection", 0xFF8D),
    ("hSpriteAnimFrameCounter", 0xFFEA),
    // `wCurItem` to ten sam bajt co `wCurPartySpecies`.
    ("wCurItem", 0xCF91),
    // Unie intro i ekranu tytułowego (`ram/wram.asm`): ten sam bajt co `wOptionsTextSpeedCursorX`.
    ("wTitleMonSpecies", 0xCD3D),
    ("wMoveDownSmallStarsOAMCount", 0xCD3D),
    ("wPlayerCharacterOAMTile", 0xCD3D),
    ("hBaseTileID", 0xFF8B),
    ("wTileMapBackup", 0xC508),
];

impl Gb {
    /// Stan po `Init` (`home/init.asm`): wyzerowana pamięć, `hSoftReset = 16`, okno poza ekranem
    /// (`hWY` = `rWY` = 144) i `hAutoBGTransferDest = vBGMap1`.
    ///
    /// # Źródło asm
    /// `home/init.asm` → `Init` (czyszczenie WRAM/HRAM, `ld a, 144` / `ldh [hWY], a` / `ldh [rWY], a`,
    /// `ld a, 16` / `ldh [hSoftReset], a`, `ld a, HIGH(vBGMap1)` / `ldh [hAutoBGTransferDest + 1], a`).
    ///
    /// # Uproszczenia
    /// Pozostałe efekty `Init` (LCD, czyszczenie VRAM, dźwięk, SGB) nie są modelowane.
    #[must_use]
    pub fn after_init(port: Rc<HostPort>, data: Rc<GameData>, div: DivModel) -> Self {
        Self {
            hram: Hram {
                soft_reset: 16,
                wy: 144,
                auto_bg_transfer_dest: 0x9C00,
                ..Hram::default()
            },
            wram: Wram::default(),
            io: Io {
                wy: 144,
                wx: 7,
                lcdc: crate::hw::LCDC_DEFAULT & !crate::hw::LCDC_ON,
                ..Io::default()
            },
            vram: Vram::default(),
            div,
            frame: 0,
            port,
            data,
            trace: None,
            random_script: None,
            random_calls: (0, 0),
            frame_full: false,
            sprite_interrupts: None,
            update_sprites_calls: 0,
            view_interrupts: None,
            stat_interrupts: None,
            joypad_interrupts: None,
            trace_pokes: None,
            vblank_labels: None,
            vblank_regs: None,
            vblank_expected: None,
            calc_stat_calls: 0,
            vblank_in_next_joypad: false,
            sound_end: 0,
            ram_rest: vec![0; 0x2000],
            hram_rest: vec![0; 0x80],
            sram: vec![0; crate::engine::menus::save::SRAM_SIZE],
        }
    }

    /// Włącza rejestrator klatek dla podanych kolumn.
    pub fn start_trace(&mut self, columns: &[&str]) {
        self.trace = Some(Trace {
            columns: columns.iter().map(|c| (*c).to_owned()).collect(),
            rows: Vec::new(),
        });
    }

    /// Dopisuje wiersz trace'u z bieżącym stanem (wołane na początku VBlank).
    pub fn record_trace_row(&mut self) {
        let Some(mut trace) = self.trace.take() else {
            return;
        };
        let row = trace.columns.iter().map(|name| self.read_column(name)).collect();
        trace.rows.push(row);
        let key = trace.rows.len().saturating_sub(1);
        self.trace = Some(trace);
        let pokes: Vec<(u16, u8)> = self
            .trace_pokes
            .iter()
            .flatten()
            .filter(|(frame, ..)| *frame == key)
            .map(|&(_, address, value)| (address, value))
            .collect();
        for (address, value) in pokes {
            self.write_address(address, value);
        }
    }

    /// Adres etykiety z opcjonalnym przesunięciem (`"wSpritePlayerStateData1+4"`); `None`, gdy etykiety nie ma
    /// w [`SYMBOLS`] ani [`ALIASES`].
    #[must_use]
    pub fn address_of(label: &str) -> Option<u16> {
        let (name, offset) = match label.split_once('+') {
            Some((name, offset)) => (name, offset.parse::<u16>().ok()?),
            None => (label, 0),
        };
        let base = SYMBOLS
            .iter()
            .find(|s| s.name == name)
            .map(|s| s.address)
            .or_else(|| ALIASES.iter().find(|(n, _)| *n == name).map(|(_, a)| *a))
            .or_else(|| {
                crate::ram::LABELS
                    .iter()
                    .chain(crate::ram::TRAINER_MAP_SCRIPT_VARS)
                    .find(|(n, _)| *n == name)
                    .map(|(_, a)| *a)
            })?;
        base.checked_add(offset)
    }

    /// Symbol z [`SYMBOLS`], w którym leży `address`, i przesunięcie od jego początku.
    fn locate(address: u16) -> Option<(&'static Symbol, usize)> {
        SYMBOLS.iter().find_map(|s| {
            let offset = address.checked_sub(s.address)?;
            (offset < s.len).then_some((s, usize::from(offset)))
        })
    }

    /// Bajt pamięci pod adresem GB; `None`, gdy adresu nie ma w modelu. WRAM i HRAM bez nazwanego pola — z pamięci
    /// zapasowej (D63).
    #[must_use]
    pub fn read_address(&self, address: u16) -> Option<u8> {
        match Self::locate(address) {
            Some((symbol, offset)) => self.field(symbol.name)?.byte(offset),
            None => self.rest(address).copied(),
        }
    }

    /// Zapisuje bajt pod adresem GB; `false`, gdy adresu nie ma w modelu.
    pub fn write_address(&mut self, address: u16, value: u8) -> bool {
        let Some((symbol, offset)) = Self::locate(address) else {
            return self.rest_mut(address).map(|b| *b = value).is_some();
        };
        self.field_mut(symbol.name).is_some_and(|f| f.set(offset, value))
    }

    /// Bajt pamięci zapasowej (WRAM $C000–$DFFF, HRAM $FF80–$FFFE; D63).
    fn rest(&self, address: u16) -> Option<&u8> {
        match address {
            0xC000..=0xDFFF => self.ram_rest.get(usize::from(address - 0xC000)),
            0xFF80..=0xFFFE => self.hram_rest.get(usize::from(address - 0xFF80)),
            _ => None,
        }
    }

    /// Bajt pamięci zapasowej do zapisu.
    fn rest_mut(&mut self, address: u16) -> Option<&mut u8> {
        match address {
            0xC000..=0xDFFF => self.ram_rest.get_mut(usize::from(address - 0xC000)),
            0xFF80..=0xFFFE => self.hram_rest.get_mut(usize::from(address - 0xFF80)),
            _ => None,
        }
    }

    /// `ld a, [adres]` — bajt pamięci (0 poza modelem). Procedury walki używają adresów z [`crate::ram`] (D63).
    #[must_use]
    pub fn r8(&self, address: u16) -> u8 {
        self.read_address(address).unwrap_or(0)
    }

    /// `ld [adres], a`.
    pub fn w8(&mut self, address: u16, value: u8) {
        let _ = self.write_address(address, value);
    }

    /// Słowo big-endian (`ld a, [hli]` / `ld b, [hl]` — HP, statystyki, obrażenia).
    #[must_use]
    pub fn r16be(&self, address: u16) -> u16 {
        u16::from_be_bytes([self.r8(address), self.r8(address.wrapping_add(1))])
    }

    /// Zapis słowa big-endian.
    pub fn w16be(&mut self, address: u16, value: u16) {
        let [hi, lo] = value.to_be_bytes();
        self.w8(address, hi);
        self.w8(address.wrapping_add(1), lo);
    }

    /// `CopyData`: `len` bajtów z `from` do `to` po adresach (kolejno, jak w asm).
    pub fn copy_mem(&mut self, from: u16, to: u16, len: u16) {
        for i in 0..len {
            let byte = self.r8(from.wrapping_add(i));
            self.w8(to.wrapping_add(i), byte);
        }
    }

    /// Zapisuje bajty `bytes` od adresu `to`.
    pub fn copy_bytes_to(&mut self, to: u16, bytes: &[u8]) {
        for (i, byte) in (0..).zip(bytes) {
            self.w8(to.wrapping_add(i), *byte);
        }
    }

    /// `FillMemory`: `len` bajtów wartości `value` od `to`.
    pub fn fill_mem(&mut self, to: u16, len: u16, value: u8) {
        for i in 0..len {
            self.w8(to.wrapping_add(i), value);
        }
    }

    /// Odczyt zmiennej po etykiecie z `pokered.sym` (np. `"hJoyHeld"`, `"wSpritePlayerStateData1+9"`);
    /// `None`, gdy nie ma jej w modelu.
    #[must_use]
    pub fn read_symbol(&self, label: &str) -> Option<u8> {
        self.read_address(Self::address_of(label)?)
    }

    /// Zapis zmiennej po etykiecie; `false`, gdy nie ma jej w modelu.
    pub fn write_symbol(&mut self, label: &str, value: u8) -> bool {
        Self::address_of(label).is_some_and(|address| self.write_address(address, value))
    }

    /// Wartość kolumny trace'u: etykieta (bajt) albo skrót FNV-1a: `#etykieta` z [`SYMBOLS`] — cała tablica
    /// (`#wTileMap`, `#wWarpEntries`, `#wOverworldMap`), alias — 16 bajtów (`#wShadowOAMSprite00`), `#tlo` — widoczne
    /// okno `vBGMap0` ([`crate::golden::bg_window_hash`]).
    #[must_use]
    pub fn read_column(&self, name: &str) -> Option<u32> {
        match name {
            "#wTileMap" => Some(fnv1a(self.wram.tile_map)),
            "#tlo" => Some(bg_window_hash(&self.vram.bg_map0, self.io.scx, self.io.scy)),
            "#okno" => Some(bg_window_hash(&self.vram.bg_map1, 0, 0)),
            "#vChars0" => Some(fnv1a(self.vram.tiles_2bpp(0..128))),
            "#vChars1" => Some(fnv1a(self.vram.tiles_2bpp(128..256))),
            "#vChars2" => Some(fnv1a(self.vram.tiles_2bpp(256..384))),
            "#vBGMap0" => Some(fnv1a(self.vram.bg_map0)),
            "#vBGMap1" => Some(fnv1a(self.vram.bg_map1)),
            "#oam" => Some(fnv1a(self.vram.oam)),
            "#sGameData" => Some(fnv1a(
                crate::engine::menus::save::game_data_bytes(self).iter().copied(),
            )),
            "#sBoxes" => Some(fnv1a(
                self.sram.get(0x4000..0x8000).unwrap_or(&[]).iter().copied(),
            )),
            "#wPlayerName" => Some(fnv1a(
                crate::golden::name_bytes(&self.wram.player_name).iter().copied(),
            )),
            "#wRivalName" => Some(fnv1a(
                crate::golden::name_bytes(&self.wram.rival_name).iter().copied(),
            )),
            "#wStringBuffer" => Some(fnv1a(
                crate::golden::name_bytes(self.wram.string_buffer.get(..11).unwrap_or(&[]))
                    .iter()
                    .copied(), // jak `Source::Name`: 11 bajtów
            )),
            "#wNameBuffer" => Some(fnv1a(
                crate::golden::name_bytes(self.wram.name_buffer.get(..11).unwrap_or(&[]))
                    .iter()
                    .copied(), // jak `Source::Name`: 11 bajtów
            )),
            _ => match name.strip_prefix('#') {
                Some(label) => {
                    // `#etykieta:n` — n bajtów (ETAP R9a); inaczej cała tablica z SYMBOLS albo 16 bajtów (blok OAM)
                    // dla aliasów.
                    let (label, given) = match label.split_once(':') {
                        Some((label, n)) => (label, Some(n.parse::<u16>().ok()?)),
                        None => (label, None),
                    };
                    let base = Self::address_of(label)?;
                    let len = given
                        .unwrap_or_else(|| SYMBOLS.iter().find(|s| s.name == label).map_or(16, |s| s.len));
                    let bytes = (0..len)
                        .map(|i| self.read_address(base.checked_add(i)?))
                        .collect::<Option<Vec<u8>>>()?;
                    Some(fnv1a(bytes))
                }
                None => self.read_symbol(name).map(u32::from),
            },
        }
    }
}

/// Etykieta z `pokered.sym`, jej adres i długość w bajtach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Symbol {
    /// Etykieta, np. `"hJoyHeld"`.
    pub name: &'static str,
    /// Adres w przestrzeni adresowej GB.
    pub address: u16,
    /// Długość w bajtach (1 = bajt, 2 = słowo, więcej = tablica).
    pub len: u16,
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::data::{FadePalettes, NormalPalette};

    /// Dane testowe o wartościach takich jak w pokered (`home/fade.asm`, `home/palettes.asm`).
    pub(crate) fn test_data() -> GameData {
        let dc = |a: u8, b: u8, c: u8, d: u8| a << 6 | b << 4 | c << 2 | d;
        let pal = |p: [[u8; 4]; 3]| p.map(|[a, b, c, d]| dc(a, b, c, d));
        let rows = [
            pal([[3, 3, 3, 3], [3, 3, 3, 3], [3, 3, 3, 3]]),
            pal([[3, 3, 3, 2], [3, 3, 3, 2], [3, 3, 2, 0]]),
            pal([[3, 3, 2, 1], [3, 2, 1, 0], [3, 2, 1, 0]]),
            pal([[3, 2, 1, 0], [3, 1, 0, 0], [3, 2, 0, 0]]),
            pal([[3, 2, 1, 0], [3, 1, 0, 0], [3, 2, 0, 0]]),
            pal([[2, 1, 0, 0], [2, 0, 0, 0], [2, 1, 0, 0]]),
            pal([[1, 0, 0, 0], [1, 0, 0, 0], [1, 0, 0, 0]]),
            pal([[0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]]),
        ];
        let mut bytes = [0_u8; 24];
        for (i, row) in rows.iter().enumerate() {
            bytes[i * 3..i * 3 + 3].copy_from_slice(row);
        }
        GameData {
            battle: crate::data::BattleData::default(),
            fade_palettes: FadePalettes(bytes),
            normal_palette: NormalPalette {
                bgp: 0b1110_0100,
                obp0: 0b1101_0000,
            },
            maps: Vec::new(),
            tilesets: Vec::new(),
            overworld: crate::data::OverworldData::default(),
            text: crate::data::TextData::default(),
            sprites: crate::data::SpriteData::default(),
            intro: crate::data::IntroData::default(),
            oak_speech: crate::data::OakSpeechData::default(),
            pokemon: crate::data::PokemonData::default(),
            town_map: crate::data::TownMapData::default(),
            trainer_card: crate::data::TrainerCardData::default(),
            story: Vec::new(),
            walkthrough: Vec::new(),
            sgb: crate::data::SgbData::default(),
            travel: crate::data::TravelData::default(),
            map_events: crate::data::MapEventsData::default(),
        }
    }

    /// Świeży stan po `Init` z danymi testowymi.
    pub(crate) fn test_gb() -> Gb {
        Gb::after_init(
            Rc::new(HostPort::new()),
            Rc::new(test_data()),
            DivModel::default(),
        )
    }

    #[test]
    fn kazdy_symbol_z_tabeli_da_sie_odczytac() {
        let gb = test_gb();
        for symbol in SYMBOLS {
            assert!(gb.read_symbol(symbol.name).is_some(), "{}", symbol.name);
        }
        assert_eq!(gb.read_symbol("hSoftReset"), Some(16));
        assert_eq!(gb.read_symbol("wNieMa"), None);
    }

    #[test]
    fn kazdy_bajt_kazdego_symbolu_da_sie_zapisac_i_odczytac() {
        let mut gb = test_gb();
        for symbol in SYMBOLS {
            for offset in 0..symbol.len {
                let address = symbol.address + offset;
                assert!(gb.write_address(address, 0xA5), "{} + {offset}", symbol.name);
                assert_eq!(gb.read_address(address), Some(0xA5), "{} + {offset}", symbol.name);
            }
        }
        // symbole nie nachodzą na siebie
        for a in SYMBOLS {
            for b in SYMBOLS {
                if a.name != b.name {
                    assert!(
                        a.address + a.len <= b.address || b.address + b.len <= a.address,
                        "{} / {}",
                        a.name,
                        b.name
                    );
                }
            }
        }
    }

    #[test]
    fn slowo_little_endian_i_aliasy() {
        let mut gb = test_gb();
        gb.wram.map_view_vram_pointer = 0x9840;
        assert_eq!(gb.read_symbol("wMapViewVRAMPointer"), Some(0x40));
        assert_eq!(gb.read_symbol("wMapViewVRAMPointer+1"), Some(0x98));
        assert!(gb.write_symbol("wMapViewVRAMPointer+1", 0x99));
        assert_eq!(gb.wram.map_view_vram_pointer, 0x9940);
        assert!(gb.write_symbol("wSpritePlayerStateData2+14", 1));
        assert_eq!(gb.wram.sprite_state_data2[14], 1);
        assert!(gb.write_symbol("wShadowOAMSprite36+3", 7));
        assert_eq!(gb.wram.shadow_oam[0x93], 7);
        assert_eq!(
            gb.read_symbol("wTileMap+360"),
            gb.read_symbol("wSurroundingTiles")
        ); // ciągła pamięć
        // HRAM i WRAM bez nazwanego pola — pamięć zapasowa (D63); poza RAM — `None`.
        assert_eq!(gb.read_symbol("hDisableJoypadPolling+1"), Some(0));
        assert!(gb.write_address(0xFFFA, 9));
        assert_eq!(gb.read_address(0xFFFA), Some(9));
        assert_eq!(gb.read_address(0x4000), None);
        assert_eq!(gb.read_symbol("wTileMap+x"), None);
        assert!(!gb.write_address(0x0000, 1));
    }

    #[test]
    fn kolumny_skrotow() {
        let mut gb = test_gb();
        let empty = gb.read_column("#wShadowOAMSprite00");
        gb.wram.shadow_oam[15] = 1;
        assert_ne!(gb.read_column("#wShadowOAMSprite00"), empty);
        assert_eq!(gb.read_column("#wShadowOAMSprite36"), empty);
        assert!(gb.read_column("#tlo").is_some());
        assert_eq!(gb.read_column("wXCoord"), Some(0));
        assert_eq!(gb.read_column("#nieMa"), None);
    }

    #[test]
    fn tile_map_poza_ekranem_to_none() {
        let mut wram = Wram::default();
        assert!(wram.set_tile(19, 17, 0x7F));
        assert_eq!(wram.tile(19, 17), Some(0x7F));
        assert_eq!(wram.tile(20, 0), None);
        assert_eq!(wram.tile(0, 18), None);
        assert!(!wram.set_tile(0, usize::MAX, 1));
    }

    #[test]
    fn div_rosnie_co_256_cykli_i_sie_przekreca() {
        let div = DivModel { offset: 0 };
        let first = div.read(0, 0);
        assert_eq!(first, ((VBLANK_START_CYCLE / 256) & 0xFF) as u8);
        assert_eq!(div.read(0, 256), first.wrapping_add(1));
        assert_eq!(div.read(0, 256 * 256), first);
    }
}
