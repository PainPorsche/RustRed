//! `engine/menus/party_menu.asm`: rysowanie menu drużyny (ETAP R19; ABLE / NOT ABLE — ETAP R36).

use crate::engine::gfx::hp_bar::get_health_bar_color;
use crate::engine::gfx::mon_icons::{
    load_mon_party_sprite_gfx_with_lcd_disabled, write_mon_party_sprite_oam_by_party_index,
};
use crate::engine::menus::start_sub_menus::erase_party_menu_cursors;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::engine::pokemon::status_screen::draw_hp2;
use crate::exec::GameResult;
use crate::home::copy2::clear_screen;
use crate::home::palettes::{delay3, gb_pal_normal};
use crate::home::text::{Src, coord, place_string, poke, print_text};
use crate::home::update_sprites::update_sprites;
use crate::hw::{BIT_NO_TEXT_DELAY, ch};
use crate::mem::Gb;
use crate::ram::{
    H_PARTY_MON_INDEX, W_LOADED_MON_LEVEL, W_LOADED_MON_STATUS, W_MENU_ITEM_TO_SWAP, W_NAME_BUFFER,
    W_PARTY_MENU_HP_BAR_COLORS, W_PARTY_MENU_TYPE_OR_MESSAGE_ID, W_PARTY_SPECIES, W_WHICH_PARTY_MENU_HP_BAR,
};

/// `NORMAL_PARTY_MENU`: „Choose a #MON.”.
pub const NORMAL_PARTY_MENU: u8 = 0;
/// `USE_ITEM_PARTY_MENU`: „Use item on which #MON?” (ETAP R20).
pub const USE_ITEM_PARTY_MENU: u8 = 1;
/// `BATTLE_PARTY_MENU`: „Bring out which #MON?” (wybór po omdleniu).
pub const BATTLE_PARTY_MENU: u8 = 2;
/// `TMHM_PARTY_MENU`: „Use TM on which #MON?” z ABLE / NOT ABLE (ETAP R36).
pub const TMHM_PARTY_MENU: u8 = 3;
/// `SWAP_MONS_PARTY_MENU`.
const SWAP_MONS_PARTY_MENU: u8 = 4;
/// `EVO_STONE_PARTY_MENU`: „Use item on which #MON?” z ABLE / NOT ABLE (ETAP R36).
pub const EVO_STONE_PARTY_MENU: u8 = 5;
/// `EVOLVE_ITEM`.
const EVOLVE_ITEM: u8 = 2;
/// `FIRST_PARTY_MENU_TEXT_ID`: od tej wartości `wPartyMenuTypeOrMessageID` to komunikat użycia przedmiotu.
const FIRST_PARTY_MENU_TEXT_ID: u8 = 0xF0;
/// `PartyMenuItemUseMessagePointers` (indeks = komunikat & $0F).
const ITEM_USE_MESSAGES: [&str; 9] = [
    "_AntidoteText",
    "_BurnHealText",
    "_IceHealText",
    "_AwakeningText",
    "_ParlyzHealText",
    "_PotionText",
    "_FullHealText",
    "_ReviveText",
    "_RareCandyText",
];
/// `PartyMenuMessagePointers` (teksty `text_far`).
const PARTY_MENU_MESSAGES: [&str; 6] = [
    "_PartyMenuNormalText",
    "_PartyMenuItemUseText",
    "_PartyMenuBattleText",
    "_PartyMenuUseTMText",
    "_PartyMenuSwapMonText",
    "_PartyMenuItemUseText",
];

/// Czyści ekran, wczytuje grafiki ikon i rysuje menu drużyny od nowa.
///
/// # Źródło asm
/// `engine/menus/party_menu.asm` → `DrawPartyMenu_` (`hAutoBGTransferEnabled = 0`, `ClearScreen`, `UpdateSprites`,
/// `LoadMonPartySpriteGfxWithLCDDisabled`), dalej [`redraw_party_menu_`].
///
/// # Errors
/// Soft reset w tekście.
pub async fn draw_party_menu_(gb: &mut Gb) -> GameResult {
    gb.hram.auto_bg_transfer_enabled = 0;
    clear_screen(gb).await;
    update_sprites(gb);
    load_mon_party_sprite_gfx_with_lcd_disabled(gb);
    redraw_party_menu_(gb).await
}

