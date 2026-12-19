//! `engine/movie/trade2.asm`: opis Pokémona na ekranie wymiany (ETAP R43).

use std::rc::Rc;

use crate::exec::GameResult;
use crate::home::pokemon::index_to_pokedex;
use crate::home::print_num::print_number;
use crate::home::text::{Src, coord, place_string};
use crate::mem::Gb;
use crate::ram::{
    W_NAME_BUFFER, W_STRING_BUFFER, W_TRADED_ENEMY_MON_OT, W_TRADED_ENEMY_MON_OTID,
    W_TRADED_ENEMY_MON_SPECIES, W_TRADED_PLAYER_MON_OT, W_TRADED_PLAYER_MON_OTID,
    W_TRADED_PLAYER_MON_SPECIES,
};

/// `LEADING_ZEROES` (`PrintNumber`).
const LEADING_ZEROES: u8 = 1 << 7;

/// `Trade_MonInfoText`: „──№.”, pusty wiersz, „OT/”, „ID№.” (`next` = dwa wiersze niżej).
const TRADE_MON_INFO_TEXT: &str = "──№<DOT><NEXT><NEXT>OT/<NEXT><ID>№<DOT>@";

/// Opis Pokémona gracza w górnej ramce: numer Pokédexu, nazwa (`wStringBuffer`), OT i ID.
///
/// # Źródło asm
/// `engine/movie/trade2.asm` → `Trade_PrintPlayerMonInfoText`.
///
/// # Errors
/// Soft reset nie występuje (napisy bez czekania); błąd z [`place_string`].
pub async fn trade_print_player_mon_info_text(gb: &mut Gb) -> GameResult {
    print_mon_info(
        gb,
        0,
        W_TRADED_PLAYER_MON_SPECIES,
        W_STRING_BUFFER,
        W_TRADED_PLAYER_MON_OT,
        W_TRADED_PLAYER_MON_OTID,
    )
    .await
}

/// Opis Pokémona przeciwnika w dolnej ramce: numer, nazwa (`wNameBuffer`), OT i ID.
///
/// # Źródło asm
/// `engine/movie/trade2.asm` → `Trade_PrintEnemyMonInfoText`.
///
/// # Errors
/// Jak [`trade_print_player_mon_info_text`].
pub async fn trade_print_enemy_mon_info_text(gb: &mut Gb) -> GameResult {
    print_mon_info(
        gb,
        10,
        W_TRADED_ENEMY_MON_SPECIES,
        W_NAME_BUFFER,
        W_TRADED_ENEMY_MON_OT,
        W_TRADED_ENEMY_MON_OTID,
    )
    .await
}

/// Wspólna część obu opisów od wiersza `row`.
async fn print_mon_info(gb: &mut Gb, row: u8, species: u16, name: u16, ot: u16, ot_id: u16) -> GameResult {
    let text = gb.data.text.encode(TRADE_MON_INFO_TEXT).unwrap_or_default();
    place_string(gb, Src::Bytes(Rc::from(text), 0), coord(5, row)).await?;
    let dex = index_to_pokedex(gb, gb.r8(species));
    gb.wram.pokedex_num = dex;
    print_number(gb, coord(9, row), u32::from(dex), 3, LEADING_ZEROES);
    place_string(gb, Src::Ram(name), coord(5, row + 2)).await?;
    place_string(gb, Src::Ram(ot), coord(8, row + 4)).await?;
    let id = u32::from(u16::from_be_bytes([gb.r8(ot_id), gb.r8(ot_id.wrapping_add(1))]));
    print_number(gb, coord(8, row + 6), id, 5, LEADING_ZEROES);
    Ok(())
}
