//! Dane przemowy Oaka, wyboru imion i ekranu wpisywania imienia (ETAP R7b).
//!
//! Obrazki trenerów i gracza (`gfx/pics.asm`, `gfx/player.asm`), ikony Pokémonów z `MonPartySpritePointers`
//! (kafelki od etykiety tak, jak leżą w ROM-ie), alfabety, imiona z `constants/player_constants.asm` (wersja RED)
//! i `NewGameWarp`.

use rustred_core::data::{MonPic, OakSpeechData, Tile};

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::fs::{FileKind, PokeredDir};
use crate::intro::{image, pic_path};
use crate::maps::read_incbins;
use crate::tables::read_label_bytes;
use crate::text::{keyword, split_args, strip_comment};

/// Najwięcej kopii w `MonPartySpritePointers` (pokered: 28).
const MAX_ICON_COPIES: usize = 64;
/// Najwięcej kafelków jednej kopii ikony.
const MAX_ICON_TILES: usize = 16;
/// Najdłuższe imię z listy (`PLAYER_NAME_LENGTH − 1` = 7, z zapasem na `NEW NAME`).
const MAX_NAME_LEN: usize = 10;

/// Błąd danych w pliku `file`.
fn invalid(file: &str, what: impl Into<String>) -> AsmError {
    AsmError::from(ErrorKind::Invalid(what.into())).in_file(file)
}

/// Treść pliku `.asm`.
fn asm(dir: &PokeredDir, file: &str) -> AsmResult<String> {
    dir.read_text(file, FileKind::Asm)
}

/// Wczytuje dane przemowy Oaka i ekranu imienia.
///
/// # Errors
/// Brak pliku albo etykiety, zły PNG, wartości spoza zakresu, przekroczone limity.
pub fn load_oak_speech_data(dir: &PokeredDir, consts: &Constants) -> AsmResult<OakSpeechData> {
    let byte = |name: &str| -> AsmResult<u8> {
        u8::try_from(consts.require(name)?).map_err(|_| invalid("constants", format!("{name} poza bajtem")))
    };
    let speech_file = "engine/movie/oak_speech/oak_speech.asm";
    let icons_file = "engine/gfx/mon_icons.asm";
    let icons = asm(dir, icons_file)?;
    let names = player_names(
        &asm(dir, "constants/player_constants.asm")?,
        "constants/player_constants.asm",
    )?;
    let new_name_file = "data/player/names.asm";
    let new_name = first_string(&asm(dir, new_name_file)?, "DefaultNamesPlayer")
        .ok_or_else(|| invalid(new_name_file, "DefaultNamesPlayer: brak napisu"))?;
    let title_file = "engine/movie/title.asm";
    let title = asm(dir, title_file)?;
    let debug = |label: &str| -> AsmResult<String> {
        first_string(&title, label)
            .map(|s| s.trim_end_matches('@').to_owned())
            .ok_or_else(|| invalid(title_file, format!("{label}: brak napisu")))
    };
    let alphabet_file = "data/text/alphabets.asm";
    let alphabets = asm(dir, alphabet_file)?;
    let alphabet = |label: &str| -> AsmResult<String> {
        let text = all_strings(&alphabets, label);
        if text.is_empty() {
            return Err(invalid(alphabet_file, format!("{label}: brak napisów")));
        }
        Ok(text)
    };
    let mut player_names = vec![new_name.clone()];
    player_names.extend(names.0);
    let mut rival_names = vec![new_name];
    rival_names.extend(names.1);
    Ok(OakSpeechData {
        pics: load_pics(dir)?,
        fade_palettes: dc_bytes(&asm(dir, speech_file)?, "IntroFadePalettes")
            .map_err(|e| e.in_file(speech_file))?,
        red_sprite: rom_tiles(dir, "gfx/sprites.asm", "RedSprite", 0, 12)?,
        party_icon_copies: load_icon_copies(dir, consts, &icons)?,
        party_mon_speeds: read_label_bytes(&icons, "PartyMonSpeeds", consts)
            .map_err(|e| e.in_file(icons_file))?,
        hp_bar_status: rom_tiles(dir, "gfx/font.asm", "HpBarAndStatusGraphics", 0, usize::MAX)?,
        ed_tile: rom_tiles(dir, "engine/menus/naming_screen.asm", "ED_Tile", 0, 1)?,
        alphabets: [alphabet("UpperCaseAlphabet")?, alphabet("LowerCaseAlphabet")?],
        player_names,
        rival_names,
        debug_names: [debug("DebugNewGamePlayerName")?, debug("DebugNewGameRivalName")?],
        new_game_warp: new_game_warp(dir, consts)?,
        nidorino: byte("NIDORINO")?,
        nidorina: byte("NIDORINA")?,
        potion: byte("POTION")?,
    })
}

