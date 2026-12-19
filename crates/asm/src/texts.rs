//! Teksty pokered: `charmap`, etykiety tekstów (`text`, `line`, `text_far`…), `<Mapa>_TextPointers`, tabliczki
//! (`bg_event`), ukryte obiekty (`hidden_event`) i półki (`bookshelf_tile`) — ETAP R5.
//!
//! Kodowanie bajtów jest takie jak w makrach `macros/scripts/text.asm`, więc silnik wykonuje teksty tymi samymi
//! procedurami co ROM (`TextCommandProcessor`, `PlaceString`). Jedyna różnica: `text_far` zapisuje numer tekstu
//! zamiast adresu i banku (`$17, lo, hi, $00`).

use std::collections::HashMap;

use rustred_core::data::{Bookshelf, HiddenEvent, HiddenFunction, MapText, Sign, TextBody};

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::text::{keyword, split_args, strip_comment};

/// Najwięcej etykiet tekstów (pokered ma ok. 3 tys.).
const MAX_LABELS: usize = 20_000;
/// Najdłuższy tekst w bajtach.
const MAX_TEXT_BYTES: usize = 4096;

/// Polecenie z etykiety: słowo kluczowe i argumenty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// Słowo kluczowe makra, np. `text`, `line`, `text_far`.
    pub keyword: String,
    /// Argumenty (po przecinkach).
    pub args: Vec<String>,
}

/// Etykieta z poleceniami do następnej etykiety.
pub type Label = (String, Vec<Command>);

/// Zdejmuje cudzysłowy i rozwija `\"`, `\\` w napisie RGBDS; `None`, gdy argument nie jest napisem.
#[must_use]
pub fn unquote(arg: &str) -> Option<String> {
    let inner = arg.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            out.push(chars.next()?);
        } else {
            out.push(c);
        }
    }
    Some(out)
}

/// `charmap "A", $80` → (`"A"`, $80), w kolejności z pliku.
///
/// # Errors
/// Zła wartość bajtu.
pub fn read_charmap(text: &str, consts: &Constants) -> AsmResult<Vec<(String, u8)>> {
    let mut map = Vec::new();
    for line in text.lines() {
        let (word, args) = keyword(strip_comment(line));
        if word != "charmap" {
            continue;
        }
        let args = split_args(args);
        let (Some(name), Some(value)) = (args.first().and_then(|a| unquote(a)), args.get(1)) else {
            continue;
        };
        let value = u8::try_from(consts.eval(value)?)
            .map_err(|_| AsmError::from(ErrorKind::Invalid(format!("charmap {name}"))))?;
        map.push((name, value));
    }
    Ok(map)
}

/// Bajt znaku sterującego z mapy znaków, np. `<LINE>`.
fn control(charmap: &[(String, u8)], name: &str) -> Option<u8> {
    charmap.iter().find(|(n, _)| n == name).map(|(_, b)| *b)
}

/// Koduje napis według `charmap` (najdłuższe dopasowanie).
fn encode(charmap: &[(String, u8)], text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let (len, byte) = charmap
            .iter()
            .filter(|(s, _)| !s.is_empty() && rest.starts_with(s.as_str()))
            .map(|(s, b)| (s.len(), *b))
            .max_by_key(|(l, _)| *l)?;
        out.push(byte);
        rest = rest.get(len..)?;
    }
    Some(out)
}

/// Dzieli plik na etykiety (`Nazwa:` albo `Nazwa::` na początku wiersza) z poleceniami do następnej etykiety.
/// Etykiety lokalne (`.nazwa`) należą do etykiety nadrzędnej.
#[must_use]
pub fn read_labels(text: &str) -> Vec<Label> {
    let mut labels: Vec<Label> = Vec::new();
    for raw in text.lines() {
        let line = strip_comment(raw);
        if line.trim().is_empty() {
            continue;
        }
        let starts_label = !raw.starts_with([' ', '\t', '.']);
        if starts_label && let Some((name, rest)) = line.split_once(':') {
            let name = name.trim();
            if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                labels.push((name.to_owned(), Vec::new()));
                let rest = rest.trim_start_matches(':').trim();
                if !rest.is_empty()
                    && let Some((_, commands)) = labels.last_mut()
                {
                    commands.push(command(rest));
                }
                continue;
            }
        }
        if let Some((_, commands)) = labels.last_mut() {
            commands.push(command(line.trim()));
        }
    }
    labels
}

