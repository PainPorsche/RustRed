//! Rower, Surf, lot i wędki (ETAP R42): grafiki `RedBikeSprite`, `SeelSprite`, `BirdSprite`, `RedFishingTiles`,
//! `TownMapUpArrow`, tabele `TilePairCollisionsWater`, `BikeRidingTilesets`, `WaterTilesets`, `ForcedBikeOrSurfMaps`,
//! współrzędne animacji lotu, `FishingRodOAM`, `GoodRodMons` i `SuperRodData`.

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::fs::{FileKind, PokeredDir};
use crate::loader::read_tiles;
use crate::tables::{line_label, read_label_bytes, read_terminated, rows, to_byte};
use crate::text::{keyword, split_args, strip_comment};
use rustred_core::data::TravelData;

/// Najwięcej wpisów jednej tabeli (w pokered najwyżej 33 — `SuperRodData`).
const MAX_ENTRIES: usize = 256;
/// Najwięcej ryb w jednej grupie `SuperRodData` (w pokered 4; `ReadSuperRodData` losuje 2 bity).
const MAX_GROUP: usize = 16;

/// Błąd danych.
fn invalid(what: impl Into<String>) -> AsmError {
    AsmError::from(ErrorKind::Invalid(what.into()))
}

/// Liczba z wyrażenia jako bajt.
fn byte(consts: &Constants, value: &str, what: &str) -> AsmResult<u8> {
    to_byte(consts.eval(value)?, what)
}

/// `ForcedBikeOrSurfMaps`: wywołania `force_bike_surf mapa, x, y` (makro zapisuje mapę, Y, X) do `db -1`.
///
/// # Errors
/// Zła liczba argumentów, wartość poza bajtem, brak końca tabeli albo ponad 256 wpisów.
pub fn read_force_bike_surf(text: &str, consts: &Constants) -> AsmResult<Vec<[u8; 3]>> {
    let mut out = Vec::new();
    let mut inside = false;
    for raw in text.lines() {
        let line = strip_comment(raw);
        if let Some(name) = line_label(line) {
            inside = name == "ForcedBikeOrSurfMaps";
            continue;
        }
        if !inside {
            continue;
        }
        let (word, args) = keyword(line.trim());
        match word {
            "force_bike_surf" => {
                let list = split_args(args);
                let [map, x, y] = list.as_slice() else {
                    return Err(invalid("force_bike_surf: oczekiwano 3 argumentów"));
                };
                out.push([
                    byte(consts, map, "force_bike_surf")?,
                    byte(consts, y, "force_bike_surf")?,
                    byte(consts, x, "force_bike_surf")?,
                ]);
                if out.len() > MAX_ENTRIES {
                    return Err(invalid("ForcedBikeOrSurfMaps: za dużo wpisów"));
                }
            }
            "db" if byte(consts, args.trim(), "ForcedBikeOrSurfMaps")? == 0xFF => return Ok(out),
            _ => {}
        }
    }
    Err(ErrorKind::Missing("ForcedBikeOrSurfMaps (db -1)".into()).into())
}

