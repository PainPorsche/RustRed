//! Plik `.sav` (ETAP R29): SRAM Game Boya (32 KiB) w katalogu danych użytkownika — odczyt z limitem i zapis atomowy.
//!
//! Dane z pliku są niezaufane (model zagrożeń: „Pliki `.sav`”): odczyt tylko zwykłego pliku o rozmiarze dokładnie
//! 32 KiB ([`rustred_asm::fs::read_regular_file`]), zakresy pól sprawdza [`rustred_core::engine::menus::save::validate_sav`]
//! przed wczytaniem do działającej gry. Zapis: plik tymczasowy w tym samym katalogu (uprawnienia 0600), `sync`,
//! potem `rename` — przerwany zapis nie niszczy poprzedniego pliku.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use rustred_core::engine::menus::save::SRAM_SIZE;

/// Nazwa pliku zapisu w katalogu danych użytkownika.
pub const PLIK_SAV: &str = "RustRed.sav";

/// Ścieżka pliku zapisu: `<katalog danych>/RustRed.sav` ([`rustred_asm::fs::user_data_dir`]).
#[must_use]
pub fn sciezka_sav() -> Option<PathBuf> {
    rustred_asm::fs::user_data_dir().map(|d| d.join(PLIK_SAV))
}

/// Czyta plik `.sav`: zwykły plik o rozmiarze dokładnie 32 KiB.
///
/// # Errors
/// Opis błędu (brak pliku, nie zwykły plik, zły rozmiar).
pub fn wczytaj(sciezka: &Path) -> Result<Vec<u8>, String> {
    let limit = u64::try_from(SRAM_SIZE).unwrap_or(u64::MAX);
    let dane = rustred_asm::fs::read_regular_file(sciezka, limit).map_err(|e| e.to_string())?;
    if dane.len() != SRAM_SIZE {
        return Err(format!("plik ma {} B zamiast {SRAM_SIZE} B", dane.len()));
    }
    Ok(dane)
}

/// Zapisuje plik atomowo: katalog (0700), plik tymczasowy 0600 obok celu, `sync_all`, `rename` na cel.
///
/// # Errors
/// Opis błędu wejścia-wyjścia; plik tymczasowy jest wtedy usuwany.
pub fn zapisz_atomowo(sciezka: &Path, dane: &[u8]) -> Result<(), String> {
    let katalog = sciezka.parent().ok_or("brak katalogu pliku")?;
    let nazwa = sciezka
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("zła nazwa pliku")?;
    utworz_katalog(katalog)?;
    let tymczasowy = katalog.join(format!(".{nazwa}.tmp"));
    let wynik = (|| {
        let mut plik = otworz_nowy(&tymczasowy)?;
        plik.write_all(dane).map_err(|e| e.to_string())?;
        plik.sync_all().map_err(|e| e.to_string())?;
        drop(plik);
        std::fs::rename(&tymczasowy, sciezka).map_err(|e| e.to_string())
    })();
    if wynik.is_err() {
        let _ = std::fs::remove_file(&tymczasowy);
    }
    wynik
}

/// Tworzy katalog (z rodzicami); na Uniksie z prawami 0700.
fn utworz_katalog(katalog: &Path) -> Result<(), String> {
    let mut budowniczy = std::fs::DirBuilder::new();
    budowniczy.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        budowniczy.mode(0o700);
    }
    budowniczy.create(katalog).map_err(|e| e.to_string())
}

/// Otwiera plik tymczasowy do zapisu od zera; na Uniksie z prawami 0600 (stary plik tymczasowy jest zastępowany).
fn otworz_nowy(sciezka: &Path) -> Result<std::fs::File, String> {
    let _ = std::fs::remove_file(sciezka);
    let mut opcje = std::fs::OpenOptions::new();
    opcje.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opcje.mode(0o600);
    }
    opcje.open(sciezka).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zapis_atomowy_i_odczyt() {
        let dir = tempfile::tempdir().unwrap();
        let sciezka = dir.path().join("dane").join(PLIK_SAV);
        let dane = vec![0xA5_u8; SRAM_SIZE];
        zapisz_atomowo(&sciezka, &dane).unwrap();
        assert_eq!(wczytaj(&sciezka).unwrap(), dane);
        // Nadpisanie istniejącego pliku, bez pozostawionego pliku tymczasowego.
        zapisz_atomowo(&sciezka, &vec![1; SRAM_SIZE]).unwrap();
        assert_eq!(wczytaj(&sciezka).unwrap()[0], 1);
        let pliki: Vec<_> = std::fs::read_dir(sciezka.parent().unwrap()).unwrap().collect();
        assert_eq!(pliki.len(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let tryb = std::fs::metadata(&sciezka).unwrap().permissions().mode();
            assert_eq!(tryb & 0o777, 0o600);
        }
    }

    #[test]
    fn odczyt_odrzuca_zly_rozmiar_i_katalog() {
        let dir = tempfile::tempdir().unwrap();
        let maly = dir.path().join("maly.sav");
        std::fs::write(&maly, [0; 100]).unwrap();
        assert!(wczytaj(&maly).is_err());
        let duzy = dir.path().join("duzy.sav");
        std::fs::write(&duzy, vec![0; SRAM_SIZE + 1]).unwrap();
        assert!(wczytaj(&duzy).is_err());
        assert!(wczytaj(dir.path()).is_err());
        assert!(wczytaj(&dir.path().join("brak.sav")).is_err());
    }
}
