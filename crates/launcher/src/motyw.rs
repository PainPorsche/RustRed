//! Motyw launchera: paleta, wymiary i czcionki 1:1 ze Strings Finder v1.0.3 / PyRed (`docs/DESIGN_SPEC.md` §2–§4).
//!
//! To jedyne miejsce z literałami kolorów i wymiarów interfejsu. Obraz gry (odcienie DMG) nie jest częścią motywu.

use std::io::Read;
use std::sync::Arc;

use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId};
use eframe::epaint::text::{FontTweak, VariationCoords};

/// Paleta jednego motywu (`PALETY` w `strings_finder_gui.py:224–263`, identyczna z `widgets.py` PyRed).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paleta {
    /// `akcent`.
    pub akcent: Color32,
    /// `akcent_mocny`.
    pub akcent_mocny: Color32,
    /// `akcent_miekki`.
    pub akcent_miekki: Color32,
    /// `akcent_tlo`.
    pub akcent_tlo: Color32,
    /// `panel_gora`.
    pub panel_gora: Color32,
    /// `panel_dol`.
    pub panel_dol: Color32,
    /// `tlo` — tło obszaru głównego.
    pub tlo: Color32,
    /// `karta`.
    pub karta: Color32,
    /// `tekst`.
    pub tekst: Color32,
    /// `tekst_drugi`.
    pub tekst_drugi: Color32,
    /// `linia`.
    pub linia: Color32,
    /// `krycie_fali_1`.
    pub krycie_fali_1: f64,
    /// `krycie_fali_2`.
    pub krycie_fali_2: f64,
    /// `krycie_obrysu`.
    pub krycie_obrysu: f64,
    /// `krycie_cienia`.
    pub krycie_cienia: f64,
    /// `krycie_dolu_panelu` (góra, dół).
    pub krycie_dolu_panelu: (f64, f64),
    /// `krycie_najechania`.
    pub krycie_najechania: f64,
}

/// Paleta jasna (`"jasny"`).
pub const JASNY: Paleta = Paleta {
    akcent: Color32::from_rgb(0xed, 0x45, 0x8c),
    akcent_mocny: Color32::from_rgb(0xf5, 0x5c, 0x9e),
    akcent_miekki: Color32::from_rgb(0xfa, 0xc7, 0xdb),
    akcent_tlo: Color32::from_rgb(0xfc, 0xe3, 0xed),
    panel_gora: Color32::from_rgb(0xfc, 0xe8, 0xf0),
    panel_dol: Color32::from_rgb(0xfa, 0xcc, 0xde),
    tlo: Color32::from_rgb(0xfa, 0xf7, 0xfa),
    karta: Color32::from_rgb(0xff, 0xff, 0xff),
    tekst: Color32::from_rgb(0x1a, 0x1a, 0x1f),
    tekst_drugi: Color32::from_rgb(0x73, 0x73, 0x80),
    linia: Color32::from_rgb(0xe8, 0xe8, 0xed),
    krycie_fali_1: 0.35,
    krycie_fali_2: 0.25,
    krycie_obrysu: 0.60,
    krycie_cienia: 0.05,
    krycie_dolu_panelu: (0.55, 0.40),
    krycie_najechania: 0.50,
};

/// Paleta ciemna (`"ciemny"`).
pub const CIEMNY: Paleta = Paleta {
    akcent: Color32::from_rgb(0xf7, 0x66, 0xab),
    akcent_mocny: Color32::from_rgb(0xff, 0x73, 0xb8),
    akcent_miekki: Color32::from_rgb(0xb8, 0x47, 0x7a),
    akcent_tlo: Color32::from_rgb(0x57, 0x2e, 0x3d),
    panel_gora: Color32::from_rgb(0x2e, 0x2b, 0x30),
    panel_dol: Color32::from_rgb(0x36, 0x33, 0x38),
    tlo: Color32::from_rgb(0x26, 0x26, 0x29),
    karta: Color32::from_rgb(0x36, 0x33, 0x38),
    tekst: Color32::from_rgb(0xf2, 0xed, 0xf5),
    tekst_drugi: Color32::from_rgb(0x99, 0x94, 0xa3),
    linia: Color32::from_rgb(0x52, 0x4f, 0x57),
    krycie_fali_1: 0.07,
    krycie_fali_2: 0.04,
    krycie_obrysu: 0.09,
    krycie_cienia: 0.30,
    krycie_dolu_panelu: (1.0, 1.0),
    krycie_najechania: 0.08,
};