/// Obrazki przemowy: wymiary z PNG (jak nagłówek `.pic`), kafelki wiersz po wierszu.
fn load_pics(dir: &PokeredDir) -> AsmResult<Vec<MonPic>> {
    let mut out = Vec::new();
    for (file, labels) in [
        ("gfx/pics.asm", &["ProfOakPic", "Rival1Pic"][..]),
        ("gfx/player.asm", &["RedPicFront", "ShrinkPic1", "ShrinkPic2"][..]),
    ] {
        let text = asm(dir, file)?;
        for label in labels {
            let path = pic_path(&text, label).ok_or_else(|| invalid(file, format!("brak {label}")))?;
            let png = path
                .strip_suffix(".pic")
                .map(|p| format!("{p}.png"))
                .ok_or_else(|| invalid(file, format!("{label}: oczekiwano .pic")))?;
            let img = image(dir, &png)?;
            let (width, height) = (img.width_tiles(), img.height_tiles());
            if !(1..=7).contains(&width) || !(1..=7).contains(&height) {
                return Err(invalid(&png, "obrazek większy niż 7×7 kafelków"));
            }
            out.push(MonPic {
                species: 0,
                name: (*label).to_owned(),
                width: u8::try_from(width).unwrap_or(7),
                height: u8::try_from(height).unwrap_or(7),
                tiles: img.tiles(),
            });
        }
    }
    Ok(out)
}

/// `count` kafelków od etykiety `label` (+ `offset` kafelków) z pliku z `INCBIN`-ami: gdy grafika jest krótsza,
/// dalsze kafelki to kolejne grafiki tej samej sekcji (jak w ROM-ie). `usize::MAX` = cała grafika etykiety.
fn rom_tiles(dir: &PokeredDir, file: &str, label: &str, offset: usize, count: usize) -> AsmResult<Vec<Tile>> {
    let text = asm(dir, file)?;
    let mut entries: Vec<(usize, Vec<String>, String)> = Vec::new();
    for (section, chunk) in text.split("\nSECTION").enumerate() {
        entries.extend(
            read_incbins(chunk)
                .into_iter()
                .map(|(labels, path)| (section, labels, path)),
        );
    }
    let index = entries
        .iter()
        .position(|(_, labels, _)| labels.iter().any(|l| l == label))
        .ok_or_else(|| AsmError::from(ErrorKind::Missing(label.to_owned())).in_file(file))?;
    let section = entries.get(index).map_or(0, |(s, _, _)| *s);
    let want = offset.saturating_add(count);
    let mut tiles = Vec::new();
    for (entry_section, _, path) in entries.iter().skip(index) {
        if *entry_section != section || (tiles.len() >= want && count != usize::MAX) {
            break;
        }
        let png = path
            .rsplit_once('.')
            .map(|(stem, _)| format!("{stem}.png"))
            .ok_or_else(|| invalid(file, format!("{label}: zła ścieżka {path}")))?;
        tiles.extend(image(dir, &png)?.tiles());
        if count == usize::MAX {
            break;
        }
    }
    let end = if count == usize::MAX { tiles.len() } else { want };
    tiles
        .get(offset..end)
        .map(<[Tile]>::to_vec)
        .ok_or_else(|| invalid(file, format!("{label}: za mało kafelków")))
}

