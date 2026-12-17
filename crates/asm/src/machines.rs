//! TM i HM (ETAP R36): `TechnicalMachines` (makra `add_tm`/`add_hm`), flagi nauki gatunku (makro `tmhm`) i ceny TM
//! (`TechnicalMachinePrices`).

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::text::{keyword, split_args, strip_comment};

/// `NUM_TMS`.
pub const NUM_TMS: usize = 50;
/// `NUM_HMS`.
pub const NUM_HMS: usize = 5;
/// Bajty flag TM/HM jednego gatunku (`(NUM_TM_HM + 7) / 8`).
pub const TMHM_BYTES: usize = 7;

/// Błąd danych w pliku `file`.
fn invalid(file: &str, what: impl Into<String>) -> AsmError {
    AsmError::from(ErrorKind::Invalid(what.into())).in_file(file)
}

/// Nazwy ruchów (stałe pokered) kolejnych maszyn: 50 TM, potem 5 HM — kolejność `TechnicalMachines`.
///
/// # Źródło asm
/// `constants/item_constants.asm` (wywołania makr `add_tm`, `add_hm`); `data/moves/tmhm_moves.asm` →
/// `TechnicalMachines`.
///
/// # Errors
/// Inna liczba maszyn niż [`NUM_TMS`] i [`NUM_HMS`].
pub fn read_machine_names(text: &str, file: &str) -> AsmResult<Vec<String>> {
    let mut tms = Vec::new();
    let mut hms = Vec::new();
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        let (list, limit) = match word {
            "add_tm" => (&mut tms, NUM_TMS),
            "add_hm" => (&mut hms, NUM_HMS),
            _ => continue,
        };
        if args.trim().is_empty() || list.len() >= limit {
            return Err(invalid(file, format!("{word}: zła nazwa albo za dużo maszyn")));
        }
        list.push(args.trim().to_owned());
    }
    if tms.len() != NUM_TMS || hms.len() != NUM_HMS {
        return Err(invalid(file, "zła liczba TM albo HM"));
    }
    tms.append(&mut hms);
    Ok(tms)
}

/// `TechnicalMachines`: numery ruchów maszyn `names` (stałe ruchów z `consts`).
///
/// # Errors
/// Nieznana stała ruchu albo wartość poza bajtem.
pub fn machine_moves(names: &[String], consts: &Constants, file: &str) -> AsmResult<Vec<u8>> {
    names
        .iter()
        .map(|name| {
            let value = consts.require(name).map_err(|e| e.in_file(file))?;
            u8::try_from(value).map_err(|_| invalid(file, format!("{name} poza bajtem")))
        })
        .collect()
}

/// Flagi TM/HM gatunku z makra `tmhm` (bit `n % 8` bajtu `n / 8` = maszyna `n` z `names`); argumenty w wielu
/// liniach złączonych `\`.
///
/// # Źródło asm
/// `macros/data.asm` → `tmhm`; `data/pokemon/base_stats/*.asm`.
///
/// # Errors
/// Ruch, którego nie uczy żadna maszyna.
pub fn read_tmhm_flags(text: &str, names: &[String], file: &str) -> AsmResult<[u8; TMHM_BYTES]> {
    let mut flags = [0_u8; TMHM_BYTES];
    let mut inside = false;
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        let args = if inside {
            line
        } else {
            let (word, args) = keyword(line);
            if word != "tmhm" {
                continue;
            }
            args.trim()
        };
        let (args, more) = args.strip_suffix('\\').map_or((args, false), |a| (a, true));
        inside = more;
        for name in split_args(args).into_iter().filter(|a| !a.is_empty()) {
            let bit = names
                .iter()
                .position(|n| n == name)
                // `UNUSED_TMNUM` (Mew): pierwsza flaga za ostatnią maszyną (ETAP R38).
                .or_else(|| (name == "UNUSED").then_some(names.len()))
                .ok_or_else(|| invalid(file, format!("{name} nie jest ruchem TM ani HM")))?;
            let byte = flags
                .get_mut(bit / 8)
                .ok_or_else(|| invalid(file, "za dużo maszyn"))?;
            *byte |= 1 << (bit & 7);
        }
    }
    Ok(flags)
}

