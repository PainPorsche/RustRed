//! Stałe sprzętu Game Boya: taktowanie i układ bitów przycisków.
//!
//! To fakty o sprzęcie (DMG), a nie dane gry, więc są w kodzie. Wartości bitów przycisków są te same co
//! w `constants/hardware.inc` pokered (`B_PAD_*`, `PAD_*`); zgodność sprawdza test w crate `rustred-asm`.

/// Częstotliwość zegara procesora SM83 w Hz (4 194 304 = 2²²).
pub const CPU_HZ: u64 = 4_194_304;

/// Liczba cykli zegara na jedną klatkę LCD: 154 linie × 456 cykli.
pub const CYCLES_PER_FRAME: u64 = 70_224;

/// Liczba cykli od początku klatki do początku VBlank (linia LY = 144).
pub const VBLANK_START_CYCLE: u64 = 144 * 456;

/// Co ile cykli zwiększa się rejestr `rDIV` (16 384 Hz).
pub const DIV_PERIOD_CYCLES: u64 = 256;

/// Przycisk A (`PAD_A`, bit 0).
pub const PAD_A: u8 = 1 << 0;
/// Przycisk B (`PAD_B`, bit 1).
pub const PAD_B: u8 = 1 << 1;
/// Przycisk SELECT (`PAD_SELECT`, bit 2).
pub const PAD_SELECT: u8 = 1 << 2;
/// Przycisk START (`PAD_START`, bit 3).
pub const PAD_START: u8 = 1 << 3;
/// Krzyżak w prawo (`PAD_RIGHT`, bit 4).
pub const PAD_RIGHT: u8 = 1 << 4;
/// Krzyżak w lewo (`PAD_LEFT`, bit 5).
pub const PAD_LEFT: u8 = 1 << 5;
/// Krzyżak w górę (`PAD_UP`, bit 6).
pub const PAD_UP: u8 = 1 << 6;
/// Krzyżak w dół (`PAD_DOWN`, bit 7).
pub const PAD_DOWN: u8 = 1 << 7;
/// Wszystkie cztery przyciski A, B, SELECT, START (`PAD_BUTTONS`) — razem to soft reset.
pub const PAD_BUTTONS: u8 = 0b0000_1111;
/// Wszystkie cztery kierunki krzyżaka (`PAD_CTRL_PAD`).
pub const PAD_CTRL_PAD: u8 = 0b1111_0000;

/// `wStatusFlags5`, bit `BIT_UNKNOWN_5_1` (`constants/ram_constants.asm`).
pub const BIT_UNKNOWN_5_1: u8 = 1;
/// `wStatusFlags5`, bit `BIT_UNKNOWN_5_2`.
pub const BIT_UNKNOWN_5_2: u8 = 2;
/// `wStatusFlags5`, bit `BIT_DISABLE_JOYPAD` — joypad ignorowany (`DiscardButtonPresses`).
pub const BIT_DISABLE_JOYPAD: u8 = 5;
/// `wStatusFlags6`, bit `BIT_GAME_TIMER_COUNTING` — licznik czasu gry działa.
pub const BIT_GAME_TIMER_COUNTING: u8 = 0;

