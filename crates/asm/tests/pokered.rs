//! Testy na prawdziwej kopii pokered: stałe i adresy w silniku muszą się zgadzać z dekompilacją.
//!
//! Katalog pokered: zmienna `POKERED_DIR` albo `pokered/` w katalogu repozytorium. Gdy go nie ma (np. w CI),
//! testy wypisują powód i kończą się bez sprawdzania.

// Kod testowy: przerwanie testu przez unwrap/panic to oczekiwany sposób zgłoszenia błędu.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]

use std::path::PathBuf;

use rustred_asm::consts::Constants;
use rustred_asm::fs::{FileKind, PokeredDir};
use rustred_asm::loader::load_game_data;
use rustred_asm::sym::read_sym;
use rustred_core::hw;
use rustred_core::mem::SYMBOLS;

/// Katalog pokered albo `None`, gdy go nie ma.
fn pokered() -> Option<PokeredDir> {
    let path = std::env::var_os("POKERED_DIR").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../pokered"),
        PathBuf::from,
    );
    match PokeredDir::open(&path) {
        Ok(dir) => Some(dir),
        Err(error) => {
            eprintln!("pomijam: brak pokered ({error})");
            None
        }
    }
}

/// Stałe z `constants/hardware.inc` i `constants/ram_constants.asm`.
fn constants(dir: &PokeredDir) -> Constants {
    let mut c = Constants::new();
    for file in ["constants/hardware.inc", "constants/ram_constants.asm"] {
        c.read(&dir.read_text(file, FileKind::Asm).unwrap()).unwrap();
    }
    c
}

