//! `engine/pokemon/status_screen.asm`: pasek HP w menu drużyny (ETAP R19), ekran statusu (ETAP R22).

use crate::engine::gfx::hp_bar::{draw_hp_bar, get_health_bar_color, get_hp_bar_length};
use crate::exec::GameResult;
use crate::home::copy2::{clear_screen, copy_video_data_double_tiles};
use crate::home::palettes::{delay3, gb_pal_normal, gb_pal_white_out, gb_pal_white_out_with_delay3};
use crate::home::print_num::{LEADING_ZEROES, print_number, print_number_oracle};
use crate::home::text::{
    Src, clear_screen_area, coord, place_string, poke, text_box_border, text_box_border_oracle,
};
use crate::hw::ch;
use crate::mem::{Gb, V_CHARS2};
use crate::ram::{
    W_HP_BAR_TYPE, W_LOADED_MON, W_LOADED_MON_HP, W_LOADED_MON_LEVEL, W_LOADED_MON_MAX_HP,
    W_LOADED_MON_STATUS, W_MON_H_INDEX, W_MOVES, W_MOVES_STRING, W_NAME_BUFFER, W_NUM_MOVES_MINUS_ONE,
    W_PARTY_MON_NICKS, W_PARTY_MON_OT, W_STATUS_SCREEN_CURRENT_PP, W_STATUS_SCREEN_HP_BAR_COLOR,
};

/// `STATUS_SCREEN_STATS_BOX`: ramka statystyk na ekranie statusu.
pub const STATUS_SCREEN_STATS_BOX: u8 = 0;
/// `LEVEL_UP_STATS_BOX`: ramka statystyk po awansie (walka, Rare Candy).
pub const LEVEL_UP_STATS_BOX: u8 = 1;
/// `BIT_NO_AUDIO_FADE_OUT` w `wStatusFlags2`.
const BIT_NO_AUDIO_FADE_OUT: u8 = 1;
/// `MAX_LEVEL`.
const MAX_LEVEL: u8 = 100;
/// `PP_MASK`.
const PP_MASK: u8 = 0x3F;
/// Przesunięcia pól `party_struct` w `wLoadedMon`.
mod mon {
    /// `MON_MOVES`.
    pub const MOVES: u16 = 8;
    /// `MON_BOX_LEVEL`.
    pub const BOX_LEVEL: u16 = 3;
    /// `MON_OTID`.
    pub const OTID: u16 = 12;
    /// `MON_EXP`.
    pub const EXP: u16 = 14;
    /// `MON_PP`.
    pub const PP: u16 = 29;
    /// `MON_ATK`.
    pub const ATK: u16 = 36;
}

/// Pasek HP `wLoadedMon` w menu drużyny (`wHPBarType` = 2) z liczbami „HP/maks.” na prawo od paska; zwraca długość
/// paska w pikselach (`e`).
///
/// # Źródło asm
/// `engine/pokemon/status_screen.asm` → `DrawHP2`, `DrawHP_` (`.nonzeroHP`, `.drawHPBarAndPrintFraction`,
/// `BIT_PARTY_MENU_HP_BAR` w `hUILayoutFlags` → `.printFraction` 9 kafelków w prawo); `engine/gfx/hp_bar.asm` →
/// `HPBarLength`.
///
/// # Zgodność ze sprzętem
/// VBlank w dzieleniu długości paska: w grze przy `vblank`, w testach z wyroczni `# pc` w `_Divide` przy
/// `wWhichPokemon` z trace'u.
///
/// # Uproszczenia
/// Zmienne robocze `Multiply`/`Divide` w HRAM nie są zapisywane; bit `BIT_PARTY_MENU_HP_BAR` ustawia wywołujący
/// (położenie liczb: `DrawHP_.printFraction`).
pub async fn draw_hp2(gb: &mut Gb, hl: u16, vblank: bool) -> u8 {
    gb.w8(W_HP_BAR_TYPE, 2);
    let hp = gb.r16be(W_LOADED_MON_HP);
    let max = gb.r16be(W_LOADED_MON_MAX_HP);
    let (e, c) = if hp == 0 {
        (0, 0)
    } else {
        // W testach VBlank tylko przy wyroczni `_Divide` i `wWhichPokemon` z trace'u (dwa wpisy w jednej klatce).
        let which = crate::home::update_sprites::expected_column(gb, "wWhichPokemon")
            .is_none_or(|want| want == u32::from(gb.wram.which_pokemon));
        if which && (vblank || gb.vblank_labels.is_some()) {
            // ETAP R23: także w mnożeniu HP × 48 (`GetHPBarLength`; menu drużyny po Rare Candy, wyrocznia `# pc`).
            crate::home::update_sprites::work_vblank_at(gb, "_Multiply", false).await;
            // ETAP R20: także na wejściu `Divide` (menu drużyny rysowane po mikstrze; wyrocznia `# pc`).
            crate::home::update_sprites::work_vblank_at(gb, "Divide", false).await;
            crate::home::update_sprites::work_vblank_at(gb, "_Divide", true).await;
        }
        (get_hp_bar_length(hp, max), 6)
    };
    draw_hp_bar(gb, hl, 6, e, c);
    print_fraction(gb, hl);
    e
}

