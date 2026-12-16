//! Plik `.sav` (ETAP R29): SRAM Game Boya (32 KiB) w katalogu danych użytkownika — odczyt z limitem i zapis atomowy.
//!
//! Dane z pliku są niezaufane (model zagrożeń: „Pliki `.sav`”): odczyt tylko zwykłego pliku o rozmiarze dokładnie
//! 32 KiB ([`rustred_asm::fs::read_regular_file`]), zakresy pól sprawdza [`rustred_core::engine::menus::save::validate_sav`]
//! przed wczytaniem do działającej gry (przy przycisku #3 i, od ETAPU R30, przy starcie gry). Zapis:
//! [`crate::pliki::zapisz_atomowo`] — przerwany zapis nie niszczy poprzedniego pliku.
//!
//! Od ETAPU R33 (D98, jak `savestate_auto_index` w RetroArch): każdy zapis to **nowy plik** `RustRed-NNNN.sav`
//! z numerem o jeden większym od największego w katalogu — żaden zapis nie nadpisuje poprzedniego; start gry
//! bierze najnowszy ([`najnowszy`]; stary `RustRed.sav` z R29–R32 jest najstarszy), a #3 „Wczytaj grę” otwiera
//! okno wyboru pliku ([`wpisy_katalogu`], `okno_wczytywania.rs`).

use std::path::{Path, PathBuf};

use rustred_core::engine::menus::save::{SRAM_SIZE, SavError, validate_sav};

/// Nazwa pliku zapisu sprzed numeracji (R29–R32); czytany jako najstarszy zapis.
pub const PLIK_SAV: &str = "RustRed.sav";
/// Początek nazwy numerowanego zapisu: `RustRed-0001.sav`.
pub const PREFIKS: &str = "RustRed-";
/// Największy numer zapisu (cztery cyfry).
pub const MAX_NUMER: u32 = 9999;
/// Najwięcej wpisów listy okna wyboru z jednego katalogu (numer i najnowszy zapis liczone są ze wszystkich nazw).
pub const MAX_WPISOW: usize = 1000;

/// Katalog danych użytkownika ([`rustred_asm::fs::user_data_dir`]) — tu trafiają zapisy.
#[must_use]
pub fn katalog_danych() -> Option<PathBuf> {
    rustred_asm::fs::user_data_dir()
}

/// Ścieżka najnowszego zapisu w katalogu danych (do startu gry i edytora); bez zapisów — `RustRed.sav`.
#[must_use]
pub fn sciezka_sav() -> Option<PathBuf> {
    let katalog = katalog_danych()?;
    Some(najnowszy(&katalog).unwrap_or_else(|| katalog.join(PLIK_SAV)))
}

/// Numer zapisu z nazwy pliku: `RustRed-0007.sav` → 7, `RustRed.sav` → 0; inne nazwy — `None`.
#[must_use]
pub fn numer_zapisu(nazwa: &str) -> Option<u32> {
    if nazwa == PLIK_SAV {
        return Some(0);
    }
    let cyfry = nazwa.strip_prefix(PREFIKS)?.strip_suffix(".sav")?;
    if cyfry.len() != 4 || !cyfry.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    cyfry.parse().ok().filter(|&n| (1..=MAX_NUMER).contains(&n))
}

/// Nazwa pliku zapisu o numerze `numer` (`RustRed-0007.sav`).
#[must_use]
pub fn nazwa_zapisu(numer: u32) -> String {
    format!("{PREFIKS}{numer:04}.sav")
}

/// Najnowszy zapis w katalogu (największy numer z [`numer_zapisu`], tylko zwykłe pliki) i największy numer zajęty
/// przez dowolny wpis (plik, katalog, dowiązanie).
///
/// Czyta **wszystkie** nazwy katalogu, pamiętając tylko maksimum (stała pamięć) — przegląd v0.27.0: z limitem
/// 1000 wpisów nowy zapis w większym katalogu mógł dostać numer istniejącego pliku.
fn przeglad_numerow(katalog: &Path) -> (Option<(u32, PathBuf)>, u32) {
    let Ok(wpisy) = std::fs::read_dir(katalog) else {
        return (None, 0);
    };
    let mut najnowszy: Option<(u32, PathBuf)> = None;
    let mut zajety = 0;
    for wpis in wpisy.filter_map(Result::ok) {
        let nazwa = wpis.file_name();
        let Some(numer) = nazwa.to_str().and_then(numer_zapisu) else {
            continue;
        };
        zajety = zajety.max(numer);
        let plik = wpis.file_type().is_ok_and(|t| t.is_file());
        if plik && najnowszy.as_ref().is_none_or(|(n, _)| numer > *n) {
            najnowszy = Some((numer, wpis.path()));
        }
    }
    (najnowszy, zajety)
}

