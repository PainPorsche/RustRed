//! Tabele bajtów po etykiecie (`db`, `coll_tiles`) i tabela `SpriteFacingAndAnimationTable`.
//!
//! Pliki z tabelami w pokered to ciąg etykiet i linii `db`. Parser bierze linie danych zaczynające się po wskazanej
//! etykiecie (kilka etykiet nad tymi samymi danymi — np. `RedsHouse1_Coll::` i `RedsHouse2_Coll::` — jest dozwolone)
//! i kończy na pierwszej etykiecie albo instrukcji po danych. Wartości liczy parser wyrażeń bez `eval`.

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::text::{keyword, split_args, strip_comment};
use rustred_core::data::FacingEntry;

/// Największa liczba bajtów jednej tabeli (ochrona przed ogromnym plikiem, CWE-770).
const MAX_TABLE: usize = 4096;

/// Etykieta zdefiniowana w linii (`Nazwa:`, `Nazwa::`, `.lokalna:`, `.lokalna` bez dwukropka — RGBDS na to
/// pozwala dla etykiet lokalnych), jeśli linia ją zawiera.
pub(crate) fn line_label(line: &str) -> Option<&str> {
    if line.starts_with(char::is_whitespace) {
        return None;
    }
    let (word, rest) = keyword(line);
    let name = word.trim_end_matches(':');
    let local_without_colon = word.starts_with('.') && rest.trim().is_empty();
    ((word.ends_with(':') || local_without_colon) && !name.is_empty()).then_some(name)
}

/// Bajt z wartości wyrażenia (`db -1` = $FF, jak w RGBDS dla wartości −128…255).
pub(crate) fn to_byte(value: i32, what: &str) -> AsmResult<u8> {
    if (-128..=255).contains(&value) {
        Ok(value.to_le_bytes().first().copied().unwrap_or(0))
    } else {
        Err(ErrorKind::Invalid(format!("{what}: wartość {value} nie mieści się w bajcie")).into())
    }
}

/// Bajty z linii `db`, `dc` i `coll_tiles` po etykiecie `label`.
///
/// `coll_tiles a, b, …` daje bajty argumentów i końcowe $FF (makro z `collision_tile_ids.asm`).
///
/// # Errors
/// Brak etykiety, wyrażenie, którego nie da się policzyć, wartość spoza bajtu, tabela dłuższa niż 4096 bajtów.
pub fn read_label_bytes(text: &str, label: &str, consts: &Constants) -> AsmResult<Vec<u8>> {
    let mut found = false;
    let mut bytes = Vec::new();
    for raw in text.lines() {
        let line = strip_comment(raw);
        if let Some(name) = line_label(line) {
            if found && !bytes.is_empty() {
                break;
            }
            if name == label {
                found = true;
            }
            continue;
        }
        if !found {
            continue;
        }
        let (word, args) = keyword(line);
        if word == "dbsprite" {
            // `dbsprite x, y, xpx, ypx, kafelek, atrybuty` (`macros/gfx.asm`): Y = y × 8 + ypx, X = x × 8 + xpx.
            let values = split_args(args)
                .into_iter()
                .map(|v| consts.eval(v))
                .collect::<AsmResult<Vec<i32>>>()?;
            let [x, y, xpx, ypx, tile, attr] = values.as_slice() else {
                return Err(ErrorKind::Invalid(format!("{label}: dbsprite wymaga 6 argumentów")).into());
            };
            let pos = |t: i32, px: i32| {
                t.checked_mul(8)
                    .map(|v| v.rem_euclid(256))
                    .and_then(|v| v.checked_add(px))
            };
            for value in [pos(*y, *ypx), pos(*x, *xpx), Some(*tile), Some(*attr)] {
                let value =
                    value.ok_or_else(|| ErrorKind::Invalid(format!("{label}: dbsprite poza zakresem")))?;
                bytes.push(to_byte(value, label)?);
            }
            continue;
        }
        if word == "dc" {
            // `dc a, b, c, d, …` (`macros/data.asm`, „crumbs”): po 4 wartości 2-bitowe na bajt, od najstarszych bitów.
            let values = split_args(args)
                .into_iter()
                .map(|v| consts.eval(v))
                .collect::<AsmResult<Vec<i32>>>()?;
            for group in values.chunks(4) {
                let mut byte = 0_u8;
                for v in group {
                    byte = byte.wrapping_shl(2) | to_byte(*v, label)? & 3;
                }
                bytes.push(byte);
            }
            continue;
        }
        let (values, terminator) = match word {
            "" => continue,
            "db" => (split_args(args), false),
            "next" => {
                // `next` (`macros/scripts/text.asm`): znak nowej linii `<NEXT>` i dalsze bajty.
                bytes.push(0x4E);
                (split_args(args), false)
            }
            "coll_tiles" => (
                if args.is_empty() {
                    Vec::new()
                } else {
                    split_args(args)
                },
                true,
            ),
            _ if bytes.is_empty() => continue,
            _ => break,
        };
        for value in values {
            // Jedyny napis w tabelach bajtów to terminator `"@"` ($50, `constants/charmap.asm`).
            let byte = if value == "\"@\"" {
                0x50
            } else {
                to_byte(consts.eval(value)?, label)?
            };
            bytes.push(byte);
        }
        if terminator {
            bytes.push(0xFF);
        }
        if bytes.len() > MAX_TABLE {
            return Err(ErrorKind::Invalid(format!("{label}: tabela za długa")).into());
        }
    }
    if found {
        Ok(bytes)
    } else {
        Err(AsmError::new(ErrorKind::Missing(label.to_owned())))
    }
}

