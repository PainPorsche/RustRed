//! Dane czasu efektów dźwiękowych banku walki (ETAP R17): nagłówki `SFX_Headers_2` i bajty efektów z sekcji
//! „Sound Effects 2” i „Music 2” (`audio.asm`, `audio/headers/sfxheaders*.asm`, `audio/sfx/*.asm`), numery efektów
//! (`constants/music_constants.asm`), `MoveSoundTable` (`data/moves/sfx.asm`) i `CryData`
//! (`data/pokemon/cries.asm`).
//!
//! Makra poleceń dźwięku (`macros/scripts/audio.asm`) są tu składane do bajtów jak przez RGBDS — silnik czasu
//! (`rustred_core::audio::engine_2`) czyta je bajt po bajcie jak `Audio2_GetNextMusicByte`. Adresy w nagłówkach
//! i w `sound_call`/`sound_loop` to przesunięcia w [`SfxData::code`].

use std::collections::HashMap;

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::fs::{FileKind, PokeredDir};
use crate::text::{keyword, split_args, strip_comment};
use rustred_core::data::SfxData;

/// Najwięcej bajtów kodu efektów (jeden bank ROM).
const MAX_CODE: usize = 0x4000;
/// Najwięcej plików w sekcji efektów.
const MAX_FILES: usize = 400;
/// Najwięcej wierszy tabel `MoveSoundTable` i `CryData`.
const MAX_ROWS: usize = 256;

/// Błąd danych z nazwą pliku.
fn invalid(file: &str, what: impl Into<String>) -> AsmError {
    AsmError::from(ErrorKind::Invalid(what.into())).in_file(file)
}

/// Tekst pliku `.asm`.
fn asm(dir: &PokeredDir, file: &str) -> AsmResult<String> {
    dir.read_text(file, FileKind::Asm)
}

/// Wartość argumentu makra: nazwa nuty (`C_` … `B_`) albo wyrażenie stałych.
fn value(consts: &Constants, arg: &str, file: &str) -> AsmResult<i32> {
    const NOTES: [&str; 12] = [
        "C_", "C#", "D_", "D#", "E_", "F_", "F#", "G_", "G#", "A_", "A#", "B_",
    ];
    if let Some(n) = NOTES.iter().position(|n| *n == arg.trim()) {
        return i32::try_from(n).map_err(|_| invalid(file, "nuta"));
    }
    consts.eval(arg.trim()).map_err(|e| e.in_file(file))
}

/// Najniższy bajt wartości.
fn low(v: i32) -> u8 {
    u8::try_from(v.rem_euclid(256)).unwrap_or(0)
}

/// `dn a, b` (dwie czwórki bitów).
fn dn(a: i32, b: i32) -> u8 {
    (low(a) & 0xF) << 4 | (low(b) & 0xF)
}

/// Czwórka bitów „zanik” w zapisie znak–moduł (`%1000 | -x` dla ujemnych).
fn fade(v: i32) -> i32 {
    if v < 0 {
        8 | v.checked_neg().unwrap_or(0)
    } else {
        v
    }
}

/// Polecenie jednej linii pliku efektu: bajty z miejscami na adresy etykiet (`Err(etykieta)` = 2 bajty adresu).
enum Piece {
    /// Gotowy bajt.
    Byte(u8),
    /// Adres etykiety (little endian, 2 bajty).
    Label(String),
}

