//! Okno wyboru zapisu #3 „Wczytaj grę” (ETAP R33, D98): przeglądarka katalogów w wyglądzie launchera — zapisy
//! `.sav` od najnowszego z liczbą odznak, czasem gry i stanem pliku, podkatalogi, „W górę”, „Katalog danych”.
//!
//! Jak menu „Load State” emulatorów (mGBA, `RetroArch`: sloty z opisem, najnowszy na górze, osobno „wczytaj plik…”),
//! ale bez systemowego okna dialogowego — bez nowych zależności i bez dostępu do schowka (D61). Wybrany plik
//! sprawdza wątek gry ([`crate::zapis::wczytaj`] + `validate_sav`) przed wczytaniem do działającej gry.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use eframe::egui::{
    self, Align2, CursorIcon, Rect, Sense, Ui, UiBuilder, ViewportBuilder, ViewportId, pos2, vec2,
};

use crate::gra::Gra;
use crate::kontrolki::{akapit, etykietka, karta, odstep, przeplyw, skroc};
use crate::motyw::{
    BRZEG_WALKTHROUGH, Czcionka, KARTA_WCZYTYWANIA, OKNO_WCZYTYWANIA, Paleta, WIERSZ_PLIKU, zmieszaj,
};
use crate::rysunek::{self, Ikona};
use crate::teksty::{Teksty, TekstyWyboruZapisu};
use crate::zapis::{OpisZapisu, Wpis};

/// Najwięcej plików `.sav` w katalogu, dla których okno czyta opis (32 KiB każdy).
const MAX_OPISOW: usize = 100;

/// Stan okna wyboru zapisu.
#[derive(Debug)]
pub struct WyborZapisu {
    /// Czy okno jest otwarte.
    pub otwarty: bool,
    /// Pokazywany katalog.
    katalog: PathBuf,
    /// Zawartość katalogu albo opis błędu odczytu (przed pierwszym otwarciem — pusta lista).
    wpisy: Result<Vec<Wpis>, String>,
    /// Opisy zapisów (po ścieżce); `None` — pliku nie da się przeczytać jako SRAM.
    opisy: HashMap<PathBuf, Option<OpisZapisu>>,
    /// Najnowszy zapis w katalogu (znacznik „najnowszy”).
    najnowszy: Option<PathBuf>,
    /// Wybrany plik.
    wybrany: Option<PathBuf>,
    /// Komunikat pod przyciskiem: (błąd, treść).
    komunikat: Option<(bool, String)>,
}

impl Default for WyborZapisu {
    fn default() -> Self {
        Self {
            otwarty: false,
            katalog: PathBuf::new(),
            wpisy: Ok(Vec::new()),
            opisy: HashMap::new(),
            najnowszy: None,
            wybrany: None,
            komunikat: None,
        }
    }
}

impl WyborZapisu {
    /// Otwiera okno w katalogu danych (zapisy gry) i czyta jego zawartość.
    pub fn otworz(&mut self, liczba_map: usize) {
        self.otwarty = true;
        self.komunikat = None;
        if let Some(katalog) = crate::zapis::katalog_danych() {
            self.przejdz(katalog, liczba_map);
        }
    }

    /// Pokazuje katalog `katalog`: wpisy, opisy zapisów, najnowszy zapis; wybór pliku jest zerowany.
    fn przejdz(&mut self, katalog: PathBuf, liczba_map: usize) {
        self.wpisy = crate::zapis::wpisy_katalogu(&katalog);
        self.opisy = self
            .wpisy
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter(|w| !w.katalog)
            .take(MAX_OPISOW)
            .map(|w| {
                (
                    w.sciezka.clone(),
                    crate::zapis::opis_zapisu(&w.sciezka, liczba_map),
                )
            })
            .collect();
        self.najnowszy = crate::zapis::najnowszy(&katalog);
        self.katalog = katalog;
        self.wybrany = None;
    }

