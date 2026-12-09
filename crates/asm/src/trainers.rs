//! Dane trenerów (ETAP R24): drużyny (`data/trainers/parties.asm`), nazwy (`names.asm`), obrazki i nagrody
//! (`pic_pointers_money.asm` + `gfx/pics.asm`), modyfikacje wyboru ruchu (`move_choices.asm`), AI
//! (`ai_pointers.asm`) i ruchy specjalne (`special_moves.asm`).

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::fs::{FileKind, PokeredDir};
use crate::text::{keyword, split_args, strip_comment};
use rustred_core::data::TrainerData;

/// Pary bajtów (`LoneMoves`, `TeamMoves`).
type MovePairs = Vec<[u8; 2]>;

/// Największa liczba klas trenerów.
const MAX_CLASSES: usize = 64;
/// Największa łączna liczba bajtów drużyn.
const MAX_PARTY_BYTES: usize = 8192;

/// Błąd danych z nazwą pliku.
fn invalid(file: &str, what: impl Into<String>) -> AsmError {
    AsmError::from(ErrorKind::Invalid(what.into())).in_file(file)
}

/// Tekst pliku `.asm`.
fn asm(dir: &PokeredDir, file: &str) -> AsmResult<String> {
    dir.read_text(file, FileKind::Asm)
}

/// Bajt z wyrażenia (`-1` → $FF).
fn byte(consts: &Constants, expr: &str, file: &str) -> AsmResult<u8> {
    let value = consts.eval(expr.trim()).map_err(|e| e.in_file(file))?;
    u8::try_from(value.rem_euclid(256)).map_err(|_| invalid(file, format!("{expr}: poza bajtem")))
}

/// Dane trenerów z pokered.
///
/// # Errors
/// Błąd odczytu albo parsowania z nazwą pliku; liczba klas różna w tabelach.
pub fn load_trainer_data(dir: &PokeredDir, consts: &Constants) -> AsmResult<TrainerData> {
    let parties_file = "data/trainers/parties.asm";
    let (parties, party_offsets) = read_parties(&asm(dir, parties_file)?, consts, parties_file)?;
    let names_file = "data/trainers/names.asm";
    let names = read_names(&asm(dir, names_file)?);
    let money_file = "data/trainers/pic_pointers_money.asm";
    let pic_money = read_pic_money(&asm(dir, money_file)?, money_file)?;
    let pics_text = asm(dir, "gfx/pics.asm")?;
    let mut pics = Vec::new();
    let mut base_money = Vec::new();
    for (label, money) in pic_money {
        let source = incbin_label(&pics_text, &label).unwrap_or_else(|| label.clone());
        pics.push(crate::intro::read_pic(dir, &pics_text, &source, 0, &label)?);
        base_money.push(money);
    }
    let choices_file = "data/trainers/move_choices.asm";
    let move_choices = read_move_choices(&asm(dir, choices_file)?, consts, choices_file)?;
    let ai_file = "data/trainers/ai_pointers.asm";
    let ai = read_ai(&asm(dir, ai_file)?, consts, ai_file)?;
    let special_file = "data/trainers/special_moves.asm";
    let (lone_moves, team_moves) = read_special_moves(&asm(dir, special_file)?, consts, special_file)?;
    let pointers_file = "data/trainers/name_pointers.asm";
    let defeat_names = read_name_pointers(&asm(dir, pointers_file)?, pointers_file)?;
    let count = party_offsets.len();
    if count == 0
        || [names.len(), pics.len(), move_choices.len(), ai.len()]
            .iter()
            .any(|n| *n != count)
    {
        return Err(invalid(parties_file, "różna liczba klas trenerów w tabelach"));
    }
    Ok(TrainerData {
        parties,
        party_offsets,
        names,
        pics,
        base_money,
        move_choices,
        ai,
        lone_moves,
        team_moves,
        defeat_names,
    })
}

