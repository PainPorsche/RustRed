//! Okno edytora save'ów #19 (ETAP R31) w wyglądzie launchera: źródła „Gra na żywo” i „Plik .sav…” (E1),
//! „Wczytaj do gry” (E2), „Zapisz” (E3), karta trenera (E8), sześć slotów drużyny i edycja wybranego Pokémona
//! (E4–E6, listy z wyszukiwarką E7, E9). Układ jak `OknoEdytora` w PyRed (`save_editor.py`).
//!
//! Okno jest niemodalne i nie blokuje gry: dane pokered wczytuje osobny wątek, gra dostaje prośby przez
//! [`crate::gra::Wspolne`] i wykonuje je, gdy gracz stoi na mapie. Wszystkie dane z pliku i pól przechodzą przez
//! walidację modelu ([`crate::edytor_zapisu`]).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Align2, Rect, Sense, Ui, UiBuilder, ViewportBuilder, ViewportId, pos2, vec2};

use crate::edytor_zapisu::{
    BladEdycji, DLUGOSC_DRUZYNY, Katalog, LICZBA_RUCHOW, MAX_POZIOM, Pokemon, Zapis, imie_dozwolone,
    pieniadze_dozwolone,
};
use crate::gra::{Gra, ProsbaEdytora};
use crate::kontrolki::{
    akapit, etykietka, karta, kolumna_pola, naglowek_sekcji, odstep, pole_tekstowe, pole_wyboru, przeplyw,
    wybor_z_listy, wysokosc_wiersza,
};
use crate::motyw::{
    BRZEG_EDYTORA, Czcionka, KARTY_EDYTORA, OKNO_EDYTORA, PASEK_HP, POLA_EDYTORA, POLE_SCIEZKI, Paleta,
    SLOT_DRUZYNY, WCIECIE_ETYKIETY, zmieszaj,
};
use crate::rysunek;
use crate::teksty::{Teksty, TekstyEdytora};

/// Co ile sekund źródło „Gra na żywo” prosi o nową migawkę (zmiany w grze — HP, doświadczenie — nie mogą zostać
/// nadpisane starym obrazem przy następnej zmianie w edytorze).
const ODSWIEZANIE_NA_ZYWO: f64 = 0.5;

/// Źródło danych edytora (E1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Zrodlo {
    /// Działająca gra (migawka WRAM w układzie SRAM).
    NaZywo,
    /// Plik `.sav` (32 KiB) wskazany ścieżką.
    Plik,
}

/// Otwarta lista z wyszukiwarką (E9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lista {
    /// Gatunek (E7: według numeru Pokédexu).
    Gatunek,
    /// Ruch 1–4.
    Ruch(usize),
}

/// Komunikat pod przyciskami okna.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Komunikat {
    /// Czy to błąd.
    blad: bool,
    /// Treść (bez znaków sterujących).
    tekst: String,
}

/// Wynik wczytywania danych pokered w osobnym wątku.
type Ladowanie = Arc<Mutex<Option<Result<Katalog, String>>>>;

/// Stan edytora save'ów.
#[derive(Debug)]
#[allow(clippy::struct_excessive_bools)] // niezależne stany interfejsu (okno, pola, czekanie)
pub struct Edytor {
    /// Czy okno jest otwarte.
    pub otwarty: bool,
    /// Źródło danych.
    zrodlo: Zrodlo,
    /// Edytowany obraz SRAM.
    zapis: Option<Zapis>,
    /// Dane pokered (gatunki, ruchy, mapy, `charmap`).
    katalog: Option<Arc<Katalog>>,
    /// Trwające wczytywanie danych pokered.
    ladowanie: Option<Ladowanie>,
    /// Błąd wczytania danych pokered.
    blad_danych: Option<String>,
    /// Pole ścieżki pliku `.sav`.
    sciezka: String,
    /// Wybrany slot drużyny (0–5).
    wybrany: usize,
    /// Pola trenera (E8): imię, rywal, pieniądze.
    pola: [String; 3],
    /// Czy pola trenera zmieniono od ostatniego zastosowania (migawka ich wtedy nie nadpisuje).
    pola_zmienione: bool,
    /// Edycja: gatunek (numer wewnętrzny).
    gatunek: u8,
    /// Edycja: poziom (tekst pola).
    poziom: String,
    /// Edycja: ruchy (0 = brak).
    ruchy: [u8; LICZBA_RUCHOW],
    /// Otwarta lista z wyszukiwarką.
    lista: Option<Lista>,
    /// Tekst wyszukiwarki listy.
    szukaj: String,
    /// Komunikat pod przyciskami.
    komunikat: Option<Komunikat>,
    /// Czas ostatniej prośby o migawkę.
    ostatni_odczyt: f64,
    /// Wysłano zmiany do gry i nie ma jeszcze migawki po nich.
    czeka: bool,
}

impl Default for Edytor {
    fn default() -> Self {
        Self {
            otwarty: false,
            zrodlo: Zrodlo::Plik,
            zapis: None,
            katalog: None,
            ladowanie: None,
            blad_danych: None,
            sciezka: crate::zapis::sciezka_sav().map_or_else(String::new, |s| s.display().to_string()),
            wybrany: 0,
            pola: Default::default(),
            pola_zmienione: false,
            gatunek: 0,
            poziom: "5".to_owned(),
            ruchy: [0; LICZBA_RUCHOW],
            lista: None,
            szukaj: String::new(),
            komunikat: None,
            ostatni_odczyt: f64::NEG_INFINITY,
            czeka: false,
        }
    }
}