#[test]
// Jedna długa lista par „nazwa z pokered → stała w Rust” — czytelniejsza w jednym miejscu.
#[allow(clippy::too_many_lines)]
fn bity_przyciskow_i_flag_zgadzaja_sie_z_pokered() {
    let Some(dir) = pokered() else { return };
    let c = constants(&dir);
    let expect = [
        ("PAD_A", hw::PAD_A),
        ("PAD_B", hw::PAD_B),
        ("PAD_SELECT", hw::PAD_SELECT),
        ("PAD_START", hw::PAD_START),
        ("PAD_RIGHT", hw::PAD_RIGHT),
        ("PAD_LEFT", hw::PAD_LEFT),
        ("PAD_UP", hw::PAD_UP),
        ("PAD_DOWN", hw::PAD_DOWN),
        ("PAD_BUTTONS", hw::PAD_BUTTONS),
        ("PAD_CTRL_PAD", hw::PAD_CTRL_PAD),
        ("BIT_UNKNOWN_5_1", hw::BIT_UNKNOWN_5_1),
        ("BIT_UNKNOWN_5_2", hw::BIT_UNKNOWN_5_2),
        ("BIT_DISABLE_JOYPAD", hw::BIT_DISABLE_JOYPAD),
        ("BIT_GAME_TIMER_COUNTING", hw::BIT_GAME_TIMER_COUNTING),
    ];
    // Stałe ETAPU R7b.
    let all_r7b = rustred_asm::loader::load_constants(&dir).unwrap();
    for (name, value) in [
        ("PALLET_TOWN", hw::PALLET_TOWN),
        ("OPP_ID_OFFSET", hw::OPP_ID_OFFSET),
        ("FOREST", hw::FOREST),
        ("POKEMON_TOWER_1F", hw::POKEMON_TOWER_1F),
        ("POKEMON_TOWER_3F", hw::POKEMON_TOWER_3F),
        ("POKEMON_TOWER_6F", hw::POKEMON_TOWER_6F),
        ("POKEMON_TOWER_7F", hw::POKEMON_TOWER_7F),
        ("OAKS_LAB", hw::OAKS_LAB),
        ("CINNABAR_GYM", hw::CINNABAR_GYM),
        ("SAFARI_ZONE_EAST", hw::SAFARI_ZONE_EAST),
        ("SAFARI_ZONE_CENTER_REST_HOUSE", hw::SAFARI_ZONE_CENTER_REST_HOUSE),
        ("SILPH_SCOPE", hw::SILPH_SCOPE),
        ("RESTLESS_SOUL", hw::RESTLESS_SOUL),
        ("MON_GHOST", hw::MON_GHOST),
        ("BATTLE_TYPE_OLD_MAN", hw::BATTLE_TYPE_OLD_MAN),
        ("BATTLE_TYPE_SAFARI", hw::BATTLE_TYPE_SAFARI),
        ("ATKDEFDV_TRAINER", hw::ATKDEFDV_TRAINER),
        ("SPDSPCDV_TRAINER", hw::SPDSPCDV_TRAINER),
        ("LINK_STATE_BATTLING", hw::LINK_STATE_BATTLING),
        ("HP_BAR_RED", hw::HP_BAR_RED),
        ("BIT_LOW_HEALTH_ALARM", hw::BIT_LOW_HEALTH_ALARM),
        ("MESSAGE_BOX", hw::MESSAGE_BOX),
        ("BATTLE_MENU_TEMPLATE", hw::BATTLE_MENU_TEMPLATE),
        ("SAFARI_BATTLE_MENU_TEMPLATE", hw::SAFARI_BATTLE_MENU_TEMPLATE),
        ("TWO_OPTION_MENU", hw::TWO_OPTION_MENU),
        ("NUM_STAT_MODS", hw::NUM_STAT_MODS),
        ("FIRST_SE_ID", hw::FIRST_SE_ID),
        ("TOSS_ANIM", hw::TOSS_ANIM),
        ("POOF_ANIM", hw::POOF_ANIM),
        ("GROWL", hw::GROWL),
        ("ROAR", hw::ROAR),
        ("AMNESIA", hw::AMNESIA),
        ("REST", hw::REST),
        ("SLP_ANIM", hw::SLP_ANIM),
        ("CONF_ANIM", hw::CONF_ANIM),
        ("BIT_DEBUG_MODE", hw::BIT_DEBUG_MODE),
        ("BIT_FLY_OR_DUNGEON_WARP", hw::BIT_FLY_OR_DUNGEON_WARP),
        ("BIT_DUNGEON_WARP", hw::BIT_DUNGEON_WARP),
        ("NAME_PLAYER_SCREEN", hw::NAME_PLAYER_SCREEN),
        ("NAME_RIVAL_SCREEN", hw::NAME_RIVAL_SCREEN),
        ("NAME_MON_SCREEN", hw::NAME_MON_SCREEN),
        ("PLAYER_NAME_LENGTH", hw::PLAYER_NAME_LENGTH),
        ("NAME_LENGTH", hw::NAME_LENGTH),
        ("ICONOFFSET", hw::ICONOFFSET),
        ("ICON_BALL", hw::ICON_BALL),
        ("ICON_HELIX", hw::ICON_HELIX),
        ("ICON_TRADEBUBBLE", hw::ICON_TRADEBUBBLE),
        ("TRADE_BALL_DROP_ANIM", hw::TRADE_BALL_DROP_ANIM),
        ("TRADE_BALL_SHAKE_ANIM", hw::TRADE_BALL_SHAKE_ANIM),
        ("TRADE_BALL_TILT_ANIM", hw::TRADE_BALL_TILT_ANIM),
        ("TRADE_BALL_POOF_ANIM", hw::TRADE_BALL_POOF_ANIM),
        ("PARTY_LENGTH", hw::PARTY_LENGTH),
        ("PC_ITEM_CAPACITY", hw::PC_ITEM_CAPACITY),
        ("BAG_ITEM_CAPACITY", hw::BAG_ITEM_CAPACITY),
    ] {
        assert_eq!(all_r7b.require(name).unwrap(), i32::from(value), "{name}");
    }
    // Stałe ETAPU R8a.
    for (name, value) in [
        (
            "EVENT_FOLLOWED_OAK_INTO_LAB",
            i32::from(hw::EVENT_FOLLOWED_OAK_INTO_LAB),
        ),
        (
            "EVENT_FOLLOWED_OAK_INTO_LAB_2",
            i32::from(hw::EVENT_FOLLOWED_OAK_INTO_LAB_2),
        ),
        ("EVENT_MANSION_SWITCH_ON", i32::from(hw::EVENT_MANSION_SWITCH_ON)),
        (
            "BIT_CUR_MAP_USED_ELEVATOR",
            i32::from(hw::BIT_CUR_MAP_USED_ELEVATOR),
        ),
        (
            "EVENT_OAK_APPEARED_IN_PALLET",
            i32::from(hw::EVENT_OAK_APPEARED_IN_PALLET),
        ),
        (
            "EVENT_GOT_POKEBALLS_FROM_OAK",
            i32::from(hw::EVENT_GOT_POKEBALLS_FROM_OAK),
        ),
        (
            "EVENT_PALLET_AFTER_GETTING_POKEBALLS",
            i32::from(hw::EVENT_PALLET_AFTER_GETTING_POKEBALLS),
        ),
        (
            "EVENT_PALLET_AFTER_GETTING_POKEBALLS_2",
            i32::from(hw::EVENT_PALLET_AFTER_GETTING_POKEBALLS_2),
        ),
        ("EVENT_DAISY_WALKING", i32::from(hw::EVENT_DAISY_WALKING)),
        ("EVENT_VIRIDIAN_GYM_OPEN", i32::from(hw::EVENT_VIRIDIAN_GYM_OPEN)),
        ("EVENT_GOT_TM42", i32::from(hw::EVENT_GOT_TM42)),
        ("EVENT_OAK_GOT_PARCEL", i32::from(hw::EVENT_OAK_GOT_PARCEL)),
        ("EVENT_GOT_OAKS_PARCEL", i32::from(hw::EVENT_GOT_OAKS_PARCEL)),
        (
            "EVENT_BEAT_VIRIDIAN_GYM_GIOVANNI",
            i32::from(hw::EVENT_BEAT_VIRIDIAN_GYM_GIOVANNI),
        ),
        (
            "EVENT_1ST_ROUTE22_RIVAL_BATTLE",
            i32::from(hw::EVENT_1ST_ROUTE22_RIVAL_BATTLE),
        ),
        (
            "EVENT_2ND_ROUTE22_RIVAL_BATTLE",
            i32::from(hw::EVENT_2ND_ROUTE22_RIVAL_BATTLE),
        ),
        (
            "EVENT_BEAT_ROUTE22_RIVAL_1ST_BATTLE",
            i32::from(hw::EVENT_BEAT_ROUTE22_RIVAL_1ST_BATTLE),
        ),
        (
            "EVENT_ROUTE22_RIVAL_WANTS_BATTLE",
            i32::from(hw::EVENT_ROUTE22_RIVAL_WANTS_BATTLE),
        ),
        ("EVENT_GOT_TOWN_MAP", i32::from(hw::EVENT_GOT_TOWN_MAP)),
        (
            "EVENT_ENTERED_BLUES_HOUSE",
            i32::from(hw::EVENT_ENTERED_BLUES_HOUSE),
        ),
        (
            "EVENT_OAK_ASKED_TO_CHOOSE_MON",
            i32::from(hw::EVENT_OAK_ASKED_TO_CHOOSE_MON),
        ),
        (
            "BIT_SCRIPTED_NPC_MOVEMENT",
            i32::from(hw::BIT_SCRIPTED_NPC_MOVEMENT),
        ),
        (
            "BIT_INIT_SCRIPTED_MOVEMENT",
            i32::from(hw::BIT_INIT_SCRIPTED_MOVEMENT),
        ),
        ("BIT_NO_MAP_MUSIC", i32::from(hw::BIT_NO_MAP_MUSIC)),
        ("BIT_PATH_FOUND_Y", i32::from(hw::BIT_PATH_FOUND_Y)),
        ("BIT_PATH_FOUND_X", i32::from(hw::BIT_PATH_FOUND_X)),
        ("BIT_PLAYER_LOWER_Y", i32::from(hw::BIT_PLAYER_LOWER_Y)),
        ("BIT_PLAYER_LOWER_X", i32::from(hw::BIT_PLAYER_LOWER_X)),
        ("NPC_MOVEMENT_DOWN", i32::from(hw::NPC_MOVEMENT_DOWN)),
        ("NPC_CHANGE_FACING", i32::from(hw::NPC_CHANGE_FACING)),
    ] {
        assert_eq!(all_r7b.require(name).unwrap(), value, "{name}");
    }
    for (name, value) in expect {
        assert_eq!(c.require(name).unwrap(), i32::from(value), "{name}");
    }
    // Stałe ETAPU R3 (wszystkie pliki constants/, jak includes.asm).
    let all = rustred_asm::loader::load_constants(&dir).unwrap();
    // Stałe ETAPU R5.
    let expect_r5: [(&str, i32); 49] = [
        ("BIT_NO_TEXT_DELAY", hw::BIT_NO_TEXT_DELAY.into()),
        ("BIT_FAST_TEXT_DELAY", hw::BIT_FAST_TEXT_DELAY.into()),
        ("BIT_TEXT_DELAY", hw::BIT_TEXT_DELAY.into()),
        ("BIT_FONT_LOADED", hw::BIT_FONT_LOADED.into()),
        ("BIT_NO_AUTO_TEXT_BOX", hw::BIT_NO_AUTO_TEXT_BOX.into()),
        ("BIT_TEXT_PREDEF", hw::BIT_TEXT_PREDEF.into()),
        ("BIT_NO_SPRITE_UPDATES", hw::BIT_NO_SPRITE_UPDATES.into()),
        ("BIT_NO_MENU_BUTTON_SOUND", hw::BIT_NO_MENU_BUTTON_SOUND.into()),
        ("BIT_DOUBLE_SPACED_MENU", hw::BIT_DOUBLE_SPACED_MENU.into()),
        ("BIT_SINGLE_SPACED_LINES", hw::BIT_SINGLE_SPACED_LINES.into()),
        ("BIT_FLY_WARP", hw::BIT_FLY_WARP.into()),
        ("BIT_LINK_CONNECTED", hw::BIT_LINK_CONNECTED.into()),
        ("BIT_BATTLE_ANIMATION", hw::BIT_BATTLE_ANIMATION.into()),
        ("BIT_BATTLE_SHIFT", hw::BIT_BATTLE_SHIFT.into()),
        ("TEXT_DELAY_FAST", hw::TEXT_DELAY_FAST.into()),
        ("TEXT_DELAY_MEDIUM", hw::TEXT_DELAY_MEDIUM.into()),
        ("TEXT_DELAY_SLOW", hw::TEXT_DELAY_SLOW.into()),
        ("LINK_STATE_BATTLING", hw::LINK_STATE_BATTLING.into()),
        ("SPRITE_FACING_DOWN", hw::SPRITE_FACING_DOWN.into()),
        ("SPRITE_FACING_UP", hw::SPRITE_FACING_UP.into()),
        ("SPRITE_FACING_LEFT", hw::SPRITE_FACING_LEFT.into()),
        ("SPRITE_FACING_RIGHT", hw::SPRITE_FACING_RIGHT.into()),
        ("EVENT_GOT_POKEDEX", hw::EVENT_GOT_POKEDEX.into()),
        ("EVENT_MET_BILL", hw::EVENT_MET_BILL.into()),
        ("EVENT_GOT_HM05", hw::EVENT_GOT_HM05.into()),
        ("EVENT_GOT_ITEMFINDER", hw::EVENT_GOT_ITEMFINDER.into()),
        ("EVENT_GOT_EXP_ALL", hw::EVENT_GOT_EXP_ALL.into()),
        (
            "EVENT_BEAT_ROUTE12_SNORLAX",
            hw::EVENT_BEAT_ROUTE12_SNORLAX.into(),
        ),
        (
            "EVENT_USED_CELL_SEPARATOR_ON_BILL",
            hw::EVENT_USED_CELL_SEPARATOR_ON_BILL.into(),
        ),
        (
            "EVENT_BILL_SAID_USE_CELL_SEPARATOR",
            hw::EVENT_BILL_SAID_USE_CELL_SEPARATOR.into(),
        ),
        (
            "EVENT_LEFT_BILLS_HOUSE_AFTER_HELPING",
            hw::EVENT_LEFT_BILLS_HOUSE_AFTER_HELPING.into(),
        ),
        ("EVENT_GOT_DOME_FOSSIL", hw::EVENT_GOT_DOME_FOSSIL.into()),
        ("EVENT_GOT_HELIX_FOSSIL", hw::EVENT_GOT_HELIX_FOSSIL.into()),
        ("FACILITY", hw::FACILITY.into()),
        ("GYM", hw::GYM.into()),
        ("FOSSIL_KABUTOPS", hw::FOSSIL_KABUTOPS.into()),
        ("FOSSIL_AERODACTYL", hw::FOSSIL_AERODACTYL.into()),
        ("EVENT_BOUGHT_MAGIKARP", hw::EVENT_BOUGHT_MAGIKARP.into()),
        ("FIRST_INDOOR_MAP", hw::FIRST_INDOOR_MAP.into()),
        ("FIRST_STILL_SPRITE", hw::FIRST_STILL_SPRITE.into()),
        ("FIRST_SPLIT_SET", hw::FIRST_SPLIT_SET.into()),
        ("SPLITSET_ROUTE_20", hw::SPLITSET_ROUTE_20.into()),
        ("SPRITESET_PALLET_VIRIDIAN", hw::SPRITESET_PALLET_VIRIDIAN.into()),
        ("SPRITESET_FUCHSIA", hw::SPRITESET_FUCHSIA.into()),
        ("EAST_WEST", hw::EAST_WEST.into()),
        ("SPRITE_RED", hw::SPRITE_RED.into()),
        ("MANSION", hw::MANSION.into()),
        ("SPRITE_SET_LENGTH", hw::SPRITE_SET_LENGTH.into()),
        (
            "NUM_SPRITESTATEDATA_STRUCTS",
            hw::NUM_SPRITESTATEDATA_STRUCTS.into(),
        ),
    ];
    for (name, value) in expect_r5 {
        assert_eq!(all.require(name).unwrap(), value, "{name}");
    }
    let data = load_game_data(&dir).unwrap();
    let ch = |s: &str| {
        data.text
            .charmap
            .iter()
            .find(|(n, _)| n == s)
            .map(|(_, b)| *b)
            .unwrap()
    };
    for (name, value) in [
        ("<NULL>", hw::ch::NULL),
        ("<PAGE>", hw::ch::PAGE),
        ("<PKMN>", hw::ch::PKMN),
        ("<_CONT>", hw::ch::UNDERSCORE_CONT),
        ("<SCROLL>", hw::ch::SCROLL),
        ("<NEXT>", hw::ch::NEXT),
        ("<LINE>", hw::ch::LINE),
        ("@", hw::ch::TERMINATOR),
        ("<PARA>", hw::ch::PARA),
        ("<PLAYER>", hw::ch::PLAYER),
        ("<RIVAL>", hw::ch::RIVAL),
        ("#", hw::ch::POKE),
        ("<CONT>", hw::ch::CONT),
        ("<……>", hw::ch::SIX_DOTS),
        ("<DONE>", hw::ch::DONE),
        ("<PROMPT>", hw::ch::PROMPT),
        ("<TARGET>", hw::ch::TARGET),
        ("<USER>", hw::ch::USER),
        ("<PC>", hw::ch::PC),
        ("<TM>", hw::ch::TM),
        ("<TRAINER>", hw::ch::TRAINER),
        ("<ROCKET>", hw::ch::ROCKET),
        ("<DEXEND>", hw::ch::DEXEND),
        ("┌", hw::ch::BOX_TOP_LEFT),
        ("─", hw::ch::BOX_HORIZONTAL),
        ("┐", hw::ch::BOX_TOP_RIGHT),
        ("│", hw::ch::BOX_VERTICAL),
        ("└", hw::ch::BOX_BOTTOM_LEFT),
        ("┘", hw::ch::BOX_BOTTOM_RIGHT),
        (" ", hw::ch::SPACE),
        ("…", hw::ch::ELLIPSIS),
        (".", hw::ch::DOT),
        ("▷", hw::ch::UNFILLED_ARROW),
        ("▶", hw::ch::ARROW),
        ("▼", hw::ch::DOWN_ARROW),
    ] {
        assert_eq!(ch(name), value, "charmap {name}");
    }
    let expect_r3 = [
        ("BIT_TURNING", hw::BIT_TURNING),
        ("BIT_SCRIPTED_MOVEMENT_STATE", hw::BIT_SCRIPTED_MOVEMENT_STATE),
        ("BIT_WARP_FROM_CUR_SCRIPT", hw::BIT_WARP_FROM_CUR_SCRIPT),
        ("BIT_ON_DUNGEON_WARP", hw::BIT_ON_DUNGEON_WARP),
        ("BIT_NO_BATTLES", hw::BIT_NO_BATTLES),
        ("BIT_WILD_ENCOUNTER_COOLDOWN", hw::BIT_WILD_ENCOUNTER_COOLDOWN),
        ("BIT_FLY_WARP", hw::BIT_FLY_WARP),
        ("BIT_DUNGEON_WARP", hw::BIT_DUNGEON_WARP),
        ("BIT_TRAINER_BATTLE", hw::BIT_TRAINER_BATTLE),
        ("BIT_EXITING_DOOR", hw::BIT_EXITING_DOOR),
        ("BIT_STANDING_ON_WARP", hw::BIT_STANDING_ON_WARP),
        ("BIT_LEDGE_OR_FISHING", hw::BIT_LEDGE_OR_FISHING),
        ("BIT_SPINNING", hw::BIT_SPINNING),
        ("BIT_FONT_LOADED", hw::BIT_FONT_LOADED),
        ("BIT_SEEN_BY_TRAINER", hw::BIT_SEEN_BY_TRAINER),
        ("BIT_FACE_PLAYER", hw::BIT_FACE_PLAYER),
        ("BIT_STANDING_ON_DOOR", hw::BIT_STANDING_ON_DOOR),
        ("BIT_FORCED_WARP", hw::BIT_FORCED_WARP),
        ("BIT_BATTLE_OVER_OR_BLACKOUT", hw::BIT_BATTLE_OVER_OR_BLACKOUT),
        ("BIT_STRENGTH_ACTIVE", hw::BIT_STRENGTH_ACTIVE),
        ("BIT_NO_NPC_FACE_PLAYER", hw::BIT_NO_NPC_FACE_PLAYER),
        ("BIT_CUR_MAP_LOADED_1", hw::BIT_CUR_MAP_LOADED_1),
        ("BIT_CUR_MAP_LOADED_2", hw::BIT_CUR_MAP_LOADED_2),
        ("BIT_NO_PREVIOUS_MAP", hw::BIT_NO_PREVIOUS_MAP),
        ("EAST_F", hw::EAST_F),
        ("WEST_F", hw::WEST_F),
        ("SOUTH_F", hw::SOUTH_F),
        ("NORTH_F", hw::NORTH_F),
        ("LAST_MAP", hw::LAST_MAP),
        ("PLAYER_DIR_RIGHT", hw::PLAYER_DIR_RIGHT),
        ("PLAYER_DIR_LEFT", hw::PLAYER_DIR_LEFT),
        ("PLAYER_DIR_DOWN", hw::PLAYER_DIR_DOWN),
        ("PLAYER_DIR_UP", hw::PLAYER_DIR_UP),
        ("SPRITE_FACING_DOWN", hw::SPRITE_FACING_DOWN),
        ("SPRITE_FACING_UP", hw::SPRITE_FACING_UP),
        ("SPRITE_FACING_LEFT", hw::SPRITE_FACING_LEFT),
        ("SPRITE_FACING_RIGHT", hw::SPRITE_FACING_RIGHT),
        ("REDRAW_COL", hw::REDRAW_COL),
        ("REDRAW_ROW", hw::REDRAW_ROW),
        ("OAM_PRIO", hw::OAM_PRIO),
        ("LCDC_ON", hw::LCDC_ON),
        ("LCDC_WIN_9C00", hw::LCDC_WIN_9C00),
        ("LCDC_WIN_ON", hw::LCDC_WIN_ON),
        ("LCDC_BLOCK01", hw::LCDC_BLOCK01),
        ("LCDC_BG_9C00", hw::LCDC_BG_9C00),
        ("LCDC_OBJ_ON", hw::LCDC_OBJ_ON),
        ("LCDC_BG_ON", hw::LCDC_BG_ON),
        ("LCDC_DEFAULT", hw::LCDC_DEFAULT),
        ("OAM_YFLIP", hw::OAM_YFLIP),
        ("OAM_XFLIP", hw::OAM_XFLIP),
        ("OAM_PAL1", hw::OAM_PAL1),
        ("BIT_END_OF_OAM_DATA", hw::BIT_END_OF_OAM_DATA),
        ("BIT_SPRITE_UNDER_GRASS", hw::BIT_SPRITE_UNDER_GRASS),
        ("SPRITESTATEDATA1_PICTUREID", hw::sprite1::PICTURE_ID),
        ("SPRITESTATEDATA1_MOVEMENTSTATUS", hw::sprite1::MOVEMENT_STATUS),
        ("SPRITESTATEDATA1_IMAGEINDEX", hw::sprite1::IMAGE_INDEX),
        ("SPRITESTATEDATA1_YSTEPVECTOR", hw::sprite1::Y_STEP_VECTOR),
        ("SPRITESTATEDATA1_YPIXELS", hw::sprite1::Y_PIXELS),
        ("SPRITESTATEDATA1_XSTEPVECTOR", hw::sprite1::X_STEP_VECTOR),
        ("SPRITESTATEDATA1_XPIXELS", hw::sprite1::X_PIXELS),
        (
            "SPRITESTATEDATA1_INTRAANIMFRAMECOUNTER",
            hw::sprite1::INTRA_ANIM_FRAME_COUNTER,
        ),
        (
            "SPRITESTATEDATA1_ANIMFRAMECOUNTER",
            hw::sprite1::ANIM_FRAME_COUNTER,
        ),
        ("SPRITESTATEDATA1_FACINGDIRECTION", hw::sprite1::FACING_DIRECTION),
        ("SPRITESTATEDATA1_YADJUSTED", hw::sprite1::Y_ADJUSTED),
        ("SPRITESTATEDATA1_XADJUSTED", hw::sprite1::X_ADJUSTED),
        ("SPRITESTATEDATA1_COLLISIONDATA", hw::sprite1::COLLISION_DATA),
        ("SPRITESTATEDATA1_0D", hw::sprite1::UNKNOWN_0D),
        (
            "SPRITESTATEDATA2_WALKANIMATIONCOUNTER",
            hw::sprite2::WALK_ANIMATION_COUNTER,
        ),
        ("SPRITESTATEDATA2_YDISPLACEMENT", hw::sprite2::Y_DISPLACEMENT),
        ("SPRITESTATEDATA2_XDISPLACEMENT", hw::sprite2::X_DISPLACEMENT),
        ("SPRITESTATEDATA2_MAPY", hw::sprite2::MAP_Y),
        ("SPRITESTATEDATA2_MAPX", hw::sprite2::MAP_X),
        ("SPRITESTATEDATA2_MOVEMENTBYTE1", hw::sprite2::MOVEMENT_BYTE1),
        ("SPRITESTATEDATA2_GRASSPRIORITY", hw::sprite2::GRASS_PRIORITY),
        ("SPRITESTATEDATA2_PICTUREID", hw::sprite2::PICTURE_ID),
        ("SPRITESTATEDATA2_IMAGEBASEOFFSET", hw::sprite2::IMAGE_BASE_OFFSET),
    ];
    for (name, value) in expect_r3 {
        assert_eq!(all.require(name).unwrap(), i32::from(value), "{name}");
    }
    for (name, register) in [
        ("rBGP", 0xFF47),
        ("rOBP0", 0xFF48),
        ("rOBP1", 0xFF49),
        ("rDIV", 0xFF04),
    ] {
        assert_eq!(c.require(name).unwrap(), register, "{name}");
    }
}

