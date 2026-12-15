//! Narzędzia testowe hosta — **nie pochodzą z ROM-u** (odpowiednik teleportu PyRed).

use crate::data::{GameData, MapData};
use crate::home::fade::load_gb_pal;
use crate::home::overworld::event_displacement;
use crate::home::overworld_maps::{load_map_data_lcd_off, load_player_sprite_graphics_now};
use crate::hw::{BIT_FAST_TEXT_DELAY, BIT_STANDING_ON_DOOR, TEXT_DELAY_MEDIUM, sprite1, sprite2};
use crate::mem::Gb;

/// Błąd narzędzia [`place_player`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceError {
    /// W danych nie ma mapy o tej etykiecie.
    UnknownMap(String),
    /// Pozycja leży poza mapą (w krokach 16×16: X < 2 × szerokość, Y < 2 × wysokość).
    OutsideMap,
}

impl std::fmt::Display for PlaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownMap(label) => write!(f, "nie ma mapy {}", label.escape_debug()),
            Self::OutsideMap => write!(f, "pozycja poza mapą"),
        }
    }
}

impl std::error::Error for PlaceError {}

/// Stan nowej gry, zanim jest intro (R7): opcje z `InitOptions`, imiona `RED`/`BLUE` (pierwsze z
/// `DefaultNamesPlayerList`/`DefaultNamesRivalList`) i flagi obiektów przełączanych
/// (`InitializeToggleableObjectsFlags`).
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `InitOptions` (`wLetterPrintingDelayFlags = 1 << BIT_FAST_TEXT_DELAY`,
/// `wOptions = TEXT_DELAY_MEDIUM`); imiona — `engine/movie/oak_speech/oak_speech2.asm`.
///
/// # Uproszczenia
/// Narzędzie hosta: imiona wybiera się w intro (R7), tu od razu domyślne.
pub fn init_new_game(gb: &mut Gb) {
    crate::engine::overworld::toggleable_objects::initialize_toggleable_objects_flags(gb);
    gb.wram.letter_printing_delay_flags = 1 << BIT_FAST_TEXT_DELAY;
    gb.wram.options = TEXT_DELAY_MEDIUM;
    for (target, name) in [
        (&mut gb.wram.player_name, "RED"),
        (&mut gb.wram.rival_name, "BLUE"),
    ] {
        let bytes = gb.data.text.encode(name).unwrap_or_default();
        *target = [0x50; 11];
        for (slot, byte) in target.iter_mut().zip(bytes) {
            *slot = byte;
        }
    }
}

/// Stawia gracza na mapie `label` w polu (`x`, `y`) i wczytuje mapę jak po wejściu, bez ściemniania.
///
/// Ustawia `wCurMap`, `wXCoord`, `wYCoord`, `wX/YBlockCoord` i `wCurrentTileBlockMapViewPointer` (jak
/// `LoadDestinationWarpPosition` i dane `warp_event`), `wDestinationWarpID = $FF`, potem `LoadMapData` (nagłówek,
/// warpy, połączenia, bloki, widok, `vBGMap0`, grafika gracza), dane sprite'a gracza (`ResetPlayerSpriteData`:
/// obraz 1, pozycja $3C/$40) i `LoadGBPal`.
///
/// # Uproszczenia
/// To narzędzie hosta (odpowiednik teleportu PyRed): bez ściemniania, bez klatek wczytywania, bez NPC i skryptów
/// mapy; stan gry poza mapą i pozycją zostaje.
///
/// # Errors
/// [`PlaceError`], gdy nie ma mapy albo pozycja jest poza nią.
pub fn place_player(gb: &mut Gb, label: &str, x: u8, y: u8) -> Result<(), PlaceError> {
    let map = gb
        .data
        .map_by_label(label)
        .ok_or_else(|| PlaceError::UnknownMap(label.to_owned()))?;
    if u16::from(x) >= u16::from(map.width) * 2 || u16::from(y) >= u16::from(map.height) * 2 {
        return Err(PlaceError::OutsideMap);
    }
    let (id, width) = (map.id, map.width);
    let w = &mut gb.wram;
    w.cur_map = id;
    w.x_coord = x;
    w.y_coord = y;
    w.x_block_coord = x & 1;
    w.y_block_coord = y & 1;
    w.current_tile_block_map_view_pointer = event_displacement(width, x, y);
    w.destination_warp_id = 0xFF;
    w.sprite_state_data1[..16].fill(0);
    w.sprite_state_data2[..16].fill(0);
    w.set_spr1(sprite1::PICTURE_ID, 1);
    w.set_spr2(sprite2::IMAGE_BASE_OFFSET, 1);
    w.set_spr1(sprite1::Y_PIXELS, 0x3C);
    w.set_spr1(sprite1::X_PIXELS, 0x40);
    load_map_data_lcd_off(gb);
    gb.io.lcdc |= crate::hw::LCDC_ON; // po `LoadMapData` LCD jest włączony
    load_player_sprite_graphics_now(gb);
    load_gb_pal(gb);
    Ok(())
}

/// Teleport na warp `warp` (od 0) mapy `label` z `wLastMap = last_map` — punkt wejścia LOKACJI.
///
/// Gracz staje na polu warpu z `BIT_STANDING_ON_DOOR` (jak po przejściu przez drzwi: jeśli to drzwi, gra wykona krok
/// wyjścia), a wyjścia `LAST_MAP` prowadzą na `last_map`.
///
/// # Errors
/// [`PlaceError`], gdy nie ma mapy albo warpu.
pub fn place_player_on_warp(
    gb: &mut Gb,
    label: &str,
    warp: usize,
    last_map: Option<u8>,
) -> Result<(), PlaceError> {
    let target = gb
        .data
        .map_by_label(label)
        .ok_or_else(|| PlaceError::UnknownMap(label.to_owned()))?
        .warps
        .get(warp)
        .copied()
        .ok_or(PlaceError::OutsideMap)?;
    let [y, x, ..] = target;
    place_player(gb, label, x, y)?;
    if let Some(last) = last_map {
        gb.wram.last_map = last;
    }
    gb.wram.movement_flags |= 1 << BIT_STANDING_ON_DOOR;
    Ok(())
}

/// Miejsce z listy LOKACJI launchera (narzędzie hosta, nie z ROM-u).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    /// Mapa zewnętrzna, z której się wchodzi (np. `PalletTown`); pusta dla map bez wejścia ze świata.
    pub group: String,
    /// Etykieta mapy docelowej.
    pub label: String,
    /// Numer warpu wejściowego (od 0) w mapie docelowej; `None` = mapa zewnętrzna (start z [`outdoor_start`]).
    pub warp: Option<usize>,
    /// `wLastMap` przy wejściu (dokąd prowadzą wyjścia `LAST_MAP`).
    pub last_map: Option<u8>,
    /// Głębokość: 0 = mapa zewnętrzna, 1 = budynek, 2 = piętro wyżej…
    pub depth: u8,
}