impl Edytor {
    /// Otwiera okno: przy działającej grze źródło „Gra na żywo” (jak PyRed), inaczej „Plik .sav…”.
    pub fn otworz(&mut self, gra: Option<&Gra>) {
        self.otwarty = true;
        if self.zapis.is_none() {
            self.zrodlo = if gra.is_some() {
                Zrodlo::NaZywo
            } else {
                Zrodlo::Plik
            };
        }
    }

    /// Okno edytora (osobne okno systemowe, niemodalne); `odswiez` budzi okno po wczytaniu danych pokered.
    pub fn pokaz(
        &mut self,
        ctx: &egui::Context,
        p: &Paleta,
        t: &'static Teksty,
        gra: Option<&Gra>,
        odswiez: impl Fn() + Send + 'static,
    ) {
        if !self.otwarty {
            return;
        }
        self.dane_pokered(odswiez);
        self.odbierz_migawke(ctx, gra);
        let budowa = ViewportBuilder::default()
            .with_title(t.edytor.podglad)
            .with_inner_size(OKNO_EDYTORA)
            .with_min_inner_size([OKNO_EDYTORA[0], OKNO_EDYTORA[1] / 2.0]);
        ctx.show_viewport_immediate(ViewportId::from_hash_of("edytor"), budowa, |ui, klasa| {
            if klasa == egui::ViewportClass::EmbeddedWindow {
                ui.set_min_size(vec2(OKNO_EDYTORA[0], OKNO_EDYTORA[1]));
            }
            ui.painter().rect_filled(ui.max_rect(), 0.0, p.tlo);
            if ui.input(|i| i.viewport().close_requested()) {
                self.otwarty = false;
            }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                if self.lista.is_some() {
                    self.lista = None;
                } else if !ui.ctx().egui_wants_keyboard_input() {
                    self.otwarty = false;
                }
            }
            let r = ui.max_rect();
            let (brzeg_x, brzeg_y) = BRZEG_EDYTORA;
            let kolumna = Rect::from_min_max(
                pos2(r.min.x + brzeg_x, r.min.y + brzeg_y),
                pos2(r.max.x - brzeg_x, r.max.y),
            );
            ui.scope_builder(UiBuilder::new().max_rect(kolumna), |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("edytor")
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.tresc(ui, p, &t.edytor, gra));
            });
        });
    }

    /// Wczytuje dane pokered w osobnym wątku (raz) i odbiera wynik.
    fn dane_pokered(&mut self, odswiez: impl Fn() + Send + 'static) {
        if self.katalog.is_some() || self.blad_danych.is_some() {
            return;
        }
        let Some(ladowanie) = &self.ladowanie else {
            let wynik: Ladowanie = Arc::default();
            let slot = Arc::clone(&wynik);
            let watek = std::thread::Builder::new()
                .name("rustred-edytor".into())
                .spawn(move || {
                    let katalog = rustred_asm::fs::PokeredDir::open(&crate::gra::katalog_pokered())
                        .and_then(|dir| rustred_asm::loader::load_game_data(&dir))
                        .map(|dane| Katalog::z_danych(&dane))
                        .map_err(|e| e.to_string());
                    if let Ok(mut s) = slot.lock() {
                        *s = Some(katalog);
                    }
                    odswiez();
                });
            if watek.is_err() {
                self.blad_danych = Some("nie udało się uruchomić wątku".to_owned());
            } else {
                self.ladowanie = Some(wynik);
            }
            return;
        };
        let gotowe = ladowanie.lock().ok().and_then(|mut s| s.take());
        match gotowe {
            Some(Ok(katalog)) => {
                self.ladowanie = None;
                self.katalog = Some(Arc::new(katalog));
                self.odswiez_pola(true);
            }
            Some(Err(blad)) => {
                self.ladowanie = None;
                self.blad_danych = Some(czysty(&blad));
            }
            None => {}
        }
    }

    /// Źródło „Gra na żywo”: odbiera migawkę z gry i co pół sekundy prosi o nową.
    fn odbierz_migawke(&mut self, ctx: &egui::Context, gra: Option<&Gra>) {
        let Some(gra) = gra.filter(|_| self.zrodlo == Zrodlo::NaZywo) else {
            return;
        };
        let migawka = gra.wspolne.migawka.lock().ok().and_then(|mut m| m.take());
        if let Some(bajty) = migawka
            && let Ok(zapis) = Zapis::z_bajtow(bajty)
        {
            let pierwsza = self.zapis.is_none();
            self.zapis = Some(zapis);
            self.czeka = false;
            self.odswiez_pola(pierwsza);
        }
        let teraz = ctx.input(|i| i.time);
        if teraz - self.ostatni_odczyt >= ODSWIEZANIE_NA_ZYWO {
            self.ostatni_odczyt = teraz;
            wyslij(gra, ProsbaEdytora::Odczyt);
        }
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(ODSWIEZANIE_NA_ZYWO));
    }

    /// Pola trenera z zapisu (gdy użytkownik ich nie zmienia) i — przy `edycja` — pola edycji z wybranego slotu.
    fn odswiez_pola(&mut self, edycja: bool) {
        let (Some(z), Some(k)) = (&self.zapis, &self.katalog) else {
            return;
        };
        if !self.pola_zmienione {
            self.pola = [z.imie(k), z.rywal(k), z.pieniadze().to_string()];
        }
        let liczba = z.liczba();
        if self.wybrany > liczba {
            self.wybrany = liczba.min(DLUGOSC_DRUZYNY - 1);
        }
        if edycja {
            self.pola_edycji();
        }
    }

    /// Pola edycji z wybranego slotu (pusty slot: poprzedni gatunek albo pierwszy z Pokédexu, poziom 5, bez ruchów).
    fn pola_edycji(&mut self) {
        let (Some(z), Some(k)) = (&self.zapis, &self.katalog) else {
            return;
        };
        if let Some(mon) = z.druzyna(k).get(self.wybrany) {
            self.gatunek = mon.gatunek;
            self.poziom = mon.poziom.to_string();
            self.ruchy = mon.ruchy;
        } else {
            if k.gatunek(self.gatunek).is_none() {
                self.gatunek = k.gatunki.first().map_or(0, |g| g.indeks);
            }
            "5".clone_into(&mut self.poziom);
            self.ruchy = [0; LICZBA_RUCHOW];
        }
        self.lista = None;
    }

    /// Ustawia komunikat (znaki sterujące usunięte).
    fn komunikat(&mut self, blad: bool, tekst: &str) {
        self.komunikat = Some(Komunikat {
            blad,
            tekst: czysty(tekst),
        });
    }

    /// Opis błędu modelu w języku interfejsu.
    fn opis_bledu(t: &TekstyEdytora, blad: &BladEdycji) -> &'static str {
        match blad {
            BladEdycji::Imie => t.blad_imie,
            BladEdycji::Pieniadze => t.blad_pieniadze,
            BladEdycji::Gatunek => t.blad_gatunek,
            BladEdycji::Poziom => t.blad_poziom,
            BladEdycji::Ruch => t.blad_ruch,
            BladEdycji::Slot => t.blad_slot,
        }
    }

    /// Po zmianie: przy źródle „Gra na żywo” obraz od razu do gry, przy pliku — tylko w edytorze do „Zapisz”.
    fn po_zmianie(&mut self, t: &TekstyEdytora, gra: Option<&Gra>) {
        if self.zrodlo == Zrodlo::NaZywo
            && let (Some(gra), Some(z)) = (gra, &self.zapis)
        {
            wyslij(gra, ProsbaEdytora::Zastosuj(z.bajty().to_vec()));
            self.czeka = true;
            self.komunikat(false, t.wyslano);
        } else {
            self.komunikat = None;
        }
    }

    // -----------------------------------------------------------------------------------------------------------
    // Treść okna
    // -----------------------------------------------------------------------------------------------------------

    /// Cała treść okna (kolejność jak `zbuduj` w PyRed).
    fn tresc(&mut self, ui: &mut Ui, p: &Paleta, t: &TekstyEdytora, gra: Option<&Gra>) {
        let wys = wysokosc_wiersza(ui, Czcionka::Tytul);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), wys), Sense::hover());
        let x = rect.min.x + WCIECIE_ETYKIETY;
        let szer = crate::kontrolki::szerokosc(ui, t.tytul, Czcionka::Tytul);
        let malarz = ui.painter();
        malarz.text(
            pos2(x, rect.center().y),
            Align2::LEFT_CENTER,
            t.tytul,
            Czcionka::Tytul.id(),
            p.tekst,
        );
        malarz.text(
            pos2(x + szer + 6.0, rect.center().y),
            Align2::LEFT_CENTER,
            t.tytul_akcent,
            Czcionka::Tytul.id(),
            p.akcent,
        );
        odstep(ui, 8.0);
        self.zrodla(ui, p, t, gra);
        if self.zrodlo == Zrodlo::Plik {
            self.wiersz_sciezki(ui, p, t);
        }
        if let Some(k) = &self.komunikat {
            let kolor = if k.blad { p.akcent_mocny } else { p.tekst_drugi };
            akapit(ui, &k.tekst, Czcionka::Opis, kolor);
        }
        let Some(katalog) = self.katalog.clone() else {
            let opis = self
                .blad_danych
                .as_ref()
                .map_or_else(|| t.ladowanie.to_owned(), |b| format!("{}{b}", t.blad_danych));
            odstep(ui, 8.0);
            akapit(ui, &opis, Czcionka::Opis, p.tekst_drugi);
            return;
        };
        if self.zapis.is_none() {
            let opis = match (self.zrodlo, gra) {
                (Zrodlo::NaZywo, Some(_)) => t.czekam,
                (Zrodlo::NaZywo, None) => t.najpierw_gra,
                (Zrodlo::Plik, _) => t.wybierz_plik,
            };
            odstep(ui, 8.0);
            akapit(ui, opis, Czcionka::Opis, p.tekst_drugi);
            return;
        }
        self.karta_trenera(ui, p, t, &katalog, gra);
        odstep(ui, 14.0 - KARTY_EDYTORA.1);
        naglowek_sekcji(ui, p, t.druzyna, None);
        self.karta_druzyny(ui, p, t, &katalog);
        odstep(ui, 14.0 - KARTY_EDYTORA.1);
        naglowek_sekcji(ui, p, t.edycja, None);
        karta(ui, p, KARTY_EDYTORA.0, None, |ui| {
            self.edycja(ui, p, t, &katalog, gra);
        });
    }

    /// Źródła (E1) i przyciski „Zapisz” (E3), „Wczytaj do gry” (E2).
    fn zrodla(&mut self, ui: &mut Ui, p: &Paleta, t: &TekstyEdytora, gra: Option<&Gra>) {
        let mut na_zywo = false;
        let mut plik = false;
        let mut zapisz = false;
        let mut wczytaj = false;
        przeplyw(ui, |ui| {
            na_zywo = etykietka(ui, p, t.na_zywo, Czcionka::Tekst, self.zrodlo == Zrodlo::NaZywo).clicked();
            plik = etykietka(ui, p, t.plik, Czcionka::Tekst, self.zrodlo == Zrodlo::Plik).clicked();
            ui.add_space(18.0);
            zapisz = etykietka(ui, p, t.zapisz, Czcionka::Tekst, false).clicked();
            wczytaj = etykietka(ui, p, t.wczytaj_do_gry, Czcionka::Tekst, false).clicked();
        });
        if na_zywo {
            match gra {
                Some(gra) if self.zrodlo != Zrodlo::NaZywo => {
                    self.zrodlo = Zrodlo::NaZywo;
                    self.zapis = None;
                    self.wybrany = 0;
                    self.pola_zmienione = false;
                    self.komunikat = None;
                    self.ostatni_odczyt = f64::NEG_INFINITY;
                    wyslij(gra, ProsbaEdytora::Odczyt);
                }
                Some(_) => {}
                None => self.komunikat(true, t.najpierw_gra),
            }
        }
        if plik && self.zrodlo != Zrodlo::Plik {
            self.zrodlo = Zrodlo::Plik;
            self.zapis = None;
            self.wybrany = 0;
            self.pola_zmienione = false;
            self.komunikat = None;
        }
        if zapisz {
            self.zapisz(t, gra);
        }
        if wczytaj {
            self.wczytaj_do_gry(t, gra);
        }
    }

    /// Pole ścieżki pliku `.sav` i „Otwórz” (E1).
    fn wiersz_sciezki(&mut self, ui: &mut Ui, p: &Paleta, t: &TekstyEdytora) {
        let mut otworz = false;
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                vec2(POLE_SCIEZKI, crate::motyw::POLE_TEKSTOWE.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    let odp = pole_tekstowe(ui, p, &mut self.sciezka, t.sciezka);
                    if odp.changed() {
                        self.sciezka.retain(|c| !c.is_control());
                    }
                    otworz = odp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                },
            );
            ui.vertical(|ui| {
                // Etykietka na środku pola (pole: 1 px marginesu + wysokość pola w płótnie).
                let (_, wys_pola, ..) = crate::motyw::POLE_TEKSTOWE;
                ui.add_space(1.0 + (wys_pola - crate::motyw::ETYKIETKA.1) / 2.0);
                otworz |= etykietka(ui, p, t.otworz, Czcionka::Tekst, true).clicked();
            });
        });
        if otworz {
            self.otworz_plik(t);
        }
    }

    /// E1: otwiera plik `.sav` — tylko zwykły plik, dokładnie 32 KiB; sumę kontrolną pokazuje karta trenera.
    fn otworz_plik(&mut self, t: &TekstyEdytora) {
        let sciezka = PathBuf::from(self.sciezka.trim());
        match crate::zapis::wczytaj(&sciezka).and_then(Zapis::z_bajtow) {
            Ok(zapis) => {
                self.zapis = Some(zapis);
                self.wybrany = 0;
                self.pola_zmienione = false;
                self.odswiez_pola(true);
                let opis = format!("{}{}", t.otwarto, sciezka.display());
                self.komunikat(false, &opis);
            }
            Err(blad) => self.komunikat(true, &format!("{}{blad}", t.blad)),
        }
    }

    /// E3: plik — zapis atomowy pod ścieżką z pola (0600, suma policzona); gra na żywo — zmiany i zapis gry (#2).
    fn zapisz(&mut self, t: &TekstyEdytora, gra: Option<&Gra>) {
        if !self.zastosuj_trenera(t, gra) {
            return;
        }
        let Some(z) = &self.zapis else {
            return;
        };
        match self.zrodlo {
            Zrodlo::NaZywo => match gra {
                Some(gra) => {
                    wyslij(gra, ProsbaEdytora::Zapisz(z.bajty().to_vec()));
                    self.czeka = true;
                    self.komunikat(false, t.wyslano);
                }
                None => self.komunikat(true, t.najpierw_gra),
            },
            Zrodlo::Plik => {
                let wynik = sciezka_do_zapisu(&self.sciezka)
                    .and_then(|s| crate::pliki::zapisz_atomowo(&s, z.bajty()).map(|()| s));
                match wynik {
                    Ok(s) => {
                        let opis = format!("{}{}", t.zapisano, s.display());
                        self.komunikat(false, &opis);
                        if let Some(gra) = gra {
                            gra.wspolne.loguj(&format!("[EDYTOR] {opis}"));
                        }
                    }
                    Err(blad) => self.komunikat(true, &format!("{}{blad}", t.blad)),
                }
            }
        }
    }

    /// E2: zapis z pliku do działającej gry po walidacji (suma, gatunki, ruchy, poziomy, pozycja) — jak #3.
    fn wczytaj_do_gry(&mut self, t: &TekstyEdytora, gra: Option<&Gra>) {
        if self.zrodlo != Zrodlo::Plik {
            self.komunikat(true, t.tylko_plik);
            return;
        }
        let Some(gra) = gra else {
            self.komunikat(true, t.najpierw_gra);
            return;
        };
        if !self.zastosuj_trenera(t, Some(gra)) {
            return;
        }
        let (Some(z), Some(k)) = (&self.zapis, &self.katalog) else {
            return;
        };
        match z.sprawdz_do_gry(k) {
            Ok(()) => {
                wyslij(gra, ProsbaEdytora::WczytajDoGry(z.bajty().to_vec()));
                self.komunikat(false, t.wyslano);
            }
            Err(blad) => self.komunikat(true, &format!("{}{blad}", t.blad)),
        }
    }

    /// Zapisuje pola trenera (Enter albo wyjście z pola, przed „Zapisz” i „Wczytaj do gry”); `false` przy błędzie.
    fn zastosuj_trenera(&mut self, t: &TekstyEdytora, gra: Option<&Gra>) -> bool {
        if !self.pola_zmienione {
            return true;
        }
        let (Some(z), Some(k)) = (&mut self.zapis, &self.katalog) else {
            return true;
        };
        let [imie, rywal, pieniadze] = &self.pola;
        let kwota = pieniadze.parse::<u32>().map_err(|_| BladEdycji::Pieniadze);
        let mut nowy = z.clone();
        let wynik = nowy
            .ustaw_imie(k, imie)
            .and_then(|()| nowy.ustaw_rywala(k, rywal))
            .and_then(|()| kwota.and_then(|kwota| nowy.ustaw_pieniadze(kwota)));
        match wynik {
            Ok(()) => {
                *z = nowy;
                self.pola_zmienione = false;
                self.po_zmianie(t, gra);
                true
            }
            Err(blad) => {
                let opis = format!("{}{}", t.blad, Self::opis_bledu(t, &blad));
                self.komunikat(true, &opis);
                false
            }
        }
    }

    /// Karta trenera: Gracz, Rywal, Pieniądze (E8), pozycja i informacje o pliku.
    fn karta_trenera(&mut self, ui: &mut Ui, p: &Paleta, t: &TekstyEdytora, k: &Katalog, gra: Option<&Gra>) {
        let (imie_szer, pieniadze_szer, .., odstep_kolumn) = POLA_EDYTORA;
        let Some(z) = self.zapis.clone() else { return };
        let mut zastosuj = false;
        karta(ui, p, KARTY_EDYTORA.0, None, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = odstep_kolumn;
                let opisy = [t.gracz, t.rywal, t.pieniadze];
                for (i, (opis, pole)) in opisy.iter().zip(self.pola.iter_mut()).enumerate() {
                    let szer = if i == 2 { pieniadze_szer } else { imie_szer };
                    kolumna_pola(ui, p, szer, opis, |ui| {
                        let poprzedni = pole.clone();
                        let odp = pole_tekstowe(ui, p, pole, "");
                        if odp.changed() {
                            // E8: pole od razu odrzuca znaki spoza alfabetu gry, 8. znak i nie-cyfry.
                            let dobre = if i == 2 {
                                pieniadze_dozwolone(pole)
                            } else {
                                imie_dozwolone(k, pole)
                            };
                            if dobre {
                                self.pola_zmienione = true;
                            } else {
                                *pole = poprzedni;
                            }
                        }
                        zastosuj |= odp.lost_focus() && self.pola_zmienione;
                    });
                }
                let (mapa, pole_x, pole_y) = z.pozycja();
                let nazwa = k
                    .mapa(mapa)
                    .map_or_else(|| format!("#{mapa}"), |m| m.etykieta.clone());
                let reszta = ui.available_width();
                kolumna_pola(ui, p, reszta, t.pozycja, |ui| {
                    let wys = crate::motyw::POLE_TEKSTOWE.1;
                    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), wys), Sense::hover());
                    ui.painter().text(
                        pos2(rect.min.x + 1.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        format!("{nazwa} ({pole_x}, {pole_y})"),
                        Czcionka::TekstPogrubiony.id(),
                        p.tekst,
                    );
                });
            });
            let suma = if !z.jest_zapis() {
                t.brak_zapisu
            } else if z.suma_ok() {
                t.suma_ok
            } else {
                t.suma_zla
            };
            let info = format!("{}: {}  ·  {suma}", t.odznaki, z.odznaki());
            akapit(ui, &info, Czcionka::KodMaly, p.tekst_drugi);
        });
        if zastosuj {
            self.zastosuj_trenera(t, gra);
        }
    }

    /// Karta drużyny: 6 slotów w dwóch rzędach po trzy (jak `PKHeX` w PyRed); klik wybiera slot do edycji.
    fn karta_druzyny(&mut self, ui: &mut Ui, p: &Paleta, t: &TekstyEdytora, k: &Katalog) {
        let druzyna = self.zapis.as_ref().map_or_else(Vec::new, |z| z.druzyna(k));
        let (wys, przerwa, promien, obrys) = SLOT_DRUZYNY;
        let mut klikniety = None;
        karta(ui, p, KARTY_EDYTORA.1, None, |ui| {
            let szer = ui.available_width();
            let kol = (szer - 2.0 * przerwa) / 3.0;
            let (obszar, _) = ui.allocate_exact_size(vec2(szer, 2.0 * wys + przerwa), Sense::hover());
            for slot in 0..DLUGOSC_DRUZYNY {
                let (rzad, kolumna) = (slot / 3, slot % 3);
                #[allow(clippy::cast_precision_loss)] // indeksy 0–2
                let min = obszar.min + vec2(kolumna as f32 * (kol + przerwa), rzad as f32 * (wys + przerwa));
                let rect = Rect::from_min_size(min, vec2(kol, wys));
                let wybrany = slot == self.wybrany;
                let tlo = if wybrany {
                    p.akcent_tlo
                } else {
                    zmieszaj(p.karta, p.tlo, 0.6)
                };
                if wybrany {
                    rysunek::prostokat_obrys(ui.painter(), rect, promien, tlo, p.akcent, obrys);
                } else {
                    rysunek::prostokat(ui.painter(), rect, promien, tlo);
                }
                slot_druzyny(ui, p, t, k, rect.shrink2(vec2(10.0, 8.0)), druzyna.get(slot));
                let odp = ui
                    .interact(rect, ui.make_persistent_id(("slot", slot)), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if odp.clicked() {
                    klikniety = Some(slot);
                }
            }
        });
        if let Some(slot) = klikniety {
            self.wybrany = slot.min(druzyna.len());
            self.pola_edycji();
        }
    }

    /// Edycja wybranego slotu: gatunek, poziom, ruchy (listy z wyszukiwarką) i przyciski E4–E6.
    fn edycja(&mut self, ui: &mut Ui, p: &Paleta, t: &TekstyEdytora, k: &Katalog, gra: Option<&Gra>) {
        let (.., gatunek_szer, poziom_szer, ruch_szer, odstep_kolumn) = POLA_EDYTORA;
        let nazwa_gatunku = k
            .gatunek(self.gatunek)
            .map_or_else(String::new, |g| format!("{:03} {}", g.dex, g.nazwa));
        let nazwa_ruchu = |r: u8| k.ruch(r).map_or_else(|| "—".to_owned(), |x| x.nazwa.clone());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(odstep_kolumn, 8.0);
            kolumna_pola(ui, p, gatunek_szer, t.gatunek, |ui| {
                let otwarta = self.lista == Some(Lista::Gatunek);
                if pole_wyboru(ui, p, &nazwa_gatunku, otwarta).clicked() {
                    self.przelacz_liste(Lista::Gatunek);
                }
            });
            kolumna_pola(ui, p, poziom_szer, t.poziom, |ui| {
                let poprzedni = self.poziom.clone();
                if pole_tekstowe(ui, p, &mut self.poziom, "").changed() {
                    let dobry = self.poziom.len() <= 3 && self.poziom.chars().all(|c| c.is_ascii_digit());
                    if !dobry {
                        self.poziom = poprzedni;
                    }
                }
            });
            for i in 0..LICZBA_RUCHOW {
                let opis = format!("{}{}", t.ruch, i + 1);
                let ruch = self.ruchy.get(i).copied().unwrap_or(0);
                kolumna_pola(ui, p, ruch_szer, &opis, |ui| {
                    let otwarta = self.lista == Some(Lista::Ruch(i));
                    if pole_wyboru(ui, p, &nazwa_ruchu(ruch), otwarta).clicked() {
                        self.przelacz_liste(Lista::Ruch(i));
                    }
                });
            }
        });
        if let Some(lista) = self.lista {
            self.lista_wyboru(ui, p, t, k, lista);
        }
        odstep(ui, 12.0);
        let zajety = self.wybrany < self.zapis.as_ref().map_or(0, Zapis::liczba);
        let (mut zastosuj, mut ulecz, mut usun) = (false, false, false);
        przeplyw(ui, |ui| {
            let napis = if zajety { t.zastosuj } else { t.dodaj };
            zastosuj = etykietka(ui, p, napis, Czcionka::Tekst, true).clicked();
            ulecz = etykietka(ui, p, t.ulecz, Czcionka::Tekst, false).clicked();
            usun = etykietka(ui, p, t.usun, Czcionka::Tekst, false).clicked();
        });
        let opis = if self.zrodlo == Zrodlo::NaZywo {
            t.opis_na_zywo
        } else {
            t.opis_plik
        };
        akapit(ui, opis, Czcionka::Opis, p.tekst_drugi);
        if zastosuj {
            self.zastosuj_pokemona(t, k, gra);
        }
        if ulecz && let Some(z) = &mut self.zapis {
            z.ulecz(k);
            self.po_zmianie(t, gra);
        }
        if usun && let Some(z) = &mut self.zapis {
            match z.usun(self.wybrany) {
                Ok(()) => {
                    self.wybrany = self.wybrany.saturating_sub(1);
                    self.pola_edycji();
                    self.po_zmianie(t, gra);
                }
                Err(blad) => {
                    let opis = format!("{}{}", t.blad, Self::opis_bledu(t, &blad));
                    self.komunikat(true, &opis);
                }
            }
        }
    }

    /// Otwiera listę albo zamyka ją, gdy już jest otwarta.
    fn przelacz_liste(&mut self, lista: Lista) {
        self.lista = if self.lista == Some(lista) {
            None
        } else {
            Some(lista)
        };
        self.szukaj.clear();
    }

    /// Lista z wyszukiwarką pod wierszem pól (E7: gatunki według Pokédexu; E9).
    fn lista_wyboru(&mut self, ui: &mut Ui, p: &Paleta, t: &TekstyEdytora, k: &Katalog, lista: Lista) {
        odstep(ui, 6.0);
        match lista {
            Lista::Gatunek => {
                let opcje: Vec<String> = k
                    .gatunki
                    .iter()
                    .map(|g| format!("{:03} {}", g.dex, g.nazwa))
                    .collect();
                let wybrana = k.gatunki.iter().position(|g| g.indeks == self.gatunek);
                if let Some(i) = wybor_z_listy(ui, p, &opcje, wybrana, &mut self.szukaj, t.szukaj)
                    && let Some(g) = k.gatunki.get(i)
                {
                    self.gatunek = g.indeks;
                    self.lista = None;
                }
            }
            Lista::Ruch(slot) => {
                let opcje: Vec<String> = std::iter::once("—".to_owned())
                    .chain(k.ruchy.iter().map(|r| r.nazwa.clone()))
                    .collect();
                let biezacy = self.ruchy.get(slot).copied().unwrap_or(0);
                let wybrana = if biezacy == 0 {
                    Some(0)
                } else {
                    k.ruchy.iter().position(|r| r.numer == biezacy).map(|i| i + 1)
                };
                if let Some(i) = wybor_z_listy(ui, p, &opcje, wybrana, &mut self.szukaj, t.szukaj) {
                    let numer = i
                        .checked_sub(1)
                        .and_then(|j| k.ruchy.get(j))
                        .map_or(0, |r| r.numer);
                    if let Some(r) = self.ruchy.get_mut(slot) {
                        *r = numer;
                    }
                    self.lista = None;
                }
            }
        }
    }

    /// E4: „Zastosuj” / „Dodaj do slotu” z pól edycji.
    fn zastosuj_pokemona(&mut self, t: &TekstyEdytora, k: &Katalog, gra: Option<&Gra>) {
        let Some(z) = &mut self.zapis else { return };
        let poziom = self
            .poziom
            .parse::<u8>()
            .ok()
            .filter(|p| (1..=MAX_POZIOM).contains(p));
        let wynik = poziom
            .ok_or(BladEdycji::Poziom)
            .and_then(|poziom| z.ustaw_pokemona(k, self.wybrany, self.gatunek, poziom, self.ruchy));
        match wynik {
            Ok(()) => {
                self.pola_edycji();
                self.po_zmianie(t, gra);
            }
            Err(blad) => {
                let opis = format!("{}{}", t.blad, Self::opis_bledu(t, &blad));
                self.komunikat(true, &opis);
            }
        }
    }
}