/// Wiersz → polecenie.
fn command(line: &str) -> Command {
    let (word, args) = keyword(line);
    Command {
        keyword: word.to_owned(),
        args: split_args(args).into_iter().map(str::to_owned).collect(),
    }
}

/// Wspólny zestaw do kodowania tekstów.
pub struct TextEncoder<'a> {
    /// Mapa znaków.
    pub charmap: &'a [(String, u8)],
    /// Stałe pokered.
    pub consts: &'a Constants,
    /// Adresy RAM z `pokered.sym` (dla `text_ram`, `text_decimal`, `text_bcd`), jeśli plik jest.
    pub sym: Option<&'a HashMap<String, u16>>,
    /// Numery etykiet (dla `text_far`).
    pub index: &'a HashMap<String, u16>,
}

impl TextEncoder<'_> {
    /// Koduje polecenia etykiety do bajtów jak makra `macros/scripts/text.asm`.
    #[must_use]
    pub fn encode(&self, commands: &[Command]) -> TextBody {
        match self.encode_inner(commands) {
            Ok(bytes) => TextBody::Bytes(bytes),
            Err(reason) => TextBody::Unsupported(reason),
        }
    }

    /// Kodowanie z opisem błędu.
    #[allow(clippy::too_many_lines)] // jedna gałąź na makro z `macros/scripts/text.asm`
    fn encode_inner(&self, commands: &[Command]) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        for cmd in commands {
            let ctrl =
                |name: &str| control(self.charmap, name).ok_or_else(|| format!("brak {name} w charmap"));
            let finished = match cmd.keyword.as_str() {
                "text" => {
                    out.push(0x00);
                    self.strings(&cmd.args, &mut out)?;
                    false
                }
                "next" | "line" | "para" | "cont" | "page" => {
                    let name = match cmd.keyword.as_str() {
                        "next" => "<NEXT>",
                        "line" => "<LINE>",
                        "para" => "<PARA>",
                        "cont" => "<CONT>",
                        _ => "<PAGE>",
                    };
                    out.push(ctrl(name)?);
                    self.strings(&cmd.args, &mut out)?;
                    false
                }
                "done" => {
                    out.push(ctrl("<DONE>")?);
                    false
                }
                "prompt" => {
                    out.push(ctrl("<PROMPT>")?);
                    false
                }
                "dex" => {
                    out.push(ctrl("<DEXEND>")?);
                    out.push(ctrl("@")?);
                    false
                }
                "text_start" => {
                    out.push(0x00);
                    false
                }
                "text_end" => {
                    out.push(0x50);
                    true
                }
                "text_far" => {
                    let target = cmd.args.first().ok_or("text_far bez etykiety")?;
                    let index = self
                        .index
                        .get(target)
                        .ok_or_else(|| format!("brak etykiety {target}"))?;
                    let [lo, hi] = index.to_le_bytes();
                    out.extend([0x17, lo, hi, 0x00]);
                    false
                }
                "text_low" => single(&mut out, 0x05),
                "text_promptbutton" => single(&mut out, 0x06),
                "text_scroll" => single(&mut out, 0x07),
                "text_asm" => {
                    out.push(0x08);
                    true
                }
                "text_pause" => single(&mut out, 0x0a),
                "text_waitbutton" => single(&mut out, 0x0d),
                "text_dots" => {
                    out.push(0x0c);
                    out.push(self.byte(cmd.args.first().ok_or("text_dots bez liczby")?)?);
                    false
                }
                "text_ram" => {
                    out.push(0x01);
                    self.address(cmd.args.first(), &mut out)?;
                    false
                }
                "text_bcd" => {
                    out.push(0x02);
                    self.address(cmd.args.first(), &mut out)?;
                    out.push(self.byte(cmd.args.get(1).ok_or("text_bcd bez flag")?)?);
                    false
                }
                "text_decimal" => {
                    out.push(0x09);
                    self.address(cmd.args.first(), &mut out)?;
                    let bytes = self.byte(cmd.args.get(1).ok_or("text_decimal bez bajtów")?)?;
                    let digits = self.byte(cmd.args.get(2).ok_or("text_decimal bez cyfr")?)?;
                    out.push(((bytes & 0x0f) << 4) | (digits & 0x0f));
                    false
                }
                "db" => {
                    self.strings(&cmd.args, &mut out)?;
                    false
                }
                "script_mart" => {
                    // `TX_SCRIPT_MART`, liczba przedmiotów, przedmioty, `-1` (ETAP R27, `data/items/marts.asm`).
                    out.push(0xFE);
                    out.push(u8::try_from(cmd.args.len()).map_err(|_| "za dużo przedmiotów w sklepie")?);
                    for item in &cmd.args {
                        out.push(self.byte(item)?);
                    }
                    out.push(0xFF);
                    true
                }
                // `TX_SCRIPT_*` bez argumentów (`macros/scripts/text.asm`; ETAP R37).
                "script_pokecenter_nurse" => single(&mut out, 0xFF),
                "script_bills_pc" => single(&mut out, 0xFD),
                "script_players_pc" => single(&mut out, 0xFC),
                "script_pokecenter_pc" => single(&mut out, 0xF9),
                "script_prize_vendor" => single(&mut out, 0xF7),
                "script_cable_club_receptionist" => single(&mut out, 0xF6),
                "script_vending_machine" => single(&mut out, 0xF5),
                word => {
                    if let Some(byte) = sound(word) {
                        single(&mut out, byte)
                    } else {
                        return Err(format!("polecenie {word}"));
                    }
                }
            };
            if out.len() > MAX_TEXT_BYTES {
                return Err("tekst za długi".into());
            }
            if finished {
                break;
            }
        }
        Ok(out)
    }

    /// Napisy i liczby z argumentów (`"A", "B"`, `$50`).
    fn strings(&self, args: &[String], out: &mut Vec<u8>) -> Result<(), String> {
        for arg in args {
            if let Some(text) = unquote(arg) {
                out.extend(
                    encode(self.charmap, &text).ok_or_else(|| format!("znak spoza charmap w {text:?}"))?,
                );
            } else {
                out.push(self.byte(arg)?);
            }
        }
        Ok(())
    }

    /// Bajt z wyrażenia.
    fn byte(&self, expr: &str) -> Result<u8, String> {
        let value = self.consts.eval(expr).map_err(|e| e.to_string())?;
        u8::try_from(value & 0xff).map_err(|_| format!("bajt {expr}"))
    }

    /// Adres RAM z `pokered.sym` (little endian).
    fn address(&self, name: Option<&String>, out: &mut Vec<u8>) -> Result<(), String> {
        let name = name.ok_or("brak adresu")?;
        let address = self
            .sym
            .and_then(|s| s.get(name.as_str()))
            .ok_or_else(|| format!("adres {name} wymaga pokered.sym"))?;
        out.extend(address.to_le_bytes());
        Ok(())
    }
}

