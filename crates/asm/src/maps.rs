//! Mapy i tilesety z pokered.
//!
//! Źródła: `data/maps/map_header_pointers.asm` (kolejność map), `data/maps/headers/<Mapa>.asm` (`map_header`),
//! `constants/map_constants.asm` (`map_const`: wymiary), `data/maps/objects/<Mapa>.asm` (blok obramowania),
//! `maps.asm` + `maps/*.blk` (bloki), `data/tilesets/tileset_headers.asm` (`tileset`), `gfx/tilesets.asm`
//! (`<Nazwa>_GFX`, `<Nazwa>_Block`), `gfx/tilesets/*.png`, `gfx/blocksets/*.bst`.

use std::collections::HashMap;

use rustred_core::data::{ConnectionDirection, MapConnection, MapData, TilesetData};

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::fs::{FileKind, PokeredDir};
use crate::image::decode_png;
use crate::text::{keyword, split_args, strip_comment};

/// Etykiety map z `MapHeaderPointers` (`dw PalletTown_h` → `PalletTown`) w kolejności numerów map.
#[must_use]
pub fn read_map_header_labels(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|raw| {
            let (word, args) = keyword(strip_comment(raw));
            (word == "dw")
                .then(|| args.strip_suffix("_h").map(str::to_owned))
                .flatten()
        })
        .collect()
}

/// `map_header PalletTown, PALLET_TOWN, OVERWORLD, …` → (etykieta, stała mapy, stała tilesetu).
///
/// # Errors
/// [`ErrorKind::Missing`], gdy w pliku nie ma `map_header` z co najmniej trzema argumentami.
pub fn read_map_header(text: &str) -> AsmResult<(String, String, String)> {
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        if word == "map_header"
            && let [label, map, tileset, ..] = split_args(args).as_slice()
        {
            return Ok(((*label).to_owned(), (*map).to_owned(), (*tileset).to_owned()));
        }
    }
    Err(ErrorKind::Missing("map_header".into()).into())
}

/// Połączenia map z nagłówka (`connection kierunek, Etykieta, STAŁA, przesunięcie`), policzone jak makro
/// `connection` w `macros/scripts/maps.asm` (`_src`, `_tgt`, `_blk`, `_map`, `_len`).
///
/// `current` = (szerokość, wysokość) bieżącej mapy (`CURRENT_MAP_WIDTH/HEIGHT`).
///
/// # Errors
/// Nieznany kierunek albo stała, przepełnienie, wynik poza zakresem bajtu/słowa.
pub fn read_connections(text: &str, consts: &Constants, current: (u8, u8)) -> AsmResult<Vec<MapConnection>> {
    let mut result = Vec::new();
    let (cur_w, cur_h) = (i32::from(current.0), i32::from(current.1));
    let overflow = || AsmError::from(ErrorKind::Invalid("connection: przepełnienie".into()));
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        if word != "connection" {
            continue;
        }
        let list = split_args(args);
        let [direction, _label, map_const, offset] = list.as_slice() else {
            return Err(ErrorKind::Invalid("connection: oczekiwano 4 argumentów".into()).into());
        };
        let map = consts.require(map_const)?;
        let width = consts.require(&format!("{map_const}_WIDTH"))?;
        let height = consts.require(&format!("{map_const}_HEIGHT"))?;
        let offset = consts.eval(offset)?;
        let mut src: i32 = 0;
        let mut tgt = offset.checked_add(3).ok_or_else(overflow)?;
        if tgt < 2 {
            src = tgt.checked_neg().ok_or_else(overflow)?;
            tgt = 0;
        }
        let Some((dir, blk, dest, len, y, x, win)) =
            macro_values(direction, (width, height), (cur_w, cur_h), (src, tgt), offset)?
        else {
            return Err(overflow());
        };
        let word = |v: Option<i32>| v.and_then(|v| u16::try_from(v).ok()).ok_or_else(overflow);
        let byte = |v: i32| u8::try_from(v).map_err(|_| overflow());
        result.push(MapConnection {
            direction: dir,
            map: byte(map)?,
            source: word(blk)?,
            dest: word(dest)?,
            // `db _len - _src` — makro odejmuje przesunięcie źródła (poprawka względem ETAPU R3)
            length: byte(len.checked_sub(src).ok_or_else(overflow)?)?,
            connected_width: byte(width)?,
            y_align: signed_byte(y.ok_or_else(overflow)?)?,
            x_align: signed_byte(x.ok_or_else(overflow)?)?,
            window: word(win)?,
        });
    }
    Ok(result)
}

