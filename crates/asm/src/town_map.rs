//! Mapa regionu (ETAP R28): `gfx/town_map/town_map.rle` (`CompressedMap`), `gfx/town_map/town_map.png`
//! (`WorldMapTileGraphics`), `gfx/town_map/mon_nest_icon.png` (`MonNestIcon`), `data/maps/town_map_entries.asm`
//! (`ExternalMapEntries`, `InternalMapEntries`) i `data/maps/names.asm` (nazwy miejsc); od ETAPU R40 także
//! `gfx/town_map/town_map_cursor.png` (`TownMapCursor`) i `data/maps/town_map_order.asm` (`TownMapOrder`).

use std::collections::BTreeMap;

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::fs::{FileKind, PokeredDir};
use crate::image::decode_png;
use crate::text::{keyword, split_args, strip_comment};
use rustred_core::data::{Tile, TownMapData, TownMapEntry};

/// Największa długość `CompressedMap` w bajtach (w pokered 171).
const MAX_RLE: usize = 4096;
/// Największa liczba wpisów jednej tabeli mapy regionu.
const MAX_ENTRIES: usize = 256;
/// Największa liczba nazw w `data/maps/names.asm`.
const MAX_NAMES: usize = 1024;
/// Liczba kafelków `WorldMapTileGraphics` (obrazek 32 × 32).
const WORLD_MAP_TILES: usize = 16;
/// Liczba kafelków `TownMapCursor` (obrazek 16 × 16, ETAP R40).
const CURSOR_TILES: usize = 4;

/// Błąd danych z nazwą pliku.
fn invalid(file: &str, what: impl Into<String>) -> AsmError {
    AsmError::from(ErrorKind::Invalid(what.into())).in_file(file)
}

/// `CompressedMap` do bajtu 0 włącznie.
///
/// # Errors
/// Brak bajtu 0 w pierwszych 4096 bajtach.
pub fn read_compressed_map(bytes: &[u8]) -> AsmResult<Vec<u8>> {
    let end = bytes
        .iter()
        .take(MAX_RLE)
        .position(|&b| b == 0)
        .ok_or_else(|| AsmError::from(ErrorKind::Invalid("CompressedMap bez bajtu 0".into())))?;
    Ok(bytes.get(..=end).unwrap_or_default().to_vec())
}

/// Nazwy miejsc z linii `Etykieta: db "NAZWA@"` (bez `@`).
///
/// # Errors
/// Więcej niż 1024 nazwy albo napis bez `@` na końcu.
pub fn read_map_names(text: &str) -> AsmResult<BTreeMap<String, String>> {
    let mut names = BTreeMap::new();
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        let Some((label, rest)) = line.split_once(':') else {
            continue;
        };
        let (word, args) = keyword(rest.trim());
        if word != "db" {
            continue;
        }
        let quoted = args
            .trim()
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .and_then(|s| s.strip_suffix('@'))
            .ok_or_else(|| AsmError::from(ErrorKind::Invalid(format!("{label}: napis bez @"))))?;
        if names.len() >= MAX_NAMES {
            return Err(ErrorKind::Invalid("za dużo nazw map".into()).into());
        }
        names.insert(label.trim().to_owned(), quoted.to_owned());
    }
    Ok(names)
}

/// Liczba 0–15 (półbajt współrzędnej).
fn nibble(consts: &Constants, expr: &str) -> AsmResult<u8> {
    u8::try_from(consts.eval(expr)?)
        .ok()
        .filter(|&v| v < 16)
        .ok_or_else(|| ErrorKind::Invalid(format!("współrzędna poza 0–15: {expr}")).into())
}

/// Nazwa spod etykiety.
fn name(names: &BTreeMap<String, String>, label: &str) -> AsmResult<String> {
    names
        .get(label)
        .cloned()
        .ok_or_else(|| ErrorKind::Invalid(format!("brak nazwy {label}")).into())
}

/// Linie makra `macro_name` po etykiecie `label` (do pierwszej linii innej niż makro, `table_width` czy pusta).
fn table_rows<'a>(text: &'a str, label: &str, macro_name: &str) -> AsmResult<Vec<Vec<&'a str>>> {
    let mut lines = text.lines().map(|l| strip_comment(l).trim());
    lines
        .by_ref()
        .find(|l| l.strip_suffix(':') == Some(label))
        .ok_or_else(|| AsmError::from(ErrorKind::Invalid(format!("brak {label}"))))?;
    let mut rows = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let (word, args) = keyword(line);
        if word == macro_name {
            if rows.len() >= MAX_ENTRIES {
                return Err(ErrorKind::Invalid(format!("{label}: za dużo wpisów")).into());
            }
            rows.push(split_args(args));
        } else if word != "table_width" {
            break;
        }
    }
    Ok(rows)
}

