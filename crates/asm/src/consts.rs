//! Stałe z plików pokered: `DEF … EQU`, `DEF … =`, `REDEF`, makra `const_def`/`const`/`const_export`/
//! `shift_const`/`const_skip`/`const_next`/`dw_const`/`map_const` (`macros/const.asm`,
//! `constants/map_constants.asm`) i proste warunki `IF`/`ELSE`/`ENDC`.
//!
//! Odpowiednik `pyred/asm.py:read_defs` i `read_consts`, ale bez `eval` (patrz [`crate::expr`]). Definicje,
//! których nie da się policzyć (np. tekstowe `EQUS` albo z nieznaną stałą), są pomijane i zapisywane w
//! [`Constants::skipped`] — tak jak PyRed je pomijał; brak potrzebnej stałej zgłasza dopiero
//! [`Constants::require`].

use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::expr::{Symbols, evaluate};
use crate::text::{keyword, split_args, strip_comment};

/// Najgłębsze zagnieżdżenie bloków `IF`.
const MAX_IF_DEPTH: usize = 32;

/// Symbole wbudowane, które rgbasm definiuje przy `make red` (`-D _RED`, wersja rgbds 1.0.4).
const BUILTINS: &[(&str, i32)] = &[
    ("_RED", 1),
    ("__RGBDS_MAJOR__", 1),
    ("__RGBDS_MINOR__", 0),
    ("__RGBDS_PATCH__", 4),
];

/// Tablica stałych wczytanych z kolejnych plików.
#[derive(Debug, Clone)]
pub struct Constants {
    /// Nazwa → wartość.
    values: Symbols,
    /// Bieżąca wartość licznika `const_value` z `const_def`.
    const_value: i32,
    /// Krok `const_inc` z `const_def`.
    const_inc: i32,
    /// Pominięte definicje: (nazwa, powód).
    pub skipped: Vec<(String, String)>,
}

impl Default for Constants {
    fn default() -> Self {
        Self::new()
    }
}

/// Stan jednego bloku `IF`: czy jego bieżąca gałąź jest aktywna i czy któraś gałąź już była.
#[derive(Debug, Clone, Copy)]
struct IfFrame {
    /// Czy bieżąca gałąź (IF albo ELSE) jest wykonywana.
    active: bool,
    /// Czy blok nadrzędny był aktywny.
    parent_active: bool,
    /// Czy któraś gałąź bloku została już wybrana.
    taken: bool,
}

impl Constants {
    /// Pusta tablica z symbolami wbudowanymi rgbasm.
    #[must_use]
    pub fn new() -> Self {
        let values = BUILTINS
            .iter()
            .map(|(name, value)| ((*name).to_owned(), *value))
            .collect();
        Self {
            values,
            const_value: 0,
            const_inc: 1,
            skipped: Vec::new(),
        }
    }

