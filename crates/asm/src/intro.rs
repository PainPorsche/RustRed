//! Dane intro, ekranu tytułowego i obrazki Pokémonów z tytułu (ETAP R7a).
//!
//! Grafiki są czytane z PNG i układane tak, jak robi to `Makefile` pokered przy budowaniu `.2bpp` (`--columns`,
//! `tools/gfx --remove-duplicates --preserve`, `--trim-whitespace`); tabele animacji — z linii `db`/`dbsprite`.

use rustred_core::data::{IntroData, MonPic, OamEntry, Tile};

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::fs::{FileKind, PokeredDir};
use crate::image::{IndexedImage, decode_png, remove_duplicates, trim_whitespace};
use crate::tables::{read_label_bytes, read_pointer_table, rows};
use crate::text::{keyword, split_args, strip_comment};

/// Najwięcej obrazków Pokémonów wczytywanych z `TitleMons`.
const MAX_TITLE_MONS: usize = 32;
/// Rozmiar `.tilemap` intro (7 × 7 kafelków).
const GENGAR_TILEMAP_LEN: usize = 49;
/// `tools/gfx --preserve=0x19,0x76` dla `gfx/intro/gengar.2bpp` (`Makefile`).
const GENGAR_PRESERVE: [usize; 2] = [0x19, 0x76];
/// Pusty kafelek (`ds TILE_SIZE, $00`).
const BLANK: Tile = [0; 64];

/// Obrazek PNG z nazwą pliku w błędzie.
pub(crate) fn image(dir: &PokeredDir, file: &str) -> AsmResult<IndexedImage> {
    decode_png(&dir.read(file, FileKind::Png)?).map_err(|e| e.in_file(file))
}

/// Tekst pliku `.asm`.
fn asm(dir: &PokeredDir, file: &str) -> AsmResult<String> {
    dir.read_text(file, FileKind::Asm)
}

/// Bajty tabeli po etykiecie z nazwą pliku w błędzie.
fn table(text: &str, file: &str, label: &str, consts: &Constants) -> AsmResult<Vec<u8>> {
    read_label_bytes(text, label, consts).map_err(|e| e.in_file(file))
}

/// Błąd danych z nazwą pliku.
fn invalid(file: &str, what: impl Into<String>) -> AsmError {
    AsmError::from(ErrorKind::Invalid(what.into())).in_file(file)
}

/// Wpisy OAM (`dbsprite`) po etykiecie.
fn oam(text: &str, file: &str, label: &str, consts: &Constants) -> AsmResult<Vec<OamEntry>> {
    rows::<4>(&table(text, file, label, consts)?, label).map_err(|e| e.in_file(file))
}

/// Pary bajtów do znacznika `end` na pozycji parzystej (`IntroNidorinoAnimation*`, `ANIMATION_END`).
fn pairs_until(bytes: &[u8], end: u8, file: &str, label: &str) -> AsmResult<Vec<(u8, u8)>> {
    let mut out = Vec::new();
    for pair in bytes.chunks(2) {
        match pair {
            [first, ..] if *first == end => return Ok(out),
            [a, b] => out.push((*a, *b)),
            _ => break,
        }
    }
    Err(invalid(file, format!("{label}: brak końca animacji")))
}

/// Stałe `DEF X EQU …` zdefiniowane w samym pliku (np. `ANIMATION_END` w `engine/movie/intro.asm`).
fn local_constants(consts: &Constants, text: &str, file: &str) -> AsmResult<Constants> {
    let mut local = consts.clone();
    let mut defs = String::new();
    for line in text.lines().filter(|l| l.trim_start().starts_with("DEF ")) {
        defs.push_str(line);
        defs.push('\n');
    }
    local.read(&defs).map_err(|e| e.in_file(file))?;
    Ok(local)
}