    /// Okno (osobne okno systemowe, niemodalne). Zwraca plik do wczytania (gdy gra działa).
    pub fn pokaz(
        &mut self,
        ctx: &egui::Context,
        p: &Paleta,
        t: &'static Teksty,
        gra: Option<&Gra>,
        liczba_map: usize,
    ) -> Option<PathBuf> {
        if !self.otwarty {
            return None;
        }
        let mut wynik = None;
        let budowa = ViewportBuilder::default()
            .with_title(t.wybor_zapisu.okno)
            .with_inner_size(OKNO_WCZYTYWANIA)
            .with_min_inner_size([OKNO_WCZYTYWANIA[0], OKNO_WCZYTYWANIA[1] / 2.0]);
        ctx.show_viewport_immediate(ViewportId::from_hash_of("wczytaj"), budowa, |ui, klasa| {
            if klasa == egui::ViewportClass::EmbeddedWindow {
                ui.set_min_size(vec2(OKNO_WCZYTYWANIA[0], OKNO_WCZYTYWANIA[1]));
            }
            ui.painter().rect_filled(ui.max_rect(), 0.0, p.tlo);
            if ui.input(|i| i.viewport().close_requested() || i.key_pressed(egui::Key::Escape)) {
                self.otwarty = false;
            }
            let r = ui.max_rect();
            let (brzeg_x, brzeg_y) = BRZEG_WALKTHROUGH;
            let kolumna = Rect::from_min_max(
                pos2(r.min.x + brzeg_x, r.min.y + brzeg_y),
                pos2(r.max.x - brzeg_x, r.max.y),
            );
            ui.scope_builder(UiBuilder::new().max_rect(kolumna), |ui| {
                wynik = self.tresc(ui, p, &t.wybor_zapisu, gra, liczba_map);
            });
        });
        wynik
    }

