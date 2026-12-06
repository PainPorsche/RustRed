//! `engine/menus/start_sub_menus.asm`: pozycje menu START (ETAP R5: `POKéMON` przy pustej drużynie, OPTION; ETAP R22:
//! menu drużyny, ekran statusu, zamiana kolejności).

use crate::engine::menus::main_menu::display_option_menu;
use crate::exec::GameResult;
use crate::home::copy2::{clear_screen, load_screen_tiles_from_buffer2};
use crate::home::load_font::load_text_box_tile_patterns;
use crate::home::text::coord;
use crate::home::update_sprites::update_sprites;
use crate::mem::Gb;

/// Pozycja menu START po wybraniu: `true` = wróć do `RedisplayStartMenu`.
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `StartMenu_Pokemon` (`wPartyCount = 0` → `RedisplayStartMenu`),
/// `StartMenu_Option` (`hAutoBGTransferEnabled = 0`, `ClearScreen`, `UpdateSprites`, `DisplayOptionMenu`,
/// `LoadScreenTilesFromBuffer2`, `LoadTextBoxTilePatterns`, `UpdateSprites`); `POKéMON` — [`start_menu_pokemon`].
///
/// # Uproszczenia
/// `POKéDEX`, ITEM, karta trenera i SAVE — kolejne etapy (R23–R27): tu komunikat w konsoli i powrót do menu (na
/// Game Boyu otworzyłyby się ich ekrany).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn start_sub_menu(gb: &mut Gb, item: u8) -> GameResult {
    match item {
        1 => start_menu_pokemon(gb).await?,
        5 => {
            gb.hram.auto_bg_transfer_enabled = 0;
            clear_screen(gb).await;
            update_sprites(gb);
            display_option_menu(gb, crate::engine::menus::main_menu::OPTION_LAG_FROM_START_MENU).await?;
            load_screen_tiles_from_buffer2(gb);
            load_text_box_tile_patterns(gb).await;
            update_sprites(gb);
        }
        _ => {
            let name = ["POKéDEX", "POKéMON", "ITEM", "karta trenera", "SAVE"]
                .get(usize::from(item))
                .copied()
                .unwrap_or("?");
            gb.port.log(&format!("[MENU] {name} — kolejny etap (R23–R27)"));
        }
    }
    Ok(())
}

/// Zastępuje spacjami 6 miejsc kursora menu drużyny w kolumnie 0 (wiersze 1, 3, …, 11).
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `ErasePartyMenuCursors`.
pub fn erase_party_menu_cursors(gb: &mut Gb) {
    for row in 0..6_u8 {
        crate::home::text::poke(gb, crate::home::text::coord(0, 1 + row * 2), crate::hw::ch::SPACE);
    }
}

/// `FIELD_MOVE_MON_MENU` (`wTextBoxID`).
pub const FIELD_MOVE_MON_MENU: u8 = 0x04;
/// `SWAP_MONS_PARTY_MENU`.
const SWAP_MONS_PARTY_MENU: u8 = 4;
/// Numery bitów odznak w `wObtainedBadges`.
mod badge {
    /// `BIT_BOULDERBADGE`.
    pub const BOULDER: u8 = 0;
    /// `BIT_CASCADEBADGE`.
    pub const CASCADE: u8 = 1;
    /// `BIT_THUNDERBADGE`.
    pub const THUNDER: u8 = 2;
    /// `BIT_RAINBOWBADGE`.
    pub const RAINBOW: u8 = 3;
    /// `BIT_SOULBADGE`.
    pub const SOUL: u8 = 4;
}