impl Paleta {
    /// Paleta dla trybu ciemnego albo jasnego.
    #[must_use]
    pub const fn dla(ciemny: bool) -> &'static Self {
        if ciemny { &CIEMNY } else { &JASNY }
    }
}

/// `"#ffffff"` — tekst i ikony na akcencie.
pub const BIALY: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
/// `"#000000"` — kolor cieni kart.
pub const CZARNY: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);

/// `zmieszaj(kolor_1, kolor_2, udzial)` (`strings_finder_gui.py:275–277`): liniowo w RGB, zaokrąglenie jak `round` Pythona.
#[must_use]
pub fn zmieszaj(a: Color32, b: Color32, udzial: f64) -> Color32 {
    // Obliczenia w f64 jak `float` Pythona, żeby zaokrąglenia wychodziły identycznie.
    let u = udzial.clamp(0.0, 1.0);
    let kanal = |x: u8, y: u8| {
        let wynik = (f64::from(x) + (f64::from(y) - f64::from(x)) * u).round_ties_even();
        // Wynik leży między x i y (0–255), więc rzutowanie nie traci danych.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let bajt = wynik.clamp(0.0, 255.0) as u8;
        bajt
    };
    Color32::from_rgb(kanal(a.r(), b.r()), kanal(a.g(), b.g()), kanal(a.b(), b.b()))
}

// ---------------------------------------------------------------------------------------------------------------
// Wymiary (DESIGN_SPEC §3; px tkintera = punkty egui)
// ---------------------------------------------------------------------------------------------------------------