/// Liczby „HP/maks.” `wLoadedMon` przy pasku od `hl`: na prawo od paska (9 kafelków) przy `BIT_PARTY_MENU_HP_BAR`
/// w `hUILayoutFlags`, inaczej pod paskiem (wiersz niżej, kolumna dalej).
///
/// # Źródło asm
/// `engine/pokemon/status_screen.asm` → `DrawHP_` (`.printFractionBelowBar`, `.printFraction`).
fn print_fraction(gb: &mut Gb, hl: u16) {
    let bit = 1 << crate::engine::items::item_effects::BIT_PARTY_MENU_HP_BAR;
    let offset = if gb.hram.ui_layout_flags & bit != 0 { 9 } else { 21 };
    let hp = gb.r16be(W_LOADED_MON_HP);
    let max = gb.r16be(W_LOADED_MON_MAX_HP);
    let after = print_number(gb, hl.wrapping_add(offset), u32::from(hp), 3, 0);
    let slash = gb
        .data
        .text
        .encode("/")
        .and_then(|b| b.first().copied())
        .unwrap_or(0xF3);
    poke(gb, after, slash);
    print_number(gb, after.wrapping_add(1), u32::from(max), 3, 0);
}

/// Pasek HP `wLoadedMon` na ekranie statusu (`wHPBarType` = 1, liczby pod paskiem); zwraca długość paska (`e`).
///
/// # Źródło asm
/// `engine/pokemon/status_screen.asm` → `DrawHP`, `DrawHP_`; `engine/gfx/hp_bar.asm` → `HPBarLength`.
///
/// # Uproszczenia
/// Zmienne robocze `Multiply`/`Divide` w HRAM nie są zapisywane.
pub fn draw_hp(gb: &mut Gb, hl: u16) -> u8 {
    gb.w8(W_HP_BAR_TYPE, 1);
    let hp = gb.r16be(W_LOADED_MON_HP);
    let max = gb.r16be(W_LOADED_MON_MAX_HP);
    let (e, c) = if hp == 0 {
        (0, 0)
    } else {
        (get_hp_bar_length(hp, max), 6)
    };
    draw_hp_bar(gb, hl, 6, e, c);
    print_fraction(gb, hl);
    e
}

/// Napis w znakach gry zakończony `@` (`<NEXT>` w `text` jako `\n`).
fn encoded(gb: &Gb, text: &str) -> Src {
    let mut bytes = Vec::new();
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            bytes.push(ch::NEXT);
        }
        bytes.extend(gb.data.text.encode(line).unwrap_or_default());
    }
    bytes.push(ch::TERMINATOR);
    Src::Bytes(std::rc::Rc::from(bytes), 0)
}