/// Wartości makra `connection` dla kierunku: (kierunek, `_blk`, `_map`, `_len`, `_y`, `_x`, `_win`).
type MacroValues = (
    ConnectionDirection,
    Option<i32>,
    Option<i32>,
    i32,
    Option<i32>,
    Option<i32>,
    Option<i32>,
);

/// Liczy wartości makra `connection` (`macros/scripts/maps.asm`) dla jednego kierunku; `Ok(None)` przy przepełnieniu.
///
/// # Errors
/// Nieznany kierunek.
fn macro_values(
    direction: &str,
    (width, height): (i32, i32),
    (cur_w, cur_h): (i32, i32),
    (src, tgt): (i32, i32),
    offset: i32,
) -> AsmResult<Option<MacroValues>> {
    let inner = || -> Option<Option<MacroValues>> {
        let len_ns = cur_w
            .checked_add(3)
            .and_then(|v| v.checked_sub(offset))?
            .min(width);
        let len_we = cur_h
            .checked_add(3)
            .and_then(|v| v.checked_sub(offset))?
            .min(height);
        let stride = cur_w.checked_add(6)?;
        let minus_two = offset.checked_mul(-2)?;
        let width_plus_seven = width.checked_add(7)?;
        let values = match direction {
            "north" => (
                ConnectionDirection::North,
                width
                    .checked_mul(height.checked_sub(3)?)
                    .and_then(|v| v.checked_add(src)),
                Some(tgt),
                len_ns,
                height.checked_mul(2).and_then(|v| v.checked_sub(1)),
                Some(minus_two),
                width
                    .checked_add(6)
                    .and_then(|v| v.checked_mul(height))
                    .and_then(|v| v.checked_add(1)),
            ),
            "south" => (
                ConnectionDirection::South,
                Some(src),
                stride
                    .checked_mul(cur_h.checked_add(3)?)
                    .and_then(|v| v.checked_add(tgt)),
                len_ns,
                Some(0),
                Some(minus_two),
                Some(width_plus_seven),
            ),
            "west" => (
                ConnectionDirection::West,
                width
                    .checked_mul(src)
                    .and_then(|v| v.checked_add(width))
                    .and_then(|v| v.checked_sub(3)),
                stride.checked_mul(tgt),
                len_we,
                Some(minus_two),
                width.checked_mul(2).and_then(|v| v.checked_sub(1)),
                width
                    .checked_add(6)
                    .and_then(|v| v.checked_mul(2))
                    .and_then(|v| v.checked_sub(6)),
            ),
            "east" => (
                ConnectionDirection::East,
                width.checked_mul(src),
                stride
                    .checked_mul(tgt)
                    .and_then(|v| v.checked_add(cur_w))
                    .and_then(|v| v.checked_add(3)),
                len_we,
                Some(minus_two),
                Some(0),
                Some(width_plus_seven),
            ),
            _ => return None,
        };
        Some(Some(values))
    };
    match direction {
        "north" | "south" | "west" | "east" => Ok(inner().flatten()),
        other => Err(ErrorKind::Invalid(format!("connection: kierunek {other}")).into()),
    }
}

/// Bajt z wartości `db` (−128…255; ujemne w kodzie uzupełnień do dwóch, jak w RGBDS).
fn signed_byte(value: i32) -> AsmResult<u8> {
    if (-128..=255).contains(&value) {
        Ok(value.to_le_bytes().first().copied().unwrap_or(0))
    } else {
        Err(ErrorKind::Invalid(format!("db: {value} nie mieści się w bajcie")).into())
    }
}