/// `SZEROKOSC_PANELU`.
pub const SZEROKOSC_PANELU: f32 = 300.0;
/// `WYSOKOSC_NAGLOWKA_PANELU`.
pub const WYSOKOSC_NAGLOWKA_PANELU: f32 = 202.0;
/// `MARGINES_CIENIA`.
pub const MARGINES_CIENIA: f32 = 10.0;
/// Okno PyRed: `min(1180, ekran − 60) × min(900, ekran − 90)` (`app.py:463–466`).
pub const OKNO: [f32; 2] = [1180.0, 900.0];
/// Bok ikony aplikacji (okno, Dock) rasteryzowanej z konsoli, w pikselach.
pub const IKONA: u32 = 512;
/// Bok lokalnego logo (obrazka) w panelu bocznym — jak `ikona.subsample(5)` w PyRed (~102 px).
pub const LOGO_OBRAZ: f32 = 102.0;
/// Bok lokalnego logo w oknie „O projekcie”.
pub const LOGO_OBRAZ_O_PROJEKCIE: f32 = 88.0;
/// Zapas od krawędzi ekranu (szerokość, wysokość).
pub const OKNO_ZAPAS: [f32; 2] = [60.0, 90.0];
/// `minsize(760, 520)`.
pub const OKNO_MIN: [f32; 2] = [760.0, 520.0];
/// Okno Ustawień PyRed (`settings_window.py:27`).
pub const OKNO_USTAWIEN: [f32; 2] = [560.0, 460.0];
/// Okno „O projekcie” (okno komunikatu macOS).
pub const OKNO_O_PROJEKCIE: [f32; 2] = [300.0, 420.0];
/// Okno edytora save'ów #19 (`self.geometry("900x780")`, PyRed `save_editor.py`).
pub const OKNO_EDYTORA: [f32; 2] = [900.0, 780.0];
/// Edytor: wcięcie treści okna (`tresc.pack(padx=16, pady=12)` + `padx=10` etykiet) — poziomo, pionowo.
pub const BRZEG_EDYTORA: (f32, f32) = (26.0, 12.0);
/// Edytor: wcięcie kart trenera i edycji (`Karta(odstep=12)`) i karty drużyny (`odstep=10`).
pub const KARTY_EDYTORA: (f32, f32) = (12.0, 10.0);
/// Edytor: slot drużyny — wysokość, odstęp (`padx=4, pady=4` × 2), promień, grubość obrysu wybranego.
pub const SLOT_DRUZYNY: (f32, f32, f32, f32) = (92.0, 8.0, 8.0, 2.0);
/// Edytor: pasek HP w slocie (`Canvas(width=110, height=6)`).
pub const PASEK_HP: [f32; 2] = [110.0, 6.0];
/// Edytor: szerokości pól — imię, pieniądze, gatunek, poziom, ruch; odstęp kolumn (`padx=(16, 0)`).
pub const POLA_EDYTORA: (f32, f32, f32, f32, f32, f32) = (150.0, 120.0, 160.0, 64.0, 118.0, 16.0);
/// Edytor: pole ścieżki pliku `.sav`.
pub const POLE_SCIEZKI: f32 = 460.0;
/// Lista z wyszukiwarką (E9): wysokość wiersza, największa wysokość listy, promień pola wyboru.
pub const LISTA_WYBORU: (f32, f32, f32) = (24.0, 200.0, 11.0);
/// Lewy/prawy brzeg treści obszaru głównego: `padx=36 - m` + `padx=m`.
pub const BRZEG: f32 = 36.0;
/// Wcięcie etykiety tkintera (`padx=3`).
pub const WCIECIE_ETYKIETY: f32 = 3.0;
/// Górne wcięcie obszaru głównego (`pady=26 - m`).
pub const GORA: f32 = 16.0;
/// Dolne wcięcie obszaru głównego (`36 - m`).
pub const DOL: f32 = 26.0;
/// Odstęp przed sekcją (`pady=(22 - m, 0)`).
pub const ODSTEP_SEKCJI: f32 = 12.0;
/// Odstęp podtytułu pod tytułem (`pady=(6, 0)`).
pub const ODSTEP_PODTYTULU: f32 = 6.0;
/// Odstęp podpowiedzi pod nagłówkiem sekcji (`pady=(2, 0)`).
pub const ODSTEP_PODPOWIEDZI: f32 = 2.0;
/// Promień karty.
pub const PROMIEN_KARTY: f32 = 16.0;
/// Wcięcie treści karty (`odstep=16`).
pub const ODSTEP_KARTY: f32 = 16.0;
/// Cień karty: rozmycie i przesunięcie.
pub const CIEN_KARTY: (f32, f32) = (8.0, 3.0);
/// Karta konsoli: wcięcie i wysokość płótna (`odstep=6, wysokosc=200`).
pub const KARTA_KONSOLI: (f32, f32) = (6.0, 200.0);
/// Karta kolejki „Następne kroki gry” (PyRed karta teleportów `odstep=12`), odstęp listy „Wykonane” nad nią
/// (`pady=(8, 0)`) i wysokość jej wiersza (`wysokosc_wiersza=30`).
pub const KARTA_KROKOW: (f32, f32, f32) = (12.0, 8.0, 30.0);
/// Okno Walkthrough (PyRed `walkthrough_window.py`: `geometry("620x760")`).
pub const OKNO_WALKTHROUGH: [f32; 2] = [620.0, 760.0];
/// Brzeg treści okien Walkthrough i wyboru zapisu (`padx=16` + `padx=10` nagłówka, `pady=14`).
pub const BRZEG_WALKTHROUGH: (f32, f32) = (26.0, 14.0);
/// Karta listy kroków: wcięcie i wysokość płótna (`Karta(…, odstep=8, wysokosc=470)`).
pub const KARTA_WALKTHROUGH: (f32, f32) = (8.0, 470.0);
/// Wiersz listy kroków: wcięcie kroku (`"      "`), pole wyboru (MP `CheckBox` `22×22`, `cornerRadius: 6`, obrys
/// `1.5`), odstęp za polem, odstęp nad rozdziałem (`spacing1=10`), odstęp wiersza (`spacing1/3=3`).
pub const WIERSZ_WALKTHROUGH: (f32, f32, f32, f32, f32) = (22.0, 22.0, 8.0, 10.0, 3.0);
/// Promień i obrys pola wyboru (MP `CheckBox`).
pub const POLE_ZAZNACZENIA: (f32, f32) = (6.0, 1.5);
/// Siatka „contributions”: kolumny, kafelek, odstęp, promień, kwadrat legendy, krok legendy, początek legendy
/// (`KOLUMNY_SIATKI = 10`, `KAFELEK, ODSTEP = 15, 4`, legenda `12` co `18` od `40`).
pub const SIATKA: (usize, f32, f32, f32, f32, f32, f32) = (10, 15.0, 4.0, 3.0, 12.0, 18.0, 40.0);
/// Karta siatki postępu: wcięcie (`odstep=12`).
pub const KARTA_SIATKI: f32 = 12.0;
/// Pasek postępu (MP `Sidebar.swift:100–110`): wysokość kapsuły.
pub const PASEK_POSTEPU: f32 = 4.0;
/// Okno wyboru zapisu (#3, ETAP R33, D98).
pub const OKNO_WCZYTYWANIA: [f32; 2] = [640.0, 600.0];
/// Karta listy plików: wcięcie i wysokość płótna.
pub const KARTA_WCZYTYWANIA: (f32, f32) = (8.0, 360.0);
/// Wiersz pliku: wysokość, promień tła, rozmiar ikony, wcięcie tekstu.
pub const WIERSZ_PLIKU: (f32, f32, f32, f32) = (44.0, 10.0, 16.0, 36.0);
/// Wysokość wiersza przepływu etykietek (`class Przeplyw`, `wysokosc_wiersza=34`).
pub const WIERSZ_PRZEPLYWU: f32 = 34.0;
/// Karta lokacji: wcięcie i wysokość płótna (`odstep=10, wysokosc=440`).
pub const KARTA_LOKACJI: (f32, f32) = (10.0, 440.0);
/// Karta Ustawień: wcięcie (`odstep=14`).
pub const ODSTEP_KARTY_USTAWIEN: f32 = 14.0;
/// Osobne okno gry (#10, ETAP R35): odstęp z boków (jak treść Ustawień, `padx=16`), odstęp w pionie nad ekranem, pod
/// nim i pod etykietką powrotu (`pady=12`), najmniejsza szerokość (etykietka powrotu przy powiększeniu 1×).
pub const OKNO_GRY: (f32, f32, f32) = (16.0, 12.0, 240.0);
/// Ramka ekranu gry (`padx=6, pady=6`) i odstęp pod nią (`pady=(0, 12)`).
pub const RAMKA_EKRANU: (f32, f32) = (6.0, 12.0);
/// Nakładka F1 (#13, ETAP R34): kolory RGBA jak `Overworld.DEBUG_*` w PyRed (`overworld.py:680–685`) w kolejności
/// `DebugMark`: zablokowane, warp, tabliczka, NPC, drzewo (Cut), ukryty obiekt. To kolory narzędzia na obrazie
/// gry, nie motyw UI — te same w jasnym i ciemnym.
pub const NAKLADKA_KOLORY: [[u8; 4]; 6] = [
    [230, 40, 70, 90],
    [40, 120, 255, 150],
    [255, 190, 0, 160],
    [40, 190, 90, 160],
    [20, 120, 40, 120],
    [170, 60, 220, 170],
];
/// Nakładka F1: bok pola mapy w pikselach Game Boya, wcięcie i grubość obrysu (`step - 4`, `+2`, szerokość 2).
pub const NAKLADKA_POLE: (f32, f32, f32) = (16.0, 2.0, 2.0);
/// Legenda nakładki (`Przeplyw(odstep=4, wysokosc_wiersza=22)`, `pady=(10, 0)`): odstęp, wysokość wiersza, odstęp
/// nad legendą, bok próbki (`Canvas 14×14`), promień próbki (3), udział koloru w wypełnieniu (`0.45`).
pub const LEGENDA_NAKLADKI: (f32, f32, f32, f32, f32, f64) = (4.0, 22.0, 10.0, 14.0, 3.0, 0.45);
/// HUD nakładki: odstęp nad tekstem (`pady=(8, 0)`); odstęp nad polem wyboru (`wiersz3.pack(pady=(12, 0))`).
pub const HUD_NAKLADKI: (f32, f32) = (8.0, 12.0);
/// Pole wyboru z opisem (PyRed `PoleWyboru`): bok kwadratu (`Canvas 22×22`), odstęp napisu (`padx=8`).
pub const POLE_WYBORU_Z_OPISEM: (f32, f32) = (22.0, 8.0);