/// `TrainerNamePointers`: linie `dw .Etykieta` (napis z `.Etykieta: db "NAZWA@"`) albo `dw wTrainerName` (`None`).
///
/// # Errors
/// Wskaźnik na nieznaną etykietę albo za dużo klas.
pub fn read_name_pointers(text: &str, file: &str) -> AsmResult<Vec<Option<String>>> {
    let mut pointers = Vec::new();
    let mut strings = std::collections::HashMap::new();
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if let Some((label, rest)) = line.split_once(':') {
            let (word, args) = keyword(rest.trim());
            if label.starts_with('.') && word == "db" {
                let name = args.trim().trim_matches('"').trim_end_matches('@').to_owned();
                strings.insert(label.to_owned(), name);
            }
            continue;
        }
        let (word, args) = keyword(line);
        if word == "dw" {
            if pointers.len() >= MAX_CLASSES {
                return Err(invalid(file, "za dużo klas"));
            }
            pointers.push(args.trim().to_owned());
        }
    }
    pointers
        .iter()
        .map(|p| {
            if p == "wTrainerName" {
                Ok(None)
            } else {
                strings
                    .get(p)
                    .cloned()
                    .map(Some)
                    .ok_or_else(|| invalid(file, format!("brak {p}")))
            }
        })
        .collect()
}

/// Etykieta z `INCBIN` dla etykiety `label` w `gfx/pics.asm`: ona sama albo — gdy linia nie ma `INCBIN`
/// (`ChiefPic::` przed `ScientistPic::`) — pierwsza następna etykieta z `INCBIN`, jak w ROM-ie.
fn incbin_label(text: &str, label: &str) -> Option<String> {
    let mut found = false;
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        let Some((name, rest)) = line.split_once("::") else {
            continue;
        };
        if name == label {
            found = true;
        }
        if found && keyword(rest.trim()).0 == "INCBIN" {
            return Some(name.to_owned());
        }
    }
    None
}

/// `TrainerDataPointers` i bloki `Etykieta:` z liniami `db …`: bajty wszystkich drużyn kolejno jak w pliku
/// (układ ROM-u) i początek każdej klasy według tabeli wskaźników.
///
/// # Errors
/// Wskaźnik na nieznaną etykietę, za dużo danych albo klas.
pub fn read_parties(text: &str, consts: &Constants, file: &str) -> AsmResult<(Vec<u8>, Vec<usize>)> {
    let mut pointers = Vec::new();
    let mut labels: Vec<(String, usize)> = Vec::new();
    let mut bytes = Vec::new();
    let mut in_table = false;
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if let Some(label) = line.strip_suffix(':') {
            in_table = label == "TrainerDataPointers";
            if !in_table {
                labels.push((label.to_owned(), bytes.len()));
            }
            continue;
        }
        let (word, args) = keyword(line);
        match word {
            "dw" if in_table => {
                if pointers.len() >= MAX_CLASSES {
                    return Err(invalid(file, "za dużo klas trenerów"));
                }
                pointers.push(args.trim().to_owned());
            }
            "db" if !in_table => {
                for arg in split_args(args) {
                    if bytes.len() >= MAX_PARTY_BYTES {
                        return Err(invalid(file, "za dużo danych drużyn"));
                    }
                    bytes.push(byte(consts, arg, file)?);
                }
            }
            _ => {}
        }
    }
    let offsets = pointers
        .iter()
        .map(|p| {
            labels
                .iter()
                .find(|(l, _)| l == p)
                .map(|(_, o)| *o)
                .ok_or_else(|| invalid(file, format!("brak etykiety {p}")))
        })
        .collect::<AsmResult<Vec<_>>>()?;
    Ok((bytes, offsets))
}

/// `TrainerNames`: linie `li "NAZWA"`.
fn read_names(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|raw| {
            let (word, args) = keyword(strip_comment(raw));
            (word == "li").then(|| args.trim().trim_matches('"').to_owned())
        })
        .take(MAX_CLASSES)
        .collect()
}

/// Linie `pic_money Etykieta, N`: etykieta obrazka i nagroda jako 3 bajty BCD.
///
/// # Errors
/// Zły zapis, nagroda spoza 0–999999 albo za dużo klas.
pub fn read_pic_money(text: &str, file: &str) -> AsmResult<Vec<(String, [u8; 3])>> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        if word != "pic_money" {
            continue;
        }
        let parts = split_args(args);
        let (Some(label), Some(money), 2) = (parts.first(), parts.get(1), parts.len()) else {
            return Err(invalid(file, format!("pic_money {args}")));
        };
        let value: u32 = money
            .trim()
            .parse()
            .map_err(|_| invalid(file, format!("pic_money {args}")))?;
        if value > 999_999 || out.len() >= MAX_CLASSES {
            return Err(invalid(file, "nagroda albo liczba klas poza zakresem"));
        }
        out.push((label.trim().to_owned(), bcd3(value)));
    }
    Ok(out)
}