/// Warpy z pliku obiektów mapy: `warp_event x, y, MAPA, numer` → `db y, x, numer − 1, MAPA` (makro `warp_event`).
///
/// # Errors
/// Zła liczba argumentów, nieznana stała, wartość spoza bajtu, więcej niż 32 warpy (`MAX_WARP_EVENTS`).
pub fn read_warps(text: &str, consts: &Constants) -> AsmResult<Vec<[u8; 4]>> {
    let mut result = Vec::new();
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        if word != "warp_event" {
            continue;
        }
        let list = split_args(args);
        let [x, y, map, id] = list.as_slice() else {
            return Err(ErrorKind::Invalid("warp_event: oczekiwano 4 argumentów".into()).into());
        };
        let id = consts
            .eval(id)?
            .checked_sub(1)
            .ok_or_else(|| AsmError::from(ErrorKind::Invalid("warp_event: numer".into())))?;
        result.push([
            signed_byte(consts.eval(y)?)?,
            signed_byte(consts.eval(x)?)?,
            signed_byte(id)?,
            signed_byte(consts.eval(map)?)?,
        ]);
        if result.len() > 32 {
            return Err(ErrorKind::Invalid("warp_event: więcej niż MAX_WARP_EVENTS".into()).into());
        }
    }
    Ok(result)
}

/// Blok obramowania: pierwsze `db` w pliku obiektów mapy (`db $b ; border block`).
///
/// # Errors
/// [`ErrorKind::Missing`] bez `db`; [`ErrorKind::Invalid`], gdy wartość nie mieści się w bajcie.
pub fn read_border_block(text: &str, consts: &Constants) -> AsmResult<u8> {
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        if word == "db" {
            let value = consts.eval(split_args(args).first().copied().unwrap_or(""))?;
            return u8::try_from(value)
                .map_err(|_| ErrorKind::Invalid(format!("blok obramowania {value}")).into());
        }
    }
    Err(ErrorKind::Missing("bloku obramowania (db)".into()).into())
}

/// Wszystkie `INCBIN` pliku w kolejności z ROM-u, z etykietami, które na nie wskazują.
///
/// Obsługuje kilka etykiet nad jedną daną (`RedsHouse1_GFX::` / `RedsHouse2_GFX:: INCBIN …`).
#[must_use]
pub fn read_incbins(text: &str) -> Vec<(Vec<String>, String)> {
    let mut result = Vec::new();
    let mut pending: Vec<String> = Vec::new();
    for raw in text.lines() {
        let mut rest = strip_comment(raw).trim();
        if let Some((label, after)) = rest.split_once(':')
            && !label.is_empty()
            && label
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
        {
            pending.push(label.to_owned());
            rest = after.trim_start_matches(':').trim();
        }
        if rest.is_empty() {
            continue;
        }
        let (word, args) = keyword(rest);
        if word.eq_ignore_ascii_case("INCBIN") {
            let file = args.trim().trim_matches('"').to_owned();
            result.push((std::mem::take(&mut pending), file));
        } else {
            pending.clear();
        }
    }
    result
}

/// Numer mapy (`wCurMap`) etykiety `label`: pozycja w `MapHeaderPointers`, bo gra szuka nagłówka po numerze.
///
/// Zwykle to stała z `map_header` (`header`). Gdy pod tym numerem w tabeli stoi inna mapa (nagłówek
/// `UndergroundPathRoute7Copy` używa stałej `UNDERGROUND_PATH_ROUTE_7` — tylko dla wymiarów), numerem jest pierwsza
/// pozycja etykiety w tabeli (`$4E`); bez tego dwie mapy miałyby ten sam numer (ETAP R34, LOKACJE 220 → 221).
fn map_number(labels: &[String], label: &str, header: u8) -> u8 {
    if labels.get(usize::from(header)).is_some_and(|l| l == label) {
        return header;
    }
    labels
        .iter()
        .position(|l| l == label)
        .and_then(|i| u8::try_from(i).ok())
        .unwrap_or(header)
}