/// `wMiscFlags`, bit `BIT_TURNING` — gracz obraca się w miejscu.
pub const BIT_TURNING: u8 = 2;
/// `wStatusFlags5`, bit `BIT_SCRIPTED_MOVEMENT_STATE` — przyciski symulowane przez grę.
pub const BIT_SCRIPTED_MOVEMENT_STATE: u8 = 7;
/// `wStatusFlags3`, bit `BIT_WARP_FROM_CUR_SCRIPT`.
pub const BIT_WARP_FROM_CUR_SCRIPT: u8 = 3;
/// `wStatusFlags3`, bit `BIT_ON_DUNGEON_WARP`.
pub const BIT_ON_DUNGEON_WARP: u8 = 4;
/// `wStatusFlags4`, bit `BIT_NO_BATTLES`.
pub const BIT_NO_BATTLES: u8 = 4;
/// `wStatusFlags2`, bit `BIT_WILD_ENCOUNTER_COOLDOWN`.
pub const BIT_WILD_ENCOUNTER_COOLDOWN: u8 = 0;
/// `wStatusFlags6`, bit `BIT_FLY_WARP`.
pub const BIT_FLY_WARP: u8 = 3;
/// `wStatusFlags6`, bit `BIT_DUNGEON_WARP`.
pub const BIT_DUNGEON_WARP: u8 = 4;
/// `wStatusFlags6`, bit `BIT_DEBUG_MODE` — `StartNewGameDebug` (pomija przemowę Oaka).
pub const BIT_DEBUG_MODE: u8 = 1;
/// `wStatusFlags6`, bit `BIT_FLY_OR_DUNGEON_WARP` — warp specjalny z lotu albo lochu.
pub const BIT_FLY_OR_DUNGEON_WARP: u8 = 2;
/// Numer mapy `PALLET_TOWN` (`constants/map_constants.asm`).
pub const PALLET_TOWN: u8 = 0;
/// `NAME_PLAYER_SCREEN` (`wNamingScreenType`): imię gracza.
pub const NAME_PLAYER_SCREEN: u8 = 0;
/// `NAME_RIVAL_SCREEN`: imię rywala.
pub const NAME_RIVAL_SCREEN: u8 = 1;
/// `NAME_MON_SCREEN`: przezwisko Pokémona.
pub const NAME_MON_SCREEN: u8 = 2;
/// `PLAYER_NAME_LENGTH` (z `@`): imię gracza i rywala ma najwyżej 7 liter.
pub const PLAYER_NAME_LENGTH: u8 = 8;
/// `NAME_LENGTH` (z `@`).
pub const NAME_LENGTH: u8 = 11;
/// `ICONOFFSET`: odstęp numerów kafelków między klatkami ikon drużyny.
pub const ICONOFFSET: u8 = 0x40;
/// `ICON_TRADEBUBBLE` (bańka wokół ikony w animacji wymiany; ETAP R43).
pub const ICON_TRADEBUBBLE: u8 = 0x0E;
/// `TRADE_BALL_DROP_ANIM` (`constants/move_constants.asm`; ETAP R43).
pub const TRADE_BALL_DROP_ANIM: u8 = 0xAA;
/// `TRADE_BALL_SHAKE_ANIM`.
pub const TRADE_BALL_SHAKE_ANIM: u8 = 0xAB;
/// `TRADE_BALL_TILT_ANIM`.
pub const TRADE_BALL_TILT_ANIM: u8 = 0xAC;
/// `TRADE_BALL_POOF_ANIM`.
pub const TRADE_BALL_POOF_ANIM: u8 = 0xAD;
/// `ICON_BALL`.
pub const ICON_BALL: u8 = 1;
/// `ICON_HELIX`.
pub const ICON_HELIX: u8 = 2;
/// `PARTY_LENGTH`.
pub const PARTY_LENGTH: u8 = 6;
/// `PC_ITEM_CAPACITY`.
pub const PC_ITEM_CAPACITY: u8 = 50;
/// `BAG_ITEM_CAPACITY`.
pub const BAG_ITEM_CAPACITY: u8 = 20;
/// `wStatusFlags7`, bit `BIT_TRAINER_BATTLE`.
pub const BIT_TRAINER_BATTLE: u8 = 3;
/// `wMovementFlags`, bit `BIT_EXITING_DOOR` — gracz automatycznie wychodzi z drzwi.
pub const BIT_EXITING_DOOR: u8 = 1;
/// `wMovementFlags`, bit `BIT_STANDING_ON_WARP`.
pub const BIT_STANDING_ON_WARP: u8 = 2;
/// `wMovementFlags`, bit `BIT_LEDGE_OR_FISHING` — skok z półki albo wędkowanie.
pub const BIT_LEDGE_OR_FISHING: u8 = 6;
/// `wMovementFlags`, bit `BIT_SPINNING` — wirowanie na strzałkach.
pub const BIT_SPINNING: u8 = 7;
/// `wFontLoaded`, bit `BIT_FONT_LOADED`.
pub const BIT_FONT_LOADED: u8 = 0;

/// `PLAYER_DIR_RIGHT` (`constants/sprite_data_constants.asm`).
pub const PLAYER_DIR_RIGHT: u8 = 1 << 0;
/// `PLAYER_DIR_LEFT`.
pub const PLAYER_DIR_LEFT: u8 = 1 << 1;
/// `PLAYER_DIR_DOWN`.
pub const PLAYER_DIR_DOWN: u8 = 1 << 2;
/// `PLAYER_DIR_UP`.
pub const PLAYER_DIR_UP: u8 = 1 << 3;
/// `SPRITE_FACING_DOWN` (`constants/sprite_data_constants.asm`).
pub const SPRITE_FACING_DOWN: u8 = 0x00;
/// `SPRITE_FACING_UP`.
pub const SPRITE_FACING_UP: u8 = 0x04;
/// `SPRITE_FACING_LEFT`.
pub const SPRITE_FACING_LEFT: u8 = 0x08;
/// `SPRITE_FACING_RIGHT`.
pub const SPRITE_FACING_RIGHT: u8 = 0x0C;