/// Rysuje wpisy drużyny (imię, ikona, status albo „FNT”, pasek HP z liczbami, poziom) i komunikat menu.
///
/// # Źródło asm
/// `engine/menus/party_menu.asm` → `RedrawPartyMenu_` (`.loop`, `.skipUnfilledRightArrow`, `.teachMoveMenu`,
/// `.placeMoveLearnabilityString`, `.evolutionStoneMenu`, `.placeEvolutionStoneString`, `.printLevel`,
/// `.afterDrawingMonEntries`, `.printMessage`, `.done`), `SetPartyMenuHPBarColor`; `home/pokemon.asm` →
/// `PrintStatusCondition`, `PrintLevel`.
///
/// # Zgodność ze sprzętem
/// Rysowanie nie czeka na klatki; ekran pokazuje dopiero `PrintText` (`Delay3`) i `Delay3` po włączeniu
/// `hAutoBGTransferEnabled`. Po `EnableLCD` w [`draw_party_menu_`] klatka zaczyna się od nowa i rysowanie dwóch
/// wpisów jej nie mieści: VBlank w dzieleniu paska HP (w testach z wyroczni `# pc`, w grze przy drugim wpisie).
///
/// # Uproszczenia
/// Paleta Super Game Boya (`InitPartyMenuBlkPacket`, `RunPaletteCommand`) pominięta.
///
/// # Errors
/// Soft reset w tekście.
pub async fn redraw_party_menu_(gb: &mut Gb) -> GameResult {
    let menu_type = gb.r8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID);
    if menu_type != SWAP_MONS_PARTY_MENU {
        erase_party_menu_cursors(gb);
        crate::engine::gfx::palettes::init_party_menu_blk_packet(gb);
        let mut hl = coord(3, 0);
        gb.w8(H_PARTY_MON_INDEX, 0);
        gb.w8(W_WHICH_PARTY_MENU_HP_BAR, 0);
        for c in 0..6_u8 {
            if gb.r8(W_PARTY_SPECIES.wrapping_add(u16::from(c))) == 0xFF {
                break;
            }
            crate::home::names::get_party_mon_name(gb, c);
            place_string(gb, Src::Ram(W_NAME_BUFFER), hl).await?;
            let index = gb.r8(H_PARTY_MON_INDEX);
            write_mon_party_sprite_oam_by_party_index(gb, index);
            // ETAP R23: VBlank bywa w `CopyData` kopii OAM ikon do `wMonPartySpritesSavedOAM` (HL w `wShadowOAM`;
            // wyrocznia `# pc` z `wWhichPokemon` poprzedniego wpisu). W grze bez, a w menu z ABLE / NOT ABLE
            // (ETAP R36) jak w emulatorze z sześcioma Pokémonami: TM w 3. i 5. wpisie, kamień w 3. i 6.
            let work = match menu_type {
                TMHM_PARTY_MENU => matches!(c, 2 | 4),
                EVO_STONE_PARTY_MENU => matches!(c, 2 | 5),
                _ => false,
            };
            let entry = crate::home::update_sprites::expected_column(gb, "wWhichPokemon")
                .is_none_or(|want| want == u32::from(gb.wram.which_pokemon));
            if entry {
                crate::home::update_sprites::work_vblank_at_hl_in(gb, "CopyData", 0xC300..0xC360, work).await;
            }
            gb.wram.which_pokemon = index;
            gb.w8(H_PARTY_MON_INDEX, index.wrapping_add(1));
            load_mon_data_split(gb, index).await;
            let swap = gb.r8(W_MENU_ITEM_TO_SWAP);
            if swap != 0 && swap.wrapping_sub(1) == gb.wram.which_pokemon {
                poke(gb, hl.wrapping_sub(3), ch::UNFILLED_ARROW);
            }
            if menu_type == TMHM_PARTY_MENU || menu_type == EVO_STONE_PARTY_MENU {
                // .teachMoveMenu, .evolutionStoneMenu
                let able = if menu_type == TMHM_PARTY_MENU {
                    crate::engine::items::tmhm::can_learn_tm(gb)
                } else {
                    can_evolve_with_stone(gb)
                };
                let mut text = gb
                    .data
                    .text
                    .encode(if able { "ABLE" } else { "NOT ABLE" })
                    .unwrap_or_default();
                text.push(ch::TERMINATOR);
                place_string(gb, Src::Bytes(std::rc::Rc::from(text), 0), hl.wrapping_add(29)).await?;
            } else {
                print_status_condition(gb, hl.wrapping_add(14));
                // ETAP R20: `BIT_PARTY_MENU_HP_BAR` w `hUILayoutFlags` na czas `DrawHP2` (widoczny w VBlank).
                let bit = 1 << crate::engine::items::item_effects::BIT_PARTY_MENU_HP_BAR;
                gb.hram.ui_layout_flags |= bit;
                let e = draw_hp2(gb, hl.wrapping_add(21), c == 1).await;
                gb.hram.ui_layout_flags &= !bit;
                set_party_menu_hp_bar_color(gb, e);
            }
            let level = gb.r8(W_LOADED_MON_LEVEL);
            crate::engine::battle::core::print_level(gb, hl.wrapping_add(10), level);
            hl = hl.wrapping_add(40);
        }
    }
    // .printMessage
    let saved = gb.wram.status_flags5;
    gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
    if menu_type >= FIRST_PARTY_MENU_TEXT_ID {
        // .printItemUseMessage: imię Pokémona z `wUsedItemOnWhichPokemon` do `wNameBuffer`.
        let used = gb.r8(crate::ram::W_USED_ITEM_ON_WHICH_POKEMON);
        crate::home::names::get_party_mon_name(gb, used);
        // `RareCandyText`: `text_far _RareCandyText`, `sound_get_item_1`, `text_promptbutton` (ETAP R23).
        let parts: &[&str] = match ITEM_USE_MESSAGES.get(usize::from(menu_type & 0x0F)) {
            Some(&"_RareCandyText") => &["_RareCandyText", "$0B", "$06"],
            Some(label) => &[label],
            None => &[],
        };
        let src = far_text(gb, parts);
        print_text(gb, src).await?;
    } else if let Some(label) = PARTY_MENU_MESSAGES.get(usize::from(menu_type)) {
        let src = far_text(gb, &[label]);
        print_text(gb, src).await?;
    }
    gb.wram.status_flags5 = saved;
    gb.hram.auto_bg_transfer_enabled = 1;
    delay3(gb).await;
    gb_pal_normal(gb);
    Ok(())
}