/// Wczytuje wszystkie mapy z `MapHeaderPointers` (każda etykieta raz).
///
/// # Errors
/// Błąd odczytu lub parsowania z nazwą pliku; brak stałej mapy, wymiarów albo tilesetu.
pub fn load_maps(dir: &PokeredDir, consts: &Constants) -> AsmResult<Vec<MapData>> {
    let labels = read_map_header_labels(&dir.read_text("data/maps/map_header_pointers.asm", FileKind::Asm)?);
    let incbins = read_incbins(&dir.read_text("maps.asm", FileKind::Asm)?);
    let mut maps = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for label in labels.iter().cloned() {
        if !seen.insert(label.clone()) || !is_safe_name(&label) {
            continue;
        }
        let header_file = format!("data/maps/headers/{label}.asm");
        let header_text = dir.read_text(&header_file, FileKind::Asm)?;
        let (_, const_name, tileset_const) =
            read_map_header(&header_text).map_err(|e| e.in_file(&header_file))?;
        let byte = |name: &str| -> AsmResult<u8> {
            let value = consts.require(name)?;
            u8::try_from(value).map_err(|_| ErrorKind::Invalid(format!("{name} = {value}")).into())
        };
        let in_header = |e: AsmError| e.in_file(&header_file);
        let id = map_number(&labels, &label, byte(&const_name).map_err(in_header)?);
        let width = byte(&format!("{const_name}_WIDTH")).map_err(in_header)?;
        let height = byte(&format!("{const_name}_HEIGHT")).map_err(in_header)?;
        let tileset = byte(&tileset_const).map_err(in_header)?;
        let connections = read_connections(&header_text, consts, (width, height)).map_err(in_header)?;
        let objects_file = format!("data/maps/objects/{label}.asm");
        let objects_text = dir.read_text(&objects_file, FileKind::Asm)?;
        let border_block = read_border_block(&objects_text, consts).map_err(|e| e.in_file(&objects_file))?;
        let warps = read_warps(&objects_text, consts).map_err(|e| e.in_file(&objects_file))?;
        // `def_object_events` zapisuje liczbę `object_event` (wNumSprites).
        let object_count = u8::try_from(
            objects_text
                .lines()
                .filter(|l| keyword(strip_comment(l)).0 == "object_event")
                .count(),
        )
        .map_err(|_| {
            AsmError::from(ErrorKind::Invalid("za dużo object_event".into())).in_file(&objects_file)
        })?;
        let blocks = read_blocks(
            dir,
            &incbins,
            &label,
            usize::from(width).saturating_mul(usize::from(height)),
        )?;
        maps.push(MapData {
            label,
            const_name,
            id,
            width,
            height,
            tileset,
            border_block,
            blocks,
            connections,
            warps,
            object_count,
            texts: Vec::new(),
            texts2: Vec::new(),
            signs: Vec::new(),
            hidden_events: Vec::new(),
            objects: Vec::new(),
            trainers: None,
        });
    }
    Ok(maps)
}

/// Bloki mapy: `size` bajtów od pliku pod etykietą `<Mapa>_Blocks`; jeśli plik jest krótszy, dalsze bajty
/// pochodzą z kolejnych `INCBIN` w `maps.asm` — tak jak gra czyta ROM (np. `UndergroundPathNorthSouth`:
/// 92 bajty zamiast 96).
fn read_blocks(
    dir: &PokeredDir,
    incbins: &[(Vec<String>, String)],
    label: &str,
    size: usize,
) -> AsmResult<Vec<u8>> {
    let wanted = format!("{label}_Blocks");
    let start = incbins
        .iter()
        .position(|(labels, _)| labels.contains(&wanted))
        .ok_or_else(|| AsmError::new(ErrorKind::Missing(wanted.clone())).in_file("maps.asm"))?;
    let mut data = Vec::with_capacity(size);
    for (_, file) in incbins.iter().skip(start) {
        let bytes = dir.read(file, FileKind::Blocks)?;
        data.extend_from_slice(&bytes);
        if data.len() >= size {
            break;
        }
    }
    if data.len() < size {
        return Err(ErrorKind::Invalid(format!("{label}: za mało bloków ({} z {size})", data.len())).into());
    }
    data.truncate(size);
    Ok(data)
}

/// `tileset Overworld, -1, -1, -1, $52, TILEANIM_WATER_FLOWER` → (nazwa, kafelki lady, kafelek trawy, animacja).
type TilesetHeader = (String, Vec<u8>, Option<u8>, u8);

