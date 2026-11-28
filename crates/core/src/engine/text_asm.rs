//! Kod asm za poleceniem `text_asm` w tekstach obsługiwanych od ETAPU R5 (półki, telewizor i mama w domu Reda).

use crate::exec::GameResult;
use crate::home::text::{Src, coord, peek, print_text};
use crate::hw::{BIT_GOT_STARTER, MANSION, SPRITE_FACING_UP, sprite1};
use crate::mem::Gb;

/// Wykonuje kod asm tekstu `index`; `false`, gdy dla tego tekstu nie ma jeszcze portu.
///
/// # Źródło asm
/// - `engine/events/hidden_events/book_or_sculpture.asm` → `BookOrSculptureText` (`PokemonBooksText`, w Celadon
///   Mansion przy kafelku $38 w (8, 6) `DiglettSculptureText`).
/// - `scripts/RedsHouse1F.asm` → `RedsHouse1FTVText` (patrząc w górę film, inaczej „zła strona”),
///   `RedsHouse1FMomText` (przed starterem `.WakeUpText`; leczenie po starterze — R8).
///
/// Oba kończą się `jp TextScriptEnd` (koniec przetwarzania tekstu).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn run(gb: &mut Gb, index: u16) -> GameResult<bool> {
    let name = gb
        .data
        .text
        .names
        .get(usize::from(index))
        .cloned()
        .unwrap_or_default();
    let label = match name.as_str() {
        "BookOrSculptureText" => {
            if gb.wram.cur_map_tileset == MANSION && peek(gb, coord(8, 6)) == 0x38 {
                "DiglettSculptureText"
            } else {
                "PokemonBooksText"
            }
        }
        // Leczenie po otrzymaniu startera (`RedsHouse1FMomHealScript`: ściemnienie, `HealParty`, muzyka) — R8.
        "RedsHouse1FMomText" if gb.wram.status_flags4 & (1 << BIT_GOT_STARTER) != 0 => return Ok(false),
        "RedsHouse1FMomText" => "_RedsHouse1FMomWakeUpText",
        "RedsHouse1FTVText" => {
            if gb.wram.spr1(sprite1::FACING_DIRECTION) == SPRITE_FACING_UP {
                "_RedsHouse1FTVStandByMeMovieText"
            } else {
                "_RedsHouse1FTVWrongSideText"
            }
        }
        _ => return Ok(false),
    };
    let Some(text) = gb.data.text.index(label) else {
        return Ok(false);
    };
    let src = if label.starts_with('_') {
        far(text)
    } else {
        Src::Text(text, 0)
    };
    Box::pin(print_text(gb, src)).await?;
    Ok(true)
}

/// `text_far` + `text_end` (lokalne etykiety `.StandByMeMovieText` itd. w skryptach map).
fn far(index: u16) -> Src {
    let [lo, hi] = index.to_le_bytes();
    Src::Bytes(std::rc::Rc::from(vec![0x17, lo, hi, 0x00, 0x50]), 0)
}
