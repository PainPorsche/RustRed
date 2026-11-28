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
/// Dźwięku nie ma; długość krzyku pochodzi z tabeli zmierzonej w emulatorze (D49), dla gatunku spoza tabeli — 0.
pub async fn play_cry(gb: &mut Gb, species: u8) {
    let name = if species == gb.data.oak_speech.nidorina {
        "NIDORINA".to_owned() // `sound_cry_nidorina` w przemowie Oaka
    } else {
        gb.data
            .intro
            .mon_pic(species)
            .map_or_else(String::new, |p| p.name.clone())
    };
    let frames = CRY_FRAMES.iter().find(|(n, _)| *n == name).map_or(0, |(_, f)| *f);
    for _ in 0..frames {
        vblank_interrupt(gb).await;
    }
}