/// `ExternalMapEntries` (`outdoor_map x, y, Nazwa`).
///
/// # Errors
/// Brak tabeli, zła liczba argumentów, współrzędna poza 0–15, nieznana nazwa.
pub fn read_external_entries(
    text: &str,
    consts: &Constants,
    names: &BTreeMap<String, String>,
) -> AsmResult<Vec<TownMapEntry>> {
    table_rows(text, "ExternalMapEntries", "outdoor_map")?
        .into_iter()
        .map(|args| match args.as_slice() {
            [x, y, label] => Ok(TownMapEntry {
                coords: nibble(consts, y)? << 4 | nibble(consts, x)?,
                name: name(names, label)?,
            }),
            _ => Err(ErrorKind::Invalid("outdoor_map: 3 argumenty".into()).into()),
        })
        .collect()
}

/// `InternalMapEntries` (`indoor_map GRUPA, x, y, Nazwa`): (wartość `INDOORGROUP_GRUPA`, wpis).
///
/// # Errors
/// Brak tabeli, zła liczba argumentów, nieznana grupa albo nazwa, wartości poza zakresem.
pub fn read_internal_entries(
    text: &str,
    consts: &Constants,
    names: &BTreeMap<String, String>,
) -> AsmResult<Vec<(u8, TownMapEntry)>> {
    table_rows(text, "InternalMapEntries", "indoor_map")?
        .into_iter()
        .map(|args| match args.as_slice() {
            [group, x, y, label] => {
                let end = u8::try_from(consts.eval(&format!("INDOORGROUP_{group}"))?)
                    .map_err(|_| AsmError::from(ErrorKind::Invalid(format!("grupa {group} > 255"))))?;
                Ok((
                    end,
                    TownMapEntry {
                        coords: nibble(consts, y)? << 4 | nibble(consts, x)?,
                        name: name(names, label)?,
                    },
                ))
            }
            _ => Err(ErrorKind::Invalid("indoor_map: 4 argumenty".into()).into()),
        })
        .collect()
}

/// `TownMapOrder` (`db MAPA`): kolejność miejsc pod kursorem przedmiotu TOWN MAP (ETAP R40).
///
/// # Errors
/// Brak tabeli, pusta tabela, nieznana stała albo wartość > 255.
pub fn read_town_map_order(text: &str, consts: &Constants) -> AsmResult<Vec<u8>> {
    let order = table_rows(text, "TownMapOrder", "db")?
        .into_iter()
        .map(|args| match args.as_slice() {
            [map] => u8::try_from(consts.eval(map)?)
                .map_err(|_| AsmError::from(ErrorKind::Invalid(format!("mapa {map} > 255")))),
            _ => Err(ErrorKind::Invalid("TownMapOrder: 1 mapa w linii".into()).into()),
        })
        .collect::<AsmResult<Vec<u8>>>()?;
    if order.is_empty() {
        return Err(ErrorKind::Invalid("TownMapOrder: pusta".into()).into());
    }
    Ok(order)
}

/// Kafelek 8 × 8 z PNG o jednym kafelku.
fn single_tile(dir: &PokeredDir, file: &str) -> AsmResult<Tile> {
    let tiles = decode_png(&dir.read(file, FileKind::Png)?)
        .map_err(|e| e.in_file(file))?
        .tiles();
    match tiles.as_slice() {
        [tile] => Ok(*tile),
        _ => Err(invalid(file, "oczekiwano 1 kafelka")),
    }
}