/// Pierwsza strona ekranu statusu Pokémona `wWhichPokemon` z drużyny albo z pudełka PC: imię, poziom, pasek HP, status, numer
/// Pokédexu, typy, OT, numer ID, statystyki, odbity obrazek i krzyk; czeka na A albo B.
///
/// # Źródło asm
/// `engine/pokemon/status_screen.asm` → `StatusScreen` (`.DontRecalculate`, `.StatusWritten`, `.GetStringPointer`,
/// `TypesIDNoOTText`, `StatusText`, `OKText`), `DrawLineBox`, `PrintStatsBox`; `engine/battle/print_type.asm` →
/// `PrintMonType`; `home/pokemon.asm` → `LoadFlippedFrontSpriteByMonIndex`, `PlayCry`.
///
/// # Zgodność ze sprzętem
/// Rysowanie po `CopyVideoDataDouble` nie czeka na klatki — VBlank w nim wypada w testach z wyroczni `# pc`
/// ([`crate::home::update_sprites::work_vblank_at`]), w grze bez.
///
/// # Uproszczenia
/// `wMonDataLocation` = drużyna (`PLAYER_PARTY_DATA`) albo pudełko PC (`BOX_DATA` — poziom z pudełka i `CalcStats`,
/// ETAP R38); żłobek i drużyna przeciwnika nie są używane. Głośność `rAUDVOL` i paleta Super Game Boya (`SET_PAL_STATUS_SCREEN`) pominięte.
///
/// # Errors
/// Soft reset w czekaniu na przycisk.
pub async fn status_screen(gb: &mut Gb) -> GameResult {
    let which = gb.wram.which_pokemon;
    crate::engine::pokemon::evos_moves::load_mon_data_split(gb).await;
    let from_box = gb.wram.mon_data_location == crate::engine::pokemon::bills_pc::BOX_DATA;
    if from_box {
        let level = gb.r8(W_LOADED_MON + mon::BOX_LEVEL);
        gb.w8(W_LOADED_MON_LEVEL, level);
        gb.wram.cur_enemy_level = level;
        crate::engine::pokemon::evos_moves::calc_stats(gb, W_LOADED_MON, true).await;
    }
    gb.wram.status_flags2 |= 1 << BIT_NO_AUDIO_FADE_OUT;
    gb_pal_white_out_with_delay3(gb).await;
    clear_screen(gb).await;
    crate::home::update_sprites::update_sprites(gb);
    crate::home::load_font::load_hp_bar_and_status_tile_patterns(gb).await;
    let hud1 = gb.data.battle.hud_tiles1.clone();
    let hud23 = gb.data.battle.hud_tiles2.clone();
    let p_tile = gb.data.battle.p_tile.clone();
    copy_video_data_double_tiles(gb, V_CHARS2 + 0x6D, &hud1).await;
    copy_video_data_double_tiles(gb, V_CHARS2 + 0x78, hud23.get(..1).unwrap_or_default()).await;
    copy_video_data_double_tiles(gb, V_CHARS2 + 0x76, hud23.get(3..5).unwrap_or_default()).await;
    copy_video_data_double_tiles(gb, V_CHARS2 + 0x72, &p_tile).await;
    let saved = gb.hram.tile_animations;
    gb.hram.tile_animations = 0;
    let hl = draw_line_box(gb, coord(19, 1), 6, 10);
    poke(gb, hl.wrapping_sub(6), 0xF2); // <DOT>
    poke(gb, hl.wrapping_sub(7), 0x74); // №
    draw_line_box(gb, coord(19, 9), 8, 6);
    let types = encoded(gb, "TYPE1/\nTYPE2/\n<ID>№/\nOT/\n");
    place_string(gb, types, coord(10, 9)).await?;
    let e = draw_hp(gb, coord(11, 3));
    gb.w8(W_STATUS_SCREEN_HP_BAR_COLOR, get_health_bar_color(e));
    if !print_status_condition(gb, coord(16, 6)) {
        let ok = encoded(gb, "OK");
        place_string(gb, ok, coord(16, 6)).await?;
    }
    let status = encoded(gb, "STATUS/");
    place_string(gb, status, coord(9, 6)).await?;
    let level = gb.r8(W_LOADED_MON_LEVEL);
    crate::engine::battle::core::print_level(gb, coord(14, 2), level);
    let species = gb.r8(W_MON_H_INDEX);
    gb.wram.cur_species = species;
    let dex = crate::home::pokemon::index_to_pokedex(gb, species);
    gb.wram.pokedex_num = dex;
    print_number(gb, coord(3, 7), u32::from(dex), 3, LEADING_ZEROES);
    crate::engine::battle::print_type::print_mon_type(gb, coord(11, 10)).await?;
    // .GetStringPointer: `NamePointers2` i `OTPointers` wg `wMonDataLocation`.
    let (nicks, ots) = if from_box {
        (crate::ram::W_BOX_MON_NICKS, crate::ram::W_BOX_MON_OT)
    } else {
        (W_PARTY_MON_NICKS, W_PARTY_MON_OT)
    };
    let nick = nicks.wrapping_add(u16::from(which) * 11);
    place_string(gb, Src::Ram(nick), coord(9, 1)).await?;
    let ot = ots.wrapping_add(u16::from(which) * 11);
    place_string(gb, Src::Ram(ot), coord(12, 16)).await?;
    let id = gb.r16be(W_LOADED_MON + mon::OTID);
    print_number(gb, coord(12, 14), u32::from(id), 5, LEADING_ZEROES);
    print_stats_box(gb, STATUS_SCREEN_STATS_BOX).await?;
    delay3(gb).await;
    gb_pal_normal(gb);
    crate::home::pokemon::load_flipped_front_sprite_by_mon_index(gb, coord(1, 0)).await;
    let species = gb.wram.cur_party_species;
    crate::home::pokemon::play_cry(gb, species).await;
    crate::home::text::wait_for_text_scroll_button_press(gb).await?;
    gb.hram.tile_animations = saved;
    Ok(())
}