/// Treść slotu: przezwisko, poziom i HP, pasek HP, ruchy po dwa w wierszu (bez obrazka gatunku).
fn slot_druzyny(ui: &Ui, p: &Paleta, t: &TekstyEdytora, k: &Katalog, obszar: Rect, mon: Option<&Pokemon>) {
    let malarz = ui.painter();
    let Some(mon) = mon else {
        malarz.text(
            obszar.center(),
            Align2::CENTER_CENTER,
            t.pusty_slot,
            Czcionka::Opis.id(),
            p.tekst_drugi,
        );
        return;
    };
    let mut wiersz_y = obszar.min.y;
    let wiersz = |c: Czcionka| wysokosc_wiersza(ui, c);
    let napis = crate::kontrolki::skroc(ui, &mon.przezwisko, Czcionka::Pozycja, obszar.width());
    malarz.text(
        pos2(obszar.min.x, wiersz_y),
        Align2::LEFT_TOP,
        napis,
        Czcionka::Pozycja.id(),
        p.tekst,
    );
    wiersz_y += wiersz(Czcionka::Pozycja);
    let hp = format!("{} {}  ·  HP {}/{}", t.poz, mon.poziom, mon.hp, mon.hp_max);
    malarz.text(
        pos2(obszar.min.x, wiersz_y),
        Align2::LEFT_TOP,
        hp,
        Czcionka::Opis.id(),
        p.tekst_drugi,
    );
    wiersz_y += wiersz(Czcionka::Opis) + 3.0;
    let pasek = Rect::from_min_size(
        pos2(obszar.min.x, wiersz_y),
        vec2(PASEK_HP[0].min(obszar.width()), PASEK_HP[1]),
    );
    rysunek::prostokat(malarz, pasek, 0.0, p.linia);
    let udzial = f32::from(mon.hp.min(mon.hp_max)) / f32::from(mon.hp_max.max(1));
    rysunek::prostokat(
        malarz,
        Rect::from_min_size(pasek.min, vec2(pasek.width() * udzial, pasek.height())),
        0.0,
        p.akcent,
    );
    wiersz_y += PASEK_HP[1] + 3.0;
    let nazwy: Vec<&str> = mon
        .ruchy
        .iter()
        .filter_map(|&r| k.ruch(r).map(|x| x.nazwa.as_str()))
        .collect();
    for para in nazwy.chunks(2) {
        let linia = crate::kontrolki::skroc(ui, &para.join(" · "), Czcionka::Maly, obszar.width());
        malarz.text(
            pos2(obszar.min.x, wiersz_y),
            Align2::LEFT_TOP,
            linia,
            Czcionka::Maly.id(),
            p.tekst_drugi,
        );
        wiersz_y += wiersz(Czcionka::Maly);
    }
}