    /// Tytuł, przyciski katalogów, ścieżka, lista i „Wczytaj do gry”.
    fn tresc(
        &mut self,
        ui: &mut Ui,
        p: &Paleta,
        t: &TekstyWyboruZapisu,
        gra: Option<&Gra>,
        liczba_map: usize,
    ) -> Option<PathBuf> {
        crate::okno_walkthrough::tytul(ui, p, t.tytul, &format!(" {}", t.tytul_akcent));
        odstep(ui, 4.0);
        akapit(ui, t.opis, Czcionka::Opis, p.tekst_drugi);
        odstep(ui, 8.0);
        let mut przejdz: Option<PathBuf> = None;
        przeplyw(ui, |ui| {
            if etykietka(ui, p, t.katalog_danych, Czcionka::Tekst, false).clicked() {
                przejdz = crate::zapis::katalog_danych();
            }
            if etykietka(ui, p, t.w_gore, Czcionka::Tekst, false).clicked() {
                przejdz = self.katalog.parent().map(Path::to_path_buf);
            }
            if etykietka(ui, p, t.odswiez, Czcionka::Tekst, false).clicked() {
                przejdz = Some(self.katalog.clone());
            }
        });
        odstep(ui, 6.0);
        let sciezka = czysty(&self.katalog.display().to_string());
        akapit(ui, &sciezka, Czcionka::KodMaly, p.tekst_drugi);
        let mut wczytaj = None;
        karta(ui, p, KARTA_WCZYTYWANIA.0, Some(KARTA_WCZYTYWANIA.1), |ui| {
            egui::ScrollArea::vertical()
                .id_salt("wczytaj_lista")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let (katalog, podwojny) = self.lista(ui, p, t);
                    if katalog.is_some() {
                        przejdz = katalog;
                    }
                    if podwojny.is_some() {
                        wczytaj = Some(podwojny);
                    }
                });
        });
        odstep(ui, 4.0);
        let mut wynik = None;
        przeplyw(ui, |ui| {
            if etykietka(ui, p, t.wczytaj, Czcionka::Tekst, true).clicked() {
                wczytaj = Some(self.wybrany.clone());
            }
        });
        if let Some(plik) = wczytaj {
            match (plik, gra) {
                (None, _) => self.komunikat = Some((true, t.wybierz.to_owned())),
                (Some(_), None) => self.komunikat = Some((true, t.najpierw_gra.to_owned())),
                (Some(plik), Some(_)) => {
                    let nazwa = plik.file_name().map(|n| n.to_string_lossy().into_owned());
                    self.komunikat = Some((
                        false,
                        format!("{}{}", t.wczytuje, czysty(&nazwa.unwrap_or_default())),
                    ));
                    wynik = Some(plik);
                }
            }
        }
        if let Some((blad, tekst)) = &self.komunikat {
            odstep(ui, 4.0);
            akapit(
                ui,
                tekst,
                Czcionka::Opis,
                if *blad { p.akcent_mocny } else { p.tekst_drugi },
            );
        }
        if let Some(katalog) = przejdz {
            self.przejdz(katalog, liczba_map);
        }
        wynik
    }

    /// Wiersze katalogu. Zwraca katalog do otwarcia i plik do wczytania (podwójne kliknięcie).
    fn lista(
        &mut self,
        ui: &mut Ui,
        p: &Paleta,
        t: &TekstyWyboruZapisu,
    ) -> (Option<PathBuf>, Option<PathBuf>) {
        let wpisy = match &self.wpisy {
            Ok(w) if w.is_empty() => {
                akapit(ui, t.pusto, Czcionka::Opis, p.tekst_drugi);
                return (None, None);
            }
            Ok(w) => w.clone(),
            Err(blad) => {
                akapit(
                    ui,
                    &format!("{}{}", t.blad_katalogu, czysty(blad)),
                    Czcionka::Opis,
                    p.akcent_mocny,
                );
                return (None, None);
            }
        };
        let (wys, promien, ikona, wciecie) = WIERSZ_PLIKU;
        let teraz = SystemTime::now();
        let mut katalog = None;
        let mut wczytaj = None;
        for wpis in &wpisy {
            let (rect, odp) = ui.allocate_exact_size(vec2(ui.available_width(), wys), Sense::click());
            let wybrany = self.wybrany.as_ref() == Some(&wpis.sciezka);
            let malarz = ui.painter();
            if wybrany {
                rysunek::prostokat(malarz, rect, promien, p.akcent_miekki);
            } else if odp.hovered() {
                rysunek::prostokat(malarz, rect, promien, p.akcent_tlo);
            }
            let srodek_ikony = pos2(rect.min.x + wciecie / 2.0, rect.center().y);
            let (ikona_wpisu, tlo) = if wpis.katalog {
                (Ikona::Folder, p.karta)
            } else {
                (Ikona::Zapis, p.karta)
            };
            rysunek::ikona(malarz, ikona_wpisu, srodek_ikony, ikona, p.akcent_mocny, tlo);
            let x = rect.min.x + wciecie;
            let szer = rect.max.x - x - 8.0;
            let opis = (!wpis.katalog).then(|| self.opis_wiersza(t, wpis, teraz));
            let y_nazwy = if opis.is_some() {
                rect.min.y + 13.0
            } else {
                rect.center().y
            };
            malarz.text(
                pos2(x, y_nazwy),
                Align2::LEFT_CENTER,
                skroc(ui, &wpis.nazwa, Czcionka::TekstPogrubiony, szer),
                Czcionka::TekstPogrubiony.id(),
                p.tekst,
            );
            if self.najnowszy.as_ref() == Some(&wpis.sciezka) {
                odznaka(
                    ui,
                    p,
                    pos2(
                        x + crate::kontrolki::szerokosc(ui, &wpis.nazwa, Czcionka::TekstPogrubiony) + 8.0,
                        y_nazwy,
                    ),
                    t.najnowszy,
                );
            }
            if let Some(opis) = opis {
                ui.painter().text(
                    pos2(x, rect.min.y + 31.0),
                    Align2::LEFT_CENTER,
                    skroc(ui, &opis, Czcionka::Maly, szer),
                    Czcionka::Maly.id(),
                    p.tekst_drugi,
                );
            }
            let odp = odp.on_hover_cursor(CursorIcon::PointingHand);
            if odp.clicked() {
                if wpis.katalog {
                    katalog = Some(wpis.sciezka.clone());
                } else {
                    self.wybrany = Some(wpis.sciezka.clone());
                    self.komunikat = None;
                }
            }
            if odp.double_clicked() && !wpis.katalog {
                wczytaj = Some(wpis.sciezka.clone());
            }
        }
        (katalog, wczytaj)
    }

    /// Druga linia wiersza pliku: odznaki, czas gry, stan zapisu, kiedy zapisano.
    fn opis_wiersza(&self, t: &TekstyWyboruZapisu, wpis: &Wpis, teraz: SystemTime) -> String {
        let kiedy = kiedy(t, wpis.zmieniony, teraz);
        match self.opisy.get(&wpis.sciezka).copied().flatten() {
            Some(o) if o.poprawny => format!(
                "{} {}  ·  {} {}:{:02}  ·  {}  ·  {kiedy}",
                t.odznaki, o.odznaki, t.czas, o.czas.0, o.czas.1, t.ok
            ),
            _ => format!("{}  ·  {kiedy}", t.uszkodzony),
        }
    }
}

/// Odznaka (MP `Components.swift:84–111`): kapsuła `akcent` z kryciem 0,13 i tekst `akcent`.
fn odznaka(ui: &Ui, p: &Paleta, lewy_srodek: egui::Pos2, tekst: &str) {
    let szer = crate::kontrolki::szerokosc(ui, tekst, Czcionka::Maly) + 14.0;
    let r = Rect::from_min_size(pos2(lewy_srodek.x, lewy_srodek.y - 9.0), vec2(szer, 18.0));
    rysunek::prostokat(ui.painter(), r, 9.0, zmieszaj(p.karta, p.akcent, 0.13));
    ui.painter().text(
        r.center(),
        Align2::CENTER_CENTER,
        tekst,
        Czcionka::Maly.id(),
        p.akcent,
    );
}