/// Etykietka: dopełnienie szerokości, wysokość, promień, odstęp.
pub const ETYKIETKA: (f32, f32, f32, f32) = (24.0, 26.0, 8.0, 6.0);
/// Przycisk motywu: szerokość, wysokość, promień.
pub const PRZYCISK_MOTYWU: (f32, f32, f32) = (38.0, 32.0, 9.0);
/// Przełącznik języka: szerokość pola, wysokość, promień obudowy, promień pola, wcięcie.
pub const PRZELACZNIK_JEZYKA: (f32, f32, f32, f32, f32) = (40.0, 32.0, 9.0, 7.0, 3.0);
/// Pole tekstowe: wysokość płótna, wysokość pola, promień, wcięcie tekstu.
pub const POLE_TEKSTOWE: (f32, f32, f32, f32) = (40.0, 32.0, 11.0, 14.0);
/// Pozycja menu w panelu: wysokość, odstęp, promień.
pub const POZYCJA_MENU: (f32, f32, f32) = (56.0, 6.0, 14.0);
/// Pozycja dolna panelu: wysokość, promień.
pub const POZYCJA_DOLNA: (f32, f32) = (36.0, 12.0);
/// Boczny margines panelu (`x0 = 16`).
pub const BOK_PANELU: f32 = 16.0;
/// Pasek przewijania: szerokość.
pub const PASEK_PRZEWIJANIA: f32 = 9.0;

