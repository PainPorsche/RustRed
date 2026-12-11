//! Bezpieczny odczyt plików z katalogu pokered.
//!
//! Każdy plik pokered jest **niezaufany**. Odczyt:
//! 1. przyjmuje tylko ścieżkę względną bez `..` i bez części bezwzględnej,
//! 2. rozwiązuje symlinki (`canonicalize`) i sprawdza, że wynik leży w katalogu pokered (CWE-22, CWE-59),
//! 3. przyjmuje tylko zwykły plik — sprawdzane przed otwarciem i ponownie na otwartym pliku (CWE-367),
//! 4. sprawdza limit rozmiaru dla typu pliku i czyta najwyżej `limit + 1` bajtów (CWE-400, CWE-770).

use std::fs::File;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use crate::error::{AsmError, AsmResult, ErrorKind};

/// Rodzaj pliku z limitem rozmiaru.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// Kod i dane `.asm`/`.inc` — do 2 MiB.
    Asm,
    /// Grafika `.png` — do 1 MiB.
    Png,
    /// Bloki mapy `.blk`, zestawy bloków `.bst`, tilemapy `.tilemap` i RLE mapy regionu `.rle` — do 64 KiB.
    Blocks,
    /// Tabela symboli `pokered.sym` — do 4 MiB.
    Sym,
    /// ROM zbudowany z pokered (`pokered.gbc`, tylko narzędzie golden trace) — do 2 MiB.
    Rom,
}

impl FileKind {
    /// Limit rozmiaru w bajtach.
    #[must_use]
    pub const fn limit(self) -> u64 {
        match self {
            Self::Asm | Self::Rom => 2 * 1024 * 1024,
            Self::Png => 1024 * 1024,
            Self::Blocks => 64 * 1024,
            Self::Sym => 4 * 1024 * 1024,
        }
    }
}

/// Katalog pokered po sprawdzeniu (ścieżka kanoniczna).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PokeredDir {
    /// Ścieżka kanoniczna katalogu.
    root: PathBuf,
}

impl PokeredDir {
    /// Otwiera katalog pokered: musi istnieć i być katalogiem.
    ///
    /// # Errors
    /// [`ErrorKind::Io`], gdy katalogu nie ma; [`ErrorKind::NotRegularFile`], gdy to nie katalog.
    pub fn open(path: &Path) -> AsmResult<Self> {
        let root = path
            .canonicalize()
            .map_err(|e| AsmError::new(ErrorKind::Io(e.kind().to_string())).in_file(path))?;
        let meta = root
            .metadata()
            .map_err(|e| AsmError::new(ErrorKind::Io(e.kind().to_string())).in_file(path))?;
        if !meta.is_dir() {
            return Err(AsmError::new(ErrorKind::NotRegularFile).in_file(path));
        }
        Ok(Self { root })
    }

    /// Ścieżka kanoniczna katalogu.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Sprawdza ścieżkę względną i zwraca pełną ścieżkę kanoniczną wewnątrz katalogu.
    ///
    /// # Errors
    /// [`ErrorKind::BadRelativePath`], [`ErrorKind::OutsideRoot`], [`ErrorKind::Io`].
    pub fn resolve(&self, relative: &str) -> AsmResult<PathBuf> {
        let rel = Path::new(relative);
        let ok = !relative.is_empty()
            && rel
                .components()
                .all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
        if !ok {
            return Err(AsmError::new(ErrorKind::BadRelativePath).in_file(relative));
        }
        let full = self
            .root
            .join(rel)
            .canonicalize()
            .map_err(|e| AsmError::new(ErrorKind::Io(e.kind().to_string())).in_file(relative))?;
        if !full.starts_with(&self.root) {
            return Err(AsmError::new(ErrorKind::OutsideRoot).in_file(relative));
        }
        Ok(full)
    }

