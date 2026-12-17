//! Dane gatunków: nazwy, kolejność Pokédexu, statystyki bazowe, wpisy Pokédexu, ruchy z poziomami, PP ruchów
//! i wzory doświadczenia (ETAP R8b: `AddPartyMon`, `ShowPokedexData`).

use rustred_core::data::{BaseStats, DexEntry, PokemonData};

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::fs::{FileKind, PokeredDir};
use crate::intro::image;
use crate::text::{keyword, split_args, strip_comment};

/// Najwięcej gatunków (indeksy wewnętrzne 1–190) i ruchów.
const MAX_ENTRIES: usize = 256;
/// Najdłuższa nazwa gatunku (`NAME_LENGTH − 1`) i nazwa gatunku w Pokédexie.
const MAX_NAME: usize = 11;

/// Błąd danych w pliku `file`.
fn invalid(file: &str, what: impl Into<String>) -> AsmError {
    AsmError::from(ErrorKind::Invalid(what.into())).in_file(file)
}

/// Treść pliku `.asm`.
fn asm(dir: &PokeredDir, file: &str) -> AsmResult<String> {
    dir.read_text(file, FileKind::Asm)
}

/// Bajt z wyrażenia.
fn byte(consts: &Constants, value: &str, file: &str) -> AsmResult<u8> {
    u8::try_from(consts.eval(value).map_err(|e| e.in_file(file))?)
        .map_err(|_| invalid(file, format!("{value} poza bajtem")))
}

/// Treść napisu `"…"`.
fn quoted(arg: &str) -> Option<&str> {
    arg.trim().strip_prefix('"')?.strip_suffix('"')
}

/// Linie (słowo, argumenty) po etykiecie `label` aż do następnej etykiety globalnej.
fn lines_after<'a>(text: &'a str, label: &str) -> Vec<(&'a str, Vec<&'a str>)> {
    let mut out = Vec::new();
    let mut found = false;
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if let Some(name) = line.strip_suffix(':').map(|n| n.trim_end_matches(':')) {
            if found && !name.starts_with('.') {
                break;
            }
            found |= name == label;
            continue;
        }
        if found && !line.is_empty() {
            let (word, args) = keyword(line);
            out.push((word, split_args(args)));
        }
    }
    out
}

/// Wczytuje dane gatunków.
///
/// # Errors
/// Brak pliku albo etykiety, wartości spoza zakresu, przekroczone limity.
pub fn load_pokemon_data(dir: &PokeredDir, consts: &Constants) -> AsmResult<PokemonData> {
    let names_file = "data/pokemon/names.asm";
    let names: Vec<String> = asm(dir, names_file)?
        .lines()
        .filter_map(|raw| {
            let (word, args) = keyword(strip_comment(raw).trim());
            (word == "dname").then(|| quoted(args).map(str::to_owned))?
        })
        .collect();
    if names.is_empty() || names.len() > MAX_ENTRIES || names.iter().any(|n| n.len() > MAX_NAME) {
        return Err(invalid(names_file, "zła lista nazw"));
    }
    let order_file = "data/pokemon/dex_order.asm";
    let order_text = asm(dir, order_file)?;
    let dex_order = lines_after(&order_text, "PokedexOrder")
        .into_iter()
        .filter(|(w, _)| *w == "db")
        .flat_map(|(_, args)| args)
        .map(|a| byte(consts, a, order_file))
        .collect::<AsmResult<Vec<u8>>>()?;
    let evos_moves = load_evos_moves(dir, consts)?;
    Ok(PokemonData {
        base_stats: load_base_stats(dir, consts)?,
        dex_entries: load_dex_entries(dir, consts, names.len())?,
        learnsets: evos_moves.iter().map(|(_, moves)| moves.clone()).collect(),
        evolutions: evos_moves.into_iter().map(|(evos, _)| evos).collect(),
        hm_moves: load_hm_moves(dir, consts)?,
        moves: load_moves(dir, consts)?,
        moves_bank: crate::symbole::bank("Moves").unwrap_or(0),
        growth_rates: load_growth_rates(dir, consts)?,
        pokedex_tiles: image(dir, "gfx/pokedex/pokedex.png")?.tiles(),
        pokeball_tile: image(dir, "gfx/battle/balls.png")?
            .tiles()
            .into_iter()
            .take(1)
            .collect(),
        icons: load_icons(dir, consts)?,
        names,
        dex_order,
    })
}