/// `REDRAW_COL` (`constants/gfx_constants.asm`): VBlank przerysuje kolumnę 2 × 18 kafelków.
pub const REDRAW_COL: u8 = 1;
/// `REDRAW_ROW`: VBlank przerysuje wiersz 20 × 2 kafelki.
pub const REDRAW_ROW: u8 = 2;
/// `LCDC_ON` (`constants/hardware.inc`): bit `B_LCDC_ENABLE` — LCD włączony.
pub const LCDC_ON: u8 = 1 << 7;
/// `LCDC_WIN_9C00`: okno z mapy `vBGMap1`.
pub const LCDC_WIN_9C00: u8 = 1 << 6;
/// `LCDC_WIN_ON`: okno włączone (`B_LCDC_WINDOW`).
pub const LCDC_WIN_ON: u8 = 1 << 5;
/// `LCDC_BLOCK01`: kafelki tła od $8000 (bez tego `LCDC_BLOCK21`: $00–$7F z $9000).
pub const LCDC_BLOCK01: u8 = 1 << 4;
/// `LCDC_BG_9C00`: tło z mapy `vBGMap1` (`B_LCDC_BG_MAP`).
pub const LCDC_BG_9C00: u8 = 1 << 3;
/// `LCDC_OBJ_ON`: sprite'y włączone.
pub const LCDC_OBJ_ON: u8 = 1 << 1;
/// `LCDC_BG_ON`: tło włączone (DMG).
pub const LCDC_BG_ON: u8 = 1 << 0;
/// `LCDC_DEFAULT` (`constants/ram_constants.asm`): LCD, okno z `vBGMap1`, `LCDC_BLOCK21`, tło z `vBGMap0`,
/// sprite'y 8×8, tło.
pub const LCDC_DEFAULT: u8 = LCDC_ON | LCDC_WIN_9C00 | LCDC_WIN_ON | LCDC_OBJ_ON | LCDC_BG_ON;
/// `OAM_PRIO` (`constants/hardware.inc`): sprite pod kolorami 1–3 tła.
pub const OAM_PRIO: u8 = 1 << 7;
/// `OAM_YFLIP`.
pub const OAM_YFLIP: u8 = 1 << 6;
/// `OAM_XFLIP`.
pub const OAM_XFLIP: u8 = 1 << 5;
/// `OAM_PAL1`: sprite używa `rOBP1`.
pub const OAM_PAL1: u8 = 1 << 4;
/// `BIT_END_OF_OAM_DATA` (`constants/oam_constants.asm`): ostatni wpis OAM sprite'a w tabeli.
pub const BIT_END_OF_OAM_DATA: u8 = 0;
/// `BIT_SPRITE_UNDER_GRASS`: dolna połowa sprite'a może być pod trawą.
pub const BIT_SPRITE_UNDER_GRASS: u8 = 1;

/// Pola `wSpriteStateData1` (`constants/map_object_constants.asm`, `SPRITESTATEDATA1_*`).
pub mod sprite1 {
    /// `SPRITESTATEDATA1_PICTUREID`.
    pub const PICTURE_ID: u8 = 0x0;
    /// `SPRITESTATEDATA1_MOVEMENTSTATUS`.
    pub const MOVEMENT_STATUS: u8 = 0x1;
    /// `SPRITESTATEDATA1_IMAGEINDEX`.
    pub const IMAGE_INDEX: u8 = 0x2;
    /// `SPRITESTATEDATA1_YSTEPVECTOR`.
    pub const Y_STEP_VECTOR: u8 = 0x3;
    /// `SPRITESTATEDATA1_YPIXELS`.
    pub const Y_PIXELS: u8 = 0x4;
    /// `SPRITESTATEDATA1_XSTEPVECTOR`.
    pub const X_STEP_VECTOR: u8 = 0x5;
    /// `SPRITESTATEDATA1_XPIXELS`.
    pub const X_PIXELS: u8 = 0x6;
    /// `SPRITESTATEDATA1_INTRAANIMFRAMECOUNTER`.
    pub const INTRA_ANIM_FRAME_COUNTER: u8 = 0x7;
    /// `SPRITESTATEDATA1_ANIMFRAMECOUNTER`.
    pub const ANIM_FRAME_COUNTER: u8 = 0x8;
    /// `SPRITESTATEDATA1_FACINGDIRECTION`.
    pub const FACING_DIRECTION: u8 = 0x9;
    /// `SPRITESTATEDATA1_YADJUSTED`.
    pub const Y_ADJUSTED: u8 = 0xA;
    /// `SPRITESTATEDATA1_XADJUSTED`.
    pub const X_ADJUSTED: u8 = 0xB;
    /// `SPRITESTATEDATA1_COLLISIONDATA`.
    pub const COLLISION_DATA: u8 = 0xC;
    /// `SPRITESTATEDATA1_0D`.
    pub const UNKNOWN_0D: u8 = 0xD;
}

/// Pola `wSpriteStateData2` (`SPRITESTATEDATA2_*`).
pub mod sprite2 {
    /// `SPRITESTATEDATA2_WALKANIMATIONCOUNTER`.
    pub const WALK_ANIMATION_COUNTER: u8 = 0x0;
    /// `SPRITESTATEDATA2_YDISPLACEMENT`.
    pub const Y_DISPLACEMENT: u8 = 0x2;
    /// `SPRITESTATEDATA2_XDISPLACEMENT`.
    pub const X_DISPLACEMENT: u8 = 0x3;
    /// `SPRITESTATEDATA2_MAPY`.
    pub const MAP_Y: u8 = 0x4;
    /// `SPRITESTATEDATA2_MAPX`.
    pub const MAP_X: u8 = 0x5;
    /// `SPRITESTATEDATA2_MOVEMENTBYTE1`.
    pub const MOVEMENT_BYTE1: u8 = 0x6;
    /// `SPRITESTATEDATA2_GRASSPRIORITY`.
    pub const GRASS_PRIORITY: u8 = 0x7;
    /// `SPRITESTATEDATA2_ORIGFACINGDIRECTION` — kierunek sprzed rozmowy (`DisplayTextIDInit`).
    pub const ORIG_FACING_DIRECTION: u8 = 0x9;
    /// `SPRITESTATEDATA2_MOVEMENTDELAY`: klatki do następnego ruchu NPC.
    pub const MOVEMENT_DELAY: u8 = 0x8;
    /// `SPRITESTATEDATA2_PICTUREID`.
    pub const PICTURE_ID: u8 = 0xD;
    /// `SPRITESTATEDATA2_IMAGEBASEOFFSET`.
    pub const IMAGE_BASE_OFFSET: u8 = 0xE;
}