/// `MonPartySpritePointers` (`data/icon_pointers.asm`): kopie `CopyVideoData` w kolejności z tabeli.
fn load_icon_copies(dir: &PokeredDir, consts: &Constants, icons: &str) -> AsmResult<Vec<(u16, Vec<Tile>)>> {
    let file = "data/icon_pointers.asm";
    let text = asm(dir, file)?;
    let mut out = Vec::new();
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        if word != "mon_icon_header" {
            continue;
        }
        let args = split_args(args);
        let [label, offset, count, dest] = args.as_slice() else {
            return Err(invalid(file, "mon_icon_header wymaga 4 argumentów"));
        };
        let number = |v: &str| -> AsmResult<usize> {
            usize::try_from(consts.eval(v).map_err(|e| e.in_file(file))?)
                .map_err(|_| invalid(file, format!("wartość ujemna: {v}")))
        };
        let (offset, count) = (number(offset)?, number(count)?);
        if count == 0 || count > MAX_ICON_TILES {
            return Err(invalid(file, format!("{label}: zła liczba kafelków")));
        }
        let dest =
            u16::try_from(number(dest)?).map_err(|_| invalid(file, format!("{label}: kafelek VRAM")))?;
        let tiles = if label.ends_with("Sprite") {
            rom_tiles(dir, "gfx/sprites.asm", label, offset, count)?
        } else {
            icon_tiles(dir, consts, icons, label, offset, count)?
        };
        out.push((dest, tiles));
        if out.len() > MAX_ICON_COPIES {
            return Err(invalid(file, "za dużo kopii"));
        }
    }
    if out.is_empty() {
        return Err(invalid(file, "brak mon_icon_header"));
    }
    Ok(out)
}

/// Kafelki ikony z `engine/gfx/mon_icons.asm`: `Etykieta: INCBIN "plik.2bpp", INC_FRAME_n` (przesunięcie i długość
/// w bajtach z `DEF INC_FRAME_n EQUS "…"`) albo cały plik.
fn icon_tiles(
    dir: &PokeredDir,
    consts: &Constants,
    icons: &str,
    label: &str,
    offset: usize,
    count: usize,
) -> AsmResult<Vec<Tile>> {
    let file = "engine/gfx/mon_icons.asm";
    let line = icons
        .lines()
        .map(strip_comment)
        .find_map(|l| l.trim().strip_prefix(label)?.strip_prefix(':').map(str::trim))
        .ok_or_else(|| AsmError::from(ErrorKind::Missing(label.to_owned())).in_file(file))?;
    let (word, args) = keyword(line.trim_start_matches(':').trim());
    if !word.eq_ignore_ascii_case("INCBIN") {
        return Err(invalid(file, format!("{label}: oczekiwano INCBIN")));
    }
    let args = split_args(args);
    let path = args.first().map_or("", |p| p.trim_matches('"'));
    let png = path
        .strip_suffix(".2bpp")
        .map(|p| format!("{p}.png"))
        .ok_or_else(|| invalid(file, format!("{label}: oczekiwano .2bpp")))?;
    let tiles = image(dir, &png)?.tiles();
    // Przesunięcie i długość w bajtach (16 bajtów na kafelek).
    let (start, len) = match args.get(1) {
        None => (0, tiles.len()),
        Some(frame) => {
            let def = icons
                .lines()
                .map(strip_comment)
                .find_map(|l| {
                    let (word, rest) = keyword(l.trim());
                    let rest = (word == "DEF").then_some(rest)?;
                    let (name, value) = rest.split_once("EQUS")?;
                    (name.trim() == *frame).then(|| value.trim().trim_matches('"').to_owned())
                })
                .ok_or_else(|| invalid(file, format!("brak DEF {frame} EQUS")))?;
            let values = split_args(&def)
                .into_iter()
                .map(|v| consts.eval(v).ok().and_then(|n| usize::try_from(n).ok()))
                .collect::<Option<Vec<usize>>>()
                .ok_or_else(|| invalid(file, format!("{frame}: złe wartości")))?;
            let [start, len] = values.as_slice() else {
                return Err(invalid(file, format!("{frame}: oczekiwano 2 wartości")));
            };
            (start / 16, len / 16)
        }
    };
    let own = tiles
        .get(start..start.saturating_add(len))
        .ok_or_else(|| invalid(&png, "za mało kafelków"))?;
    own.get(offset..offset.saturating_add(count))
        .map(<[Tile]>::to_vec)
        .ok_or_else(|| invalid(file, format!("{label}: za mało kafelków")))
}