/// Najnowszy zapis w katalogu: największy numer (`RustRed.sav` ma numer 0).
#[must_use]
pub fn najnowszy(katalog: &Path) -> Option<PathBuf> {
    przeglad_numerow(katalog).0.map(|(_, p)| p)
}

/// Ścieżka następnego zapisu: numer o jeden większy od największego w katalogu (wszystkie wpisy).
///
/// # Errors
/// Opis błędu, gdy numery się skończyły ([`MAX_NUMER`]).
pub fn nastepna_sciezka(katalog: &Path) -> Result<PathBuf, String> {
    let numer = przeglad_numerow(katalog).1 + 1;
    if numer > MAX_NUMER {
        return Err(format!("w katalogu jest już zapis {}", nazwa_zapisu(MAX_NUMER)));
    }
    Ok(katalog.join(nazwa_zapisu(numer)))
}

/// Zapisuje SRAM jako **nowy** plik `RustRed-NNNN.sav` ([`nastepna_sciezka`]) bez nadpisania istniejącego:
/// [`crate::pliki::zapisz_atomowo_nowy`] odmawia, gdy cel już jest (np. powstał w międzyczasie), wtedy próbuje
/// następnego numeru (najwyżej 16 razy).
///
/// # Errors
/// Opis błędu (numery się skończyły, błąd wejścia-wyjścia).
pub fn zapisz_nowy(katalog: &Path, dane: &[u8]) -> Result<PathBuf, String> {
    for _ in 0..16 {
        let sciezka = nastepna_sciezka(katalog)?;
        match crate::pliki::zapisz_atomowo_nowy(&sciezka, dane) {
            Ok(()) => return Ok(sciezka),
            Err(crate::pliki::BladNowego::Istnieje) => {}
            Err(crate::pliki::BladNowego::Inny(blad)) => return Err(blad),
        }
    }
    Err("nie udało się znaleźć wolnego numeru zapisu".to_owned())
}

/// Wpis okna wyboru zapisu: podkatalog albo plik `.sav`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wpis {
    /// Nazwa (znaki sterujące zamienione na `?`).
    pub nazwa: String,
    /// Pełna ścieżka.
    pub sciezka: PathBuf,
    /// Czy to katalog.
    pub katalog: bool,
    /// Numer zapisu ([`numer_zapisu`]) — kolejność plików.
    pub numer: Option<u32>,
    /// Czas ostatniej zmiany pliku.
    pub zmieniony: Option<std::time::SystemTime>,
}

/// Zawartość katalogu dla okna wyboru: podkatalogi (alfabetycznie), potem pliki `.sav` od najnowszego (numer,
/// potem czas zmiany). Pomijane: ukryte nazwy, dowiązania symboliczne, inne pliki; najwyżej [`MAX_WPISOW`].
///
/// # Errors
/// Opis błędu odczytu katalogu.
pub fn wpisy_katalogu(katalog: &Path) -> Result<Vec<Wpis>, String> {
    let mut wynik: Vec<Wpis> = std::fs::read_dir(katalog)
        .map_err(|e| e.to_string())?
        .take(MAX_WPISOW)
        .filter_map(Result::ok)
        .filter_map(|w| {
            let nazwa = w.file_name().to_string_lossy().into_owned();
            let typ = w.file_type().ok()?;
            if nazwa.starts_with('.') || typ.is_symlink() {
                return None;
            }
            let sav = typ.is_file()
                && std::path::Path::new(&nazwa)
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("sav"));
            if !typ.is_dir() && !sav {
                return None;
            }
            Some(Wpis {
                numer: numer_zapisu(&nazwa),
                nazwa: nazwa
                    .chars()
                    .map(|c| if c.is_control() { '?' } else { c })
                    .collect(),
                sciezka: w.path(),
                katalog: typ.is_dir(),
                zmieniony: w.metadata().ok().and_then(|m| m.modified().ok()),
            })
        })
        .collect();
    wynik.sort_by(|a, b| {
        b.katalog.cmp(&a.katalog).then_with(|| {
            if a.katalog {
                a.nazwa.to_lowercase().cmp(&b.nazwa.to_lowercase())
            } else {
                b.numer
                    .cmp(&a.numer)
                    .then(b.zmieniony.cmp(&a.zmieniony))
                    .then(a.nazwa.cmp(&b.nazwa))
            }
        })
    });
    Ok(wynik)
}