/// Czy Pokémon z `wLoadedMon` ewoluuje po użyciu kamienia `wEvoStoneItemID`.
///
/// # Źródło asm
/// `engine/menus/party_menu.asm` → `RedrawPartyMenu_` (`.evolutionStoneMenu`, `.checkEvolutionsLoop`: dwie kopie
/// `FarCopyData` do `wEvoDataBuffer` — wskaźnik i 13 bajtów `EvosMovesPointerTable`).
///
/// # Uproszczenia
/// Za danymi gatunku krótszymi niż 13 bajtów (ewolucje i ruchy) w ROM-ie leży następny gatunek — port wpisuje zera.
fn can_evolve_with_stone(gb: &mut Gb) -> bool {
    /// `wEvoDataBufferEnd - wEvoDataBuffer`.
    const EVO_DATA: usize = 13;
    let index = usize::from(gb.r8(crate::ram::W_LOADED_MON_SPECIES).wrapping_sub(1));
    let pokemon = &gb.data.pokemon;
    let bank = pokemon.moves_bank; // `EvosMovesPointerTable` leży w tym samym banku co `Moves` ($0E)
    let mut data = pokemon.evolutions.get(index).cloned().unwrap_or_default();
    let evolutions = data.len();
    data.push(0);
    for &(level, id) in pokemon.learnsets.get(index).into_iter().flatten() {
        data.extend([level, id]);
    }
    data.resize(EVO_DATA.max(evolutions), 0);
    gb.w8(crate::ram::W_BUFFER, bank); // `FarCopyData`
    gb.copy_bytes_to(crate::ram::W_EVO_DATA_BUFFER, data.get(..EVO_DATA).unwrap_or(&[]));
    let stone = gb.r8(crate::ram::W_EVO_STONE_ITEM_ID);
    let mut rest = data.get(..evolutions).unwrap_or(&[]);
    loop {
        // .checkEvolutionsLoop: wpis EVOLVE_ITEM ma 4 bajty, pozostałe 3.
        rest = match *rest {
            [EVOLVE_ITEM, item, _, _, ..] if item == stone => return true,
            [EVOLVE_ITEM, _, _, _, ref tail @ ..] => tail,
            [EVOLVE_ITEM, ..] | [] => return false,
            [_, _, _, ref tail @ ..] => tail,
            _ => return false,
        };
    }
}