/// Bajty tabeli zakończonej $FF (`db -1 ; end`), bez znacznika końca.
///
/// # Errors
/// Jak [`read_label_bytes`]; brak $FF na końcu.
pub fn read_terminated(text: &str, label: &str, consts: &Constants) -> AsmResult<Vec<u8>> {
    let mut bytes = read_label_bytes(text, label, consts)?;
    match bytes.iter().position(|b| *b == 0xFF) {
        Some(end) => {
            bytes.truncate(end);
            Ok(bytes)
        }
        None => Err(ErrorKind::Invalid(format!("{label}: brak końcowego -1")).into()),
    }
}

/// Dzieli tabelę na wiersze po `N` bajtów.
///
/// # Errors
/// Długość niepodzielna przez `N`.
pub fn rows<const N: usize>(bytes: &[u8], label: &str) -> AsmResult<Vec<[u8; N]>> {
    let (chunks, rest) = bytes.as_chunks::<N>();
    if rest.is_empty() {
        Ok(chunks.to_vec())
    } else {
        Err(ErrorKind::Invalid(format!("{label}: długość niepodzielna przez {N}")).into())
    }
}

/// `SpriteFacingAndAnimationTable` (`data/sprites/facings.asm`): 32 wpisy `dw .Kafelki, .OAM`.
///
/// Lokalne etykiety (`.StandingDown: db …`, `.NormalOAM:` z liniami `db y, x, atrybuty`) są czytane z tego samego
/// pliku.
///
/// # Errors
/// Brak tabeli, odwołanie do nieznanej etykiety lokalnej, zła liczba bajtów (4 kafelki, 4 × 3 bajty OAM).
pub fn read_sprite_facing(text: &str, consts: &Constants) -> AsmResult<Vec<FacingEntry>> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut locals: Vec<(String, Vec<u8>)> = Vec::new();
    let mut in_table = false;
    for raw in text.lines() {
        let line = strip_comment(raw);
        let (word, args) = keyword(line);
        if let Some(name) = line_label(line) {
            in_table = name == "SpriteFacingAndAnimationTable";
            if name.starts_with('.') {
                let data = line
                    .split_once(':')
                    .map_or("", |(_, rest)| rest.trim_start_matches(':'))
                    .trim();
                let (inline_word, inline_args) = keyword(data);
                let mut bytes = Vec::new();
                if inline_word == "db" {
                    for value in split_args(inline_args) {
                        bytes.push(to_byte(consts.eval(value)?, name)?);
                    }
                }
                locals.push((name.to_owned(), bytes));
            }
            continue;
        }
        match word {
            "dw" if in_table => {
                let list = split_args(args);
                let [tiles, oam] = list.as_slice() else {
                    return Err(ErrorKind::Invalid(
                        "SpriteFacingAndAnimationTable: oczekiwano `dw a, b`".into(),
                    )
                    .into());
                };
                pairs.push(((*tiles).to_owned(), (*oam).to_owned()));
            }
            "db" => {
                if let Some((_, bytes)) = locals.last_mut() {
                    for value in split_args(args) {
                        bytes.push(to_byte(consts.eval(value)?, "SpriteFacingAndAnimationTable")?);
                    }
                }
            }
            _ => {}
        }
        if pairs.len() > 64 || locals.len() > 64 {
            return Err(ErrorKind::Invalid("SpriteFacingAndAnimationTable: za dużo wpisów".into()).into());
        }
    }
    if pairs.is_empty() {
        return Err(AsmError::new(ErrorKind::Missing(
            "SpriteFacingAndAnimationTable".into(),
        )));
    }
    let local = |name: &str| -> AsmResult<&[u8]> {
        locals
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, b)| b.as_slice())
            .ok_or_else(|| AsmError::new(ErrorKind::Missing(name.to_owned())))
    };
    let mut entries = Vec::new();
    for (tiles, oam) in &pairs {
        let tiles: [u8; 4] = local(tiles)?
            .try_into()
            .map_err(|_| AsmError::from(ErrorKind::Invalid(format!("{tiles}: oczekiwano 4 kafelków"))))?;
        let oam_rows = rows::<3>(local(oam)?, oam)?;
        let oam: [[u8; 3]; 4] = oam_rows
            .try_into()
            .map_err(|_| AsmError::from(ErrorKind::Invalid(format!("{oam}: oczekiwano 4 wpisów OAM"))))?;
        entries.push(FacingEntry { tiles, oam });
    }
    Ok(entries)
}