#[test]
fn adresy_zmiennych_zgadzaja_sie_z_pokered_sym() {
    let Some(dir) = pokered() else { return };
    let text = match dir.read_text("pokered.sym", FileKind::Sym) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("pomijam: brak pokered.sym — zbuduj pokered (make red): {error}");
            return;
        }
    };
    let sym = read_sym(&text);
    let c = constants(&dir);
    for symbol in SYMBOLS {
        let address = sym
            .get(symbol.name)
            .map(|s| i32::from(s.address))
            .or_else(|| c.get(symbol.name)) // rejestry I/O są w hardware.inc, nie w .sym
            .unwrap_or_else(|| panic!("{} nie ma w pokered.sym ani w hardware.inc", symbol.name));
        assert_eq!(address, i32::from(symbol.address), "{}", symbol.name);
    }
    for (name, address) in rustred_core::mem::ALIASES
        .iter()
        .chain(rustred_core::ram::LABELS)
        .chain(rustred_core::ram::TRAINER_MAP_SCRIPT_VARS)
    {
        assert_eq!(sym.get(*name).map(|s| s.address), Some(*address), "{name}");
    }
    // ETAP R44: adres ROM `TilePairCollisionsLand` (rejestr HL w wyroczni VBlank).
    assert_eq!(
        sym.get("TilePairCollisionsLand").map(|s| s.address),
        Some(rustred_core::home::overworld::TILE_PAIR_COLLISIONS_LAND_ROM)
    );
    // ETAP R43: adresy ROM tabel tekstów wymian zapisywane do `wInGameTradeTextPointerTablePointer`.
    for (n, address) in rustred_core::engine::events::in_game_trades::TRADE_TEXT_POINTERS
        .iter()
        .enumerate()
    {
        let name = format!("TradeTextPointers{}", n + 1);
        assert_eq!(
            sym.get(name.as_str()).map(|s| s.address),
            Some(*address),
            "{name}"
        );
    }
}

