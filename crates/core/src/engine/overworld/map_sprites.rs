//! `engine/overworld/map_sprites.asm`: grafiki sprite'ów mapy (`InitMapSprites`) — ETAP R5 (wołane przez
//! `CloseTextDisplay`, bo czcionka nadpisuje górną połowę kafelków sprite'ów).

use crate::home::copy2::copy_video_data;
use crate::hw::{
    BIT_FONT_LOADED, EAST_WEST, FIRST_INDOOR_MAP, FIRST_SPLIT_SET, FIRST_STILL_SPRITE, SPLITSET_ROUTE_20,
    SPRITE_RED, SPRITESET_FUCHSIA, SPRITESET_PALLET_VIRIDIAN, sprite1, sprite2,
};
use crate::mem::Gb;

/// Wczytuje grafiki sprite'ów mapy: zestaw dla map zewnętrznych, sprite'y z nagłówka dla wewnętrznych.
///
/// # Źródło asm
/// `engine/overworld/map_sprites.asm` → `InitMapSprites` (`.copyPictureIDLoop`), `LoadMapSpriteTilePatterns`,
/// `InitOutsideMapSprites`.
///
/// # Zgodność ze sprzętem
/// Po tekście (`BIT_FONT_LOADED`) stojące połowy grafik nie są kopiowane (są w dolnej połowie VRAM), a chodzące
/// idą przez `CopyVideoData` — 2 klatki na każdy 12-kafelkowy sprite; sprite'y 4-kafelkowe bez kopii. Kopie
/// przeplatają się ze slotami jak w asm (VBlank w trakcie kopii widzi `PICTUREID` i `IMAGEBASEOFFSET` w stanie
/// pośrednim).
///
/// # Uproszczenia
/// Brak.
pub async fn init_map_sprites(gb: &mut Gb) {
    let mut loader = Loader::start(gb);
    while let Some((first, tiles)) = loader.next(gb) {
        copy_video_data(gb, u16::from(first), &tiles).await;
    }
    loader.finish(gb);
}

/// [`init_map_sprites`] bez klatek — przy wyłączonym LCD albo bez `BIT_FONT_LOADED` (wtedy grafiki trafiają do VRAM
/// od razu, jak `FarCopyData2`); kopie VBlank, gdyby jednak były, wykonuje się od razu.
pub fn init_map_sprites_now(gb: &mut Gb) {
    let mut loader = Loader::start(gb);
    while let Some((first, tiles)) = loader.next(gb) {
        gb.vram.write_tiles(u16::from(first), &tiles);
    }
    loader.finish(gb);
}

/// Kopia przez VBlank (`CopyVideoData`) zlecona przez `LoadMapSpriteTilePatterns`: pierwszy kafelek i grafika.
pub type VideoCopy = (u8, Vec<crate::data::Tile>);

/// `InitMapSprites` rozpisane na kroki: przygotowanie, kolejne sloty (każdy może zlecić kopię VBlank), zakończenie.
#[derive(Debug)]
struct Loader {
    /// Rodzaj mapy (wewnętrzna albo zewnętrzna z tym samym lub nowym zestawem).
    kind: Kind,
    /// Następny slot `LoadMapSpriteTilePatterns`.
    slot: u8,
    /// Ostatni slot (`wNumSprites`, najwyżej 15); 0 = bez `LoadMapSpriteTilePatterns`.
    last_slot: u8,
}

/// Rodzaj mapy w [`Loader`].
#[derive(Debug, Clone, Copy)]
enum Kind {
    /// Mapa wewnętrzna (sprite'y z nagłówka).
    Inside,
    /// Mapa zewnętrzna, zestaw już wczytany (`.skipLoadingSpriteSet`).
    OutsideSameSet,
    /// Mapa zewnętrzna z nowym zestawem; zapamiętane `wNumSprites` do przywrócenia.
    OutsideNewSet(u8),
}