/// `wMiscFlags`, bit `BIT_SEEN_BY_TRAINER`.
pub const BIT_SEEN_BY_TRAINER: u8 = 0;
/// `SPRITESTATEDATA1_MOVEMENTSTATUS`, bit `BIT_FACE_PLAYER` — NPC ma się odwrócić do gracza.
pub const BIT_FACE_PLAYER: u8 = 7;

/// `wMovementFlags`, bit `BIT_STANDING_ON_DOOR` — po warpie gracz wychodzi z drzwi.
pub const BIT_STANDING_ON_DOOR: u8 = 0;
/// `wStatusFlags7`, bit `BIT_FORCED_WARP`.
pub const BIT_FORCED_WARP: u8 = 2;
/// `wStatusFlags4`, bit `BIT_BATTLE_OVER_OR_BLACKOUT`.
pub const BIT_BATTLE_OVER_OR_BLACKOUT: u8 = 5;
/// `wStatusFlags1`, bit `BIT_STRENGTH_ACTIVE`.
pub const BIT_STRENGTH_ACTIVE: u8 = 0;
/// `wStatusFlags3`, bit `BIT_NO_NPC_FACE_PLAYER`.
pub const BIT_NO_NPC_FACE_PLAYER: u8 = 5;
/// `wCurrentMapScriptFlags`, bit `BIT_CUR_MAP_LOADED_1`.
pub const BIT_CUR_MAP_LOADED_1: u8 = 5;
/// `wCurrentMapScriptFlags`, bit `BIT_CUR_MAP_LOADED_2`.
pub const BIT_CUR_MAP_LOADED_2: u8 = 6;
/// `wCurrentMapScriptFlags`, bit `BIT_CUR_MAP_USED_ELEVATOR` (ETAP R43).
pub const BIT_CUR_MAP_USED_ELEVATOR: u8 = 7;
/// `wCurMapTileset`, bit `BIT_NO_PREVIOUS_MAP`.
pub const BIT_NO_PREVIOUS_MAP: u8 = 7;
/// `EAST_F` (`constants/map_data_constants.asm`).
pub const EAST_F: u8 = 0;
/// `WEST_F`.
pub const WEST_F: u8 = 1;
/// `SOUTH_F`.
pub const SOUTH_F: u8 = 2;
/// `NORTH_F`.
pub const NORTH_F: u8 = 3;
/// `LAST_MAP` (`constants/map_constants.asm`): cel warpu = ostatnia mapa zewnętrzna.
pub const LAST_MAP: u8 = 0xFF;

// ---------------------------------------------------------------------------------------------------------------
// ETAP R5: teksty, menu, okno (`constants/charmap.asm`, `constants/ram_constants.asm`, `constants/text_constants.asm`)
// ---------------------------------------------------------------------------------------------------------------

/// Znaki z `charmap` używane przez procedury tekstu (wartości sprawdza test z prawdziwym pokered).
pub mod ch {
    /// Cyfra „0” (dalej „1”–„9”).
    pub const DIGIT_0: u8 = 0xF6;
    /// `<NULL>`.
    pub const NULL: u8 = 0x00;
    /// `<PAGE>`.
    pub const PAGE: u8 = 0x49;
    /// `<PKMN>`.
    pub const PKMN: u8 = 0x4A;
    /// `<_CONT>`.
    pub const UNDERSCORE_CONT: u8 = 0x4B;
    /// `<SCROLL>`.
    pub const SCROLL: u8 = 0x4C;
    /// `<NEXT>`.
    pub const NEXT: u8 = 0x4E;
    /// `<LINE>`.
    pub const LINE: u8 = 0x4F;
    /// `@` — koniec napisu (`TX_END`).
    pub const TERMINATOR: u8 = 0x50;
    /// `<PARA>`.
    pub const PARA: u8 = 0x51;
    /// `<PLAYER>`.
    pub const PLAYER: u8 = 0x52;
    /// `<RIVAL>`.
    pub const RIVAL: u8 = 0x53;
    /// `#` (`POKé`).
    pub const POKE: u8 = 0x54;
    /// `<CONT>`.
    pub const CONT: u8 = 0x55;
    /// `<……>`.
    pub const SIX_DOTS: u8 = 0x56;
    /// `<DONE>`.
    pub const DONE: u8 = 0x57;
    /// `<PROMPT>`.
    pub const PROMPT: u8 = 0x58;
    /// `<TARGET>`.
    pub const TARGET: u8 = 0x59;
    /// `<USER>`.
    pub const USER: u8 = 0x5A;
    /// `<PC>`.
    pub const PC: u8 = 0x5B;
    /// `<TM>`.
    pub const TM: u8 = 0x5C;
    /// `<TRAINER>`.
    pub const TRAINER: u8 = 0x5D;
    /// `<ROCKET>`.
    pub const ROCKET: u8 = 0x5E;
    /// `<DEXEND>`.
    pub const DEXEND: u8 = 0x5F;
    /// `┌`.
    pub const BOX_TOP_LEFT: u8 = 0x79;
    /// `─`.
    pub const BOX_HORIZONTAL: u8 = 0x7A;
    /// `┐`.
    pub const BOX_TOP_RIGHT: u8 = 0x7B;
    /// `│`.
    pub const BOX_VERTICAL: u8 = 0x7C;
    /// `└`.
    pub const BOX_BOTTOM_LEFT: u8 = 0x7D;
    /// `┘`.
    pub const BOX_BOTTOM_RIGHT: u8 = 0x7E;
    /// spacja.
    pub const SPACE: u8 = 0x7F;
    /// `…`.
    pub const ELLIPSIS: u8 = 0x75;
    /// `.`.
    pub const DOT: u8 = 0xE8;
    /// `▷`.
    pub const UNFILLED_ARROW: u8 = 0xEC;
    /// `▶`.
    pub const ARROW: u8 = 0xED;
    /// `▼`.
    pub const DOWN_ARROW: u8 = 0xEE;
    /// `×` (ilość przedmiotu; ETAP R20).
    pub const TIMES: u8 = 0xF1;
}