/// Czy mapa jest „zewnętrzna” (`CheckIfInOutsideMap`: tileset `OVERWORLD` albo `PLATEAU`).
fn is_outside(data: &GameData, map: &MapData) -> bool {
    map.tileset == 0 || data.tileset(map.tileset).is_some_and(|t| t.name == "Plateau")
}

/// Lista LOKACJI z grafu warpów: każda mapa zewnętrzna, a pod nią w głąb budynki i piętra, do których prowadzą jej
/// warpy (jak `pyred/locations.py`); na końcu mapy z warpami, do których nie prowadzi żaden zwykły warp.
#[must_use]
pub fn locations(data: &GameData) -> Vec<Location> {
    let mut seen: std::collections::HashSet<u8> = data
        .maps
        .iter()
        .filter(|m| is_outside(data, m))
        .map(|m| m.id)
        .collect();
    let mut result = Vec::new();
    for outdoor in data.maps.iter().filter(|m| is_outside(data, m)) {
        result.push(Location {
            group: outdoor.label.clone(),
            label: outdoor.label.clone(),
            warp: None,
            last_map: None,
            depth: 0,
        });
        visit(data, outdoor, outdoor, 1, &mut seen, &mut result);
    }
    for map in &data.maps {
        if !seen.contains(&map.id) && !map.warps.is_empty() {
            result.push(Location {
                group: String::new(),
                label: map.label.clone(),
                warp: Some(0),
                last_map: None,
                depth: 1,
            });
        }
    }
    result
}

