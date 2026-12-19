//! `engine/items/town_map.asm`: mapa regionu z gniazdami gatunku (AREA w Pokédexie, `LoadTownMap_Nest`, ETAP R28)
//! i przedmiot TOWN MAP (`DisplayTownMap`, ETAP R40); mapa lotu (`LoadTownMap_Fly`, ETAP R42).

use std::rc::Rc;

use crate::exec::GameResult;
use crate::home::clear_sprites::{HIDDEN_Y, clear_sprites};
use crate::home::copy2::clear_screen;
use crate::home::lcd::{disable_lcd, enable_lcd};
use crate::home::load_font::load_font_tile_patterns;
use crate::home::names::get_mon_name;
use crate::home::overworld_maps::load_player_sprite_graphics;
use crate::home::palettes::{delay3, gb_pal_normal, gb_pal_white_out, gb_pal_white_out_with_delay3};
use crate::home::text::{Src, coord, place_string, text_box_border, wait_for_text_scroll_button_press};
use crate::home::update_sprites::{oracle, update_sprites, work_vblank};
use crate::home::vblank::delay_frame;
use crate::hw::{FIRST_INDOOR_MAP, ch};
use crate::mem::{Gb, V_CHARS2};
use crate::ram::{W_BUFFER, W_NAME_BUFFER, W_OAM_BASE_TILE};

/// `wShadowOAM`.
const W_SHADOW_OAM: u16 = 0xC300;
/// `wShadowOAMBackup`.
const W_SHADOW_OAM_BACKUP: u16 = 0xC508;
/// `wTileMap`.
const W_TILE_MAP: u16 = 0xC3A0;
/// `wTownMapCoords` (w unii z `wBuffer`).
const W_TOWN_MAP_COORDS: u16 = W_BUFFER;
/// `wTownMapSpriteBlinkingEnabled`.
pub const W_TOWN_MAP_SPRITE_BLINKING_ENABLED: u16 = 0xD09B;
/// `OAM_COUNT * 4` — bajty `wShadowOAM`.
const OAM_BYTES: u16 = 160;
/// Współrzędne Cerulean Cave na mapie regionu (`DisplayWildLocations` pomija gniazda w tym miejscu).
const CERULEAN_CAVE_COORDS: u8 = 0x19;
/// Kafelek ikony gniazda w `vSprites`.
const NEST_ICON_TILE: u8 = 0x04;

/// Zegar długiej pracy `DisplayWildLocations` w cyklach maszynowych (M) od początku `FindWildLocationsOfMon` —
/// w grze wyznacza miejsca przerwań `VBlank` (ETAP R28).
///
/// # Zgodność ze sprzętem
/// Kalibracja z trace'ów `area_gniazda` i `area_nieznany`: pierwszy `VBlank` po ≈ 13 900 cyklach M (praca zaczyna
/// się tuż po `Delay3` w `LoadTownMap`, przerwanie z `PrepareOAMData` i dźwiękiem), kolejne co ≈ 14 070 (przerwanie
/// przy `wUpdateSpritesEnabled` = $FF). Koszty pętli policzone z instrukcji asm.
struct WorkClock {
    /// Cykle M od początku pracy.
    cycles: u32,
    /// Chwila następnego `VBlank`.
    next: u32,
}

/// Cykle M do pierwszego `VBlank` w `FindWildLocationsOfMon`.
const FIRST_VBLANK: u32 = 13_900;
/// Cykle M pracy między kolejnymi `VBlank` (klatka 17 556 bez obsługi przerwania).
const VBLANK_PERIOD: u32 = 14_070;

impl WorkClock {
    /// Zegar na początku `FindWildLocationsOfMon`.
    const fn new() -> Self {
        Self {
            cycles: 0,
            next: FIRST_VBLANK,
        }
    }

    /// Dolicza `cost` cykli; w testach `VBlank`, gdy wyrocznia `# pc` bieżącej klatki spełnia `hit`, w grze — gdy
    /// zegar minie chwilę przerwania.
    async fn tick(
        &mut self,
        gb: &mut Gb,
        cost: u32,
        hit: impl Fn(&str, u16, Option<(u16, u16, u16)>) -> bool,
    ) {
        self.cycles = self.cycles.saturating_add(cost);
        let due = self.cycles >= self.next;
        if due {
            self.next = self.next.saturating_add(VBLANK_PERIOD);
        }
        let fire = if gb.vblank_labels.is_some() {
            oracle(gb).is_some_and(|(label, hl, regs)| hit(label, hl, regs))
        } else {
            due
        };
        if fire {
            work_vblank(gb, true).await;
        }
    }
}

/// Czy `label` to `name` albo jego etykieta lokalna (`name.x`).
fn is_label(label: &str, name: &str) -> bool {
    label == name || label.strip_prefix(name).is_some_and(|rest| rest.starts_with('.'))
}

