//! `home/pokemon.asm`: `LoadFrontSpriteByMonIndex`, `PlayCry` (ETAP R7a).

use crate::engine::battle::core::copy_uncompressed_pic_to_hl;
use crate::home::pics::load_mon_front_sprite;
use crate::home::vblank::vblank_interrupt;
use crate::mem::{Gb, V_CHARS2};

/// Klatki (przerwania `VBlank`) czekania `WaitForSoundToFinish` po krzyku gatunku, z golden trace'ów ekranu tytułowego (D49).
const CRY_FRAMES: &[(&str, u8)] = &[
    ("CHARMANDER", 45),
    ("PIKACHU", 48),
    ("PIDGEOTTO", 46),
    ("SCYTHER", 39),
    ("ABRA", 67),
    ("NIDORAN_M", 32),
    ("RHYDON", 62),
    ("ONIX", 72),
    ("WEEDLE", 47),
    ("CLEFAIRY", 21),
    ("DITTO", 33),
    ("GASTLY", 67),
    ("MAGIKARP", 55),
    ("BULBASAUR", 48),
    ("SQUIRTLE", 53),
    ("PONYTA", 44),
    // ETAP R7b: `sound_cry_nidorina` w przemowie Oaka (golden trace `przemowa`).
    ("NIDORINA", 38),
];

/// Jak [`load_front_sprite_by_mon_index`], ale obrazek odbity w poziomie (`wSpriteFlipped = 1`).
///
/// # Źródło asm
/// `home/pokemon.asm` → `LoadFlippedFrontSpriteByMonIndex` (`wSpriteFlipped = 1`, dalej `LoadFrontSpriteByMonIndex`).
///
/// # Uproszczenia
/// Jak w [`load_front_sprite_by_mon_index`].
pub async fn load_flipped_front_sprite_by_mon_index(gb: &mut Gb, hl: u16) {
    gb.wram.sprite_flipped = 1;
    load_front_sprite_by_mon_index(gb, hl).await;
}

/// Ładuje obrazek z przodu gatunku `wCurPartySpecies` do `vFrontPic` i wpisuje jego kafelki 7×7 od `hl`.
///
/// # Źródło asm
/// `home/pokemon.asm` → `LoadFrontSpriteByMonIndex` (`IndexToPokedex`, `LoadMonFrontSprite` do `vFrontPic`,
/// `hStartTileID = 0`, `CopyUncompressedPicToHL`, `wSpriteFlipped = 0`).
///
/// # Uproszczenia
/// „Rhydon trap” dla niepoprawnego numeru Pokédexu i `wPokedexNum` nie są modelowane (port pokazuje tylko gatunki
/// z `TitleMons` i NIDORINO z przemowy Oaka); numer banku ROM pominięty.
pub async fn load_front_sprite_by_mon_index(gb: &mut Gb, hl: u16) {
    load_mon_front_sprite(gb, V_CHARS2).await; // vFrontPic = vChars2
    gb.hram.start_tile_id = 0;
    copy_uncompressed_pic_to_hl(gb, hl, 0);
    gb.wram.sprite_flipped = 0;
}

/// Krzyk gatunku `species` i czekanie na koniec dźwięku.
///
/// # Źródło asm
/// `home/pokemon.asm` → `PlayCry` (`GetCryData`, `PlaySound`, `jp WaitForSoundToFinish`; `home/delay.asm` →
/// `WaitForSoundToFinish`: pętla bez `DelayFrame`, dopóki grają kanały 5, 6 i 8).
///
/// # Zgodność ze sprzętem
/// Czekanie trwa tyle klatek, ile krzyk na sprzęcie (przerwania `VBlank` w pętli `.waitLoop`).
///
/// # Uproszczenia
/// Dźwięku nie ma; długość krzyku pochodzi z tabeli zmierzonej w emulatorze (D49), dla gatunku spoza niej — z tabeli
/// pomiaru krzyków przeciwnika w walce (D66).
pub async fn play_cry(gb: &mut Gb, species: u8) {
    if gb.r8(crate::ram::W_IS_IN_BATTLE) != 0 {
        play_cry_audio2(gb, species).await;
        return;
    }
    let name = if species == gb.data.oak_speech.nidorina {
        "NIDORINA".to_owned() // `sound_cry_nidorina` w przemowie Oaka
    } else {
        gb.data
            .intro
            .mon_pic(species)
            .map_or_else(String::new, |p| p.name.clone())
    };
    // ETAP R16: gatunek spoza tabeli ekranu tytułowego (np. krzyki w ewolucji) — tabela pomiaru 151 gatunków (D66).
    let table = if CRY_FRAMES.iter().any(|(n, _)| *n == name) {
        CRY_FRAMES
    } else {
        crate::home::pomiary::ENEMY_CRY_FRAMES
    };
    play_cry_from(gb, &name, table).await;
}