/// Przejście w głąb po warpach mapy `current` (piętra tuż pod swoim budynkiem); głębokość ograniczona do 16.
fn visit(
    data: &GameData,
    outdoor: &MapData,
    current: &MapData,
    depth: u8,
    seen: &mut std::collections::HashSet<u8>,
    result: &mut Vec<Location>,
) {
    if depth > 16 {
        return;
    }
    for &[_, _, dest_warp, dest_map] in &current.warps {
        if dest_map == crate::hw::LAST_MAP || !seen.insert(dest_map) {
            continue;
        }
        let Some(dest) = data.map(dest_map) else { continue };
        result.push(Location {
            group: outdoor.label.clone(),
            label: dest.label.clone(),
            warp: Some(usize::from(dest_warp)),
            last_map: Some(outdoor.id),
            depth,
        });
        visit(data, outdoor, dest, depth.saturating_add(1), seen, result);
    }
}

/// Start na mapie zewnętrznej: punkt lądowania lotu (`FlyWarpDataPtr`), inaczej pierwszy warp, inaczej przechodnie
/// pole najbliżej środka mapy.
#[must_use]
pub fn outdoor_start(data: &GameData, map: &MapData) -> Option<(u8, u8)> {
    if let Some(&(_, x, y)) = data.overworld.fly_warps.iter().find(|(id, ..)| *id == map.id) {
        return Some((x, y));
    }
    if let Some(&[y, x, ..]) = map.warps.first() {
        return Some((x, y));
    }
    let tileset = data.tileset(map.tileset)?;
    let (w, h) = (i32::from(map.width) * 2, i32::from(map.height) * 2);
    let mut steps: Vec<(i32, i32)> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).collect();
    steps.sort_by_key(|(x, y)| (x - w / 2).pow(2) + (y - h / 2).pow(2));
    steps.into_iter().find_map(|(x, y)| {
        let (ux, uy) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        let block = *map.blocks.get((uy / 2) * usize::from(map.width) + ux / 2)?;
        // kafelek „stania” = lewy dolny kafelek pola 2×2 (jak CheckTilePassable dla kafelka (8, 9))
        let tile = *tileset
            .blocks
            .get(usize::from(block))?
            .get(((uy % 2) * 2 + 1) * 4 + (ux % 2) * 2)?;
        tileset
            .collision
            .contains(&tile)
            .then(|| (u8::try_from(x).ok(), u8::try_from(y).ok()))
            .and_then(|(x, y)| Some((x?, y?)))
    })
}

/// Pola trawy mapy `map` (współrzędne kroków X, Y): kafelek prawy dolny kwadratu 2×2 gracza = trawa tilesetu
/// (jak kafelek (9, 9) ekranu w `TryDoWildEncounter`), w kolejności wierszy.
///
/// # Uproszczenia
/// Narzędzie hosta (#18 „Następny dziki”, `docs/DECYZJE-MENU.md`); nie sprawdza przejezdności.
#[must_use]
pub fn grass_positions(data: &GameData, map: &MapData) -> Vec<(u8, u8)> {
    let Some(tileset) = data.tilesets.get(usize::from(map.tileset)) else {
        return Vec::new();
    };
    let Some(grass) = tileset.grass_tile else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for y in 0..map.height.saturating_mul(2) {
        for x in 0..map.width.saturating_mul(2) {
            let block = map
                .blocks
                .get(usize::from(y / 2) * usize::from(map.width) + usize::from(x / 2))
                .and_then(|b| tileset.blocks.get(usize::from(*b)));
            let tile = block.and_then(|b| b.get(usize::from(y % 2 * 2 + 1) * 4 + usize::from(x % 2 * 2 + 1)));
            if tile == Some(&grass) {
                out.push((x, y));
            }
        }
    }
    out
}