/// `BaseStats` (`data/pokemon/base_stats.asm` z plikami `base_stats/*.asm` w kolejności Pokédexu) i na końcu
/// `MewBaseStats` z osobnego pliku `data/pokemon/mew.asm` (ETAP R38; `GetMonHeader.mew`).
fn load_base_stats(dir: &PokeredDir, consts: &Constants) -> AsmResult<Vec<BaseStats>> {
    let table_file = "data/pokemon/base_stats.asm";
    let machines_file = "constants/item_constants.asm";
    let machines = crate::machines::read_machine_names(&asm(dir, machines_file)?, machines_file)?;
    let mut out = Vec::new();
    let tables = format!("{}\n{}", asm(dir, table_file)?, asm(dir, "data/pokemon/mew.asm")?);
    for raw in tables.lines() {
        let (word, args) = keyword(strip_comment(raw).trim());
        if word != "INCLUDE" {
            continue;
        }
        let file = quoted(args).ok_or_else(|| invalid(table_file, "INCLUDE bez napisu"))?;
        if !file.starts_with("data/pokemon/base_stats/") {
            return Err(invalid(table_file, format!("nieoczekiwany plik {file}")));
        }
        let text = asm(dir, file)?;
        let mut bytes = Vec::new();
        let mut sprite_dim = 0;
        for raw in text.lines() {
            let (word, args) = keyword(strip_comment(raw).trim());
            match word {
                "db" => {
                    for value in split_args(args) {
                        bytes.push(byte(consts, value, file)?);
                    }
                }
                "INCBIN" => {
                    // Wymiary obrazka z nagłówka `.pic` = szerokość × 16 + wysokość (w kafelkach), z PNG.
                    let path = split_args(args)
                        .first()
                        .and_then(|p| quoted(p))
                        .unwrap_or_default();
                    let png = path
                        .strip_suffix(".pic")
                        .map_or_else(String::new, |p| format!("{p}.png"));
                    let img = image(dir, &png)?;
                    let (w, h) = (img.width_tiles(), img.height_tiles());
                    sprite_dim = u8::try_from(w.saturating_mul(16).saturating_add(h))
                        .map_err(|_| invalid(file, "wymiary obrazka"))?;
                }
                _ => {}
            }
        }
        // db: dex, 5 statystyk, 2 typy, catch rate, base exp, 4 ruchy, tempo wzrostu, (padding).
        let get = |i: usize| {
            bytes
                .get(i)
                .copied()
                .ok_or_else(|| invalid(file, "za mało bajtów"))
        };
        out.push(BaseStats {
            dex: get(0)?,
            stats: [get(1)?, get(2)?, get(3)?, get(4)?, get(5)?],
            types: [get(6)?, get(7)?],
            catch_rate: get(8)?,
            base_exp: get(9)?,
            sprite_dim,
            moves: [get(10)?, get(11)?, get(12)?, get(13)?],
            growth_rate: get(14)?,
            tmhm: crate::machines::read_tmhm_flags(&text, &machines, file)?,
        });
        if out.len() > MAX_ENTRIES {
            return Err(invalid(table_file, "za dużo gatunków"));
        }
    }
    Ok(out)
}