/// Napis z `charmap` jako źródło dla `PlaceString`.
fn fixed(gb: &Gb, text: &str) -> Src {
    Src::Bytes(Rc::from(gb.data.text.encode(text).unwrap_or_default()), 0)
}

/// Przedmiot TOWN MAP: mapa regionu z graczem nad bieżącą mapą i migającym kursorem; góra i dół przesuwają kursor
/// po `TownMapOrder` (z zawinięciem), nazwa miejsca w górnym wierszu; A albo B wychodzi.
///
/// # Źródło asm
/// `engine/items/town_map.asm` → `DisplayTownMap` (`LoadTownMap`, `wUpdateSpritesEnabled` = $FF, `hJoy7` = 1,
/// `DrawPlayerOrBirdSprite`, `PlaceString` w (1, 0), `CopyData` sprite'ów 0–3 do kopii, `CopyVideoDataDouble`
/// `TownMapCursor` → `vSprites` $04, `.townMapLoop`, `.enterLoop`, `.copyMapName`, `.inputLoop`, `.pressedUp`,
/// `.pressedDown`, `ExitTownMap`).
///
/// # Zgodność ze sprzętem
/// Kursor na starcie stoi nad bieżącą mapą, choć `wWhichTownMapLocation` = 0 — pierwsze naciśnięcie góry przenosi go
/// na drugi wpis `TownMapOrder` (jak na Game Boyu). `TownMapCoordsToOAMCoords` zapisuje współrzędne pod adres nazwy
/// w ROM-ie (rejestr MBC bez skutku) — pominięte. `wWhichTownMapLocation` spoza listy (zła pamięć) daje mapę 0.
///
/// # Uproszczenia
/// Palety SGB (`SET_PAL_TOWN_MAP`, `RunDefaultPaletteCommand`) pominięte.
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn display_town_map(gb: &mut Gb) -> GameResult {
    use crate::hw::{PAD_A, PAD_B, PAD_DOWN, PAD_UP};
    use crate::ram::W_WHICH_TOWN_MAP_LOCATION;
    load_town_map(gb).await;
    let saved = gb.wram.update_sprites_enabled;
    gb.wram.update_sprites_enabled = 0xFF;
    gb.hram.joy7 = 1;
    let mut map = gb.wram.cur_map;
    draw_player_or_bird_sprite(gb, map, 0);
    place_string(gb, Src::Ram(W_NAME_BUFFER), coord(1, 0)).await?;
    gb.copy_mem(W_SHADOW_OAM, W_SHADOW_OAM_BACKUP, 16);
    let cursor = gb.data.town_map.cursor.clone();
    crate::home::copy2::copy_video_data_double_tiles(gb, u16::from(NEST_ICON_TILE), &cursor).await;
    gb.w8(W_WHICH_TOWN_MAP_LOCATION, 0);
    let count = u8::try_from(gb.data.town_map.order.len()).unwrap_or(u8::MAX);
    loop {
        // .enterLoop
        let name = load_town_map_entry(gb, map, W_TOWN_MAP_COORDS);
        let coords = gb.r8(W_TOWN_MAP_COORDS);
        let (b, c) = town_map_coords_to_oam_coords(gb, coords, None);
        gb.w8(W_OAM_BASE_TILE, NEST_ICON_TILE);
        write_town_map_sprite_oam(gb, W_SHADOW_OAM + 4 * 4, b, c);
        let mut bytes = gb.data.text.encode(&name).unwrap_or_default();
        bytes.push(ch::TERMINATOR);
        gb.copy_bytes_to(W_NAME_BUFFER, &bytes);
        place_string(gb, Src::Ram(W_NAME_BUFFER), coord(1, 0)).await?;
        gb.copy_mem(W_SHADOW_OAM + 4 * 4, W_SHADOW_OAM_BACKUP + 4 * 4, 16);
        // .inputLoop
        let pressed = loop {
            town_map_sprite_blinking_animation(gb).await;
            crate::home::joypad2::joypad_low_sensitivity(gb).await?;
            let b = gb.hram.joy5;
            if b & (PAD_A | PAD_B | PAD_UP | PAD_DOWN) != 0 {
                break b;
            }
        };
        crate::home::audio::play_sound(gb, crate::home::audio::Sfx::Tink);
        let index = gb.r8(W_WHICH_TOWN_MAP_LOCATION);
        let index = if pressed & PAD_UP != 0 {
            let up = index.wrapping_add(1);
            if up == count { 0 } else { up }
        } else if pressed & PAD_DOWN != 0 {
            let down = index.wrapping_sub(1);
            if down == u8::MAX {
                count.wrapping_sub(1)
            } else {
                down
            }
        } else {
            gb.w8(W_TOWN_MAP_SPRITE_BLINKING_ENABLED, 0);
            gb.hram.joy7 = 0;
            gb.wram.anim_counter = 0;
            exit_town_map(gb).await;
            gb.wram.update_sprites_enabled = saved;
            return Ok(());
        };
        gb.w8(W_WHICH_TOWN_MAP_LOCATION, index);
        // .townMapLoop
        crate::home::text::clear_screen_area(gb, coord(0, 0), 1, 20);
        map = gb
            .data
            .town_map
            .order
            .get(usize::from(index))
            .copied()
            .unwrap_or(0);
    }
}

