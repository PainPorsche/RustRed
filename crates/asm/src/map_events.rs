//! Wspólne zdarzenia map (ETAP R43): `TradeMons` i NPC wymian, grafika animacji wymiany (`gfx/trade.asm`,
//! `data/tilemaps.asm`), `MapBadgeFlags`, `BenchGuyTextPointers` i listy pięter wind; ETAP R44: kafelki strzałek
//! (`data/tilesets/spinner_tiles.asm`, `engine/overworld/spinners.asm`) i pola strzałek w skryptach map.

use rustred_core::data::{
    ArrowTile, BenchGuy, Elevator, MapEventsData, NpcTrade, SpinnerSource, SpinnerTile,
};

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::fs::{FileKind, PokeredDir};
use crate::image::remove_duplicates;
use crate::loader::read_tiles;
use crate::tables::{line_label, read_label_bytes, read_terminated, rows, to_byte};
use crate::text::{keyword, split_args, strip_comment};

/// Najwięcej wpisów jednej tabeli (w pokered: 10 wymian, 12 ławek, 8 sal).
const MAX_ENTRIES: usize = 64;
/// Najdłuższe przezwisko (`NAME_LENGTH` − 1).
const MAX_NICKNAME: usize = 10;
/// `TRADE_DIALOGSET_*`: trzy zestawy tekstów.
const DIALOG_SETS: u8 = 3;
/// Kafelki `gfx/trade/game_boy.png` po usunięciu powtórzeń (`Makefile`: `--remove-duplicates`).
const GAME_BOY_TILES: usize = 34;
/// Kafelki `gfx/trade/link_cable.png`.
const LINK_CABLE_TILES: usize = 15;
/// Kafelki `gfx/trade/cable_ball.png`.
const CABLE_BALL_TILES: usize = 4;
/// `GameBoyTiles`: 6 × 8.
const GAME_BOY_TILEMAP_LEN: usize = 48;
/// `LinkCableTiles`: 12 × 3.
const LINK_CABLE_TILEMAP_LEN: usize = 36;
/// Windy z listą pięter w skrypcie mapy.
const ELEVATORS: [&str; 3] = ["CeladonMartElevator", "SilphCoElevator", "RocketHideoutElevator"];
/// Najwięcej pięter (`wElevatorWarpMaps`: 11 par).
const MAX_FLOORS: usize = 11;
/// Wpisy tabeli `spinner` (4 kafelki animacji + 4 kafelki tilesetu).
const SPINNER_ENTRIES: usize = 8;
/// Kafelki `gfx/overworld/spinners.png`.
const SPINNER_ANIM_TILES: usize = 4;
/// Mapy ze strzałkami (`<Mapa>ArrowTilePlayerMovement` w `scripts/<Mapa>.asm`).
const ARROW_MAPS: [&str; 3] = ["ViridianGym", "RocketHideoutB2F", "RocketHideoutB3F"];
/// Najwięcej pól strzałek jednej mapy i par RLE jednego ruchu (`wSimulatedJoypadStatesEnd` ma 64 bajty).
const MAX_ARROWS: usize = 128;
/// Najwięcej par RLE jednego ruchu.
const MAX_MOVES: usize = 32;

/// Błąd danych.
fn invalid(what: impl Into<String>) -> AsmError {
    AsmError::from(ErrorKind::Invalid(what.into()))
}

/// Liczba z wyrażenia jako bajt.
fn byte(consts: &Constants, value: &str, what: &str) -> AsmResult<u8> {
    to_byte(consts.eval(value)?, what)
}

