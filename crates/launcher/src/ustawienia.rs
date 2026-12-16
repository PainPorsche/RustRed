//! Ustawienia launchera zapamiętane między uruchomieniami (ETAP R30, D94): motyw, język, prędkość, powiększenie,
//! tryb PAIN/PORSCHE i przyspieszacze #24, #27–#29; od ETAPU R34 jakość obrazu PAIN/BEST (#25) i nakładka F1 (#13).
//!
//! Plik `ustawienia.txt` w katalogu danych użytkownika ([`rustred_asm::fs::user_data_dir`]) w formacie
//! `klucz=wartość` (bez nowych zależności). Dane z pliku są niezaufane (model zagrożeń: „JSON z ustawieniami”):
//! odczyt tylko zwykłego pliku do [`LIMIT_PLIKU`] bajtów, tylko UTF-8, najwyżej [`MAX_LINII`] linii; linia ze
//! znakiem sterującym, nieznany klucz albo wartość spoza zakresu są pomijane — zostaje wartość domyślna
//! (jasny, PL, 1×, 3×, PORSCHE, jakość PAIN, bez nakładki: `docs/DESIGN_SPEC.md` §12 P1, `docs/DECYZJE-MENU.md` #9,
//! #12, #13, #25, D44). Zapis:
//! [`crate::pliki::zapisz_atomowo`] (plik tymczasowy 0600 + `rename`).

use std::path::{Path, PathBuf};

use rustred_core::port::Porsche;

use crate::teksty::Jezyk;

/// Nazwa pliku ustawień w katalogu danych użytkownika.
pub const PLIK_USTAWIEN: &str = "ustawienia.txt";
/// Największy przyjmowany plik ustawień (bajty); poprawny plik ma ~200 B.
pub const LIMIT_PLIKU: u64 = 4096;
/// Najwięcej czytanych linii; dalsze są pomijane.
pub const MAX_LINII: usize = 64;

/// Prędkości z Ustawień (#9).
const PREDKOSCI: [u8; 3] = [1, 2, 4];
/// Powiększenia obrazu (#12).
const POWIEKSZENIA: [u8; 4] = [1, 2, 3, 4];
/// Przyspieszenia animacji ataków (#28).
const ANIMACJE: [u8; 3] = [1, 2, 4];

/// Jakość obrazu gry (#25, ETAP R34; w PyRed „OG / BEST”).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Jakosc {
    /// Szarości DMG (`SZAROSCI`) — domyślnie.
    #[default]
    Pain,
    /// Palety Super Game Boya mapy (`SetPal_Overworld`, jak PyRed `sgb.py`).
    Best,
}

/// Zapamiętywane ustawienia okna.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ustawienia {
    /// Tryb ciemny (domyślnie jasny, P1).
    pub ciemny: bool,
    /// Język interfejsu (domyślnie PL).
    pub jezyk: Jezyk,
    /// Prędkość 1, 2 albo 4 (#9, domyślnie 1).
    pub predkosc: u8,
    /// Powiększenie 1–4 (#12, domyślnie 3).
    pub powiekszenie: u8,
    /// Przyspieszacze #24, #27–#29; tryb PAIN/PORSCHE wynika z nich (D44, domyślnie PORSCHE).
    pub porsche: Porsche,
    /// Jakość obrazu PAIN / BEST (#25, domyślnie PAIN).
    pub jakosc: Jakosc,
    /// Nakładka debugowania F1 (#13, domyślnie wyłączona; PyRed też ją zapamiętywał).
    pub nakladka: bool,
}

impl Default for Ustawienia {
    fn default() -> Self {
        Self {
            ciemny: false,
            jezyk: Jezyk::Pl,
            predkosc: 1,
            powiekszenie: 3,
            porsche: Porsche::PORSCHE,
            jakosc: Jakosc::Pain,
            nakladka: false,
        }
    }
}

/// Wynik odczytu: ustawienia i liczba pominiętych linii (zły format, znak sterujący, nieznany klucz, zła wartość).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Odczyt {
    /// Ustawienia po walidacji (brakujące albo złe wartości — domyślne).
    pub ustawienia: Ustawienia,
    /// Liczba pominiętych linii.
    pub pominiete: usize,
}