// ---------------------------------------------------------------------------------------------------------------
// Czcionki (DESIGN_SPEC §4)
// ---------------------------------------------------------------------------------------------------------------

/// Rodzina: SF Pro Text (`opsz` 17), zwykła.
const SF_TEKST: &str = "sf-tekst";
/// Rodzina: SF Pro Text, pogrubiona (`wght` 700 = „bold” tkintera).
const SF_TEKST_BOLD: &str = "sf-tekst-bold";
/// Rodzina: SF Pro Display (`opsz` 28), pogrubiona — duże napisy 30 px.
const SF_DISPLAY_BOLD: &str = "sf-display-bold";
/// Rodzina: SF Mono.
const SF_MONO: &str = "sf-mono";

/// Role czcionek z `self.czcionki` (`strings_finder_gui.py:860–875`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Czcionka {
    /// `logo` −30 bold.
    Logo,
    /// `wersja` −13.
    Wersja,
    /// `tytul` −30 bold.
    Tytul,
    /// `podtytul` −15.
    Podtytul,
    /// `naglowek_karty` −15 bold.
    NaglowekKarty,
    /// `pozycja` −14 bold.
    Pozycja,
    /// `pozycja_zwykla` −14.
    PozycjaZwykla,
    /// `tekst` −13.
    Tekst,
    /// `tekst_pogrubiony` −13 bold.
    TekstPogrubiony,
    /// `opis` −12.
    Opis,
    /// `maly` −11.
    Maly,
    /// `kod` −12 (monospace).
    Kod,
    /// `kod_maly` −11 (monospace).
    KodMaly,
}

impl Czcionka {
    /// Rozmiar i rodzina.
    #[must_use]
    pub fn id(self) -> FontId {
        let (rozmiar, rodzina) = match self {
            Self::Logo | Self::Tytul => (30.0, SF_DISPLAY_BOLD),
            Self::Wersja | Self::Tekst => (13.0, SF_TEKST),
            Self::Podtytul => (15.0, SF_TEKST),
            Self::NaglowekKarty => (15.0, SF_TEKST_BOLD),
            Self::Pozycja => (14.0, SF_TEKST_BOLD),
            Self::PozycjaZwykla => (14.0, SF_TEKST),
            Self::TekstPogrubiony => (13.0, SF_TEKST_BOLD),
            Self::Opis => (12.0, SF_TEKST),
            Self::Maly => (11.0, SF_TEKST),
            Self::Kod => (12.0, SF_MONO),
            Self::KodMaly => (11.0, SF_MONO),
        };
        FontId::new(rozmiar, FontFamily::Name(rodzina.into()))
    }
}

/// Największy akceptowany plik fontu systemowego (SF Pro ma ok. 8 MiB).
const LIMIT_FONTU: u64 = 32 * 1024 * 1024;