/// `wStatusFlags5`, bit `BIT_NO_TEXT_DELAY` — litery bez opóźnienia.
pub const BIT_NO_TEXT_DELAY: u8 = 6;
/// `wLetterPrintingDelayFlags`, bit `BIT_FAST_TEXT_DELAY` — opóźnienie z TEXT SPEED zamiast 1 klatki.
pub const BIT_FAST_TEXT_DELAY: u8 = 0;
/// `wLetterPrintingDelayFlags`, bit `BIT_TEXT_DELAY` — opóźnienie w ogóle włączone.
pub const BIT_TEXT_DELAY: u8 = 1;
/// `wAutoTextBoxDrawingControl`, bit `BIT_NO_AUTO_TEXT_BOX`.
pub const BIT_NO_AUTO_TEXT_BOX: u8 = 0;
/// `wTextPredefFlag`, bit `BIT_TEXT_PREDEF`.
pub const BIT_TEXT_PREDEF: u8 = 0;
/// `wMiscFlags`, bit `BIT_NO_SPRITE_UPDATES`.
pub const BIT_NO_SPRITE_UPDATES: u8 = 4;
/// `wMiscFlags`, bit `BIT_USING_GENERIC_PC`.
pub const BIT_USING_GENERIC_PC: u8 = 3;
/// `wMiscFlags`, bit `BIT_NO_MENU_BUTTON_SOUND`.
pub const BIT_NO_MENU_BUTTON_SOUND: u8 = 5;
/// `hUILayoutFlags`, bit `BIT_DOUBLE_SPACED_MENU`.
pub const BIT_DOUBLE_SPACED_MENU: u8 = 1;
/// `hUILayoutFlags`, bit `BIT_SINGLE_SPACED_LINES`.
pub const BIT_SINGLE_SPACED_LINES: u8 = 2;
/// `wStatusFlags4`, bit `BIT_LINK_CONNECTED`.
pub const BIT_LINK_CONNECTED: u8 = 6;
/// `wOptions`, bit `BIT_BATTLE_ANIMATION` (1 = animacje wyłączone).
pub const BIT_BATTLE_ANIMATION: u8 = 7;
/// `wOptions`, bit `BIT_BATTLE_SHIFT` (1 = SET).
pub const BIT_BATTLE_SHIFT: u8 = 6;
/// `TEXT_DELAY_FAST`.
pub const TEXT_DELAY_FAST: u8 = 1;
/// `TEXT_DELAY_MEDIUM`.
pub const TEXT_DELAY_MEDIUM: u8 = 3;
/// `TEXT_DELAY_SLOW`.
pub const TEXT_DELAY_SLOW: u8 = 5;
/// `LINK_STATE_BATTLING`.
pub const LINK_STATE_BATTLING: u8 = 4;
/// `EVENT_GOT_HM05` (ETAP R44).
pub const EVENT_GOT_HM05: u16 = 0x3D8;
/// `EVENT_GOT_ITEMFINDER` (ETAP R44).
pub const EVENT_GOT_ITEMFINDER: u16 = 0x47F;
/// `EVENT_BEAT_ROUTE12_SNORLAX` (ETAP R44).
pub const EVENT_BEAT_ROUTE12_SNORLAX: u16 = 0x48F;
/// `EVENT_GOT_EXP_ALL` (ETAP R44).
pub const EVENT_GOT_EXP_ALL: u16 = 0x4B0;
/// `EVENT_USED_CELL_SEPARATOR_ON_BILL` (ETAP R44).
pub const EVENT_USED_CELL_SEPARATOR_ON_BILL: u16 = 0x55B;
/// `EVENT_BILL_SAID_USE_CELL_SEPARATOR` (ETAP R44).
pub const EVENT_BILL_SAID_USE_CELL_SEPARATOR: u16 = 0x55E;
/// `EVENT_LEFT_BILLS_HOUSE_AFTER_HELPING` (ETAP R44).
pub const EVENT_LEFT_BILLS_HOUSE_AFTER_HELPING: u16 = 0x55F;
/// `EVENT_GOT_DOME_FOSSIL` (ETAP R44).
pub const EVENT_GOT_DOME_FOSSIL: u16 = 0x57E;
/// `EVENT_GOT_HELIX_FOSSIL` (ETAP R44).
pub const EVENT_GOT_HELIX_FOSSIL: u16 = 0x57F;
/// `FACILITY` (ETAP R44).
pub const FACILITY: u8 = 0x16;
/// `GYM` (ETAP R44).
pub const GYM: u8 = 0x7;
/// `FOSSIL_KABUTOPS` (ETAP R44).
pub const FOSSIL_KABUTOPS: u8 = 0xB6;
/// `FOSSIL_AERODACTYL` (ETAP R44).
pub const FOSSIL_AERODACTYL: u8 = 0xB7;
/// `EVENT_MET_BILL` (ETAP R21: „transferred to BILL's PC”).
pub const EVENT_MET_BILL: u16 = 0x550;
/// `EVENT_GOT_POKEDEX` (numer flagi w `wEventFlags`).
pub const EVENT_GOT_POKEDEX: u16 = 0x25;
/// `EVENT_BOUGHT_MAGIKARP` (ETAP R37: sprzedawca w Centrum Pokémon przy Mt. Moon).
pub const EVENT_BOUGHT_MAGIKARP: u16 = 0x3FF;
/// `FIRST_INDOOR_MAP`.
pub const FIRST_INDOOR_MAP: u8 = 0x25;
/// `FIRST_STILL_SPRITE`.
pub const FIRST_STILL_SPRITE: u8 = 0x3D;
/// `FIRST_SPLIT_SET`.
pub const FIRST_SPLIT_SET: u8 = 0xF1;
/// `SPLITSET_ROUTE_20`.
pub const SPLITSET_ROUTE_20: u8 = 0xF8;
/// `SPRITESET_PALLET_VIRIDIAN`.
pub const SPRITESET_PALLET_VIRIDIAN: u8 = 0x01;
/// `SPRITESET_FUCHSIA`.
pub const SPRITESET_FUCHSIA: u8 = 0x0A;
/// `EAST_WEST`.
pub const EAST_WEST: u8 = 1;
/// `SPRITE_RED`.
pub const SPRITE_RED: u8 = 0x01;
/// Tileset `MANSION`.
pub const MANSION: u8 = 19;
/// `SPRITE_SET_LENGTH`.
pub const SPRITE_SET_LENGTH: u8 = 11;
/// `NUM_SPRITESTATEDATA_STRUCTS`.
pub const NUM_SPRITESTATEDATA_STRUCTS: u8 = 16;