    /// Wartość stałej.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<i32> {
        self.values.get(name).copied()
    }

    /// Wartość stałej albo błąd z jej nazwą.
    ///
    /// # Errors
    /// [`ErrorKind::Missing`], gdy stałej nie ma.
    pub fn require(&self, name: &str) -> AsmResult<i32> {
        self.get(name)
            .ok_or_else(|| ErrorKind::Missing(format!("stałej {name}")).into())
    }

    /// Wszystkie stałe (do wyrażeń w innych parserach).
    #[must_use]
    pub fn symbols(&self) -> &Symbols {
        &self.values
    }

    /// Liczy wyrażenie z bieżącymi stałymi.
    ///
    /// # Errors
    /// Jak [`evaluate`].
    pub fn eval(&self, expression: &str) -> AsmResult<i32> {
        evaluate(expression, &self.values)
    }

    /// Wczytuje definicje z treści pliku `.asm`/`.inc` (kolejność ma znaczenie: `const` liczy od `const_def`).
    ///
    /// # Errors
    /// Niezamknięty albo zbyt głęboki blok `IF`, `ELSE`/`ENDC` bez `IF`, `const_next` „do tyłu” (jak `fail`
    /// w makrze) — z numerem linii.
    pub fn read(&mut self, text: &str) -> AsmResult<()> {
        let mut stack: Vec<IfFrame> = Vec::new();
        let mut in_macro = false;
        for (index, raw) in text.lines().enumerate() {
            let line_no = index.saturating_add(1);
            let line = strip_comment(raw).trim();
            if line.is_empty() {
                continue;
            }
            let (word, args) = keyword(line);
            let upper = word.to_ascii_uppercase();
            if in_macro {
                in_macro = upper != "ENDM";
                continue;
            }
            if upper == "MACRO" || upper == "MACRO?" {
                in_macro = true;
                continue;
            }
            let active = stack.last().is_none_or(|f| f.active);
            match upper.as_str() {
                "IF" => {
                    if stack.len() >= MAX_IF_DEPTH {
                        return Err(AsmError::new(ErrorKind::ExpressionTooDeep).at_line(line_no));
                    }
                    let cond = active && self.eval(args).is_ok_and(|v| v != 0);
                    stack.push(IfFrame {
                        active: cond,
                        parent_active: active,
                        taken: cond,
                    });
                    continue;
                }
                "ELIF" | "ELSE" => {
                    let Some(frame) = stack.last_mut() else {
                        return Err(
                            AsmError::new(ErrorKind::Invalid(format!("{word} bez IF"))).at_line(line_no)
                        );
                    };
                    let cond = upper == "ELSE" || self.values_eval_ok(args);
                    frame.active = frame.parent_active && !frame.taken && cond;
                    frame.taken = frame.taken || frame.active;
                    continue;
                }
                "ENDC" => {
                    if stack.pop().is_none() {
                        return Err(AsmError::new(ErrorKind::Invalid("ENDC bez IF".into())).at_line(line_no));
                    }
                    continue;
                }
                _ => {}
            }
            if !active {
                continue;
            }
            self.line(&upper, args).map_err(|e| e.at_line(line_no))?;
        }
        if stack.is_empty() {
            Ok(())
        } else {
            Err(ErrorKind::Invalid("niezamknięty blok IF".into()).into())
        }
    }

    /// Czy warunek `ELIF` jest prawdziwy (błąd = fałsz).
    fn values_eval_ok(&self, args: &str) -> bool {
        self.eval(args).is_ok_and(|v| v != 0)
    }

    /// Jedna aktywna linia: definicja albo makro stałych; inne linie są ignorowane.
    fn line(&mut self, upper: &str, args: &str) -> AsmResult<()> {
        match upper {
            "DEF" | "REDEF" => {
                self.def(args);
                Ok(())
            }
            "CONST_DEF" => {
                let list = split_args(args);
                self.const_value = self.optional(list.first(), 0);
                self.const_inc = self.optional(list.get(1), 1);
                Ok(())
            }
            "CONST" | "CONST_EXPORT" => self.next_const(split_args(args).first().copied(), false),
            "SHIFT_CONST" => self.next_const(split_args(args).first().copied(), true),
            "DW_CONST" => self.next_const(split_args(args).get(1).copied(), false),
            "MAP_CONST" => {
                let list = split_args(args);
                let name = list.first().copied();
                self.next_const(name, false)?;
                if let (Some(name), Some(w), Some(h)) = (name, list.get(1), list.get(2)) {
                    self.define(&format!("{name}_WIDTH"), w);
                    self.define(&format!("{name}_HEIGHT"), h);
                }
                Ok(())
            }
            // `end_indoor_group X`: `DEF INDOORGROUP_X EQU const_value` (ETAP R28, mapa regionu).
            "END_INDOOR_GROUP" => {
                if let Some(name) = split_args(args).first() {
                    self.values
                        .insert(format!("INDOORGROUP_{name}"), self.const_value);
                }
                Ok(())
            }
            "TRAINER_CONST" => {
                // `macros` w `constants/trainer_constants.asm`: `const \1` + `DEF OPP_\1 EQU OPP_ID_OFFSET + \1`.
                let name = split_args(args).first().copied();
                self.next_const(name, false)?;
                if let Some(name) = name {
                    self.define(&format!("OPP_{name}"), &format!("OPP_ID_OFFSET + {name}"));
                }
                Ok(())
            }
            "ADD_TM" | "ADD_HM" => {
                // `constants/item_constants.asm`: `const TM_\1` / `const HM_\1` (numery TM/HM i aliasy ruchów
                // nie są potrzebne do danych map).
                let prefix = if upper == "ADD_TM" { "TM" } else { "HM" };
                let name = split_args(args).first().map(|n| format!("{prefix}_{n}"));
                self.next_const(name.as_deref(), false)
            }
            "CONST_SKIP" => {
                let count = self.optional(split_args(args).first(), 1);
                let step = self.const_inc.checked_mul(count).ok_or(ErrorKind::Overflow)?;
                self.const_value = self.const_value.checked_add(step).ok_or(ErrorKind::Overflow)?;
                Ok(())
            }
            "CONST_NEXT" => {
                let target = self.eval(args)?;
                let backwards = (self.const_value > 0 && target < self.const_value)
                    || (self.const_value < 0 && target > self.const_value);
                if backwards {
                    return Err(ErrorKind::Invalid(format!(
                        "const_next nie może cofnąć licznika z {} do {target}",
                        self.const_value
                    ))
                    .into());
                }
                self.const_value = target;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// Wartość opcjonalnego argumentu makra; brak albo błąd → `default` (błąd zapisany jako pominięty).
    fn optional(&mut self, arg: Option<&&str>, default: i32) -> i32 {
        match arg {
            Some(text) if !text.is_empty() => match self.eval(text) {
                Ok(value) => value,
                Err(error) => {
                    self.skipped.push(((*text).to_owned(), error.kind.to_string()));
                    default
                }
            },
            _ => default,
        }
    }

    /// `const NAZWA`: nazwa dostaje `const_value` (albo `1 << const_value`), licznik rośnie o `const_inc`.
    fn next_const(&mut self, name: Option<&str>, shifted: bool) -> AsmResult<()> {
        let Some(name) = name.filter(|n| is_identifier(n)) else {
            return Err(ErrorKind::Invalid("makro const bez nazwy".into()).into());
        };
        let value = if shifted {
            u32::try_from(self.const_value)
                .ok()
                .and_then(|s| 1_i32.checked_shl(s))
                .ok_or(ErrorKind::BadShift)?
        } else {
            self.const_value
        };
        self.values.insert(name.to_owned(), value);
        self.const_value = self
            .const_value
            .checked_add(self.const_inc)
            .ok_or(ErrorKind::Overflow)?;
        Ok(())
    }

    /// `DEF nazwa EQU wyrażenie`, `DEF nazwa = wyrażenie`, `DEF nazwa += wyrażenie` itd.
    fn def(&mut self, args: &str) {
        let (name, rest) = keyword(args);
        if !is_identifier(name) {
            return;
        }
        let (op, expression) = keyword(rest);
        let current = || self.get(name);
        let compound =
            |op: &str| -> Option<String> { current().map(|value| format!("({value}) {op} ({expression})")) };
        let expression = match op.to_ascii_uppercase().as_str() {
            "EQU" | "=" => Some(expression.to_owned()),
            "+=" => compound("+"),
            "-=" => compound("-"),
            "*=" => compound("*"),
            "<<=" => compound("<<"),
            "|=" => compound("|"),
            _ => None, // EQUS, RB, RW… — nie liczby
        };
        if let Some(expression) = expression {
            // `DEF FIRST_INDOOR_MAP EQU const_value`: bieżąca wartość licznika `const_def`.
            if expression.trim() == "const_value" {
                self.values.insert(name.to_owned(), self.const_value);
                return;
            }
            self.define(name, &expression);
        }
    }

    /// Liczy i zapisuje stałą; błąd → pominięcie z powodem.
    fn define(&mut self, name: &str, expression: &str) {
        match self.eval(expression) {
            Ok(value) => {
                self.values.insert(name.to_owned(), value);
            }
            Err(error) => self.skipped.push((name.to_owned(), error.kind.to_string())),
        }
    }
}

/// Czy tekst jest poprawną nazwą symbolu RGBDS.
fn is_identifier(text: &str) -> bool {
    let mut chars = text.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '.')
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '#' | '@'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn def_equ_i_wyrazenia() {
        let mut c = Constants::new();
        c.read("def B_PAD_DOWN equ 7\n    def PAD_DOWN     equ 1 << B_PAD_DOWN ; kom\nDEF X = PAD_DOWN + 1\nDEF S EQUS \"abc\"")
            .unwrap();
        assert_eq!(c.get("PAD_DOWN"), Some(128));
        assert_eq!(c.get("X"), Some(129));
        assert_eq!(c.get("S"), None);
    }

    #[test]
    fn makra_const() {
        let mut c = Constants::new();
        c.read(
            "\tconst_def\n\tconst A0\n\tconst A1\n\tconst_skip 2\n\tconst A4\n\tconst_def 1, 2\n\tconst B1\n\tconst B3\n\
             \tconst_next 10\n\tconst B10\n\tconst_def\n\tshift_const F1\n\tshift_const F2\n\tdw_const Label, TEXT_X\n\
             \tmap_const PALLET_TOWN, 10, 9\n\tend_indoor_group PALLET_TOWN\n",
        )
        .unwrap();
        assert_eq!(
            [
                c.get("A0"),
                c.get("A1"),
                c.get("A4"),
                c.get("B1"),
                c.get("B3"),
                c.get("B10")
            ],
            [Some(0), Some(1), Some(4), Some(1), Some(3), Some(10)]
        );
        assert_eq!(
            (c.get("F1"), c.get("F2"), c.get("TEXT_X")),
            (Some(1), Some(2), Some(2))
        );
        assert_eq!(
            (
                c.get("PALLET_TOWN"),
                c.get("PALLET_TOWN_WIDTH"),
                c.get("PALLET_TOWN_HEIGHT")
            ),
            (Some(3), Some(10), Some(9))
        );
        assert_eq!(c.get("INDOORGROUP_PALLET_TOWN"), Some(4));
    }

    #[test]
    fn const_next_do_tylu_to_blad_jak_fail() {
        let mut c = Constants::new();
        let error = c.read("\tconst_def 5\n\tconst_next 2\n").unwrap_err();
        assert!(matches!(error.kind, ErrorKind::Invalid(_)));
        assert_eq!(error.line, Some(2));
    }

    #[test]
    fn warunki_if_dla_wersji_red() {
        let mut c = Constants::new();
        c.read("IF DEF(_RED)\nDEF V EQU 1\nELSE\nDEF V EQU 2\nENDC\nIF DEF(_BLUE)\nDEF W EQU 3\nENDC\nif !def(X_INC)\nDEF X_INC EQU 1\nendc")
            .unwrap();
        assert_eq!((c.get("V"), c.get("W"), c.get("X_INC")), (Some(1), None, Some(1)));
        assert!(Constants::new().read("ENDC").is_err());
        assert!(Constants::new().read("IF 1\n").is_err());
    }

    #[test]
    fn trainer_const_definiuje_opp() {
        let mut c = Constants::new();
        c.read("DEF OPP_ID_OFFSET EQU 200\n\tconst_def\n\ttrainer_const NOBODY\n\ttrainer_const YOUNGSTER\n")
            .unwrap();
        assert_eq!(c.eval("YOUNGSTER"), Ok(1));
        assert_eq!(c.eval("OPP_YOUNGSTER"), Ok(201));
        c.read("\tconst_def $C9\n\tadd_tm MEGA_PUNCH\n\tadd_tm RAZOR_WIND\n")
            .unwrap();
        assert_eq!(c.eval("TM_RAZOR_WIND"), Ok(0xCA));
    }

    #[test]
    fn makra_w_definicji_macro_sa_pomijane() {
        let mut c = Constants::new();
        c.read("MACRO? const\n\tDEF \\1 EQU const_value\nENDM\n\tconst_def\n\tconst Z\n")
            .unwrap();
        assert_eq!(c.get("Z"), Some(0));
    }

    #[test]
    fn nieznana_stala_jest_pomijana_z_powodem() {
        let mut c = Constants::new();
        c.read("DEF A EQU B + 1\n").unwrap();
        assert_eq!(c.get("A"), None);
        assert_eq!(c.skipped.len(), 1);
        assert!(c.require("A").is_err());
    }

    proptest! {
        #[test]
        fn dowolny_plik_nie_powoduje_paniki(text in "(?s).{0,400}") {
            let _ = Constants::new().read(&text);
        }

        #[test]
        fn dowolne_linie_makr_nie_powoduja_paniki(
            lines in proptest::collection::vec("(const_def|const|const_skip|const_next|shift_const|map_const|DEF|IF|ELSE|ENDC|MACRO|ENDM) [A-Z0-9_ ,$%<>+*-]{0,30}", 0..40)
        ) {
            let _ = Constants::new().read(&lines.join("\n"));
        }
    }
}