/// `SuperRodData`: wpisy `dbw mapa, .GrupaN` do `db -1` i grupy `.GrupaN:` (`db liczba`, potem `db poziom, gatunek`).
///
/// # Errors
/// Nieznana grupa, grupa pusta albo dłuższa niż 16 ryb, liczba ryb niezgodna z wierszami, wartości poza bajtem,
/// ponad 256 wpisów albo brak końca tabeli.
pub fn read_super_rod_data(text: &str, consts: &Constants) -> AsmResult<Vec<(u8, Vec<[u8; 2]>)>> {
    let mut index: Vec<(u8, String)> = Vec::new();
    let mut groups: Vec<(String, Vec<u8>)> = Vec::new();
    let mut in_index = false;
    let mut ended = false;
    for raw in text.lines() {
        let line = strip_comment(raw);
        if let Some(name) = line_label(line) {
            in_index = name == "SuperRodData";
            if name.starts_with('.') {
                groups.push((name.to_owned(), Vec::new()));
            }
            continue;
        }
        let (word, args) = keyword(line.trim());
        if in_index && !ended {
            match word {
                "dbw" => {
                    let list = split_args(args);
                    let [map, group] = list.as_slice() else {
                        return Err(invalid("SuperRodData: dbw wymaga 2 argumentów"));
                    };
                    index.push((byte(consts, map, "SuperRodData")?, (*group).to_owned()));
                    if index.len() > MAX_ENTRIES {
                        return Err(invalid("SuperRodData: za dużo wpisów"));
                    }
                }
                "db" if byte(consts, args.trim(), "SuperRodData")? == 0xFF => ended = true,
                _ => {}
            }
            continue;
        }
        if word == "db"
            && let Some((_, bytes)) = groups.last_mut()
        {
            for value in split_args(args) {
                bytes.push(byte(consts, value, "SuperRodData")?);
            }
            if bytes.len() > MAX_GROUP.saturating_mul(2).saturating_add(1) {
                return Err(invalid("SuperRodData: za długa grupa"));
            }
        }
    }
    if !ended {
        return Err(ErrorKind::Missing("SuperRodData (db -1)".into()).into());
    }
    index
        .into_iter()
        .map(|(map, label)| {
            let bytes = groups
                .iter()
                .find(|(name, _)| *name == label)
                .map(|(_, b)| b.as_slice())
                .ok_or_else(|| AsmError::from(ErrorKind::Missing(label.clone())))?;
            let (count, mons) = bytes
                .split_first()
                .ok_or_else(|| invalid(format!("{label}: pusta grupa")))?;
            let mons = rows::<2>(mons, &label)?;
            if *count == 0 || usize::from(*count) != mons.len() {
                return Err(invalid(format!(
                    "{label}: liczba ryb {count}, wierszy {}",
                    mons.len()
                )));
            }
            Ok((map, mons))
        })
        .collect()
}

/// Pary bajtów spod etykiety (współrzędne animacji, `GoodRodMons`).
fn pairs(text: &str, label: &str, consts: &Constants) -> AsmResult<Vec<[u8; 2]>> {
    let bytes = read_label_bytes(text, label, consts)?;
    if bytes.len() > MAX_ENTRIES {
        return Err(invalid(format!("{label}: za długa tabela")));
    }
    rows::<2>(&bytes, label)
}

