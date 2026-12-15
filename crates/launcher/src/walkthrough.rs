//! Stan okna Walkthrough (ETAP R33, #4 z `docs/DECYZJE-MENU.md`): które kroki są ukończone.
//!
//! Krok jest ukończony, gdy gracz odhaczył go ręcznie („odhaczone”) albo gra spełniła jego warunek — flaga
//! `EVENT_*`, odwiedzona mapa, bit `wTownVisitedFlag` ([`rustred_core::walkthrough::WalkStep::condition_met`]);
//! takie kroki trafiają do „zaliczone” i zostają po zamknięciu programu (jak `postep.json` w PyRed).
//!
//! Stan w pliku `walkthrough.txt` w katalogu danych (`klucz=wartość`, jak `kroki.txt`): `odhaczone=klucz,…`
//! i `zaliczone=klucz,…` z kluczami kroków [`WALKTHROUGH`]. Dane z pliku są niezaufane: odczyt tylko zwykłego
//! pliku do [`LIMIT_PLIKU`] bajtów, tylko UTF-8, najwyżej [`MAX_LINII`] linii; linia ze znakiem sterującym,
//! nieznany klucz pliku albo kroku są pomijane. Zapis: [`crate::pliki::zapisz_atomowo`].

use std::path::{Path, PathBuf};

use rustred_core::walkthrough::{DoneDef, GameProgress, WALKTHROUGH, WalkDef, WalkStep};

/// Nazwa pliku stanu w katalogu danych użytkownika.
pub const PLIK_WALKTHROUGH: &str = "walkthrough.txt";
/// Największy przyjmowany plik (bajty); pełne listy kluczy mają ~1 KB.
pub const LIMIT_PLIKU: u64 = 4096;
/// Najwięcej czytanych linii.
pub const MAX_LINII: usize = 64;

/// Wszystkie kroki po kolei: (rozdział, krok).
pub fn kroki() -> impl Iterator<Item = (usize, &'static WalkDef)> {
    WALKTHROUGH
        .iter()
        .enumerate()
        .flat_map(|(c, rozdzial)| rozdzial.steps.iter().map(move |k| (c, k)))
}

/// Liczba kroków.
#[must_use]
pub fn liczba_krokow() -> usize {
    WALKTHROUGH.iter().map(|c| c.steps.len()).sum()
}

/// Numer kroku (kolejność [`kroki`]) o kluczu `klucz`.
fn numer(klucz: &str) -> Option<usize> {
    kroki().position(|(_, k)| k.key == klucz)
}

/// Stan ukończenia kroków (numery w kolejności [`kroki`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Postep {
    /// Kroki odhaczone ręcznie.
    odhaczone: Vec<bool>,
    /// Kroki zaliczone przez grę.
    zaliczone: Vec<bool>,
}

impl Postep {
    /// Pusty stan.
    #[must_use]
    pub fn nowy() -> Self {
        Self {
            odhaczone: vec![false; liczba_krokow()],
            zaliczone: vec![false; liczba_krokow()],
        }
    }

    /// Czy krok `n` jest ukończony (ręcznie albo przez grę).
    #[must_use]
    pub fn ukonczony(&self, n: usize) -> bool {
        self.odhaczone.get(n).copied().unwrap_or(false) || self.zaliczone.get(n).copied().unwrap_or(false)
    }

    /// Liczba ukończonych kroków.
    #[must_use]
    pub fn ile_ukonczonych(&self) -> usize {
        (0..liczba_krokow()).filter(|&n| self.ukonczony(n)).count()
    }

    /// Pierwszy nieukończony krok (`next_step` w PyRed).
    #[must_use]
    pub fn nastepny(&self) -> Option<usize> {
        (0..liczba_krokow()).find(|&n| !self.ukonczony(n))
    }

    /// Ręczne przełączenie kroku `n`: ukończony → nieukończony (zdejmuje oba znaczniki; warunek gry spełniony
    /// dalej zaliczy go z powrotem), nieukończony → odhaczony. `true`, gdy stan się zmienił.
    pub fn przelacz(&mut self, n: usize) -> bool {
        if n >= liczba_krokow() {
            return false;
        }
        if self.ukonczony(n) {
            for lista in [&mut self.odhaczone, &mut self.zaliczone] {
                if let Some(b) = lista.get_mut(n) {
                    *b = false;
                }
            }
        } else if let Some(b) = self.odhaczone.get_mut(n) {
            *b = true;
        }
        true
    }