/// `POKéMON` z menu START: menu drużyny, podmenu z ruchami pola, STATS, SWITCH i CANCEL, ekran statusu i zamiana
/// kolejności; powrót do `RedisplayStartMenu`.
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `StartMenu_Pokemon` (`.loop`, `.checkIfPokemonChosen`, `.exitMenu`,
/// `.chosePokemon`, `.adjustMenuVariablesLoop`, `.storeMenuVariables`, `.choseSwitch`, `.choseStats`,
/// `.choseOutOfBattleMove`, `.newBadgeRequired`), `SwitchPartyMon_InitVarOrSwapData`.
///
/// # Uproszczenia
/// Ruchy pola z odznaką (CUT, FLY, SURF, STRENGTH, FLASH) oraz DIG i TELEPORT — etap R27, SOFTBOILED — etap R23
/// (użycie mikstury poza walką): zapis w konsoli i powrót do menu drużyny jak po nieudanym użyciu; bez odznaki
/// „No! A new BADGE is required.” jak na Game Boyu.
///
/// # Errors
/// Soft reset w menu i tekstach.
pub async fn start_menu_pokemon(gb: &mut Gb) -> GameResult {
    use crate::ram::{W_MENU_ITEM_TO_SWAP, W_PARTY_MENU_TYPE_OR_MESSAGE_ID};
    if gb.wram.party_count == 0 {
        return Ok(());
    }
    'start: loop {
        gb.w8(W_MENU_ITEM_TO_SWAP, 0);
        gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, 0);
        gb.wram.update_sprites_enabled = 0;
        let mut chosen = crate::home::pokemon::display_party_menu(gb).await?;
        loop {
            if !chosen {
                // .exitMenu
                crate::home::palettes::gb_pal_white_out_with_delay3(gb).await;
                restore_screen_tiles_and_reload_tile_patterns(gb).await;
                crate::home::fade::load_gb_pal(gb);
                return Ok(());
            }
            let (keys, max, item) = field_move_mon_menu(gb).await?;
            let go_back = if keys & crate::hw::PAD_B != 0 {
                true
            } else if item == max {
                chosen = false;
                continue;
            } else if item == max.wrapping_sub(1) {
                // .choseSwitch
                if gb.wram.party_count < 2 {
                    continue 'start;
                }
                switch_party_mon_init_var_or_swap_data(gb);
                gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, SWAP_MONS_PARTY_MENU);
                chosen = crate::home::pokemon::go_back_to_party_menu(gb).await?;
                false
            } else if item == max.wrapping_sub(2) {
                // .choseStats
                crate::home::clear_sprites::clear_sprites(gb);
                gb.w8(crate::ram::W_MON_DATA_LOCATION, 0);
                crate::engine::pokemon::status_screen::status_screen(gb).await?;
                crate::engine::pokemon::status_screen::status_screen2(gb).await?;
                crate::home::reload_tiles::reload_map_data(gb);
                continue 'start;
            } else {
                chose_out_of_battle_move(gb, item).await?;
                true
            };
            if go_back {
                // .loop
                gb.w8(W_MENU_ITEM_TO_SWAP, 0);
                gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, 0);
                chosen = crate::home::pokemon::go_back_to_party_menu(gb).await?;
            }
        }
    }
}