/// Status od `hl` z `wLoadedMonStatus`, przy zerowym HP — „FNT”; `false`, gdy nic nie wypisano.
///
/// # Źródło asm
/// `home/pokemon.asm` → `PrintStatusCondition`, `PrintStatusConditionNotFainted`.
pub(crate) fn print_status_condition(gb: &mut Gb, hl: u16) -> bool {
    if gb.r16be(W_LOADED_MON_HP) != 0 {
        return crate::engine::battle::core::print_status_condition_not_fainted(gb, W_LOADED_MON_STATUS, hl);
    }
    let bytes = gb.data.text.encode("FNT").unwrap_or_default();
    for (i, byte) in (0..).zip(bytes) {
        poke(gb, hl.wrapping_add(i), byte);
    }
    true
}

/// Linia ramki: `b` kafelków │ w dół od `hl`, ┘, `c` kafelków ─ w lewo i półstrzałka; zwraca adres półstrzałki.
///
/// # Źródło asm
/// `engine/pokemon/status_screen.asm` → `DrawLineBox`.
pub fn draw_line_box(gb: &mut Gb, hl: u16, b: u8, c: u8) -> u16 {
    let mut hl = hl;
    for _ in 0..b {
        poke(gb, hl, 0x78);
        hl = hl.wrapping_add(20);
    }
    poke(gb, hl, 0x77);
    hl = hl.wrapping_sub(1);
    for _ in 0..c {
        poke(gb, hl, 0x76);
        hl = hl.wrapping_sub(1);
    }
    poke(gb, hl, 0x6F);
    hl
}

/// Ramka ze statystykami `wLoadedMon` (ATTACK, DEFENSE, SPEED, SPECIAL): `d` = [`STATUS_SCREEN_STATS_BOX`] —
/// w lewym dolnym rogu ekranu statusu, inaczej ([`LEVEL_UP_STATS_BOX`]) — w (9, 2) po awansie.
///
/// # Źródło asm
/// `engine/pokemon/status_screen.asm` → `PrintStatsBox` (`.LevelUpStatsBox`, `.PrintStats`, `.PrintStat`,
/// `.StatsText`).
///
/// # Errors
/// Soft reset z `PlaceString`.
pub async fn print_stats_box(gb: &mut Gb, d: u8) -> GameResult {
    let (hl, offset) = if d == STATUS_SCREEN_STATS_BOX {
        text_box_border_oracle(gb, coord(0, 8), 8, 8).await; // VBlank w ramce — STATS z PC (ETAP R38)
        (coord(1, 9), 20 + 5)
    } else {
        text_box_border(gb, coord(9, 2), 8, 9);
        (coord(11, 3), 20 + 4)
    };
    let text = encoded(gb, "ATTACK\nDEFENSE\nSPEED\nSPECIAL");
    place_string(gb, text, hl).await?;
    let mut at = hl + offset;
    for i in 0..4_u16 {
        let value = gb.r16be(W_LOADED_MON + mon::ATK + i * 2);
        print_number(gb, at, u32::from(value), 3, 0);
        at += 40;
    }
    Ok(())
}