/// Składa makro dźwięku `word` z argumentami `args` (etykiety lokalne z prefiksem `global`).
fn assemble(
    word: &str,
    args: &[&str],
    global: &str,
    consts: &Constants,
    file: &str,
) -> AsmResult<Vec<Piece>> {
    use Piece::{Byte, Label};
    let arg = |i: usize| -> AsmResult<i32> {
        let a = args
            .get(i)
            .ok_or_else(|| invalid(file, format!("{word}: brak argumentu")))?;
        value(consts, a, file)
    };
    let label = |i: usize| -> AsmResult<String> {
        let a = args
            .get(i)
            .ok_or_else(|| invalid(file, format!("{word}: brak etykiety")))?
            .trim();
        Ok(if a.starts_with('.') {
            format!("{global}{a}")
        } else {
            a.to_owned()
        })
    };
    let n = |v: i32| Byte(low(v));
    Ok(match word {
        "pitch_sweep" => vec![Byte(0x10), Byte(dn(arg(0)?, fade(arg(1)?)))],
        "square_note" => {
            let f = arg(3)?;
            vec![
                n(0x20 | arg(0)?),
                Byte(dn(arg(1)?, fade(arg(2)?))),
                n(f),
                n(f >> 8),
            ]
        }
        "noise_note" => vec![n(0x20 | arg(0)?), Byte(dn(arg(1)?, fade(arg(2)?))), n(arg(3)?)],
        "note" => vec![Byte(dn(arg(0)?, arg(1)?.saturating_sub(1)))],
        "drum_note" => vec![n(0xB0 | arg(1)?.saturating_sub(1)), n(arg(0)?)],
        "rest" => vec![n(0xC0 | arg(0)?.saturating_sub(1))],
        "note_type" => vec![n(0xD0 | arg(0)?), Byte(dn(arg(1)?, fade(arg(2)?)))],
        "drum_speed" => vec![n(0xD0 | arg(0)?)],
        "octave" => vec![n(0xE0 | 8_i32.saturating_sub(arg(0)?))],
        "toggle_perfect_pitch" => vec![Byte(0xE8)],
        "vibrato" => vec![Byte(0xEA), n(arg(0)?), Byte(dn(arg(1)?, arg(2)?))],
        "pitch_slide" => vec![
            Byte(0xEB),
            n(arg(0)?.saturating_sub(1)),
            Byte(dn(8_i32.saturating_sub(arg(1)?), arg(2)?)),
        ],
        "duty_cycle" => vec![Byte(0xEC), n(arg(0)?)],
        "tempo" => {
            let t = arg(0)?;
            vec![Byte(0xED), n(t >> 8), n(t)]
        }
        "stereo_panning" => vec![Byte(0xEE), Byte(dn(arg(0)?, arg(1)?))],
        "unknownmusic0xef" => vec![Byte(0xEF), n(arg(0)?)],
        "volume" => vec![Byte(0xF0), Byte(dn(arg(0)?, arg(1)?))],
        "execute_music" => vec![Byte(0xF8)],
        "duty_cycle_pattern" => vec![
            Byte(0xFC),
            n(arg(0)? << 6 | arg(1)? << 4 | arg(2)? << 2 | arg(3)?),
        ],
        "sound_call" => vec![Byte(0xFD), Label(label(0)?)],
        "sound_loop" => vec![Byte(0xFE), n(arg(0)?), Label(label(1)?)],
        "sound_ret" => vec![Byte(0xFF)],
        "db" => args
            .iter()
            .map(|a| value(consts, a, file).map(|v| Byte(low(v))))
            .collect::<AsmResult<_>>()?,
        _ => return Err(invalid(file, format!("nieznane polecenie dźwięku {word}"))),
    })
}

/// Długość polecenia w bajtach.
fn size(pieces: &[Piece]) -> usize {
    pieces
        .iter()
        .map(|p| match p {
            Piece::Byte(_) => 1,
            Piece::Label(_) => 2,
        })
        .sum()
}

/// Pliki `INCLUDE` sekcji `section` z `audio.asm`.
fn section_files(text: &str, section: &str) -> AsmResult<Vec<String>> {
    let mut inside = false;
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        let (word, args) = keyword(line);
        if word == "SECTION" {
            inside = args.starts_with(&format!("\"{section}\""));
        } else if inside && word == "INCLUDE" {
            // Tylko efekty (`audio/sfx/`); próbki fali (`audio/wave_samples.asm`) nie są poleceniami.
            let file = args.trim().trim_matches('"');
            if file.starts_with("audio/sfx/") {
                out.push(file.to_owned());
            }
            if out.len() > MAX_FILES {
                return Err(invalid("audio.asm", "za dużo plików"));
            }
        }
    }
    if out.is_empty() {
        return Err(invalid("audio.asm", format!("brak sekcji {section}")));
    }
    Ok(out)
}

/// Składa pliki efektów: kod i adresy etykiet (przesunięcia w kodzie).
fn assemble_files(
    dir: &PokeredDir,
    files: &[String],
    consts: &Constants,
) -> AsmResult<(Vec<u8>, HashMap<String, u16>)> {
    let mut lines = Vec::new(); // (etykieta albo polecenie, plik)
    let mut labels = HashMap::new();
    let mut pc = 0_usize;
    for file in files {
        let text = asm(dir, file)?;
        let mut global = String::new();
        for raw in text.lines() {
            let line = strip_comment(raw).trim();
            if line.is_empty() {
                continue;
            }
            let (word, args) = keyword(line);
            if let Some(name) = word.strip_suffix(':') {
                let name = name.trim_end_matches(':');
                let full = if name.starts_with('.') {
                    format!("{global}{name}")
                } else {
                    name.clone_into(&mut global);
                    name.to_owned()
                };
                let at = u16::try_from(pc).map_err(|_| invalid(file, "za dużo kodu"))?;
                labels.insert(full, at);
                if !args.is_empty() {
                    return Err(invalid(file, "polecenie po etykiecie"));
                }
                continue;
            }
            let pieces = assemble(word, &split_args(args), &global, consts, file)?;
            pc = pc
                .checked_add(size(&pieces))
                .filter(|&p| p <= MAX_CODE)
                .ok_or_else(|| invalid(file, "za dużo kodu"))?;
            lines.push((pieces, file.clone()));
        }
    }
    let mut code = Vec::with_capacity(pc);
    for (pieces, file) in lines {
        for piece in pieces {
            match piece {
                Piece::Byte(b) => code.push(b),
                Piece::Label(name) => {
                    let at = labels
                        .get(&name)
                        .ok_or_else(|| invalid(&file, format!("brak etykiety {name}")))?;
                    code.extend(at.to_le_bytes());
                }
            }
        }
    }
    Ok((code, labels))
}

