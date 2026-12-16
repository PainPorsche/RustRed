//! `scripts/RedsHouse1F.asm`: parter domu Reda — leczenie u mamy po otrzymaniu startera (ETAP R26).

use crate::engine::events::heal_party::heal_party_split;
use crate::exec::GameResult;
use crate::home::fade::{gb_fade_in_from_white, gb_fade_out_to_white};
use crate::home::reload_tiles::reload_map_data;
use crate::home::text::{Src, print_text};
use crate::home::vblank::vblank_interrupt;
use crate::mem::Gb;

/// Klatki od `PlaySound MUSIC_PKMN_HEALED` do końca pętli `.next` (muzyka przestaje grać na kanale 1) — pomiar
/// z trace'u `mama_leczenie` (ETAP R26).
pub const MUSIC_PKMN_HEALED_FRAMES: u64 = 136;

/// Mama leczy drużynę: „You should take a quick rest.”, ściemnienie do bieli, `HealParty`, melodia leczenia,
/// rozjaśnienie, „looking great!”.
///
/// # Źródło asm
/// `scripts/RedsHouse1F.asm` → `RedsHouse1FMomText` (`.heal` przy `BIT_GOT_STARTER`), `RedsHouse1FMomHealScript`
/// (`PrintText`, `GBFadeOutToWhite`, `ReloadMapData`, `predef HealParty`, `MUSIC_PKMN_HEALED`, pętla `.next` na
/// `wChannelSoundIDs`, muzyka mapy, `GBFadeInFromWhite`, `PrintText`).
///
/// # Zgodność ze sprzętem
/// Pętla `.next` nie ma `DelayFrame` — melodię kończy silnik dźwięku w VBlank, więc czas liczy się przerwaniami.
///
/// # Uproszczenia
/// Muzyka nie gra: czas melodii z pomiaru [`MUSIC_PKMN_HEALED_FRAMES`]; w testach z wyroczni `# pc`
/// (`RedsHouse1FMomHealScript.next`).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn reds_house_1f_mom_heal_script(gb: &mut Gb) -> GameResult {
    print_far(gb, "_RedsHouse1FMomYouShouldRestText").await?;
    gb_fade_out_to_white(gb).await;
    reload_map_data(gb);
    heal_party_split(gb).await;
    if gb.vblank_labels.is_some() {
        while crate::home::update_sprites::oracle(gb)
            .is_some_and(|(label, ..)| label.starts_with("RedsHouse1FMomHealScript"))
        {
            vblank_interrupt(gb).await;
        }
    } else {
        for _ in 0..MUSIC_PKMN_HEALED_FRAMES {
            vblank_interrupt(gb).await;
        }
    }
    gb_fade_in_from_white(gb).await;
    print_far(gb, "_RedsHouse1FMomLookingGreatText").await
}

/// `PrintText` tekstu `text_far label` + `text_end`.
async fn print_far(gb: &mut Gb, label: &str) -> GameResult {
    if let Some(text) = gb.data.text.index(label) {
        let [lo, hi] = text.to_le_bytes();
        let src = Src::Bytes(std::rc::Rc::from(vec![0x17, lo, hi, 0x00, 0x50]), 0);
        Box::pin(print_text(gb, src)).await?;
    }
    Ok(())
}
