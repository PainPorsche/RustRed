//! Parser i kalkulator wyrażeń liczbowych RGBDS — **bez `eval`**.
//!
//! Zastępuje `pyred/asm.py:evaluate`, które liczyło wyrażenia `eval`-em Pythona: biała lista znaków blokowała
//! wykonanie kodu, ale przepuszczała `**` i `<<` bez limitu (`9**9**9` zawieszało program, `1<<10**9` zajmowało
//! 141 MB — znalezisko PY-1, CWE-400) i liczyła z **pythonową** kolejnością działań.
//!
//! Tu:
//! - kolejność działań jak w `rgbasm(5)` (rgbds 1.0.4), od najsilniejszych: `( )`, funkcje, `**` (prawostronne),
//!   jednoargumentowe `+ - ~ !`, `* / %`, `<< >> >>>`, `& | ^`, `+ -`, porównania, `&&`, `||` — uwaga: w RGBDS
//!   `& | ^` wiążą mocniej niż `+ -`, inaczej niż w Pythonie i C,
//! - liczby 32-bitowe ze znakiem; każde przepełnienie, dzielenie przez zero i przesunięcie spoza 0–31 to błąd,
//! - `/` zaokrągla w dół, `%` ma znak dzielnika (jak w RGBDS),
//! - limit długości ([`MAX_LEN`]) i głębokości zagnieżdżenia ([`MAX_DEPTH`]); błąd zamiast paniki.

use std::collections::HashMap;

use crate::error::{AsmResult, ErrorKind};

/// Najdłuższe przyjmowane wyrażenie (w bajtach).
pub const MAX_LEN: usize = 4096;
/// Największa głębokość zagnieżdżenia (nawiasy, operatory jednoargumentowe, `**`).
pub const MAX_DEPTH: u32 = 64;

/// Tablica stałych: nazwa → wartość.
pub type Symbols = HashMap<String, i32>;

/// Liczy wyrażenie RGBDS z podanymi stałymi.
///
/// # Errors
/// Składnia, nieznana stała, przepełnienie, dzielenie przez zero, złe przesunięcie, przekroczenie limitów.
pub fn evaluate(expression: &str, symbols: &Symbols) -> AsmResult<i32> {
    if expression.len() > MAX_LEN {
        return Err(ErrorKind::ExpressionTooLong.into());
    }
    let mut parser = Parser {
        src: expression.as_bytes(),
        pos: 0,
        depth: 0,
        symbols,
    };
    let value = parser.parse_or()?;
    parser.skip_ws();
    if parser.pos < parser.src.len() {
        return Err(parser.syntax("nieoczekiwany znak"));
    }
    Ok(value)
}

/// Stan parsera: tekst wyrażenia, pozycja, głębokość.
struct Parser<'a> {
    /// Bajty wyrażenia.
    src: &'a [u8],
    /// Bieżąca pozycja.
    pos: usize,
    /// Bieżąca głębokość zagnieżdżenia.
    depth: u32,
    /// Znane stałe.
    symbols: &'a Symbols,
}

/// Operator dwuargumentowy.
#[derive(Clone, Copy)]
enum Op {
    /// `*`
    Mul,
    /// `/`
    Div,
    /// `%`
    Mod,
    /// `<<`
    Shl,
    /// `>>`
    Shr,
    /// `>>>`
    Ushr,
    /// `&`
    And,
    /// `|`
    Or,
    /// `^`
    Xor,
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `==`
    Eq,
    /// `!=`
    Ne,
    /// `<`
    Lt,
    /// `>`
    Gt,
    /// `<=`
    Le,
    /// `>=`
    Ge,
    /// `&&`
    LogAnd,
    /// `||`
    LogOr,
}