/// Liczba 0–999999 jako 3 bajty BCD (`bcd3`).
fn bcd3(value: u32) -> [u8; 3] {
    let digits: Vec<u8> = format!("{value:06}")
        .chars()
        .map(|c| c.to_digit(10).and_then(|d| u8::try_from(d).ok()).unwrap_or(0))
        .collect();
    let mut bcd = [0_u8; 3];
    for (byte, pair) in bcd.iter_mut().zip(digits.chunks(2)) {
        let hi = pair.first().copied().unwrap_or(0);
        let lo = pair.get(1).copied().unwrap_or(0);
        *byte = hi << 4 | lo;
    }
    bcd
}

/// Linie `move_choices [n, …]` (bez argumentów = pusta lista).
///
/// # Errors
/// Zła liczba albo za dużo klas.
pub fn read_move_choices(text: &str, consts: &Constants, file: &str) -> AsmResult<Vec<Vec<u8>>> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        let (word, args) = keyword(line);
        if word != "move_choices" {
            continue;
        }
        if out.len() >= MAX_CLASSES {
            return Err(invalid(file, "za dużo klas"));
        }
        let mut list = Vec::new();
        for arg in split_args(args)
            .into_iter()
            .filter(|a| !a.trim().is_empty())
            .take(8)
        {
            list.push(byte(consts, arg, file)?);
        }
        out.push(list);
    }
    Ok(out)
}

/// Linie `dbw N, Procedura`.
///
/// # Errors
/// Zły zapis albo za dużo klas.
pub fn read_ai(text: &str, consts: &Constants, file: &str) -> AsmResult<Vec<(u8, String)>> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        if word != "dbw" {
            continue;
        }
        let parts = split_args(args);
        let (Some(count), Some(name), 2) = (parts.first(), parts.get(1), parts.len()) else {
            return Err(invalid(file, format!("dbw {args}")));
        };
        if out.len() >= MAX_CLASSES {
            return Err(invalid(file, "za dużo klas"));
        }
        out.push((byte(consts, count, file)?, name.trim().to_owned()));
    }
    Ok(out)
}

/// `LoneMoves` (pary `db numer, RUCH`) i `TeamMoves` (pary `db KLASA, RUCH` do `db -1`).
///
/// # Errors
/// Zły zapis pary albo za dużo wpisów.
pub fn read_special_moves(text: &str, consts: &Constants, file: &str) -> AsmResult<(MovePairs, MovePairs)> {
    let (mut lone_list, mut team_list) = (Vec::new(), Vec::new());
    let mut section = 0_u8;
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        match line {
            "LoneMoves:" => section = 1,
            "TeamMoves:" => section = 2,
            _ => {}
        }
        let (word, args) = keyword(line);
        if word != "db" || section == 0 {
            continue;
        }
        let parts = split_args(args);
        if parts.len() == 1 {
            continue; // `db -1` — koniec `TeamMoves`
        }
        let (Some(a), Some(b), 2) = (parts.first(), parts.get(1), parts.len()) else {
            return Err(invalid(file, format!("db {args}")));
        };
        let pair = [byte(consts, a, file)?, byte(consts, b, file)?];
        let list = if section == 1 {
            &mut lone_list
        } else {
            &mut team_list
        };
        if list.len() >= MAX_CLASSES {
            return Err(invalid(file, "za dużo wpisów"));
        }
        list.push(pair);
    }
    Ok((lone_list, team_list))
}

/// Najwięcej nagłówków trenerów na jednej mapie.
const MAX_MAP_TRAINERS: usize = 32;

/// Kroki prostego skryptu mapy z trenerami (`<Mapa>_ScriptPointers`).
const TRAINER_SCRIPT_STEPS: [&str; 3] = [
    "CheckFightingMapTrainers",
    "DisplayEnemyTrainerTextAndStartBattle",
    "EndTrainerBattle",
];