/// Dopisuje bajt; zwraca `false` (tekst trwa dalej).
fn single(out: &mut Vec<u8>, byte: u8) -> bool {
    out.push(byte);
    false
}

/// Bajty poleceń dźwięku w tekście (`TX_SOUND_*`).
fn sound(word: &str) -> Option<u8> {
    Some(match word {
        "sound_get_item_1" | "sound_level_up" => 0x0b,
        "sound_pokedex_rating" => 0x0e,
        "sound_get_item_1_duplicate" => 0x0f,
        "sound_get_item_2" => 0x10,
        "sound_get_key_item" => 0x11,
        "sound_caught_mon" => 0x12,
        "sound_dex_page_added" => 0x13,
        "sound_cry_nidorina" => 0x14,
        "sound_cry_pidgeot" => 0x15,
        "sound_cry_dewgong" => 0x16,
        _ => return None,
    })
}

/// Zbiór etykiet tekstów z wielu plików: pierwsza definicja wygrywa (etykiety pokered są globalne i unikalne).
///
/// # Errors
/// Za dużo etykiet.
pub fn collect_labels(
    files: impl IntoIterator<Item = String>,
) -> AsmResult<(Vec<Label>, HashMap<String, u16>)> {
    let mut labels: Vec<Label> = Vec::new();
    let mut index = HashMap::new();
    for text in files {
        for (name, commands) in read_labels(&text) {
            if index.contains_key(&name) {
                continue;
            }
            if labels.len() >= MAX_LABELS {
                return Err(ErrorKind::Invalid("za dużo etykiet tekstów".into()).into());
            }
            let number = u16::try_from(labels.len())
                .map_err(|_| AsmError::from(ErrorKind::Invalid("etykiety".into())))?;
            index.insert(name.clone(), number);
            labels.push((name, commands));
        }
    }
    Ok((labels, index))
}