/// Ścieżka pliku ustawień: `<katalog danych>/ustawienia.txt`.
#[must_use]
pub fn sciezka_ustawien() -> Option<PathBuf> {
    rustred_asm::fs::user_data_dir().map(|d| d.join(PLIK_USTAWIEN))
}

/// Czyta ustawienia z pliku; brak pliku — domyślne bez błędu.
///
/// # Errors
/// Opis błędu odczytu (nie zwykły plik, za duży, nie UTF-8); wywołujący używa wtedy ustawień domyślnych.
pub fn wczytaj(sciezka: &Path) -> Result<Odczyt, String> {
    if !sciezka.exists() {
        return Ok(Odczyt {
            ustawienia: Ustawienia::default(),
            pominiete: 0,
        });
    }
    let bajty = rustred_asm::fs::read_regular_file(sciezka, LIMIT_PLIKU).map_err(|e| e.to_string())?;
    let tekst = std::str::from_utf8(&bajty).map_err(|_| "plik nie jest tekstem UTF-8".to_owned())?;
    Ok(parsuj(tekst))
}

/// Zapisuje ustawienia atomowo (plik tymczasowy 0600 + `rename`, katalog 0700).
///
/// # Errors
/// Opis błędu wejścia-wyjścia.
pub fn zapisz(sciezka: &Path, ustawienia: Ustawienia) -> Result<(), String> {
    crate::pliki::zapisz_atomowo(sciezka, tekst(ustawienia).as_bytes())
}

/// Treść pliku ustawień: komentarz i dwanaście par `klucz=wartość`.
#[must_use]
pub fn tekst(u: Ustawienia) -> String {
    let wl = |b: bool| if b { "wl" } else { "wyl" };
    let tryb = if u.porsche == Porsche::PORSCHE {
        "PORSCHE"
    } else if u.porsche == Porsche::PAIN {
        "PAIN"
    } else {
        "wlasny"
    };
    format!(
        "# RustRed — ustawienia launchera\nwersja=1\nmotyw={}\njezyk={}\npredkosc={}\npowiekszenie={}\ntryb={tryb}\n\
         szybki_tekst={}\nszybkie_walki={}\nanimacje={}\na_pomija={}\njakosc={}\nnakladka={}\n",
        if u.ciemny { "ciemny" } else { "jasny" },
        match u.jezyk {
            Jezyk::Pl => "pl",
            Jezyk::En => "en",
        },
        u.predkosc,
        u.powiekszenie,
        wl(u.porsche.szybki_tekst),
        wl(u.porsche.szybkie_walki),
        u.porsche.animacje,
        wl(u.porsche.a_pomija),
        match u.jakosc {
            Jakosc::Pain => "PAIN",
            Jakosc::Best => "BEST",
        },
        wl(u.nakladka),
    )
}

/// Parsuje treść pliku. Najpierw `tryb` (PAIN/PORSCHE ustawia cztery przyspieszacze), potem pojedyncze
/// przyspieszacze w kolejności pliku; przy powtórzonym kluczu wygrywa ostatni poprawny.
#[must_use]
pub fn parsuj(tekst: &str) -> Odczyt {
    let mut u = Ustawienia::default();
    let mut pominiete = 0_usize;
    let mut pary: Vec<(&str, &str)> = Vec::new();
    for (numer, linia) in tekst.lines().enumerate() {
        if numer >= MAX_LINII {
            pominiete += 1;
            continue;
        }
        let linia = linia.strip_suffix('\r').unwrap_or(linia);
        if linia.chars().any(char::is_control) {
            pominiete += 1;
            continue;
        }
        let linia = linia.trim();
        if linia.is_empty() || linia.starts_with('#') {
            continue;
        }
        match linia.split_once('=') {
            Some((klucz, wartosc)) => pary.push((klucz.trim(), wartosc.trim())),
            None => pominiete += 1,
        }
    }
    // Tryb przed przyspieszaczami — kolejność linii w pliku nie zmienia wyniku.
    let (tryby, reszta): (Vec<_>, Vec<_>) = pary.into_iter().partition(|(k, _)| *k == "tryb");
    for (_, wartosc) in tryby {
        match wartosc {
            "PORSCHE" => u.porsche = Porsche::PORSCHE,
            "PAIN" => u.porsche = Porsche::PAIN,
            "wlasny" => {}
            _ => pominiete += 1,
        }
    }
    for (klucz, wartosc) in reszta {
        if !ustaw(&mut u, klucz, wartosc) {
            pominiete += 1;
        }
    }
    Odczyt {
        ustawienia: u,
        pominiete,
    }
}