/// Wczytuje dane intro i ekranu tytułowego.
///
/// # Errors
/// Błąd odczytu albo parsowania z nazwą pliku; zła liczba kafelków, zły rozmiar tilemapy.
pub fn load_intro_data(dir: &PokeredDir, consts: &Constants) -> AsmResult<IntroData> {
    let mut data = IntroData::default();
    load_splash(dir, consts, &mut data)?;
    load_title(dir, consts, &mut data)?;
    // Obrazki z tytułu i NIDORINO z przemowy Oaka (ETAP R7b, `LoadFlippedFrontSpriteByMonIndex`).
    let mut species = data.title_mons.clone();
    species.push(u8::try_from(consts.require("NIDORINO")?).map_err(|_| invalid("constants", "NIDORINO"))?);
    let (mut fronts, backs) = load_mon_pics(dir, consts, &species)?;
    // ETAP R44: skamieliny w muzeum (`GetMonHeader` — `FOSSIL_KABUTOPS`, `FOSSIL_AERODACTYL`).
    let pics = asm(dir, "gfx/pics.asm")?;
    for (label, name) in [
        ("FossilKabutopsPic", "FOSSIL_KABUTOPS"),
        ("FossilAerodactylPic", "FOSSIL_AERODACTYL"),
    ] {
        let id = u8::try_from(consts.require(name)?).map_err(|_| invalid("constants", name))?;
        fronts.push(read_pic(dir, &pics, label, id, name)?);
    }
    data.mon_pics = fronts;
    data.mon_back_pics = backs;
    Ok(data)
}

/// Grafiki i tabele `PlayShootingStar`, `AnimateShootingStar` i walki Nidorino z Gengarem.
fn load_splash(dir: &PokeredDir, consts: &Constants, data: &mut IntroData) -> AsmResult<()> {
    let logo = image(dir, "gfx/splash/copyright.png")?.tiles();
    data.copyright_logo_len = logo.len();
    data.copyright = logo;
    data.copyright
        .extend(image(dir, "gfx/title/gamefreak_inc.png")?.tiles());

    data.gamefreak_intro = image(dir, "gfx/splash/gamefreak_presents.png")?.tiles();
    data.gamefreak_intro
        .extend(image(dir, "gfx/splash/gamefreak_logo.png")?.tiles());
    data.gamefreak_intro.push(BLANK);

    data.gengar = remove_duplicates(
        &image(dir, "gfx/intro/gengar.png")?.tiles_columns(),
        &GENGAR_PRESERVE,
    );
    data.gengar.push(BLANK);
    let mut frame_len = None;
    for n in 1..=3 {
        let tiles = image(dir, &format!("gfx/intro/red_nidorino_{n}.png"))?.tiles_columns();
        frame_len.get_or_insert(tiles.len());
        data.nidorino.extend(tiles);
    }
    data.nidorino_frame_len = frame_len
        .and_then(|n| u8::try_from(n).ok())
        .ok_or_else(|| invalid("gfx/intro/red_nidorino_1.png", "za dużo kafelków"))?;
    for n in 1..=3 {
        let file = format!("gfx/intro/gengar_{n}.tilemap");
        let map = dir.read(&file, FileKind::Blocks)?;
        if map.len() != GENGAR_TILEMAP_LEN {
            return Err(invalid(&file, format!("oczekiwano {GENGAR_TILEMAP_LEN} bajtów")));
        }
        data.gengar_tilemaps.push(map);
    }

    let intro_file = "engine/movie/intro.asm";
    let intro = asm(dir, intro_file)?;
    let local = local_constants(consts, &intro, intro_file)?;
    let end =
        u8::try_from(local.require("ANIMATION_END")?).map_err(|_| invalid(intro_file, "ANIMATION_END"))?;
    for n in 0..=7 {
        let label = format!("IntroNidorinoAnimation{n}");
        let bytes = table(&intro, intro_file, &label, &local)?;
        data.nidorino_animations
            .push(pairs_until(&bytes, end, intro_file, &label)?);
    }

    let anim = image(dir, "gfx/battle/move_anim_1.png")?.tiles();
    let anim = trim_whitespace(&anim);
    let star = |i: usize| {
        anim.get(i)
            .copied()
            .ok_or_else(|| invalid("gfx/battle/move_anim_1.png", "za mało kafelków"))
    };
    data.star_tiles = vec![star(3)?, star(19)?];
    data.star_tiles
        .extend(image(dir, "gfx/splash/falling_star.png")?.tiles());

    let splash_file = "engine/movie/splash.asm";
    let splash = asm(dir, splash_file)?;
    data.gamefreak_logo_oam = oam(&splash, splash_file, "GameFreakLogoOAMData", consts)?;
    data.shooting_star_oam = oam(&splash, splash_file, "GameFreakShootingStarOAMData", consts)?;
    data.small_star_oam = oam(&splash, splash_file, "SmallStarsOAM", consts)?
        .first()
        .copied()
        .ok_or_else(|| invalid(splash_file, "SmallStarsOAM: pusta tabela"))?;
    for (_, target) in read_pointer_table(&splash, "SmallStarsWaveCoordsPointerTable", consts)
        .map_err(|e| e.in_file(splash_file))?
    {
        let bytes = table(&splash, splash_file, &target, consts)?;
        // `.smallStarsInnerLoop`: najwyżej 4 pary, `-1` kończy falę wcześniej.
        let wave = bytes
            .chunks(2)
            .take(4)
            .take_while(|p| p.first() != Some(&0xFF))
            .filter_map(|p| match p {
                [y, x] => Some((*y, *x)),
                _ => None,
            })
            .collect();
        data.small_star_waves.push(wave);
    }
    Ok(())
}