/// `TradeMons`: wiersze `npctrade DAJ, DOSTAŃ, TRADE_DIALOGSET_X, "PRZEZWISKO"`.
///
/// # Errors
/// Zła liczba argumentów, nieznana stała, przezwisko bez cudzysłowów albo dłuższe niż 10 znaków, zestaw tekstów
/// spoza 0–2, brak wpisów albo ponad 64.
pub fn read_trades(text: &str, consts: &Constants) -> AsmResult<Vec<NpcTrade>> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw).trim());
        if word != "npctrade" {
            continue;
        }
        let list = split_args(args);
        let [give, get, set, name] = list.as_slice() else {
            return Err(invalid("npctrade: oczekiwano 4 argumentów"));
        };
        let nickname = name
            .trim()
            .strip_prefix('"')
            .and_then(|n| n.strip_suffix('"'))
            .filter(|n| !n.is_empty() && n.chars().count() <= MAX_NICKNAME)
            .ok_or_else(|| invalid(format!("npctrade: złe przezwisko {name}")))?;
        let dialog_set = byte(consts, set, "npctrade")?;
        if dialog_set >= DIALOG_SETS {
            return Err(invalid("npctrade: zestaw tekstów poza 0–2"));
        }
        if out.len() >= MAX_ENTRIES {
            return Err(invalid("TradeMons: za dużo wpisów"));
        }
        out.push(NpcTrade {
            give: byte(consts, give, "npctrade")?,
            get: byte(consts, get, "npctrade")?,
            dialog_set,
            nickname: nickname.to_owned(),
        });
    }
    if out.is_empty() {
        return Err(invalid("TradeMons: brak wpisów"));
    }
    Ok(out)
}

/// Teksty NPC wymiany: etykieta, po niej `text_asm`, `ld a, TRADE_FOR_X`, `ld [wWhichTrade], a`,
/// `predef DoInGameTradeDialogue` (teksty z warunkami, np. w laboratorium na Cinnabar, nie pasują).
///
/// # Errors
/// Nieznana stała `TRADE_FOR_*`, numer spoza tabeli wymian albo ponad 64 teksty.
pub fn read_trade_npcs(text: &str, consts: &Constants, trades: usize) -> AsmResult<Vec<(String, u8)>> {
    let mut out = Vec::new();
    let mut label: Option<String> = None;
    let mut body: Vec<String> = Vec::new();
    let mut finish = |label: &Option<String>, body: &[String]| -> AsmResult<()> {
        let (Some(name), [first, load, store, call, ..]) = (label, body) else {
            return Ok(());
        };
        let (load_word, load_args) = keyword(load);
        let value = load_args.strip_prefix("a,").map(str::trim);
        if first != "text_asm"
            || load_word != "ld"
            || store.replace(' ', "") != "ld[wWhichTrade],a"
            || call.split_whitespace().collect::<Vec<_>>() != ["predef", "DoInGameTradeDialogue"]
        {
            return Ok(());
        }
        let number = byte(consts, value.unwrap_or_default(), "TRADE_FOR")?;
        if usize::from(number) >= trades || out.len() >= MAX_ENTRIES {
            return Err(invalid(format!("{name}: wymiana poza tabelą")));
        }
        out.push((name.clone(), number));
        Ok(())
    };
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if let Some(name) = line_label(line) {
            finish(&label, &body)?;
            label = Some(name.to_owned()).filter(|n| !n.starts_with('.'));
            body.clear();
            continue;
        }
        if body.len() < 4 {
            body.push(line.to_owned());
        }
    }
    finish(&label, &body)?;
    Ok(out)
}

/// `BenchGuyTextPointers`: wiersze `bench_guy_text MAPA, KIERUNEK, Tekst` do `db -1`.
///
/// # Errors
/// Zła liczba argumentów, nieznana stała, brak końca tabeli albo ponad 64 wpisy.
pub fn read_bench_guys(text: &str, consts: &Constants) -> AsmResult<Vec<BenchGuy>> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw).trim());
        match word {
            "bench_guy_text" => {
                let list = split_args(args);
                let [map, facing, label] = list.as_slice() else {
                    return Err(invalid("bench_guy_text: oczekiwano 3 argumentów"));
                };
                if out.len() >= MAX_ENTRIES {
                    return Err(invalid("BenchGuyTextPointers: za dużo wpisów"));
                }
                out.push(BenchGuy {
                    map: byte(consts, map, "bench_guy_text")?,
                    facing: byte(consts, facing, "bench_guy_text")?,
                    text: (*label).to_owned(),
                });
            }
            "db" if !out.is_empty() && byte(consts, args.trim(), "BenchGuyTextPointers")? == 0xFF => {
                return Ok(out);
            }
            _ => {}
        }
    }
    Err(invalid("BenchGuyTextPointers: brak końcowego -1"))
}