#[test]
fn palety_z_pokered() {
    let Some(dir) = pokered() else { return };
    let data = load_game_data(&dir).unwrap();
    assert_eq!(data.normal_palette.bgp, 0b1110_0100);
    assert_eq!(data.normal_palette.obp0, 0b1101_0000);
    // FadePal4 = paleta normalna (LoadGBPal przy wMapPalOffset = 0)
    assert_eq!(
        &data.fade_palettes.0[9..12],
        &[0b1110_0100, 0b1101_0000, 0b1110_0000]
    );
}

#[test]
fn wszystkie_pliki_stalych_daja_sie_wczytac() {
    let Some(dir) = pokered() else { return };
    let mut entries: Vec<_> = std::fs::read_dir(dir.root().join("constants"))
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    entries.sort();
    let mut c = Constants::new();
    // hardware.inc najpierw — inne pliki z niego korzystają (jak w includes.asm).
    c.read(&dir.read_text("constants/hardware.inc", FileKind::Asm).unwrap())
        .unwrap();
    for name in entries.iter().filter(|n| {
        std::path::Path::new(n)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("asm"))
    }) {
        let file = format!("constants/{name}");
        c.read(&dir.read_text(&file, FileKind::Asm).unwrap())
            .unwrap_or_else(|e| panic!("{file}: {e}"));
    }
    assert!(
        c.symbols().len() > 3000,
        "wczytano tylko {} stałych",
        c.symbols().len()
    );
    assert_eq!(c.get("PALLET_TOWN"), Some(0));
    assert_eq!(
        (c.get("PALLET_TOWN_WIDTH"), c.get("PALLET_TOWN_HEIGHT")),
        (Some(10), Some(9))
    );
}

#[test]
fn mapy_i_tilesety_z_pokered() {
    let Some(dir) = pokered() else { return };
    let data = load_game_data(&dir).unwrap();
    let pallet = data.map_by_label("PalletTown").unwrap();
    assert_eq!((pallet.id, pallet.width, pallet.height), (0, 10, 9));
    assert_eq!(
        (pallet.tileset, pallet.border_block, pallet.blocks.len()),
        (0, 0x0B, 90)
    );
    // Plik .blk ma 92 bajty, mapa potrzebuje 96 — reszta z następnego INCBIN (jak w ROM-ie).
    let underground = data.map_by_label("UndergroundPathNorthSouth").unwrap();
    assert_eq!(
        underground.blocks.len(),
        usize::from(underground.width) * usize::from(underground.height)
    );
    assert!(data.maps.len() > 200, "map: {}", data.maps.len());
    let overworld = data.tileset(0).unwrap();
    assert_eq!(overworld.name, "Overworld");
    assert_eq!(overworld.grass_tile, Some(0x52));
    assert_eq!(overworld.tiles.len(), 96); // overworld.png 128×48
    assert!(overworld.blocks.len() > 100, "bloków: {}", overworld.blocks.len());
}

#[test]
fn teksty_tabliczki_i_ukryte_obiekty_z_pokered() {
    let Some(dir) = pokered() else { return };
    let data = load_game_data(&dir).unwrap();
    // ETAP R6: obiekty map i obiekty przełączane.
    let pallet = data.map_by_label("PalletTown").unwrap();
    assert_eq!(pallet.objects.len(), 3);
    assert_eq!(pallet.objects[0].movement1, 0xFF); // Oak: STAY
    assert_eq!(
        (
            pallet.objects[1].y,
            pallet.objects[1].x,
            pallet.objects[1].movement1
        ),
        (12, 7, 0xFE)
    ); // dziewczyna: WALK
    assert_eq!(pallet.objects[1].text, 2);
    assert!(
        data.maps
            .iter()
            .all(|m| m.objects.len() == usize::from(m.object_count))
    );
    // Mama ma 12 kafelków; „chodząca” połowa to początek następnej grafiki w ROM-ie (BaldingGuySprite).
    let mom = data
        .sprites
        .sheets
        .iter()
        .find(|s| s.label == "MomSprite")
        .unwrap();
    let balding = data
        .sprites
        .sheets
        .iter()
        .find(|s| s.label == "BaldingGuySprite")
        .unwrap();
    assert_eq!(mom.tiles.len(), 24);
    assert_eq!(mom.tiles[12..], balding.tiles[..12]);
    let first = data.sprites.toggleable[0];
    assert_eq!((first.map, first.object, first.off), (pallet.id, 1, true)); // Oak ukryty na starcie
    let t = &data.text;
    assert_eq!(t.font.len(), 128);
    assert_eq!(t.text_box_tiles.len(), 32);
    let unsupported: Vec<&str> = t
        .names
        .iter()
        .zip(&t.bodies)
        .filter(|(_, b)| matches!(b, rustred_core::data::TextBody::Unsupported(_)))
        .map(|(n, _)| n.as_str())
        .collect();
    eprintln!("teksty: {}, bez obsługi: {}", t.names.len(), unsupported.len());
    // ETAP R26: tabela z `dw` (Viridian Mart) i druga tabela tekstów (`<Mapa>_TextPointers2`).
    let name = |m: &rustred_core::data::MapText| match m {
        rustred_core::data::MapText::Text(i) => t.names[usize::from(*i)].clone(),
        rustred_core::data::MapText::Missing(l) => l.clone(),
    };
    let mart = data.map_by_label("ViridianMart").unwrap();
    assert_eq!(mart.texts.len(), 5);
    assert_eq!(name(&mart.texts[0]), "ViridianMartClerkSayHiToOakText");
    assert_eq!(name(&mart.texts[4]), "ViridianMartClerkParcelQuestText");
    assert_eq!(mart.texts2.len(), 3);
    assert_eq!(name(&mart.texts2[0]), "ViridianMartClerkText");
    let lab = data.map_by_label("OaksLab").unwrap();
    assert_eq!((lab.texts.len(), lab.texts2.len()), (27, 11));
    assert_eq!(lab.texts2[..], lab.texts[..11]);
    assert_eq!(data.map_by_label("PalletTown").unwrap().texts2.len(), 0);
    // Tabliczki Pallet Town: 4 `bg_event` (OAK #MON RESEARCH LAB, PALLET TOWN, dom gracza, dom rywala).
    let pallet = data.map_by_label("PalletTown").unwrap();
    assert_eq!(pallet.signs.len(), 4);
    let sign = pallet.signs.iter().find(|s| (s.x, s.y) == (7, 9)).unwrap();
    let rustred_core::data::MapText::Text(local) = &pallet.texts[usize::from(sign.text_id) - 1] else {
        panic!()
    };
    // Tekst lokalny `PalletTownSignText`: `text_far _PalletTownSignText` + `text_end`.
    let bytes = t.bytes(*local).unwrap();
    assert_eq!(bytes[0], 0x17);
    let far = u16::from_le_bytes([bytes[1], bytes[2]]);
    assert_eq!(t.names[usize::from(far)], "_PalletTownSignText");
    assert_eq!(t.bytes(far).unwrap()[..3], [0x00, 0x8f, 0x80]); // TX_START, "P", "A"
    // Pokój Reda: PC (procedura poza R5) i SNES (tekst predef).
    let room = data.map_by_label("RedsHouse2F").unwrap();
    assert_eq!(room.hidden_events.len(), 2);
    let snes = room.hidden_events.iter().find(|h| (h.x, h.y) == (3, 5)).unwrap();
    let rustred_core::data::HiddenFunction::PredefText(snes_id) = snes.function else {
        panic!("{snes:?}")
    };
    assert_eq!(snes_id, 4); // `add_tx_pre RedBedroomSNESText ; 04`
    assert_eq!(t.names[usize::from(t.predefs[3])], "RedBedroomSNESText");
    assert!(t.bookshelves.iter().any(|b| b.tile == 0x32));
    assert_eq!(t.encode("RED"), Some(vec![0x91, 0x84, 0x83]));
    assert_eq!(data.sprites.sprite_sets.len(), 10);
    assert_eq!(data.sprites.sheets[0].label, "RedSprite");
}