/// Grafiki i tabele `DisplayTitleScreen`, `TitleScroll` i `TitleMons`.
fn load_title(dir: &PokeredDir, consts: &Constants, data: &mut IntroData) -> AsmResult<()> {
    data.pokemon_logo = image(dir, "gfx/title/pokemon_logo.png")?.tiles();
    data.version = image(dir, "gfx/title/red_version.png")?.tiles();
    data.player = image(dir, "gfx/title/player.png")?.tiles();

    let title_file = "engine/movie/title.asm";
    let title = asm(dir, title_file)?;
    data.copyright_text = table(&title, title_file, "CopyrightTextString", consts)?;
    data.title_copyright_tiles = table(&title, title_file, ".tileScreenCopyrightTiles", consts)?;
    let scrolls = table(&title, title_file, ".TitleScreenPokemonLogoYScrolls", consts)?;
    data.logo_y_scrolls = pairs_until(&scrolls, 0, title_file, ".TitleScreenPokemonLogoYScrolls")?;
    data.version_text = table(&title, title_file, "VersionOnTitleScreenText", consts)?;

    let scroll_file = "engine/movie/title2.asm";
    let scroll = asm(dir, scroll_file)?;
    for (slot, label) in
        data.title_scroll
            .iter_mut()
            .zip(["TitleScroll_In", "TitleScroll_Out", "TitleScroll_WaitBall"])
    {
        let mut bytes = table(&scroll, scroll_file, label, consts)?;
        if bytes.pop() != Some(0) {
            return Err(invalid(scroll_file, format!("{label}: brak końcowego 0")));
        }
        *slot = bytes;
    }
    data.title_ball_y = table(&scroll, scroll_file, "TitleBallYTable", consts)?;

    let mons_file = "data/pokemon/title_mons.asm";
    data.title_mons = table(&asm(dir, mons_file)?, mons_file, "TitleMons", consts)?;
    if data.title_mons.is_empty() || data.title_mons.len() > MAX_TITLE_MONS {
        return Err(invalid(mons_file, "zła liczba Pokémonów"));
    }
    for (slot, name) in data.starters.iter_mut().zip(["STARTER1", "STARTER2", "STARTER3"]) {
        *slot = u8::try_from(consts.require(name)?).map_err(|_| invalid(mons_file, name))?;
    }
    Ok(())
}