/// `wFlyAnimUsingCoordList` ($CD3D): bajt $FF przed listą miast lotu.
const W_FLY_ANIM_USING_COORD_LIST: u16 = 0xCD3D;
/// `wFlyLocationsList` ($CD3E): `NUM_CITY_MAPS` numerów miast (albo `NOT_VISITED`) i $FF.
const W_FLY_LOCATIONS_LIST: u16 = 0xCD3E;
/// `NUM_CITY_MAPS` (Pallet Town … Saffron City).
const NUM_CITY_MAPS: u8 = 11;
/// `NOT_VISITED`.
const NOT_VISITED: u8 = 0xFE;
/// `BIRD_BASE_TILE`: kafelek ptaka w `vSprites`.
const BIRD_BASE_TILE: u8 = 0x04;
/// `wStatusFlags7`, bit `BIT_USED_FLY`.
const BIT_USED_FLY: u8 = 7;

/// Wybór miasta lotu: `res BIT_NO_BATTLES` i mapa lotu (ETAP R42).
///
/// # Źródło asm
/// `home/reload_tiles.asm` → `ChooseFlyDestination`.
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn choose_fly_destination(gb: &mut Gb) -> GameResult {
    gb.wram.status_flags4 &= !(1 << crate::hw::BIT_NO_BATTLES);
    load_town_map_fly(gb).await
}

/// Mapa lotu: gracz nad bieżącą mapą, ptak nad wybranym odwiedzonym miastem („To NAZWA”, strzałki ▲▼); góra i dół
/// przechodzą po odwiedzonych miastach, A wybiera cel (`wDestinationMap`, `BIT_FLY_WARP`, `BIT_USED_FLY`), B wraca.
///
/// # Źródło asm
/// `engine/items/town_map.asm` → `LoadTownMap_Fly` (`ClearSprites`, `LoadTownMap`, `LoadPlayerSpriteGraphics`,
/// `LoadFontTilePatterns`, `CopyVideoData` `BirdSprite` → `vSprites` $04, `CopyVideoDataDouble` `TownMapUpArrow` →
/// `vChars1` $6D, `BuildFlyLocationsList`, `.townMapFlyLoop`, `.inputLoop`, `.pressedA`, `.pressedB`, `.pressedUp`,
/// `.wrapToStartOfList`, `.pressedDown`, `.wrapToEndOfList`), `ToText`.
///
/// # Zgodność ze sprzętem
/// Jak w asm: zawinięcie w górę wraca na pierwszy wpis listy bez sprawdzenia, czy miasto odwiedzono; po każdej
/// zmianie 15 klatek przed strzałkami. Mapa regionu nie miga (`TownMapSpriteBlinkingAnimation` nie jest wołane).
///
/// # Uproszczenia
/// Palety SGB (`SET_PAL_TOWN_MAP`) pominięte.
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn load_town_map_fly(gb: &mut Gb) -> GameResult {
    use crate::hw::{PAD_A, PAD_B, PAD_DOWN, PAD_UP};
    clear_sprites(gb);
    load_town_map(gb).await;
    load_player_sprite_graphics(gb).await;
    load_font_tile_patterns(gb).await;
    let bird: Vec<_> = gb.data.travel.bird_sprite.iter().take(12).copied().collect();
    crate::home::copy2::copy_video_data(gb, u16::from(BIRD_BASE_TILE), &bird).await;
    let arrow = gb.data.travel.up_arrow.clone();
    crate::home::copy2::copy_video_data_double_tiles(gb, crate::mem::V_CHARS1 + 0x6D, &arrow).await;
    build_fly_locations_list(gb);
    let saved = gb.wram.update_sprites_enabled;
    gb.wram.update_sprites_enabled = 0xFF;
    let to = fixed(gb, "To@");
    place_string(gb, to, coord(0, 0)).await?;
    let map = gb.wram.cur_map;
    draw_player_or_bird_sprite(gb, map, 0);
    let mut index: u8 = 0;
    let mut de = coord(18, 0);
    loop {
        // .townMapFlyLoop
        crate::home::text::poke(gb, de, ch::SPACE);
        crate::home::text::clear_screen_area(gb, coord(3, 0), 1, 15);
        let city = gb.r8(W_FLY_LOCATIONS_LIST.wrapping_add(u16::from(index)));
        draw_player_or_bird_sprite(gb, city, BIRD_BASE_TILE);
        place_string(gb, Src::Ram(W_NAME_BUFFER), coord(3, 0)).await?;
        crate::home::delay::delay_frames(gb, 15).await;
        crate::home::text::poke(gb, coord(18, 0), UP_ARROW);
        crate::home::text::poke(gb, coord(19, 0), DOWN_ARROW);
        let pressed = loop {
            delay_frame(gb).await;
            crate::home::joypad2::joypad_low_sensitivity(gb).await?;
            let b = gb.hram.joy5;
            if b & (PAD_A | PAD_B | PAD_UP | PAD_DOWN) != 0 {
                break b;
            }
        };
        if pressed & PAD_A != 0 {
            crate::home::audio::play_sound(gb, crate::home::audio::Sfx::HealAilment);
            gb.wram.destination_map = city;
            gb.wram.status_flags6 |= 1 << crate::hw::BIT_FLY_WARP;
            gb.wram.status_flags7 |= 1 << BIT_USED_FLY;
        } else {
            crate::home::audio::play_sound(gb, crate::home::audio::Sfx::Tink);
            if pressed & (PAD_UP | PAD_DOWN) != 0 {
                let up = pressed & PAD_UP != 0;
                de = coord(if up { 18 } else { 19 }, 0);
                index = next_fly_location(gb, index, up);
                continue;
            }
        }
        // .pressedB
        gb.w8(W_TOWN_MAP_SPRITE_BLINKING_ENABLED, 0);
        gb_pal_white_out_with_delay3(gb).await;
        gb.wram.update_sprites_enabled = saved;
        return Ok(());
    }
}