/// Centra Pokémon, przedmioty na mapach i ukryte (ETAP R37): każda siostra i recepcja ma skrypt tekstowy, każdy
/// `PickUpItemText` należy do obiektu przełączanego z przedmiotem, każdy ukryty przedmiot ma swój numer flagi.
#[test]
fn centra_i_przedmioty_z_pokered() {
    use rustred_core::data::{HiddenFunction, MapText};
    let Some(dir) = pokered() else { return };
    let data = load_game_data(&dir).unwrap();
    let text = |t: &MapText| match t {
        MapText::Text(i) => (data.text.names[usize::from(*i)].clone(), data.text.bytes(*i)),
        MapText::Missing(label) => panic!("{label}: brak tekstu"),
    };
    let centers = [
        "Viridian",
        "Pewter",
        "MtMoon",
        "Cerulean",
        "Vermilion",
        "RockTunnel",
        "Lavender",
        "Celadon",
        "Fuchsia",
        "Saffron",
        "Cinnabar",
    ];
    for center in centers {
        let map = data.map_by_label(&format!("{center}Pokecenter")).unwrap();
        for entry in &map.texts {
            let (name, bytes) = text(entry);
            let bytes = bytes.unwrap_or_else(|| panic!("{name}: nieobsługiwany"));
            if name.ends_with("NurseText") {
                assert_eq!(bytes, [0xFF], "{name}");
            } else if name.ends_with("LinkReceptionistText") {
                assert_eq!(bytes, [0xF6], "{name}");
            } else {
                assert!(bytes[0] < 0xF5, "{name}");
            }
        }
        // Siostra jest pierwszym obiektem (`wSprite01StateData1ImageIndex`).
        assert!(
            text(&map.texts[usize::from(map.objects[0].text & 0x3F) - 1])
                .0
                .ends_with("NurseText")
        );
    }
    let overworld = &data.overworld;
    assert_eq!(
        (
            overworld.hidden_item_coords.len(),
            overworld.hidden_coin_coords.len()
        ),
        (54, 12)
    );
    assert_eq!(overworld.safari_zone_rest_houses.len(), 3);
    let mut items = 0;
    for map in &data.maps {
        for event in &map.hidden_events {
            let HiddenFunction::Other(name) = &event.function else {
                continue;
            };
            let coords = match name.as_str() {
                "HiddenItems" => &overworld.hidden_item_coords,
                "HiddenCoins" => &overworld.hidden_coin_coords,
                _ => continue,
            };
            let wpis = [map.id, event.y, event.x];
            assert!(coords.contains(&wpis), "{}: {name} {wpis:?}", map.label);
        }
        for (object, number) in map.objects.iter().zip(1_u8..) {
            let Some(entry) = map.texts.get(usize::from(object.text & 0x3F).wrapping_sub(1)) else {
                continue;
            };
            let MapText::Text(index) = entry else { continue };
            if data.text.names[usize::from(*index)] != "PickUpItemText" {
                continue;
            }
            items += 1;
            assert!(
                data.sprites
                    .toggleable
                    .iter()
                    .any(|t| t.map == map.id && t.object == number),
                "{} obiekt {number}",
                map.label
            );
        }
    }
    assert!(items > 100, "{items}");
    for label in [
        "FoundHiddenItemText",
        "FoundHiddenCoinsText",
        "DroppedHiddenCoinsText",
    ] {
        assert!(data.text.predef_id(label).is_some(), "{label}");
    }
    assert_eq!(overworld.heal_machine_oam[1], [0x2B, 0x30, 0x7D, 0x10]);
    if let Some(mut bytes) = built(&dir, "gfx/overworld/heal_machine.2bpp") {
        bytes.extend(overworld.heal_machine_oam.iter().flatten().take(16));
        assert_eq!(to_2bpp(&overworld.heal_machine_tiles), bytes);
    }
}

/// Kafelki jako bajty 2bpp (jak `rgbgfx`): dla każdego wiersza bit niski, potem wysoki; bit 7 = lewy piksel.
fn to_2bpp(tiles: &[rustred_core::data::Tile]) -> Vec<u8> {
    let mut out = Vec::new();
    for tile in tiles {
        for row in tile.chunks(8) {
            let bits = |plane: u8| {
                row.iter()
                    .enumerate()
                    .fold(0_u8, |acc, (i, c)| acc | (((c >> plane) & 1) << (7 - i)))
            };
            out.push(bits(0));
            out.push(bits(1));
        }
    }
    out
}

/// Dane ruchów pola (ETAP R41): warpy lochów, bloki ściętych drzew, kafelek kurzu (`.2bpp` jak z `make`).
#[test]
fn ruchy_pola_z_pokered() {
    let Some(dir) = pokered() else { return };
    let data = load_game_data(&dir).unwrap();
    let overworld = &data.overworld;
    assert_eq!(overworld.dungeon_warps.len(), 12);
    // SEAFOAM_ISLANDS_B1F ($9F), warp 1 → (18, 7); dziewiąty: VICTORY_ROAD_2F → (22, 16).
    assert_eq!(overworld.dungeon_warps[0], (0x9F, 1, 18, 7));
    assert_eq!(overworld.dungeon_warps[8], (0xC2, 2, 22, 16));
    assert_eq!(overworld.cut_tree_block_swaps.len(), 9);
    assert_eq!(overworld.cut_tree_block_swaps[0], [0x32, 0x6D]);
    assert_eq!(overworld.cut_tree_block_swaps[8], [0x3D, 0x36]);
    if let Some(bytes) = built(&dir, "gfx/overworld/smoke.2bpp") {
        assert_eq!(to_2bpp(&[overworld.smoke_tile]), bytes);
    }
}

/// Dane roweru, Surfa, lotu i wędek (ETAP R42): tabele jak w pokered, grafiki jak `.2bpp` z `make`.
#[test]
fn podroze_z_pokered() {
    let Some(dir) = pokered() else { return };
    let data = load_game_data(&dir).unwrap();
    let t = &data.travel;
    assert_eq!(
        t.tile_pair_collisions_water,
        vec![[3, 0x14, 0x2E], [3, 0x48, 0x2E], [17, 0x14, 0x05]]
    );
    assert_eq!(t.bike_riding_tilesets, vec![0, 3, 11, 14, 17]);
    assert_eq!(t.water_tilesets.len(), 9);
    // ROUTE_16 ($1B) (17, 10) → [mapa, Y, X]; ostatni: SEAFOAM_ISLANDS_B4F ($A2) (5, 14).
    assert_eq!(t.forced_bike_or_surf.len(), 8);
    assert_eq!(t.forced_bike_or_surf[0], [0x1B, 10, 17]);
    assert_eq!(t.forced_bike_or_surf[7], [0xA2, 14, 5]);
    assert_eq!(t.fly_enter_coords.len(), 12);
    assert_eq!(t.fly_coords1.first(), Some(&[0x3C, 0x48]));
    assert_eq!(t.fly_coords2.len(), 11);
    assert_eq!(t.fishing_rod_oam.len(), 4);
    assert_eq!(t.fishing_rod_oam[0], [11 * 8 + 3, 9 * 8 + 4, 0xFD, 0]);
    // GOLDEEN ($9D) i POLIWAG ($47), poziom 10.
    assert_eq!(t.good_rod_mons, vec![[10, 0x9D], [10, 0x47]]);
    assert_eq!(t.super_rod.len(), 33);
    assert_eq!(t.super_rod[0].0, 0);
    assert_eq!(t.super_rod[0].1.len(), 2);
    assert_eq!(t.fishing_tiles.len(), 9);
    assert_eq!(t.up_arrow.len(), 1);
    for (file, tiles) in [
        ("gfx/sprites/red_bike.2bpp", &t.bike_sprite),
        ("gfx/sprites/seel.2bpp", &t.surf_sprite),
        ("gfx/sprites/bird.2bpp", &t.bird_sprite),
    ] {
        if let Some(bytes) = built(&dir, file) {
            assert_eq!(to_2bpp(tiles), bytes, "{file}");
        }
    }
}

/// Plik zbudowany przez `make` (`.2bpp`, `.1bpp`) albo `None`, gdy pokered nie jest zbudowany.
fn built(dir: &PokeredDir, file: &str) -> Option<Vec<u8>> {
    dir.read(file, FileKind::Blocks).ok()
}

#[test]
fn grafiki_intro_jak_z_makefile() {
    let Some(dir) = pokered() else { return };
    let data = load_game_data(&dir).unwrap().intro;
    if built(&dir, "gfx/intro/gengar.2bpp").is_none() {
        eprintln!("pomijam: pokered niezbudowany (brak .2bpp)");
        return;
    }
    let cat = |files: &[&str]| -> Vec<u8> { files.iter().flat_map(|f| built(&dir, f).unwrap()).collect() };
    let blank = vec![0_u8; 16];
    assert_eq!(
        to_2bpp(&data.copyright),
        cat(&["gfx/splash/copyright.2bpp", "gfx/title/gamefreak_inc.2bpp"])
    );
    let mut gf = cat(&[
        "gfx/splash/gamefreak_presents.2bpp",
        "gfx/splash/gamefreak_logo.2bpp",
    ]);
    gf.extend(&blank);
    assert_eq!(to_2bpp(&data.gamefreak_intro), gf);
    let mut gengar = cat(&["gfx/intro/gengar.2bpp"]);
    gengar.extend(&blank);
    assert_eq!(
        to_2bpp(&data.gengar),
        gengar,
        "--columns + --remove-duplicates --preserve"
    );
    assert_eq!(
        to_2bpp(&data.nidorino),
        cat(&[
            "gfx/intro/red_nidorino_1.2bpp",
            "gfx/intro/red_nidorino_2.2bpp",
            "gfx/intro/red_nidorino_3.2bpp"
        ])
    );
    assert_eq!(data.nidorino_frame_len, 36);
    let anim = cat(&["gfx/battle/move_anim_1.2bpp"]);
    let mut stars: Vec<u8> = anim[3 * 16..4 * 16]
        .iter()
        .chain(&anim[19 * 16..20 * 16])
        .copied()
        .collect();
    stars.extend(cat(&["gfx/splash/falling_star.2bpp"]));
    assert_eq!(to_2bpp(&data.star_tiles), stars);
    assert_eq!(to_2bpp(&data.pokemon_logo), cat(&["gfx/title/pokemon_logo.2bpp"]));
    assert_eq!(to_2bpp(&data.player), cat(&["gfx/title/player.2bpp"]));
    // 1bpp: każdy bajt to wiersz; `FarCopyDataDouble` zapisuje go dwa razy (oba bity).
    let version: Vec<u8> = to_2bpp(&data.version).chunks(2).map(|p| p[0]).collect();
    assert_eq!(version, cat(&["gfx/title/red_version.1bpp"]));
    // Wszystkie gatunki z przodu i z tyłu (ETAP R9a).
    // ETAP R44: do tego dwie skamieliny (`FOSSIL_KABUTOPS` → `fossilkabutops.2bpp`).
    assert_eq!(data.mon_pics.len(), 153);
    assert_eq!(data.mon_back_pics.len(), 151);
    for pic in &data.mon_pics {
        let name = pic.name.to_lowercase();
        let name = name
            .strip_prefix("fossil_")
            .map_or(name.clone(), |n| format!("fossil{n}"));
        let file = format!("gfx/pokemon/front/{name}.2bpp");
        if let Some(bytes) = built(&dir, &file) {
            assert_eq!(to_2bpp(&pic.tiles), bytes, "{file}");
        }
    }
    for pic in &data.mon_back_pics {
        assert_eq!((pic.width, pic.height), (4, 4), "{}", pic.name);
        let file = format!("gfx/pokemon/back/{}b.2bpp", pic.name.to_lowercase());
        if let Some(bytes) = built(&dir, &file) {
            assert_eq!(to_2bpp(&pic.tiles), bytes, "{file}");
        }
    }
}

