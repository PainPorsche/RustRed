//! Arkusze sprite'ów (`SpriteSheetPointerTable`, `gfx/sprites.asm`) i zestawy sprite'ów map zewnętrznych
//! (`MapSpriteSets`, `SpriteSets`, `SplitMapSpriteSets`) — dane `InitMapSprites` (ETAP R5).

use rustred_core::data::{SpriteData, SpriteSheet};

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::fs::{FileKind, PokeredDir};
use crate::image::decode_png;
use crate::maps::read_incbins;
use crate::text::{keyword, split_args, strip_comment};

/// Najwięcej arkuszy i zestawów (pokered: 72 arkusze, 10 zestawów).
const MAX_ENTRIES: usize = 256;

/// `overworld_sprite Etykieta, n` → (etykieta, n) w kolejności numerów `SPRITE_*`.
///
/// # Errors
/// Zła liczba kafelków.
pub fn read_sheet_table(text: &str, consts: &Constants) -> AsmResult<Vec<(String, u8)>> {
    let mut sheets = Vec::new();
    for line in text.lines() {
        let (word, args) = keyword(strip_comment(line));
        if word != "overworld_sprite" {
            continue;
        }
        let args = split_args(args);
        let (Some(label), Some(count)) = (args.first(), args.get(1)) else {
            return Err(ErrorKind::Invalid("overworld_sprite: oczekiwano 2 argumentów".into()).into());
        };
        let count = u8::try_from(consts.eval(count)?)
            .map_err(|_| AsmError::from(ErrorKind::Invalid(format!("overworld_sprite {count}"))))?;
        if sheets.len() >= MAX_ENTRIES {
            return Err(ErrorKind::Invalid("za dużo arkuszy".into()).into());
        }
        sheets.push(((*label).to_owned(), count));
    }
    Ok(sheets)
}

/// Bajty `db` od etykiety `label` do następnej etykiety (wartości przez stałe).
fn db_after(text: &str, label: &str, consts: &Constants) -> AsmResult<Vec<u8>> {
    let mut inside = false;
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if !inside {
            inside = line == format!("{label}:");
            continue;
        }
        if !raw.starts_with([' ', '\t']) && line.ends_with(':') {
            break;
        }
        let (word, args) = keyword(line);
        if word != "db" {
            continue;
        }
        for arg in split_args(args) {
            let value = consts.eval(arg)?;
            out.push(
                u8::try_from(value).map_err(|_| AsmError::from(ErrorKind::Invalid(format!("db {arg}"))))?,
            );
        }
    }
    if inside {
        Ok(out)
    } else {
        Err(ErrorKind::Missing(label.to_owned()).into())
    }
}

/// Wczytuje arkusze sprite'ów i zestawy sprite'ów.
///
/// # Errors
/// Błąd odczytu albo parsowania z nazwą pliku.
pub fn load_sprite_data(dir: &PokeredDir, consts: &Constants) -> AsmResult<SpriteData> {
    let table_file = "data/sprites/sprites.asm";
    let table = read_sheet_table(&dir.read_text(table_file, FileKind::Asm)?, consts)
        .map_err(|e| e.in_file(table_file))?;
    // Grafiki w kolejności z pliku, z numerem sekcji (`SECTION`): w ROM-ie leżą jedna za drugą.
    let gfx_text = dir.read_text("gfx/sprites.asm", FileKind::Asm)?;
    let mut gfx: Vec<(usize, Vec<String>, String)> = Vec::new();
    for (section, chunk) in gfx_text.split("\nSECTION").enumerate() {
        gfx.extend(
            read_incbins(chunk)
                .into_iter()
                .map(|(labels, file)| (section, labels, file)),
        );
    }
    let mut cache: Vec<Option<Vec<rustred_core::data::Tile>>> = vec![None; gfx.len()];
    let mut load = |i: usize| -> AsmResult<Vec<rustred_core::data::Tile>> {
        if let Some(Some(tiles)) = cache.get(i) {
            return Ok(tiles.clone());
        }
        let png = gfx
            .get(i)
            .map_or_else(String::new, |(_, _, file)| file.replace(".2bpp", ".png"));
        let tiles = decode_png(&dir.read(&png, FileKind::Png)?)
            .map_err(|e| e.in_file(&png))?
            .tiles();
        if let Some(slot) = cache.get_mut(i) {
            *slot = Some(tiles.clone());
        }
        Ok(tiles)
    };
    let mut sheets = Vec::with_capacity(table.len());
    for (label, tile_count) in table {
        let index = gfx
            .iter()
            .position(|(_, labels, _)| labels.contains(&label))
            .ok_or_else(|| AsmError::from(ErrorKind::Missing(label.clone())).in_file("gfx/sprites.asm"))?;
        let mut tiles = load(index)?;
        let own = tiles.len();
        // Grafika krótsza niż dwie połowy (np. mama: 12 kafelków): `LoadMapSpriteTilePatterns` kopiuje „chodzącą”
        // połowę z dalszej części ROM-u — początek następnych grafik tej samej sekcji.
        let section = gfx.get(index).map_or(0, |(s, _, _)| *s);
        let want = usize::from(tile_count).saturating_mul(2);
        let mut next = index.saturating_add(1);
        while tiles.len() < want && gfx.get(next).is_some_and(|(s, _, _)| *s == section) {
            tiles.extend(load(next)?);
            next = next.saturating_add(1);
        }
        if tiles.len() > own {
            tiles.truncate(want);
        }
        sheets.push(SpriteSheet {
            label,
            tiles,
            tile_count,
        });
    }
    let sets_file = "data/maps/sprite_sets.asm";
    let sets_text = dir.read_text(sets_file, FileKind::Asm)?;
    let in_sets = |e: AsmError| e.in_file(sets_file);
    let map_sprite_sets = db_after(&sets_text, "MapSpriteSets", consts).map_err(in_sets)?;
    let sets = db_after(&sets_text, "SpriteSets", consts).map_err(in_sets)?;
    let sprite_sets: Vec<[u8; 11]> = sets.as_chunks::<11>().0.to_vec();
    let split = db_after(&sets_text, "SplitMapSpriteSets", consts).map_err(in_sets)?;
    let split_sets: Vec<[u8; 4]> = split.as_chunks::<4>().0.to_vec();
    if sprite_sets.len() > MAX_ENTRIES || split_sets.len() > MAX_ENTRIES {
        return Err(ErrorKind::Invalid("za dużo zestawów sprite'ów".into()).into());
    }
    Ok(SpriteData {
        sheets,
        map_sprite_sets,
        sprite_sets,
        split_sets,
        toggleable: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabela_arkuszy_i_bajty_zestawow() {
        let mut consts = Constants::new();
        consts
            .read("DEF SPRITE_BLUE EQU 2\nDEF SPRITE_OAK EQU 3\n")
            .unwrap();
        let table = read_sheet_table(
            "\toverworld_sprite RedSprite, 12\n\toverworld_sprite BallSprite, 4\n",
            &consts,
        )
        .unwrap();
        assert_eq!(
            table,
            vec![("RedSprite".to_owned(), 12), ("BallSprite".to_owned(), 4)]
        );
        let sets = "SpriteSets:\n\ttable_width 11\n\tdb SPRITE_BLUE\n\tdb SPRITE_OAK\n\nOther:\n\tdb 9\n";
        assert_eq!(db_after(sets, "SpriteSets", &consts).unwrap(), vec![2, 3]);
        assert!(db_after(sets, "Brak", &consts).is_err());
    }
}