/// Kandydaci krojów w kolejności (`wybierz_czcionke`): (plik, indeks w kolekcji, czy zmienny SF).
#[cfg(target_os = "macos")]
const KANDYDACI_TEKSTU: &[(&str, u32, bool)] = &[("/System/Library/Fonts/SFNS.ttf", 0, true)];
/// Kandydaci krojów monospace.
#[cfg(target_os = "macos")]
const KANDYDACI_MONO: &[(&str, u32, bool)] = &[
    ("/System/Library/Fonts/SFNSMono.ttf", 0, true),
    ("/System/Library/Fonts/Menlo.ttc", 0, false),
];
/// Kandydaci krojów (Windows: „Segoe UI” jak w Strings Finder).
#[cfg(target_os = "windows")]
const KANDYDACI_TEKSTU: &[(&str, u32, bool)] = &[("C:\\Windows\\Fonts\\segoeui.ttf", 0, false)];
/// Kandydaci krojów monospace (Windows: „Consolas”).
#[cfg(target_os = "windows")]
const KANDYDACI_MONO: &[(&str, u32, bool)] = &[("C:\\Windows\\Fonts\\consola.ttf", 0, false)];
/// Kandydaci krojów (Linux: `DejaVu Sans Mono` z listy SF; tekst — wbudowany font egui).
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const KANDYDACI_TEKSTU: &[(&str, u32, bool)] = &[];
/// Kandydaci krojów monospace.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const KANDYDACI_MONO: &[(&str, u32, bool)] =
    &[("/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf", 0, false)];

/// Czyta font systemowy: tylko zwykły plik, z limitem rozmiaru (plik spoza programu traktujemy ostrożnie).
fn wczytaj_font(sciezka: &str) -> Option<Vec<u8>> {
    let plik = std::fs::File::open(sciezka).ok()?;
    let meta = plik.metadata().ok()?;
    if !meta.is_file() || meta.len() > LIMIT_FONTU {
        return None;
    }
    let mut dane = Vec::new();
    plik.take(LIMIT_FONTU).read_to_end(&mut dane).ok()?;
    Some(dane)
}

/// Pierwszy dostępny kandydat: dane fontu, indeks, czy to zmienny SF.
fn pierwszy(kandydaci: &[(&str, u32, bool)]) -> Option<(Arc<Vec<u8>>, u32, bool)> {
    kandydaci
        .iter()
        .find_map(|&(sciezka, indeks, sf)| wczytaj_font(sciezka).map(|d| (Arc::new(d), indeks, sf)))
}

/// Ustawia czcionki SF Pro / SF Mono z systemu (jak `.AppleSystemUIFont` w Strings Finder i MacPeach).
///
/// Fontów Apple nie dołączamy do programu (licencja) — czytamy je z systemu. Gdy ich nie ma (inny system, błąd
/// odczytu), rodziny wskazują wbudowane fonty egui, więc okno działa zawsze.
pub fn ustaw_czcionki(ctx: &egui::Context) {
    let mut definicje = FontDefinitions::default();
    let domyslne_prop = definicje
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let domyslne_mono = definicje
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();

    let mut rodzina = |nazwa: &str, font: Option<(String, FontData)>, zapas: &[String]| {
        let mut lista = Vec::new();
        if let Some((klucz, dane)) = font {
            definicje.font_data.insert(klucz.clone(), Arc::new(dane));
            lista.push(klucz);
        }
        lista.extend(zapas.iter().cloned());
        definicje.families.insert(FontFamily::Name(nazwa.into()), lista);
    };

    let tekst = pierwszy(KANDYDACI_TEKSTU);
    let wariant = |osie: &[(&[u8; 4], f32)]| -> Option<(String, FontData)> {
        let (dane, indeks, sf) = tekst.clone()?;
        let blob: eframe::epaint::text::Blob = dane;
        let mut tweak = FontTweak::default();
        if sf {
            tweak.coords = VariationCoords::new(osie.iter().map(|&(t, v)| (t, v)));
        }
        let klucz = format!(
            "sf-{}",
            osie.iter()
                .map(|(_, v)| v.to_string())
                .collect::<Vec<_>>()
                .join("-")
        );
        Some((klucz, FontData::from_blob(blob, indeks).tweak(tweak)))
    };
    rodzina(
        SF_TEKST,
        wariant(&[(b"opsz", 17.0), (b"wght", 400.0)]),
        &domyslne_prop,
    );
    rodzina(
        SF_TEKST_BOLD,
        wariant(&[(b"opsz", 17.0), (b"wght", 700.0)]),
        &domyslne_prop,
    );
    rodzina(
        SF_DISPLAY_BOLD,
        wariant(&[(b"opsz", 28.0), (b"wght", 700.0)]),
        &domyslne_prop,
    );

    let mono = pierwszy(KANDYDACI_MONO).map(|(dane, indeks, sf)| {
        let mut tweak = FontTweak::default();
        if sf {
            tweak.coords = VariationCoords::new([(b"wght", 400.0)]);
        }
        let blob: eframe::epaint::text::Blob = dane;
        (
            "sf-mono".to_owned(),
            FontData::from_blob(blob, indeks).tweak(tweak),
        )
    });
    rodzina(SF_MONO, mono, &domyslne_mono);
    ctx.set_fonts(definicje);
}