    /// Zalicza kroki, których warunek gra spełnia: `kroki_gry` z danych pokered (puste, gdy gra jeszcze się nie
    /// uruchomiła — wtedy tylko mapy z `mapa`), `postep` z ostatniej klatki, `mapa` — etykieta bieżącej mapy.
    /// `true`, gdy coś doszło.
    pub fn obserwuj(
        &mut self,
        kroki_gry: &[WalkStep],
        postep: Option<&GameProgress>,
        mapa: Option<&str>,
    ) -> bool {
        let odwiedzona = |etykieta: &str| mapa == Some(etykieta);
        let mut zmiana = false;
        for (n, (_, def)) in kroki().enumerate() {
            if self.zaliczone.get(n).copied().unwrap_or(true) {
                continue;
            }
            let spelniony = match kroki_gry.iter().find(|s| s.key == def.key) {
                Some(krok) => krok.condition_met(postep, &odwiedzona),
                None => matches!(def.done, DoneDef::Map(etykieta) if odwiedzona(etykieta)),
            };
            if spelniony && let Some(b) = self.zaliczone.get_mut(n) {
                *b = true;
                zmiana = true;
            }
        }
        zmiana
    }

    /// „Od nowa”: nic nie jest ukończone.
    pub fn od_nowa(&mut self) {
        *self = Self::nowy();
    }

    /// Czy cokolwiek jest ukończone (link „od nowa”).
    #[must_use]
    pub fn ma_ukonczone(&self) -> bool {
        self.ile_ukonczonych() > 0
    }
}

/// Ścieżka pliku: `<katalog danych>/walkthrough.txt`.
#[must_use]
pub fn sciezka() -> Option<PathBuf> {
    rustred_asm::fs::user_data_dir().map(|d| d.join(PLIK_WALKTHROUGH))
}

/// Czyta stan; brak pliku — pusty stan bez błędu.
///
/// # Errors
/// Opis błędu odczytu (nie zwykły plik, za duży, nie UTF-8); wywołujący zaczyna wtedy od pustego stanu.
pub fn wczytaj(sciezka: &Path) -> Result<Postep, String> {
    if !sciezka.exists() {
        return Ok(Postep::nowy());
    }
    let bajty = rustred_asm::fs::read_regular_file(sciezka, LIMIT_PLIKU).map_err(|e| e.to_string())?;
    let tekst = std::str::from_utf8(&bajty).map_err(|_| "plik nie jest tekstem UTF-8".to_owned())?;
    Ok(parsuj(tekst))
}

/// Zapisuje stan atomowo (plik tymczasowy 0600 + `rename`, katalog 0700).
///
/// # Errors
/// Opis błędu wejścia-wyjścia.
pub fn zapisz(sciezka: &Path, postep: &Postep) -> Result<(), String> {
    crate::pliki::zapisz_atomowo(sciezka, tekst(postep).as_bytes())
}

/// Treść pliku: komentarz, wersja i listy kluczy.
#[must_use]
pub fn tekst(postep: &Postep) -> String {
    let lista = |znaczniki: &[bool]| {
        kroki()
            .zip(znaczniki)
            .filter(|&(_, &b)| b)
            .map(|((_, k), _)| k.key)
            .collect::<Vec<_>>()
            .join(",")
    };
    format!(
        "# RustRed — Walkthrough\nwersja=1\nodhaczone={}\nzaliczone={}\n",
        lista(&postep.odhaczone),
        lista(&postep.zaliczone)
    )
}

