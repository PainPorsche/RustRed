//! `engine/events/pokedex_rating.asm`: ocena Pokédexu u Oaka (`DisplayDexRating`, ETAP R27).

use crate::exec::GameResult;
use crate::home::count_set_bits::count_set_bits;
use crate::mem::Gb;
use crate::ram::{W_POKEDEX_OWNED, W_POKEDEX_SEEN};

/// `hDexRatingNumMonsSeen` ($FFDB).
const H_DEX_RATING_NUM_MONS_SEEN: u16 = 0xFFDB;
/// `hDexRatingNumMonsOwned` ($FFDC).
const H_DEX_RATING_NUM_MONS_OWNED: u16 = 0xFFDC;
/// `wDexRatingNumMonsSeen` ($CC5B; dalej `wDexRatingNumMonsOwned` i `wDexRatingText`).
const W_DEX_RATING_NUM_MONS_SEEN: u16 = 0xCC5B;
/// `EVENT_HALL_OF_FAME_DEX_RATING`.
const EVENT_HALL_OF_FAME_DEX_RATING: u16 = 0x03;
/// `wPokedexSeenEnd` − `wPokedexSeen`.
const POKEDEX_FLAG_BYTES: u8 = 19;
/// `DexRatingsTable`: (próg złapanych gatunków — ocena, gdy złapanych mniej, tekst).
const DEX_RATINGS_TABLE: [(u8, &str); 16] = [
    (10, "_DexRatingText_Own0To9"),
    (20, "_DexRatingText_Own10To19"),
    (30, "_DexRatingText_Own20To29"),
    (40, "_DexRatingText_Own30To39"),
    (50, "_DexRatingText_Own40To49"),
    (60, "_DexRatingText_Own50To59"),
    (70, "_DexRatingText_Own60To69"),
    (80, "_DexRatingText_Own70To79"),
    (90, "_DexRatingText_Own80To89"),
    (100, "_DexRatingText_Own90To99"),
    (110, "_DexRatingText_Own100To109"),
    (120, "_DexRatingText_Own110To119"),
    (130, "_DexRatingText_Own120To129"),
    (140, "_DexRatingText_Own130To139"),
    (150, "_DexRatingText_Own140To149"),
    (152, "_DexRatingText_Own150To151"),
];

/// Ocena Pokédexu: „#DEX completion is: N #MON seen, M #MON owned”, tekst oceny wg liczby złapanych gatunków
/// i czekanie na A/B; po Hall of Fame (flaga `EVENT_HALL_OF_FAME_DEX_RATING`) tylko zapis liczników i tekstu do
/// `wDexRatingNumMonsSeen…`.
///
/// # Źródło asm
/// `engine/events/pokedex_rating.asm` → `DisplayDexRating` (`CountSetBits` × 2, `.findRating`, `.foundRating`,
/// `CheckAndResetEventA EVENT_HALL_OF_FAME_DEX_RATING`, `DexCompletionText`, `PlayPokedexRatingSfx`,
/// `WaitForTextScrollButtonPress`, `.hallOfFame`, `.copyRatingTextLoop`), `DexRatingsTable`;
/// `audio/pokedex_rating_sfx.asm` → `PlayPokedexRatingSfx`.
///
/// # Zgodność ze sprzętem
/// `PlayPokedexRatingSfx` zaczyna od `PlaySoundWaitForCurrent` (`SFX_STOP_ALL_MUSIC`) — czeka na koniec bieżącego
/// efektu, w testach z wyroczni `# pc`.
///
/// # Uproszczenia
/// Dźwięk oceny (`PlayMusic` z `PokedexRatingSfxPointers`) i muzyka nie grają. Po Hall of Fame do `wDexRatingText`
/// trafiają bajty tekstu z danych portu (`text_far` z numerem tekstu zamiast adresu ROM-u).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn display_dex_rating(gb: &mut Gb) -> GameResult {
    let seen = count_set_bits(gb, W_POKEDEX_SEEN, POKEDEX_FLAG_BYTES);
    gb.w8(H_DEX_RATING_NUM_MONS_SEEN, seen);
    let owned = count_set_bits(gb, W_POKEDEX_OWNED, POKEDEX_FLAG_BYTES);
    gb.w8(H_DEX_RATING_NUM_MONS_OWNED, owned);
    let label = rating_text(owned);
    let hall_of_fame = gb.wram.event(EVENT_HALL_OF_FAME_DEX_RATING);
    gb.wram.set_event(EVENT_HALL_OF_FAME_DEX_RATING, false);
    if hall_of_fame {
        let mut bytes = vec![seen, owned];
        let index = gb.data.text.index(label).unwrap_or(0);
        let [lo, hi] = index.to_le_bytes();
        bytes.extend([0x17, lo, hi, 0x00, 0x50]);
        gb.copy_bytes_to(W_DEX_RATING_NUM_MONS_SEEN, &bytes);
        return Ok(());
    }
    print_far(gb, "_DexCompletionText").await?;
    print_far(gb, label).await?;
    crate::home::audio::wait_for_sound_to_finish_oracle(gb).await;
    crate::home::text::wait_for_text_scroll_button_press(gb).await
}

/// Tekst oceny z `DexRatingsTable` dla `owned` złapanych gatunków.
#[must_use]
pub fn rating_text(owned: u8) -> &'static str {
    DEX_RATINGS_TABLE
        .iter()
        .find(|(limit, _)| owned < *limit)
        .map_or("_DexRatingText_Own150To151", |(_, label)| label)
}

/// `PrintText` tekstu `text_far` + `text_end`.
async fn print_far(gb: &mut Gb, label: &str) -> GameResult {
    let src = crate::engine::movie::oak_speech::oak_speech::far_text(gb, &[label]);
    crate::home::text::print_text(gb, src).await
}

#[cfg(test)]
mod tests {
    use super::rating_text;

    /// Progi `DexRatingsTable`: ocena dla mniej niż progu złapanych.
    #[test]
    fn progi_oceny() {
        assert_eq!(rating_text(0), "_DexRatingText_Own0To9");
        assert_eq!(rating_text(9), "_DexRatingText_Own0To9");
        assert_eq!(rating_text(10), "_DexRatingText_Own10To19");
        assert_eq!(rating_text(149), "_DexRatingText_Own140To149");
        assert_eq!(rating_text(151), "_DexRatingText_Own150To151");
        assert_eq!(rating_text(255), "_DexRatingText_Own150To151");
    }
}
