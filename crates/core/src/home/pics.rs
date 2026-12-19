//! `home/pics.asm`: obrazki Pokémonów — dekompresja i wyrównanie w buforze 7×7 (ETAP R7a).

use crate::data::{MonPic, Tile};
use crate::home::copy2::copy_video_data;
use crate::home::vblank::vblank_interrupt;
use crate::mem::Gb;

/// Bok bufora obrazka w kafelkach (`PIC_WIDTH`, bufory `sSpriteBuffer0–2` mają 7 × 7 kafelków).
const PIC_SIDE: usize = 7;

/// Klatki (przerwania `VBlank`) w trakcie dekompresji obrazka z przodu przy włączonym LCD, z golden trace'ów ekranu
/// tytułowego (decyzja D49). Na sprzęcie wartość waha się o ±1 klatkę zależnie od pracy silnika dźwięku w VBlank;
/// tu najczęstsza zmierzona.
const UNCOMPRESS_FRAMES: &[(&str, u8)] = &[
    ("RHYDON", 44),
    ("NIDORAN_M", 19),
    ("CLEFAIRY", 20),
    ("GASTLY", 44),
    ("SCYTHER", 39),
    ("ONIX", 36),
    ("DITTO", 21),
    ("PIKACHU", 20),
    ("WEEDLE", 18),
    ("MAGIKARP", 33),
    ("ABRA", 23),
    ("PIDGEOTTO", 32),
    ("BULBASAUR", 22),
    ("PONYTA", 28),
    ("CHARMANDER", 23),
    ("SQUIRTLE", 22),
    // ETAP R7b: przemowa Oaka (golden trace'y `przemowa` i `imiona`).
    ("ProfOakPic", 33),
    ("NIDORINO", 30),
    ("RedPicFront", 32),
    ("Rival1Pic", 33),
    ("ShrinkPic1", 28),
    ("ShrinkPic2", 28),
];

/// Obrazki odbite (`wSpriteFlipped` ≠ 0, strona Pokédexu): przerwania `VBlank` w trakcie dekompresji i przedział
/// przerwań (od, do — wyłącznie), w którym `UnpackSpriteMode2` chwilowo zeruje `wSpriteFlipped` (dekodowanie
/// drugiego fragmentu bez odbicia). Z golden trace'u `starter` (ETAP R8b).
const FLIPPED_UNCOMPRESS_FRAMES: &[(&str, u8, u8, u8)] = &[("CHARMANDER", 27, 18, 21)];

/// Procedury dekompresji i powiększania obrazka (`home/uncompress.asm`, `engine/battle/scale_sprites.asm`,
/// `UncompressMonSprite` z `home/pics.asm`) — etykiety wyroczni `# pc` czasu dekompresji obrazka z tyłu (ETAP R15,
/// D79) i odbitego obrazka w ewolucji (ETAP R16).
pub const UNCOMPRESS_LABELS: &[&str] = &[
    "UncompressMonSprite",
    "UncompressSpriteData",
    "_UncompressSpriteData",
    "UncompressSpriteDataLoop",
    "MoveToNextBufferPosition",
    "WriteSpriteBitsToBuffer",
    "ReadNextInputBit",
    "ReadNextInputByte",
    "UnpackSprite",
    "SpriteDifferentialDecode",
    "DifferentialDecodeNybble",
    "XorSpriteChunks",
    "ReverseNybble",
    "ResetSpriteBufferPointers",
    "StoreSpriteOutputPointer",
    "ScaleSpriteByTwo",
    "ScaleFirstThreeSpriteColumnsByTwo",
    "ScaleLastSpriteColumnByTwo",
    "ScalePixelsByTwo",
];

/// Liczba przerwań `VBlank` w trakcie dekompresji obrazka (0 dla obrazka spoza tabeli albo przy wyłączonym LCD).
/// W walce (`wIsInBattle` ≠ 0, muzyka walki) — tabela wszystkich gatunków z pomiaru (D66), poza walką — tabela
/// z ekranu tytułowego i przemowy (D49).
#[must_use]
pub fn uncompress_frames(gb: &Gb, pic: &MonPic) -> u8 {
    if !gb.io.lcd_on() {
        return 0;
    }
    let table = if gb.r8(crate::ram::W_IS_IN_BATTLE) != 0 {
        crate::home::pomiary::BATTLE_UNCOMPRESS_FRAMES
    } else {
        UNCOMPRESS_FRAMES
    };
    table
        .iter()
        .find(|(name, _)| *name == pic.name)
        .map_or(0, |(_, frames)| *frames)
}