/// Wygląd wbudowanych elementów egui (pole tekstowe, pasek przewijania) w kolorach palety.
pub fn ustaw_styl(ctx: &egui::Context, p: &Paleta, ciemny: bool) {
    ctx.set_theme(if ciemny {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    ctx.all_styles_mut(|styl| {
        let v = &mut styl.visuals;
        v.dark_mode = ciemny;
        v.override_text_color = Some(p.tekst);
        v.panel_fill = p.tlo;
        v.window_fill = p.tlo;
        v.extreme_bg_color = p.karta;
        v.selection.bg_fill = p.akcent_miekki;
        v.selection.stroke = egui::Stroke::new(1.0, p.tekst);
        v.text_cursor.stroke = egui::Stroke::new(1.5, p.akcent);
        for w in [&mut v.widgets.inactive, &mut v.widgets.noninteractive] {
            w.bg_fill = p.linia;
            w.weak_bg_fill = p.linia;
            w.fg_stroke.color = p.linia;
        }
        for w in [&mut v.widgets.hovered, &mut v.widgets.active] {
            w.bg_fill = p.akcent_miekki;
            w.weak_bg_fill = p.akcent_miekki;
            w.fg_stroke.color = p.akcent_miekki;
        }
        styl.spacing.scroll = egui::style::ScrollStyle::solid();
        styl.spacing.scroll.bar_width = PASEK_PRZEWIJANIA;
        styl.spacing.scroll.handle_min_length = 24.0;
        styl.spacing.item_spacing = egui::vec2(0.0, 0.0);
        styl.interaction.selectable_labels = false;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `"#rrggbb"` jak w `PALETY`.
    fn hex(c: Color32) -> String {
        format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
    }

    #[test]
    fn palety_sa_bajt_w_bajt_jak_w_strings_finder() {
        let jasny = [
            JASNY.akcent,
            JASNY.akcent_mocny,
            JASNY.akcent_miekki,
            JASNY.akcent_tlo,
            JASNY.panel_gora,
            JASNY.panel_dol,
            JASNY.tlo,
            JASNY.karta,
            JASNY.tekst,
            JASNY.tekst_drugi,
            JASNY.linia,
        ];
        let ciemny = [
            CIEMNY.akcent,
            CIEMNY.akcent_mocny,
            CIEMNY.akcent_miekki,
            CIEMNY.akcent_tlo,
            CIEMNY.panel_gora,
            CIEMNY.panel_dol,
            CIEMNY.tlo,
            CIEMNY.karta,
            CIEMNY.tekst,
            CIEMNY.tekst_drugi,
            CIEMNY.linia,
        ];
        assert_eq!(
            jasny.map(hex),
            [
                "#ed458c", "#f55c9e", "#fac7db", "#fce3ed", "#fce8f0", "#faccde", "#faf7fa", "#ffffff",
                "#1a1a1f", "#737380", "#e8e8ed"
            ]
        );
        assert_eq!(
            ciemny.map(hex),
            [
                "#f766ab", "#ff73b8", "#b8477a", "#572e3d", "#2e2b30", "#363338", "#262629", "#363338",
                "#f2edf5", "#9994a3", "#524f57"
            ]
        );
        assert!((JASNY.krycie_cienia - 0.05).abs() < f64::EPSILON);
        assert!((CIEMNY.krycie_cienia - 0.30).abs() < f64::EPSILON);
    }

    #[test]
    fn zmieszaj_daje_to_samo_co_python() {
        // Wartości policzone funkcją `zmieszaj` ze strings_finder_gui.py (Python 3, round half to even).
        assert_eq!(hex(zmieszaj(JASNY.akcent_mocny, BIALY, 0.25)), "#f885b6");
        assert_eq!(hex(zmieszaj(JASNY.akcent, BIALY, 0.85)), "#fce3ee");
        assert_eq!(hex(zmieszaj(JASNY.karta, JASNY.tekst, 0.7)), "#5f5f62");
        assert_eq!(hex(zmieszaj(JASNY.panel_gora, JASNY.panel_dol, 0.55)), "#fbd9e6");
    }
}