impl Loader {
    /// Część do pętli slotów: `InitOutsideMapSprites` do `LoadMapSpriteTilePatterns` albo `.copyPictureIDLoop`
    /// mapy wewnętrznej, potem początek `LoadMapSpriteTilePatterns`.
    fn start(gb: &mut Gb) -> Self {
        let map = gb.wram.cur_map;
        if map < FIRST_INDOOR_MAP {
            let set = outside_set(gb);
            let font_loaded = gb.wram.font_loaded & (1 << BIT_FONT_LOADED) != 0;
            if !font_loaded && gb.wram.sprite_set_id == set {
                return Self {
                    kind: Kind::OutsideSameSet,
                    slot: 1,
                    last_slot: 0,
                };
            }
            gb.wram.sprite_set_id = set;
            let list = gb
                .data
                .sprites
                .sprite_sets
                .get(usize::from(set).wrapping_sub(1))
                .copied()
                .unwrap_or([0; 11]);
            gb.wram.set_spr2(sprite2::PICTURE_ID, SPRITE_RED);
            for (i, picture) in list.iter().enumerate() {
                let slot = u8::try_from(i + 1).unwrap_or(0);
                gb.wram.set_spr2((slot << 4) | sprite2::PICTURE_ID, *picture);
            }
            gb.wram.sprite_set = list;
            for slot in 12..16_u8 {
                gb.wram.set_spr2((slot << 4) | sprite2::PICTURE_ID, 0);
            }
            let saved = gb.wram.num_sprites;
            gb.wram.num_sprites = 11; // SPRITE_SET_LENGTH
            let last_slot = prologue(gb);
            return Self {
                kind: Kind::OutsideNewSet(saved),
                slot: 1,
                last_slot,
            };
        }
        for slot in 0..16_u8 {
            let offset = slot << 4;
            let id = gb.wram.spr1(offset | sprite1::PICTURE_ID);
            gb.wram.set_spr2(offset | sprite2::PICTURE_ID, id);
        }
        let last_slot = prologue(gb);
        Self {
            kind: Kind::Inside,
            slot: 1,
            last_slot,
        }
    }

    /// Kolejne sloty do najbliższej kopii VBlank (`None` = koniec pętli).
    fn next(&mut self, gb: &mut Gb) -> Option<VideoCopy> {
        while self.slot <= self.last_slot {
            let slot = self.slot;
            self.slot += 1;
            if let Some(copy) = load_slot(gb, slot) {
                return Some(copy);
            }
        }
        None
    }

    /// `.zeroStoredPictureIDLoop` i reszta `InitOutsideMapSprites` (sloty VRAM sprite'ów z zestawu).
    fn finish(self, gb: &mut Gb) {
        if self.last_slot > 0 {
            for slot in 0..16_u8 {
                gb.wram.set_spr2((slot << 4) | sprite2::PICTURE_ID, 0);
            }
        }
        if let Kind::Inside = self.kind {
            return;
        }
        if let Kind::OutsideNewSet(saved) = self.kind {
            gb.wram.num_sprites = saved;
            for slot in 1..16_u8 {
                gb.wram.set_spr2((slot << 4) | sprite2::IMAGE_BASE_OFFSET, 0);
            }
        }
        for slot in 1..16_u8 {
            let offset = slot << 4;
            let picture = gb.wram.spr1(offset | sprite1::PICTURE_ID);
            let vram = if picture == 0 {
                0
            } else {
                gb.wram
                    .sprite_set
                    .iter()
                    .position(|p| *p == picture)
                    .map_or(0, |i| u8::try_from(i + 2).unwrap_or(0))
            };
            gb.wram.set_spr2(offset | sprite2::IMAGE_BASE_OFFSET, vram);
        }
    }
}

/// Zestaw sprite'ów mapy zewnętrznej (`MapSpriteSets`, zestawy dzielone przez [`split_map_sprite_set_id`]).
fn outside_set(gb: &Gb) -> u8 {
    let set = gb
        .data
        .sprites
        .map_sprite_sets
        .get(usize::from(gb.wram.cur_map))
        .copied()
        .unwrap_or(0);
    if set >= FIRST_SPLIT_SET - 1 {
        split_map_sprite_set_id(gb, set)
    } else {
        set
    }
}

/// Początek `LoadMapSpriteTilePatterns`: bez sprite'ów nic; inaczej `hFourTileSpriteCount = 0` i `PICTUREID` →
/// `IMAGEBASEOFFSET` we wszystkich slotach. Zwraca ostatni slot pętli (0 = brak pętli).
///
/// # Źródło asm
/// `engine/overworld/map_sprites.asm` → `LoadMapSpriteTilePatterns` (`.spritesExist`, `.copyPictureIDLoop`).
fn prologue(gb: &mut Gb) -> u8 {
    let count = gb.wram.num_sprites;
    if count == 0 {
        return 0;
    }
    gb.hram.four_tile_sprite_count = 0;
    for slot in 0..16_u8 {
        let offset = slot << 4;
        let id = gb.wram.spr2(offset | sprite2::PICTURE_ID);
        gb.wram.set_spr2(offset | sprite2::IMAGE_BASE_OFFSET, id);
    }
    count.min(15)
}