/// Nagłówki efektów: bajty (adresy kanałów z `labels`, gdy podane) i przesunięcia etykiet nagłówków.
fn read_headers(
    text: &str,
    file: &str,
    consts: &Constants,
    labels: Option<&HashMap<String, u16>>,
) -> AsmResult<(Vec<u8>, HashMap<String, usize>)> {
    let mut bytes = Vec::new();
    let mut offsets = HashMap::new();
    let mut count = 0_i32;
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        let (word, args) = keyword(line);
        if let Some(name) = word.strip_suffix(':') {
            offsets.insert(name.trim_end_matches(':').to_owned(), bytes.len());
            continue;
        }
        let args = split_args(args);
        match word {
            "channel_count" => {
                count = value(consts, args.first().copied().unwrap_or(""), file)?.saturating_sub(1);
            }
            "channel" => {
                let k = value(consts, args.first().copied().unwrap_or(""), file)?;
                let target = args.get(1).map_or("", |a| a.trim());
                bytes.push(dn(count << 2, k.saturating_sub(1)));
                count = 0;
                let at = match labels {
                    Some(l) => *l
                        .get(target)
                        .ok_or_else(|| invalid(file, format!("brak kanału {target}")))?,
                    None => 0,
                };
                bytes.extend(at.to_le_bytes());
            }
            "db" => {
                for a in args {
                    bytes.push(low(value(consts, a, file)?));
                }
            }
            "" => {}
            other => return Err(invalid(file, format!("nieznana linia nagłówka {other}"))),
        }
        if bytes.len() > MAX_CODE {
            return Err(invalid(file, "za dużo nagłówków"));
        }
    }
    Ok((bytes, offsets))
}

/// Numery efektów: `music_const NAZWA, Etykieta` (przesunięcie etykiety w jednym z plików nagłówków / 3)
/// i `DEF NAZWA EQUS "SFX_X [+ n]"`.
fn read_ids(text: &str, headers: &[HashMap<String, usize>]) -> AsmResult<Vec<(String, u8)>> {
    let file = "constants/music_constants.asm";
    let mut ids: Vec<(String, u8)> = Vec::new();
    let mut defs = Vec::new();
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        let (word, args) = keyword(line);
        if word == "music_const" {
            let parts = split_args(args);
            let (Some(name), Some(label)) = (parts.first(), parts.get(1)) else {
                return Err(invalid(file, "zły music_const"));
            };
            if let Some(off) = headers.iter().find_map(|h| h.get(label.trim())) {
                let id = u8::try_from(off / 3).map_err(|_| invalid(file, "numer poza bajtem"))?;
                ids.push((name.trim().to_owned(), id));
            }
        } else if word == "DEF" {
            let (name, rest) = keyword(args);
            let (kind, expr) = keyword(rest);
            if kind == "EQUS" {
                defs.push((name.to_owned(), expr.trim().trim_matches('"').to_owned()));
            }
        }
        if ids.len() > 512 || defs.len() > 64 {
            return Err(invalid(file, "za dużo stałych"));
        }
    }
    // `DEF … EQUS` stoją przed `music_const`, do których się odwołują — liczone po wszystkich.
    for (name, expr) in defs {
        let (base, plus) = match expr.split_once('+') {
            Some((b, p)) => (
                b.trim(),
                p.trim().parse::<u8>().map_err(|_| invalid(file, "zły DEF"))?,
            ),
            None => (expr.trim(), 0),
        };
        if let Some(&(_, id)) = ids.iter().find(|(n, _)| n == base) {
            let id = id
                .checked_add(plus)
                .ok_or_else(|| invalid(file, "numer poza bajtem"))?;
            ids.push((name, id));
        }
    }
    Ok(ids)
}

/// Wiersze `macro a, b, c` tabeli (pierwszy argument — nazwa efektu z `ids`, przeliczona przez `map`).
fn read_rows(
    text: &str,
    file: &str,
    macro_name: &str,
    ids: &[(String, u8)],
    consts: &Constants,
    map: impl Fn(u8) -> Option<u8>,
) -> AsmResult<Vec<[u8; 3]>> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        if word != macro_name {
            continue;
        }
        let parts = split_args(args);
        let name = parts.first().map_or("", |a| a.trim());
        let id = ids
            .iter()
            .find(|(n, _)| n == name)
            .and_then(|&(_, id)| map(id))
            .ok_or_else(|| invalid(file, format!("nieznany efekt {name}")))?;
        let b = value(consts, parts.get(1).copied().unwrap_or(""), file)?;
        let c = value(consts, parts.get(2).copied().unwrap_or(""), file)?;
        out.push([id, low(b), low(c)]);
        if out.len() > MAX_ROWS {
            return Err(invalid(file, "za długa tabela"));
        }
    }
    Ok(out)
}