/// Czas od zmiany pliku słowami: „przed chwilą”, „N min temu”, „N godz. temu”, „N dni temu”.
fn kiedy(t: &TekstyWyboruZapisu, zmieniony: Option<SystemTime>, teraz: SystemTime) -> String {
    let Some(sekundy) = zmieniony
        .and_then(|z| teraz.duration_since(z).ok())
        .map(|d| d.as_secs())
    else {
        return t.przed_chwila.to_owned();
    };
    match sekundy {
        0..60 => t.przed_chwila.to_owned(),
        60..3600 => format!("{} {}", sekundy / 60, t.temu[0]),
        3600..86_400 => format!("{} {}", sekundy / 3600, t.temu[1]),
        _ => format!("{} {}", sekundy / 86_400, t.temu[2]),
    }
}

/// Tekst bez znaków sterujących (nazwy plików i ścieżki pochodzą spoza programu).
fn czysty(tekst: &str) -> String {
    tekst
        .chars()
        .map(|c| if c.is_control() { '?' } else { c })
        .collect()
}

/// Okno z przykładową listą (tylko tryb zrzutów: `RUSTRED_OKNO=wczytaj`, bez plików użytkownika).
#[cfg(feature = "zrzuty")]
impl WyborZapisu {
    /// Trzy zapisy i katalog, bez dostępu do dysku.
    pub fn przyklad(&mut self) {
        let katalog = PathBuf::from("/Users/gracz/Library/Application Support/RustRed");
        let godzina = std::time::Duration::from_secs(3600);
        let teraz = SystemTime::now();
        let plik = |numer: u32, temu: u32| Wpis {
            nazwa: crate::zapis::nazwa_zapisu(numer),
            sciezka: katalog.join(crate::zapis::nazwa_zapisu(numer)),
            katalog: false,
            numer: Some(numer),
            zmieniony: teraz.checked_sub(godzina * temu),
        };
        let wpisy = vec![
            Wpis {
                nazwa: "kopie".to_owned(),
                sciezka: katalog.join("kopie"),
                katalog: true,
                numer: None,
                zmieniony: None,
            },
            plik(3, 0),
            plik(2, 5),
            plik(1, 50),
        ];
        self.opisy = [(3, 2, (4, 12)), (2, 1, (2, 40))]
            .into_iter()
            .map(|(n, odznaki, czas)| {
                (
                    katalog.join(crate::zapis::nazwa_zapisu(n)),
                    Some(OpisZapisu {
                        poprawny: true,
                        odznaki,
                        czas,
                    }),
                )
            })
            .collect();
        self.najnowszy = Some(katalog.join(crate::zapis::nazwa_zapisu(3)));
        self.wybrany = self.najnowszy.clone();
        self.wpisy = Ok(wpisy);
        self.katalog = katalog;
        self.otwarty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn czas_slowami() {
        let t = &crate::teksty::Jezyk::Pl.teksty().wybor_zapisu;
        let teraz = SystemTime::now();
        let temu = |s: u64| teraz.checked_sub(std::time::Duration::from_secs(s));
        assert_eq!(kiedy(t, temu(5), teraz), "przed chwilą");
        assert_eq!(kiedy(t, temu(120), teraz), "2 min temu");
        assert_eq!(kiedy(t, temu(7200), teraz), "2 godz. temu");
        assert_eq!(kiedy(t, temu(3 * 86_400), teraz), "3 dni temu");
        assert_eq!(kiedy(t, None, teraz), "przed chwilą");
    }

    #[test]
    fn katalog_w_tempfile_z_opisami_i_najnowszym() {
        let dir = tempfile::tempdir().unwrap();
        let k = dir.path();
        std::fs::write(k.join("RustRed-0001.sav"), [0; 10]).unwrap();
        std::fs::write(k.join("RustRed-0002.sav"), [0; 10]).unwrap();
        std::fs::create_dir(k.join("pod")).unwrap();
        let mut w = WyborZapisu::default();
        w.przejdz(k.to_path_buf(), 248);
        assert_eq!(w.wpisy.as_ref().unwrap().len(), 3);
        assert_eq!(w.najnowszy, Some(k.join("RustRed-0002.sav")));
        assert_eq!(w.opisy.len(), 2);
        assert!(w.opisy.values().all(Option::is_none)); // za krótkie pliki — „uszkodzony”
        w.przejdz(k.join("brak"), 248);
        assert!(w.wpisy.is_err());
        assert_eq!(czysty("a\u{1b}b"), "a?b");
    }
}