/// Winda `name`: `<name>Floors` (liczba pięter, przedmioty `FLOOR_*`, `-1`) i `<name>WarpMaps` (pary warp, mapa).
///
/// # Errors
/// Brak tabel, liczba pięter niezgodna z listą albo z celami, więcej niż 11 pięter.
pub fn read_elevator(text: &str, name: &str, consts: &Constants) -> AsmResult<Elevator> {
    let floors_label = format!("{name}Floors");
    let mut floors = read_terminated(text, &floors_label, consts)?;
    let warp_maps = rows::<2>(&read_label_bytes(text, &format!("{name}WarpMaps"), consts)?, name)?;
    let count = usize::from(floors.first().copied().unwrap_or(0));
    if count == 0 || count > MAX_FLOORS || floors.len() != count + 1 || warp_maps.len() != count {
        return Err(invalid(format!("{floors_label}: zła liczba pięter")));
    }
    floors.push(0xFF);
    Ok(Elevator {
        map: name.to_owned(),
        floors,
        warp_maps,
    })
}

/// Tilemapa `.tilemap` o długości `len`.
fn tilemap(dir: &PokeredDir, file: &str, len: usize) -> AsmResult<Vec<u8>> {
    let map = dir.read(file, FileKind::Blocks)?;
    if map.len() != len {
        return Err(invalid(format!("oczekiwano {len} bajtów")).in_file(file));
    }
    Ok(map)
}

/// Tabela `spinner ŹRÓDŁO, NUMER, CEL` o etykiecie `label`: `SpinnerArrowAnimTiles` → kafelek animacji, inna
/// etykieta → kafelek grafiki tilesetu.
///
/// # Errors
/// Brak etykiety, zła liczba argumentów, nieznana stała albo liczba wpisów inna niż 8.
pub fn read_spinner_arrows(text: &str, label: &str, consts: &Constants) -> AsmResult<Vec<SpinnerTile>> {
    let mut out = Vec::new();
    let mut found = false;
    for raw in text.lines() {
        let line = strip_comment(raw);
        if let Some(name) = line_label(line) {
            if found {
                break;
            }
            found = name == label;
            continue;
        }
        let (word, args) = keyword(line.trim());
        if !found || word != "spinner" {
            continue;
        }
        let [source, offset, dest] = split_args(args)[..] else {
            return Err(invalid("spinner: oczekiwano 3 argumentów"));
        };
        let offset = byte(consts, offset, "spinner")?;
        if out.len() >= SPINNER_ENTRIES {
            return Err(invalid(format!("{label}: za dużo wpisów")));
        }
        out.push(SpinnerTile {
            source: if source == "SpinnerArrowAnimTiles" {
                if usize::from(offset) >= SPINNER_ANIM_TILES {
                    return Err(invalid("spinner: kafelek animacji poza obrazkiem"));
                }
                SpinnerSource::Anim(offset)
            } else {
                SpinnerSource::Tileset(offset)
            },
            dest: byte(consts, dest, "spinner")?,
        });
    }
    if out.len() != SPINNER_ENTRIES {
        return Err(invalid(format!("{label}: oczekiwano 8 wpisów")));
    }
    Ok(out)
}

