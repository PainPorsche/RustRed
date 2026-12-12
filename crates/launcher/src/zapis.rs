//! Plik `.sav` (ETAP R29): SRAM Game Boya (32 KiB) w katalogu danych użytkownika — odczyt z limitem i zapis atomowy.
//!
//! Dane z pliku są niezaufane (model zagrożeń: „Pliki `.sav`”): odczyt tylko zwykłego pliku o rozmiarze dokładnie
//! 32 KiB ([`rustred_asm::fs::read_regular_file`]), zakresy pól sprawdza [`rustred_core::engine::menus::save::validate_sav`]
//! przed wczytaniem do działającej gry (przy przycisku #3 i, od ETAPU R30, przy starcie gry). Zapis:
//! [`crate::pliki::zapisz_atomowo`] — przerwany zapis nie niszczy poprzedniego pliku.

use std::path::{Path, PathBuf};

use rustred_core::engine::menus::save::{SRAM_SIZE, SavError, validate_sav};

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

/// SRAM do startu gry z pliku `.sav` (ETAP R30, przegląd v0.23.0): pola poza zakresem, których gra nie sprawdza,
/// a które indeksują tablice ([`SavError::Zakres`]), odrzucają plik; brak imienia i zła suma kontrolna zostają
/// w SRAM — gra sama nie pokaże CONTINUE albo powie „The file data is destroyed!”, jak na Game Boyu.
///
/// # Errors
/// Opis błędu walidacji (pole poza zakresem albo zły rozmiar).
pub fn sram_na_start(dane: Vec<u8>, liczba_map: usize) -> Result<Vec<u8>, String> {
    match validate_sav(&dane, liczba_map) {
        Ok(()) | Err(SavError::BrakZapisu | SavError::SumaKontrolna) => Ok(dane),
        Err(blad) => Err(blad.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zapis_atomowy_i_odczyt() {
        let dir = tempfile::tempdir().unwrap();
        let sciezka = dir.path().join("dane").join(PLIK_SAV);
        let dane = vec![0xA5_u8; SRAM_SIZE];
        crate::pliki::zapisz_atomowo(&sciezka, &dane).unwrap();
        assert_eq!(wczytaj(&sciezka).unwrap(), dane);
        // Nadpisanie istniejącego pliku, bez pozostawionego pliku tymczasowego.
        crate::pliki::zapisz_atomowo(&sciezka, &vec![1; SRAM_SIZE]).unwrap();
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

    /// Indeks bajtu SRAM banku 1 (`$A000`–`$BFFF` → `$2000`–`$3FFF`).
    fn i(adres: u16) -> usize {
        0x2000 + usize::from(adres - 0xA000)
    }

    /// Plik z imieniem „A”, pustą drużyną, mapą `mapa` i poprawną sumą kontrolną.
    fn plik(mapa: u8) -> Vec<u8> {
        use rustred_core::engine::menus::save::{
            S_GAME_DATA, S_MAIN_DATA, S_MAIN_DATA_CHECK_SUM, S_PARTY_DATA, W_MAIN_DATA_START,
            game_data_check_sum,
        };
        let mut s = vec![0_u8; SRAM_SIZE];
        s[i(S_GAME_DATA)] = 0x80;
        s[i(S_GAME_DATA + 1)] = 0x50;
        s[i(S_MAIN_DATA + (0xD35E - W_MAIN_DATA_START))] = mapa; // wCurMap
        s[i(S_PARTY_DATA + 1)] = 0xFF; // koniec listy gatunków
        s[i(S_MAIN_DATA_CHECK_SUM)] = game_data_check_sum(&s).unwrap();
        s
    }

    #[test]
    fn sram_na_start_odrzuca_tylko_zakresy() {
        assert!(sram_na_start(plik(0), 248).is_ok());
        // Pusty SRAM (brak imienia) zostaje: gra nie pokaże CONTINUE.
        assert!(sram_na_start(vec![0; SRAM_SIZE], 248).is_ok());
        // Zła suma zostaje: gra powie „The file data is destroyed!”.
        let mut suma = plik(0);
        suma[i(rustred_core::engine::menus::save::S_MAIN_DATA_CHECK_SUM)] ^= 1;
        assert!(sram_na_start(suma, 248).is_ok());
        // Mapa poza listą map (indeks tablicy) — plik odrzucony.
        let blad = sram_na_start(plik(250), 248).unwrap_err();
        assert!(blad.contains("wCurMap"), "{blad}");
        assert!(sram_na_start(vec![0; 100], 248).is_err());
    }
}