/// `PokedexEntryPointers` (`data/pokemon/dex_entries.asm`, kolejność wewnętrzna).
fn load_dex_entries(dir: &PokeredDir, consts: &Constants, count: usize) -> AsmResult<Vec<DexEntry>> {
    let file = "data/pokemon/dex_entries.asm";
    let text = asm(dir, file)?;
    let pointers: Vec<String> = lines_after(&text, "PokedexEntryPointers")
        .into_iter()
        .filter(|(w, _)| *w == "dw")
        .filter_map(|(_, args)| args.first().map(|a| (*a).to_owned()))
        .take(count)
        .collect();
    pointers
        .iter()
        .map(|label| {
            let lines = lines_after(&text, label);
            let mut species = String::new();
            let mut numbers = Vec::new();
            let mut weight = 0;
            let mut description = String::new();
            for (word, args) in lines {
                match word {
                    "db" if species.is_empty() => {
                        species = args
                            .first()
                            .and_then(|a| quoted(a))
                            .map_or_else(String::new, |s| s.trim_end_matches('@').to_owned());
                    }
                    "db" => {
                        // `MissingNoDexEntry`: zamiast opisu napis (japoński komentarz) — pomijany.
                        for a in args.into_iter().filter(|a| quoted(a).is_none()) {
                            numbers.push(byte(consts, a, file)?);
                        }
                    }
                    "dw" => {
                        let value = consts
                            .eval(args.first().copied().unwrap_or("0"))
                            .map_err(|e| e.in_file(file))?;
                        weight = u16::try_from(value).map_err(|_| invalid(file, "waga"))?;
                    }
                    "text_far" => description = args.first().map_or_else(String::new, |a| (*a).to_owned()),
                    _ => {}
                }
            }
            if species.len() > MAX_NAME {
                return Err(invalid(file, format!("{label}: za długa nazwa")));
            }
            Ok(DexEntry {
                species,
                feet: numbers.first().copied().unwrap_or(0),
                inches: numbers.get(1).copied().unwrap_or(0),
                weight,
                description,
            })
        })
        .collect()
}

/// Najwięcej ruchów HM (`data/moves/hm_moves.asm`; w grze 5).
const MAX_HM_MOVES: usize = 16;

/// `HMMoves` (`data/moves/hm_moves.asm`: `db` ruchu do `db -1`).
fn load_hm_moves(dir: &PokeredDir, consts: &Constants) -> AsmResult<Vec<u8>> {
    let file = "data/moves/hm_moves.asm";
    let mut out = Vec::new();
    for raw in asm(dir, file)?.lines() {
        let (word, args) = keyword(strip_comment(raw).trim());
        if word != "db" {
            continue;
        }
        let arg = args.trim();
        if arg == "-1" {
            return Ok(out);
        }
        out.push(byte(consts, arg, file)?);
        if out.len() > MAX_HM_MOVES {
            return Err(invalid(file, "za dużo ruchów HM"));
        }
    }
    Err(invalid(file, "brak końca listy (-1)"))
}

/// Wpis gatunku z `EvosMovesPointerTable`: bajty ewolucji (bez końcowego 0) i ruchy z poziomami.
type EvosMoves = (Vec<u8>, Vec<(u8, u8)>);

/// Najwięcej bajtów ewolucji jednego gatunku (Eevee: 3 wpisy przedmiotowe po 4 bajty; z zapasem).
const MAX_EVOLUTION_BYTES: usize = 32;

/// Ewolucje i ruchy z poziomami z `EvosMovesPointerTable` (`data/pokemon/evos_moves.asm`, kolejność wewnętrzna).
fn load_evos_moves(dir: &PokeredDir, consts: &Constants) -> AsmResult<Vec<EvosMoves>> {
    let file = "data/pokemon/evos_moves.asm";
    let text = asm(dir, file)?;
    let pointers: Vec<String> = lines_after(&text, "EvosMovesPointerTable")
        .into_iter()
        .filter(|(w, _)| *w == "dw")
        .filter_map(|(_, args)| args.first().map(|a| (*a).to_owned()))
        .collect();
    if pointers.len() > MAX_ENTRIES {
        return Err(invalid(file, "za dużo wpisów"));
    }
    pointers
        .iter()
        .map(|label| {
            let mut bytes = Vec::new();
            for (word, args) in lines_after(&text, label) {
                if word == "db" {
                    for a in args {
                        bytes.push(byte(consts, a, file)?);
                    }
                }
            }
            // Ewolucje do 0 (długość wpisu zależy od metody: poziom 3 bajty, przedmiot 4, wymiana 3), potem ruchy.
            let mut i = 0;
            while let Some(&method) = bytes.get(i) {
                if method == 0 {
                    break;
                }
                i = i.saturating_add(if method == 2 { 4 } else { 3 });
            }
            if i > MAX_EVOLUTION_BYTES {
                return Err(invalid(file, "za długie dane ewolucji"));
            }
            let evolutions = bytes.get(..i).unwrap_or(&[]).to_vec();
            let moves = bytes
                .get(i.saturating_add(1)..)
                .unwrap_or(&[])
                .chunks(2)
                .take_while(|c| c.first() != Some(&0))
                .filter_map(|c| match c {
                    [level, id] => Some((*level, *id)),
                    _ => None,
                })
                .collect();
            Ok((evolutions, moves))
        })
        .collect()
}