/// Nagłówki tilesetów z `Tilesets` w kolejności numerów.
///
/// # Errors
/// [`ErrorKind::Invalid`] przy złej liczbie argumentów albo wartościach spoza bajtu.
pub fn read_tileset_headers(text: &str, consts: &Constants) -> AsmResult<Vec<TilesetHeader>> {
    let mut result = Vec::new();
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        if word != "tileset" {
            continue;
        }
        let list = split_args(args);
        let [name, c1, c2, c3, grass, anim, ..] = list.as_slice() else {
            return Err(ErrorKind::Invalid("tileset: za mało argumentów".into()).into());
        };
        let optional = |text: &str| -> AsmResult<Option<u8>> {
            let value = consts.eval(text)?;
            if value == -1 {
                Ok(None)
            } else {
                u8::try_from(value)
                    .map(Some)
                    .map_err(|_| ErrorKind::Invalid(format!("tileset: {value}")).into())
            }
        };
        let counters = [c1, c2, c3]
            .iter()
            .map(|c| optional(c))
            .collect::<AsmResult<Vec<_>>>()?;
        result.push((
            (*name).to_owned(),
            counters.into_iter().flatten().collect(),
            optional(grass)?,
            u8::try_from(consts.eval(anim)?)
                .map_err(|_| AsmError::from(ErrorKind::Invalid(format!("tileset: {anim}"))))?,
        ));
    }
    Ok(result)
}

/// Wczytuje wszystkie tilesety: nagłówki, grafikę PNG i zestawy bloków.
///
/// # Errors
/// Błąd odczytu lub parsowania z nazwą pliku; brak `<Nazwa>_GFX` albo `<Nazwa>_Block` w `gfx/tilesets.asm`.
pub fn load_tilesets(dir: &PokeredDir, consts: &Constants) -> AsmResult<Vec<TilesetData>> {
    let headers_file = "data/tilesets/tileset_headers.asm";
    let headers = read_tileset_headers(&dir.read_text(headers_file, FileKind::Asm)?, consts)
        .map_err(|e| e.in_file(headers_file))?;
    let gfx: HashMap<String, String> = read_incbins(&dir.read_text("gfx/tilesets.asm", FileKind::Asm)?)
        .into_iter()
        .flat_map(|(labels, file)| labels.into_iter().map(move |l| (l, file.clone())))
        .collect();
    let coll_file = "data/tilesets/collision_tile_ids.asm";
    let coll_text = dir.read_text(coll_file, FileKind::Asm)?;
    let door_file = "data/tilesets/door_tile_ids.asm";
    let door_text = dir.read_text(door_file, FileKind::Asm)?;
    let door_table = crate::tables::read_pointer_table(&door_text, "DoorTileIDPointers", consts)
        .map_err(|e| e.in_file(door_file))?;
    let warp_file = "data/tilesets/warp_tile_ids.asm";
    let warp_text = dir.read_text(warp_file, FileKind::Asm)?;
    let warp_table = crate::tables::read_pointer_table(&warp_text, "WarpTileIDPointers", consts)
        .map_err(|e| e.in_file(warp_file))?;
    let makefile = dir.read_text("Makefile", FileKind::Asm)?;
    let rom = tileset_rom(dir, &makefile)?;
    let mut cache: HashMap<String, (Vec<rustred_core::data::Tile>, Vec<[u8; 16]>)> = HashMap::new();
    let mut result = Vec::new();
    for (name, counter_tiles, grass_tile, animations) in headers {
        // `tileset` (makro w tileset_headers.asm): `dw \1_Block, \1_GFX, \1_Coll`.
        let collision = crate::tables::read_terminated(&coll_text, &format!("{name}_Coll"), consts)
            .map_err(|e| e.in_file(coll_file))?;
        let tileset_id = i32::try_from(result.len()).unwrap_or(i32::MAX);
        // DoorTileIDPointers: `dbw TILESET, .Lista` (koniec listy = 0); tileset spoza tabeli nie ma drzwi.
        let door_tiles = match door_table.iter().find(|(key, _)| *key == Some(tileset_id)) {
            Some((_, target)) => crate::tables::read_list_at(&door_text, target, 0, consts)
                .map_err(|e| e.in_file(door_file))?,
            None => Vec::new(),
        };
        // WarpTileIDPointers: `dw .Lista` w kolejności tilesetów (koniec listy = -1).
        let warp_tiles = match warp_table.get(result.len()) {
            Some((_, target)) => crate::tables::read_list_at(&warp_text, target, 0xFF, consts)
                .map_err(|e| e.in_file(warp_file))?,
            None => Vec::new(),
        };
        let lookup = |suffix: &str| {
            gfx.get(&format!("{name}{suffix}")).cloned().ok_or_else(|| {
                AsmError::new(ErrorKind::Missing(format!("{name}{suffix}"))).in_file("gfx/tilesets.asm")
            })
        };
        let (gfx_file, block_file) = (lookup("_GFX")?, lookup("_Block")?);
        let key = format!("{gfx_file}|{block_file}");
        if !cache.contains_key(&key) {
            // W pokered pliki .2bpp powstają z .png przy budowaniu — czytamy źródłowe PNG.
            let png_file = gfx_file
                .strip_suffix(".2bpp")
                .map_or_else(|| gfx_file.clone(), |s| format!("{s}.png"));
            let bst = dir.read(&block_file, FileKind::Blocks)?;
            // Każdy blok to 16 numerów kafelków; niepełny ostatni blok (uszkodzony plik) jest pomijany.
            let mut blocks = bst.as_chunks::<16>().0.to_vec();
            // Numer bloku spoza blocksetu (np. poza mapą) czyta dalsze bajty ROM-u — jak `DrawTileBlock`.
            if let Some(bytes) = rom.get(&format!("{name}_Block")) {
                let rom_blocks = bytes.as_chunks::<16>().0;
                if rom_blocks.len() > blocks.len() {
                    blocks.extend_from_slice(rom_blocks.get(blocks.len()..).unwrap_or(&[]));
                }
            }
            // `LoadTilesetTilePatternData` kopiuje zawsze $600 bajtów od `_GFX` (96 kafelków): przy mniejszym
            // tilesecie dalsze kafelki to kolejne bajty sekcji (np. blockset `.bst`), jak w ROM-ie.
            let mut tiles = tileset_png_tiles(dir, &makefile, &png_file)?;
            if let Some(bytes) = rom.get(&format!("{name}_GFX")) {
                let rom_tiles = crate::image::tiles_from_2bpp(bytes);
                if rom_tiles.len() > tiles.len() {
                    tiles.extend_from_slice(rom_tiles.get(tiles.len()..).unwrap_or(&[]));
                }
            }
            cache.insert(key.clone(), (tiles, blocks));
        }
        let (tiles, blocks) = cache.get(&key).cloned().unwrap_or_default();
        result.push(TilesetData {
            name,
            tiles,
            blocks,
            grass_tile,
            counter_tiles,
            collision,
            door_tiles,
            warp_tiles,
            animations,
        });
    }
    Ok(result)
}