/// Kafelek ▲ (`TownMapUpArrow` w `vChars1` $6D).
const UP_ARROW: u8 = 0xED;
/// Kafelek ▼.
const DOWN_ARROW: u8 = 0xEE;

/// `.pressedUp` / `.pressedDown`: następny wpis listy lotu (pomija `NOT_VISITED`, zawija na bajtach $FF przed i za
/// listą; w górę zawinięcie bez sprawdzania wpisu, w dół — z dalszym szukaniem).
fn next_fly_location(gb: &Gb, index: u8, up: bool) -> u8 {
    let at = |i: u8| gb.r8(W_FLY_LOCATIONS_LIST.wrapping_add(u16::from(i)));
    let mut i = index;
    // Lista ma `NUM_CITY_MAPS` + 2 bajty — po tylu krokach pętla zawsze trafia na $FF albo miasto.
    for _ in 0..=u16::from(NUM_CITY_MAPS) * 2 + 4 {
        i = if up { i.wrapping_add(1) } else { i.wrapping_sub(1) };
        let a = if i == u8::MAX {
            gb.r8(W_FLY_ANIM_USING_COORD_LIST)
        } else {
            at(i)
        };
        if a == 0xFF {
            if up {
                return 0;
            }
            i = NUM_CITY_MAPS;
            continue;
        }
        if a != NOT_VISITED {
            return i;
        }
    }
    index
}

/// `BuildFlyLocationsList`: $FF w `wFlyAnimUsingCoordList`, potem dla każdego z `NUM_CITY_MAPS` miast numer mapy
/// (bit `wTownVisitedFlag` ustawiony) albo `NOT_VISITED`, na końcu $FF.
///
/// # Źródło asm
/// `engine/items/town_map.asm` → `BuildFlyLocationsList`.
fn build_fly_locations_list(gb: &mut Gb) {
    gb.w8(W_FLY_ANIM_USING_COORD_LIST, 0xFF);
    let flags = u16::from_le_bytes(gb.wram.town_visited_flag);
    for b in 0..NUM_CITY_MAPS {
        let value = if flags & (1 << b) != 0 { b } else { NOT_VISITED };
        gb.w8(W_FLY_LOCATIONS_LIST.wrapping_add(u16::from(b)), value);
    }
    gb.w8(W_FLY_LOCATIONS_LIST.wrapping_add(u16::from(NUM_CITY_MAPS)), 0xFF);
}

/// Mapa regionu z gniazdami gatunku `wPokedexNum` (numer wewnętrzny), migającymi co 25 klatek, graczem
/// i napisem „NAZWA's NEST” (albo „AREA UNKNOWN”); czeka na A albo B.
///
/// # Źródło asm
/// `engine/items/town_map.asm` → `LoadTownMap_Nest` (`LoadTownMap`, `wUpdateSpritesEnabled` = $FF,
/// `DisplayWildLocations`, `GetMonName`, `PlaceString` w (1, 0), `MonsNestText`, `WaitForTextScrollButtonPress`,
/// `ExitTownMap`).
///
/// # Uproszczenia
/// Palety SGB (`SET_PAL_TOWN_MAP`, `RunDefaultPaletteCommand`) pominięte.
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn load_town_map_nest(gb: &mut Gb) -> GameResult {
    load_town_map(gb).await;
    let saved = gb.wram.update_sprites_enabled;
    gb.wram.update_sprites_enabled = 0xFF;
    display_wild_locations(gb).await?;
    get_mon_name(gb);
    let placed = place_string(gb, Src::Ram(W_NAME_BUFFER), coord(1, 0)).await?;
    let nest = fixed(gb, "'s NEST@");
    place_string(gb, nest, placed.bc).await?;
    wait_for_text_scroll_button_press(gb).await?;
    exit_town_map(gb).await;
    gb.wram.update_sprites_enabled = saved;
    Ok(())
}