/// `<Mapa>_TextPointers`: lista (stała `TEXT_…`, etykieta) z `dw_const Etykieta, TEXT_…` albo `dw Etykieta`
/// (wpis bez stałej: stała = etykieta; ETAP R26 — `ViridianMart_TextPointers`).
#[must_use]
pub fn read_text_pointers(text: &str, map_label: &str) -> Vec<(String, String)> {
    read_pointer_table(text, &format!("{map_label}_TextPointers:"))
}

/// `<Mapa>_TextPointers2`: druga tabela tekstów, którą skrypt mapy wpisuje do `wCurMapTextPtr` (ETAP R26:
/// `ViridianMart_TextPointers2` po dostarczeniu paczki, `OaksLab_TextPointers2` po Poké Ballach od Oaka).
#[must_use]
pub fn read_text_pointers2(text: &str, map_label: &str) -> Vec<(String, String)> {
    read_pointer_table(text, &format!("{map_label}_TextPointers2:"))
}

/// Wpisy tabeli wskaźników tekstów od etykiety `start` (`def_text_pointers` i `const_def` pomijane).
fn read_pointer_table(text: &str, start: &str) -> Vec<(String, String)> {
    let mut inside = false;
    let mut entries = Vec::new();
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if !inside {
            inside = line.starts_with(start);
            continue;
        }
        if line.is_empty() || line == "def_text_pointers" {
            continue;
        }
        let (word, args) = keyword(line);
        let args = split_args(args);
        match (word, args.first(), args.get(1)) {
            ("dw_const", Some(target), Some(name)) => {
                entries.push(((*name).to_owned(), (*target).to_owned()));
            }
            ("dw", Some(target), None) => entries.push(((*target).to_owned(), (*target).to_owned())),
            ("const_def", ..) => {}
            _ => break,
        }
    }
    entries
}

/// Tabliczki z pliku obiektów: `bg_event x, y, TEXT_…` → (x, y, stała).
///
/// # Errors
/// Złe współrzędne.
pub fn read_bg_events(text: &str, consts: &Constants) -> AsmResult<Vec<(u8, u8, String)>> {
    let mut events = Vec::new();
    for line in text.lines() {
        let (word, args) = keyword(strip_comment(line));
        if word != "bg_event" {
            continue;
        }
        let args = split_args(args);
        let (Some(x), Some(y), Some(name)) = (args.first(), args.get(1), args.get(2)) else {
            return Err(ErrorKind::Invalid("bg_event: oczekiwano 3 argumentów".into()).into());
        };
        let coord = |e: &str| -> AsmResult<u8> {
            u8::try_from(consts.eval(e)?).map_err(|_| ErrorKind::Invalid(format!("bg_event {e}")).into())
        };
        events.push((coord(x)?, coord(y)?, (*name).to_owned()));
    }
    Ok(events)
}

/// Tabliczki mapy z numerami tekstów (pozycja stałej w `TextPointers` + 1).
#[must_use]
pub fn signs(bg_events: &[(u8, u8, String)], pointers: &[(String, String)]) -> Vec<Sign> {
    bg_events
        .iter()
        .filter_map(|(x, y, name)| {
            let position = pointers.iter().position(|(n, _)| n == name)?;
            let text_id = u8::try_from(position.checked_add(1)?).ok()?;
            Some(Sign {
                x: *x,
                y: *y,
                text_id,
            })
        })
        .collect()
}

/// Wpisy `TextPointers` jako numery tekstów.
#[must_use]
pub fn map_texts<S: std::hash::BuildHasher>(
    pointers: &[(String, String)],
    index: &HashMap<String, u16, S>,
) -> Vec<MapText> {
    pointers
        .iter()
        .map(|(_, target)| {
            index
                .get(target)
                .map_or_else(|| MapText::Missing(target.clone()), |i| MapText::Text(*i))
        })
        .collect()
}

/// Surowy wpis `hidden_event`: X, Y, nazwa procedury, argument.
pub type RawHiddenEvent = (u8, u8, String, u8);