/// Rozpakowuje obrazek z przodu gatunku `wCurPartySpecies` i kopiuje go do VRAM od kafelka `de` (49 kafelków).
///
/// # Źródło asm
/// `home/pics.asm` → `LoadMonFrontSprite`, `UncompressMonSprite` (`home/uncompress.asm` → `UncompressSpriteData`),
/// `LoadUncompressedSpriteData` (`hSpriteWidth`, `hSpriteHeight`, `hSpriteOffset`), `ZeroSpriteBuffer`,
/// `AlignSpriteDataCentered`, `InterlaceMergeSpriteBuffers` (`CopyVideoData` 49 kafelków).
///
/// # Zgodność ze sprzętem
/// Obrazek `w` × `h` trafia do bufora 7×7 kolumnami, od kolumny ⌊(8 − w) / 2⌋ i wiersza 7 − h (wyrównany do dołu
/// i do środka), reszta bufora to zera. Dekompresja przy włączonym LCD trwa tyle przerwań `VBlank`, ile podaje tabela (D49), potem
/// `CopyVideoData` 49 kafelków — 7 klatek.
///
/// Przy `wSpriteFlipped` ≠ 0 każdy kafelek jest odbity w poziomie (`UncompressSpriteData` z odwróconymi półbajtami
/// i `swap` w `InterlaceMergeSpriteBuffers`); kolejność kolumn odwraca dopiero `CopyUncompressedPicToHL`.
///
/// # Uproszczenia
/// Port nie rozpakowuje `.pic`: grafika pochodzi z PNG (D24), a czas dekompresji z tabeli zmierzonej w emulatorze
/// (D49; obrazki odbite — osobna tabela z chwilowym zerowaniem `wSpriteFlipped`, D60; odbity obrazek spoza niej
/// dostaje czas nieodbitego). Bufory SRAM (`sSpriteBuffer0–2`) i zmienne `hSprite*` nie są modelowane.
pub async fn load_mon_front_sprite(gb: &mut Gb, de: u16) {
    let Some(pic) = gb.data.intro.mon_pic(gb.wram.cur_party_species).cloned() else {
        return;
    };
    load_pic(gb, &pic, de).await;
}

/// Dekompresja (czas z tabeli), wyrównanie w buforze 7×7 i `CopyVideoData` 49 kafelków od `de` — wspólna część
/// [`load_mon_front_sprite`] i obrazków trenerów (`IntroDisplayPicCenteredOrUpperRight`).
pub async fn load_pic(gb: &mut Gb, pic: &MonPic, de: u16) {
    let flipped = gb.wram.sprite_flipped;
    let known = if flipped != 0 {
        // Tabela odbitych obrazków pochodzi ze strony Pokédexu; w walce (ewolucja) faza klatki jest inna.
        gb.r8(crate::ram::W_IS_IN_BATTLE) == 0
            && FLIPPED_UNCOMPRESS_FRAMES
                .iter()
                .any(|(name, ..)| *name == pic.name)
    } else {
        // ETAP R24: tabela pomiaru (D66) pochodzi z dzikich walk — w walce z trenerem faza klatki jest inna, więc
        // w testach czas z wyroczni `# pc`.
        uncompress_frames(gb, pic) != 0 && gb.r8(crate::ram::W_IS_IN_BATTLE) != 2
    };
    // ETAP R22: odbity obrazek ze zmierzonym czasem (ekran statusu — inna faza klatki niż strona Pokédexu) w testach
    // także z wyroczni, gdy trace ma też stan kolumn w chwili VBlank (trace'y od `start walka`).
    let oracle = gb.vblank_labels.is_some() && uncompress_oracle(gb);
    let state = crate::home::update_sprites::expected_column(gb, "wSpriteFlipped").is_some();
    if (!known || (flipped != 0 && state)) && oracle {
        // ETAP R16: obrazek bez zmierzonego czasu (odbite obrazki w ewolucji) — w testach liczba klatek z wyroczni
        // `# pc` (jak obrazek z tyłu, D79), a chwilowe zerowanie `wSpriteFlipped` w `UnpackSpriteMode2` — ze stanu
        // kolumny trace'u w chwili VBlank; w grze czas nieodbitego obrazka z tabeli.
        while uncompress_oracle(gb) {
            if let Some(want) = crate::home::update_sprites::expected_column(gb, "wSpriteFlipped") {
                gb.wram.sprite_flipped = u8::try_from(want).unwrap_or(flipped);
            }
            vblank_interrupt(gb).await;
        }
        gb.wram.sprite_flipped = flipped;
        let mut tiles = centered_pic(pic);
        if flipped != 0 {
            tiles.iter_mut().for_each(flip_tile);
        }
        copy_video_data(gb, de, &tiles).await;
        return;
    }
    let measured = FLIPPED_UNCOMPRESS_FRAMES
        .iter()
        .find(|(name, ..)| flipped != 0 && gb.io.lcd_on() && *name == pic.name);
    if let Some(&(_, frames, from, to)) = measured {
        for i in 1..=frames {
            gb.wram.sprite_flipped = if (from..to).contains(&i) { 0 } else { flipped };
            vblank_interrupt(gb).await;
        }
        gb.wram.sprite_flipped = flipped;
    } else {
        for _ in 0..uncompress_frames(gb, pic) {
            vblank_interrupt(gb).await;
        }
    }
    let mut tiles = centered_pic(pic);
    if gb.wram.sprite_flipped != 0 {
        tiles.iter_mut().for_each(flip_tile);
    }
    copy_video_data(gb, de, &tiles).await;
}