/// Krzyk gatunku `species` w walce: długość z tabeli pomiaru (D66) — `send_out` = krzyk Pokémona gracza po „Go!”
/// (`SendOutMon`), inaczej krzyk przeciwnika (`PrintBeginningBattleText`).
///
/// # Źródło asm
/// `home/pokemon.asm` → `PlayCry`.
///
/// # Uproszczenia
/// Jak [`play_cry`].
pub async fn play_cry_in_battle(gb: &mut Gb, species: u8, send_out: bool) {
    if gb.r8(crate::ram::W_IS_IN_BATTLE) != 0 {
        play_cry_audio2(gb, species).await;
        return;
    }
    let name = gb
        .data
        .intro
        .mon_pic(species)
        .map_or_else(String::new, |p| p.name.clone());
    let table = if send_out {
        crate::home::pomiary::SEND_OUT_CRY_FRAMES
    } else {
        crate::home::pomiary::ENEMY_CRY_FRAMES
    };
    play_cry_from(gb, &name, table).await;
}

/// `PlayCry` w walce przez silnik czasu `Audio2` (ETAP R17): `GetCryData`, `PlaySound`, `WaitForSoundToFinish`.
///
/// # Źródło asm
/// `home/pokemon.asm` → `PlayCry`, `GetCryData`.
///
/// # Zgodność ze sprzętem
/// Krzyk zmienia części ułamkowe liczników nut kanałów 5 i 6 — od nich zależy długość kolejnych dźwięków (np. ruchów).
async fn play_cry_audio2(gb: &mut Gb, species: u8) {
    let id = crate::audio::engine_2::get_cry_data(gb, species);
    crate::home::audio::play_sound_id(gb, id);
    crate::home::audio::wait_for_sound_to_finish(gb).await;
}

/// Czekanie na koniec krzyku `name` według tabeli `table` (0 dla gatunku spoza tabeli).
async fn play_cry_from(gb: &mut Gb, name: &str, table: &[(&str, u8)]) {
    // `WaitForSoundToFinish` wraca od razu przy włączonym alarmie niskiego HP (bit 7 `wLowHealthAlarm`, ETAP R10).
    if gb.r8(crate::ram::W_LOW_HEALTH_ALARM) & 0x80 != 0 {
        return;
    }
    let frames = table.iter().find(|(n, _)| *n == name).map_or(0, |(_, f)| *f);
    for _ in 0..frames {
        vblank_interrupt(gb).await;
    }
}

/// Numer Pokédexu gatunku `species` (numer wewnętrzny); 0 dla nieznanego.
///
/// # Źródło asm
/// `engine/menus/pokedex.asm` → `IndexToPokedex` (`PokedexOrder`).
#[must_use]
pub fn index_to_pokedex(gb: &Gb, species: u8) -> u8 {
    gb.data
        .pokemon
        .dex_order
        .get(usize::from(species.wrapping_sub(1)))
        .copied()
        .unwrap_or(0)
}

/// Nagłówek gatunku `wCurSpecies` (statystyki bazowe) do `wMonHeader`; bajt 0 = numer wewnętrzny.
///
/// # Źródło asm
/// `home/pokemon.asm` → `GetMonHeader` (`IndexToPokedex`, `BaseStats` + (numer − 1) × `BASE_DATA_SIZE`, kopia,
/// `wMonHIndex = wCurSpecies`).
///
/// # Uproszczenia
/// Skamieliny, duch i Mew (gatunki specjalne) — etapy walk; wskaźniki obrazków (`wMonHFrontSprite/BackSprite` —
/// adresy w ROM-ie) i flagi TM/HM zostają zerami.
pub fn get_mon_header(gb: &mut Gb) {
    let species = gb.wram.cur_species;
    let dex = index_to_pokedex(gb, species);
    let Some(base) = gb
        .data
        .pokemon
        .base_stats
        .get(usize::from(dex.wrapping_sub(1)))
        .copied()
    else {
        return;
    };
    let mut header = [0_u8; 28];
    header[0] = species;
    header[1..6].copy_from_slice(&base.stats);
    header[6..8].copy_from_slice(&base.types);
    header[8] = base.catch_rate;
    header[9] = base.base_exp;
    header[10] = base.sprite_dim;
    header[15..19].copy_from_slice(&base.moves);
    header[19] = base.growth_rate;
    gb.wram.mon_header = header;
}