/// Makra list z `data/tilesets/*.asm` i ich bajt końca (`db -1` albo `db 0`).
const LIST_MACROS: &[(&str, u8)] = &[
    ("warp_tiles", 0xFF),
    ("warp_carpet_tiles", 0xFF),
    ("coll_tiles", 0xFF),
    ("door_tiles", 0),
];

/// Lista bajtów od etykiety (także lokalnej `.Nazwa`) do bajtu `terminator`, bez niego.
///
/// Kolejne etykiety nie przerywają listy (`; fallthrough` jak w `warp_tile_ids.asm`, gdzie `.GateWarpTileIDs` ma
/// `db $3B` i dalej czyta listę `.RedsHouse1WarpTileIDs`). Makra list (`warp_tiles`, `door_tiles`, …) dopisują
/// swój bajt końca.
///
/// # Errors
/// Brak etykiety albo końca listy, wartość spoza bajtu, lista dłuższa niż 4096 bajtów.
pub fn read_list_at(text: &str, label: &str, terminator: u8, consts: &Constants) -> AsmResult<Vec<u8>> {
    let mut found = false;
    let mut bytes = Vec::new();
    for raw in text.lines() {
        let mut line = strip_comment(raw);
        if let Some(name) = line_label(line) {
            if !found && name == label {
                found = true;
            }
            // treść po etykiecie w tej samej linii (`.X: db 1`)
            line = line
                .split_once(':')
                .map_or("", |(_, rest)| rest.trim_start_matches(':'));
        }
        if !found {
            continue;
        }
        let (word, args) = keyword(line);
        let macro_end = LIST_MACROS.iter().find(|(m, _)| *m == word).map(|(_, t)| *t);
        let values = match (word, macro_end) {
            ("", _) => continue,
            ("db", _) => split_args(args),
            (_, Some(_)) if args.is_empty() => Vec::new(),
            (_, Some(_)) => split_args(args),
            _ => break,
        };
        for value in values {
            let byte = to_byte(consts.eval(value)?, label)?;
            if byte == terminator {
                return Ok(bytes);
            }
            bytes.push(byte);
        }
        if let Some(end) = macro_end {
            if end == terminator {
                return Ok(bytes);
            }
            bytes.push(end);
        }
        if bytes.len() > MAX_TABLE {
            return Err(ErrorKind::Invalid(format!("{label}: lista za długa")).into());
        }
    }
    if found {
        Err(ErrorKind::Invalid(format!("{label}: brak końca listy")).into())
    } else {
        Err(AsmError::new(ErrorKind::Missing(label.to_owned())))
    }
}