/// Ustawia jedno pole; `false` przy nieznanym kluczu albo wartości spoza zakresu (pole zostaje bez zmian).
fn ustaw(u: &mut Ustawienia, klucz: &str, wartosc: &str) -> bool {
    match klucz {
        "wersja" => wartosc == "1",
        "motyw" => wybor(&mut u.ciemny, wartosc, &[("jasny", false), ("ciemny", true)]),
        "jezyk" => wybor(&mut u.jezyk, wartosc, &[("pl", Jezyk::Pl), ("en", Jezyk::En)]),
        "predkosc" => liczba(&mut u.predkosc, wartosc, &PREDKOSCI),
        "powiekszenie" => liczba(&mut u.powiekszenie, wartosc, &POWIEKSZENIA),
        "szybki_tekst" => wl_wyl(&mut u.porsche.szybki_tekst, wartosc),
        "szybkie_walki" => wl_wyl(&mut u.porsche.szybkie_walki, wartosc),
        "animacje" => liczba(&mut u.porsche.animacje, wartosc, &ANIMACJE),
        "a_pomija" => wl_wyl(&mut u.porsche.a_pomija, wartosc),
        "jakosc" => wybor(
            &mut u.jakosc,
            wartosc,
            &[("PAIN", Jakosc::Pain), ("BEST", Jakosc::Best)],
        ),
        "nakladka" => wl_wyl(&mut u.nakladka, wartosc),
        _ => false,
    }
}

/// Wartość z listy nazw (dokładne dopasowanie).
fn wybor<T: Copy>(pole: &mut T, wartosc: &str, opcje: &[(&str, T)]) -> bool {
    match opcje.iter().find(|(nazwa, _)| *nazwa == wartosc) {
        Some(&(_, v)) => {
            *pole = v;
            true
        }
        None => false,
    }
}

/// `wl` albo `wyl`.
fn wl_wyl(pole: &mut bool, wartosc: &str) -> bool {
    wybor(pole, wartosc, &[("wl", true), ("wyl", false)])
}

