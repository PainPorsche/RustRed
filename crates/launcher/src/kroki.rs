//! Kolejka „Następne kroki gry” w launcherze (ETAP R32, #11 + #17 + #20, `docs/DECYZJE-MENU.md`): które kroki są
//! już „Wykonane” (kolejność kliknięć) i które pokazać jako następne.
//!
//! Stan zapamiętany w pliku `kroki.txt` w katalogu danych użytkownika (`klucz=wartość`, jak `ustawienia.txt`):
//! `wykonane=klucz,klucz,…` z kluczami [`rustred_core::story::STORY_STEPS`]. Dane z pliku są niezaufane: odczyt
//! tylko zwykłego pliku do [`LIMIT_PLIKU`] bajtów, tylko UTF-8, najwyżej [`MAX_LINII`] linii; linia ze znakiem
//! sterującym, nieznany klucz pliku albo kroku i powtórzenia są pomijane. Zapis: [`crate::pliki::zapisz_atomowo`].

use std::path::{Path, PathBuf};

use rustred_core::story::STORY_STEPS;

/// Nazwa pliku stanu kolejki w katalogu danych użytkownika.
pub const PLIK_KROKOW: &str = "kroki.txt";
/// Największy przyjmowany plik (bajty); pełna lista kluczy ma ~700 B.
pub const LIMIT_PLIKU: u64 = 4096;
/// Najwięcej czytanych linii.
pub const MAX_LINII: usize = 64;
/// Ile następnych kroków pokazuje karta (PyRed `NASTEPNE_TELEPORTY`).
pub const NASTEPNE: usize = 6;
/// Ile ostatnio wykonanych kroków pokazuje karta (PyRed `wykonane[-8:]`).
pub const OSTATNIE_WYKONANE: usize = 8;

/// Stan kolejki: numery kroków (indeksy [`STORY_STEPS`]) w kolejności wykonania.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kolejka {
    /// Wykonane kroki, bez powtórzeń.
    wykonane: Vec<usize>,
}

impl Kolejka {
    /// Pierwsze `n` niewykonanych kroków w kolejności fabuły.
    #[must_use]
    pub fn nastepne(&self, n: usize) -> Vec<usize> {
        (0..STORY_STEPS.len())
            .filter(|i| !self.wykonane.contains(i))
            .take(n)
            .collect()
    }

    /// #17 „Następna interakcja”: pierwszy niewykonany krok.
    #[must_use]
    pub fn pierwszy(&self) -> Option<usize> {
        self.nastepne(1).first().copied()
    }

    /// Ostatnie `n` wykonanych kroków (najstarszy pierwszy).
    #[must_use]
    pub fn ostatnie_wykonane(&self, n: usize) -> &[usize] {
        let od = self.wykonane.len().saturating_sub(n);
        self.wykonane.get(od..).unwrap_or(&[])
    }

    /// Czy coś jest wykonane (przycisk „od nowa”).
    #[must_use]
    pub fn ma_wykonane(&self) -> bool {
        !self.wykonane.is_empty()
    }

    /// Kliknięty krok od razu przechodzi do „Wykonane”; `true`, gdy stan się zmienił.
    pub fn wykonaj(&mut self, krok: usize) -> bool {
        if krok >= STORY_STEPS.len() || self.wykonane.contains(&krok) {
            return false;
        }
        self.wykonane.push(krok);
        true
    }

    /// „Od nowa”: pusta lista wykonanych.
    pub fn od_nowa(&mut self) {
        self.wykonane.clear();
    }
}

/// Ścieżka pliku: `<katalog danych>/kroki.txt`.
#[must_use]
pub fn sciezka_krokow() -> Option<PathBuf> {
    rustred_asm::fs::user_data_dir().map(|d| d.join(PLIK_KROKOW))
}

/// Czyta stan kolejki; brak pliku — pusta lista bez błędu.
///
/// # Errors
/// Opis błędu odczytu (nie zwykły plik, za duży, nie UTF-8); wywołujący zaczyna wtedy od pustej listy.
pub fn wczytaj(sciezka: &Path) -> Result<Kolejka, String> {
    if !sciezka.exists() {
        return Ok(Kolejka::default());
    }
    let bajty = rustred_asm::fs::read_regular_file(sciezka, LIMIT_PLIKU).map_err(|e| e.to_string())?;
    let tekst = std::str::from_utf8(&bajty).map_err(|_| "plik nie jest tekstem UTF-8".to_owned())?;
    Ok(parsuj(tekst))
}

/// Zapisuje stan atomowo (plik tymczasowy 0600 + `rename`, katalog 0700).
///
/// # Errors
/// Opis błędu wejścia-wyjścia.
pub fn zapisz(sciezka: &Path, kolejka: &Kolejka) -> Result<(), String> {
    crate::pliki::zapisz_atomowo(sciezka, tekst(kolejka).as_bytes())
}