/// Wczytuje dane czasu efektów dźwiękowych banku walki.
///
/// # Errors
/// Błąd odczytu albo parsowania z nazwą pliku: nieznane polecenie, brak etykiety, przekroczony limit, brak stałej.
pub fn load_sfx_data(dir: &PokeredDir, consts: &Constants) -> AsmResult<SfxData> {
    // Efekty banku walki: sekcja „Sound Effects 2” i efekty z sekcji „Music 2” (np. `SFX_Level_Up`).
    let audio = asm(dir, "audio.asm")?;
    let mut files = section_files(&audio, "Sound Effects 2")?;
    files.extend(section_files(&audio, "Music 2")?);
    let (mut code, labels) = assemble_files(dir, &files, consts)?;
    let cry_ret = u16::try_from(code.len()).map_err(|_| invalid("audio.asm", "za dużo kodu"))?;
    code.push(0xFF); // `Audio2_CryRet: sound_ret`
    let mut offsets = Vec::new();
    let mut headers = Vec::new();
    for n in 1..=3 {
        let file = format!("audio/headers/sfxheaders{n}.asm");
        let text = asm(dir, &file)?;
        let (bytes, off) = read_headers(&text, &file, consts, (n == 2).then_some(&labels))?;
        if n == 2 {
            headers = bytes;
        }
        offsets.push(off);
    }
    let ids = read_ids(&asm(dir, "constants/music_constants.asm")?, &offsets)?;
    let get = |name: &str| {
        ids.iter()
            .find(|(n, _)| n == name)
            .map(|&(_, id)| id)
            .ok_or_else(|| invalid("constants/music_constants.asm", format!("brak {name}")))
    };
    let cry_sfx_start = get("CRY_SFX_START")?;
    let sounds_file = "data/moves/sfx.asm";
    let move_sounds = read_rows(&asm(dir, sounds_file)?, sounds_file, "db", &ids, consts, Some)?;
    let cries_file = "data/pokemon/cries.asm";
    let cries = read_rows(
        &asm(dir, cries_file)?,
        cries_file,
        "mon_cry",
        &ids,
        consts,
        |id| id.checked_sub(cry_sfx_start).map(|d| d / 3),
    )?;
    let label = |name: &str| {
        labels
            .get(name)
            .copied()
            .ok_or_else(|| invalid("audio.asm", format!("brak etykiety {name}")))
    };
    let pokeflute = [
        label("SFX_Pokeflute_Ch5")?,
        label("SFX_Pokeflute_Ch6")?,
        label("SFX_Pokeflute_Ch7")?,
    ];
    Ok(SfxData {
        pokeflute,
        cry_sfx_end: get("CRY_SFX_END")?,
        battle_sfx_start: get("BATTLE_SFX_START")?,
        battle_sfx_end: get("BATTLE_SFX_END")?,
        noise_instruments_end: get("NOISE_INSTRUMENTS_END")?,
        cry_sfx_start,
        headers,
        code,
        cry_ret,
        ids,
        move_sounds,
        cries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makra_skladane_jak_rgbds() {
        let consts = Constants::new();
        let bytes = |w: &str, a: &[&str]| -> Vec<u8> {
            assemble(w, a, "G", &consts, "t")
                .unwrap()
                .into_iter()
                .filter_map(|p| match p {
                    Piece::Byte(b) => Some(b),
                    Piece::Label(_) => None,
                })
                .collect()
        };
        assert_eq!(
            bytes("square_note", &["12", "10", "1", "2000"]),
            [0x2C, 0xA1, 0xD0, 0x07]
        );
        assert_eq!(bytes("noise_note", &["2", "15", "-4", "68"]), [0x22, 0xFC, 68]);
        assert_eq!(bytes("note", &["F_", "4"]), [0x53]);
        assert_eq!(bytes("note_type", &["6", "11", "4"]), [0xD6, 0xB4]);
        assert_eq!(bytes("octave", &["4"]), [0xE4]);
        assert_eq!(bytes("tempo", &["256"]), [0xED, 0x01, 0x00]);
        assert_eq!(bytes("duty_cycle_pattern", &["3", "3", "1", "1"]), [0xFC, 0xF5]);
        assert_eq!(bytes("rest", &["3"]), [0xC2]);
        assert!(assemble("nieznane", &[], "G", &consts, "t").is_err());
    }
}