/// Przekazuje prośbę edytora do wątku gry (zastępuje niewysłaną).
fn wyslij(gra: &Gra, prosba: ProsbaEdytora) {
    if let Ok(mut e) = gra.wspolne.edytor.lock() {
        *e = Some(prosba);
    }
}

/// Tekst bez znaków sterujących (CWE-150).
fn czysty(tekst: &str) -> String {
    tekst
        .chars()
        .map(|c| if c.is_control() { '?' } else { c })
        .collect()
}

/// Ścieżka zapisu z pola (E3): bez znaków sterujących, rozszerzenie `.sav`, istniejący katalog; istniejący cel musi
/// być zwykłym plikiem (nie katalogiem ani dowiązaniem).
///
/// # Errors
/// Opis problemu ze ścieżką.
fn sciezka_do_zapisu(tekst: &str) -> Result<PathBuf, String> {
    let tekst = tekst.trim();
    if tekst.is_empty() || tekst.chars().any(char::is_control) {
        return Err("pusta albo zła ścieżka".to_owned());
    }
    let sciezka = Path::new(tekst);
    let sav = sciezka
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("sav"));
    if !sav {
        return Err("plik musi mieć rozszerzenie .sav".to_owned());
    }
    let katalog = match sciezka.parent() {
        Some(k) if k.as_os_str().is_empty() => Path::new("."),
        Some(k) => k,
        None => return Err("brak katalogu".to_owned()),
    };
    if !katalog.is_dir() {
        return Err("katalog nie istnieje".to_owned());
    }
    match std::fs::symlink_metadata(sciezka) {
        Ok(m) if !m.file_type().is_file() => Err("cel nie jest zwykłym plikiem".to_owned()),
        _ => Ok(sciezka.to_path_buf()),
    }
}