/// `TechnicalMachinePrices`: ceny TM w tysiącach (`nybble`, po jednej na TM).
///
/// # Źródło asm
/// `data/items/tm_prices.asm`.
///
/// # Errors
/// Wartość spoza 0–9 (cena jest cyfrą BCD) albo inna liczba cen niż [`NUM_TMS`].
pub fn read_tm_prices(text: &str, file: &str) -> AsmResult<Vec<u8>> {
    let mut prices = Vec::new();
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        if word != "nybble" {
            continue;
        }
        let price = args.trim().parse::<u8>().ok().filter(|p| *p <= 9);
        let price = price.ok_or_else(|| invalid(file, format!("nybble {}", args.trim())))?;
        if prices.len() >= NUM_TMS {
            return Err(invalid(file, "za dużo cen TM"));
        }
        prices.push(price);
    }
    if prices.len() != NUM_TMS {
        return Err(invalid(file, "za mało cen TM"));
    }
    Ok(prices)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Maszyny `T0`…`T49`, `H0`…`H4` z liniami makr.
    fn maszyny() -> Vec<String> {
        let mut lines = vec!["MACRO add_tm\n\tconst TM_\\1\nENDM".to_owned()];
        lines.extend((0..NUM_HMS).map(|i| format!("\tadd_hm H{i} ; $C4")));
        lines.extend((0..NUM_TMS).map(|i| format!("\tadd_tm T{i}")));
        read_machine_names(&lines.join("\n"), "t").unwrap()
    }

    #[test]
    fn tm_przed_hm_jak_technical_machines() {
        let names = maszyny();
        assert_eq!(names.len(), 55);
        assert_eq!((names[0].as_str(), names[50].as_str()), ("T0", "H0"));
        assert!(read_machine_names("\tadd_tm A\n", "t").is_err());
        assert!(read_machine_names("\tadd_hm A\n".repeat(6).as_str(), "t").is_err());
    }

    #[test]
    fn flagi_w_wielu_liniach() {
        let names = maszyny();
        let text = "\tdb 1\n\ttmhm T0, T9, \\\n\t     T49, H4\n\t; end\n\n\tdb 0 ; padding\n";
        let flags = read_tmhm_flags(text, &names, "t").unwrap();
        assert_eq!(flags, [1, 2, 0, 0, 0, 0, 0b0100_0010]);
        assert_eq!(read_tmhm_flags("\ttmhm\n", &names, "t").unwrap(), [0; 7]);
        assert!(read_tmhm_flags("\ttmhm POUND\n", &names, "t").is_err());
    }

    #[test]
    fn ceny_w_tysiacach() {
        let text =
            "\tnybble_array\n".to_owned() + &"\tnybble 3 ; TM\n".repeat(50) + "\tend_nybble_array 50\n";
        assert_eq!(read_tm_prices(&text, "t").unwrap(), vec![3; 50]);
        assert!(read_tm_prices("\tnybble 3\n", "t").is_err());
        assert!(read_tm_prices(&"\tnybble 10\n".repeat(50), "t").is_err());
        assert!(read_tm_prices(&"\tnybble 1\n".repeat(51), "t").is_err());
    }

    proptest! {
        #[test]
        fn parsery_maszyn_bez_paniki(
            text in "(\\t(add_tm|add_hm|nybble|tmhm) [A-Z0-9, ]{0,12}\\\\?\n|.{0,20}\n){0,70}"
        ) {
            let _ = read_machine_names(&text, "t");
            let _ = read_tm_prices(&text, "t");
            let _ = read_tmhm_flags(&text, &maszyny(), "t");
        }
    }
}