/// `Moves` (`data/moves/moves.asm`, makro `move`: animacja, efekt, moc, typ, `celność percent`, PP).
fn load_moves(dir: &PokeredDir, consts: &Constants) -> AsmResult<Vec<[u8; 6]>> {
    let file = "data/moves/moves.asm";
    let text = asm(dir, file)?;
    let moves = lines_after(&text, "Moves")
        .into_iter()
        .filter(|(w, _)| *w == "move")
        .map(|(_, args)| {
            let [anim, effect, power, kind, accuracy, pp] = args.as_slice() else {
                return Err(invalid(file, "move wymaga 6 argumentów"));
            };
            // `percent` = `* $ff / 100` (macros/data.asm).
            let percent = consts.eval(accuracy).map_err(|e| e.in_file(file))?;
            let scaled = percent.checked_mul(0xFF).map(|v| v / 100);
            let accuracy = scaled
                .and_then(|v| u8::try_from(v).ok())
                .ok_or_else(|| invalid(file, "celność"))?;
            Ok([
                byte(consts, anim, file)?,
                byte(consts, effect, file)?,
                byte(consts, power, file)?,
                byte(consts, kind, file)?,
                accuracy,
                byte(consts, pp, file)?,
            ])
        })
        .collect::<AsmResult<Vec<[u8; 6]>>>()?;
    if moves.is_empty() || moves.len() > MAX_ENTRIES {
        return Err(invalid(file, "zła lista ruchów"));
    }
    Ok(moves)
}

/// `GrowthRateTable` (`data/growth_rates.asm`): (a, b, c, d, e) wzoru a/b·n³ + c·n² + d·n − e.
fn load_growth_rates(dir: &PokeredDir, consts: &Constants) -> AsmResult<Vec<[i32; 5]>> {
    let file = "data/growth_rates.asm";
    let text = asm(dir, file)?;
    lines_after(&text, "GrowthRateTable")
        .into_iter()
        .filter(|(w, _)| *w == "growth_rate")
        .map(|(_, args)| {
            let values = args
                .iter()
                .map(|a| consts.eval(a).map_err(|e| e.in_file(file)))
                .collect::<AsmResult<Vec<i32>>>()?;
            match values.as_slice() {
                [num, den, square, linear, constant] => Ok([*num, *den, *square, *linear, *constant]),
                _ => Err(invalid(file, "growth_rate wymaga 5 argumentów")),
            }
        })
        .collect()
}

/// `MonPartyData` (`data/pokemon/menu_icons.asm`, `nybble ICON_*` w kolejności Pokédexu).
fn load_icons(dir: &PokeredDir, consts: &Constants) -> AsmResult<Vec<u8>> {
    let file = "data/pokemon/menu_icons.asm";
    let icons = asm(dir, file)?
        .lines()
        .filter_map(|raw| {
            let (word, args) = keyword(strip_comment(raw).trim());
            (word == "nybble").then(|| byte(consts, args.trim(), file))
        })
        .collect::<AsmResult<Vec<u8>>>()?;
    if icons.len() > MAX_ENTRIES || icons.iter().any(|i| *i > 0xF) {
        return Err(invalid(file, "zła lista ikon"));
    }
    Ok(icons)
}