/// Wczytuje dane mapy regionu.
///
/// # Errors
/// Błąd odczytu albo parsowania z nazwą pliku.
pub fn load_town_map_data(dir: &PokeredDir, consts: &Constants) -> AsmResult<TownMapData> {
    let rle_file = "gfx/town_map/town_map.rle";
    let compressed_map =
        read_compressed_map(&dir.read(rle_file, FileKind::Blocks)?).map_err(|e| e.in_file(rle_file))?;
    let tiles_file = "gfx/town_map/town_map.png";
    let tiles = decode_png(&dir.read(tiles_file, FileKind::Png)?)
        .map_err(|e| e.in_file(tiles_file))?
        .tiles();
    if tiles.len() != WORLD_MAP_TILES {
        return Err(invalid(
            tiles_file,
            format!("oczekiwano {WORLD_MAP_TILES} kafelków"),
        ));
    }
    let nest_icon = vec![single_tile(dir, "gfx/town_map/mon_nest_icon.png")?];
    let cursor = crate::loader::read_tiles(dir, "gfx/town_map/town_map_cursor.png", CURSOR_TILES)?;
    let names_file = "data/maps/names.asm";
    let names =
        read_map_names(&dir.read_text(names_file, FileKind::Asm)?).map_err(|e| e.in_file(names_file))?;
    let entries_file = "data/maps/town_map_entries.asm";
    let entries = dir.read_text(entries_file, FileKind::Asm)?;
    let order_file = "data/maps/town_map_order.asm";
    let order = read_town_map_order(&dir.read_text(order_file, FileKind::Asm)?, consts)
        .map_err(|e| e.in_file(order_file))?;
    Ok(TownMapData {
        compressed_map,
        tiles,
        nest_icon,
        cursor,
        order,
        external: read_external_entries(&entries, consts, &names).map_err(|e| e.in_file(entries_file))?,
        internal: read_internal_entries(&entries, consts, &names).map_err(|e| e.in_file(entries_file))?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Stałe z dwiema grupami map wewnętrznych.
    fn consts() -> Constants {
        let mut c = Constants::new();
        c.read("\tconst_def\n\tconst A\n\tconst B\n\tend_indoor_group PALLET_TOWN\n\tconst C\n\tend_indoor_group ROUTE_2\n")
            .unwrap();
        c
    }

    #[test]
    fn rle_do_zera() {
        assert_eq!(
            read_compressed_map(&[0x14, 0x23, 0, 7]).unwrap(),
            vec![0x14, 0x23, 0]
        );
        assert!(read_compressed_map(&[0x14, 0x23]).is_err());
    }

    #[test]
    fn wpisy_zewnetrzne_i_wewnetrzne() {
        let names =
            read_map_names("PalletTownName: db \"PALLET TOWN@\"\nRoute2Name: db \"ROUTE 2@\"\n").unwrap();
        let text = "ExternalMapEntries:\n\ttable_width 3\n\toutdoor_map  2, 11, PalletTownName ; x\n\
                    \tassert_table_length 1\n\nInternalMapEntries:\n\ttable_width 4\n\
                    \tindoor_map PALLET_TOWN, 2, 11, PalletTownName\n\tindoor_map ROUTE_2, 2, 6, Route2Name\n";
        let external = read_external_entries(text, &consts(), &names).unwrap();
        assert_eq!(
            external,
            vec![TownMapEntry {
                coords: 0xB2,
                name: "PALLET TOWN".into()
            }]
        );
        let internal = read_internal_entries(text, &consts(), &names).unwrap();
        assert_eq!(
            internal.iter().map(|(g, e)| (*g, e.coords)).collect::<Vec<_>>(),
            vec![(2, 0xB2), (3, 0x62)]
        );
        assert!(
            read_external_entries(
                "ExternalMapEntries:\n\toutdoor_map 16, 0, PalletTownName\n",
                &consts(),
                &names
            )
            .is_err()
        );
        assert!(
            read_internal_entries(
                "InternalMapEntries:\n\tindoor_map NIE, 1, 1, PalletTownName\n",
                &consts(),
                &names
            )
            .is_err()
        );
    }

    #[test]
    fn kolejnosc_miejsc() {
        let text = "TownMapOrder:\n\tdb C\n\tdb A ; x\n\tdb 7\nTownMapOrderEnd:\n\tdb B\n";
        assert_eq!(read_town_map_order(text, &consts()).unwrap(), vec![2, 0, 7]);
        assert!(read_town_map_order("TownMapOrder:\nTownMapOrderEnd:\n", &consts()).is_err());
        assert!(read_town_map_order("TownMapOrder:\n\tdb NIE\n", &consts()).is_err());
        assert!(read_town_map_order("TownMapOrder:\n\tdb 300\n", &consts()).is_err());
    }

    proptest! {
        /// Dowolne bajty i tekst nie powodują paniki.
        #[test]
        fn bez_paniki(bytes in proptest::collection::vec(any::<u8>(), 0..600), text in "(ExternalMapEntries:|InternalMapEntries:|TownMapOrder:|\tdb |\toutdoor_map|\tindoor_map|[A-Za-z0-9_ ,:\"@\n]){0,40}") {
            let _ = read_compressed_map(&bytes);
            let names = read_map_names(&text).unwrap_or_default();
            let _ = read_external_entries(&text, &consts(), &names);
            let _ = read_internal_entries(&text, &consts(), &names);
            let _ = read_town_map_order(&text, &consts());
        }
    }
}