/// #18 Następny dziki: gracz staje na następnym (po bieżącej pozycji, w kółko) polu trawy bieżącej mapy; komunikat
/// w konsoli, gdy mapa nie ma trawy.
///
/// # Uproszczenia
/// Narzędzie hosta: [`place_player`] bez ściemniania (jak teleport PyRed), stan gry zostaje.
pub fn next_grass(gb: &mut Gb) {
    let data = gb.data.clone();
    let Some(map) = data.map(gb.wram.cur_map) else {
        return;
    };
    let fields = grass_positions(&data, map);
    if fields.is_empty() {
        gb.port.log("Na tej mapie nie ma trawy.");
        return;
    }
    let here = (gb.wram.y_coord, gb.wram.x_coord);
    let (x, y) = fields
        .iter()
        .copied()
        .find(|&(x, y)| (y, x) > here)
        .or_else(|| fields.first().copied())
        .unwrap_or((0, 0));
    if place_player(gb, &map.label, x, y).is_ok() {
        gb.port.log(&format!("[TRAWA] {} ({x}, {y})", map.label));
    }
}

/// Czy pole (`x`, `y`) mapy `map` jest przejezdne: lewy dolny kafelek pola 2×2 na liście kolizji tilesetu (jak
/// `CheckTilePassable` dla kafelka (8, 9)).
#[must_use]
pub fn passable(data: &GameData, map: &MapData, x: u8, y: u8) -> bool {
    if x >= map.width.saturating_mul(2) || y >= map.height.saturating_mul(2) {
        return false;
    }
    let Some(tileset) = data.tileset(map.tileset) else {
        return false;
    };
    map.blocks
        .get(usize::from(y / 2) * usize::from(map.width) + usize::from(x / 2))
        .and_then(|b| tileset.blocks.get(usize::from(*b)))
        .and_then(|b| b.get(usize::from(y % 2 * 2 + 1) * 4 + usize::from(x % 2 * 2)))
        .is_some_and(|tile| tileset.collision.contains(tile))
}

/// Pole przed trenerem i kierunek gracza (`PLAYER_DIR_*`, twarzą do trenera).
pub type TrainerTarget = (u8, u8, u8);