/// Jeden slot `LoadMapSpriteTilePatterns`: slot VRAM, grafika stojąca od razu, chodząca od razu albo jako kopia
/// VBlank (po tekście).
///
/// # Źródło asm
/// `engine/overworld/map_sprites.asm` → `LoadMapSpriteTilePatterns` (`.checkIfAlreadyLoadedLoop`,
/// `.findNextVRAMSlotLoop`, `.loadStillTilePattern`, `.loadWhileLCDOn`, `.alreadyLoaded`).
fn load_slot(gb: &mut Gb, slot: u8) -> Option<VideoCopy> {
    let current = slot << 4;
    let picture = gb.wram.spr2(current | sprite2::IMAGE_BASE_OFFSET);
    if picture == 0 {
        return None; // w danych pokered każdy slot do wNumSprites ma obraz; zabezpieczenie przed indeksem −1
    }
    // .checkIfAlreadyLoadedLoop: ten sam numer w poprzednim slocie → ten sam slot VRAM
    let earlier = (1..slot).find(|&s| gb.wram.spr2((s << 4) | sprite2::PICTURE_ID) == picture);
    if let Some(earlier) = earlier {
        let vram = gb.wram.spr2((earlier << 4) | sprite2::IMAGE_BASE_OFFSET);
        gb.wram.set_spr2(current | sprite2::IMAGE_BASE_OFFSET, vram);
        return None;
    }
    let mut max = 1_u8;
    for s in 1..slot {
        let v = gb.wram.spr2((s << 4) | sprite2::IMAGE_BASE_OFFSET);
        if v < 11 && v >= max {
            max = v;
        }
    }
    let still = picture >= FIRST_STILL_SPRITE;
    let vram_slot = if still {
        gb.hram.four_tile_sprite_count.wrapping_add(11)
    } else {
        max.wrapping_add(1)
    };
    gb.wram.set_spr2(current | sprite2::IMAGE_BASE_OFFSET, vram_slot);
    gb.hram.vram_slot = vram_slot;
    let sheet = gb.data.sprites.sheets.get(usize::from(picture) - 1).cloned()?;
    let half = usize::from(sheet.tile_count);
    let first_tile = if vram_slot >= 11 {
        if gb.hram.four_tile_sprite_count == 0 {
            gb.hram.four_tile_sprite_count = 1;
            0x78
        } else {
            0x7C
        }
    } else {
        vram_slot.wrapping_sub(1).wrapping_mul(12)
    };
    let font_loaded = gb.wram.font_loaded & (1 << BIT_FONT_LOADED) != 0;
    if !font_loaded {
        for (i, tile) in sheet.tiles.iter().take(half).enumerate() {
            if let Some(t) = gb.vram.tiles.get_mut(usize::from(first_tile) + i) {
                *t = *tile;
            }
        }
    }
    if vram_slot >= 11 {
        return None;
    }
    let walking: Vec<_> = sheet.tiles.iter().skip(half).take(half).copied().collect();
    let upper = first_tile.wrapping_add(0x80);
    if font_loaded {
        return Some((upper, walking));
    }
    for (i, tile) in walking.into_iter().enumerate() {
        if let Some(t) = gb.vram.tiles.get_mut(usize::from(upper) + i) {
            *t = tile;
        }
    }
    None
}

/// Zestaw dla map z dwoma zestawami (zależnie od pozycji gracza).
///
/// # Źródło asm
/// `engine/overworld/map_sprites.asm` → `GetSplitMapSpriteSetID` (`.route20`).
fn split_map_sprite_set_id(gb: &Gb, set: u8) -> u8 {
    let (x, y) = (gb.wram.x_coord, gb.wram.y_coord);
    if set == SPLITSET_ROUTE_20 {
        if x < 43 {
            return SPRITESET_PALLET_VIRIDIAN;
        }
        if x >= 62 {
            return SPRITESET_FUCHSIA;
        }
        let split = if x >= 55 { 8 } else { 13 };
        return if y < split {
            SPRITESET_FUCHSIA
        } else {
            SPRITESET_PALLET_VIRIDIAN
        };
    }
    let Some(entry) = gb
        .data
        .sprites
        .split_sets
        .get(usize::from((set & 0x0F).wrapping_sub(1)))
    else {
        return set;
    };
    let coord = if entry[0] == EAST_WEST { x } else { y };
    if coord < entry[1] { entry[2] } else { entry[3] }
}