/// Ekran mapy regionu: ramka, kafelki mapy i ikona gniazda do VRAM, mapa z RLE do `wTileMap`, włączone miganie.
///
/// # Źródło asm
/// `engine/items/town_map.asm` → `LoadTownMap` (`GBPalWhiteOutWithDelay3`, `ClearScreen`, `UpdateSprites`,
/// `TextBoxBorder` 18 × 18, `DisableLCD`, `FarCopyData2` `WorldMapTileGraphics` → `vChars2` $60,
/// `FarCopyDataDouble` `MonNestIcon` → `vSprites` $04, `.nextTile`/`.writeRunLoop` z `CompressedMap`, `EnableLCD`,
/// `Delay3`, `GBPalNormal`, `wAnimCounter` = 0, `wTownMapSpriteBlinkingEnabled` = 1).
///
/// # Zgodność ze sprzętem
/// Przy wyłączonym LCD kopie idą od razu, bez klatek. Ramka 20 × 20 wychodzi poza `wTileMap` (jak w asm: dwa
/// ostatnie wiersze trafiają za ekran — tu pominięte, zaraz nadpisuje je kopia OAM); seria długości 0 to 256 kafelków.
///
/// # Uproszczenia
/// Palety SGB (`SET_PAL_TOWN_MAP`) pominięte.
pub async fn load_town_map(gb: &mut Gb) {
    gb_pal_white_out_with_delay3(gb).await;
    clear_screen(gb).await;
    update_sprites(gb);
    text_box_border(gb, coord(0, 0), 0x12, 0x12);
    disable_lcd(gb);
    let tiles = gb.data.town_map.tiles.clone();
    gb.vram.write_tiles(V_CHARS2 + 0x60, &tiles);
    let icon = gb.data.town_map.nest_icon.clone();
    gb.vram.write_tiles(u16::from(NEST_ICON_TILE), &icon);
    let rle = gb.data.town_map.compressed_map.clone();
    let mut hl = W_TILE_MAP;
    for &byte in rle.iter().take_while(|&&b| b != 0) {
        let tile = (byte >> 4).wrapping_add(0x60);
        let mut c = byte & 0x0F;
        loop {
            gb.w8(hl, tile);
            hl = hl.wrapping_add(1);
            c = c.wrapping_sub(1);
            if c == 0 {
                break;
            }
        }
    }
    enable_lcd(gb);
    delay3(gb).await;
    gb_pal_normal(gb);
    gb.wram.anim_counter = 0;
    gb.w8(W_TOWN_MAP_SPRITE_BLINKING_ENABLED, 1);
}

/// Wyłącza miganie i przywraca zwykłą grafikę (gracz, czcionka).
///
/// # Źródło asm
/// `engine/items/town_map.asm` → `ExitTownMap` (`GBPalWhiteOut`, `ClearScreen`, `ClearSprites`,
/// `LoadPlayerSpriteGraphics`, `LoadFontTilePatterns`, `UpdateSprites`, `RunDefaultPaletteCommand`).
///
/// # Uproszczenia
/// `RunDefaultPaletteCommand` (SGB) pominięte.
pub async fn exit_town_map(gb: &mut Gb) {
    gb.w8(W_TOWN_MAP_SPRITE_BLINKING_ENABLED, 0);
    gb_pal_white_out(gb);
    clear_screen(gb).await;
    clear_sprites(gb);
    load_player_sprite_graphics(gb).await;
    load_font_tile_patterns(gb).await;
    update_sprites(gb);
}

/// Miejsce mapy `map` na mapie regionu: współrzędne zapisane pod `de` i nazwa.
///
/// # Źródło asm
/// `engine/items/town_map.asm` → `LoadTownMapEntry` (`ExternalMapEntries` przed `FIRST_INDOOR_MAP`, dalej pierwsza
/// grupa `InternalMapEntries` o końcu większym niż `map`).
///
/// # Uproszczenia
/// Mapa za ostatnią grupą (w asm odczyt dalej w ROM-ie) — współrzędne 0 i pusta nazwa.
fn load_town_map_entry(gb: &mut Gb, map: u8, de: u16) -> String {
    let data = &gb.data.town_map;
    let entry = if map < FIRST_INDOOR_MAP {
        data.external.get(usize::from(map))
    } else {
        data.internal.iter().find(|(end, _)| map < *end).map(|(_, e)| e)
    };
    let (coords, name) = entry.map_or_else(Default::default, |e| (e.coords, e.name.clone()));
    gb.w8(de, coords);
    name
}