/// Obrazki z przodu i z tyłu wszystkich gatunków (ETAP R9a; wcześniej tylko `species`): gatunek → plik statystyk
/// (`db DEX_X`) → `dw XPicFront, XPicBack` → `gfx/pics.asm` (`XPicFront:: INCBIN "….pic"`) → PNG. Gatunki
/// z `species` muszą mieć obrazek.
fn load_mon_pics(
    dir: &PokeredDir,
    consts: &Constants,
    species: &[u8],
) -> AsmResult<(Vec<MonPic>, Vec<MonPic>)> {
    let pics_file = "gfx/pics.asm";
    // Mew ma obrazki w osobnym pliku (`data/pokemon/mew.asm`), dołączonym do banku w `main.asm`.
    let pics = format!("{}\n{}", asm(dir, pics_file)?, asm(dir, "data/pokemon/mew.asm")?);
    let mut out: Vec<MonPic> = Vec::new();
    let mut backs: Vec<MonPic> = Vec::new();
    for name in dir.list_files("data/pokemon/base_stats", "asm")? {
        let file = format!("data/pokemon/base_stats/{name}");
        let text = asm(dir, &file)?;
        let mut dex = None;
        let mut front = None;
        let mut back = None;
        for raw in text.lines() {
            let (word, args) = keyword(strip_comment(raw));
            match word {
                "db" if dex.is_none() => {
                    dex = split_args(args)
                        .first()
                        .and_then(|a| a.strip_prefix("DEX_"))
                        .map(str::to_owned);
                }
                "dw" if front.is_none() => {
                    let list = split_args(args);
                    front = list.first().map(|s| (*s).to_owned());
                    back = list.get(1).map(|s| (*s).to_owned());
                }
                _ => {}
            }
        }
        let (Some(dex), Some(front)) = (dex, front) else {
            return Err(invalid(&file, "brak `db DEX_…` albo `dw …PicFront`"));
        };
        let id = u8::try_from(consts.require(&dex)?).map_err(|_| invalid(&file, "numer gatunku"))?;
        if out.iter().any(|p| p.species == id) {
            continue;
        }
        out.push(read_pic(dir, &pics, &front, id, &dex)?);
        if let Some(back) = back {
            backs.push(read_pic(dir, &pics, &back, id, &dex)?);
        }
        if out.len() > 256 {
            return Err(invalid("data/pokemon/base_stats", "za dużo gatunków"));
        }
    }
    if let Some(missing) = species.iter().find(|s| !out.iter().any(|p| p.species == **s)) {
        return Err(invalid(
            "data/pokemon/base_stats",
            format!("brak obrazka gatunku {missing}"),
        ));
    }
    Ok((out, backs))
}

/// Obrazek z etykiety `gfx/pics.asm` (`label:: INCBIN "….pic"` → PNG obok), najwyżej 7×7 kafelków.
pub(crate) fn read_pic(
    dir: &PokeredDir,
    pics: &str,
    label: &str,
    species: u8,
    name: &str,
) -> AsmResult<MonPic> {
    let pics_file = "gfx/pics.asm";
    let path = pic_path(pics, label).ok_or_else(|| invalid(pics_file, format!("brak {label}")))?;
    let png = path
        .strip_suffix(".pic")
        .map(|p| format!("{p}.png"))
        .ok_or_else(|| invalid(pics_file, format!("{label}: oczekiwano .pic")))?;
    let img = image(dir, &png)?;
    let (width, height) = (img.width_tiles(), img.height_tiles());
    if !(1..=7).contains(&width) || !(1..=7).contains(&height) {
        return Err(invalid(&png, "obrazek większy niż 7×7 kafelków"));
    }
    Ok(MonPic {
        species,
        name: name.to_owned(),
        width: u8::try_from(width).unwrap_or(7),
        height: u8::try_from(height).unwrap_or(7),
        tiles: img.tiles(),
    })
}

/// Ścieżka z `Etykieta:: INCBIN "ścieżka"` w `gfx/pics.asm`.
pub(crate) fn pic_path(text: &str, label: &str) -> Option<String> {
    text.lines().find_map(|raw| {
        let line = strip_comment(raw);
        let rest = line.strip_prefix(label)?.strip_prefix("::")?;
        let (word, args) = keyword(rest.trim_start());
        (word == "INCBIN").then(|| args.trim().trim_matches('"').to_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pary_animacji_do_znacznika() {
        assert_eq!(
            pairs_until(&[0, 0, 0xFE, 2, 80], 80, "f", "l").unwrap(),
            vec![(0, 0), (0xFE, 2)]
        );
        assert!(pairs_until(&[1, 2], 80, "f", "l").is_err());
    }

    #[test]
    fn sciezka_obrazka() {
        let text =
            "RhydonPicFront::      INCBIN \"gfx/pokemon/front/rhydon.pic\"\nRhydonPicBack:: INCBIN \"x\"\n";
        assert_eq!(
            pic_path(text, "RhydonPicFront").as_deref(),
            Some("gfx/pokemon/front/rhydon.pic")
        );
        assert_eq!(pic_path(text, "Rhydon"), None);
    }
}