impl Parser<'_> {
    /// Błąd składni z pozycją.
    fn syntax(&self, message: &str) -> crate::error::AsmError {
        ErrorKind::Syntax(format!("{message} (znak {})", self.pos.saturating_add(1))).into()
    }

    /// Bajt pod bieżącą pozycją.
    fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }

    /// Bajt `n` pozycji dalej.
    fn peek_at(&self, n: usize) -> Option<u8> {
        self.src.get(self.pos.saturating_add(n)).copied()
    }

    /// Pomija spacje i tabulatory.
    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t')) {
            self.pos = self.pos.saturating_add(1);
        }
    }

    /// Jeśli dalej jest `token`, zjada go i zwraca `true`.
    fn eat(&mut self, token: &str) -> bool {
        self.skip_ws();
        let bytes = token.as_bytes();
        let end = self.pos.saturating_add(bytes.len());
        if self.src.get(self.pos..end) == Some(bytes) {
            self.pos = end;
            true
        } else {
            false
        }
    }

    /// Wchodzi o poziom głębiej (z limitem).
    fn enter(&mut self) -> AsmResult<()> {
        self.depth = self.depth.saturating_add(1);
        if self.depth > MAX_DEPTH {
            Err(ErrorKind::ExpressionTooDeep.into())
        } else {
            Ok(())
        }
    }

    /// Wychodzi o poziom wyżej.
    fn leave(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    /// `||`
    fn parse_or(&mut self) -> AsmResult<i32> {
        let mut left = self.parse_and()?;
        while self.eat("||") {
            let right = self.parse_and()?;
            left = apply(Op::LogOr, left, right)?;
        }
        Ok(left)
    }

    /// `&&`
    fn parse_and(&mut self) -> AsmResult<i32> {
        let mut left = self.parse_cmp()?;
        while self.eat("&&") {
            let right = self.parse_cmp()?;
            left = apply(Op::LogAnd, left, right)?;
        }
        Ok(left)
    }

    /// `== != <= >= < >`
    fn parse_cmp(&mut self) -> AsmResult<i32> {
        let mut left = self.parse_add()?;
        loop {
            let op = if self.eat("==") {
                Op::Eq
            } else if self.eat("!=") {
                Op::Ne
            } else if self.eat("<=") {
                Op::Le
            } else if self.eat(">=") {
                Op::Ge
            } else if self.lookahead_single(b'<', b'<') {
                Op::Lt
            } else if self.lookahead_single(b'>', b'>') {
                Op::Gt
            } else {
                return Ok(left);
            };
            let right = self.parse_add()?;
            left = apply(op, left, right)?;
        }
    }

    /// Zjada pojedynczy znak `ch`, jeśli nie jest początkiem dwuznaku `ch``twin` (np. `<` ale nie `<<`) ani `ch=`.
    fn lookahead_single(&mut self, ch: u8, twin: u8) -> bool {
        self.skip_ws();
        if self.peek() == Some(ch) && self.peek_at(1) != Some(twin) && self.peek_at(1) != Some(b'=') {
            self.pos = self.pos.saturating_add(1);
            true
        } else {
            false
        }
    }

    /// `+ -` (dwuargumentowe)
    fn parse_add(&mut self) -> AsmResult<i32> {
        let mut left = self.parse_bitwise()?;
        loop {
            self.skip_ws();
            let op = match self.peek() {
                Some(b'+') => Op::Add,
                Some(b'-') => Op::Sub,
                _ => return Ok(left),
            };
            self.pos = self.pos.saturating_add(1);
            let right = self.parse_bitwise()?;
            left = apply(op, left, right)?;
        }
    }

    /// `& | ^` (bez `&&` i `||`)
    fn parse_bitwise(&mut self) -> AsmResult<i32> {
        let mut left = self.parse_shift()?;
        loop {
            self.skip_ws();
            let op = match (self.peek(), self.peek_at(1)) {
                (Some(b'&'), next) if next != Some(b'&') => Op::And,
                (Some(b'|'), next) if next != Some(b'|') => Op::Or,
                (Some(b'^'), _) => Op::Xor,
                _ => return Ok(left),
            };
            self.pos = self.pos.saturating_add(1);
            let right = self.parse_shift()?;
            left = apply(op, left, right)?;
        }
    }

    /// `<< >> >>>`
    fn parse_shift(&mut self) -> AsmResult<i32> {
        let mut left = self.parse_mul()?;
        loop {
            let op = if self.eat(">>>") {
                Op::Ushr
            } else if self.eat("<<") {
                Op::Shl
            } else if self.eat(">>") {
                Op::Shr
            } else {
                return Ok(left);
            };
            let right = self.parse_mul()?;
            left = apply(op, left, right)?;
        }
    }

    /// `* / %`
    fn parse_mul(&mut self) -> AsmResult<i32> {
        let mut left = self.parse_unary()?;
        loop {
            self.skip_ws();
            let op = match (self.peek(), self.peek_at(1)) {
                (Some(b'*'), next) if next != Some(b'*') => Op::Mul,
                (Some(b'/'), _) => Op::Div,
                (Some(b'%'), _) => Op::Mod,
                _ => return Ok(left),
            };
            self.pos = self.pos.saturating_add(1);
            let right = self.parse_unary()?;
            left = apply(op, left, right)?;
        }
    }

    /// Jednoargumentowe `+ - ~ !`
    fn parse_unary(&mut self) -> AsmResult<i32> {
        self.skip_ws();
        let op = self.peek();
        if !matches!(op, Some(b'+' | b'-' | b'~' | b'!'))
            || (op == Some(b'!') && self.peek_at(1) == Some(b'='))
        {
            return self.parse_pow();
        }
        self.pos = self.pos.saturating_add(1);
        self.enter()?;
        let value = self.parse_unary();
        self.leave();
        let value = value?;
        match op {
            Some(b'-') => value.checked_neg().ok_or_else(|| ErrorKind::Overflow.into()),
            Some(b'~') => Ok(!value),
            Some(b'!') => Ok(i32::from(value == 0)),
            _ => Ok(value),
        }
    }

    /// `**` (prawostronne, silniejsze niż jednoargumentowy minus)
    fn parse_pow(&mut self) -> AsmResult<i32> {
        let base = self.parse_primary()?;
        if !self.eat("**") {
            return Ok(base);
        }
        self.enter()?;
        let exponent = self.parse_unary();
        self.leave();
        let exponent = u32::try_from(exponent?).map_err(|_| ErrorKind::Overflow)?;
        base.checked_pow(exponent)
            .ok_or_else(|| ErrorKind::Overflow.into())
    }

    /// Liczba, stała, `( … )` albo funkcja `LOW(…)`/`HIGH(…)`.
    fn parse_primary(&mut self) -> AsmResult<i32> {
        self.skip_ws();
        match self.peek() {
            Some(b'(') => {
                self.pos = self.pos.saturating_add(1);
                self.enter()?;
                let value = self.parse_or();
                self.leave();
                let value = value?;
                if self.eat(")") {
                    Ok(value)
                } else {
                    Err(self.syntax("brak nawiasu zamykającego"))
                }
            }
            Some(b'$') => self.parse_radix(1, 16),
            Some(b'%') => self.parse_radix(1, 2),
            Some(b'&') => self.parse_radix(1, 8),
            Some(b'0') if matches!(self.peek_at(1), Some(b'x' | b'X')) => self.parse_radix(2, 16),
            Some(b'0') if matches!(self.peek_at(1), Some(b'b' | b'B')) => self.parse_radix(2, 2),
            Some(b'0') if matches!(self.peek_at(1), Some(b'o' | b'O')) => self.parse_radix(2, 8),
            Some(b'0'..=b'9') => self.parse_radix(0, 10),
            Some(c) if c.is_ascii_alphabetic() || c == b'_' || c == b'.' => self.parse_name(),
            _ => Err(self.syntax("oczekiwano liczby albo stałej")),
        }
    }

    /// Liczba w podstawie `radix` po `prefix` znakach przedrostka; `_` jako separator cyfr.
    fn parse_radix(&mut self, prefix: usize, radix: u32) -> AsmResult<i32> {
        self.pos = self.pos.saturating_add(prefix);
        let mut value: u32 = 0;
        let mut digits = 0_u32;
        while let Some(c) = self.peek() {
            if c == b'_' && digits > 0 {
                self.pos = self.pos.saturating_add(1);
                continue;
            }
            let Some(digit) = char::from(c).to_digit(radix) else {
                break;
            };
            value = value
                .checked_mul(radix)
                .and_then(|v| v.checked_add(digit))
                .ok_or(ErrorKind::Overflow)?;
            digits = digits.saturating_add(1);
            self.pos = self.pos.saturating_add(1);
        }
        if digits == 0 {
            return Err(self.syntax("brak cyfr"));
        }
        // RGBDS: literał to 32 bity; wartości $80000000–$FFFFFFFF są ujemne (dopełnienie do dwóch).
        Ok(i32::from_ne_bytes(value.to_ne_bytes()))
    }

    /// Nazwa stałej albo wywołanie funkcji.
    fn parse_name(&mut self) -> AsmResult<i32> {
        let start = self.pos;
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.' | b'#' | b'@') {
                self.pos = self.pos.saturating_add(1);
            } else {
                break;
            }
        }
        let name = std::str::from_utf8(self.src.get(start..self.pos).unwrap_or_default()).unwrap_or_default();
        self.skip_ws();
        if self.peek() == Some(b'(') && name.eq_ignore_ascii_case("DEF") {
            // DEF(nazwa) — 1, gdy stała jest zdefiniowana (warunki IF w plikach stałych).
            self.pos = self.pos.saturating_add(1);
            self.skip_ws();
            let start = self.pos;
            while let Some(c) = self.peek() {
                if c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.' | b'#' | b'@') {
                    self.pos = self.pos.saturating_add(1);
                } else {
                    break;
                }
            }
            let inner =
                std::str::from_utf8(self.src.get(start..self.pos).unwrap_or_default()).unwrap_or_default();
            if inner.is_empty() || !self.eat(")") {
                return Err(self.syntax("DEF() wymaga nazwy w nawiasie"));
            }
            return Ok(i32::from(self.symbols.contains_key(inner)));
        }
        if self.peek() == Some(b'(') {
            self.pos = self.pos.saturating_add(1);
            self.enter()?;
            let arg = self.parse_or();
            self.leave();
            let arg = arg?;
            if !self.eat(")") {
                return Err(self.syntax("brak nawiasu zamykającego funkcji"));
            }
            return match name.to_ascii_uppercase().as_str() {
                "LOW" => Ok(arg & 0xFF),
                "HIGH" => Ok((arg >> 8) & 0xFF),
                _ => Err(ErrorKind::Syntax(format!("nieobsługiwana funkcja {name}")).into()),
            };
        }
        self.symbols
            .get(name)
            .copied()
            .ok_or_else(|| ErrorKind::UnknownSymbol(name.to_owned()).into())
    }
}