/// Ukryte obiekty: mapa (stała) → lista `hidden_event x, y, Funkcja, argument` (oraz `hidden_text_predef`).
///
/// # Errors
/// Złe współrzędne albo argument.
pub fn read_hidden_events(text: &str, consts: &Constants) -> AsmResult<HashMap<String, Vec<RawHiddenEvent>>> {
    let mut maps: HashMap<String, Vec<RawHiddenEvent>> = HashMap::new();
    let mut current: Option<String> = None;
    // Stałe zdefiniowane w samym pliku (np. `DEF ANY_FACING EQU $d0`).
    let mut local = consts.clone();
    for line in text.lines() {
        let line = strip_comment(line).trim();
        if line.starts_with("DEF ") && line.contains(" EQU ") {
            local.read(line)?;
        }
    }
    let consts = &local;
    for line in text.lines() {
        let (word, args) = keyword(strip_comment(line));
        let args = split_args(args);
        match word {
            "hidden_events_for" => current = args.first().map(|s| (*s).to_owned()),
            "hidden_event" | "hidden_text_predef" => {
                let (Some(map), Some(x), Some(y), Some(function)) =
                    (current.as_ref(), args.first(), args.get(1), args.get(2))
                else {
                    continue;
                };
                let byte = |e: &str| -> AsmResult<u8> {
                    u8::try_from(consts.eval(e)? & 0xff)
                        .map_err(|_| ErrorKind::Invalid(format!("hidden_event {e}")).into())
                };
                let argument = if word == "hidden_event" {
                    args.get(3).map_or(Ok(0), |a| byte(a))?
                } else {
                    0
                };
                let name = if word == "hidden_event" {
                    (*function).to_owned()
                } else {
                    format!("{function}/{}", args.get(3).unwrap_or(&""))
                };
                maps.entry(map.clone())
                    .or_default()
                    .push((byte(x)?, byte(y)?, name, argument));
            }
            _ => {}
        }
    }
    Ok(maps)
}

/// Procedury ukrytych obiektów postaci `call EnableAutoTextBoxDrawing` + `tx_pre_jump Tekst` → nazwa tekstu.
#[must_use]
pub fn predef_text_functions(labels: &[Label]) -> HashMap<String, String> {
    labels
        .iter()
        .filter_map(|(name, commands)| match commands.as_slice() {
            [first, second, ..]
                if first.keyword == "call"
                    && first
                        .args
                        .first()
                        .is_some_and(|a| a == "EnableAutoTextBoxDrawing")
                    && second.keyword == "tx_pre_jump" =>
            {
                Some((name.clone(), second.args.first()?.clone()))
            }
            _ => None,
        })
        .collect()
}

/// Ukryte obiekty mapy z rozpoznanymi procedurami.
#[must_use]
pub fn hidden_events<S: std::hash::BuildHasher, T: std::hash::BuildHasher>(
    raw: &[RawHiddenEvent],
    predef: &HashMap<String, String, S>,
    predef_ids: &[String],
    banks: &HashMap<String, u8, T>,
) -> Vec<HiddenEvent> {
    raw.iter()
        .map(|(x, y, function, argument)| {
            // `hidden_text_predef X, Y, Funkcja, Tekst` (`db_tx_pre Tekst`): argument = numer tekstu predef.
            let (function, argument) = match function.split_once('/') {
                Some((name, text)) => (
                    &name.to_owned(),
                    predef_ids
                        .iter()
                        .position(|p| p == text)
                        .and_then(|i| u8::try_from(i.checked_add(1)?).ok())
                        .unwrap_or(0),
                ),
                None => (function, *argument),
            };
            let name = function;
            let function = predef
                .get(function)
                .and_then(|text| predef_ids.iter().position(|p| p == text))
                .and_then(|i| u8::try_from(i.checked_add(1)?).ok())
                .map_or_else(
                    || HiddenFunction::Other(function.clone()),
                    HiddenFunction::PredefText,
                );
            let bank = banks.get(name.as_str()).copied().unwrap_or(0);
            HiddenEvent {
                x: *x,
                y: *y,
                function,
                argument,
                bank,
            }
        })
        .collect()
}