/// Współrzędne kratki (`y << 4 | x`) → współrzędne OAM `(y · 8 + 24, x · 8 + 24)`, zapisane też pod `hl`
/// i `hl + 1`.
///
/// # Źródło asm
/// `engine/items/town_map.asm` → `TownMapCoordsToOAMCoords`.
///
/// # Zgodność ze sprzętem
/// W `DrawPlayerOrBirdSprite` `hl` wskazuje nazwę w ROM-ie — zapis tam to zapis do rejestru MBC bez skutku; tu
/// `hl = None`.
fn town_map_coords_to_oam_coords(gb: &mut Gb, coords: u8, hl: Option<u16>) -> (u8, u8) {
    let b = ((coords & 0xF0) >> 1).wrapping_add(24);
    let c = ((coords & 0x0F) << 3).wrapping_add(24);
    if let Some(hl) = hl {
        gb.w8(hl, b);
        gb.w8(hl.wrapping_add(1), c);
    }
    (b, c)
}

/// Sprite 2 × 2 (kafelki od `wOAMBaseTile`) pod `hl` w miejscu (`b`, `c`) przesuniętym o (−3, −4) pikseli.
///
/// # Źródło asm
/// `engine/items/town_map.asm` → `WriteTownMapSpriteOAM` (`lb hl, -4, -4` / `add hl, bc` — przeniesienie z `c`
/// do `b`) i `WriteAsymmetricMonPartySpriteOAM`.
fn write_town_map_sprite_oam(gb: &mut Gb, hl: u16, b: u8, c: u8) {
    let [b, c] = u16::from_be_bytes([b, c]).wrapping_add(0xFCFC).to_be_bytes();
    let mut hl = hl;
    let mut y = b;
    for _ in 0..2 {
        let mut x = c;
        for _ in 0..2 {
            let tile = gb.r8(W_OAM_BASE_TILE);
            for byte in [y, x, tile, 0] {
                gb.w8(hl, byte);
                hl = hl.wrapping_add(1);
            }
            gb.w8(W_OAM_BASE_TILE, tile.wrapping_add(1));
            x = x.wrapping_add(8);
        }
        y = y.wrapping_add(8);
    }
}

/// Gracz (kafelek bazowy 0, sprite'y 36–39) albo ptak (inny kafelek, sprite'y 32–35) nad mapą `map`; nazwa miejsca
/// do `wNameBuffer`, cały OAM do kopii zapasowej.
///
/// # Źródło asm
/// `engine/items/town_map.asm` → `DrawPlayerOrBirdSprite` (`LoadTownMapEntry`, `TownMapCoordsToOAMCoords`,
/// `WritePlayerOrBirdSpriteOAM`, `.loop` kopii nazwy, `CopyData` `wShadowOAM` → `wShadowOAMBackup`).
fn draw_player_or_bird_sprite(gb: &mut Gb, map: u8, base_tile: u8) {
    gb.w8(W_OAM_BASE_TILE, base_tile);
    let name = load_town_map_entry(gb, map, W_TOWN_MAP_COORDS);
    let coords = gb.r8(W_TOWN_MAP_COORDS);
    let (b, c) = town_map_coords_to_oam_coords(gb, coords, None);
    let hl = if base_tile == 0 {
        W_SHADOW_OAM + 36 * 4
    } else {
        W_SHADOW_OAM + 32 * 4
    };
    write_town_map_sprite_oam(gb, hl, b, c);
    let mut bytes = gb.data.text.encode(&name).unwrap_or_default();
    bytes.push(ch::TERMINATOR);
    gb.copy_bytes_to(W_NAME_BUFFER, &bytes);
    gb.copy_mem(W_SHADOW_OAM, W_SHADOW_OAM_BACKUP, OAM_BYTES);
}