/// Druga strona ekranu statusu: ruchy z PP, doświadczenie i punkty do następnego poziomu, nazwa gatunku; czeka na
/// A albo B, potem biały ekran.
///
/// # Źródło asm
/// `engine/pokemon/status_screen.asm` → `StatusScreen2` (`.InitPP`, `.PrintPP`, `.PPDone`, `.Level100`),
/// `CalcExpToLevelUp`, `StatusScreenExpText`, `StatusScreen_ClearName`, `StatusScreen_PrintPP`;
/// `engine/items/item_effects.asm` → `GetMaxPP`.
///
/// # Zgodność ze sprzętem
/// Rysowanie przy `hAutoBGTransferEnabled` = 0 — ekran pokazuje się dopiero po `Delay3`. Praca trwa ponad klatkę:
/// VBlank w `GetMaxPP`, `CalcExperience` albo `PrintNumber` w testach z wyroczni `# pc`, w grze bez.
///
/// # Uproszczenia
/// Głośność `rAUDVOL` pominięta.
///
/// # Errors
/// Soft reset w czekaniu na przycisk.
pub async fn status_screen2(gb: &mut Gb) -> GameResult {
    let saved = gb.hram.tile_animations;
    gb.hram.tile_animations = 0;
    gb.hram.auto_bg_transfer_enabled = 0;
    gb.fill_mem(W_MOVES, 5, 0);
    gb.copy_mem(W_LOADED_MON + mon::MOVES, W_MOVES, 4);
    crate::engine::battle::core::turn::format_moves_string(gb).await;
    clear_screen_area(gb, coord(9, 2), 5, 10);
    poke(gb, coord(19, 3), 0x78);
    text_box_border(gb, coord(0, 8), 8, 18);
    place_string(gb, Src::Ram(W_MOVES_STRING), coord(2, 9)).await?;
    let known = gb.r8(W_NUM_MOVES_MINUS_ONE).wrapping_add(1);
    let blank = 4_u8.wrapping_sub(known);
    let mut hl = status_screen_print_pp(gb, coord(11, 10), 0x72, known); // <BOLD_P>
    if blank != 0 {
        let dash = gb
            .data
            .text
            .encode("-")
            .and_then(|b| b.first().copied())
            .unwrap_or(0xE3);
        hl = status_screen_print_pp(gb, hl, dash, blank);
    }
    let _ = hl;
    let mut de = coord(14, 10);
    for i in 0..4_u16 {
        let id = gb.r8(W_LOADED_MON + mon::MOVES + i);
        if id == 0 {
            break;
        }
        let pp = gb.r8(W_LOADED_MON + mon::PP + i);
        let saved_item = gb.wram.current_menu_item;
        gb.wram.current_menu_item = u8::try_from(i).unwrap_or(0);
        crate::engine::battle::core::turn::get_max_pp(gb, id, pp, false).await;
        gb.wram.current_menu_item = saved_item;
        gb.w8(W_STATUS_SCREEN_CURRENT_PP, pp & PP_MASK);
        let after = print_number_oracle(gb, de, u32::from(pp & PP_MASK), 2, 0).await;
        poke(gb, after, 0xF3); // /
        let max = gb.r8(crate::ram::W_MAX_PP);
        print_number_oracle(gb, after.wrapping_add(1), u32::from(max), 2, 0).await;
        de = de.wrapping_add(40);
    }
    let exp_text = encoded(gb, "EXP POINTS\nLEVEL UP");
    place_string(gb, exp_text, coord(9, 3)).await?;
    let level = gb.r8(W_LOADED_MON_LEVEL);
    let next = if level == MAX_LEVEL {
        level
    } else {
        level.wrapping_add(1)
    };
    gb.w8(W_LOADED_MON_LEVEL, next);
    poke(gb, coord(14, 6), 0x70); // <to>
    crate::engine::battle::core::print_level(gb, coord(16, 6), next);
    gb.w8(W_LOADED_MON_LEVEL, level);
    let exp = (0..3).fold(0_u32, |acc, i| {
        (acc << 8) | u32::from(gb.r8(W_LOADED_MON + mon::EXP + i))
    });
    print_number_oracle(gb, coord(12, 4), exp, 7, 0).await;
    let needed = calc_exp_to_level_up(gb, level, exp).await;
    print_number_oracle(gb, coord(7, 6), needed, 7, 0).await;
    gb.fill_mem(coord(9, 0), 10, ch::SPACE);
    gb.fill_mem(coord(9, 1), 10, ch::SPACE);
    gb.wram.pokedex_num = gb.r8(W_MON_H_INDEX); // wNamedObjectIndex
    crate::home::names::get_mon_name(gb);
    place_string(gb, Src::Ram(W_NAME_BUFFER), coord(9, 1)).await?;
    gb.hram.auto_bg_transfer_enabled = 1;
    delay3(gb).await;
    crate::home::text::wait_for_text_scroll_button_press(gb).await?;
    gb.hram.tile_animations = saved;
    gb.wram.status_flags2 &= !(1 << BIT_NO_AUDIO_FADE_OUT);
    gb_pal_white_out(gb);
    clear_screen(gb).await;
    Ok(())
}

