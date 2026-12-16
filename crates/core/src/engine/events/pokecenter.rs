//! `engine/events/pokecenter.asm`: rozmowa z siostrą w Centrum Pokémon (ETAP R37).

use crate::engine::events::heal_party::heal_party_split;
use crate::engine::events::set_blackout_map::set_last_blackout_map;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::engine::overworld::healing_machine::animate_healing_machine;
use crate::exec::GameResult;
use crate::home::copy2::{load_screen_tiles_from_buffer1_split, save_screen_tiles_to_buffer1_split};
use crate::home::delay::delay_frames;
use crate::home::palettes::delay3;
use crate::home::text::print_text;
use crate::home::update_sprites::update_sprites_split;
use crate::home::yes_no::yes_no_choice_poke_center;
use crate::hw::sprite1;
use crate::mem::Gb;
use crate::ram::W_AUDIO_FADE_OUT_CONTROL;

/// `TX_SCRIPT_POKECENTER_NURSE` (pierwszy bajt tekstu siostry, makro `script_pokecenter_nurse`).
pub const TX_SCRIPT_POKECENTER_NURSE: u8 = 0xFF;
/// `BIT_USED_POKECENTER` w `wStatusFlags4`.
const BIT_USED_POKECENTER: u8 = 2;
/// `BIT_UNKNOWN_4_1` w `wStatusFlags4`.
const BIT_UNKNOWN_4_1: u8 = 1;
/// `wSprite01StateData1ImageIndex` (siostra jest pierwszym obiektem każdego Centrum).
const NURSE_IMAGE_INDEX: u8 = 0x10 | sprite1::IMAGE_INDEX;
/// Obraz siostry odwróconej do maszyny.
const NURSE_FACING_MACHINE: u8 = 0x18;
/// Obraz siostry w ukłonie; ta sama liczba to klatki ukłonu.
const NURSE_BOW: u8 = 0x14;

/// Siostra: powitanie, HEAL / CANCEL, leczenie drużyny z maszyną i pożegnanie.
///
/// # Źródło asm
/// `engine/events/pokecenter.asm` → `DisplayPokemonCenterDialogue_` (`.skipShallWeHealYourPokemon`,
/// `.declinedHealing`, `.done`) i teksty `PokemonCenter…Text`.
///
/// # Zgodność ze sprzętem
/// „Shall we heal your #MON?” tylko za pierwszym razem (`BIT_USED_POKECENTER`); miejsce powrotu po porażce zmienia
/// dopiero zgoda na leczenie.
///
/// # Uproszczenia
/// Muzyka nie gra (powrót muzyki mapy po melodii leczenia bez dźwięku).
///
/// # Errors
/// Soft reset w menu i tekstach.
pub async fn display_pokemon_center_dialogue_(gb: &mut Gb) -> GameResult {
    save_screen_tiles_to_buffer1_split(gb).await;
    print(gb, &["_PokemonCenterWelcomeText"]).await?;
    let used = gb.wram.status_flags4 & (1 << BIT_USED_POKECENTER) != 0;
    gb.wram.status_flags4 |= 1 << BIT_UNKNOWN_4_1 | 1 << BIT_USED_POKECENTER;
    if !used {
        // `text_pause` ($0A) przed tekstem.
        print(gb, &["$0A", "_ShallWeHealYourPokemonText"]).await?;
    }
    yes_no_choice_poke_center(gb).await?;
    if gb.wram.current_menu_item == 0 {
        set_last_blackout_map(gb);
        load_screen_tiles_from_buffer1_split(gb).await;
        print(gb, &["_NeedYourPokemonText"]).await?;
        gb.wram.set_spr1(NURSE_IMAGE_INDEX, NURSE_FACING_MACHINE);
        delay3(gb).await;
        heal_party_split(gb).await;
        animate_healing_machine(gb).await;
        gb.w8(W_AUDIO_FADE_OUT_CONTROL, 0);
        print(gb, &["_PokemonFightingFitText"]).await?;
        gb.wram.set_spr1(NURSE_IMAGE_INDEX, NURSE_BOW);
        delay_frames(gb, NURSE_BOW).await;
    } else {
        load_screen_tiles_from_buffer1_split(gb).await;
    }
    print(gb, &["$0A", "_PokemonCenterFarewellText"]).await?;
    update_sprites_split(gb).await;
    Ok(())
}

/// `PrintText` tekstu złożonego z `parts` ([`far_text`]).
async fn print(gb: &mut Gb, parts: &[&str]) -> GameResult {
    let src = far_text(gb, parts);
    print_text(gb, src).await
}