/// `WALK` (`SPRITESTATEDATA2_MOVEMENTBYTE1`): NPC chodzi losowo.
pub const WALK: u8 = 0xFE;
/// `STAY`: NPC stoi (może się obracać).
pub const STAY: u8 = 0xFF;
/// Bajt ruchu 2 `UP_DOWN`: tylko góra/dół.
pub const UP_DOWN: u8 = 0x01;
/// Bajt ruchu 2 `LEFT_RIGHT`: tylko lewo/prawo.
pub const LEFT_RIGHT: u8 = 0x02;
/// Bajt ruchu 2 `DOWN`: stały kierunek w dół (`UP` = $D1, `LEFT` = $D2, `RIGHT` = $D3).
pub const MOVE_DOWN: u8 = 0xD0;
/// Bajt ruchu 2 `UP`.
pub const MOVE_UP: u8 = 0xD1;
/// Bajt ruchu 2 `LEFT`.
pub const MOVE_LEFT: u8 = 0xD2;
/// Bajt ruchu 2 `RIGHT`.
pub const MOVE_RIGHT: u8 = 0xD3;
/// `EVENT_FOLLOWED_OAK_INTO_LAB` — numer flagi w `wEventFlags`.
pub const EVENT_FOLLOWED_OAK_INTO_LAB: u16 = 0x00;
/// `EVENT_FOLLOWED_OAK_INTO_LAB_2`
pub const EVENT_FOLLOWED_OAK_INTO_LAB_2: u16 = 0x20;
/// `EVENT_OAK_APPEARED_IN_PALLET`
pub const EVENT_OAK_APPEARED_IN_PALLET: u16 = 0x27;
/// `EVENT_GOT_POKEBALLS_FROM_OAK`
pub const EVENT_GOT_POKEBALLS_FROM_OAK: u16 = 0x24;
/// `EVENT_PALLET_AFTER_GETTING_POKEBALLS`
pub const EVENT_PALLET_AFTER_GETTING_POKEBALLS: u16 = 0x06;
/// `EVENT_PALLET_AFTER_GETTING_POKEBALLS_2`
pub const EVENT_PALLET_AFTER_GETTING_POKEBALLS_2: u16 = 0x26;
/// `EVENT_DAISY_WALKING`
pub const EVENT_DAISY_WALKING: u16 = 0x1A;
/// `EVENT_GOT_TOWN_MAP`
pub const EVENT_GOT_TOWN_MAP: u16 = 0x18;
/// `EVENT_ENTERED_BLUES_HOUSE`
pub const EVENT_ENTERED_BLUES_HOUSE: u16 = 0x19;
/// `EVENT_OAK_ASKED_TO_CHOOSE_MON`
pub const EVENT_OAK_ASKED_TO_CHOOSE_MON: u16 = 0x21;
/// `EVENT_MANSION_SWITCH_ON` (ETAP R43).
pub const EVENT_MANSION_SWITCH_ON: u16 = 0x278;
/// `EVENT_GOT_STARTER`
pub const EVENT_GOT_STARTER: u16 = 0x22;
/// `EVENT_BATTLED_RIVAL_IN_OAKS_LAB` (ETAP R24).
pub const EVENT_BATTLED_RIVAL_IN_OAKS_LAB: u16 = 0x23;
/// `EVENT_VIRIDIAN_GYM_OPEN` (ETAP R26).
pub const EVENT_VIRIDIAN_GYM_OPEN: u16 = 0x28;
/// `EVENT_GOT_TM42` (ETAP R26).
pub const EVENT_GOT_TM42: u16 = 0x29;
/// `EVENT_OAK_GOT_PARCEL` (ETAP R26).
pub const EVENT_OAK_GOT_PARCEL: u16 = 0x38;
/// `EVENT_GOT_OAKS_PARCEL` (ETAP R26).
pub const EVENT_GOT_OAKS_PARCEL: u16 = 0x39;
/// `EVENT_BEAT_VIRIDIAN_GYM_GIOVANNI` (ETAP R26).
pub const EVENT_BEAT_VIRIDIAN_GYM_GIOVANNI: u16 = 0x51;
/// `EVENT_1ST_ROUTE22_RIVAL_BATTLE` (ETAP R26).
pub const EVENT_1ST_ROUTE22_RIVAL_BATTLE: u16 = 0x520;
/// `EVENT_2ND_ROUTE22_RIVAL_BATTLE` (ETAP R26).
pub const EVENT_2ND_ROUTE22_RIVAL_BATTLE: u16 = 0x521;
/// `EVENT_BEAT_ROUTE22_RIVAL_1ST_BATTLE` (ETAP R26).
pub const EVENT_BEAT_ROUTE22_RIVAL_1ST_BATTLE: u16 = 0x525;
/// `EVENT_ROUTE22_RIVAL_WANTS_BATTLE` (ETAP R26).
pub const EVENT_ROUTE22_RIVAL_WANTS_BATTLE: u16 = 0x527;
/// `BIT_SCRIPTED_NPC_MOVEMENT` — `wStatusFlags5`: NPC idzie według `wNPCMovementDirections` (`MoveSprite`).
pub const BIT_SCRIPTED_NPC_MOVEMENT: u8 = 0;
/// `BIT_INIT_SCRIPTED_MOVEMENT` — `wStatusFlags4`: `DoScriptedNPCMovement` już zaczął.
pub const BIT_INIT_SCRIPTED_MOVEMENT: u8 = 7;
/// `BIT_NO_MAP_MUSIC` — `wStatusFlags7`: bez muzyki mapy.
pub const BIT_NO_MAP_MUSIC: u8 = 1;
/// `BIT_PATH_FOUND_Y` — `hFindPathFlags`: droga w pionie gotowa.
pub const BIT_PATH_FOUND_Y: u8 = 0;
/// `BIT_PATH_FOUND_X` — `hFindPathFlags`: droga w poziomie gotowa.
pub const BIT_PATH_FOUND_X: u8 = 1;
/// `BIT_PLAYER_LOWER_Y` — `hNPCPlayerRelativePosFlags`: gracz wyżej (mniejsze Y) niż NPC.
pub const BIT_PLAYER_LOWER_Y: u8 = 0;
/// `BIT_PLAYER_LOWER_X` — `hNPCPlayerRelativePosFlags`: gracz bardziej w lewo niż NPC.
pub const BIT_PLAYER_LOWER_X: u8 = 1;
/// `NPC_MOVEMENT_DOWN` — kierunek kroku w `wNPCMovementDirections` (`NPC_MOVEMENT_UP`… jak progi losowania).
pub const NPC_MOVEMENT_DOWN: u8 = 0x00;
/// `NPC_CHANGE_FACING` — `wNPCMovementDirections`: tylko obrót.
pub const NPC_CHANGE_FACING: u8 = 0xE0;
/// `NPC_MOVEMENT_UP` ($40): próg losowej liczby dla ruchu w górę (`NPC_MOVEMENT_LEFT` $80, `_RIGHT` $C0).
pub const NPC_MOVEMENT_UP: u8 = 0x40;
/// `NPC_MOVEMENT_LEFT`.
pub const NPC_MOVEMENT_LEFT: u8 = 0x80;
/// `NPC_MOVEMENT_RIGHT`.
pub const NPC_MOVEMENT_RIGHT: u8 = 0xC0;
/// `MAP_TILESET_SIZE` (`engine/overworld/movement.asm`): kafelki ≥ $60 to okno tekstu — NPC znika.
pub const MAP_TILESET_SIZE: u8 = 0x60;
/// `FIRST_ROUTE_MAP` (`ROUTE_1`): mapy o niższych numerach to miasta (`wTownVisitedFlag`).
pub const FIRST_ROUTE_MAP: u8 = 0x0C;
/// Bajt tekstu `object_event`, bit `BIT_TRAINER`.
pub const BIT_TRAINER: u8 = 6;
/// Bajt tekstu `object_event`, bit `BIT_ITEM`.
pub const BIT_ITEM: u8 = 7;
/// `wStatusFlags4`, bit `BIT_GOT_STARTER`.
pub const BIT_GOT_STARTER: u8 = 3;