/// `bookshelf_tile TILESET, $kafelek, Tekst`.
///
/// # Errors
/// Nieznany tileset albo zły kafelek.
pub fn read_bookshelves(text: &str, consts: &Constants, predef_ids: &[String]) -> AsmResult<Vec<Bookshelf>> {
    let mut shelves = Vec::new();
    for line in text.lines() {
        let (word, args) = keyword(strip_comment(line));
        if word != "bookshelf_tile" {
            continue;
        }
        let args = split_args(args);
        let (Some(tileset), Some(tile), Some(label)) = (args.first(), args.get(1), args.get(2)) else {
            return Err(ErrorKind::Invalid("bookshelf_tile: oczekiwano 3 argumentów".into()).into());
        };
        let byte = |e: &str| -> AsmResult<u8> {
            u8::try_from(consts.eval(e)?)
                .map_err(|_| ErrorKind::Invalid(format!("bookshelf_tile {e}")).into())
        };
        let text = predef_ids
            .iter()
            .position(|p| p == label)
            .and_then(|i| u8::try_from(i.checked_add(1)?).ok())
            .ok_or_else(|| AsmError::from(ErrorKind::Missing((*label).to_owned())))?;
        shelves.push(Bookshelf {
            tileset: byte(tileset)?,
            tile: byte(tile)?,
            text,
        });
    }
    Ok(shelves)
}

/// `TextPredefs`: etykiety z `add_tx_pre Etykieta` w kolejności (id predef = pozycja + 1).
#[must_use]
pub fn read_text_predefs(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let (word, args) = keyword(strip_comment(line));
            (word == "add_tx_pre").then(|| args.trim().to_owned())
        })
        .collect()
}