/// Podmenu wybranego Pokémona (ruchy pola, STATS, SWITCH, CANCEL) i wybór w nim; zwraca (przyciski, najwyższy
/// numer pozycji, wybrana pozycja). Ekran wraca z bufora 1.
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `StartMenu_Pokemon.chosePokemon` (`SaveScreenTilesToBuffer1`,
/// `DisplayTextBoxID`, `.adjustMenuVariablesLoop`, `.storeMenuVariables`, `HandleMenuInput`,
/// `LoadScreenTilesFromBuffer1`).
///
/// # Errors
/// Soft reset w menu.
async fn field_move_mon_menu(gb: &mut Gb) -> GameResult<(u8, u8, u8)> {
    crate::home::copy2::save_screen_tiles_to_buffer1(gb);
    gb.wram.text_box_id = FIELD_MOVE_MON_MENU;
    crate::engine::menus::text_box::display_text_box_id(gb).await?;
    let (mut b, mut c) = (2_u8, 12_u8);
    for i in 0..4_u16 {
        if gb.r8(crate::ram::W_FIELD_MOVES + i) == 0 {
            break;
        }
        b = b.wrapping_add(1);
        c = c.wrapping_sub(2);
    }
    gb.wram.top_menu_item_y = c;
    gb.wram.top_menu_item_x = gb.r8(crate::ram::H_FIELD_MOVE_MON_MENU_TOP_MENU_ITEM_X);
    gb.wram.current_menu_item = 0;
    gb.wram.max_menu_item = b;
    gb.wram.menu_watched_keys = crate::hw::PAD_A | crate::hw::PAD_B;
    gb.wram.last_menu_item = 0;
    let keys = crate::home::window::handle_menu_input(gb).await?;
    crate::home::copy2::load_screen_tiles_from_buffer1(gb);
    Ok((keys, b, gb.wram.current_menu_item))
}

/// Ruch pola nr `item` z `wFieldMoves`: bez wymaganej odznaki „No! A new BADGE is required.”, inaczej zapis
/// w konsoli (kolejne etapy).
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `StartMenu_Pokemon.choseOutOfBattleMove` (`GetPartyMonName`,
/// `.outOfBattleMovePointers`, `.cut`, `.fly`, `.surf`, `.strength`, `.flash`, `.newBadgeRequired`).
///
/// # Errors
/// Soft reset w tekście.
async fn chose_out_of_battle_move(gb: &mut Gb, item: u8) -> GameResult {
    let which = gb.wram.which_pokemon;
    crate::home::names::get_party_mon_name(gb, which);
    let index = gb.r8(crate::ram::W_FIELD_MOVES + u16::from(item));
    let badges = gb.wram.obtained_badges[0];
    let (name, needed) = match index {
        1 => ("CUT", Some(badge::CASCADE)),
        2 => ("FLY", Some(badge::THUNDER)),
        3 | 4 => ("SURF", Some(badge::SOUL)),
        5 => ("STRENGTH", Some(badge::RAINBOW)),
        6 => ("FLASH", Some(badge::BOULDER)),
        7 => ("DIG", None),
        8 => ("TELEPORT", None),
        _ => ("SOFTBOILED", None),
    };
    if let Some(bit) = needed
        && badges & (1 << bit) == 0
    {
        let src = crate::engine::movie::oak_speech::oak_speech::far_text(gb, &["_NewBadgeRequiredText"]);
        return crate::home::text::print_text(gb, src).await;
    }
    let step = if name == "SOFTBOILED" { "R23" } else { "R27" };
    gb.port
        .log(&format!("[{step}] ruch pola {name} poza walką — kolejny etap"));
    Ok(())
}

/// Przy `wMenuItemToSwap` = 0 zapamiętuje Pokémona do zamiany (`wWhichPokemon` + 1), inaczej zamienia gatunek,
/// strukturę, OT i przezwisko z Pokémonem `wCurrentMenuItem` (zamiana z samym sobą tylko kasuje wybór).
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `SwitchPartyMon_InitVarOrSwapData` (`.pickedMonsToSwap`,
/// `.swappingDifferentMons`; bufor `wSwitchPartyMonTempBuffer`, `hSwapTemp`).
pub fn switch_party_mon_init_var_or_swap_data(gb: &mut Gb) {
    use crate::ram::{
        H_SWAP_TEMP, W_MENU_ITEM_TO_SWAP, W_PARTY_MENU_TYPE_OR_MESSAGE_ID, W_PARTY_MON_NICKS, W_PARTY_MON_OT,
        W_PARTY_MONS, W_PARTY_SPECIES, W_SWAPPED_MENU_ITEM, W_SWITCH_PARTY_MON_TEMP_BUFFER,
    };
    let swap = gb.r8(W_MENU_ITEM_TO_SWAP);
    if swap == 0 {
        let which = gb.wram.which_pokemon;
        gb.w8(W_MENU_ITEM_TO_SWAP, which.wrapping_add(1));
        return;
    }
    gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, 0);
    let b = swap.wrapping_sub(1);
    let current = gb.wram.current_menu_item;
    gb.w8(W_SWAPPED_MENU_ITEM, current);
    if current == b {
        gb.w8(W_MENU_ITEM_TO_SWAP, 0);
        gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, 0);
        return;
    }
    gb.w8(W_MENU_ITEM_TO_SWAP, b);
    let (x, y) = (u16::from(current), u16::from(b));
    let first = gb.r8(W_PARTY_SPECIES + x);
    gb.w8(H_SWAP_TEMP, first);
    let second = gb.r8(W_PARTY_SPECIES + y);
    gb.w8(W_PARTY_SPECIES + x, second);
    gb.w8(W_PARTY_SPECIES + y, first);
    for (base, len) in [
        (W_PARTY_MONS, 44_u16),
        (W_PARTY_MON_OT, 11),
        (W_PARTY_MON_NICKS, 11),
    ] {
        gb.copy_mem(base + x * len, W_SWITCH_PARTY_MON_TEMP_BUFFER, len);
        gb.copy_mem(base + y * len, base + x * len, len);
        gb.copy_mem(W_SWITCH_PARTY_MON_TEMP_BUFFER, base + y * len, len);
    }
    gb.w8(W_SWAPPED_MENU_ITEM, b);
    gb.w8(W_MENU_ITEM_TO_SWAP, 0);
    gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, 0);
}

/// Zamiana kolejności dwóch Pokémonów w menu drużyny: dane, wyczyszczone wiersze i ikony obu wpisów (z dźwiękiem
/// `SFX_SWAP`), menu narysowane od nowa.
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `SwitchPartyMon`, `SwitchPartyMon_ClearGfx`; dalej
/// `engine/menus/party_menu.asm` → `RedrawPartyMenu_`.
///
/// # Errors
/// Soft reset w tekście.
pub async fn switch_party_mon(gb: &mut Gb) -> GameResult {
    switch_party_mon_init_var_or_swap_data(gb);
    let swapped = gb.r8(crate::ram::W_SWAPPED_MENU_ITEM);
    switch_party_mon_clear_gfx(gb, swapped).await;
    let current = gb.wram.current_menu_item;
    switch_party_mon_clear_gfx(gb, current).await;
    crate::engine::menus::party_menu::redraw_party_menu_(gb).await
}