/// Tabela wskaźników po etykiecie: linie `dw .Cel` (klucz `None`) albo `dbw STAŁA, .Cel` (klucz = wartość stałej),
/// do pierwszej innej instrukcji. `db -1` (koniec `dbw`) kończy tabelę.
///
/// # Errors
/// Brak etykiety, nieznana stała, więcej niż 256 wpisów.
pub fn read_pointer_table(
    text: &str,
    label: &str,
    consts: &Constants,
) -> AsmResult<Vec<(Option<i32>, String)>> {
    let mut found = false;
    let mut entries = Vec::new();
    for raw in text.lines() {
        let line = strip_comment(raw);
        if let Some(name) = line_label(line) {
            if found && !entries.is_empty() {
                break;
            }
            found = found || name == label;
            continue;
        }
        if !found {
            continue;
        }
        let (word, args) = keyword(line);
        let list = split_args(args);
        match (word, list.as_slice()) {
            // `assert_table_length` w środku tabeli (np. `AttackAnimationPointers` po ruchach) jej nie kończy.
            ("" | "table_width" | "assert_table_length", _) => {}
            ("dw", ["-1"]) => break,
            ("dw", [target]) => entries.push((None, (*target).to_owned())),
            ("dbw", [key, target]) => entries.push((Some(consts.eval(key)?), (*target).to_owned())),
            _ => break,
        }
        if entries.len() > 256 {
            return Err(ErrorKind::Invalid(format!("{label}: za dużo wpisów")).into());
        }
    }
    if found {
        Ok(entries)
    } else {
        Err(AsmError::new(ErrorKind::Missing(label.to_owned())))
    }
}

/// Punkty lotu `FlyWarpDataPtr` (`data/maps/special_warps.asm`): linie `.Miasto: fly_warp STAŁA, x, y` →
/// (numer mapy, X, Y).
///
/// # Errors
/// Nieznana stała albo wartość spoza bajtu.
pub fn read_fly_warps(text: &str, consts: &Constants) -> AsmResult<Vec<(u8, u8, u8)>> {
    let mut result = Vec::new();
    for raw in text.lines() {
        let line = strip_comment(raw);
        if !line.starts_with('.') {
            continue;
        }
        let Some((_, rest)) = line.split_once(':') else {
            continue;
        };
        let (word, args) = keyword(rest);
        if word != "fly_warp" {
            continue;
        }
        let list = split_args(args);
        let [map, x, y] = list.as_slice() else {
            return Err(ErrorKind::Invalid("fly_warp: oczekiwano 3 argumentów".into()).into());
        };
        let byte = |v: &str| -> AsmResult<u8> { to_byte(consts.eval(v)?, "fly_warp") };
        result.push((byte(map)?, byte(x)?, byte(y)?));
        if result.len() > 256 {
            return Err(ErrorKind::Invalid("fly_warp: za dużo wpisów".into()).into());
        }
    }
    Ok(result)
}