/// Doświadczenie brakujące do następnego poziomu (0 na poziomie 100); zapisuje je w `wLoadedMonExp`.
///
/// # Źródło asm
/// `engine/pokemon/status_screen.asm` → `CalcExpToLevelUp`; `engine/pokemon/experience.asm` → `CalcExperience`.
///
/// # Zgodność ze sprzętem
/// VBlank bywa w mnożeniach `CalcExperience` (w testach z wyroczni `# pc`, w grze bez).
async fn calc_exp_to_level_up(gb: &mut Gb, level: u8, exp: u32) -> u32 {
    let needed = if level == MAX_LEVEL {
        0
    } else {
        for label in ["CalcExperience", "Multiply", "_Multiply", "_Divide", "Divide"] {
            crate::home::update_sprites::work_vblank_at(gb, label, false).await;
        }
        let growth = gb.wram.mon_header.get(19).copied().unwrap_or(0);
        let next = crate::engine::pokemon::add_mon::calc_experience(gb, growth, level.wrapping_add(1));
        next.wrapping_sub(exp) & 0x00FF_FFFF
    };
    for (i, byte) in (0..).zip(needed.to_be_bytes().into_iter().skip(1)) {
        gb.w8(W_LOADED_MON + mon::EXP + i, byte);
    }
    needed
}

/// Wpisuje znak `a` w dwa sąsiednie kafelki `c` razy co dwa wiersze od `hl`; zwraca adres za ostatnim wierszem.
///
/// # Źródło asm
/// `engine/pokemon/status_screen.asm` → `StatusScreen_PrintPP`.
fn status_screen_print_pp(gb: &mut Gb, hl: u16, a: u8, c: u8) -> u16 {
    let mut hl = hl;
    for _ in 0..c {
        poke(gb, hl, a);
        poke(gb, hl.wrapping_add(1), a);
        hl = hl.wrapping_add(40);
    }
    hl
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::{DivModel, tests::test_data};
    use std::rc::Rc;

    #[test]
    fn linia_ramki_jak_draw_line_box() {
        let mut gb = Gb::after_init(Rc::default(), Rc::new(test_data()), DivModel::default());
        let end = draw_line_box(&mut gb, coord(19, 1), 6, 10);
        assert_eq!(end, coord(8, 7));
        assert_eq!(crate::home::text::peek(&gb, coord(19, 1)), 0x78);
        assert_eq!(crate::home::text::peek(&gb, coord(19, 6)), 0x78);
        assert_eq!(crate::home::text::peek(&gb, coord(19, 7)), 0x77);
        assert_eq!(crate::home::text::peek(&gb, coord(9, 7)), 0x76);
        assert_eq!(crate::home::text::peek(&gb, coord(8, 7)), 0x6F);
    }

    #[test]
    fn pp_i_myslniki_co_dwa_wiersze() {
        let mut gb = Gb::after_init(Rc::default(), Rc::new(test_data()), DivModel::default());
        let after = status_screen_print_pp(&mut gb, coord(11, 10), 0x72, 2);
        assert_eq!(after, coord(11, 14));
        assert_eq!(crate::home::text::peek(&gb, coord(12, 12)), 0x72);
        assert_ne!(crate::home::text::peek(&gb, coord(11, 11)), 0x72);
    }
}