/// Czyści dwa wiersze wpisu `a` w menu drużyny i chowa 4 sprite'y jego ikony, czeka na koniec dźwięku i gra
/// `SFX_SWAP`.
///
/// # Źródło asm
/// `engine/menus/start_sub_menus.asm` → `SwitchPartyMon_ClearGfx` (`.clearMonBGLoop`, `.clearMonOAMLoop`).
async fn switch_party_mon_clear_gfx(gb: &mut Gb, a: u8) {
    gb.fill_mem(coord(0, 0) + u16::from(a) * 40, 40, crate::hw::ch::SPACE);
    for i in 0..4_usize {
        if let Some(y) = gb.wram.shadow_oam.get_mut(usize::from(a) * 16 + i * 4) {
            *y = 160;
        }
    }
    crate::home::audio::wait_for_sound_to_finish_oracle(gb).await;
    crate::home::audio::play_sound(gb, crate::home::audio::Sfx::Swap);
}

/// Przywraca ekran z bufora 2 i grafiki mapy po menu pełnoekranowym.
///
/// # Źródło asm
/// `home/palettes.asm` → `RestoreScreenTilesAndReloadTilePatterns` (`ClearSprites`, `wUpdateSpritesEnabled = 1`,
/// `ReloadMapSpriteTilePatterns`, `LoadScreenTilesFromBuffer2`, `LoadTextBoxTilePatterns`, `Delay3`).
///
/// # Uproszczenia
/// Paleta Super Game Boya (`RunDefaultPaletteCommand`) pominięta.
pub async fn restore_screen_tiles_and_reload_tile_patterns(gb: &mut Gb) {
    crate::home::clear_sprites::clear_sprites(gb);
    gb.wram.update_sprites_enabled = 1;
    crate::home::reload_sprites::reload_map_sprite_tile_patterns(gb).await;
    load_screen_tiles_from_buffer2(gb);
    load_text_box_tile_patterns(gb).await;
    crate::home::palettes::delay3(gb).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::{DivModel, tests::test_data};
    use crate::ram::{
        W_MENU_ITEM_TO_SWAP, W_PARTY_MON_NICKS, W_PARTY_MON_OT, W_PARTY_MONS, W_PARTY_SPECIES,
        W_SWAPPED_MENU_ITEM,
    };
    use std::rc::Rc;

    /// Drużyna trzech Pokémonów: gatunek, pierwszy bajt struktury, OT i przezwisko = numer + 1.
    fn gb() -> Gb {
        let mut gb = Gb::after_init(Rc::default(), Rc::new(test_data()), DivModel::default());
        for i in 0..3_u16 {
            let value = u8::try_from(i + 1).unwrap();
            gb.w8(W_PARTY_SPECIES + i, value);
            gb.w8(W_PARTY_MONS + i * 44 + 43, value);
            gb.w8(W_PARTY_MON_OT + i * 11, value);
            gb.w8(W_PARTY_MON_NICKS + i * 11 + 10, value);
        }
        gb
    }

    #[test]
    fn zamiana_kolejnosci_przenosi_gatunek_strukture_ot_i_przezwisko() {
        let mut gb = gb();
        gb.wram.which_pokemon = 2;
        switch_party_mon_init_var_or_swap_data(&mut gb);
        assert_eq!(gb.r8(W_MENU_ITEM_TO_SWAP), 3);
        gb.wram.current_menu_item = 0;
        switch_party_mon_init_var_or_swap_data(&mut gb);
        assert_eq!(gb.r8(W_MENU_ITEM_TO_SWAP), 0);
        assert_eq!(gb.r8(W_SWAPPED_MENU_ITEM), 2);
        assert_eq!(gb.r8(W_PARTY_SPECIES), 3);
        assert_eq!(gb.r8(W_PARTY_SPECIES + 2), 1);
        assert_eq!(gb.r8(W_PARTY_MONS + 43), 3);
        assert_eq!(gb.r8(W_PARTY_MONS + 2 * 44 + 43), 1);
        assert_eq!(gb.r8(W_PARTY_MON_OT), 3);
        assert_eq!(gb.r8(W_PARTY_MON_NICKS + 2 * 11 + 10), 1);
        assert_eq!(gb.r8(W_PARTY_SPECIES + 1), 2);
    }

    #[test]
    fn zamiana_z_samym_soba_kasuje_wybor() {
        let mut gb = gb();
        gb.wram.which_pokemon = 1;
        switch_party_mon_init_var_or_swap_data(&mut gb);
        gb.wram.current_menu_item = 1;
        switch_party_mon_init_var_or_swap_data(&mut gb);
        assert_eq!(gb.r8(W_MENU_ITEM_TO_SWAP), 0);
        assert_eq!(gb.r8(W_PARTY_SPECIES + 1), 2);
    }
}