    /// Nazwy zwykłych plików z rozszerzeniem `extension` w katalogu `relative`, posortowane (najwyżej 2000).
    ///
    /// # Errors
    /// Błąd ścieżki albo odczytu katalogu; [`ErrorKind::TooLarge`], gdy wpisów jest więcej niż limit.
    pub fn list_files(&self, relative: &str, extension: &str) -> AsmResult<Vec<String>> {
        const MAX_ENTRIES: u64 = 2000;
        let full = self.resolve(relative)?;
        let io = |e: std::io::Error| AsmError::new(ErrorKind::Io(e.kind().to_string())).in_file(relative);
        let mut names = Vec::new();
        let mut count: u64 = 0;
        for entry in std::fs::read_dir(&full).map_err(io)? {
            count = count.saturating_add(1);
            if count > MAX_ENTRIES {
                return Err(AsmError::new(ErrorKind::TooLarge {
                    size: count,
                    limit: MAX_ENTRIES,
                })
                .in_file(relative));
            }
            let entry = entry.map_err(io)?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let matches = Path::new(&name)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case(extension));
            if matches && entry.file_type().map_err(io)?.is_file() {
                names.push(name);
            }
        }
        names.sort();
        Ok(names)
    }

    /// Czyta plik jako bajty z limitem dla `kind`.
    ///
    /// # Errors
    /// Każdy błąd ścieżki, typu pliku, rozmiaru i odczytu jako [`AsmError`] z nazwą pliku.
    pub fn read(&self, relative: &str, kind: FileKind) -> AsmResult<Vec<u8>> {
        let full = self.resolve(relative)?;
        read_regular_file(&full, kind.limit()).map_err(|e| e.in_file(relative))
    }

    /// Czyta plik tekstowy UTF-8 z limitem dla `kind`.
    ///
    /// # Errors
    /// Jak [`PokeredDir::read`], a dodatkowo [`ErrorKind::NotUtf8`].
    pub fn read_text(&self, relative: &str, kind: FileKind) -> AsmResult<String> {
        let bytes = self.read(relative, kind)?;
        String::from_utf8(bytes).map_err(|_| AsmError::new(ErrorKind::NotUtf8).in_file(relative))
    }
}

/// Ile katalogów nad plikiem programu przeszukuje [`find_pokered_dir`] (`target/release/rustred` → katalog repo to 2).
const POKERED_SEARCH_DEPTH: usize = 4;

/// Katalog danych programu w profilu użytkownika (D61): macOS `~/Library/Application Support/RustRed`, Windows
/// `%APPDATA%\RustRed`, Linux `$XDG_DATA_HOME/RustRed` albo `~/.local/share/RustRed`.
///
/// Zmienne środowiskowe to dane niezaufane: przyjmowana jest tylko ścieżka bezwzględna; inaczej `None`.
#[must_use]
pub fn user_data_dir() -> Option<PathBuf> {
    let absolute = |name: &str| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    if cfg!(target_os = "macos") {
        absolute("HOME").map(|h| h.join("Library").join("Application Support").join("RustRed"))
    } else if cfg!(windows) {
        absolute("APPDATA").map(|a| a.join("RustRed"))
    } else {
        absolute("XDG_DATA_HOME")
            .or_else(|| absolute("HOME").map(|h| h.join(".local").join("share")))
            .map(|d| d.join("RustRed"))
    }
}

/// Katalog pokered: podany jawnie (`--pokered`, zmienna `POKERED_DIR`), potem `pokered/` w katalogu danych
/// ([`user_data_dir`], tu zapisuje przycisk „Pobierz dane gry”), w bieżącym katalogu i obok pliku programu oraz
/// w katalogach nad nim (do 4 poziomów).
///
/// Dzięki temu program działa uruchomiony z dowolnego miejsca: `cargo run` w repozytorium, `target/release/rustred`
/// z Findera (bieżący katalog to wtedy `/`) i rozpakowane wydanie. Gdy nic nie pasuje, zwraca `pokered` (błąd „brak
/// katalogu” zgłosi [`PokeredDir::open`]). Znaleziony katalog to dalej dane niezaufane — czyta go [`PokeredDir`]
/// z limitami.
#[must_use]
pub fn find_pokered_dir(explicit: Option<PathBuf>) -> PathBuf {
    if let Some(path) = explicit {
        return path;
    }
    let mut candidates: Vec<PathBuf> = user_data_dir().map(|d| d.join("pokered")).into_iter().collect();
    candidates.push(PathBuf::from("pokered"));
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.canonicalize().ok())
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
    {
        candidates.extend(
            dir.ancestors()
                .take(POKERED_SEARCH_DEPTH + 1)
                .map(|d| d.join("pokered")),
        );
    }
    candidates
        .into_iter()
        .find(|c| c.is_dir())
        .unwrap_or_else(|| PathBuf::from("pokered"))
}