/// Liczba bajtów grafiki tilesetu kopiowana do VRAM (`LoadTilesetTilePatternData`, `ld bc, $600`).
const TILESET_GFX_BYTES: usize = 0x600;
/// Bajty od `_Block` osiągalne numerem bloku (256 bloków × 16 kafelków).
const TILESET_BLOCK_BYTES: usize = 256 * 16;

/// Bajty ROM-u od każdej etykiety `…_GFX` ($600 bajtów) i `…_Block` (4096 bajtów) w `gfx/tilesets.asm`, najwyżej do
/// końca sekcji: pliki `.2bpp`
/// odtworzone z PNG (jak `rgbgfx`), pozostałe (`.bst`) bez zmian, w kolejności z pliku.
fn tileset_rom(dir: &PokeredDir, makefile: &str) -> AsmResult<HashMap<String, Vec<u8>>> {
    let text = dir.read_text("gfx/tilesets.asm", FileKind::Asm)?;
    let mut out = HashMap::new();
    for chunk in text.split("\nSECTION") {
        let mut section: Vec<u8> = Vec::new();
        let mut labels: Vec<(String, usize)> = Vec::new();
        for (names, file) in read_incbins(chunk) {
            for name in names
                .into_iter()
                .filter(|n| n.ends_with("_GFX") || n.ends_with("_Block"))
            {
                labels.push((name, section.len()));
            }
            let bytes = match file.strip_suffix(".2bpp") {
                Some(stem) => {
                    crate::image::tiles_to_2bpp(&tileset_png_tiles(dir, makefile, &format!("{stem}.png"))?)
                }
                None => dir.read(&file, FileKind::Blocks)?,
            };
            section.extend(bytes);
        }
        for (name, start) in labels {
            let len = if name.ends_with("_Block") {
                TILESET_BLOCK_BYTES
            } else {
                TILESET_GFX_BYTES
            };
            let end = start.saturating_add(len).min(section.len());
            out.insert(name, section.get(start..end).unwrap_or(&[]).to_vec());
        }
    }
    Ok(out)
}

