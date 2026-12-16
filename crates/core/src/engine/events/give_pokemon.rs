//! `engine/events/give_pokemon.asm` i `home/give.asm`: `GivePokemon` — Pokémon od postaci (ETAP R37).

use crate::engine::items::item_effects::ball::{MONS_PER_BOX, send_new_mon_to_box};
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::pokemon::index_to_pokedex;
use crate::home::text::print_text;
use crate::home::window::enable_auto_text_box_drawing;
use crate::hw::{PARTY_LENGTH, ch};
use crate::mem::Gb;
use crate::ram::{
    W_ADDED_TO_PARTY, W_BOX_COUNT, W_CURRENT_BOX_NUM, W_ENEMY_BATTLE_STATUS3, W_ENEMY_MON_SPECIES2,
    W_NAMED_OBJECT_INDEX, W_STRING_BUFFER,
};

/// `BOX_NUM_MASK`.
const BOX_NUM_MASK: u8 = 0x7F;
/// Znak „0” (`charmap "0", $F6`).
const DIGIT_0: u8 = 0xF6;

/// Daje graczowi Pokémona `species` na poziomie `level`: do drużyny, przy pełnej drużynie do bieżącego pudełka; `true`
/// (carry) = się udało.
///
/// # Źródło asm
/// `home/give.asm` → `GivePokemon`; `engine/events/give_pokemon.asm` → `_GivePokemon` (`.singleDigitBoxNum`, `.next`,
/// `.boxFull`, `.addToParty`).
///
/// # Uproszczenia
/// Brak.
///
/// # Errors
/// Soft reset w tekstach i ekranie przezwiska.
pub async fn give_pokemon(gb: &mut Gb, species: u8, level: u8) -> GameResult<bool> {
    gb.wram.cur_party_species = species;
    gb.wram.cur_enemy_level = level;
    gb.wram.mon_data_location = 0; // PLAYER_PARTY_DATA
    enable_auto_text_box_drawing(gb);
    gb.w8(W_ADDED_TO_PARTY, 0);
    if gb.wram.party_count < PARTY_LENGTH {
        // .addToParty
        set_pokedex_owned_flag(gb).await?;
        crate::engine::pokemon::add_mon::add_party_mon(gb).await?;
        gb.wram.do_not_wait_for_button_press_after_displaying_text = 1;
        gb.w8(W_ADDED_TO_PARTY, 1);
        return Ok(true);
    }
    if gb.r8(W_BOX_COUNT) >= MONS_PER_BOX {
        print(gb, &["_BoxIsFullText"]).await?;
        return Ok(false);
    }
    gb.w8(W_ENEMY_BATTLE_STATUS3, 0);
    gb.w8(W_ENEMY_MON_SPECIES2, species);
    crate::engine::battle::core::load_enemy_mon_data(gb).await;
    set_pokedex_owned_flag(gb).await?;
    send_new_mon_to_box(gb).await?;
    let number = box_number_string(gb.r8(W_CURRENT_BOX_NUM));
    gb.copy_bytes_to(W_STRING_BUFFER, &number);
    print(gb, &["_SentToBoxText"]).await?;
    Ok(true)
}

/// Numer pudełka (od 1) jako napis zakończony `@`.
///
/// # Źródło asm
/// `engine/events/give_pokemon.asm` → `_GivePokemon` (`.singleDigitBoxNum`, `.next`).
fn box_number_string(current: u8) -> Vec<u8> {
    let number = current & BOX_NUM_MASK;
    let digit = |n: u8| DIGIT_0.wrapping_add(n);
    if number < 9 {
        vec![digit(number + 1), ch::TERMINATOR]
    } else {
        vec![digit(1), digit(number - 9), ch::TERMINATOR]
    }
}

/// Flaga „złapany” w Pokédexie i „<PLAYER> got X!” z dźwiękiem.
///
/// # Źródło asm
/// `engine/events/give_pokemon.asm` → `SetPokedexOwnedFlag`, `GotMonText` (`sound_get_item_1`).
async fn set_pokedex_owned_flag(gb: &mut Gb) -> GameResult {
    let species = gb.wram.cur_party_species;
    if let Some(bit) = index_to_pokedex(gb, species).checked_sub(1)
        && let Some(byte) = gb.wram.pokedex_owned.get_mut(usize::from(bit / 8))
    {
        *byte |= 1 << (bit % 8);
    }
    gb.w8(W_NAMED_OBJECT_INDEX, species);
    crate::home::names::get_mon_name(gb);
    print(gb, &["_GotMonText", "$0B"]).await
}

/// `PrintText` tekstu złożonego z `parts` ([`far_text`]).
async fn print(gb: &mut Gb, parts: &[&str]) -> GameResult {
    let src = far_text(gb, parts);
    print_text(gb, src).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numer_pudelka_jako_napis() {
        assert_eq!(box_number_string(0x80), [0xF7, 0x50]); // BOX 1 (bit 7 = pudełka w SRAM zainicjowane)
        assert_eq!(box_number_string(8), [0xFF, 0x50]); // BOX 9
        assert_eq!(box_number_string(9), [0xF7, 0xF6, 0x50]); // BOX 10
        assert_eq!(box_number_string(11), [0xF7, 0xF8, 0x50]); // BOX 12
    }
}