/// Edytor z przykładowym zapisem (tylko tryb zrzutów: `RUSTRED_OKNO=edytor`, bez plików użytkownika).
#[cfg(feature = "zrzuty")]
impl Edytor {
    /// Otwiera edytor ze źródłem „Plik .sav…” i obrazem z imionami i dwoma Pokémonami (po wczytaniu danych).
    pub fn przyklad(&mut self) {
        self.otwarty = true;
        self.zrodlo = Zrodlo::Plik;
        "RustRed.sav".clone_into(&mut self.sciezka);
    }

    /// Czy przykładowy zapis jest już pokazany (zrzut czeka na dane pokered).
    pub fn gotowy(&self) -> bool {
        self.zapis.is_some()
    }

    /// Wypełnia przykładowy zapis, gdy dane pokered są już wczytane.
    pub fn przyklad_krok(&mut self) {
        let Some(k) = self.katalog.clone() else { return };
        if self.zapis.is_some() {
            return;
        }
        let mut sram = vec![0; rustred_core::engine::menus::save::SRAM_SIZE];
        let party =
            rustred_core::engine::menus::save::sram_index(rustred_core::engine::menus::save::S_PARTY_DATA);
        if let Some(b) = sram.get_mut(party + 1) {
            *b = 0xFF;
        }
        let Ok(mut z) = Zapis::z_bajtow(sram) else { return };
        let _ = z.ustaw_imie(&k, "RED");
        let _ = z.ustaw_rywala(&k, "BLUE");
        let _ = z.ustaw_pieniadze(3000);
        for (slot, (dex, poziom)) in [(4_u8, 12_u8), (25, 9)].into_iter().enumerate() {
            if let Some(g) = k.gatunki.iter().find(|g| g.dex == dex) {
                let _ = z.ustaw_pokemona(&k, slot, g.indeks, poziom, [0; LICZBA_RUCHOW]);
            }
        }
        self.zapis = Some(z);
        self.odswiez_pola(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sciezka_zapisu_tylko_sav_w_istniejacym_katalogu() {
        let dir = tempfile::tempdir().unwrap();
        let dobra = dir.path().join("a.SAV");
        assert_eq!(sciezka_do_zapisu(dobra.to_str().unwrap()).unwrap(), dobra);
        assert!(sciezka_do_zapisu("").is_err());
        assert!(sciezka_do_zapisu(dir.path().join("a.txt").to_str().unwrap()).is_err());
        assert!(sciezka_do_zapisu(dir.path().join("brak/a.sav").to_str().unwrap()).is_err());
        assert!(sciezka_do_zapisu(&format!("{}/a\u{1b}.sav", dir.path().display())).is_err());
        let katalog = dir.path().join("k.sav");
        std::fs::create_dir(&katalog).unwrap();
        assert!(sciezka_do_zapisu(katalog.to_str().unwrap()).is_err());
        #[cfg(unix)]
        {
            let dowiazanie = dir.path().join("d.sav");
            std::os::unix::fs::symlink(&dobra, &dowiazanie).unwrap();
            assert!(sciezka_do_zapisu(dowiazanie.to_str().unwrap()).is_err());
        }
    }

    #[test]
    fn zapis_i_ponowne_otwarcie_w_tempfile() {
        let dir = tempfile::tempdir().unwrap();
        let sciezka = dir.path().join("edytor.sav");
        let dane = vec![0x11; rustred_core::engine::menus::save::SRAM_SIZE];
        let cel = sciezka_do_zapisu(sciezka.to_str().unwrap()).unwrap();
        crate::pliki::zapisz_atomowo(&cel, &dane).unwrap();
        let odczyt = crate::zapis::wczytaj(&sciezka).and_then(Zapis::z_bajtow).unwrap();
        assert_eq!(odczyt.bajty(), dane.as_slice());
    }

    #[test]
    fn komunikaty_bez_znakow_sterujacych() {
        let mut e = Edytor::default();
        e.komunikat(true, "zły\u{1b}[31m plik\n");
        assert_eq!(e.komunikat.unwrap().tekst, "zły?[31m plik?");
    }
}
