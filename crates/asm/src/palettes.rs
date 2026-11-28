//! Palety z `home/fade.asm` (`FadePal1`…`FadePal8`, makro `dc`) i `home/palettes.asm` (`GBPalNormal`).

use rustred_core::data::{FadePalettes, NormalPalette};

use crate::error::{AsmResult, ErrorKind};
use crate::expr::{Symbols, evaluate};
use crate::text::{keyword, split_args, strip_comment};

/// Czyta `FadePal1:: dc …` … `FadePal8:: dc …` (po 12 wartości 0–3 = 3 bajty na paletę).
///
/// Makro `dc` (`macros/data.asm`) pakuje cztery wartości w bajt: `(a << 6) | (b << 4) | (c << 2) | d`.
///
/// # Errors
/// [`ErrorKind::Missing`], gdy brakuje którejś palety; [`ErrorKind::Invalid`] przy złej liczbie wartości albo
/// wartości spoza 0–3.
pub fn read_fade_palettes(text: &str) -> AsmResult<FadePalettes> {
    let mut bytes = [0_u8; 24];
    let mut found = [false; 8];
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        let Some((label, rest)) = line.split_once("::") else {
            continue;
        };
        let Some(number) = label
            .strip_prefix("FadePal")
            .and_then(|n| n.parse::<usize>().ok())
        else {
            continue;
        };
        let (word, args) = keyword(rest);
        if !word.eq_ignore_ascii_case("dc") || !(1..=8).contains(&number) {
            continue;
        }
        let values = split_args(args)
            .iter()
            .map(|v| evaluate(v, &Symbols::new()))
            .collect::<AsmResult<Vec<i32>>>()?;
        if values.len() != 12 || values.iter().any(|v| !(0..=3).contains(v)) {
            return Err(ErrorKind::Invalid(format!("FadePal{number}: oczekiwano 12 wartości 0–3")).into());
        }
        let index = number.saturating_sub(1);
        for (byte, crumbs) in values.chunks(4).enumerate() {
            let packed = crumbs
                .iter()
                .fold(0_u8, |acc, v| (acc << 2) | u8::try_from(*v).unwrap_or(0));
            if let Some(slot) = bytes.get_mut(index.saturating_mul(3).saturating_add(byte)) {
                *slot = packed;
            }
        }
        if let Some(flag) = found.get_mut(index) {
            *flag = true;
        }
    }
    if let Some(missing) = found.iter().position(|f| !f) {
        return Err(ErrorKind::Missing(format!("FadePal{}", missing.saturating_add(1))).into());
    }
    Ok(FadePalettes(bytes))
}

/// Czyta wartości `rBGP` i `rOBP0` z procedury `GBPalNormal` (pary `ld a, X` + `ldh [rREG], a`).
///
/// # Errors
/// [`ErrorKind::Missing`], gdy nie ma procedury albo zapisu któregoś rejestru; [`ErrorKind::Invalid`],
/// gdy wartość nie mieści się w bajcie.
pub fn read_normal_palette(text: &str) -> AsmResult<NormalPalette> {
    let mut inside = false;
    let mut a: Option<i32> = None;
    let (mut bgp, mut obp0) = (None, None);
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if !inside {
            inside = line.starts_with("GBPalNormal:");
            continue;
        }
        if line.ends_with(':') || line.starts_with("ret") {
            break;
        }
        let (word, args) = keyword(line);
        let list = split_args(args);
        match (word, list.as_slice()) {
            ("ld", ["a", value]) => a = Some(evaluate(value, &Symbols::new())?),
            ("xor", ["a"]) => a = Some(0),
            ("ldh", [target, "a"]) => match *target {
                "[rBGP]" => bgp = a,
                "[rOBP0]" => obp0 = a,
                _ => {}
            },
            _ => {}
        }
    }
    let byte = |value: Option<i32>, name: &str| -> AsmResult<u8> {
        let value = value.ok_or_else(|| ErrorKind::Missing(format!("zapisu {name} w GBPalNormal")))?;
        u8::try_from(value).map_err(|_| ErrorKind::Invalid(format!("{name} = {value}")).into())
    };
    Ok(NormalPalette {
        bgp: byte(bgp, "rBGP")?,
        obp0: byte(obp0, "rOBP0")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const FADE: &str = "FadePal1:: dc 3,3,3,3, 3,3,3,3, 3,3,3,3\nFadePal2:: dc 3,3,3,2, 3,3,3,2, 3,3,2,0\n\
        FadePal3:: dc 3,3,2,1, 3,2,1,0, 3,2,1,0\nFadePal4:: dc 3,2,1,0, 3,1,0,0, 3,2,0,0\n;   rBGP rOBP0 rOBP1\n\
        FadePal5:: dc 3,2,1,0, 3,1,0,0, 3,2,0,0\nFadePal6:: dc 2,1,0,0, 2,0,0,0, 2,1,0,0\n\
        FadePal7:: dc 1,0,0,0, 1,0,0,0, 1,0,0,0\nFadePal8:: dc 0,0,0,0, 0,0,0,0, 0,0,0,0\n";

    #[test]
    fn palety_fade() {
        let pals = read_fade_palettes(FADE).unwrap();
        assert_eq!(&pals.0[9..12], &[0b1110_0100, 0b1101_0000, 0b1110_0000]); // FadePal4
        assert_eq!(&pals.0[0..3], &[0xFF, 0xFF, 0xFF]);
        assert_eq!(&pals.0[21..24], &[0, 0, 0]);
    }

    #[test]
    fn brak_palety_albo_zla_wartosc() {
        assert!(read_fade_palettes("FadePal1:: dc 3,3,3,3, 3,3,3,3, 3,3,3,3").is_err());
        let bad = FADE.replace("FadePal8:: dc 0,0,0,0", "FadePal8:: dc 4,0,0,0");
        assert!(read_fade_palettes(&bad).is_err());
    }

    #[test]
    fn gb_pal_normal() {
        let text = "GBPalNormal::\n; Reset BGP and OBP0.\n\tld a, %11100100 ; 3210\n\tldh [rBGP], a\n\
                    \tld a, %11010000 ; 3100\n\tldh [rOBP0], a\n\tret\n";
        assert_eq!(
            read_normal_palette(text).unwrap(),
            NormalPalette {
                bgp: 0b1110_0100,
                obp0: 0b1101_0000
            }
        );
        assert!(read_normal_palette("GBPalNormal::\n\tret\n").is_err());
        assert!(
            read_normal_palette("GBPalNormal::\n\tld a, 300\n\tldh [rBGP], a\n\tldh [rOBP0], a\n").is_err()
        );
    }

    proptest! {
        #[test]
        fn dowolny_tekst_nie_powoduje_paniki(text in "(?s).{0,300}") {
            let _ = read_fade_palettes(&text);
            let _ = read_normal_palette(&text);
        }
    }
}