#[test]
fn dane_walk_z_pokered() {
    let Some(dir) = pokered() else { return };
    let consts = rustred_asm::loader::load_constants(&dir).unwrap();
    let data = rustred_asm::battle::load_battle_data(&dir, &consts).unwrap();
    let route1 = usize::try_from(consts.require("ROUTE_1").unwrap()).unwrap();
    let pidgey = u8::try_from(consts.require("PIDGEY").unwrap()).unwrap();
    let rattata = u8::try_from(consts.require("RATTATA").unwrap()).unwrap();
    let map = data.wild[route1];
    assert_eq!(map.grass_rate, 25);
    assert_eq!(map.grass[..4], [3, pidgey, 3, rattata]);
    assert_eq!(map.water_rate, 0);
    assert_eq!(data.wild[0].grass_rate, 0); // PALLET_TOWN: NothingWildMons
    assert_eq!(data.slot_chances.len(), 10);
    assert_eq!(data.slot_chances[0], [50, 0]);
    assert_eq!(data.dungeon_maps1.len(), 4);
    assert_eq!(data.dungeon_maps2.len(), 4);
    assert_eq!(data.circle_data.len(), 5);
    assert_eq!(data.circle_data[0], [2, 3, 5, 4, 9, 0xFF]);
    assert_eq!(data.half_circle1.len(), 10);
    assert_eq!(data.flash_palettes.len(), 12);
    assert_eq!(data.red_back.width, 4);
    // Animacje: 165 ruchów i animacje specjalne za `assert_table_length NUM_ATTACKS`.
    assert!(data.anims.animations.len() > 200);
    assert_eq!(data.anims.animations[usize::from(hw::POOF_ANIM) - 1].len(), 3);
    let one_bpp =
        |tiles: &[rustred_core::data::Tile]| -> Vec<u8> { to_2bpp(tiles).chunks(2).map(|p| p[0]).collect() };
    if let Some(bytes) = built(&dir, "gfx/battle/battle_hud_1.1bpp") {
        assert_eq!(one_bpp(&data.hud_tiles1), bytes);
    }
    if let Some(bytes) = built(&dir, "gfx/battle/balls.2bpp") {
        assert_eq!(to_2bpp(&data.pokeball_tiles), bytes);
    }
    if let Some(bytes) = built(&dir, "gfx/font/font_battle_extra.2bpp") {
        assert_eq!(to_2bpp(&data.hp_bar_status), bytes);
    }
}

#[test]
fn tabele_intro_z_pokered() {
    let Some(dir) = pokered() else { return };
    let data = load_game_data(&dir).unwrap().intro;
    // ©'95.'96.'98 Nintendo / Creatures inc. / GAME FREAK inc.
    assert_eq!(data.copyright_text.len(), 14 + 1 + 16 + 1 + 17 + 1);
    assert_eq!(data.copyright_text.last(), Some(&0x50));
    assert_eq!(data.copyright_logo_len, 19);
    assert_eq!(data.title_copyright_tiles.len(), 16);
    assert_eq!(data.logo_y_scrolls.first(), Some(&(0xFC, 16)));
    assert_eq!(data.logo_y_scrolls.len(), 7);
    assert_eq!(
        data.version_text,
        vec![0x60, 0x61, 0x7F, 0x65, 0x66, 0x67, 0x68, 0x69, 0x50]
    );
    assert_eq!(
        data.title_scroll[0],
        vec![0xA2, 0x94, 0x84, 0x63, 0x52, 0x31, 0x11]
    );
    assert_eq!(data.title_ball_y.len(), 12);
    assert_eq!(data.title_mons.len(), 16);
    assert_eq!(data.title_mons[0], data.starters[0]);
    assert_eq!(data.nidorino_animations.len(), 8);
    assert_eq!(data.nidorino_animations[1][1], (0xFE, 2));
    assert_eq!(data.nidorino_animations[7].len(), 4);
    assert_eq!(data.gamefreak_logo_oam.len(), 16);
    assert_eq!(data.gamefreak_logo_oam[0], [9 * 8, 10 * 8, 0x8D, 0]);
    assert_eq!(data.shooting_star_oam[1], [0, 21 * 8, 0xA0, 0x30]);
    assert_eq!(data.small_star_waves.len(), 6);
    assert_eq!(data.small_star_waves[0][0], (0x68, 0x30));
    assert_eq!(data.small_star_waves[4], Vec::<(u8, u8)>::new());
    assert_eq!(data.gengar_tilemaps.len(), 3);
}

#[test]
fn grafiki_i_tabele_przemowy_oaka_jak_z_makefile() {
    let Some(dir) = pokered() else { return };
    let data = load_game_data(&dir).unwrap().oak_speech;
    assert_eq!(data.player_names, ["NEW NAME", "RED", "ASH", "JACK"]);
    assert_eq!(data.rival_names, ["NEW NAME", "BLUE", "GARY", "JOHN"]);
    assert_eq!(data.debug_names, ["NINTEN".to_owned(), "SONY".to_owned()]);
    assert_eq!(data.fade_palettes, [0x54, 0xA8, 0xFC, 0xF8, 0xF4, 0xE4]);
    assert_eq!(data.party_mon_speeds, [5, 16, 32]);
    assert_eq!(data.new_game_warp, [38, 3, 6, 4]); // REDS_HOUSE_2F, 3, 6, REDS_HOUSE_2
    assert!(data.alphabets[0].starts_with("ABCDEFGHI") && data.alphabets[0].ends_with("lower case@"));
    assert!(data.alphabets[1].ends_with("<ED>UPPER CASE@"));
    assert_eq!(data.party_icon_copies.len(), 28);
    if built(&dir, "gfx/sprites/red.2bpp").is_none() {
        eprintln!("pomijam: pokered niezbudowany (brak .2bpp)");
        return;
    }
    let cat = |files: &[&str]| -> Vec<u8> { files.iter().flat_map(|f| built(&dir, f).unwrap()).collect() };
    for (pic, file) in data.pics.iter().zip([
        "gfx/trainers/prof.oak.2bpp",
        "gfx/trainers/rival1.2bpp",
        "gfx/player/red.2bpp",
        "gfx/player/shrink1.2bpp",
        "gfx/player/shrink2.2bpp",
    ]) {
        assert_eq!(to_2bpp(&pic.tiles), cat(&[file]), "{file}");
    }
    assert_eq!(
        to_2bpp(&data.red_sprite),
        cat(&["gfx/sprites/red.2bpp"])[..12 * 16]
    );
    assert_eq!(
        to_2bpp(&data.hp_bar_status),
        cat(&["gfx/font/font_battle_extra.2bpp"])
    );
    let ed: Vec<u8> = to_2bpp(&data.ed_tile).chunks(2).map(|p| p[0]).collect();
    assert_eq!(ed, cat(&["gfx/font/ED.1bpp"]));
    // MonsterSprite kafelki 12–15 → vSprites $00 (ICON_MON << 2).
    let (dest, tiles) = &data.party_icon_copies[0];
    assert_eq!(
        (*dest, to_2bpp(tiles)),
        (0, cat(&["gfx/sprites/monster.2bpp"])[12 * 16..16 * 16].to_vec())
    );
    // PokeBallSprite: 8 kafelków — 4 własne i początek FossilSprite (jak w ROM-ie).
    let (_, tiles) = &data.party_icon_copies[1];
    assert_eq!(
        to_2bpp(tiles),
        cat(&["gfx/sprites/poke_ball.2bpp", "gfx/sprites/fossil.2bpp"])[..8 * 16]
    );
    // BugIconFrame2 = bug.2bpp od $20: kafelki 2 i 3.
    let bug = cat(&["gfx/icons/bug.2bpp"]);
    assert_eq!(to_2bpp(&data.party_icon_copies[5].1), bug[32..48]);
    assert_eq!(to_2bpp(&data.party_icon_copies[6].1), bug[48..64]);
    // TradeBubbleIconGFX kafelki 4–7 → ICONOFFSET + ICON_TRADEBUBBLE << 2.
    let (dest, tiles) = &data.party_icon_copies[27];
    assert_eq!(to_2bpp(tiles), cat(&["gfx/trade/bubble.2bpp"])[4 * 16..8 * 16]);
    assert_eq!(*dest, 0x40 + (0x0E << 2));
}

#[test]
fn dane_gatunkow_z_pokered() {
    let Some(dir) = pokered() else { return };
    let data = load_game_data(&dir).unwrap().pokemon;
    assert_eq!(data.names.len(), 190);
    let charmander = 0xB0; // CHARMANDER (numer wewnętrzny)
    let i = charmander - 1;
    assert_eq!(data.names[i], "CHARMANDER");
    assert_eq!(data.dex_order[i], 4);
    let base = data.base_stats[3];
    assert_eq!(
        (base.dex, base.stats, base.catch_rate, base.base_exp),
        (4, [39, 52, 43, 65, 50], 45, 65)
    );
    assert_eq!(base.sprite_dim, 0x55);
    assert_eq!(data.dex_entries[i].species, "LIZARD");
    assert_eq!(
        (
            data.dex_entries[i].feet,
            data.dex_entries[i].inches,
            data.dex_entries[i].weight
        ),
        (2, 0, 190)
    );
    assert_eq!(data.dex_entries[i].description, "_CharmanderDexEntry");
    assert_eq!(data.learnsets[i].first(), Some(&(9, 52))); // EMBER
    // ETAP R16: EVOLVE_LEVEL, 16, CHARMELEON ($B2); EEVEE — trzy ewolucje przedmiotem po 4 bajty.
    assert_eq!(data.evolutions[i], [1, 16, 0xB2]);
    assert_eq!(data.evolutions[0x66 - 1].len(), 12);
    // ETAP R36: `tmhm` CHARMANDERA (bajty jak w ROM-ie: TM01, TM03, TM05… oraz HM01 i HM04).
    assert_eq!(base.tmhm, [0xB5, 0x03, 0x4F, 0xC8, 0xE3, 0x08, 0x26]);
    assert_eq!(data.hm_moves, [15, 19, 57, 70, 148]); // CUT, FLY, SURF, STRENGTH, FLASH
    assert_eq!(data.moves[9], [10, 0, 40, 0, 255, 35]); // SCRATCH, NORMAL, 100 % = $FF
    assert_eq!(data.moves_bank, 0x0E);
    assert_eq!(data.growth_rates[3], [6, 5, -15, 100, 140]);
    assert_eq!((data.icons.len(), data.icons[3], data.icons[0]), (151, 0, 7)); // ICON_MON, ICON_GRASS
}