/// Pola strzałek skryptu mapy: etykieta `…ArrowTilePlayerMovement` z wierszami `map_coord_movement X, Y, Ruch`
/// do `db -1`, a każdy `Ruch` to wiersze `db PAD_*, liczba` do `db -1`.
///
/// # Errors
/// Brak tabeli, zły wiersz, ruch bez etykiety albo bez końca, liczby spoza bajtu, ponad 128 pól albo 32 pary.
pub fn read_arrow_movements(text: &str, consts: &Constants) -> AsmResult<Vec<ArrowTile>> {
    let mut entries: Vec<(u8, u8, String)> = Vec::new();
    let mut moves: std::collections::HashMap<String, Vec<(u8, u8)>> = std::collections::HashMap::new();
    let mut label: Option<String> = None;
    let mut in_table = false;
    let mut table_found = false;
    let mut ended = true;
    for raw in text.lines() {
        let line = strip_comment(raw);
        if let Some(name) = line_label(line) {
            in_table = name.ends_with("ArrowTilePlayerMovement");
            table_found |= in_table;
            label = Some(name.to_owned());
            ended = false;
            continue;
        }
        let (word, args) = keyword(line.trim());
        let list = split_args(args);
        match (word, in_table) {
            ("map_coord_movement", true) => {
                let [x, y, target] = list[..] else {
                    return Err(invalid("map_coord_movement: oczekiwano 3 argumentów"));
                };
                if entries.len() >= MAX_ARROWS {
                    return Err(invalid("ArrowTilePlayerMovement: za dużo pól"));
                }
                entries.push((
                    byte(consts, y, "map_coord_movement")?,
                    byte(consts, x, "map_coord_movement")?,
                    target.to_owned(),
                ));
            }
            ("db", false) if !ended && label.as_ref().is_some_and(|l| l.contains("ArrowMovement")) => {
                let Some(name) = label.as_ref() else { continue };
                if list.first().is_some_and(|v| *v == "-1") {
                    ended = true;
                    moves.entry(name.clone()).or_default();
                    continue;
                }
                let [button, count] = list[..] else {
                    continue;
                };
                let entry = moves.entry(name.clone()).or_default();
                if entry.len() >= MAX_MOVES {
                    return Err(invalid(format!("{name}: za długi ruch")));
                }
                entry.push((
                    byte(consts, button, "ruch strzałki")?,
                    byte(consts, count, "ruch strzałki")?,
                ));
            }
            _ => {}
        }
    }
    if !table_found || entries.is_empty() {
        return Err(invalid("brak tabeli ArrowTilePlayerMovement"));
    }
    entries
        .into_iter()
        .map(|(y, x, target)| {
            let moves = moves
                .get(&target)
                .filter(|m| !m.is_empty())
                .cloned()
                .ok_or_else(|| invalid(format!("{target}: brak ruchu")))?;
            Ok(ArrowTile { y, x, moves })
        })
        .collect()
}