/// Opis zapisu do listy okna wyboru (z bajtów SRAM, bez danych pokered): czy jest poprawny zapis (imię, suma
/// kontrolna, zakresy), liczba odznak i czas gry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpisZapisu {
    /// Zapis przechodzi [`validate_sav`].
    pub poprawny: bool,
    /// Liczba odznak (`wObtainedBadges`).
    pub odznaki: u32,
    /// Czas gry: godziny i minuty (`wPlayTimeHours`, `wPlayTimeMinutes`).
    pub czas: (u8, u8),
}

/// Opis zapisu z pliku (`None`, gdy pliku nie da się przeczytać jako SRAM 32 KiB).
#[must_use]
pub fn opis_zapisu(sciezka: &Path, liczba_map: usize) -> Option<OpisZapisu> {
    let dane = wczytaj(sciezka).ok()?;
    let bajt = |etykieta: &str| {
        use rustred_core::engine::menus::save::{S_MAIN_DATA, W_MAIN_DATA_START, sram_index};
        let adres = rustred_core::mem::Gb::address_of(etykieta)?;
        let przesuniecie = adres.checked_sub(W_MAIN_DATA_START)?;
        dane.get(sram_index(S_MAIN_DATA.checked_add(przesuniecie)?))
            .copied()
    };
    Some(OpisZapisu {
        // Liczba map nieznana (gra jeszcze nie wczytała pokered): sprawdzenie tylko do granicy bajtu.
        poprawny: validate_sav(&dane, if liczba_map == 0 { 256 } else { liczba_map }).is_ok(),
        odznaki: bajt("wObtainedBadges").map_or(0, u8::count_ones),
        czas: (
            bajt("wPlayTimeHours").unwrap_or(0),
            bajt("wPlayTimeMinutes").unwrap_or(0),
        ),
    })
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
    fn numery_zapisow_i_nastepna_sciezka() {
        assert_eq!(numer_zapisu("RustRed.sav"), Some(0));
        assert_eq!(numer_zapisu("RustRed-0007.sav"), Some(7));
        for zla in [
            "RustRed-7.sav",
            "RustRed-0000.sav",
            "RustRed-00a1.sav",
            "RustRed-00001.sav",
            "x.sav",
        ] {
            assert_eq!(numer_zapisu(zla), None, "{zla}");
        }
        let dir = tempfile::tempdir().unwrap();
        let k = dir.path();
        assert_eq!(najnowszy(k), None);
        assert_eq!(nastepna_sciezka(k).unwrap(), k.join("RustRed-0001.sav"));
        std::fs::write(k.join(PLIK_SAV), [0]).unwrap();
        assert_eq!(najnowszy(k), Some(k.join(PLIK_SAV)));
        std::fs::write(k.join("RustRed-0002.sav"), [0]).unwrap();
        std::fs::write(k.join("RustRed-0010.sav"), [0]).unwrap();
        std::fs::create_dir(k.join("RustRed-0050.sav")).unwrap(); // katalog nie jest zapisem
        assert_eq!(najnowszy(k), Some(k.join("RustRed-0010.sav")));
        // Numer zajęty przez katalog też się liczy (R34: nowy zapis nie celuje w istniejącą nazwę).
        assert_eq!(nastepna_sciezka(k).unwrap(), k.join("RustRed-0051.sav"));
        std::fs::write(k.join("RustRed-9999.sav"), [0]).unwrap();
        assert!(nastepna_sciezka(k).is_err());
    }

    /// Przegląd v0.27.0: katalog z ponad 1000 wpisami — numer liczony ze wszystkich nazw, nic nie jest nadpisane.
    #[test]
    fn ponad_tysiac_zapisow_bez_nadpisania() {
        let dir = tempfile::tempdir().unwrap();
        let k = dir.path();
        for n in 1..=1500 {
            std::fs::write(k.join(nazwa_zapisu(n)), n.to_le_bytes()).unwrap();
        }
        assert_eq!(najnowszy(k), Some(k.join("RustRed-1500.sav")));
        assert_eq!(nastepna_sciezka(k).unwrap(), k.join("RustRed-1501.sav"));
        let dane = vec![7_u8; SRAM_SIZE];
        assert_eq!(zapisz_nowy(k, &dane).unwrap(), k.join("RustRed-1501.sav"));
        assert_eq!(wczytaj(&k.join("RustRed-1501.sav")).unwrap(), dane);
        // Stare pliki nietknięte.
        for n in [1_u32, 1000, 1498, 1500] {
            assert_eq!(std::fs::read(k.join(nazwa_zapisu(n))).unwrap(), n.to_le_bytes());
        }
        assert_eq!(std::fs::read_dir(k).unwrap().count(), 1501);
    }

    /// Cel zajęty przez katalog o nazwie zapisu: numer jest pomijany, nic nie jest nadpisane.
    #[test]
    fn zapis_nowy_omija_zajeta_nazwe() {
        let dir = tempfile::tempdir().unwrap();
        let k = dir.path();
        std::fs::write(k.join("RustRed-0001.sav"), [1]).unwrap();
        std::fs::create_dir(k.join("RustRed-0002.sav")).unwrap();
        assert_eq!(zapisz_nowy(k, &[9; 4]).unwrap(), k.join("RustRed-0003.sav"));
        assert_eq!(std::fs::read(k.join("RustRed-0001.sav")).unwrap(), [1]);
        assert!(k.join("RustRed-0002.sav").is_dir());
        // Bezpośrednio: istniejący cel → `Istnieje`, plik bez zmian, bez pliku tymczasowego.
        assert!(matches!(
            crate::pliki::zapisz_atomowo_nowy(&k.join("RustRed-0001.sav"), &[5]),
            Err(crate::pliki::BladNowego::Istnieje)
        ));
        assert_eq!(std::fs::read(k.join("RustRed-0001.sav")).unwrap(), [1]);
        assert_eq!(std::fs::read_dir(k).unwrap().count(), 3);
    }

    #[test]
    fn wpisy_katalogu_katalogi_potem_zapisy_od_najnowszego() {
        let dir = tempfile::tempdir().unwrap();
        let k = dir.path();
        for plik in [
            "RustRed-0001.sav",
            "RustRed-0003.sav",
            "inny.SAV",
            "notatka.txt",
            ".ukryty.sav",
            PLIK_SAV,
        ] {
            std::fs::write(k.join(plik), [0]).unwrap();
        }
        std::fs::create_dir(k.join("b")).unwrap();
        std::fs::create_dir(k.join("A")).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(k.join("RustRed-0001.sav"), k.join("RustRed-0009.sav")).unwrap();
        let nazwy: Vec<String> = wpisy_katalogu(k).unwrap().into_iter().map(|w| w.nazwa).collect();
        assert_eq!(
            nazwy,
            [
                "A",
                "b",
                "RustRed-0003.sav",
                "RustRed-0001.sav",
                "RustRed.sav",
                "inny.SAV"
            ]
        );
        assert!(wpisy_katalogu(&k.join("brak")).is_err());
    }

    #[test]
    fn opis_zapisu_z_pliku() {
        let dir = tempfile::tempdir().unwrap();
        let sciezka = dir.path().join("RustRed-0001.sav");
        crate::pliki::zapisz_atomowo(&sciezka, &plik(0)).unwrap();
        let opis = opis_zapisu(&sciezka, 248).unwrap();
        assert!(opis.poprawny);
        assert_eq!((opis.odznaki, opis.czas), (0, (0, 0)));
        std::fs::write(&sciezka, [0; 10]).unwrap();
        assert_eq!(opis_zapisu(&sciezka, 248), None);
        crate::pliki::zapisz_atomowo(&sciezka, &vec![0; SRAM_SIZE]).unwrap();
        assert!(!opis_zapisu(&sciezka, 248).unwrap().poprawny);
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