/// Warpy lochów (ETAP R41): `DungeonWarpList` (mapa, numer warpu; do `-1`) połączone z kolejnymi wpisami `fly_warp`
/// pod `DungeonWarpData` — wynik to (mapa, numer warpu, X, Y).
///
/// # Errors
/// Brak końcowego `-1`, wpis `fly_warp` z inną liczbą argumentów, wartość spoza bajtu, różna liczba wpisów obu tabel
/// albo więcej niż 64 warpy.
pub fn read_dungeon_warps(text: &str, consts: &Constants) -> AsmResult<Vec<(u8, u8, u8, u8)>> {
    /// Najwięcej warpów lochów (w pokered 12).
    const MAX_DUNGEON_WARPS: usize = 64;
    let list = read_terminated(text, "DungeonWarpList", consts)?;
    let (pairs, rest) = list.as_chunks::<2>();
    if !rest.is_empty() || pairs.len() > MAX_DUNGEON_WARPS {
        return Err(ErrorKind::Invalid("DungeonWarpList: zła liczba bajtów".into()).into());
    }
    let mut spots = Vec::new();
    let mut inside = false;
    for raw in text.lines() {
        let line = strip_comment(raw);
        if let Some(name) = line_label(line) {
            inside = name == "DungeonWarpData";
            continue;
        }
        let (word, args) = keyword(line.trim());
        if word == "MACRO" {
            inside = false; // `special_warp_spec` zaraz za tabelą używa `fly_warp` w treści makra
        }
        if !inside || word != "fly_warp" {
            continue;
        }
        let list = split_args(args);
        let [_, x, y] = list.as_slice() else {
            return Err(ErrorKind::Invalid("fly_warp: oczekiwano 3 argumentów".into()).into());
        };
        let byte = |v: &str| -> AsmResult<u8> { to_byte(consts.eval(v)?, "fly_warp") };
        spots.push((byte(x)?, byte(y)?));
        if spots.len() > MAX_DUNGEON_WARPS {
            return Err(ErrorKind::Invalid("DungeonWarpData: za dużo wpisów".into()).into());
        }
    }
    if spots.len() != pairs.len() {
        return Err(
            ErrorKind::Invalid("DungeonWarpData: inna liczba wpisów niż w DungeonWarpList".into()).into(),
        );
    }
    Ok(pairs
        .iter()
        .zip(spots)
        .map(|([map, id], (x, y))| (*map, *id, x, y))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn consts() -> Constants {
        let mut c = Constants::new();
        c.read("DEF CAVERN EQU 17\nDEF FOREST EQU 3\nDEF UNDER_GRASS EQU 2\nDEF FACING_END EQU 1\n")
            .unwrap();
        c
    }

    #[test]
    fn tabela_po_etykiecie_ze_wspolnymi_etykietami() {
        let text =
            "A_Coll::\n\tcoll_tiles $0b, $0c\n\nB_Coll::\nC_Coll::\n\tcoll_tiles $01, $02\n\nD::\n\tdb 9\n";
        assert_eq!(
            read_label_bytes(text, "A_Coll", &consts()).unwrap(),
            vec![0x0B, 0x0C, 0xFF]
        );
        assert_eq!(
            read_label_bytes(text, "B_Coll", &consts()).unwrap(),
            vec![1, 2, 0xFF]
        );
        assert_eq!(
            read_label_bytes(text, "C_Coll", &consts()).unwrap(),
            vec![1, 2, 0xFF]
        );
        assert!(read_label_bytes(text, "E", &consts()).is_err());
    }

    #[test]
    fn tabela_z_koncem_i_wierszami() {
        let text = "T::\n\tdb CAVERN, $20, $05 ; x\n\tdb FOREST, $30, $2E\n\tdb -1 ; end\n\nU::\n";
        let bytes = read_terminated(text, "T", &consts()).unwrap();
        assert_eq!(
            rows::<3>(&bytes, "T").unwrap(),
            vec![[17, 0x20, 5], [3, 0x30, 0x2E]]
        );
        assert!(rows::<4>(&bytes, "T").is_err());
        assert!(read_terminated("T::\n\tdb 1\n", "T", &consts()).is_err());
        assert!(read_label_bytes("T::\n\tdb 300\n", "T", &consts()).is_err());
    }

    #[test]
    fn tabela_konczy_sie_na_instrukcji() {
        let text = "Coords:\n\tdb $38, $36\n\nSafariSteps:\n\tdb \"/500@\"\n";
        assert_eq!(
            read_label_bytes(text, "Coords", &consts()).unwrap(),
            vec![0x38, 0x36]
        );
        let text = "X:\n\tdb 1\n\tld a, 2\n\tdb 3\n";
        assert_eq!(read_label_bytes(text, "X", &consts()).unwrap(), vec![1]);
    }

    #[test]
    fn tabela_kierunkow() {
        let text = "SpriteFacingAndAnimationTable:\n\tdw .S, .N\n\tdw .S, .F\n\n.S: db $00, $01, $02, $03\n\
                    .N:\n\tdb 0, 0, $00\n\tdb 0, 8, $00\n\tdb 8, 0, UNDER_GRASS\n\tdb 8, 8, UNDER_GRASS | FACING_END\n\
                    .F:\n\tdb 0, 8, $20\n\tdb 0, 0, $20\n\tdb 8, 8, $22\n\tdb 8, 0, $23\n";
        let table = read_sprite_facing(text, &consts()).unwrap();
        assert_eq!(table.len(), 2);
        assert_eq!(table[0].tiles, [0, 1, 2, 3]);
        assert_eq!(table[0].oam[3], [8, 8, 3]);
        assert_eq!(table[1].oam[0], [0, 8, 0x20]);
        assert!(read_sprite_facing("SpriteFacingAndAnimationTable:\n\tdw .X, .N\n", &consts()).is_err());
    }

    #[test]
    fn listy_z_przejsciem_i_makrami() {
        let text = "WarpTileIDPointers:\n\ttable_width 2\n\tdw .A\n\tdw .B\n\n\
                    .B:\n\tdb $3B\n\t; fallthrough\n.A:\n\twarp_tiles $1A, $1C\n\n.C:\n\tdoor_tiles $54\n";
        let c = consts();
        assert_eq!(read_list_at(text, ".A", 0xFF, &c).unwrap(), vec![0x1A, 0x1C]);
        assert_eq!(
            read_list_at(text, ".B", 0xFF, &c).unwrap(),
            vec![0x3B, 0x1A, 0x1C]
        );
        assert_eq!(read_list_at(text, ".C", 0, &c).unwrap(), vec![0x54]);
        let table = read_pointer_table(text, "WarpTileIDPointers", &c).unwrap();
        assert_eq!(table, vec![(None, ".A".to_owned()), (None, ".B".to_owned())]);
        let doors = "D::\n\tdbw CAVERN, .X\n\tdb -1 ; end\n";
        assert_eq!(
            read_pointer_table(doors, "D", &c).unwrap(),
            vec![(Some(17), ".X".to_owned())]
        );
        assert!(read_list_at("X:\n\tdb 1\n", "X", 0xFF, &c).is_err());
    }

    #[test]
    fn punkty_lotu() {
        let mut c = consts();
        c.read("DEF PALLET_TOWN EQU 0\n").unwrap();
        let text = "\tfly_warp CAVERN, 18, 7\n.PalletTown:     fly_warp PALLET_TOWN,      5,  6\n";
        assert_eq!(read_fly_warps(text, &c).unwrap(), vec![(0, 5, 6)]);
    }

    #[test]
    fn warpy_lochow() {
        let mut c = consts();
        c.read("DEF SEAFOAM_ISLANDS_B1F EQU $9F\nDEF VICTORY_ROAD_2F EQU $C2\n")
            .unwrap();
        let text = "DungeonWarpList:\n\tdb SEAFOAM_ISLANDS_B1F, 1\n\tdb VICTORY_ROAD_2F, 2\n\tdb -1 ; end\n\n\
                    MACRO fly_warp\n\tevent_displacement \\1_WIDTH, \\2, \\3\nENDM\n\n\
                    DungeonWarpData:\n\tfly_warp SEAFOAM_ISLANDS_B1F, 18,  7\n\tfly_warp VICTORY_ROAD_2F, 22, 16\n\n\
                    MACRO special_warp_spec\n\tfly_warp \\1, \\2, \\3\nENDM\n\
                    NewGameWarp:\n\tfly_warp X, 3, 6\n";
        assert_eq!(
            read_dungeon_warps(text, &c).unwrap(),
            vec![(0x9F, 1, 18, 7), (0xC2, 2, 22, 16)]
        );
        let short = text.replace("\tfly_warp VICTORY_ROAD_2F, 22, 16\n", "");
        assert!(read_dungeon_warps(&short, &c).is_err());
        assert!(read_dungeon_warps("DungeonWarpList:\n\tdb 1, 2\n", &c).is_err());
    }

    #[test]
    fn dbsprite_next_terminator_i_etykieta_bez_dwukropka() {
        let c = Constants::new();
        let text = "Oam:\n\tdbsprite 10, 9, 0, 0, $8d, 0\n\tdbsprite 20, 1, 2, 3, $a1, $10\n";
        assert_eq!(
            read_label_bytes(text, "Oam", &c).unwrap(),
            vec![72, 80, 0x8D, 0, 11, 162, 0xA1, 0x10]
        );
        let text = "Txt:\n\tdb   $60,$61\n\tnext $62\n\tdb   \"@\"\n";
        assert_eq!(
            read_label_bytes(text, "Txt", &c).unwrap(),
            vec![0x60, 0x61, 0x4E, 0x62, 0x50]
        );
        let text = ".tiles\n\tdb $41,$42\n.next\n\tdb 1\n";
        assert_eq!(read_label_bytes(text, ".tiles", &c).unwrap(), vec![0x41, 0x42]);
        assert!(read_label_bytes("X:\n\tdbsprite 1, 2\n", "X", &c).is_err());
        assert!(read_label_bytes("X:\n\tdb \"AB\"\n", "X", &c).is_err());
    }

    mod prop {
        use super::super::*;
        use proptest::prelude::*;

        proptest! {
            #[test]
            fn dbsprite_z_dowolnymi_liczbami_nie_panikuje(v in proptest::collection::vec(-70_000_i32..70_000, 0..8)) {
                let args: Vec<String> = v.iter().map(i32::to_string).collect();
                let text = format!("X:\n\tdbsprite {}\n\tnext {}\n", args.join(", "), args.join(", "));
                let _ = read_label_bytes(&text, "X", &Constants::new());
            }

            #[test]
            fn parsery_tabel_nie_panikuja(text in "(?s).{0,300}") {
                let c = Constants::new();
                let _ = read_label_bytes(&text, "T", &c);
                let _ = read_sprite_facing(&text, &c);
                let _ = read_list_at(&text, ".T", 0xFF, &c);
                let _ = read_pointer_table(&text, "T", &c);
                let _ = read_fly_warps(&text, &c);
                let _ = read_dungeon_warps(&text, &c);
            }
        }
    }
}