/// Kafelki grafiki z PNG po przekształceniach z `Makefile` (`gfx/tilesets/%.2bpp: tools/gfx += --trim-whitespace`,
/// `gfx/tilesets/<plik>.2bpp: tools/gfx += --preserve=…`) — tak jak w zbudowanym `.2bpp`.
fn tileset_png_tiles(
    dir: &PokeredDir,
    makefile: &str,
    png: &str,
) -> AsmResult<Vec<rustred_core::data::Tile>> {
    let tiles = decode_png(&dir.read(png, FileKind::Png)?)
        .map_err(|e| e.in_file(png))?
        .tiles();
    let target = png
        .strip_suffix(".png")
        .map_or_else(String::new, |s| format!("{s}.2bpp"));
    let generic = target
        .rsplit_once('/')
        .map_or_else(String::new, |(folder, _)| format!("{folder}/%.2bpp"));
    let (mut trim, mut preserve) = (false, Vec::new());
    for line in makefile.lines() {
        let Some((rule, options)) = line.split_once(':') else {
            continue;
        };
        if rule.trim() != target && rule.trim() != generic {
            continue;
        }
        let Some(options) = options.trim().strip_prefix("tools/gfx +=") else {
            continue;
        };
        for option in options.split_whitespace() {
            if option == "--trim-whitespace" {
                trim = true;
            } else if let Some(list) = option.strip_prefix("--preserve=") {
                for index in list.split(',') {
                    let value = index.strip_prefix("0x").map_or_else(
                        || index.parse::<usize>().ok(),
                        |hex| usize::from_str_radix(hex, 16).ok(),
                    );
                    preserve.push(value.ok_or_else(|| {
                        AsmError::new(ErrorKind::Invalid(format!("zła pozycja --preserve: {index}")))
                            .in_file("Makefile")
                    })?);
                }
            }
        }
    }
    Ok(if trim {
        crate::image::trim_whitespace_preserving(&tiles, &preserve)
    } else {
        tiles
    })
}