/// Trenerzy mapy ze `scripts/<Mapa>.asm` (ETAP R25): tabela `…TrainerHeaders` (`def_trainers`, `trainer`, `db -1`),
/// teksty `text_asm` wołające `TalkToTrainer` i — gdy skrypt mapy to sam `ExecuteCurMapScriptInTable` z trzema
/// krokami trenerów — zmienna kroku `w<Mapa>CurScript`. `labels` — etykiety pliku ([`crate::texts::read_labels`]),
/// `index` — numery tekstów; `None`, gdy plik nie ma tabeli trenerów.
///
/// # Errors
/// Nieznana flaga albo tekst, za dużo trenerów, brak `db -1`.
pub fn read_map_trainers<S: std::hash::BuildHasher>(
    labels: &[crate::texts::Label],
    map_label: &str,
    consts: &Constants,
    index: &std::collections::HashMap<String, u16, S>,
    file: &str,
) -> AsmResult<Option<rustred_core::data::MapTrainers>> {
    use rustred_core::data::{MapTrainers, TrainerHeader};
    let Some(start) = labels
        .iter()
        .position(|(name, _)| name.ends_with("TrainerHeaders"))
    else {
        return Ok(None);
    };
    let event_flags = rustred_core::mem::Gb::address_of("wEventFlags").unwrap_or(0xD747);
    let text = |label: &String| {
        index
            .get(label.as_str())
            .copied()
            .ok_or_else(|| invalid(file, format!("brak tekstu {label}")))
    };
    let mut headers = Vec::new();
    let mut header_labels: Vec<(String, u8)> = Vec::new();
    let mut bit: i32 = 1;
    let mut ended = false;
    'labels: for (name, commands) in labels.iter().skip(start) {
        if commands.first().is_some_and(|c| c.keyword == "trainer") {
            let n = u8::try_from(headers.len()).map_err(|_| invalid(file, "za dużo trenerów"))?;
            header_labels.push((name.clone(), n));
        }
        for command in commands {
            match command.keyword.as_str() {
                "def_trainers" => {
                    bit = match command.args.first() {
                        Some(arg) => consts.eval(arg).map_err(|e| e.in_file(file))?,
                        None => 1,
                    };
                }
                "trainer" => {
                    let [event, range, before, end, after] = command.args.as_slice() else {
                        return Err(invalid(file, "trainer: oczekiwano 5 argumentów"));
                    };
                    if headers.len() >= MAX_MAP_TRAINERS {
                        return Err(invalid(file, "za dużo trenerów"));
                    }
                    let event = consts.eval(event).map_err(|e| e.in_file(file))?;
                    if event.rem_euclid(8) != bit.rem_euclid(8) {
                        return Err(invalid(file, format!("flaga trenera nie na bicie {bit}")));
                    }
                    let range = consts.eval(range).map_err(|e| e.in_file(file))?;
                    let offset = u16::try_from(event.wrapping_sub(bit).div_euclid(8))
                        .map_err(|_| invalid(file, "flaga trenera poza wEventFlags"))?;
                    headers.push(TrainerHeader {
                        flag_bit: u8::try_from(bit.rem_euclid(256)).unwrap_or(0),
                        engage_distance: u8::try_from(range.wrapping_shl(4).rem_euclid(256)).unwrap_or(0),
                        flag_byte: event_flags.wrapping_add(offset),
                        before: text(before)?,
                        after: text(after)?,
                        end: text(end)?,
                    });
                    bit = bit.wrapping_add(1);
                }
                "db" if command.args.first().is_some_and(|a| a.trim() == "-1") => {
                    ended = true;
                    break 'labels;
                }
                _ => {}
            }
        }
    }
    if !ended {
        return Err(invalid(file, "tabela trenerów bez db -1"));
    }
    let mut talk_texts = Vec::new();
    for (name, commands) in labels {
        let [asm, ld, call, ..] = commands.as_slice() else {
            continue;
        };
        let header = ld
            .args
            .get(1)
            .and_then(|h| header_labels.iter().find(|(l, _)| l == h));
        if asm.keyword == "text_asm"
            && ld.keyword == "ld"
            && ld.args.first().is_some_and(|r| r == "hl")
            && call.keyword == "call"
            && call.args.first().is_some_and(|f| f == "TalkToTrainer")
            && let (Some((_, n)), Some(text)) = (header, index.get(name.as_str()))
        {
            talk_texts.push((*text, *n));
        }
    }
    Ok(Some(MapTrainers {
        headers,
        talk_texts,
        script_var: simple_script_var(labels, map_label),
    }))
}