/// Parsuje treść pliku: nieznane klucze kroków są pomijane; przy kilku liniach tego samego klucza wygrywa ostatnia.
#[must_use]
pub fn parsuj(tekst: &str) -> Postep {
    let mut postep = Postep::nowy();
    for linia in tekst.lines().take(MAX_LINII) {
        let linia = linia.strip_suffix('\r').unwrap_or(linia);
        if linia.chars().any(char::is_control) {
            continue;
        }
        let Some((klucz, wartosc)) = linia.trim().split_once('=') else {
            continue;
        };
        let lista = match klucz.trim() {
            "odhaczone" => &mut postep.odhaczone,
            "zaliczone" => &mut postep.zaliczone,
            _ => continue,
        };
        lista.fill(false);
        for nazwa in wartosc.split(',').take(liczba_krokow()) {
            if let Some(b) = numer(nazwa.trim()).and_then(|n| lista.get_mut(n)) {
                *b = true;
            }
        }
    }
    postep
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use rustred_core::walkthrough::WalkDone;

    #[test]
    fn czterdziesci_krokow_i_nastepny() {
        assert_eq!(liczba_krokow(), 40);
        let mut p = Postep::nowy();
        assert_eq!(p.nastepny(), Some(0));
        assert!(p.przelacz(0));
        assert!(p.ukonczony(0));
        assert_eq!(p.nastepny(), Some(1));
        assert!(p.przelacz(0));
        assert!(!p.ukonczony(0));
        assert!(!p.przelacz(40));
        for n in 0..40 {
            p.przelacz(n);
        }
        assert_eq!((p.nastepny(), p.ile_ukonczonych()), (None, 40));
        p.od_nowa();
        assert!(!p.ma_ukonczone());
    }

    #[test]
    fn gra_zalicza_kroki_z_flag_i_map() {
        let mut p = Postep::nowy();
        // Bez danych gry: mapa z tabeli (krok 0 — Pallet Town).
        assert!(p.obserwuj(&[], None, Some("PalletTown")));
        assert!(p.ukonczony(0));
        assert!(!p.obserwuj(&[], None, Some("PalletTown")));
        // Z danymi gry: flaga startera (krok 2).
        let krok = WalkStep {
            chapter: 0,
            story: 8,
            key: "starter",
            done: WalkDone::Events(vec![3]),
        };
        let mut postep = GameProgress {
            events: [0; 320],
            towns: [0; 2],
        };
        assert!(!p.obserwuj(std::slice::from_ref(&krok), Some(&postep), None));
        postep.events[0] = 8;
        assert!(p.obserwuj(std::slice::from_ref(&krok), Some(&postep), None));
        assert!(p.ukonczony(2));
        // Odznaczenie zdejmuje zaliczenie; spełniony warunek zalicza krok znowu.
        p.przelacz(2);
        assert!(!p.ukonczony(2));
        assert!(p.obserwuj(&[krok], Some(&postep), None));
    }

    #[test]
    fn tekst_i_parsowanie_w_obie_strony() {
        let mut p = Postep::nowy();
        p.przelacz(5);
        p.obserwuj(&[], None, Some("ViridianCity"));
        let t = tekst(&p);
        assert!(t.contains("odhaczone=paczka\n"), "{t}");
        assert!(t.contains("zaliczone=route1\n"), "{t}");
        assert_eq!(parsuj(&t), p);
    }

    #[test]
    fn nieznane_klucze_i_znaki_sterujace_pominiete() {
        let p = parsuj("odhaczone=starter,??, brock \nzaliczone\u{1b}=misty\nzle=1\n");
        assert_eq!(p.ile_ukonczonych(), 2);
        assert!(p.ukonczony(2) && p.ukonczony(11));
    }

    #[test]
    fn zapis_i_odczyt_pliku_w_tempfile() {
        let dir = tempfile::tempdir().unwrap();
        let plik = dir.path().join("dane").join(PLIK_WALKTHROUGH);
        assert_eq!(wczytaj(&plik).unwrap(), Postep::nowy());
        let mut p = Postep::nowy();
        p.przelacz(39);
        zapisz(&plik, &p).unwrap();
        assert_eq!(wczytaj(&plik).unwrap(), p);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let tryb = std::fs::metadata(&plik).unwrap().permissions().mode() & 0o777;
            assert_eq!(tryb, 0o600);
        }
        let duzy = dir.path().join("duzy.txt");
        std::fs::write(&duzy, vec![b'a'; 5000]).unwrap();
        assert!(wczytaj(&duzy).is_err());
        assert!(wczytaj(dir.path()).is_err());
        let zly = dir.path().join("zly.txt");
        std::fs::write(&zly, [0xFF, 0xFE]).unwrap();
        assert!(wczytaj(&zly).is_err());
    }

    proptest! {
        /// Dowolny tekst: bez paniki, zawsze 40 znaczników.
        #[test]
        fn parser_nie_panikuje(tekst in "\\PC{0,800}") {
            let p = parsuj(&tekst);
            prop_assert_eq!(p.odhaczone.len(), 40);
            prop_assert_eq!(p.zaliczone.len(), 40);
        }

        /// Dowolne odhaczenia wracają po zapisie.
        #[test]
        fn odhaczenia_wracaja(lista in proptest::collection::vec(0..40_usize, 0..80)) {
            let mut p = Postep::nowy();
            for n in lista {
                p.przelacz(n);
            }
            prop_assert_eq!(parsuj(&tekst(&p)), p);
        }
    }
}
