//! `ItemUsePokeFlute` (`engine/items/item_effects.asm`): Poké Flute w walce i na mapie (ETAP R39).

use super::print_far;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::mem::Gb;
use crate::ram::{
    W_BATTLE_MON_STATUS, W_CHANNEL_SOUND_IDS, W_ENEMY_MON_STATUS, W_IS_IN_BATTLE, W_LOW_HEALTH_ALARM,
};

/// `wWereAnyMonsAsleep` ($CD3D).
const W_WERE_ANY_MONS_ASLEEP: u16 = 0xCD3D;
/// `wPartyMon1Status` ($D16F).
const W_PARTY_MON1_STATUS: u16 = 0xD16F;
/// `wEnemyMon1Status` ($D8A8).
const W_ENEMY_MON1_STATUS: u16 = 0xD8A8;
/// `SLP_MASK`.
const SLP_MASK: u8 = 0x07;
/// `ROUTE_12`.
const ROUTE_12: u8 = 0x17;
/// `ROUTE_16`.
const ROUTE_16: u8 = 0x1B;
/// `EVENT_FIGHT_ROUTE12_SNORLAX` (dalej `EVENT_BEAT_ROUTE12_SNORLAX`).
const EVENT_FIGHT_ROUTE12_SNORLAX: u16 = 0x48E;
/// `EVENT_FIGHT_ROUTE16_SNORLAX` (dalej `EVENT_BEAT_ROUTE16_SNORLAX`).
const EVENT_FIGHT_ROUTE16_SNORLAX: u16 = 0x4C8;
/// `Route12SnorlaxFluteCoords` (x, y).
const ROUTE12_SNORLAX_FLUTE_COORDS: [(u8, u8); 4] = [(9, 62), (10, 61), (10, 63), (11, 62)];
/// `Route16SnorlaxFluteCoords` (x, y).
const ROUTE16_SNORLAX_FLUTE_COORDS: [(u8, u8); 2] = [(27, 10), (25, 10)];
/// Klatki melodii `SFX_POKEFLUTE` poza walką (kanał 3, banki `Audio1`/`Audio3`): 48 jednostek nut × prędkość 12
/// przy tempie $100 — suma nut, bez pomiaru w emulatorze.
const POKEFLUTE_MUSIC_FRAMES: u64 = 576;

/// Poké Flute: w walce budzi śpiące Pokémony obu stron (w walce z trenerem — także drużynę przeciwnika) z melodią,
/// na mapie budzi Snorlaxa obok gracza na Route 12 albo 16, inaczej „Now, that's a catchy tune!”.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUsePokeFlute` (`.notRoute12`, `.noSnorlaxToWakeUp`, `.inBattle`,
/// `.skipWakingUpEnemyParty`, `.musicWaitLoop`, `.skipMusic`), `WakeUpEntireParty`, `Route12SnorlaxFluteCoords`,
/// `Route16SnorlaxFluteCoords`, `PlayedFluteNoEffectText`, `FluteWokeUpText`, `PlayedFluteHadEffectText`
/// (`text_asm`); `audio/poke_flute.asm` → `Music_PokeFluteInBattle`; `home/map_objects.asm` →
/// `ArePlayerCoordsInArray`.
///
/// # Zgodność ze sprzętem
/// Jak w asm: `WakeUpEntireParty` przechodzi zawsze 6 miejsc drużyny (także puste) i przedmiot nie znika.
///
/// # Uproszczenia
/// Melodia na mapie tylko jako czas (muzyka nie jest przeniesiona); walka ze Snorlaxem — skrypty Route 12 i 16
/// (etapy map).
///
/// # Errors
/// Soft reset w tekstach.
pub(super) async fn item_use_poke_flute(gb: &mut Gb) -> GameResult {
    if gb.r8(W_IS_IN_BATTLE) != 0 {
        return in_battle(gb).await;
    }
    super::item_use_reload_overworld_data(gb).await;
    let (x, y) = (gb.wram.x_coord, gb.wram.y_coord);
    let snorlax = match gb.wram.cur_map {
        ROUTE_12 => Some((EVENT_FIGHT_ROUTE12_SNORLAX, &ROUTE12_SNORLAX_FLUTE_COORDS[..])),
        ROUTE_16 => Some((EVENT_FIGHT_ROUTE16_SNORLAX, &ROUTE16_SNORLAX_FLUTE_COORDS[..])),
        _ => None,
    };
    if let Some((fight, coords)) = snorlax
        && !gb.wram.event(fight + 1)
        && coords.contains(&(x, y))
    {
        played_flute_had_effect(gb).await?;
        gb.wram.set_event(fight, true);
        return Ok(());
    }
    print_far(gb, "_PlayedFluteNoEffectText").await
}