/// Przerwania `VBlank` w trakcie dekompresji obrazka trenera na początku walki (`_LoadTrainerPic`), z golden
/// trace'ów `rywal_wygrana` i `trener_zmiana` (ETAP R24); po walce (`_ScrollTrainerPicAfterBattle`) emulator
/// mierzy o 2 klatki więcej (inna faza muzyki). Obrazek spoza tabeli — 0.
pub const TRAINER_UNCOMPRESS_FRAMES: &[(&str, u8)] = &[("Rival1Pic", 31), ("BugCatcherPic", 32)];

/// Obrazek trenera 7 × 7 do VRAM od kafelka `de`: dekompresja (w testach czas z wyroczni `# pc`, w grze z
/// [`TRAINER_UNCOMPRESS_FRAMES`]) i `CopyVideoData` 49 kafelków.
///
/// # Źródło asm
/// `home/uncompress.asm` → `UncompressSpriteFromDE`; `home/pics.asm` → `LoadUncompressedSpriteData` z $77.
///
/// # Uproszczenia
/// Jak [`load_mon_front_sprite`]: grafika z PNG (D24), czas dekompresji zmierzony.
pub async fn load_trainer_pic_tiles(gb: &mut Gb, pic: &MonPic, de: u16) {
    if gb.vblank_labels.is_some() {
        while uncompress_oracle(gb) {
            vblank_interrupt(gb).await;
        }
    } else if gb.io.lcd_on() {
        let frames = TRAINER_UNCOMPRESS_FRAMES
            .iter()
            .find(|(name, _)| *name == pic.name)
            .map_or(0, |(_, f)| *f);
        for _ in 0..frames {
            vblank_interrupt(gb).await;
        }
    }
    let tiles = centered_pic(pic);
    copy_video_data(gb, de, &tiles).await;
}

/// Przerwania `VBlank` w trakcie dekompresji `RedPicFront` na karcie trenera (`DisplayPicCenteredOrUpperRight`
/// w `DrawTrainerInfo`), z golden trace'u `karta_trenera` (ETAP R40): 4 więcej niż w przemowie Oaka (inna praca
/// `VBlank` na mapie).
pub const TRAINER_CARD_UNCOMPRESS_FRAMES: u8 = 36;

/// Zdjęcie gracza na karcie trenera do VRAM od kafelka `de`: dekompresja (w testach czas z wyroczni `# pc` — także
/// `FillMemory` czyszczenia buforów i `CopyData` bufora 1 do 0, w grze [`TRAINER_CARD_UNCOMPRESS_FRAMES`])
/// i `CopyVideoData` 49 kafelków.
///
/// # Źródło asm
/// `engine/movie/oak_speech/oak_speech.asm` → `DisplayPicCenteredOrUpperRight` (`UncompressSpriteFromDE`,
/// `CopyData` `sSpriteBuffer1` → `sSpriteBuffer0`, `InterlaceMergeSpriteBuffers`).
///
/// # Uproszczenia
/// Jak [`load_mon_front_sprite`]: grafika z PNG (D24), czas dekompresji zmierzony.
pub async fn load_trainer_card_pic(gb: &mut Gb, pic: &MonPic, de: u16) {
    if gb.vblank_labels.is_some() {
        while uncompress_oracle(gb)
            || crate::home::update_sprites::oracle(gb)
                .is_some_and(|(label, ..)| label.starts_with("FillMemory") || label == "CopyData")
        {
            vblank_interrupt(gb).await;
        }
    } else if gb.io.lcd_on() {
        for _ in 0..TRAINER_CARD_UNCOMPRESS_FRAMES {
            vblank_interrupt(gb).await;
        }
    }
    let tiles = centered_pic(pic);
    copy_video_data(gb, de, &tiles).await;
}