/// Wczytuje dane roweru, Surfa, lotu i wędek.
///
/// # Errors
/// Błąd odczytu albo parsowania z nazwą pliku; zła liczba kafelków albo bajtów tabeli.
pub fn load_travel_data(dir: &PokeredDir, consts: &Constants) -> AsmResult<TravelData> {
    let asm = |file: &str| dir.read_text(file, FileKind::Asm);
    let pair_file = "data/tilesets/pair_collision_tile_ids.asm";
    let tile_pair_collisions_water = read_terminated(&asm(pair_file)?, "TilePairCollisionsWater", consts)
        .and_then(|b| rows::<3>(&b, "TilePairCollisionsWater"))
        .map_err(|e| e.in_file(pair_file))?;
    let bike_file = "data/tilesets/bike_riding_tilesets.asm";
    let bike_riding_tilesets =
        read_terminated(&asm(bike_file)?, "BikeRidingTilesets", consts).map_err(|e| e.in_file(bike_file))?;
    let water_file = "data/tilesets/water_tilesets.asm";
    let water_tilesets =
        read_terminated(&asm(water_file)?, "WaterTilesets", consts).map_err(|e| e.in_file(water_file))?;
    let force_file = "data/maps/force_bike_surf.asm";
    let forced_bike_or_surf =
        read_force_bike_surf(&asm(force_file)?, consts).map_err(|e| e.in_file(force_file))?;
    let anim_file = "engine/overworld/player_animations.asm";
    let anim = asm(anim_file)?;
    let coords = |label: &str| pairs(&anim, label, consts).map_err(|e| e.in_file(anim_file));
    let fishing_rod_oam = read_label_bytes(&anim, "FishingRodOAM", consts)
        .and_then(|b| rows::<4>(&b, "FishingRodOAM"))
        .map_err(|e| e.in_file(anim_file))?;
    let good_file = "data/wild/good_rod.asm";
    let good_rod_mons = pairs(&asm(good_file)?, "GoodRodMons", consts).map_err(|e| e.in_file(good_file))?;
    let super_file = "data/wild/super_rod.asm";
    let super_rod = read_super_rod_data(&asm(super_file)?, consts).map_err(|e| e.in_file(super_file))?;
    let mut fishing_tiles = Vec::new();
    for (file, count) in [
        ("gfx/overworld/red_fish_front.png", 2),
        ("gfx/overworld/red_fish_back.png", 2),
        ("gfx/overworld/red_fish_side.png", 2),
        ("gfx/overworld/fishing_rod.png", 3),
    ] {
        fishing_tiles.extend(read_tiles(dir, file, count)?);
    }
    Ok(TravelData {
        bike_sprite: read_tiles(dir, "gfx/sprites/red_bike.png", 24)?,
        surf_sprite: read_tiles(dir, "gfx/sprites/seel.png", 24)?,
        bird_sprite: read_tiles(dir, "gfx/sprites/bird.png", 24)?,
        fishing_tiles,
        fishing_rod_oam,
        up_arrow: read_tiles(dir, "gfx/town_map/up_arrow.png", 1)?,
        tile_pair_collisions_water,
        bike_riding_tilesets,
        water_tilesets,
        forced_bike_or_surf,
        fly_enter_coords: coords("FlyAnimationEnterScreenCoords")?,
        fly_coords1: coords("FlyAnimationScreenCoords1")?,
        fly_coords2: coords("FlyAnimationScreenCoords2")?,
        good_rod_mons,
        super_rod,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn consts() -> Constants {
        let mut c = Constants::new();
        c.read("DEF ROUTE_16 EQU $1B\nDEF SEAFOAM_ISLANDS_B3F EQU $A1\nDEF PALLET_TOWN EQU 0\nDEF TENTACOOL EQU $18\nDEF POLIWAG EQU $47\n")
            .unwrap();
        c
    }

    #[test]
    fn wymuszony_rower_zamienia_wspolrzedne() {
        let text = "ForcedBikeOrSurfMaps:\n\tforce_bike_surf ROUTE_16, 17, 10\n\tforce_bike_surf SEAFOAM_ISLANDS_B3F, 18, 7\n\tdb -1 ; end\n";
        assert_eq!(
            read_force_bike_surf(text, &consts()).unwrap(),
            vec![[0x1B, 10, 17], [0xA1, 7, 18]]
        );
        assert!(
            read_force_bike_surf(
                "ForcedBikeOrSurfMaps:\n\tforce_bike_surf ROUTE_16, 1\n",
                &consts()
            )
            .is_err()
        );
        assert!(
            read_force_bike_surf(
                "ForcedBikeOrSurfMaps:\n\tforce_bike_surf ROUTE_16, 1, 2\n",
                &consts()
            )
            .is_err()
        );
    }

    #[test]
    fn wedka_super_z_grupami() {
        let text = "SuperRodData:\n\tdbw PALLET_TOWN, .Group1\n\tdb -1\n\n.Group1:\n\tdb 2\n\tdb 15, TENTACOOL\n\tdb 15, POLIWAG\n";
        assert_eq!(
            read_super_rod_data(text, &consts()).unwrap(),
            vec![(0, vec![[15, 0x18], [15, 0x47]])]
        );
        let zla =
            "SuperRodData:\n\tdbw PALLET_TOWN, .Group1\n\tdb -1\n.Group1:\n\tdb 3\n\tdb 15, TENTACOOL\n";
        assert!(read_super_rod_data(zla, &consts()).is_err());
        let pusta = "SuperRodData:\n\tdbw PALLET_TOWN, .Group1\n\tdb -1\n.Group1:\n\tdb 0\n";
        assert!(read_super_rod_data(pusta, &consts()).is_err());
        let brak = "SuperRodData:\n\tdbw PALLET_TOWN, .Group9\n\tdb -1\n";
        assert!(read_super_rod_data(brak, &consts()).is_err());
    }

    proptest! {
        #[test]
        fn bez_paniki(text in "(SuperRodData:|ForcedBikeOrSurfMaps:|\\.Group1:|\tdbw |\tdb |\tforce_bike_surf |PALLET_TOWN|ROUTE_16|-1|[0-9, \n]){0,60}") {
            let _ = read_super_rod_data(&text, &consts());
            let _ = read_force_bike_surf(&text, &consts());
        }
    }
}