/// Lista map z gatunkiem `wPokedexNum` w trawie albo w wodzie do `wBuffer` (numer mapy za każdy pasujący slot),
/// zakończona $FF.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `FindWildLocationsOfMon`, `CheckMapForMon`.
///
/// # Zgodność ze sprzętem
/// Praca trwa ponad klatkę: `VBlank` w testach z wyroczni `# pc` (`FindWildLocationsOfMon`/`CheckMapForMon`
/// z numerem mapy w C), w grze z [`WorkClock`].
async fn find_wild_locations_of_mon(gb: &mut Gb, clock: &mut WorkClock) {
    let species = gb.wram.pokedex_num;
    let mut de = W_BUFFER;
    let maps = gb.data.battle.wild.clone();
    for (c, map) in (0..=u8::MAX).zip(maps.iter()) {
        clock
            .tick(gb, 0, |label, _, regs| {
                (is_label(label, "FindWildLocationsOfMon") || is_label(label, "CheckMapForMon"))
                    && regs.is_some_and(|(bc, _, _)| bc & 0xFF == u16::from(c))
            })
            .await;
        let mut cost = 39;
        for (rate, slots) in [(map.grass_rate, &map.grass), (map.water_rate, &map.water)] {
            if rate == 0 {
                continue;
            }
            cost += 182;
            for pair in slots.as_chunks::<2>().0 {
                if pair.get(1) == Some(&species) {
                    gb.w8(de, c);
                    de = de.wrapping_add(1);
                    cost += 4;
                }
            }
        }
        clock.cycles = clock.cycles.saturating_add(cost);
    }
    gb.w8(de, 0xFF);
}

/// Zeruje powtórzenia na liście map w `wBuffer` (do $FF).
///
/// # Źródło asm
/// `engine/items/town_map.asm` → `ZeroOutDuplicatesInList`.
///
/// # Zgodność ze sprzętem
/// Długa lista (kilkadziesiąt slotów) to kilka tysięcy cykli — `VBlank` jak w [`find_wild_locations_of_mon`].
async fn zero_out_duplicates_in_list(gb: &mut Gb, clock: &mut WorkClock) {
    let mut de = W_BUFFER;
    loop {
        let a = gb.r8(de);
        de = de.wrapping_add(1);
        if a == 0xFF {
            clock.cycles = clock.cycles.saturating_add(8);
            return;
        }
        clock.cycles = clock.cycles.saturating_add(11);
        let mut hl = de;
        loop {
            // VBlank przed badaniem bajtu pod HL (w testach: `# pc` z HL i DE pętli).
            clock
                .tick(gb, 0, |label, at, regs| {
                    is_label(label, "ZeroOutDuplicatesInList")
                        && at == hl
                        && regs.is_none_or(|(_, oracle_de, _)| oracle_de == de)
                })
                .await;
            let value = gb.r8(hl);
            if value == 0xFF {
                clock.cycles = clock.cycles.saturating_add(7);
                break;
            }
            let cost = if value == a {
                gb.w8(hl, 0);
                17
            } else {
                15
            };
            clock.cycles = clock.cycles.saturating_add(cost);
            hl = hl.wrapping_add(1);
        }
    }
}

/// Gniazda gatunku na mapie regionu: ikona dla każdej mapy z listy (bez Cerulean Cave), a gdy nie ma żadnej —
/// ramka „AREA UNKNOWN”; inaczej gracz nad bieżącą mapą. Na koniec OAM do kopii zapasowej (miganie).
///
/// # Źródło asm
/// `engine/items/town_map.asm` → `DisplayWildLocations` (`FindWildLocationsOfMon`, `ZeroOutDuplicatesInList`,
/// `.loop`, `LoadTownMapEntry`, `TownMapCoordsToOAMCoords`, `.exitLoop` — `ld a, l` / `and a`, `TextBoxBorder`,
/// `AreaUnknownText`, `.drawPlayerSprite` — `DrawPlayerOrBirdSprite`, `.done` — `CopyData`).
///
/// # Zgodność ze sprzętem
/// Brak wpisów rozpoznaje młodszy bajt wskaźnika OAM (jak w asm: 64 wpisy też dałyby 0).
///
/// # Errors
/// Soft reset z `Joypad` (nie występuje — `PlaceString` bez opóźnienia przycisków).
async fn display_wild_locations(gb: &mut Gb) -> GameResult {
    let mut clock = WorkClock::new();
    find_wild_locations_of_mon(gb, &mut clock).await;
    zero_out_duplicates_in_list(gb, &mut clock).await;
    let mut hl = W_SHADOW_OAM;
    let mut de = W_TOWN_MAP_COORDS;
    loop {
        clock
            .tick(gb, 0, |label, _, _| {
                is_label(label, "DisplayWildLocations")
                    || is_label(label, "LoadTownMapEntry")
                    || is_label(label, "TownMapCoordsToOAMCoords")
            })
            .await;
        let a = gb.r8(de);
        if a == 0xFF {
            break;
        }
        let mut cost = 15;
        if a != 0 {
            load_town_map_entry(gb, a, de);
            let coords = gb.r8(de);
            cost = 80;
            if coords != CERULEAN_CAVE_COORDS {
                town_map_coords_to_oam_coords(gb, coords, Some(hl));
                gb.w8(hl.wrapping_add(2), NEST_ICON_TILE);
                gb.w8(hl.wrapping_add(3), 0);
                hl = hl.wrapping_add(4);
                cost = 115;
            }
        }
        clock.cycles = clock.cycles.saturating_add(cost);
        de = de.wrapping_add(1);
    }
    if hl.to_be_bytes()[1] == 0 {
        text_box_border(gb, coord(1, 7), 2, 15);
        let text = fixed(gb, " AREA UNKNOWN@");
        place_string(gb, text, coord(2, 9)).await?;
    } else {
        let map = gb.wram.cur_map;
        draw_player_or_bird_sprite(gb, map, 0);
        // `CopyData` OAM → kopia (~2100 cykli M) — miejsce na `VBlank`.
        clock
            .tick(gb, 2100, |label, _, regs| {
                is_label(label, "CopyData")
                    && regs.is_some_and(|(_, de, _)| {
                        (W_SHADOW_OAM_BACKUP..W_SHADOW_OAM_BACKUP + OAM_BYTES).contains(&de)
                    })
            })
            .await;
    }
    gb.copy_mem(W_SHADOW_OAM, W_SHADOW_OAM_BACKUP, OAM_BYTES);
    clock
        .tick(gb, 2100, |label, _, regs| {
            is_label(label, "CopyData")
                && regs.is_some_and(|(_, de, _)| {
                    (W_SHADOW_OAM_BACKUP..=W_SHADOW_OAM_BACKUP + OAM_BYTES).contains(&de)
                })
        })
        .await;
    Ok(())
}