/// Czy nazwa z pliku pokered nadaje się do złożenia ścieżki (litery, cyfry, `_`) — bez `/`, `..` itp. (CWE-22).
fn is_safe_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn naglowki_i_etykiety() {
        assert_eq!(
            read_map_header_labels(
                "MapHeaderPointers::\n\ttable_width 2\n\tdw PalletTown_h\n\tdw Route1_h ; x\n"
            ),
            vec!["PalletTown", "Route1"]
        );
        let (label, map, tileset) =
            read_map_header("\tmap_header PalletTown, PALLET_TOWN, OVERWORLD, NORTH | SOUTH\n").unwrap();
        assert_eq!(
            (label.as_str(), map.as_str(), tileset.as_str()),
            ("PalletTown", "PALLET_TOWN", "OVERWORLD")
        );
        assert!(read_map_header("nic").is_err());
    }

    #[test]
    fn numer_mapy_z_pozycji_w_tabeli() {
        let labels: Vec<String> = ["A", "Pod7", "Pod7Kopia", "Lance", "Lance"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        assert_eq!(map_number(&labels, "Pod7", 1), 1);
        // Kopia z cudzą stałą w nagłówku dostaje własną pozycję.
        assert_eq!(map_number(&labels, "Pod7Kopia", 1), 2);
        // Etykieta kilka razy w tabeli: stała z nagłówka wygrywa, gdy wskazuje tę etykietę.
        assert_eq!(map_number(&labels, "Lance", 4), 4);
        // Brak w tabeli — stała z nagłówka.
        assert_eq!(map_number(&labels, "X", 7), 7);
    }

    #[test]
    fn incbin_z_kilkoma_etykietami() {
        let list = read_incbins(
            "Overworld_GFX::     INCBIN \"gfx/tilesets/overworld.2bpp\"\nRedsHouse1_GFX::\nRedsHouse2_GFX::    INCBIN \"a.2bpp\"\n\tINCBIN \"bez_etykiety.blk\"\n",
        );
        assert_eq!(
            list[0],
            (
                vec!["Overworld_GFX".to_owned()],
                "gfx/tilesets/overworld.2bpp".to_owned()
            )
        );
        assert_eq!(
            list[1].0,
            vec!["RedsHouse1_GFX".to_owned(), "RedsHouse2_GFX".to_owned()]
        );
        assert_eq!(list[2].0, Vec::<String>::new());
    }

    #[test]
    fn obramowanie_i_naglowki_tilesetow() {
        let mut consts = Constants::new();
        consts
            .read("DEF TILEANIM_NONE EQU 0\nDEF TILEANIM_WATER_FLOWER EQU 2\n")
            .unwrap();
        assert_eq!(
            read_border_block("PalletTown_Object:\n\tdb $b ; border block\n", &consts),
            Ok(0x0B)
        );
        let headers = read_tileset_headers("\ttileset Overworld,    -1, -1, -1, $52, TILEANIM_WATER_FLOWER\n\ttileset Mart, $18, $19, $1E, -1, TILEANIM_NONE\n", &consts).unwrap();
        assert_eq!(headers[0], ("Overworld".to_owned(), vec![], Some(0x52), 2));
        assert_eq!(headers[1], ("Mart".to_owned(), vec![0x18, 0x19, 0x1E], None, 0));
    }

    #[test]
    fn nazwy_niebezpieczne_dla_sciezek() {
        assert!(is_safe_name("PalletTown"));
        assert!(!is_safe_name("../etc"));
        assert!(!is_safe_name("a/b"));
        assert!(!is_safe_name(""));
    }

    proptest! {
        #[test]
        fn dowolny_tekst_nie_powoduje_paniki(text in "(?s).{0,300}") {
            let consts = Constants::new();
            let _ = read_map_header_labels(&text);
            let _ = read_map_header(&text);
            let _ = read_border_block(&text, &consts);
            let _ = read_incbins(&text);
            let _ = read_tileset_headers(&text, &consts);
        }
    }

    #[test]
    fn polaczenia_route1_jak_makro_connection() {
        let mut c = Constants::new();
        c.read("\tconst_def\n\tmap_const PALLET_TOWN, 10, 9\n\tmap_const VIRIDIAN_CITY, 20, 18\n")
            .unwrap();
        let text = "\tmap_header Route1, ROUTE_1, OVERWORLD, NORTH | SOUTH\n\
                    \tconnection north, ViridianCity, VIRIDIAN_CITY, -5\n\
                    \tconnection south, PalletTown, PALLET_TOWN, 0\n";
        let conns = read_connections(text, &c, (10, 18)).unwrap();
        assert_eq!(
            conns,
            vec![
                MapConnection {
                    direction: ConnectionDirection::North,
                    map: 1,
                    source: 302,
                    dest: 0,
                    length: 16,
                    connected_width: 20,
                    y_align: 35,
                    x_align: 10,
                    window: 26 * 18 + 1
                },
                MapConnection {
                    direction: ConnectionDirection::South,
                    map: 0,
                    source: 0,
                    dest: 339,
                    length: 10,
                    connected_width: 10,
                    y_align: 0,
                    x_align: 0,
                    window: 17
                },
            ]
        );
        assert!(read_connections("\tconnection up, A, PALLET_TOWN, 0\n", &c, (10, 18)).is_err());
    }

    #[test]
    fn warpy_jak_makro_warp_event() {
        let mut c = Constants::new();
        c.read("DEF LAST_MAP EQU $ff\nDEF REDS_HOUSE_2F EQU 38\n")
            .unwrap();
        let text = "\twarp_event  2,  7, LAST_MAP, 1\n\twarp_event  7,  1, REDS_HOUSE_2F, 1\n";
        assert_eq!(
            read_warps(text, &c).unwrap(),
            vec![[7, 2, 0, 0xFF], [1, 7, 0, 38]]
        );
        assert!(read_warps("\twarp_event 1, 2, X\n", &c).is_err());
    }
}