/// `TextBoxCoordTable` (`db ID, x1, y1, x2, y2`) i `TextBoxTextAndCoordTable` (`text_box_text ID, x1, y1, x2, y2,
/// Napis, x, y`) z `data/text_boxes.asm` (ETAP R9a). `index` zamienia etykietę napisu na numer tekstu.
///
/// # Errors
/// Nieznana stała, zła liczba argumentów, brak etykiety napisu, więcej niż 64 ramki.
pub fn read_text_boxes(
    text: &str,
    consts: &Constants,
    index: &HashMap<String, u16, impl std::hash::BuildHasher>,
) -> AsmResult<Vec<rustred_core::data::TextBox>> {
    let mut out = Vec::new();
    let mut table = "";
    let value = |v: &str| -> AsmResult<u8> {
        u8::try_from(consts.eval(v)?)
            .map_err(|_| AsmError::from(ErrorKind::Invalid(format!("{v}: poza bajtem"))))
    };
    for raw in text.lines() {
        let line = strip_comment(raw);
        let (word, args) = crate::text::keyword(line);
        if !line.starts_with(char::is_whitespace) && word.ends_with(':') {
            table = word.trim_end_matches(':');
            continue;
        }
        let list = crate::text::split_args(args);
        match (table, word, list.as_slice()) {
            ("TextBoxCoordTable", "db", [id, x1, y1, x2, y2]) => out.push(rustred_core::data::TextBox {
                id: value(id)?,
                corners: [value(x1)?, value(y1)?, value(x2)?, value(y2)?],
                text: None,
            }),
            ("TextBoxTextAndCoordTable", "text_box_text", [id, x1, y1, x2, y2, label, tx, ty]) => {
                let label_index = *index
                    .get(*label)
                    .ok_or_else(|| AsmError::from(ErrorKind::Missing((*label).to_owned())))?;
                out.push(rustred_core::data::TextBox {
                    id: value(id)?,
                    corners: [value(x1)?, value(y1)?, value(x2)?, value(y2)?],
                    text: Some((label_index, value(tx)?, value(ty)?)),
                });
            }
            _ => {}
        }
        if out.len() > 64 {
            return Err(ErrorKind::Invalid("za dużo ramek".into()).into());
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn charmap() -> Vec<(String, u8)> {
        [
            ("A", 0x80),
            ("B", 0x81),
            (" ", 0x7f),
            ("<LINE>", 0x4f),
            ("<DONE>", 0x57),
            ("@", 0x50),
            ("<PLAYER>", 0x52),
            ("'s", 0xbd),
            ("'", 0xe0),
        ]
        .iter()
        .map(|(s, b)| ((*s).to_owned(), *b))
        .collect()
    }

    #[test]
    fn koduje_jak_makra_text_line_done_text_far() {
        let consts = Constants::new();
        let labels = read_labels(
            "_X::\n\ttext \"AB <PLAYER>'s\"\n\tline \"B\"\n\tdone\n\nY:\n\ttext_far _X\n\ttext_end\n",
        );
        let index: HashMap<String, u16> = labels
            .iter()
            .enumerate()
            .map(|(i, (n, _))| (n.clone(), u16::try_from(i).unwrap()))
            .collect();
        let map = charmap();
        let enc = TextEncoder {
            charmap: &map,
            consts: &consts,
            sym: None,
            index: &index,
        };
        assert_eq!(
            enc.encode(&labels[0].1),
            TextBody::Bytes(vec![0, 0x80, 0x81, 0x7f, 0x52, 0xbd, 0x4f, 0x81, 0x57])
        );
        assert_eq!(
            enc.encode(&labels[1].1),
            TextBody::Bytes(vec![0x17, 0, 0, 0, 0x50])
        );
    }

    #[test]
    fn script_mart_jak_makro() {
        let consts = Constants::new();
        let index = HashMap::new();
        let map = charmap();
        let enc = TextEncoder {
            charmap: &map,
            consts: &consts,
            sym: None,
            index: &index,
        };
        let labels = read_labels("ShopText::\n\tscript_mart $04, $0B, 15\n");
        assert_eq!(
            enc.encode(&labels[0].1),
            TextBody::Bytes(vec![0xFE, 3, 0x04, 0x0B, 15, 0xFF])
        );
        let labels = read_labels("N::\n\tscript_pokecenter_nurse\nK:\n\tscript_cable_club_receptionist\n");
        assert_eq!(enc.encode(&labels[0].1), TextBody::Bytes(vec![0xFF]));
        assert_eq!(enc.encode(&labels[1].1), TextBody::Bytes(vec![0xF6]));
    }

    #[test]
    fn nieznane_polecenie_i_znak_to_brak_obslugi_a_nie_panika() {
        let consts = Constants::new();
        let index = HashMap::new();
        let map = charmap();
        let enc = TextEncoder {
            charmap: &map,
            consts: &consts,
            sym: None,
            index: &index,
        };
        let labels = read_labels("Z:\n\ttext \"Ż\"\n\nW:\n\tfoo\n\nV:\n\ttext_ram wPlayerName\n");
        for (_, commands) in &labels {
            assert!(matches!(enc.encode(commands), TextBody::Unsupported(_)));
        }
    }

    #[test]
    fn wskazniki_tekstow_i_tabliczki() {
        let script = "Pallet_TextPointers:\n\tdef_text_pointers\n\tdw_const OakText, TEXT_OAK\n\tdw_const SignText, TEXT_SIGN\n\nOakText:\n";
        let pointers = read_text_pointers(script, "Pallet");
        let mart = "Mart_TextPointers:\n\tdw HiText\n\tconst_def 2\n\tdw_const ParcelText, TEXT_PARCEL\n\n\
                    Mart_TextPointers2:\n\tdef_text_pointers\n\tdw_const ClerkText, TEXT_CLERK\n";
        assert_eq!(
            read_text_pointers(mart, "Mart"),
            vec![
                ("HiText".to_owned(), "HiText".to_owned()),
                ("TEXT_PARCEL".to_owned(), "ParcelText".to_owned())
            ]
        );
        assert_eq!(
            read_text_pointers2(mart, "Mart"),
            vec![("TEXT_CLERK".to_owned(), "ClerkText".to_owned())]
        );
        assert_eq!(pointers.len(), 2);
        let bg = vec![(7, 9, "TEXT_SIGN".to_owned())];
        assert_eq!(
            signs(&bg, &pointers),
            vec![Sign {
                x: 7,
                y: 9,
                text_id: 2
            }]
        );
    }

    proptest::proptest! {
        #[test]
        fn dowolny_plik_nie_powoduje_paniki(text in "[ -~\\n\\t]{0,400}") {
            let consts = Constants::new();
            let labels = read_labels(&text);
            let index = HashMap::new();
            let map = charmap();
            let enc = TextEncoder { charmap: &map, consts: &consts, sym: None, index: &index };
            for (_, commands) in &labels {
                let _ = enc.encode(commands);
            }
            let _ = read_text_pointers(&text, "X");
            let _ = read_text_pointers2(&text, "X");
            let _ = read_bg_events(&text, &consts);
            let _ = read_hidden_events(&text, &consts);
        }
    }
}