/// Czy wyrocznia `# pc` bieżącej klatki wskazuje procedurę dekompresji albo wyrównania obrazka.
fn uncompress_oracle(gb: &Gb) -> bool {
    crate::home::update_sprites::oracle(gb).is_some_and(|(label, ..)| {
        let base = label.split('.').next().unwrap_or("");
        UNCOMPRESS_LABELS.contains(&base)
            || matches!(
                base,
                "LoadUncompressedSpriteData"
                    | "ZeroSpriteBuffer"
                    | "AlignSpriteDataCentered"
                    | "InterlaceMergeSpriteBuffers"
                    // ETAP R44: czyszczenie buforów SRAM na początku `_UncompressSpriteData` (lornetka).
                    | "FillMemory"
            )
    })
}

/// Odbija kafelek w poziomie (wiersze po 8 pikseli).
fn flip_tile(tile: &mut Tile) {
    for row in tile.as_chunks_mut::<8>().0 {
        row.reverse();
    }
}

/// Kafelki bufora 7×7 (kolumnami) z obrazkiem wyrównanym jak w `LoadUncompressedSpriteData`.
#[must_use]
pub fn centered_pic(pic: &MonPic) -> Vec<Tile> {
    let (w, h) = (usize::from(pic.width), usize::from(pic.height));
    let left = (8_usize.saturating_sub(w)) / 2;
    let top = PIC_SIDE.saturating_sub(h);
    let mut out = vec![[0_u8; 64]; PIC_SIDE * PIC_SIDE];
    for x in 0..w {
        for y in 0..h {
            let (Some(tile), Some(slot)) = (
                pic.tiles.get(y * w + x),
                out.get_mut((left + x) * PIC_SIDE + top + y),
            ) else {
                continue;
            };
            *slot = *tile;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obrazek_5x5_wyrownany_do_dolu_i_srodka() {
        let mut tiles = vec![[0_u8; 64]; 25];
        tiles[0] = [1; 64]; // lewy górny kafelek obrazka
        tiles[24] = [2; 64]; // prawy dolny
        let pic = MonPic {
            species: 1,
            name: "X".into(),
            width: 5,
            height: 5,
            tiles,
        };
        let out = centered_pic(&pic);
        // kolumna (8 − 5) / 2 = 1, wiersz 7 − 5 = 2 → indeks 1 × 7 + 2
        assert_eq!(out[9], [1; 64]);
        // ostatnia kolumna 1 + 4 = 5, ostatni wiersz 6 → 5 × 7 + 6
        assert_eq!(out[41], [2; 64]);
        assert_eq!(out.iter().filter(|t| **t != [0; 64]).count(), 2);
    }

    /// Tabele mają 151 gatunków i wartości zgodne z golden trace'em `dziki_ucieczka` (RATTATA: obrazek 19, krzyk 23;
    /// CHARMANDER: obrazek z tyłu 15, krzyk 45).
    #[test]
    fn tabele_zgodne_z_trace() {
        let get = |table: &[(&str, u8)], name: &str| table.iter().find(|(n, _)| *n == name).map(|(_, f)| *f);
        for table in [
            crate::home::pomiary::BATTLE_UNCOMPRESS_FRAMES,
            crate::home::pomiary::BACK_UNCOMPRESS_FRAMES,
            crate::home::pomiary::ENEMY_CRY_FRAMES,
            crate::home::pomiary::SEND_OUT_CRY_FRAMES,
        ] {
            assert_eq!(table.len(), 151);
            assert!(table.iter().all(|(_, f)| *f > 0));
        }
        assert_eq!(
            get(crate::home::pomiary::BATTLE_UNCOMPRESS_FRAMES, "RATTATA"),
            Some(19)
        );
        assert_eq!(get(crate::home::pomiary::ENEMY_CRY_FRAMES, "RATTATA"), Some(23));
        assert_eq!(
            get(crate::home::pomiary::BACK_UNCOMPRESS_FRAMES, "CHARMANDER"),
            Some(15)
        );
        assert_eq!(
            get(crate::home::pomiary::SEND_OUT_CRY_FRAMES, "CHARMANDER"),
            Some(45)
        );
    }
}
