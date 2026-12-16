//! Palety Super Game Boya (ETAP R34, opcja launchera #25 „Jakość PAIN / BEST”).
//!
//! Źródła: `data/sgb/sgb_palettes.asm` (`SuperPalettes`: `RGB r,g,b, …` — 4 kolory po 5 bitów na kanał, bloki
//! `IF DEF(_RED)` jak przy `make red`), `constants/palette_constants.asm` (`PAL_*`), `constants/map_constants.asm`
//! i `constants/tileset_constants.asm` (stałe `SetPal_Overworld` z `engine/gfx/palettes.asm`).

use rustred_core::data::SgbData;

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::fs::{FileKind, PokeredDir};
use crate::text::{keyword, split_args};

/// Plik z paletami.
const FILE: &str = "data/sgb/sgb_palettes.asm";
/// Najwięcej palet (`NUM_SGB_PALS` w pokered to 37).
const MAX_PALETTES: usize = 64;

/// Błąd „zła wartość” w pliku.
fn invalid(what: impl Into<String>) -> AsmError {
    AsmError::from(ErrorKind::Invalid(what.into())).in_file(FILE)
}

/// Czyta `SuperPalettes` z tekstu pliku (tylko linie aktywne w wersji RED).
///
/// # Errors
/// [`ErrorKind::Invalid`] przy linii `RGB` bez dokładnie 12 wartości 0–31, za wielu paletach albo nieobsługiwanym
/// warunku `IF`; [`ErrorKind::Missing`], gdy nie ma żadnej palety.
pub fn read_super_palettes(text: &str) -> AsmResult<Vec<[[u8; 3]; 4]>> {
    let mut result = Vec::new();
    for line in crate::battle::active_lines(text, FILE)? {
        let (word, args) = keyword(line);
        if !word.eq_ignore_ascii_case("RGB") {
            continue;
        }
        let values: Vec<u8> = split_args(args)
            .iter()
            .map(|v| v.trim().parse::<u8>().ok().filter(|n| *n <= 31))
            .collect::<Option<Vec<u8>>>()
            .ok_or_else(|| invalid(format!("RGB: wartość spoza 0–31: {args}")))?;
        let [r0, g0, b0, r1, g1, b1, r2, g2, b2, r3, g3, b3] = values.as_slice() else {
            return Err(invalid(format!("RGB: oczekiwano 12 wartości: {args}")));
        };
        if result.len() >= MAX_PALETTES {
            return Err(invalid("za dużo palet"));
        }
        result.push([[*r0, *g0, *b0], [*r1, *g1, *b1], [*r2, *g2, *b2], [*r3, *g3, *b3]]);
    }
    if result.is_empty() {
        return Err(AsmError::from(ErrorKind::Missing("SuperPalettes".into())).in_file(FILE));
    }
    Ok(result)
}

/// Palety SGB i stałe `SetPal_Overworld`.
///
/// # Errors
/// Błąd odczytu albo parsowania; brak stałej; liczba palet różna od `NUM_SGB_PALS`; paleta `PAL_*` używana przez `SetPal_Overworld` (miasta, trasa,
/// `PAL_GRAYMON`, `PAL_CAVE`) spoza `SuperPalettes`.
pub fn load_sgb_data(dir: &PokeredDir, consts: &Constants) -> AsmResult<SgbData> {
    let palettes = read_super_palettes(&dir.read_text(FILE, FileKind::Asm)?)?;
    let byte = |name: &str| -> AsmResult<u8> {
        let value = consts.require(name)?;
        u8::try_from(value).map_err(|_| invalid(format!("{name} = {value}")))
    };
    let data = SgbData {
        pal_route: byte("PAL_ROUTE")?,
        pal_graymon: byte("PAL_GRAYMON")?,
        pal_cave: byte("PAL_CAVE")?,
        cemetery: byte("CEMETERY")?,
        cavern: byte("CAVERN")?,
        num_city_maps: byte("NUM_CITY_MAPS")?,
        first_indoor_map: byte("FIRST_INDOOR_MAP")?,
        cerulean_cave_2f: byte("CERULEAN_CAVE_2F")?,
        cerulean_cave_1f: byte("CERULEAN_CAVE_1F")?,
        loreleis_room: byte("LORELEIS_ROOM")?,
        brunos_room: byte("BRUNOS_ROOM")?,
        palettes,
    };
    let expected = consts.require("NUM_SGB_PALS")?;
    if usize::try_from(expected).ok() != Some(data.palettes.len()) {
        return Err(invalid(format!(
            "SuperPalettes: {} palet, NUM_SGB_PALS = {expected}",
            data.palettes.len()
        )));
    }
    // Miasto o numerze < NUM_CITY_MAPS ma paletę numer + 1, więc potrzebne są palety 0…NUM_CITY_MAPS.
    let highest = [
        data.num_city_maps,
        data.pal_graymon,
        data.pal_cave,
        data.pal_route,
    ]
    .into_iter()
    .max()
    .unwrap_or(0);
    if usize::from(highest) >= data.palettes.len() {
        return Err(invalid(format!(
            "paleta {highest} poza SuperPalettes ({})",
            data.palettes.len()
        )));
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn palety_z_wersja_red() {
        let tekst = "SuperPalettes:\n\ttable_width 2 * 4\n\tRGB 31,29,31, 21,28,11, 20,26,31, 03,02,02 ; PAL_ROUTE\n\
                     IF DEF(_RED)\n\tRGB 1,2,3, 4,5,6, 7,8,9, 10,11,12\nENDC\nIF DEF(_BLUE)\n\tRGB 0,0,0, 0,0,0, 0,0,0, 0,0,0\nENDC\n";
        let palety = read_super_palettes(tekst).unwrap();
        assert_eq!(palety.len(), 2);
        assert_eq!(palety[0], [[31, 29, 31], [21, 28, 11], [20, 26, 31], [3, 2, 2]]);
        assert_eq!(palety[1][3], [10, 11, 12]);
    }

    #[test]
    fn zle_palety_to_blad() {
        assert!(read_super_palettes("nic").is_err());
        assert!(read_super_palettes("\tRGB 1,2,3").is_err());
        assert!(read_super_palettes("\tRGB 32,0,0, 0,0,0, 0,0,0, 0,0,0").is_err());
        assert!(read_super_palettes("\tRGB a,0,0, 0,0,0, 0,0,0, 0,0,0").is_err());
        assert!(read_super_palettes("IF DEF(X)\n\tRGB 0,0,0, 0,0,0, 0,0,0, 0,0,0\nENDC").is_err());
        let duzo = "\tRGB 0,0,0, 0,0,0, 0,0,0, 0,0,0\n".repeat(MAX_PALETTES + 1);
        assert!(read_super_palettes(&duzo).is_err());
    }

    proptest! {
        #[test]
        fn parser_nie_panikuje(tekst in "(\\PC|\n){0,400}") {
            let _ = read_super_palettes(&tekst);
        }

        #[test]
        fn kazda_poprawna_linia_to_paleta(v in proptest::collection::vec(0_u8..=31, 12)) {
            let linia = format!(
                "\tRGB {}",
                v.iter().map(u8::to_string).collect::<Vec<_>>().join(", ")
            );
            let palety = read_super_palettes(&linia).unwrap();
            prop_assert_eq!(palety.len(), 1);
            prop_assert_eq!(palety[0][2][1], v[7]);
        }
    }
}