/// ETAP R36: `TechnicalMachines`, ceny TM i flagi nauki 150 gatunków jak w zbudowanym ROM-ie (`make red`; bez niego
/// tylko wybrane wartości).
#[test]
fn maszyny_tm_hm_z_pokered() {
    let Some(dir) = pokered() else { return };
    let data = load_game_data(&dir).unwrap();
    let items = &data.battle.items;
    assert_eq!((items.machine_moves.len(), items.tm_prices.len()), (55, 50));
    assert_eq!(items.machine_moves[0], 5); // TM01 MEGA PUNCH
    assert_eq!(items.machine_moves[50..], data.pokemon.hm_moves[..]);
    assert_eq!((items.tm_prices[0], items.tm_prices[49]), (3, 2));
    let (Ok(rom), Ok(sym)) = (
        std::fs::read(dir.root().join("pokered.gbc")),
        std::fs::read_to_string(dir.root().join("pokered.sym")),
    ) else {
        return;
    };
    let at = |label: &str| {
        let line = sym.lines().find(|l| l.ends_with(&format!(" {label}"))).unwrap();
        let bank = usize::from_str_radix(&line[..2], 16).unwrap();
        let address = usize::from_str_radix(&line[3..7], 16).unwrap();
        bank * 0x4000 + address - if bank == 0 { 0 } else { 0x4000 }
    };
    let machines = at("TechnicalMachines");
    assert_eq!(items.machine_moves[..], rom[machines..machines + 55]);
    let prices = at("TechnicalMachinePrices");
    for (i, price) in items.tm_prices.iter().enumerate() {
        let byte = rom[prices + i / 2];
        assert_eq!(
            *price,
            if i % 2 == 0 { byte >> 4 } else { byte & 0x0F },
            "TM{}",
            i + 1
        );
    }
    assert_eq!(data.pokemon.base_stats.len(), 151);
    let table = at("BaseStats");
    for (i, base) in data.pokemon.base_stats.iter().enumerate() {
        // ETAP R38: MEW ma statystyki w osobnym miejscu (`MewBaseStats`).
        let entry = if i == 150 {
            at("MewBaseStats")
        } else {
            table + i * 28
        };
        assert_eq!(rom[entry], base.dex);
        assert_eq!(rom[entry + 1..entry + 6], base.stats, "gatunek {}", base.dex);
        assert_eq!(rom[entry + 10], base.sprite_dim, "gatunek {}", base.dex);
        assert_eq!(rom[entry + 19], base.growth_rate, "gatunek {}", base.dex);
        assert_eq!(rom[entry + 20..entry + 27], base.tmhm, "gatunek {}", base.dex);
    }
}

#[test]
fn symbole_zgodne_z_pokered_sym() {
    let Some(dir) = pokered() else { return };
    let Ok(text) = std::fs::read_to_string(dir.root().join("pokered.sym")) else {
        return;
    };
    let sym = rustred_asm::sym::read_sym(&text);
    for (name, address) in rustred_asm::symbole::RAM {
        assert_eq!(sym.get(*name).map(|a| a.address), Some(*address), "{name}");
    }
    for (name, bank) in rustred_asm::symbole::BANKS {
        assert_eq!(sym.get(*name).map(|a| a.bank), Some(*bank), "{name}");
    }
}

/// ETAP R11: `TypeNames` z rozwiniętym `REPT` — indeks = numer typu (FIRE $14, GRASS $16, DRAGON $1A).
#[test]
fn nazwy_typow_wedlug_numeru() {
    let Some(dir) = pokered() else { return };
    let data = rustred_asm::loader::load_game_data(&dir).unwrap();
    let names = &data.battle.type_names;
    assert_eq!(names.len(), 0x1B);
    assert_eq!(names[0x08], "GHOST");
    assert_eq!(names[0x09], "NORMAL");
    assert_eq!(names[0x14], "FIRE");
    assert_eq!(names[0x16], "GRASS");
    assert_eq!(names[0x1A], "DRAGON");
}

#[test]
fn stale_walki_zgadzaja_sie_z_pokered() {
    let Some(dir) = pokered() else { return };
    let c = rustred_asm::loader::load_constants(&dir).unwrap();
    for (name, value) in rustred_core::engine::battle::consts::ALL {
        assert_eq!(c.require(name).unwrap(), i32::from(*value), "{name}");
    }
}

/// Dane trenerów (ETAP R24): drużyny, nazwy, obrazki (`ChiefPic` bez własnego `INCBIN` = `ScientistPic`), nagrody,
/// AI, ruchy specjalne i stałe użyte w porcie.
#[test]
fn dane_trenerow_z_pokered() {
    let Some(dir) = pokered() else { return };
    let consts = rustred_asm::loader::load_constants(&dir).unwrap();
    let t = rustred_asm::trainers::load_trainer_data(&dir, &consts).unwrap();
    let c = |name: &str| u8::try_from(consts.require(name).unwrap()).unwrap();
    assert_eq!(t.names.len(), usize::from(c("LANCE"))); // ostatnia klasa
    let rival1 = usize::from(c("RIVAL1") - 1);
    let bug = usize::from(c("BUG_CATCHER") - 1);
    let at = t.party_offsets[rival1];
    assert_eq!(t.parties[at..at + 3], [5, c("SQUIRTLE"), 0]);
    let at = t.party_offsets[bug];
    assert_eq!(t.parties[at..at + 4], [6, c("WEEDLE"), c("CATERPIE"), 0]);
    assert_eq!(t.names[bug], "BUG CATCHER");
    assert_eq!(t.pics[rival1].name, "Rival1Pic");
    assert_eq!((t.pics[rival1].width, t.pics[rival1].height), (7, 7));
    let chief = usize::from(c("CHIEF") - 1);
    assert_eq!(t.pics[chief].tiles, t.pics[chief + 1].tiles); // ChiefPic → ScientistPic
    assert_eq!(t.base_money[rival1], [0x00, 0x35, 0x00]);
    assert_eq!(t.base_money[bug], [0x00, 0x10, 0x00]);
    assert_eq!(t.move_choices[bug], [1]);
    assert_eq!(t.move_choices[0].len(), 0);
    assert_eq!(t.ai[c("BROCK") as usize - 1], (5, "BrockAI".to_owned()));
    assert_eq!(t.lone_moves.len(), 8);
    assert_eq!(t.team_moves[0], [c("LORELEI"), c("BLIZZARD")]);
    assert_eq!(t.defeat_names[bug].as_deref(), Some("BUG CATCHER"));
    assert_eq!(t.defeat_names[rival1], None);
    // Stałe w porcie.
    assert_eq!(
        (
            rustred_core::engine::battle::get_trainer_name::RIVAL1,
            rustred_core::engine::battle::get_trainer_name::RIVAL2,
            rustred_core::engine::battle::get_trainer_name::RIVAL3
        ),
        (c("RIVAL1"), c("RIVAL2"), c("RIVAL3"))
    );
    assert_eq!(
        hw::EVENT_BATTLED_RIVAL_IN_OAKS_LAB,
        u16::try_from(consts.require("EVENT_BATTLED_RIVAL_IN_OAKS_LAB").unwrap()).unwrap()
    );
    assert_eq!(
        (
            c("CHARMANDER"),
            c("BULBASAUR"),
            c("SKY_ATTACK"),
            c("MEGA_DRAIN"),
            c("FIRE_BLAST"),
            c("BLIZZARD")
        ),
        (0xB0, 0x99, 0x8F, 0x48, 0x7E, 0x3B)
    );
}

/// ETAP R25: trenerzy map ze `scripts/*.asm` — Viridian Forest i liczba map z prostym skryptem trenerów.
#[test]
fn trenerzy_map_z_pokered() {
    let Some(dir) = pokered() else { return };
    let consts = rustred_asm::loader::load_constants(&dir).unwrap();
    let data = load_game_data(&dir).unwrap();
    let forest = data.map_by_label("ViridianForest").unwrap();
    let t = forest.trainers.as_ref().unwrap();
    assert_eq!(t.script_var.as_deref(), Some("wViridianForestCurScript"));
    assert_eq!(t.headers.len(), 3);
    let event = u16::try_from(consts.require("EVENT_BEAT_VIRIDIAN_FOREST_TRAINER_0").unwrap()).unwrap();
    let h = t.headers[0];
    assert_eq!((h.flag_bit, h.engage_distance), (2, 0x40));
    assert_eq!(h.flag_byte, 0xD747 + (event - 2) / 8);
    assert_eq!(t.headers[2].engage_distance, 0x10);
    let name = |i: u16| data.text.names[usize::from(i)].clone();
    assert_eq!(name(h.before), "ViridianForestYoungster2BattleText");
    assert_eq!(name(h.end), "ViridianForestYoungster2EndBattleText");
    assert_eq!(name(h.after), "ViridianForestYoungster2AfterBattleText");
    let talk: Vec<(String, u8)> = t.talk_texts.iter().map(|&(i, n)| (name(i), n)).collect();
    assert_eq!(talk[0], ("ViridianForestYoungster2Text".to_owned(), 0));
    assert_eq!(talk.len(), 3);
    // Mapy z trenerami: 68, w tym 25 z samym `ExecuteCurMapScriptInTable` i trzema krokami trenerów.
    let with_trainers: Vec<_> = data.maps.iter().filter_map(|m| m.trainers.as_ref()).collect();
    assert_eq!(with_trainers.len(), 68);
    assert_eq!(
        with_trainers.iter().filter(|t| t.script_var.is_some()).count(),
        25
    );
    assert!(
        data.map_by_label("Route3")
            .unwrap()
            .trainers
            .as_ref()
            .unwrap()
            .script_var
            .is_some()
    );
    assert!(
        data.map_by_label("PewterGym")
            .unwrap()
            .trainers
            .as_ref()
            .unwrap()
            .script_var
            .is_none()
    );
}