/// „FNT” przy zerowym HP, inaczej status (`PSN`, `BRN`, `FRZ`, `PAR`, `SLP`) z `wLoadedMonStatus` od `hl`.
///
/// # Źródło asm
/// `home/pokemon.asm` → `PrintStatusCondition` (`de = wLoadedMonStatus`, HP dwa bajty wcześniej),
/// `PrintStatusConditionNotFainted`.
fn print_status_condition(gb: &mut Gb, hl: u16) {
    let hp = gb.r16be(crate::ram::W_LOADED_MON_HP);
    if hp != 0 {
        crate::engine::battle::core::print_status_condition_not_fainted(gb, W_LOADED_MON_STATUS, hl);
        return;
    }
    let bytes = gb.data.text.encode("FNT").unwrap_or_default();
    for (i, byte) in (0..).zip(bytes) {
        poke(gb, hl.wrapping_add(i), byte);
    }
}

/// Zapisuje kolor paska HP (długość `e`) Pokémona `wWhichPartyMenuHPBar` do `wPartyMenuHPBarColors` i przechodzi do
/// następnego paska.
///
/// # Źródło asm
/// `engine/menus/party_menu.asm` → `SetPartyMenuHPBarColor`; `home/palettes.asm` → `GetHealthBarColor`.
///
/// # Uproszczenia
/// Paleta Super Game Boya (`SET_PAL_PARTY_MENU_HP_BARS`) pominięta.
fn set_party_menu_hp_bar_color(gb: &mut Gb, e: u8) {
    let which = gb.r8(W_WHICH_PARTY_MENU_HP_BAR);
    gb.w8(
        W_PARTY_MENU_HP_BAR_COLORS.wrapping_add(u16::from(which)),
        get_health_bar_color(e),
    );
    gb.w8(W_WHICH_PARTY_MENU_HP_BAR, which.wrapping_add(1));
}

/// `LoadMonData` Pokémona `which` z drużyny z możliwym VBlank w `GetMonHeader` albo w kopii struktury do `wLoadedMon`
/// (w testach z wyroczni `# pc` `CopyData`, w grze bez).
///
/// # Źródło asm
/// `engine/pokemon/load_mon_data.asm` → `LoadMonData_` (`GetMonSpecies`, `GetMonHeader`, `.copyMonData`).
async fn load_mon_data_split(gb: &mut Gb, which: u8) {
    use crate::ram::{W_CUR_PARTY_SPECIES, W_CUR_SPECIES, W_LOADED_MON, W_PARTY_MONS};
    let species = gb.r8(W_PARTY_SPECIES.wrapping_add(u16::from(which)));
    gb.w8(W_CUR_PARTY_SPECIES, species);
    gb.w8(W_CUR_SPECIES, species);
    // ETAP R20: VBlank bywa w `GetMonHeader` (HL = `wPartySpecies` + numer; wyrocznia `# pc`; w grze bez).
    crate::home::update_sprites::work_vblank_at_hl(
        gb,
        "GetMonHeader",
        W_PARTY_SPECIES.wrapping_add(u16::from(which)),
        false,
    )
    .await;
    crate::home::pokemon::get_mon_header(gb);
    let src = W_PARTY_MONS.wrapping_add(u16::from(which) * 44);
    let bytes: Vec<u8> = (0..44).map(|i| gb.r8(src.wrapping_add(i))).collect();
    crate::home::update_sprites::copy_data_split_from(gb, Some(src), W_LOADED_MON, &bytes).await;
}
