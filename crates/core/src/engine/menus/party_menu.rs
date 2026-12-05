//! `engine/menus/party_menu.asm`: rysowanie menu drużyny (ETAP R19).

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
/// `BATTLE_PARTY_MENU`: „Bring out which #MON?” (wybór po omdleniu).
pub const BATTLE_PARTY_MENU: u8 = 2;
/// `TMHM_PARTY_MENU`.
const TMHM_PARTY_MENU: u8 = 3;
/// `SWAP_MONS_PARTY_MENU`.
const SWAP_MONS_PARTY_MENU: u8 = 4;
/// `EVO_STONE_PARTY_MENU`.
const EVO_STONE_PARTY_MENU: u8 = 5;
/// `FIRST_PARTY_MENU_TEXT_ID`: od tej wartości `wPartyMenuTypeOrMessageID` to komunikat użycia przedmiotu.
const FIRST_PARTY_MENU_TEXT_ID: u8 = 0xF8;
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
/// `engine/menus/party_menu.asm` → `RedrawPartyMenu_` (`.loop`, `.skipUnfilledRightArrow`, `.printLevel`,
/// `.afterDrawingMonEntries`, `.printMessage`, `.done`), `SetPartyMenuHPBarColor`; `home/pokemon.asm` →
/// `PrintStatusCondition`, `PrintLevel`.
///
/// # Zgodność ze sprzętem
/// Rysowanie nie czeka na klatki; ekran pokazuje dopiero `PrintText` (`Delay3`) i `Delay3` po włączeniu
/// `hAutoBGTransferEnabled`. Po `EnableLCD` w [`draw_party_menu_`] klatka zaczyna się od nowa i rysowanie dwóch
/// wpisów jej nie mieści: VBlank w dzieleniu paska HP (w testach z wyroczni `# pc`, w grze przy drugim wpisie).
///
/// # Uproszczenia
/// Menu TM/HM (`CanLearnTM`) i kamieni ewolucyjnych oraz komunikaty użycia przedmiotu (`PartyMenuItemUseMessagePointers`)
/// — etap R20 (zapis w konsoli); paleta Super Game Boya (`InitPartyMenuBlkPacket`, `RunPaletteCommand`) pominięta.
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
            gb.wram.which_pokemon = index;
            gb.w8(H_PARTY_MON_INDEX, index.wrapping_add(1));
            load_mon_data_split(gb, index).await;
            let swap = gb.r8(W_MENU_ITEM_TO_SWAP);
            if swap != 0 && swap.wrapping_sub(1) == gb.wram.which_pokemon {
                poke(gb, hl.wrapping_sub(3), ch::UNFILLED_ARROW);
            }
            if menu_type == TMHM_PARTY_MENU || menu_type == EVO_STONE_PARTY_MENU {
                gb.port
                    .log("[R20] menu drużyny dla TM/HM i kamieni ewolucyjnych — kolejny etap");
            } else {
                print_status_condition(gb, hl.wrapping_add(14));
                let e = draw_hp2(gb, hl.wrapping_add(21), c == 1).await;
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
        gb.port
            .log("[R20] komunikat użycia przedmiotu w menu drużyny — kolejny etap");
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

/// `LoadMonData` Pokémona `which` z drużyny z możliwym VBlank w kopii struktury do `wLoadedMon` (w testach z wyroczni
/// `# pc` `CopyData`, w grze bez).
///
/// # Źródło asm
/// `engine/pokemon/load_mon_data.asm` → `LoadMonData_` (`GetMonSpecies`, `GetMonHeader`, `.copyMonData`).
async fn load_mon_data_split(gb: &mut Gb, which: u8) {
    use crate::ram::{W_CUR_PARTY_SPECIES, W_CUR_SPECIES, W_LOADED_MON, W_PARTY_MONS};
    let species = gb.r8(W_PARTY_SPECIES.wrapping_add(u16::from(which)));
    gb.w8(W_CUR_PARTY_SPECIES, species);
    gb.w8(W_CUR_SPECIES, species);
    crate::home::pokemon::get_mon_header(gb);
    let src = W_PARTY_MONS.wrapping_add(u16::from(which) * 44);
    let bytes: Vec<u8> = (0..44).map(|i| gb.r8(src.wrapping_add(i))).collect();
    crate::home::update_sprites::copy_data_split_from(gb, Some(src), W_LOADED_MON, &bytes).await;
}