/// Bajty linii `dc a, b, c, d` po etykiecie `label` (`macros/gfx.asm`: kolor 3 − … w 2 bitach, od lewej).
fn dc_bytes(text: &str, label: &str) -> AsmResult<Vec<u8>> {
    let mut found = false;
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if line.strip_suffix(':').is_some_and(|l| l == label) {
            found = true;
            continue;
        }
        if !found || line.is_empty() {
            continue;
        }
        let (word, args) = keyword(line);
        if word != "dc" {
            break;
        }
        let mut value = 0_u8;
        let values = split_args(args);
        if values.len() != 4 {
            return Err(ErrorKind::Invalid(format!("{label}: dc wymaga 4 kolorów")).into());
        }
        for v in values {
            let color = v
                .parse::<u8>()
                .ok()
                .filter(|c| *c < 4)
                .ok_or_else(|| AsmError::from(ErrorKind::Invalid(format!("{label}: zły kolor {v}"))))?;
            value = (value << 2) | color;
        }
        out.push(value);
    }
    if out.is_empty() {
        return Err(AsmError::new(ErrorKind::Missing(label.to_owned())));
    }
    Ok(out)
}

/// Treść napisu `"…"` z argumentu.
fn quoted(arg: &str) -> Option<&str> {
    arg.trim().strip_prefix('"')?.strip_suffix('"')
}

/// Pierwszy napis `db "…"` po etykiecie `label`.
fn first_string(text: &str, label: &str) -> Option<String> {
    let mut lines = text.lines().map(strip_comment).skip_while(|l| {
        l.trim()
            .strip_suffix(':')
            .is_none_or(|n| n.trim_end_matches(':') != label)
    });
    lines.next()?;
    lines.find_map(|l| {
        let (word, args) = keyword(l.trim());
        (word == "db").then(|| {
            split_args(args)
                .first()
                .and_then(|a| quoted(a))
                .map(str::to_owned)
        })?
    })
}

/// Wszystkie napisy `db "…"` po etykiecie `label` aż do następnej etykiety, sklejone.
fn all_strings(text: &str, label: &str) -> String {
    let mut out = String::new();
    let mut found = false;
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if let Some(name) = line.strip_suffix(':') {
            if found {
                break;
            }
            found = name == label;
            continue;
        }
        let (word, args) = keyword(line);
        if found && word == "db" {
            split_args(args)
                .iter()
                .filter_map(|a| quoted(a))
                .for_each(|s| out.push_str(s));
        }
    }
    out
}