/// ETAP R32: wszystkie kroki kolejki „Następne kroki gry” rozwiązują się z pokered (flagi, obiekty, przedmioty,
/// mapy, pola i warpy), z numerami znanymi z asm.
#[test]
fn kolejka_krokow_z_pokered() {
    let Some(dir) = pokered() else { return };
    let data = load_game_data(&dir).unwrap();
    assert_eq!(data.story.len(), 61);
    let krok = |klucz: &str| data.story.iter().find(|s| s.key == klucz).unwrap();
    assert_eq!(krok("pokedex").events[0], hw::EVENT_GOT_POKEDEX);
    assert_eq!(krok("starter").events, vec![hw::EVENT_GOT_STARTER]);
    assert_eq!(krok("starter").hide, vec![0x2B, 0x2C]); // TOGGLE_STARTER_BALL_1/2
    assert_eq!(krok("starter").starters, Some((0xB0, 0xB1))); // CHARMANDER, SQUIRTLE
    assert_eq!(krok("paczka").give, vec![0x46]); // OAKS_PARCEL
    assert_eq!(krok("giovanni").badge, Some(7));
    let dzialajace = data.story.iter().filter(|s| s.works).count();
    assert_eq!(dzialajace, 26);
    // Walkthrough (ETAP R33): 40 kroków, 12 rozdziałów, teleport przez kolejkę.
    assert_eq!(data.walkthrough.len(), 40);
    assert_eq!(data.walkthrough.last().map(|w| w.chapter), Some(11));
    let w = |klucz: &str| data.walkthrough.iter().find(|s| s.key == klucz).unwrap();
    assert_eq!(data.story[w("pokedex").story].key, "pokedex");
    assert_eq!(
        w("starter").done,
        rustred_core::walkthrough::WalkDone::Events(vec![hw::EVENT_GOT_STARTER])
    );
    // Viridian City = mapa 1 (bit wTownVisitedFlag), Viridian Forest to nie miasto.
    assert_eq!(
        w("route1").done,
        rustred_core::walkthrough::WalkDone::Map {
            label: "ViridianCity",
            town_bit: Some(1)
        }
    );
    assert!(matches!(
        w("las").done,
        rustred_core::walkthrough::WalkDone::Map { town_bit: None, .. }
    ));
}

/// ETAP R40: grafika karty trenera i kursor mapy regionu z PNG; przy zbudowanym pokered (`make red`) — zgodność
/// z plikami `.2bpp` i `.1bpp` (kolejność kafelków, kolory).
#[test]
fn grafika_karty_trenera_i_kursora() {
    let Some(dir) = pokered() else { return };
    let data = rustred_asm::trainer_card::load_trainer_card_data(&dir).unwrap();
    assert_eq!(data.text_box.len(), 9);
    assert_eq!(data.leader_names.len(), 0x17);
    assert_eq!(data.badge_numbers.len(), 8);
    assert_eq!(data.faces_and_badges.len(), 64);
    // Imiona liderów wymazane (wersja angielska) — puste kafelki; kółko za nimi nie jest puste.
    assert!(
        data.leader_names
            .iter()
            .take(22)
            .all(|t| t.iter().all(|&p| p == 0))
    );
    assert!(data.leader_names.last().unwrap().iter().any(|&p| p != 0));
    let game = load_game_data(&dir).unwrap();
    assert_eq!(game.trainer_card, data);
    assert_eq!(game.town_map.cursor.len(), 4);
    let built = |file: &str| dir.read(file, FileKind::Blocks).ok();
    for (file, tiles) in [
        ("gfx/trainer_card/trainer_info.2bpp", &data.text_box[..]),
        ("gfx/trainer_card/badge_numbers.2bpp", &data.badge_numbers[..]),
        ("gfx/trainer_card/badges.2bpp", &data.faces_and_badges[..]),
    ] {
        if let Some(bytes) = built(file) {
            assert_eq!(to_2bpp(tiles), bytes, "{file}");
        }
    }
    if let Some(bytes) = built("gfx/town_map/town_map_cursor.1bpp") {
        let double: Vec<u8> = bytes.iter().flat_map(|&b| [b, b]).collect();
        assert_eq!(to_2bpp(&game.town_map.cursor), double);
    }
}

/// ETAP R43: wymiany z NPC, grafika animacji wymiany, sale z odznakami, ławki i windy.
#[test]
fn zdarzenia_map_z_pokered() {
    let Some(dir) = pokered() else { return };
    let data = load_game_data(&dir).unwrap();
    let e = &data.map_events;
    assert_eq!(e.trades.len(), 10);
    // TRADE_FOR_MARCEL: ABRA ($94) za MR.MIME ($2A), TRADE_DIALOGSET_CASUAL.
    assert_eq!(
        (e.trades[1].give, e.trades[1].get, e.trades[1].dialog_set),
        (0x94, 0x2A, 0)
    );
    assert_eq!(e.trades[1].nickname, "MARCEL");
    assert!(
        e.trade_npcs
            .contains(&("Route2TradeHouseGameboyKidText".to_owned(), 1))
    );
    // Teksty w laboratorium na Cinnabar wybierają wymianę warunkowo — poza prostym wzorem.
    assert_eq!(e.trade_npcs.len(), 6);
    assert_eq!(e.map_badge_flags.len(), 8);
    // VIRIDIAN_GYM ($2D) ostatnia, EARTHBADGE = bit 7.
    assert_eq!(e.map_badge_flags[7], [0x2D, 0x80]);
    assert_eq!(e.bench_guys.len(), 12);
    assert_eq!(e.bench_guys[0].text, "ViridianCityPokecenterBenchGuyText");
    assert_eq!(e.elevators.len(), 3);
    assert_eq!(e.elevators[0].floors.len(), 7);
    assert_eq!(e.elevators[0].warp_maps[0], [5, 0x7A]);
    assert_eq!(e.game_boy_tilemap.len(), 48);
    assert_eq!(e.link_cable_tilemap.len(), 36);
    let mut game_boy = to_2bpp(&e.trading_gfx);
    let cable = game_boy.split_off(34 * 16);
    for (file, bytes) in [
        ("gfx/trade/game_boy.2bpp", game_boy),
        ("gfx/trade/link_cable.2bpp", cable),
        ("gfx/trade/cable_ball.2bpp", to_2bpp(&e.trading_gfx2)),
    ] {
        if let Some(built) = built(&dir, file) {
            assert_eq!(bytes, built, "{file}");
        }
    }
}

/// ETAP R44: strzałki, obrazki skamielin, teksty pomocników Oaka i ukrytych zdarzeń.
#[test]
fn pozostale_zdarzenia_map_z_pokered() {
    use rustred_core::data::{HiddenFunction, SpinnerSource};
    let Some(dir) = pokered() else { return };
    let data = load_game_data(&dir).unwrap();
    let e = &data.map_events;
    assert_eq!(e.spinner_facing, [0x08, 0x0C, 0x04, 0x00]);
    assert_eq!(e.gym_spinner_arrows.len(), 8);
    assert_eq!(e.gym_spinner_arrows[0].source, SpinnerSource::Anim(1));
    assert_eq!(e.gym_spinner_arrows[0].dest, 0x3C);
    assert_eq!(e.facility_spinner_arrows[4].source, SpinnerSource::Tileset(0x20));
    if let Some(built) = built(&dir, "gfx/overworld/spinners.2bpp") {
        assert_eq!(to_2bpp(&e.spinner_anim_tiles), built);
    }
    let arrows = |map: &str| {
        e.arrow_movements
            .iter()
            .find(|(m, _)| m == map)
            .map(|(_, a)| a.clone())
            .unwrap()
    };
    let gym = arrows("ViridianGym");
    assert_eq!(gym.len(), 12);
    // map_coord_movement 19, 11 → PAD_UP × 9.
    assert_eq!(
        (gym[0].y, gym[0].x, gym[0].moves.clone()),
        (11, 19, vec![(0x40, 9)])
    );
    assert!(arrows("RocketHideoutB2F").len() > 20);
    assert!(arrows("RocketHideoutB3F").len() > 5);
    for species in [0xB6, 0xB7] {
        assert!(data.intro.mon_pic(species).is_some(), "skamielina {species:#X}");
    }
    let t = &data.text;
    for label in [
        "OaksAideHiText",
        "OaksAideGotItemText",
        "StatusAilmentText1",
        "HowToLinkText",
        "BillsMonListText",
        "TurnPageText",
        "ViridianSchoolNotebookText5",
        "_Route15Gate2FOaksAideExpAllText",
    ] {
        assert!(t.index(label).and_then(|i| t.bytes(i)).is_some(), "{label}");
    }
    for label in [
        "ViridianSchoolNotebook",
        "ViridianSchoolBlackboard",
        "LinkCableHelp",
        "TMNotebook",
    ] {
        assert!(t.predef_id(label).is_some(), "{label}");
    }
    // `hidden_text_predef 3, 4, PrintNotebookText, ViridianSchoolNotebook` → argument = numer tekstu predef.
    let school = data
        .maps
        .iter()
        .find(|m| m.label == "ViridianSchoolHouse")
        .unwrap();
    let notebook = school
        .hidden_events
        .iter()
        .find(|h| (h.x, h.y) == (3, 4))
        .unwrap();
    assert_eq!(
        notebook.function,
        HiddenFunction::Other("PrintNotebookText".into())
    );
    assert_eq!(Some(notebook.argument), t.predef_id("ViridianSchoolNotebook"));
}