/// Pola przed niepokonanymi trenerami bieżącej mapy (ETAP R25, #17+ „Następny przeciwnik”): w kierunku, w którym
/// trener patrzy (pole w jego zasięgu wzroku — trener zaczepia gracza od razu), a gdy tam nie da się stanąć —
/// pierwsze przejezdne pole obok (w dół, w górę, w lewo, w prawo; wtedy rozmowa przez A). Kolejność nagłówków;
/// pusto, gdy mapa nie ma przeniesionego skryptu trenerów.
///
/// # Uproszczenia
/// Narzędzie hosta: pozycja trenera ze stanu sprite'a (`SPRITESTATEDATA2_MAPY/MAPX`), kierunek z bajtu ruchu 2
/// (`wMapSpriteData`) albo `SPRITESTATEDATA1_FACINGDIRECTION`; pomijany trener bez sprite'a (`PICTUREID` = 0).
#[must_use]
pub fn trainer_targets(gb: &Gb) -> Vec<TrainerTarget> {
    use crate::hw::{
        PLAYER_DIR_DOWN, PLAYER_DIR_LEFT, PLAYER_DIR_RIGHT, PLAYER_DIR_UP, SPRITE_FACING_DOWN,
        SPRITE_FACING_LEFT, SPRITE_FACING_UP,
    };
    let Some(map) = gb.data.map(gb.wram.cur_map) else {
        return Vec::new();
    };
    let Some(trainers) = map.trainers.as_ref().filter(|t| t.script_var.is_some()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for header in &trainers.headers {
        let byte = gb.r8(header.flag_byte.wrapping_add(u16::from(header.flag_bit >> 3)));
        if byte & (1 << (header.flag_bit & 7)) != 0 {
            continue; // pokonany
        }
        let offset = header.flag_bit.rotate_left(4);
        if header.flag_bit == 0 || header.flag_bit > 15 || gb.wram.spr1(offset | sprite1::PICTURE_ID) == 0 {
            continue;
        }
        let y = gb.wram.spr2(offset | sprite2::MAP_Y).wrapping_sub(4);
        let x = gb.wram.spr2(offset | sprite2::MAP_X).wrapping_sub(4);
        // (dx, dy, kierunek gracza) dla stron: dół, góra, lewo, prawo.
        let sides = [
            (0_i8, 1_i8, PLAYER_DIR_UP),
            (0, -1, PLAYER_DIR_DOWN),
            (-1, 0, PLAYER_DIR_RIGHT),
            (1, 0, PLAYER_DIR_LEFT),
        ];
        // Kierunek stały z `wMapSpriteData` (bajt ruchu 2: DOWN/UP/LEFT/RIGHT), inaczej bieżący kierunek sprite'a.
        let movement2 = gb
            .wram
            .map_sprite_data
            .get(usize::from(header.flag_bit - 1) * 2)
            .copied()
            .unwrap_or(0);
        let facing = match movement2 {
            crate::hw::MOVE_DOWN => 0,
            crate::hw::MOVE_UP => 1,
            crate::hw::MOVE_LEFT => 2,
            crate::hw::MOVE_RIGHT => 3,
            _ => match gb.wram.spr1(offset | sprite1::FACING_DIRECTION) {
                SPRITE_FACING_DOWN => 0,
                SPRITE_FACING_UP => 1,
                SPRITE_FACING_LEFT => 2,
                _ => 3,
            },
        };
        let order = std::iter::once(facing).chain((0..4).filter(|&s| s != facing));
        let target = order.filter_map(|s| sides.get(s)).find_map(|&(dx, dy, dir)| {
            let tx = x.checked_add_signed(dx)?;
            let ty = y.checked_add_signed(dy)?;
            passable(&gb.data, map, tx, ty).then_some((tx, ty, dir))
        });
        out.extend(target);
    }
    out
}

/// #17+ Następny przeciwnik: gracz staje przed kolejnym (po bieżącej pozycji, w kółko) niepokonanym trenerem
/// bieżącej mapy, twarzą do niego; gdy takiego nie ma — tylko komunikat w konsoli, bez teleportu poza mapę.
///
/// # Uproszczenia
/// Narzędzie hosta (`docs/DECYZJE-MENU.md` #17): [`place_player`] bez ściemniania, jak „Następny dziki”.
pub fn next_trainer(gb: &mut Gb) {
    let targets = trainer_targets(gb);
    let Some(map) = gb.data.map(gb.wram.cur_map).map(|m| m.label.clone()) else {
        return;
    };
    if targets.is_empty() {
        gb.port.log("Na tej mapie nie ma już niepokonanych trenerów.");
        return;
    }
    let here = (gb.wram.y_coord, gb.wram.x_coord);
    let mut sorted = targets;
    sorted.sort_by_key(|&(x, y, _)| (y, x));
    let (x, y, dir) = sorted
        .iter()
        .copied()
        .find(|&(x, y, _)| (y, x) > here)
        .or_else(|| sorted.first().copied())
        .unwrap_or((0, 0, 0));
    if place_player(gb, &map, x, y).is_ok() {
        let facing = match dir {
            crate::hw::PLAYER_DIR_UP => crate::hw::SPRITE_FACING_UP,
            crate::hw::PLAYER_DIR_LEFT => crate::hw::SPRITE_FACING_LEFT,
            crate::hw::PLAYER_DIR_RIGHT => crate::hw::SPRITE_FACING_RIGHT,
            _ => crate::hw::SPRITE_FACING_DOWN,
        };
        gb.wram.set_spr1(sprite1::FACING_DIRECTION, facing);
        gb.wram.player_direction = dir;
        gb.wram.player_moving_direction = dir;
        gb.wram.player_last_stop_direction = dir;
        gb.port.log(&format!("[TRENER] {map} ({x}, {y})"));
    }
}

/// #16 Dzika walka: spotkanie z Pokémonem z losowego slotu (`WildMonEncounterSlotChances`) trawy — albo wody, gdy
/// mapa nie ma trawy — bieżącej mapy; `false` z komunikatem, gdy mapa nie ma dzikich Pokémonów albo drużyna jest pusta.
///
/// # Uproszczenia
/// Narzędzie hosta (`docs/DECYZJE-MENU.md` #16): pomija częstość spotkań i rodzaj kafelka z `TryDoWildEncounter`,
/// slot losuje `Random`.
pub fn force_wild_encounter(gb: &mut Gb) -> bool {
    use crate::ram::{
        W_CUR_ENEMY_LEVEL, W_CUR_PARTY_SPECIES, W_ENEMY_MON_SPECIES2, W_GRASS_MONS, W_GRASS_RATE,
        W_WATER_MONS, W_WATER_RATE,
    };
    if gb.wram.party_count == 0 {
        gb.port.log("Dzika walka: drużyna jest pusta.");
        return false;
    }
    let table = if gb.r8(W_GRASS_RATE) != 0 {
        W_GRASS_MONS
    } else if gb.r8(W_WATER_RATE) != 0 {
        W_WATER_MONS
    } else {
        gb.port.log("Na tej mapie nie ma dzikich Pokémonów.");
        return false;
    };
    let b = crate::home::random::random(gb, false);
    let slot = gb
        .data
        .battle
        .slot_chances
        .iter()
        .find(|[chance, _]| *chance >= b)
        .map_or(0, |[_, slot]| *slot);
    let at = table.wrapping_add(u16::from(slot));
    let (level, species) = (gb.r8(at), gb.r8(at.wrapping_add(1)));
    gb.w8(W_CUR_ENEMY_LEVEL, level);
    gb.w8(W_CUR_PARTY_SPECIES, species);
    gb.w8(W_ENEMY_MON_SPECIES2, species);
    true
}

/// Bloki WRAM zapisywane w SRAM przez `SaveGameData`: (adres WRAM, adres SRAM, długość).
const SAVE_BLOCKS: [(u16, u16, u16); 5] = {
    use crate::engine::menus::save::{
        NAME_LENGTH, S_CUR_BOX_DATA, S_GAME_DATA, S_MAIN_DATA, S_PARTY_DATA, S_SPRITE_DATA, W_BOX_DATA_END,
        W_BOX_DATA_START, W_MAIN_DATA_END, W_MAIN_DATA_START, W_PARTY_DATA_START, W_PLAYER_NAME,
        W_SPRITE_DATA_END, W_SPRITE_DATA_START,
    };
    [
        (W_PLAYER_NAME, S_GAME_DATA, NAME_LENGTH),
        (
            W_MAIN_DATA_START,
            S_MAIN_DATA,
            W_MAIN_DATA_END - W_MAIN_DATA_START,
        ),
        (
            W_SPRITE_DATA_START,
            S_SPRITE_DATA,
            W_SPRITE_DATA_END - W_SPRITE_DATA_START,
        ),
        (
            W_PARTY_DATA_START,
            S_PARTY_DATA,
            W_MAIN_DATA_START - W_PARTY_DATA_START,
        ),
        (
            W_BOX_DATA_START,
            S_CUR_BOX_DATA,
            W_BOX_DATA_END - W_BOX_DATA_START,
        ),
    ]
};

/// `wRivalName`.
const W_RIVAL_NAME: u16 = 0xD34A;
/// `wPlayerMoney` (3 bajty BCD).
const W_PLAYER_MONEY: u16 = 0xD347;

/// Migawka działającej gry w układzie pliku `.sav` (edytor save'ów launchera, źródło „Gra na żywo”, ETAP R31):
/// bloki WRAM jak w `SaveGameData`, `hTileAnimations` i suma kontrolna; pozostałe bajty z SRAM gry.
///
/// # Źródło asm
/// `engine/menus/save.asm` → `SaveMainData`, `SaveCurrentBoxData`, `SavePartyAndDexData` (te same bloki), bez pracy
/// rozłożonej na klatki i bez zmiany SRAM gry.
///
/// # Uproszczenia
/// Narzędzie hosta spoza ROM-u: liczone od razu, w jednej klatce.
#[must_use]
pub fn editor_snapshot(gb: &Gb) -> Vec<u8> {
    use crate::engine::menus::save::{
        S_MAIN_DATA_CHECK_SUM, S_TILE_ANIMATIONS, SRAM_SIZE, game_data_check_sum, sram_index,
    };
    let mut sram = gb.sram.clone();
    sram.resize(SRAM_SIZE, 0);
    for (wram, at, len) in SAVE_BLOCKS {
        for i in 0..len {
            if let Some(slot) = sram.get_mut(sram_index(at + i)) {
                *slot = gb.r8(wram + i);
            }
        }
    }
    let animations = Gb::address_of("hTileAnimations").map_or(0, |a| gb.r8(a));
    if let Some(slot) = sram.get_mut(sram_index(S_TILE_ANIMATIONS)) {
        *slot = animations;
    }
    let sum = game_data_check_sum(&sram).unwrap_or(0);
    if let Some(slot) = sram.get_mut(sram_index(S_MAIN_DATA_CHECK_SUM)) {
        *slot = sum;
    }
    sram
}

/// Zapisuje w działającej grze pola edytora save'ów z obrazu SRAM (ETAP R31): imię gracza, imię rywala,
/// pieniądze i cały blok drużyny (`wPartyDataStart`…`wPartyDataEnd`).
///
/// # Uproszczenia
/// Narzędzie hosta spoza ROM-u (zmiana od razu, gdy gracz stoi na mapie — jak „Gra na żywo” w PyRed).
///
/// # Errors
/// Opis pierwszego złego pola (zły rozmiar, imię bez `@`, drużyna poza zakresem) — wtedy WRAM bez zmian.
pub fn editor_apply(gb: &mut Gb, sram: &[u8]) -> Result<(), &'static str> {
    use crate::engine::menus::save::{
        NAME_LENGTH, S_GAME_DATA, S_MAIN_DATA, S_PARTY_DATA, SRAM_SIZE, W_MAIN_DATA_START,
        W_PARTY_DATA_START, W_PLAYER_NAME, sram_index,
    };
    if sram.len() != SRAM_SIZE {
        return Err("zły rozmiar obrazu SRAM");
    }
    let byte = |at: u16| sram.get(sram_index(at)).copied().unwrap_or(0);
    let main = |w: u16| S_MAIN_DATA + (w - W_MAIN_DATA_START);
    let party = |w: u16| S_PARTY_DATA + (w - W_PARTY_DATA_START);
    let named = |at: u16| (0..NAME_LENGTH).any(|i| byte(at + i) == crate::hw::ch::TERMINATOR);
    if !named(S_GAME_DATA) || !named(main(W_RIVAL_NAME)) {
        return Err("imię bez znaku końca");
    }
    let count = byte(party(W_PARTY_DATA_START));
    if count > 6 || byte(party(W_PARTY_DATA_START + 1 + u16::from(count))) != 0xFF {
        return Err("liczba Pokémonów w drużynie poza zakresem");
    }
    for i in 0..u16::from(count) {
        let species = byte(party(W_PARTY_DATA_START + 1 + i));
        let level = byte(party(0xD16B) + i * 44 + 33);
        if species == 0 || species > 190 || !(1..=100).contains(&level) {
            return Err("gatunek albo poziom poza zakresem");
        }
    }
    let blocks = [
        (W_PLAYER_NAME, S_GAME_DATA, NAME_LENGTH),
        (W_RIVAL_NAME, main(W_RIVAL_NAME), NAME_LENGTH),
        (W_PLAYER_MONEY, main(W_PLAYER_MONEY), 3),
        (
            W_PARTY_DATA_START,
            S_PARTY_DATA,
            W_MAIN_DATA_START - W_PARTY_DATA_START,
        ),
    ];
    for (wram, at, len) in blocks {
        for i in 0..len {
            gb.w8(wram + i, byte(at + i));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::menus::save::{
        S_GAME_DATA, S_MAIN_DATA, S_MAIN_DATA_CHECK_SUM, S_PARTY_DATA, W_MAIN_DATA_START,
        game_data_check_sum, sram_index,
    };
    use crate::mem::{DivModel, tests::test_data};
    use std::rc::Rc;

    /// Gra z imieniem „AB”, rywalem „C”, 1234 ¥ i jednym Pokémonem poz. 5.
    fn gra() -> Gb {
        let mut gb = Gb::after_init(Rc::default(), Rc::new(test_data()), DivModel::default());
        for (i, b) in [0x80_u8, 0x81, 0x50].into_iter().enumerate() {
            gb.w8(0xD158 + u16::try_from(i).unwrap(), b);
        }
        gb.w8(W_RIVAL_NAME, 0x82);
        gb.w8(W_RIVAL_NAME + 1, 0x50);
        gb.w8(W_PLAYER_MONEY + 1, 0x12);
        gb.w8(W_PLAYER_MONEY + 2, 0x34);
        gb.w8(0xD163, 1); // wPartyCount
        gb.w8(0xD164, 0xB0);
        gb.w8(0xD165, 0xFF);
        gb.w8(0xD16B + 33, 5);
        gb
    }

    #[test]
    fn migawka_w_ukladzie_sram_bez_zmiany_gry() {
        let gb = gra();
        let sram_gry = gb.sram.clone();
        let migawka = editor_snapshot(&gb);
        assert_eq!(gb.sram, sram_gry, "migawka nie zmienia SRAM gry");
        assert_eq!(
            migawka[sram_index(S_GAME_DATA)..sram_index(S_GAME_DATA) + 3],
            [0x80, 0x81, 0x50]
        );
        let main = |w: u16| sram_index(S_MAIN_DATA + (w - W_MAIN_DATA_START));
        assert_eq!(migawka[main(W_PLAYER_MONEY) + 2], 0x34);
        assert_eq!(migawka[sram_index(S_PARTY_DATA) + 1], 0xB0);
        assert_eq!(
            game_data_check_sum(&migawka),
            Some(migawka[sram_index(S_MAIN_DATA_CHECK_SUM)])
        );
    }

    #[test]
    fn zapis_pol_edytora_do_wram() {
        let mut gb = gra();
        let mut obraz = editor_snapshot(&gb);
        let main = |w: u16| sram_index(S_MAIN_DATA + (w - W_MAIN_DATA_START));
        obraz[sram_index(S_GAME_DATA)] = 0x83;
        obraz[main(W_PLAYER_MONEY)] = 0x99;
        obraz[sram_index(S_PARTY_DATA) + (0xD16B - 0xD163) + 33] = 50;
        // Pole spoza edytora (wCurMap) nie trafia do gry.
        obraz[main(0xD35E)] = 7;
        editor_apply(&mut gb, &obraz).unwrap();
        assert_eq!(
            (gb.r8(0xD158), gb.r8(W_PLAYER_MONEY), gb.r8(0xD16B + 33)),
            (0x83, 0x99, 50)
        );
        assert_eq!(gb.r8(0xD35E), 0);
        // Złe obrazy: WRAM bez zmian.
        let przed = editor_snapshot(&gb);
        let mut zly = obraz.clone();
        zly[sram_index(S_PARTY_DATA)] = 7; // wPartyCount > 6
        assert!(editor_apply(&mut gb, &zly).is_err());
        let mut bez_konca = obraz.clone();
        bez_konca[sram_index(S_GAME_DATA)..sram_index(S_GAME_DATA) + 11].fill(0x80);
        assert!(editor_apply(&mut gb, &bez_konca).is_err());
        let mut poziom = obraz;
        poziom[sram_index(S_PARTY_DATA) + (0xD16B - 0xD163) + 33] = 0;
        assert!(editor_apply(&mut gb, &poziom).is_err());
        assert!(editor_apply(&mut gb, &[0; 10]).is_err());
        assert_eq!(editor_snapshot(&gb), przed);
    }
}