/// Imiona `PLAYERNAMEn` i `RIVALNAMEn` (`DEF … EQUS "…"`) z bloku `IF DEF(_RED)`.
fn player_names(text: &str, file: &str) -> AsmResult<(Vec<String>, Vec<String>)> {
    let mut in_red = false;
    let (mut player, mut rival) = (Vec::new(), Vec::new());
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        let upper = line.to_ascii_uppercase();
        if upper.starts_with("IF ") {
            in_red = upper.contains("DEF(_RED)");
            continue;
        }
        if upper == "ENDC" {
            in_red = false;
            continue;
        }
        if !in_red {
            continue;
        }
        let Some(rest) = line.strip_prefix("DEF ") else {
            continue;
        };
        let Some((name, value)) = rest.split_once("EQUS") else {
            continue;
        };
        let value =
            quoted(value).ok_or_else(|| invalid(file, format!("{}: oczekiwano napisu", name.trim())))?;
        if value.is_empty() || value.len() > MAX_NAME_LEN {
            return Err(invalid(file, format!("{}: złe imię", name.trim())));
        }
        let name = name.trim();
        if name.starts_with("PLAYERNAME") {
            player.push(value.to_owned());
        } else if name.starts_with("RIVALNAME") {
            rival.push(value.to_owned());
        }
    }
    if player.is_empty() || player.len() != rival.len() {
        return Err(invalid(file, "brak imion wersji RED"));
    }
    Ok((player, rival))
}

/// `NewGameWarp` (`data/maps/special_warps.asm`): `special_warp_spec mapa, x, y, tileset`.
fn new_game_warp(dir: &PokeredDir, consts: &Constants) -> AsmResult<[u8; 4]> {
    let file = "data/maps/special_warps.asm";
    let text = asm(dir, file)?;
    let line = text
        .lines()
        .map(strip_comment)
        .skip_while(|l| l.trim() != "NewGameWarp:")
        .nth(1)
        .ok_or_else(|| AsmError::from(ErrorKind::Missing("NewGameWarp".to_owned())).in_file(file))?;
    let (word, args) = keyword(line.trim());
    if word != "special_warp_spec" {
        return Err(invalid(file, "NewGameWarp: oczekiwano special_warp_spec"));
    }
    let mut out = [0_u8; 4];
    let args = split_args(args);
    if args.len() != 4 {
        return Err(invalid(file, "special_warp_spec wymaga 4 argumentów"));
    }
    for (slot, arg) in out.iter_mut().zip(args) {
        *slot = u8::try_from(consts.eval(arg).map_err(|e| e.in_file(file))?)
            .map_err(|_| invalid(file, format!("{arg} poza bajtem")))?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palety_dc() {
        let text = "IntroFadePalettes:\n\tdc 1, 1, 1, 0\n\tdc 3, 2, 1, 0\n\nMovePicLeft:\n";
        assert_eq!(
            dc_bytes(text, "IntroFadePalettes").unwrap(),
            vec![0b0101_0100, 0b1110_0100]
        );
        assert!(dc_bytes("X:\n\tdc 4, 0, 0, 0\n", "X").is_err());
        assert!(dc_bytes("X:\n\tdc 1, 0\n", "X").is_err());
    }

    #[test]
    fn imiona_wersji_red() {
        let text = "IF DEF(_RED)\nDEF PLAYERNAME1 EQUS \"RED\"\nDEF RIVALNAME1 EQUS \"BLUE\"\nENDC\n\
                    IF DEF(_BLUE)\nDEF PLAYERNAME1 EQUS \"BLUE\"\nDEF RIVALNAME1 EQUS \"RED\"\nENDC\n";
        assert_eq!(
            player_names(text, "f").unwrap(),
            (vec!["RED".to_owned()], vec!["BLUE".to_owned()])
        );
        assert!(player_names("IF DEF(_RED)\nDEF PLAYERNAME1 EQUS \"ABCDEFGHIJKL\"\nENDC\n", "f").is_err());
    }

    #[test]
    fn napisy_po_etykiecie() {
        let text = "A:\n\tdb \"abc\"\n\tdb \"de@\"\n\nB:\n\tdb \"x\"\n";
        assert_eq!(all_strings(text, "A"), "abcde@");
        assert_eq!(first_string(text, "B").as_deref(), Some("x"));
        assert_eq!(first_string(text, "C"), None);
    }
}