/// Jedna klatka migania mapy regionu: w 25. klatce sprite'y 0–35 znikają, w 50. wracają z kopii zapasowej.
///
/// # Źródło asm
/// `engine/items/town_map.asm` → `TownMapSpriteBlinkingAnimation` (`.hideSprites` — Y = 160, `CopyData`
/// `(OAM_COUNT − 4) * 4` bajtów, `DelayFrame`).
pub async fn town_map_sprite_blinking_animation(gb: &mut Gb) {
    let mut a = gb.wram.anim_counter.wrapping_add(1);
    if a == 25 {
        for i in 0..36_u16 {
            gb.w8(W_SHADOW_OAM + i * 4, HIDDEN_Y);
        }
    } else if a == 50 {
        gb.copy_mem(W_SHADOW_OAM_BACKUP, W_SHADOW_OAM, 36 * 4);
        a = 0;
    }
    gb.wram.anim_counter = a;
    delay_frame(gb).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::tests::test_gb;

    #[test]
    fn wspolrzedne_oam_i_sprite_gracza() {
        let mut gb = test_gb();
        // Pallet Town: x = 2, y = 11.
        assert_eq!(town_map_coords_to_oam_coords(&mut gb, 0xB2, None), (112, 40));
        gb.w8(W_OAM_BASE_TILE, 0);
        write_town_map_sprite_oam(&mut gb, W_SHADOW_OAM, 112, 40);
        let oam: Vec<u8> = (0..16).map(|i| gb.r8(W_SHADOW_OAM + i)).collect();
        // −4 od X z przeniesieniem do Y: Y − 3.
        assert_eq!(oam, [109, 36, 0, 0, 109, 44, 1, 0, 117, 36, 2, 0, 117, 44, 3, 0]);
        assert_eq!(gb.r8(W_OAM_BASE_TILE), 4);
    }

    #[test]
    fn zerowanie_powtorzen() {
        let mut gb = test_gb();
        gb.copy_bytes_to(W_BUFFER, &[12, 12, 13, 12, 13, 0xFF]);
        let mut clock = WorkClock::new();
        let mut task = crate::exec::Task::new(async {
            zero_out_duplicates_in_list(&mut gb, &mut clock).await;
            Ok(())
        });
        while task.step() == crate::exec::Step::Running {}
        drop(task);
        let out: Vec<u8> = (0..6).map(|i| gb.r8(W_BUFFER + i)).collect();
        assert_eq!(out, [12, 0, 13, 0, 0, 0xFF]);
    }

    #[test]
    fn lista_miast_lotu_z_zawinieciem() {
        let mut gb = test_gb();
        // Odwiedzone: Pallet (0), Viridian (1), Cerulean (3).
        gb.wram.town_visited_flag = [0b0000_1011, 0];
        build_fly_locations_list(&mut gb);
        assert_eq!(gb.r8(W_FLY_ANIM_USING_COORD_LIST), 0xFF);
        assert_eq!(gb.r8(W_FLY_LOCATIONS_LIST + 2), NOT_VISITED);
        assert_eq!(gb.r8(W_FLY_LOCATIONS_LIST + 11), 0xFF);
        assert_eq!(next_fly_location(&gb, 1, true), 3);
        assert_eq!(next_fly_location(&gb, 3, true), 0);
        assert_eq!(next_fly_location(&gb, 0, false), 3);
        assert_eq!(next_fly_location(&gb, 3, false), 1);
    }
}