/// Treść pliku: komentarz, wersja i lista kluczy wykonanych kroków.
#[must_use]
pub fn tekst(kolejka: &Kolejka) -> String {
    let klucze: Vec<&str> = kolejka
        .wykonane
        .iter()
        .filter_map(|&i| STORY_STEPS.get(i).map(|s| s.key))
        .collect();
    format!(
        "# RustRed — kolejka „Następne kroki gry”\nwersja=1\nwykonane={}\n",
        klucze.join(",")
    )
}

/// Parsuje treść pliku: nieznane klucze kroków i powtórzenia są pomijane; przy kilku liniach `wykonane` wygrywa
/// ostatnia.
#[must_use]
pub fn parsuj(tekst: &str) -> Kolejka {
    let mut kolejka = Kolejka::default();
    for linia in tekst.lines().take(MAX_LINII) {
        let linia = linia.strip_suffix('\r').unwrap_or(linia);
        if linia.chars().any(char::is_control) {
            continue;
        }
        let Some(("wykonane", lista)) = linia.trim().split_once('=').map(|(k, w)| (k.trim(), w)) else {
            continue;
        };
        kolejka = Kolejka::default();
        for klucz in lista.split(',').take(STORY_STEPS.len()) {
            if let Some(i) = STORY_STEPS.iter().position(|s| s.key == klucz.trim()) {
                kolejka.wykonaj(i);
            }
        }
    }
    kolejka
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn klik_przenosi_krok_do_wykonanych_i_pokazuje_nastepny() {
        let mut k = Kolejka::default();
        assert_eq!(k.nastepne(3), vec![0, 1, 2]);
        assert!(k.wykonaj(0));
        assert!(!k.wykonaj(0));
        assert!(k.wykonaj(2));
        assert_eq!(k.nastepne(3), vec![1, 3, 4]);
        assert_eq!(k.pierwszy(), Some(1));
        assert_eq!(k.ostatnie_wykonane(1), &[2]);
        assert!(!k.wykonaj(STORY_STEPS.len()));
        k.od_nowa();
        assert!(!k.ma_wykonane());
        for i in 0..STORY_STEPS.len() {
            k.wykonaj(i);
        }
        assert_eq!(k.pierwszy(), None);
    }

    #[test]
    fn tekst_i_parsowanie_w_obie_strony() {
        let mut k = Kolejka::default();
        for i in [5, 0, 60, 7] {
            k.wykonaj(i);
        }
        assert_eq!(parsuj(&tekst(&k)), k);
        assert!(tekst(&k).contains("wykonane=pokoj_reda,tytul,hall_of_fame,oak_w_trawie\n"));
    }

    #[test]
    fn nieznane_klucze_powtorzenia_i_znaki_sterujace_pominiete() {
        let k = parsuj("wykonane=tytul,??,tytul, menu \nwykonane\u{1b}=oak\nzle=1\n");
        assert_eq!(k.ostatnie_wykonane(10), &[0, 1]);
    }

    #[test]
    fn zapis_i_odczyt_pliku_w_tempfile() {
        let dir = tempfile::tempdir().unwrap();
        let plik = dir.path().join("dane").join(PLIK_KROKOW);
        assert_eq!(wczytaj(&plik).unwrap(), Kolejka::default());
        let mut k = Kolejka::default();
        k.wykonaj(3);
        zapisz(&plik, &k).unwrap();
        assert_eq!(wczytaj(&plik).unwrap(), k);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let tryb = std::fs::metadata(&plik).unwrap().permissions().mode() & 0o777;
            assert_eq!(tryb, 0o600);
        }
    }

    #[test]
    fn odczyt_odrzuca_duzy_plik_i_katalog() {
        let dir = tempfile::tempdir().unwrap();
        let duzy = dir.path().join("duzy.txt");
        std::fs::write(&duzy, vec![b'a'; 5000]).unwrap();
        assert!(wczytaj(&duzy).is_err());
        assert!(wczytaj(dir.path()).is_err());
        let zly = dir.path().join("zly.txt");
        std::fs::write(&zly, [0xFF, 0xFE]).unwrap();
        assert!(wczytaj(&zly).is_err());
    }

    proptest! {
        /// Dowolny tekst: bez paniki, tylko znane kroki, bez powtórzeń.
        #[test]
        fn parser_nie_panikuje_i_daje_poprawne_kroki(tekst in "\\PC{0,800}") {
            let k = parsuj(&tekst);
            let w = k.ostatnie_wykonane(usize::MAX);
            prop_assert!(w.iter().all(|&i| i < STORY_STEPS.len()));
            let mut bez = w.to_vec();
            bez.sort_unstable();
            bez.dedup();
            prop_assert_eq!(bez.len(), w.len());
        }

        /// Dowolne klucze z tabeli w dowolnej kolejności wracają po zapisie.
        #[test]
        fn wybrane_kroki_wracaja(lista in proptest::collection::vec(0..STORY_STEPS.len(), 0..80)) {
            let mut k = Kolejka::default();
            for i in lista {
                k.wykonaj(i);
            }
            prop_assert_eq!(parsuj(&tekst(&k)), k);
        }
    }
}