/// Wczytuje dane wspólnych zdarzeń map.
///
/// # Errors
/// Błąd odczytu albo parsowania z nazwą pliku.
pub fn load_map_events_data(dir: &PokeredDir, consts: &Constants) -> AsmResult<MapEventsData> {
    let trades_file = "data/events/trades.asm";
    let trades = read_trades(&dir.read_text(trades_file, FileKind::Asm)?, consts)
        .map_err(|e| e.in_file(trades_file))?;
    let mut trade_npcs = Vec::new();
    for name in dir.list_files("scripts", "asm")? {
        let file = format!("scripts/{name}");
        let text = dir.read_text(&file, FileKind::Asm)?;
        if text.contains("DoInGameTradeDialogue") {
            trade_npcs.extend(read_trade_npcs(&text, consts, trades.len()).map_err(|e| e.in_file(&file))?);
        }
    }
    let game_boy_file = "gfx/trade/game_boy.png";
    let mut trading_gfx = remove_duplicates(&crate::intro::image(dir, game_boy_file)?.tiles(), &[]);
    if trading_gfx.len() != GAME_BOY_TILES {
        return Err(invalid("zła liczba kafelków").in_file(game_boy_file));
    }
    trading_gfx.extend(read_tiles(dir, "gfx/trade/link_cable.png", LINK_CABLE_TILES)?);
    let badge_file = "data/maps/badge_maps.asm";
    let map_badge_flags = read_terminated(
        &dir.read_text(badge_file, FileKind::Asm)?,
        "MapBadgeFlags",
        consts,
    )
    .and_then(|b| rows::<2>(&b, "MapBadgeFlags"))
    .map_err(|e| e.in_file(badge_file))?;
    let bench_file = "data/events/bench_guys.asm";
    let bench_guys = read_bench_guys(&dir.read_text(bench_file, FileKind::Asm)?, consts)
        .map_err(|e| e.in_file(bench_file))?;
    let spinner_file = "data/tilesets/spinner_tiles.asm";
    let spinner_text = dir.read_text(spinner_file, FileKind::Asm)?;
    let facing_file = "engine/overworld/spinners.asm";
    let facing = read_label_bytes(
        &dir.read_text(facing_file, FileKind::Asm)?,
        "SpinnerPlayerFacingDirections",
        consts,
    )
    .map_err(|e| e.in_file(facing_file))?;
    let spinner_facing = <[u8; 4]>::try_from(facing.as_slice())
        .map_err(|_| invalid("SpinnerPlayerFacingDirections: oczekiwano 4 bajtów").in_file(facing_file))?;
    let mut arrow_movements = Vec::new();
    for name in ARROW_MAPS {
        let file = format!("scripts/{name}.asm");
        let arrows = read_arrow_movements(&dir.read_text(&file, FileKind::Asm)?, consts)
            .map_err(|e| e.in_file(&file))?;
        arrow_movements.push((name.to_owned(), arrows));
    }
    let mut elevators = Vec::new();
    for name in ELEVATORS {
        let file = format!("scripts/{name}.asm");
        elevators.push(
            read_elevator(&dir.read_text(&file, FileKind::Asm)?, name, consts)
                .map_err(|e| e.in_file(&file))?,
        );
    }
    Ok(MapEventsData {
        trades,
        trade_npcs,
        trading_gfx,
        trading_gfx2: read_tiles(dir, "gfx/trade/cable_ball.png", CABLE_BALL_TILES)?,
        game_boy_tilemap: tilemap(dir, "gfx/trade/game_boy.tilemap", GAME_BOY_TILEMAP_LEN)?,
        link_cable_tilemap: tilemap(dir, "gfx/trade/link_cable.tilemap", LINK_CABLE_TILEMAP_LEN)?,
        map_badge_flags,
        bench_guys,
        elevators,
        facility_spinner_arrows: read_spinner_arrows(&spinner_text, "FacilitySpinnerArrows", consts)
            .map_err(|e| e.in_file(spinner_file))?,
        gym_spinner_arrows: read_spinner_arrows(&spinner_text, "GymSpinnerArrows", consts)
            .map_err(|e| e.in_file(spinner_file))?,
        spinner_anim_tiles: read_tiles(dir, "gfx/overworld/spinners.png", SPINNER_ANIM_TILES)?,
        spinner_facing,
        arrow_movements,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Stałe testowe.
    fn stale() -> Constants {
        let mut consts = Constants::new();
        consts
            .read(
                "DEF ABRA EQU $94\nDEF MR_MIME EQU $2A\nDEF TRADE_DIALOGSET_CASUAL EQU 0\nDEF TRADE_DIALOGSET_HAPPY EQU 2\n\
                 DEF TRADE_FOR_MARCEL EQU 1\nDEF MAPA EQU $29\nDEF SPRITE_FACING_LEFT EQU 8\nDEF FLOOR_1F EQU $56\n\
                 DEF FLOOR_2F EQU $57\nDEF M1 EQU $7A\nDEF M2 EQU $7B\n",
            )
            .unwrap();
        consts
    }

    #[test]
    fn wymiany_i_npc() {
        let text = "TradeMons:\n\tnpctrade ABRA, MR_MIME, TRADE_DIALOGSET_CASUAL, \"MARCEL\"\n\
                    \tnpctrade MR_MIME, ABRA, TRADE_DIALOGSET_HAPPY, \"DUX\" ; unused\n";
        let trades = read_trades(text, &stale()).unwrap();
        assert_eq!(trades.len(), 2);
        assert_eq!(
            (trades[0].give, trades[0].get, trades[0].dialog_set),
            (0x94, 0x2A, 0)
        );
        assert_eq!(trades[1].nickname, "DUX");
        for zly in [
            "\tnpctrade ABRA, MR_MIME, 3, \"X\"\n",
            "\tnpctrade ABRA, MR_MIME, 0, \"ABCDEFGHIJK\"\n",
            "\tnpctrade ABRA, MR_MIME, 0, X\n",
            "\tnpctrade ABRA, MR_MIME\n",
            "",
        ] {
            assert!(read_trades(zly, &stale()).is_err(), "{zly}");
        }
        let npc = "KidText:\n\ttext_asm\n\tld a, TRADE_FOR_MARCEL\n\tld [wWhichTrade], a\n\tpredef DoInGameTradeDialogue\n\
                   \tjp TextScriptEnd\n\nOtherText:\n\ttext_asm\n\tCheckEvent X\n\tld a, TRADE_FOR_MARCEL\n";
        assert_eq!(
            read_trade_npcs(npc, &stale(), 2).unwrap(),
            [("KidText".to_owned(), 1)]
        );
        assert!(read_trade_npcs(npc, &stale(), 1).is_err());
    }

    #[test]
    fn lawki_i_winda() {
        let text =
            "BenchGuyTextPointers:\n\tbench_guy_text MAPA, SPRITE_FACING_LEFT, ViridianText\n\tdb -1 ; end\n";
        let bench = read_bench_guys(text, &stale()).unwrap();
        assert_eq!(
            (bench[0].map, bench[0].facing, bench[0].text.as_str()),
            (0x29, 8, "ViridianText")
        );
        assert!(read_bench_guys("\tbench_guy_text MAPA, SPRITE_FACING_LEFT, T\n", &stale()).is_err());
        let lift = "LiftFloors:\n\tdb 2 ; #\n\tdb FLOOR_1F\n\tdb FLOOR_2F\n\tdb -1 ; end\n\nLiftWarpMaps:\n\
                    \tdb 5, M1\n\tdb 2, M2\n.End:\n";
        let elevator = read_elevator(lift, "Lift", &stale()).unwrap();
        assert_eq!(elevator.floors, [2, 0x56, 0x57, 0xFF]);
        assert_eq!(elevator.warp_maps, [[5, 0x7A], [2, 0x7B]]);
        let zly = lift.replace("db 2 ; #", "db 3 ; #");
        assert!(read_elevator(&zly, "Lift", &stale()).is_err());
    }

    #[test]
    fn strzalki() {
        let mut consts = stale();
        consts.read("DEF PAD_UP EQU $40\nDEF PAD_LEFT EQU $20\n").unwrap();
        let table = "Facility:\n\tspinner SpinnerArrowAnimTiles, 0, $20\n\tspinner SpinnerArrowAnimTiles, 1, $21\n\
                     \tspinner SpinnerArrowAnimTiles, 2, $30\n\tspinner SpinnerArrowAnimTiles, 3, $31\n\
                     \tspinner Facility_GFX, $20, $20\n\tspinner Facility_GFX, $21, $21\n\tspinner Facility_GFX, $30, $30\n\
                     \tspinner Facility_GFX, $31, $31\n\nGym:\n\tspinner Gym_GFX, 1, 2\n";
        let arrows = read_spinner_arrows(table, "Facility", &consts).unwrap();
        assert_eq!(
            arrows[1],
            SpinnerTile {
                source: SpinnerSource::Anim(1),
                dest: 0x21
            }
        );
        assert_eq!(
            arrows[7],
            SpinnerTile {
                source: SpinnerSource::Tileset(0x31),
                dest: 0x31
            }
        );
        assert!(read_spinner_arrows(table, "Gym", &consts).is_err());
        assert!(read_spinner_arrows(&table.replace("Tiles, 3,", "Tiles, 4,"), "Facility", &consts).is_err());
        let script = "GymArrowTilePlayerMovement:\n\tmap_coord_movement 19, 11, GymArrowMovement1\n\
                      \tmap_coord_movement 4, 6, GymArrowMovement2\n\tdb -1 ; end\n\nGymArrowMovement1:\n\
                      \tdb PAD_UP, 9\n\tdb -1 ; end\n\nGymArrowMovement2:\n\tdb PAD_LEFT, 2\n\tdb PAD_UP, 3\n\tdb -1\n";
        let tiles = read_arrow_movements(script, &consts).unwrap();
        assert_eq!(
            tiles[0],
            ArrowTile {
                y: 11,
                x: 19,
                moves: vec![(0x40, 9)]
            }
        );
        assert_eq!(tiles[1].moves, [(0x20, 2), (0x40, 3)]);
        assert!(read_arrow_movements(&script.replace("Movement2:", "Movement3:"), &consts).is_err());
        assert!(read_arrow_movements("", &consts).is_err());
    }

    proptest! {
        #[test]
        fn parsery_bez_paniki(text in "([A-Za-z]{1,8}:\n|\t(npctrade|bench_guy_text|text_asm|ld a,|db|spinner|map_coord_movement) [A-Z0-9$, \"-]{0,16}\n|.{0,16}\n){0,24}") {
            let consts = stale();
            let _ = read_trades(&text, &consts);
            let _ = read_trade_npcs(&text, &consts, 10);
            let _ = read_bench_guys(&text, &consts);
            let _ = read_elevator(&text, "Lift", &consts);
            let _ = read_spinner_arrows(&text, "Lift", &consts);
            let _ = read_arrow_movements(&text, &consts);
        }
    }
}