// ETAP R9a: walki.
/// `OPP_ID_OFFSET` — numery przeciwników-trenerów zaczynają się od 200.
pub const OPP_ID_OFFSET: u8 = 200;
/// `FOREST` (`constants/tileset_constants.asm`).
pub const FOREST: u8 = 3;
/// `SHIP_PORT` (tileset Vermilion Dock; ETAP R42).
pub const SHIP_PORT: u8 = 14;
/// `POKEMON_TOWER_1F`.
pub const POKEMON_TOWER_1F: u8 = 0x8E;
/// `POKEMON_TOWER_3F`.
pub const POKEMON_TOWER_3F: u8 = 0x90;
/// `POKEMON_TOWER_6F` (ETAP R21: duch MAROWAKA).
pub const POKEMON_TOWER_6F: u8 = 0x93;
/// `POKEMON_TOWER_7F`.
pub const POKEMON_TOWER_7F: u8 = 0x94;
/// `OAKS_LAB`.
pub const OAKS_LAB: u8 = 0x28;
/// `CINNABAR_GYM`.
pub const CINNABAR_GYM: u8 = 0xA6;
/// `SAFARI_ZONE_EAST`.
pub const SAFARI_ZONE_EAST: u8 = 0xD9;
/// `SAFARI_ZONE_CENTER_REST_HOUSE`.
pub const SAFARI_ZONE_CENTER_REST_HOUSE: u8 = 0xDD;
/// `SILPH_SCOPE`.
pub const SILPH_SCOPE: u8 = 0x48;
/// `RESTLESS_SOUL` (= `MAROWAK`).
pub const RESTLESS_SOUL: u8 = 0x91;
/// `MON_GHOST`.
pub const MON_GHOST: u8 = 0xB8;
/// `BATTLE_TYPE_OLD_MAN`.
pub const BATTLE_TYPE_OLD_MAN: u8 = 1;
/// `BATTLE_TYPE_SAFARI`.
pub const BATTLE_TYPE_SAFARI: u8 = 2;
/// `ATKDEFDV_TRAINER`.
pub const ATKDEFDV_TRAINER: u8 = 0x98;
/// `SPDSPCDV_TRAINER`.
pub const SPDSPCDV_TRAINER: u8 = 0x88;
/// `HP_BAR_RED`.
pub const HP_BAR_RED: u8 = 2;
/// `wLowHealthAlarm`, bit `BIT_LOW_HEALTH_ALARM`.
pub const BIT_LOW_HEALTH_ALARM: u8 = 7;
/// `MESSAGE_BOX` (`wTextBoxID`).
pub const MESSAGE_BOX: u8 = 1;
/// `BATTLE_MENU_TEMPLATE`.
pub const BATTLE_MENU_TEMPLATE: u8 = 0x0B;
/// `SAFARI_BATTLE_MENU_TEMPLATE`.
pub const SAFARI_BATTLE_MENU_TEMPLATE: u8 = 0x1B;
/// `TWO_OPTION_MENU`.
pub const TWO_OPTION_MENU: u8 = 0x14;
/// `SWITCH_STATS_CANCEL_MENU_TEMPLATE` (ETAP R19).
pub const SWITCH_STATS_CANCEL_MENU_TEMPLATE: u8 = 0x0C;
/// `PARTYMON_STRUCT_LENGTH`.
pub const PARTYMON_STRUCT_LENGTH: u8 = 44;
/// `NUM_STAT_MODS`.
pub const NUM_STAT_MODS: u8 = 8;
/// `FIRST_SE_ID` — polecenia animacji ≥ $C0 to efekty specjalne.
pub const FIRST_SE_ID: u8 = 0xC0;
/// `TOSS_ANIM`.
pub const TOSS_ANIM: u8 = 0xC1;
/// `POOF_ANIM`.
pub const POOF_ANIM: u8 = 0xC3;
/// `GROWL` (animacja bez czyszczenia OAM między blokami).
pub const GROWL: u8 = 0x2D;
/// `ROAR` (dźwięk ruchu z krzyku, ETAP R17).
pub const ROAR: u8 = 0x2E;
/// `AMNESIA` (przeciwnik: animacja `CONF_ANIM`).
pub const AMNESIA: u8 = 0x85;
/// `REST` (przeciwnik: animacja `SLP_ANIM`).
pub const REST: u8 = 0x9C;
/// `SLP_ANIM` (animacja śpiącego Pokémona).
pub const SLP_ANIM: u8 = 0xBD;
/// `CONF_ANIM` (animacja zdezorientowanego Pokémona).
pub const CONF_ANIM: u8 = 0xBF;