/// Czyta zwykły plik o rozmiarze najwyżej `limit` bajtów (dowolna ścieżka — np. `.sav` wybrany w oknie).
///
/// # Errors
/// [`ErrorKind::NotRegularFile`] (katalog, FIFO, urządzenie), [`ErrorKind::TooLarge`], [`ErrorKind::Io`].
pub fn read_regular_file(path: &Path, limit: u64) -> AsmResult<Vec<u8>> {
    let io = |e: std::io::Error| AsmError::new(ErrorKind::Io(e.kind().to_string()));
    // 1. Przed otwarciem: bez otwierania FIFO (otwarcie FIFO bez pisarza blokuje się).
    let meta = std::fs::metadata(path).map_err(io)?;
    if !meta.is_file() {
        return Err(ErrorKind::NotRegularFile.into());
    }
    if meta.len() > limit {
        return Err(ErrorKind::TooLarge {
            size: meta.len(),
            limit,
        }
        .into());
    }
    let file = File::open(path).map_err(io)?;
    // 2. Na otwartym pliku: plik mógł zostać podmieniony między sprawdzeniem a otwarciem.
    let meta = file.metadata().map_err(io)?;
    if !meta.is_file() {
        return Err(ErrorKind::NotRegularFile.into());
    }
    let mut data = Vec::new();
    file.take(limit.saturating_add(1))
        .read_to_end(&mut data)
        .map_err(io)?;
    let size = u64::try_from(data.len()).unwrap_or(u64::MAX);
    if size > limit {
        return Err(ErrorKind::TooLarge { size, limit }.into());
    }
    Ok(data)
}

#[cfg(test)]
mod tests {

    #[test]
    fn katalog_pokered_jawny_albo_znaleziony() {
        assert_eq!(
            find_pokered_dir(Some(PathBuf::from("/x/y"))),
            PathBuf::from("/x/y")
        );
        // Test biegnie z katalogu crate'a; program testowy leży w target/…/deps — `pokered/` repozytorium (jeśli jest)
        // znajduje się w katalogach nad plikiem programu.
        let found = find_pokered_dir(None);
        assert_eq!(found.file_name().and_then(|n| n.to_str()), Some("pokered"));
    }

    use super::*;

    #[test]
    fn sciezki_z_kropkami_i_bezwzgledne_sa_odrzucane() {
        let dir = tempfile::tempdir().unwrap();
        let pokered = PokeredDir::open(dir.path()).unwrap();
        for bad in ["", "../x.asm", "a/../../x.asm", "/etc/passwd"] {
            assert_eq!(
                pokered.resolve(bad).unwrap_err().kind,
                ErrorKind::BadRelativePath,
                "{bad}"
            );
        }
    }

    #[test]
    fn limit_rozmiaru() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("duzy.blk"), vec![0_u8; 64 * 1024 + 1]).unwrap();
        std::fs::write(dir.path().join("ok.blk"), vec![0_u8; 16]).unwrap();
        let pokered = PokeredDir::open(dir.path()).unwrap();
        assert!(matches!(
            pokered.read("duzy.blk", FileKind::Blocks).unwrap_err().kind,
            ErrorKind::TooLarge { .. }
        ));
        assert_eq!(pokered.read("ok.blk", FileKind::Blocks).unwrap().len(), 16);
    }

    #[test]
    fn katalog_to_nie_plik() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("pod")).unwrap();
        let pokered = PokeredDir::open(dir.path()).unwrap();
        assert_eq!(
            pokered.read("pod", FileKind::Asm).unwrap_err().kind,
            ErrorKind::NotRegularFile
        );
    }
}