/// Wykonuje operator dwuargumentowy z kontrolą przepełnień (semantyka RGBDS).
fn apply(op: Op, a: i32, b: i32) -> AsmResult<i32> {
    let overflow = || -> crate::error::AsmError { ErrorKind::Overflow.into() };
    let shift = |amount: i32| {
        u32::try_from(amount)
            .ok()
            .filter(|s| *s <= 31)
            .ok_or(ErrorKind::BadShift)
    };
    Ok(match op {
        Op::Mul => a.checked_mul(b).ok_or_else(overflow)?,
        Op::Div | Op::Mod => {
            if b == 0 {
                return Err(ErrorKind::DivisionByZero.into());
            }
            // Dzielenie z zaokrągleniem w dół; reszta ze znakiem dzielnika: x / y * y + x % y == x.
            // Dzielenie euklidesowe daje resztę >= 0; dla ujemnego dzielnika i niezerowej reszty
            // zaokrąglenie w dół jest o 1 mniejsze.
            let quotient = a.checked_div_euclid(b).ok_or_else(overflow)?;
            let quotient = if b < 0 && a.checked_rem_euclid(b).ok_or_else(overflow)? != 0 {
                quotient.checked_sub(1).ok_or_else(overflow)?
            } else {
                quotient
            };
            if matches!(op, Op::Div) {
                quotient
            } else {
                a.checked_sub(quotient.checked_mul(b).ok_or_else(overflow)?)
                    .ok_or_else(overflow)?
            }
        }
        Op::Shl => a.checked_shl(shift(b)?).ok_or_else(overflow)?,
        Op::Shr => a.checked_shr(shift(b)?).ok_or_else(overflow)?,
        Op::Ushr => {
            let unsigned = u32::from_ne_bytes(a.to_ne_bytes());
            i32::from_ne_bytes(
                unsigned
                    .checked_shr(shift(b)?)
                    .ok_or_else(overflow)?
                    .to_ne_bytes(),
            )
        }
        Op::And => a & b,
        Op::Or => a | b,
        Op::Xor => a ^ b,
        Op::Add => a.checked_add(b).ok_or_else(overflow)?,
        Op::Sub => a.checked_sub(b).ok_or_else(overflow)?,
        Op::Eq => i32::from(a == b),
        Op::Ne => i32::from(a != b),
        Op::Lt => i32::from(a < b),
        Op::Gt => i32::from(a > b),
        Op::Le => i32::from(a <= b),
        Op::Ge => i32::from(a >= b),
        Op::LogAnd => i32::from(a != 0 && b != 0),
        Op::LogOr => i32::from(a != 0 || b != 0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn eval(text: &str) -> AsmResult<i32> {
        let mut symbols = Symbols::new();
        symbols.insert("B_PAD_DOWN".into(), 7);
        symbols.insert("PAD_A".into(), 1);
        symbols.insert("PAD_B".into(), 2);
        evaluate(text, &symbols)
    }

    #[test]
    fn liczby_w_roznych_zapisach() {
        assert_eq!(eval("$ff"), Ok(255));
        assert_eq!(eval("%1111_0000"), Ok(0xF0));
        assert_eq!(eval("&17"), Ok(15));
        assert_eq!(eval("0x10 + 0b11 + 0o7"), Ok(26));
        assert_eq!(eval("1_000"), Ok(1000));
        assert_eq!(eval("$FFFFFFFF"), Ok(-1));
    }

    #[test]
    fn stale_i_wyrazenia_z_pokered() {
        assert_eq!(eval("1 << B_PAD_DOWN"), Ok(128));
        assert_eq!(eval("PAD_A | PAD_B"), Ok(3));
        assert_eq!(eval("LOW($1234) + HIGH($1234)"), Ok(0x34 + 0x12));
        assert_eq!(
            eval("const_next $F0 - 2").map_err(|e| e.kind),
            Err(ErrorKind::UnknownSymbol("const_next".into()))
        );
    }

    #[test]
    fn kolejnosc_dzialan_rgbds() {
        // W RGBDS & | ^ wiążą mocniej niż + -, a << mocniej niż + (w Pythonie odwrotnie).
        assert_eq!(eval("4 + 1 & 1"), Ok(5)); // RGBDS: 4 + (1&1) = 5; Python: (4+1)&1 = 1
        assert_eq!(eval("1 << 2 + 1"), Ok(5)); // RGBDS: (1<<2)+1 = 5; Python: 1<<(2+1) = 8
        assert_eq!(eval("2 * 3 << 1"), Ok(12)); // * mocniej niż <<
        assert_eq!(eval("-2 ** 2"), Ok(-4)); // ** mocniej niż jednoargumentowy minus
        assert_eq!(eval("2 ** 3 ** 2"), Ok(512)); // prawostronne
        assert_eq!(eval("1 < 2 && 3 >= 3 || 0"), Ok(1));
        assert_eq!(eval("!0 + ~0"), Ok(0));
    }

    #[test]
    fn dzielenie_w_dol_i_modulo_ze_znakiem_dzielnika() {
        assert_eq!(eval("7 / 2"), Ok(3));
        assert_eq!(eval("-7 / 2"), Ok(-4));
        assert_eq!(eval("-7 % 2"), Ok(1));
        assert_eq!(eval("7 % -2"), Ok(-1));
        assert_eq!(eval("7 / -2"), Ok(-4));
        assert_eq!(eval("1 / 0").map_err(|e| e.kind), Err(ErrorKind::DivisionByZero));
    }

    #[test]
    fn znalezisko_py1_wyrazenia_wybuchowe_daja_blad_od_razu() {
        let start = std::time::Instant::now();
        assert_eq!(eval("9**9**9**9").map_err(|e| e.kind), Err(ErrorKind::Overflow));
        assert_eq!(eval("1<<10**10").map_err(|e| e.kind), Err(ErrorKind::Overflow));
        assert_eq!(eval("1<<32").map_err(|e| e.kind), Err(ErrorKind::BadShift));
        // Jak w RGBDS: przesunięcie w lewo gubi bity (to nie przepełnienie), liczy się tylko zakres 0–31.
        assert_eq!(eval("1<<31<<1"), Ok(0));
        assert_eq!(
            eval(&"(".repeat(100)).map_err(|e| e.kind),
            Err(ErrorKind::ExpressionTooDeep)
        );
        assert_eq!(
            eval(&"-".repeat(100)).map_err(|e| e.kind),
            Err(ErrorKind::ExpressionTooDeep)
        );
        assert_eq!(
            eval(&"1+".repeat(3000)).map_err(|e| e.kind),
            Err(ErrorKind::ExpressionTooLong)
        );
        assert!(start.elapsed() < std::time::Duration::from_millis(100));
    }

    #[test]
    fn bledy_skladni() {
        for bad in ["", "1 +", "(1", "$", "LOW(1", "1 2", "SIN(1)"] {
            assert!(
                matches!(eval(bad).map_err(|e| e.kind), Err(ErrorKind::Syntax(_))),
                "{bad}"
            );
        }
    }

    proptest! {
        #[test]
        fn dowolny_tekst_nie_powoduje_paniki(text in ".{0,200}") {
            let _ = eval(&text);
        }

        #[test]
        fn dowolne_wyrazenie_z_operatorow_nie_powoduje_paniki(
            text in "[0-9$%&()+\\-*/<>|^~! ]{0,120}"
        ) {
            let _ = eval(&text);
        }

        #[test]
        fn dodawanie_zgadza_sie_z_i64(a in -100_000_i32..100_000, b in -100_000_i32..100_000) {
            prop_assert_eq!(eval(&format!("{a} + {b}")), Ok(a + b));
            prop_assert_eq!(eval(&format!("{a} - ({b})")), Ok(a - b));
        }
    }
}