/// Zmienna kroku `w…CurScript`, gdy `<Mapa>_Script` to dokładnie `EnableAutoTextBoxDrawing` +
/// `ExecuteCurMapScriptInTable` z tablicą trzech kroków trenerów.
fn simple_script_var(labels: &[crate::texts::Label], map_label: &str) -> Option<String> {
    let find = |label: String| labels.iter().find(|(n, _)| *n == label).map(|(_, c)| c);
    let script = find(format!("{map_label}_Script"))?;
    let words: Vec<(&str, Vec<&str>)> = script
        .iter()
        .map(|c| (c.keyword.as_str(), c.args.iter().map(String::as_str).collect()))
        .collect();
    let [
        ("call", enable),
        ("ld", headers),
        ("ld", pointers),
        ("ld", load),
        ("call", execute),
        ("ld", store),
        ("ret", _),
    ] = words.as_slice()
    else {
        return None;
    };
    let var = load.get(1)?.strip_prefix('[')?.strip_suffix(']')?;
    let table = format!("{map_label}_ScriptPointers");
    if *enable != ["EnableAutoTextBoxDrawing"]
        || headers.first() != Some(&"hl")
        || !headers.get(1).is_some_and(|h| h.ends_with("TrainerHeaders"))
        || *pointers != ["de", table.as_str()]
        || *execute != ["ExecuteCurMapScriptInTable"]
        || store.first() != Some(&format!("[{var}]").as_str())
    {
        return None;
    }
    let steps: Vec<&str> = find(table)?
        .iter()
        .filter(|c| c.keyword == "dw_const")
        .filter_map(|c| c.args.first().map(String::as_str))
        .collect();
    (steps == TRAINER_SCRIPT_STEPS).then(|| var.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trenerzy_mapy_naglowki_rozmowa_i_skrypt() {
        let mut consts = Constants::default();
        consts
            .read("\tconst_def\n\tconst_next $56A\n\tconst EVENT_A\n\tconst EVENT_B\n")
            .unwrap();
        let script = "Las_Script:\n\tcall EnableAutoTextBoxDrawing\n\tld hl, LasTrainerHeaders\n\
            \tld de, Las_ScriptPointers\n\tld a, [wLasCurScript]\n\tcall ExecuteCurMapScriptInTable\n\
            \tld [wLasCurScript], a\n\tret\n\nLas_ScriptPointers:\n\tdef_script_pointers\n\
            \tdw_const CheckFightingMapTrainers, S0\n\tdw_const DisplayEnemyTrainerTextAndStartBattle, S1\n\
            \tdw_const EndTrainerBattle, S2\n\nLasTrainerHeaders:\n\tdef_trainers 2\nLasTrainerHeader0:\n\
            \ttrainer EVENT_A, 4, T1, T2, T3\nLasTrainerHeader1:\n\ttrainer EVENT_B, 1, T1, T2, T3\n\tdb -1\n\n\
            Mlody:\n\ttext_asm\n\tld hl, LasTrainerHeader1\n\tcall TalkToTrainer\n\tjp TextScriptEnd\n";
        let labels = crate::texts::read_labels(script);
        let index: std::collections::HashMap<String, u16> = [("T1", 1), ("T2", 2), ("T3", 3), ("Mlody", 9)]
            .map(|(n, i)| (n.to_owned(), i))
            .into();
        let t = read_map_trainers(&labels, "Las", &consts, &index, "x")
            .unwrap()
            .unwrap();
        assert_eq!(t.headers.len(), 2);
        let h = t.headers[1];
        assert_eq!((h.flag_bit, h.engage_distance), (3, 0x10));
        assert_eq!(h.flag_byte, 0xD747 + (0x56B - 3) / 8);
        assert_eq!((h.before, h.end, h.after), (1, 2, 3));
        assert_eq!(t.talk_texts, vec![(9, 1)]);
        assert_eq!(t.script_var.as_deref(), Some("wLasCurScript"));
        // Bez `db -1` — błąd; plik bez tabeli — `None`.
        let bez_konca = crate::texts::read_labels("LasTrainerHeaders:\n\tdef_trainers 2\n");
        assert!(read_map_trainers(&bez_konca, "Las", &consts, &index, "x").is_err());
        assert_eq!(read_map_trainers(&[], "Las", &consts, &index, "x").unwrap(), None);
    }

    #[test]
    fn nagroda_bcd() {
        assert_eq!(bcd3(1000), [0x00, 0x10, 0x00]);
        assert_eq!(bcd3(3500), [0x00, 0x35, 0x00]);
    }

    proptest::proptest! {
        #[test]
        fn parsery_nie_panikuja(text in ".{0,400}") {
            let consts = Constants::default();
            let _ = read_parties(&text, &consts, "x");
            let _ = read_pic_money(&text, "x");
            let _ = read_move_choices(&text, &consts, "x");
            let _ = read_ai(&text, &consts, "x");
            let _ = read_special_moves(&text, &consts, "x");
            let _ = read_name_pointers(&text, "x");
            let labels = crate::texts::read_labels(&text);
            let _ = read_map_trainers(&labels, "X", &consts, &std::collections::HashMap::new(), "x");
        }
    }
}