/// Liczba dziesiętna z dozwolonej listy (bez znaku i spacji, najwyżej 3 cyfry przed parsowaniem).
fn liczba(pole: &mut u8, wartosc: &str, dozwolone: &[u8]) -> bool {
    if wartosc.is_empty() || wartosc.len() > 3 || !wartosc.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    match wartosc.parse::<u8>() {
        Ok(v) if dozwolone.contains(&v) => {
            *pole = v;
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Ustawienia różne od domyślnych we wszystkich polach.
    fn inne() -> Ustawienia {
        Ustawienia {
            ciemny: true,
            jezyk: Jezyk::En,
            predkosc: 4,
            powiekszenie: 2,
            porsche: Porsche {
                szybki_tekst: true,
                szybkie_walki: false,
                animacje: 2,
                a_pomija: true,
            },
            jakosc: Jakosc::Best,
            nakladka: true,
        }
    }

    #[test]
    fn tekst_i_parsowanie_w_obie_strony() {
        for u in [
            Ustawienia::default(),
            inne(),
            Ustawienia {
                porsche: Porsche::PAIN,
                ..Ustawienia::default()
            },
        ] {
            let odczyt = parsuj(&tekst(u));
            assert_eq!(odczyt.ustawienia, u);
            assert_eq!(odczyt.pominiete, 0);
        }
    }

    #[test]
    fn zle_wartosci_daja_domyslne() {
        let odczyt = parsuj(
            "motyw=fioletowy\njezyk=de\npredkosc=3\npowiekszenie=0\npowiekszenie=+4\nanimacje=255\n\
             szybki_tekst=tak\nnieznany=1\nbez_rownosci\npredkosc=0004\nwersja=2\njakosc=OG\nnakladka=1\n",
        );
        assert_eq!(odczyt.ustawienia, Ustawienia::default());
        assert_eq!(odczyt.pominiete, 13);
    }

    #[test]
    fn znaki_sterujace_odrzucaja_linie() {
        let odczyt = parsuj("motyw=ciemny\u{1b}[31m\njezyk=en\0\npredkosc=2\r\n\tpowiekszenie=4\n");
        assert!(!odczyt.ustawienia.ciemny);
        assert_eq!(odczyt.ustawienia.jezyk, Jezyk::Pl);
        assert_eq!(odczyt.ustawienia.predkosc, 2); // CRLF przyjęty
        assert_eq!(odczyt.ustawienia.powiekszenie, 3); // tabulator = znak sterujący
        assert_eq!(odczyt.pominiete, 3);
    }

    #[test]
    fn tryb_przed_przyspieszaczami_niezaleznie_od_kolejnosci() {
        let u = parsuj("animacje=2\ntryb=PAIN\n").ustawienia;
        assert_eq!(
            u.porsche,
            Porsche {
                animacje: 2,
                ..Porsche::PAIN
            }
        );
        assert_eq!(parsuj("tryb=PAIN\n").ustawienia.porsche, Porsche::PAIN);
        assert_eq!(parsuj("tryb=TURBO\n").ustawienia.porsche, Porsche::PORSCHE);
    }

    #[test]
    fn limit_linii() {
        let mut t = "# komentarz\n".repeat(MAX_LINII);
        t.push_str("motyw=ciemny\n");
        let odczyt = parsuj(&t);
        assert!(!odczyt.ustawienia.ciemny);
        assert_eq!(odczyt.pominiete, 1);
    }

    #[test]
    fn zapis_i_odczyt_pliku_w_tempfile() {
        let dir = tempfile::tempdir().unwrap();
        let sciezka = dir.path().join("dane").join(PLIK_USTAWIEN);
        // Brak pliku — domyślne bez błędu.
        assert_eq!(wczytaj(&sciezka).unwrap().ustawienia, Ustawienia::default());
        zapisz(&sciezka, inne()).unwrap();
        assert_eq!(
            wczytaj(&sciezka).unwrap(),
            Odczyt {
                ustawienia: inne(),
                pominiete: 0
            }
        );
        zapisz(&sciezka, Ustawienia::default()).unwrap();
        assert_eq!(wczytaj(&sciezka).unwrap().ustawienia, Ustawienia::default());
        assert_eq!(std::fs::read_dir(sciezka.parent().unwrap()).unwrap().count(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let tryb = std::fs::metadata(&sciezka).unwrap().permissions().mode();
            assert_eq!(tryb & 0o777, 0o600);
        }
    }

    #[test]
    fn odczyt_odrzuca_duzy_plik_katalog_i_nie_utf8() {
        let dir = tempfile::tempdir().unwrap();
        let duzy = dir.path().join("duzy.txt");
        std::fs::write(&duzy, vec![b'#'; usize::try_from(LIMIT_PLIKU).unwrap() + 1]).unwrap();
        assert!(wczytaj(&duzy).is_err());
        let binarny = dir.path().join("binarny.txt");
        std::fs::write(&binarny, [0xFF, 0xFE, b'\n']).unwrap();
        assert!(wczytaj(&binarny).is_err());
        assert!(wczytaj(dir.path()).is_err());
    }

    proptest! {
        #[test]
        fn parser_nie_panikuje_i_zwraca_wartosci_z_zakresu(tekst in "\\PC{0,600}") {
            let u = parsuj(&tekst).ustawienia;
            prop_assert!(PREDKOSCI.contains(&u.predkosc));
            prop_assert!(POWIEKSZENIA.contains(&u.powiekszenie));
            prop_assert!(ANIMACJE.contains(&u.porsche.animacje));
        }

        #[test]
        fn parser_dowolnych_bajtow(bajty in proptest::collection::vec(any::<u8>(), 0..600)) {
            let u = parsuj(&String::from_utf8_lossy(&bajty)).ustawienia;
            prop_assert!(PREDKOSCI.contains(&u.predkosc));
            prop_assert!(POWIEKSZENIA.contains(&u.powiekszenie));
        }
    }
}
