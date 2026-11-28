//! Błędy parserów i odczytu plików pokered — zawsze `Result`, nigdy panika.

use std::fmt;
use std::path::PathBuf;

/// Rodzaj błędu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorKind {
    /// Ścieżka względna jest niepoprawna (bezwzględna, z `..`, pusta).
    BadRelativePath,
    /// Ścieżka po rozwiązaniu symlinków wychodzi poza katalog pokered (CWE-22, CWE-59).
    OutsideRoot,
    /// To nie jest zwykły plik (katalog, FIFO, urządzenie…) (CWE-400).
    NotRegularFile,
    /// Plik jest większy niż limit dla swojego typu (CWE-400, CWE-770).
    TooLarge {
        /// Rzeczywisty rozmiar w bajtach (albo dolne ograniczenie, gdy odczyt przerwano).
        size: u64,
        /// Dozwolony limit w bajtach.
        limit: u64,
    },
    /// Plik ma inny rozmiar niż wymagany (np. `.sav` ≠ 32 KiB).
    WrongSize {
        /// Rzeczywisty rozmiar w bajtach.
        size: u64,
        /// Wymagany rozmiar w bajtach.
        expected: u64,
    },
    /// Plik nie jest poprawnym UTF-8.
    NotUtf8,
    /// Błąd wejścia/wyjścia (komunikat systemu).
    Io(String),
    /// Wyrażenie jest dłuższe niż limit.
    ExpressionTooLong,
    /// Wyrażenie jest zagnieżdżone głębiej niż limit.
    ExpressionTooDeep,
    /// Niepoprawna składnia wyrażenia (opis i pozycja w znakach).
    Syntax(String),
    /// Nieznana stała w wyrażeniu.
    UnknownSymbol(String),
    /// Przepełnienie arytmetyki 32-bitowej.
    Overflow,
    /// Dzielenie albo modulo przez zero.
    DivisionByZero,
    /// Przesunięcie bitowe o więcej niż 31 albo o liczbę ujemną.
    BadShift,
    /// Wymaganej definicji nie ma w pliku (np. `FadePal1`).
    Missing(String),
    /// Dane mają złą postać (opis).
    Invalid(String),
}

/// Błąd z kontekstem: plik i numer linii, jeśli są znane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AsmError {
    /// Rodzaj błędu.
    pub kind: ErrorKind,
    /// Plik, którego dotyczy błąd (ścieżka względem katalogu pokered albo pełna).
    pub path: Option<PathBuf>,
    /// Numer linii (od 1).
    pub line: Option<usize>,
}

impl AsmError {
    /// Błąd bez kontekstu.
    #[must_use]
    pub fn new(kind: ErrorKind) -> Self {
        Self {
            kind,
            path: None,
            line: None,
        }
    }

    /// Dodaje ścieżkę pliku.
    #[must_use]
    pub fn in_file(mut self, path: impl Into<PathBuf>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// Dodaje numer linii.
    #[must_use]
    pub fn at_line(mut self, line: usize) -> Self {
        self.line = Some(line);
        self
    }
}

impl From<ErrorKind> for AsmError {
    fn from(kind: ErrorKind) -> Self {
        Self::new(kind)
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadRelativePath => write!(f, "niepoprawna ścieżka względna"),
            Self::OutsideRoot => write!(f, "ścieżka wychodzi poza katalog pokered"),
            Self::NotRegularFile => write!(f, "to nie jest zwykły plik"),
            Self::TooLarge { size, limit } => write!(f, "plik za duży: {size} B (limit {limit} B)"),
            Self::WrongSize { size, expected } => {
                write!(f, "zły rozmiar pliku: {size} B (wymagane {expected} B)")
            }
            Self::NotUtf8 => write!(f, "plik nie jest tekstem UTF-8"),
            Self::Io(message) => write!(f, "błąd odczytu: {message}"),
            Self::ExpressionTooLong => write!(f, "wyrażenie za długie"),
            Self::ExpressionTooDeep => write!(f, "wyrażenie zbyt głęboko zagnieżdżone"),
            Self::Syntax(message) => write!(f, "błąd składni: {message}"),
            Self::UnknownSymbol(name) => write!(f, "nieznana stała {name}"),
            Self::Overflow => write!(f, "przepełnienie arytmetyki 32-bitowej"),
            Self::DivisionByZero => write!(f, "dzielenie przez zero"),
            Self::BadShift => write!(f, "przesunięcie bitowe poza zakresem 0–31"),
            Self::Missing(what) => write!(f, "brak {what}"),
            Self::Invalid(what) => write!(f, "niepoprawne dane: {what}"),
        }
    }
}

impl fmt::Display for AsmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(path) = &self.path {
            write!(f, "{}", crate::text::sanitize(&path.display().to_string()))?;
            if let Some(line) = self.line {
                write!(f, ":{line}")?;
            }
            write!(f, ": ")?;
        }
        write!(f, "{}", self.kind)
    }
}

impl std::error::Error for AsmError {}

/// Wynik operacji z błędem [`AsmError`].
pub type AsmResult<T> = Result<T, AsmError>;