/// `.inBattle`: budzenie drużyn i Pokémonów w walce, tekst, melodia `Music_PokeFluteInBattle` (bez alarmu niskiego
/// HP) i „All sleeping #MON woke up.”.
async fn in_battle(gb: &mut Gb) -> GameResult {
    gb.w8(W_WERE_ANY_MONS_ASLEEP, 0);
    wake_up_entire_party(gb, W_PARTY_MON1_STATUS);
    if gb.r8(W_IS_IN_BATTLE) != 1 {
        wake_up_entire_party(gb, W_ENEMY_MON1_STATUS);
    }
    for at in [W_BATTLE_MON_STATUS, W_ENEMY_MON_STATUS] {
        gb.w8(at, gb.r8(at) & !SLP_MASK);
    }
    crate::home::copy2::load_screen_tiles_from_buffer2_split(gb, true).await;
    if gb.r8(W_WERE_ANY_MONS_ASLEEP) == 0 {
        return print_far(gb, "_PlayedFluteNoEffectText").await;
    }
    played_flute_had_effect(gb).await?;
    if gb.r8(W_LOW_HEALTH_ALARM) & 0x80 == 0 {
        crate::home::audio::wait_for_sound_to_finish(gb).await;
        // Music_PokeFluteInBattle: SFX_CAUGHT_MON, potem kanały 5–7 na `SFX_Pokeflute_Ch5`…`_Ch7`.
        crate::home::audio::play_sound_wait_for_current(gb, crate::home::audio::Sfx::CaughtMon).await;
        let [c5, c6, c7] = gb.data.battle.sfx.pokeflute;
        for (c, ptr) in [(4, c5), (5, c6), (6, c7)] {
            crate::audio::engine_2::overwrite_channel_pointer(gb, c, ptr);
        }
        while gb.r8(W_CHANNEL_SOUND_IDS + 6) != 0 {
            crate::home::vblank::vblank_interrupt(gb).await;
        }
    }
    print_far(gb, "_FluteWokeUpText").await
}

/// `WakeUpEntireParty`: zdejmuje sen z 6 kolejnych statusów od `first` (co `PARTYMON_STRUCT_LENGTH`),
/// `wWereAnyMonsAsleep` = 1, gdy ktoś spał.
fn wake_up_entire_party(gb: &mut Gb, first: u16) {
    for i in 0..6 {
        let at = first.wrapping_add(i * 44);
        let status = gb.r8(at);
        if status & SLP_MASK != 0 {
            gb.w8(W_WERE_ANY_MONS_ASLEEP, 1);
        }
        gb.w8(at, status & !SLP_MASK);
    }
}

/// `PlayedFluteHadEffectText`: „<PLAYER> played the # FLUTE.” z czekaniem na przycisk; poza walką `text_asm`
/// zatrzymuje muzykę, gra `SFX_POKEFLUTE` do końca i wraca do muzyki mapy.
async fn played_flute_had_effect(gb: &mut Gb) -> GameResult {
    let text = far_text(gb, &["_PlayedFluteHadEffectText", "$06"]);
    crate::home::text::print_text(gb, text).await?;
    if gb.r8(W_IS_IN_BATTLE) == 0 {
        for _ in 0..POKEFLUTE_MUSIC_FRAMES {
            crate::home::vblank::delay_frame(gb).await;
        }
        // PlayDefaultMusic: `WaitForSoundToFinish` (muzyka nie gra).
        crate::home::audio::wait_for_sound_to_finish(gb).await;
    }
    Ok(())
}
