//! Okno launchera w wyglądzie PyRed \[Hardware\] / Strings Finder (`docs/DESIGN_SPEC.md`): panel boczny z falami,
//! obszar główny z kartą gry, konsolą i LOKACJAMI, osobne okna gry (#10), Ustawień i „O projekcie”.
//!
//! Funkcje przycisków — `docs/DECYZJE-MENU.md` (bez zmian względem ETAPU R4).

use std::sync::atomic::Ordering;

use eframe::egui::{
    self, Align2, Color32, CursorIcon, Rect, Sense, TextureHandle, TextureOptions, Ui, UiBuilder,
    ViewportBuilder, ViewportId, pos2, text::LayoutJob, vec2,
};
use rustred_core::port::{HostRequest, Porsche};
use rustred_core::render::{Frame, SCREEN_HEIGHT_PX, SCREEN_WIDTH_PX};
use rustred_core::tools::Location;

use crate::gra::{Gra, StanMapy};
use crate::kontrolki::{
    self, akapit, etykietka, karta, naglowek_sekcji, odstep, przeplyw, przeplyw_z_wierszem, wysokosc_wiersza,
};
use crate::motyw::{
    self, BIALY, BOK_PANELU, BRZEG, CZARNY, Czcionka, DOL, GORA, KARTA_KONSOLI, KARTA_KROKOW, KARTA_LOKACJI,
    MARGINES_CIENIA, ODSTEP_KARTY, ODSTEP_KARTY_USTAWIEN, ODSTEP_PODPOWIEDZI, ODSTEP_PODTYTULU,
    ODSTEP_SEKCJI, OKNO, OKNO_O_PROJEKCIE, OKNO_USTAWIEN, OKNO_ZAPAS, POZYCJA_DOLNA, POZYCJA_MENU,
    PRZELACZNIK_JEZYKA, PRZYCISK_MOTYWU, Paleta, RAMKA_EKRANU, SZEROKOSC_PANELU, WCIECIE_ETYKIETY,
    WYSOKOSC_NAGLOWKA_PANELU, zmieszaj,
};
use crate::rysunek::{self, Cien, Ikona};
use crate::teksty::{Jezyk, Teksty};
use crate::ustawienia::{Jakosc, Ustawienia};

/// Odcienie DMG 0–3 jako szarości (jak w `rustred-headless`) — ekran Game Boya, nie motyw.
const SZAROSCI: [u8; 4] = [255, 170, 85, 0];

/// Wysokość treści panelu bocznego (nagłówek, karta stanu, 5 pozycji, separator, 2 pozycje dolne).
const WYSOKOSC_TRESCI_PANELU: f32 = 742.0;
/// Wysokość karty stanu gry: `16 + 36 + 4 * 32 + 12`.
const WYSOKOSC_KARTY_STANU: f32 = 192.0;

/// Stan okna.
#[allow(clippy::struct_excessive_bools)] // niezależne przełączniki interfejsu (motyw, dwa okna, rozmiar)
pub struct Okno {
    /// Uruchomiona gra albo `None`.
    gra: Option<Gra>,
    /// Trwające albo zakończone błędem pobieranie danych gry (D61).
    pobieranie: Option<std::sync::Arc<crate::pobieranie::Postep>>,
    /// Tekstura z ostatnią klatką.
    tekstura: Option<egui::TextureHandle>,
    /// Lokalne logo ([`crate::logo::PLIK_LOKALNY`]) zamiast konsoli w panelu i w „O projekcie”; `None` = konsola.
    logo_lokalne: Option<TextureHandle>,
    /// Konsola, gdy gra nie działa (komunikaty z poprzedniej sesji zostają widoczne).
    konsola: Vec<String>,
    /// Język interfejsu.
    jezyk: Jezyk,
    /// Powiększenie obrazu 1–4 (#12: domyślnie 3×, zmiana w Ustawieniach).
    powiekszenie: u8,
    /// Prędkość 1, 2 albo 4 (#9: w Ustawieniach).
    predkosc: u8,
    /// Przyspieszacze #24, #27–#29 (domyślnie tryb PORSCHE — wszystkie włączone, D44, D82).
    porsche: Porsche,
    /// Tryb ciemny (domyślnie jasny, decyzja P1).
    ciemny: bool,
    /// Czy okno Ustawień jest otwarte.
    ustawienia: bool,
    /// Czy okno „O projekcie” jest otwarte.
    o_projekcie: bool,
    /// Edytor save'ów #19 (ETAP R31, osobne niemodalne okno).
    edytor: crate::okno_edytora::Edytor,
    /// Walkthrough #4 (ETAP R33, osobne niemodalne okno; warunki kroków sprawdzane z każdą klatką).
    walkthrough: crate::okno_walkthrough::Walkthrough,
    /// Okno wyboru zapisu #3 (ETAP R33, D98).
    wybor_zapisu: crate::okno_wczytywania::WyborZapisu,
    /// Osobne okno gry #10 (ETAP R35).
    osobne: crate::okno_gry::OknoGry,
    /// Tekst wyszukiwarki LOKACJI.
    szukaj: String,
    /// Obraz nagłówka panelu dla motywu jasnego i ciemnego.
    naglowki: [Option<TextureHandle>; 2],
    /// Ostatni znany stan mapy (zostaje po zatrzymaniu gry, jak w PyRed).
    stan: Option<StanMapy>,
    /// Liczba map w pokered (po pierwszym uruchomieniu).
    liczba_map: usize,
    /// Czy rozmiar okna dopasowano już do ekranu.
    rozmiar_dopasowany: bool,
    /// Licznik narysowanych klatek okna.
    klatki_okna: u64,
    /// Plik ustawień (R30, D94); `None` — ustawienia tylko do zamknięcia okna (brak katalogu danych, tryb zrzutów).
    plik_ustawien: Option<std::path::PathBuf>,
    /// Ostatnio zapisane (albo wczytane) ustawienia — zapis tylko po zmianie.
    zapisane: Ustawienia,
    /// Kolejka „Następne kroki gry” (ETAP R32): które kroki są „Wykonane”.
    kolejka: crate::kroki::Kolejka,
    /// Plik stanu kolejki (`kroki.txt`); `None` — stan tylko do zamknięcia okna (brak katalogu danych, zrzuty).
    plik_krokow: Option<std::path::PathBuf>,
    /// #25 Jakość obrazu PAIN / BEST (ETAP R34).
    jakosc: Jakosc,
    /// #13 Nakładka debugowania F1 (ETAP R34).
    nakladka: bool,
    /// Ostatnia klatka gry (tekstura liczona od nowa po zmianie jakości albo palety mapy).
    klatka: Option<Frame>,
    /// Paleta SGB, z którą powstała tekstura (`None` — szarości DMG).
    paleta_tekstury: Option<[[u8; 3]; 4]>,
    /// Nakładka F1 ostatniej klatki z wątku gry.
    dane_nakladki: Option<rustred_core::tools::DebugOverlay>,
    /// Plan zrzutu ekranu (tylko build deweloperski z funkcją `zrzuty`).
    #[cfg(feature = "zrzuty")]
    zrzut: Option<crate::zrzuty::Plan>,
}

impl Okno {
    /// Nowe okno bez uruchomionej gry.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        motyw::ustaw_czcionki(&cc.egui_ctx);
        let plik_ustawien = crate::ustawienia::sciezka_ustawien();
        let (ustawienia, komunikat) = wczytaj_ustawienia(plik_ustawien.as_deref());
        let plik_krokow = crate::kroki::sciezka_krokow();
        let (kolejka, blad_krokow) = match plik_krokow.as_deref().map(crate::kroki::wczytaj) {
            Some(Ok(kolejka)) => (kolejka, None),
            Some(Err(blad)) => (crate::kroki::Kolejka::default(), Some(blad)),
            None => (crate::kroki::Kolejka::default(), None),
        };
        let (walkthrough, blad_walkthrough) =
            crate::okno_walkthrough::Walkthrough::nowy(crate::walkthrough::sciezka());
        #[cfg_attr(not(feature = "zrzuty"), allow(unused_mut))] // zmieniane tylko w trybie zrzutów
        let mut okno = Self {
            gra: None,
            pobieranie: None,
            tekstura: None,
            logo_lokalne: crate::logo::wczytaj_lokalne().map(|obraz| {
                let kolory = egui::ColorImage::from_rgba_unmultiplied(
                    [obraz.szer as usize, obraz.wys as usize],
                    &obraz.rgba,
                );
                // Mipmapy: obraz 1024 px pomniejszony do ~100 px bez schodków.
                let opcje = TextureOptions {
                    mipmap_mode: Some(egui::TextureFilter::Linear),
                    ..TextureOptions::LINEAR
                };
                cc.egui_ctx.load_texture("logo", kolory, opcje)
            }),
            konsola: Vec::new(),
            jezyk: ustawienia.jezyk,
            powiekszenie: ustawienia.powiekszenie,
            predkosc: ustawienia.predkosc,
            porsche: ustawienia.porsche,
            ciemny: ustawienia.ciemny,
            ustawienia: false,
            o_projekcie: false,
            edytor: crate::okno_edytora::Edytor::default(),
            walkthrough,
            wybor_zapisu: crate::okno_wczytywania::WyborZapisu::default(),
            osobne: crate::okno_gry::OknoGry::default(),
            szukaj: String::new(),
            naglowki: [None, None],
            stan: None,
            liczba_map: 0,
            rozmiar_dopasowany: false,
            klatki_okna: 0,
            plik_ustawien,
            zapisane: ustawienia,
            kolejka,
            plik_krokow,
            jakosc: ustawienia.jakosc,
            nakladka: ustawienia.nakladka,
            klatka: None,
            paleta_tekstury: None,
            dane_nakladki: None,
            #[cfg(feature = "zrzuty")]
            zrzut: None,
        };
        if let Some(komunikat) = komunikat {
            let t = okno.t();
            okno.konsola.push(match komunikat {
                Komunikat::Pominiete(n) => format!("{}{n}", t.ustawienia_pominiete),
                Komunikat::Blad(blad) => format!("{}{blad}", t.ustawienia_blad),
            });
        }
        if let Some(blad) = blad_krokow {
            let linia = format!("{}{blad}", okno.t().kroki.blad_pliku);
            okno.konsola.push(linia);
        }
        if let Some(blad) = blad_walkthrough {
            let linia = format!("{}{blad}", okno.t().walkthrough.blad_pliku);
            okno.konsola.push(linia);
        }
        #[cfg(feature = "zrzuty")]
        okno.przygotuj_zrzut(cc);
        motyw::ustaw_styl(&cc.egui_ctx, okno.paleta(), okno.ciemny);
        okno
    }

    /// Tryb zrzutów (`RUSTRED_ZRZUT`): plan ze zmiennych środowiskowych i przykładowe dane okien.
    #[cfg(feature = "zrzuty")]
    fn przygotuj_zrzut(&mut self, cc: &eframe::CreationContext<'_>) {
        let okno = self;
        {
            if let Some(plan) = crate::zrzuty::Plan::z_srodowiska() {
                // Zrzuty porównywane ze wzorcami: zawsze ustawienia domyślne, bez odczytu i zapisu pliku ustawień.
                okno.zastosuj(Ustawienia::default());
                okno.plik_ustawien = None;
                okno.plik_krokow = None;
                okno.kolejka = crate::kroki::Kolejka::default();
                okno.konsola.clear();
                okno.ciemny = plan.ciemny;
                okno.jezyk = if plan.pl { Jezyk::Pl } else { Jezyk::En };
                okno.nakladka = plan.nakladka;
                okno.powiekszenie = plan.powiekszenie.unwrap_or(okno.powiekszenie);
                if plan.best {
                    okno.jakosc = Jakosc::Best;
                }
                okno.ustawienia = plan.cel == crate::zrzuty::Cel::Ustawienia;
                okno.o_projekcie = plan.cel == crate::zrzuty::Cel::OProjekcie;
                okno.walkthrough = crate::okno_walkthrough::Walkthrough::nowy(None).0;
                match plan.cel {
                    crate::zrzuty::Cel::Edytor => okno.edytor.przyklad(),
                    crate::zrzuty::Cel::Walkthrough => okno.walkthrough.przyklad(),
                    crate::zrzuty::Cel::Wczytaj => okno.wybor_zapisu.przyklad(),
                    _ => {}
                }
                if plan.cel != crate::zrzuty::Cel::Glowne {
                    // Integracja glow nie robi zrzutu osobnego okna „immediate” — w trybie zrzutów okna Ustawień
                    // i „O projekcie” są osadzone w oknie głównym (ta sama treść, bez ramki systemowej).
                    cc.egui_ctx.set_embed_viewports(true);
                }
                if plan.gra {
                    okno.odpal(&cc.egui_ctx);
                }
                if plan.osobne || plan.cel == crate::zrzuty::Cel::Gra {
                    okno.osobne.otworz(okno.gra.is_some(), false);
                }
                okno.zrzut = Some(plan);
            }
        }
    }

    /// Tryb zrzutów (`RUSTRED_MAPA`): gdy wątek gry wczyta LOKACJE, teleport na wskazaną mapę (raz).
    #[cfg(feature = "zrzuty")]
    fn zrzut_teleport(&mut self) {
        let (Some(plan), Some(gra)) = (&mut self.zrzut, &self.gra) else {
            return;
        };
        let Some(mapa) = plan.mapa.clone() else { return };
        let indeks = gra
            .wspolne
            .lokacje
            .lock()
            .ok()
            .and_then(|l| l.iter().position(|lok| lok.label == mapa));
        if let Some(indeks) = indeks
            && let Ok(mut teleport) = gra.wspolne.teleport.lock()
        {
            *teleport = Some(indeks);
            plan.mapa = None;
        }
    }

    /// Napisy w bieżącym języku.
    fn t(&self) -> &'static Teksty {
        self.jezyk.teksty()
    }

    /// Paleta bieżącego motywu.
    fn paleta(&self) -> &'static Paleta {
        Paleta::dla(self.ciemny)
    }

    /// Przekazuje do wątku gry klawiaturę okna, w którym jest ekran gry (głównego albo osobnego #10); `ctx` w trakcie
    /// klatki tego okna.
    fn klawiatura(&self, ctx: &egui::Context) {
        let Some(gra) = &self.gra else { return };
        let k = crate::okno_gry::klawisze(ctx);
        let w = &gra.wspolne;
        w.trzymane.store(k.trzymane, Ordering::Relaxed);
        w.stukniete.fetch_or(k.wcisniete, Ordering::Relaxed);
        w.spacja.store(k.spacja, Ordering::Relaxed);
    }

    /// Skróty działające w oknie głównym i w osobnym oknie gry: `⌘,` (Ustawienia) i F1 (#13, jak PyRed
    /// `game.py:54`).
    fn skroty(&mut self, ctx: &egui::Context) {
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Comma)) {
            self.ustawienia = true;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F1)) {
            self.nakladka = !self.nakladka;
        }
    }

    /// Przenosi ostatnią klatkę, nakładkę F1 i stan mapy z wątku gry; tekstura w szarościach DMG albo w palecie
    /// SGB mapy (#25 BEST) — liczona od nowa także po zmianie jakości albo palety bez nowej klatki (pauza).
    fn odbierz_klatke(&mut self, ctx: &egui::Context) {
        let Some(gra) = &self.gra else { return };
        gra.wspolne.nakladka.store(self.nakladka, Ordering::Relaxed);
        if !self.nakladka {
            self.dane_nakladki = None;
        }
        let nowa = gra.wspolne.obraz.lock().ok().and_then(|mut o| o.take());
        if let Some(stan) = gra.wspolne.stan.lock().ok().and_then(|s| s.clone()) {
            self.stan = Some(stan);
        }
        if nowa.is_some() {
            self.dane_nakladki = gra.wspolne.dane_nakladki.lock().ok().and_then(|n| n.clone());
        }
        let paleta = match self.jakosc {
            Jakosc::Pain => None,
            Jakosc::Best => self.stan.as_ref().and_then(|s| s.sgb),
        };
        if nowa.is_some() || paleta != self.paleta_tekstury {
            if let Some(klatka) = nowa {
                self.klatka = Some(klatka);
            }
            if let Some(klatka) = &self.klatka {
                let obraz = obraz_rgb(klatka, paleta);
                match &mut self.tekstura {
                    Some(t) => t.set(obraz, TextureOptions::NEAREST),
                    None => self.tekstura = Some(ctx.load_texture("ekran", obraz, TextureOptions::NEAREST)),
                }
                self.paleta_tekstury = paleta;
            }
        }
        let liczba = gra.wspolne.liczba_map.load(Ordering::Relaxed);
        if liczba > 0 {
            self.liczba_map = liczba;
        }
    }

    /// Bieżące ustawienia okna do zapamiętania (R30).
    fn ustawienia(&self) -> Ustawienia {
        Ustawienia {
            ciemny: self.ciemny,
            jezyk: self.jezyk,
            predkosc: self.predkosc,
            powiekszenie: self.powiekszenie,
            porsche: self.porsche,
            jakosc: self.jakosc,
            nakladka: self.nakladka,
        }
    }

    /// Ustawia pola okna z zapamiętanych ustawień (tylko tryb zrzutów: powrót do domyślnych).
    #[cfg(feature = "zrzuty")]
    fn zastosuj(&mut self, u: Ustawienia) {
        self.ciemny = u.ciemny;
        self.jezyk = u.jezyk;
        self.predkosc = u.predkosc;
        self.powiekszenie = u.powiekszenie;
        self.porsche = u.porsche;
        self.jakosc = u.jakosc;
        self.nakladka = u.nakladka;
        self.zapisane = u;
    }

    /// Zapisuje ustawienia po każdej zmianie w oknie (D94): raz na klatkę okna porównanie z ostatnio zapisanymi,
    /// zapis atomowy małego pliku w wątku okna — wątek gry działa dalej bez czekania. Błąd zapisu trafia do konsoli
    /// raz na zmianę (bez ponawiania co klatkę).
    fn zapamietaj_ustawienia(&mut self) {
        let biezace = self.ustawienia();
        if biezace == self.zapisane {
            return;
        }
        self.zapisane = biezace;
        let Some(sciezka) = &self.plik_ustawien else {
            return;
        };
        if let Err(blad) = crate::ustawienia::zapisz(sciezka, biezace) {
            let linia = format!("{}{blad}", self.t().ustawienia_blad);
            self.loguj(linia);
        }
    }

    /// Dopisuje linię do konsoli: działającej gry albo okna.
    fn loguj(&mut self, linia: String) {
        match &self.gra {
            Some(gra) => gra.wspolne.loguj(&linia),
            None => self.konsola.push(linia),
        }
    }

    /// Przekazuje przyspieszacze PORSCHE do działającej gry.
    fn przekaz_porsche(&self) {
        if let Some(gra) = &self.gra {
            gra.wspolne.ustaw_porsche(self.porsche);
        }
    }

    /// Uruchamia grę (#1).
    fn odpal(&mut self, ctx: &egui::Context) {
        if self.gra.is_some() {
            return;
        }
        let ctx = ctx.clone();
        let osobne = self.osobne.znacznik();
        self.gra = Some(Gra::uruchom(self.predkosc, self.porsche, move || {
            ctx.request_repaint_of(crate::okno_gry::cel_odswiezania(&osobne));
        }));
    }

    /// Krok `n` kolejki „Następne kroki gry” (ETAP R32): gra (uruchomiona, gdy nie działa) dostaje prośbę o krok;
    /// `do_wykonanych` — krok od razu przechodzi do „Wykonane” i stan trafia do `kroki.txt`.
    fn wykonaj_krok(&mut self, ctx: &egui::Context, n: usize, do_wykonanych: bool) {
        self.odpal(ctx);
        if let Some(gra) = &self.gra
            && let Ok(mut krok) = gra.wspolne.krok.lock()
        {
            *krok = Some(n);
        }
        if do_wykonanych && self.kolejka.wykonaj(n) {
            self.zapisz_kolejke();
        }
    }

    /// Zapisuje stan kolejki kroków (zapis atomowy); błąd trafia do konsoli.
    fn zapisz_kolejke(&mut self) {
        let Some(sciezka) = &self.plik_krokow else {
            return;
        };
        if let Err(blad) = crate::kroki::zapisz(sciezka, &self.kolejka) {
            let linia = format!("{}{blad}", self.t().kroki.blad_pliku);
            self.loguj(linia);
        }
    }

    /// Czy gra stoi, bo nie ma danych pokered.
    fn brak_danych(&self) -> bool {
        self.gra
            .as_ref()
            .is_some_and(|g| g.wspolne.brak_danych.load(Ordering::Relaxed))
    }

    /// Zaczyna pobieranie danych gry (przycisk „Pobierz dane gry”, D61).
    fn pobierz_dane(&mut self, ctx: &egui::Context) {
        let ctx = ctx.clone();
        self.pobieranie = Some(crate::pobieranie::uruchom(move || ctx.request_repaint()));
    }

    /// Po udanym pobraniu uruchamia grę od nowa (wątek gry wczyta dane z katalogu danych).
    fn sprawdz_pobieranie(&mut self, ctx: &egui::Context) {
        let gotowe = self
            .pobieranie
            .as_ref()
            .is_some_and(|p| p.etap() == crate::pobieranie::Etap::Gotowe);
        if gotowe {
            self.pobieranie = None;
            self.zatrzymaj();
            self.odpal(ctx);
        }
    }

    /// Zatrzymuje grę (#5); komunikaty konsoli zostają.
    fn zatrzymaj(&mut self) {
        if let Some(mut gra) = self.gra.take() {
            gra.zatrzymaj();
            if let Ok(linie) = gra.wspolne.konsola.lock() {
                self.konsola.clone_from(&linie);
            }
        }
        self.tekstura = None;
        self.osobne.zamknij();
    }

    /// Przełącza motyw bez restartu.
    fn ustaw_motyw(&mut self, ctx: &egui::Context, ciemny: bool) {
        self.ciemny = ciemny;
        motyw::ustaw_styl(ctx, self.paleta(), ciemny);
    }

    /// Dopasowuje okno do ekranu: `min(1180, ekran − 60) × min(900, ekran − 90)` (PyRed).
    fn dopasuj_rozmiar(&mut self, ctx: &egui::Context) {
        if self.rozmiar_dopasowany {
            return;
        }
        if let Some(ekran) = ctx.input(|i| i.viewport().monitor_size) {
            self.rozmiar_dopasowany = true;
            let rozmiar = vec2(
                OKNO[0].min(ekran.x - OKNO_ZAPAS[0]),
                OKNO[1].min(ekran.y - OKNO_ZAPAS[1]),
            );
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(rozmiar));
        }
    }

    /// Tekstura nagłówka panelu dla bieżącego motywu (liczona raz, w rozdzielczości ekranu).
    fn naglowek(&mut self, ctx: &egui::Context) -> TextureHandle {
        let p = *self.paleta();
        let skala = ctx.pixels_per_point();
        let slot = &mut self.naglowki[usize::from(self.ciemny)];
        match slot {
            Some(t) if (t.size_vec2().x - SZEROKOSC_PANELU * skala).abs() < 1.0 => t.clone(),
            _ => {
                let t = ctx.load_texture(
                    "naglowek",
                    rysunek::obraz_naglowka(&p, skala),
                    TextureOptions::LINEAR,
                );
                *slot = Some(t.clone());
                t
            }
        }
    }

    // -----------------------------------------------------------------------------------------------------------
    // Panel boczny (DESIGN_SPEC §5)
    // -----------------------------------------------------------------------------------------------------------

    /// Panel boczny 300 px: nagłówek z falami, logo, karta stanu gry, pozycje menu, pozycje dolne.
    fn panel_boczny(&mut self, ui: &mut Ui) {
        let wys_panelu = ui.max_rect().height();
        let naglowek = self.naglowek(ui.ctx());
        egui::ScrollArea::vertical()
            .id_salt("panel_boczny")
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                let wys = wys_panelu.max(WYSOKOSC_TRESCI_PANELU);
                let (rect, _) = ui.allocate_exact_size(vec2(SZEROKOSC_PANELU, wys), Sense::hover());
                self.rysuj_panel(ui, rect, &naglowek);
            });
    }

    /// Rysuje całą zawartość panelu w prostokącie `r`.
    fn rysuj_panel(&mut self, ui: &mut Ui, ramka: Rect, naglowek: &TextureHandle) {
        let p = *self.paleta();
        let t = self.t();
        let x = ramka.min.x;
        let tlo = |y: f32| kolor_tla_panelu(&p, y - ramka.min.y, ramka.height());
        let malarz = ui.painter();
        malarz.image(
            naglowek.id(),
            Rect::from_min_size(ramka.min, vec2(SZEROKOSC_PANELU, WYSOKOSC_NAGLOWKA_PANELU)),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        rysunek::pasy_pionowe(
            malarz,
            Rect::from_min_max(pos2(x, ramka.min.y + WYSOKOSC_NAGLOWKA_PANELU), ramka.max),
            tlo,
        );
        let srodek = x + SZEROKOSC_PANELU / 2.0;
        rysuj_logo(
            malarz,
            self.logo_lokalne.as_ref(),
            Rect::from_min_size(pos2(srodek - 36.0, ramka.min.y + 26.0), vec2(72.0, 92.0)),
            motyw::LOGO_OBRAZ,
            &p,
        );
        malarz.text(
            pos2(srodek, ramka.min.y + 144.0),
            Align2::CENTER_CENTER,
            "RustRed",
            Czcionka::Logo.id(),
            p.tekst,
        );
        malarz.text(
            pos2(srodek, ramka.min.y + 176.0),
            Align2::CENTER_CENTER,
            concat!("v", env!("CARGO_PKG_VERSION")),
            Czcionka::Wersja.id(),
            p.akcent_mocny,
        );

        let mut y = ramka.min.y + WYSOKOSC_NAGLOWKA_PANELU + 18.0;
        self.karta_stanu(ui, &p, x, y, &tlo);
        y += WYSOKOSC_KARTY_STANU + 18.0;
        let (wys, przerwa, _) = POZYCJA_MENU;
        // #1, #2, #3, #4 i #5 (`docs/DECYZJE-MENU.md`); #2 i #3 od ETAPU R29 — zapis prawdziwego `.sav` i wczytanie
        // do działającej gry (od R33: nowy plik przy każdym zapisie, wybór pliku, D98); #4 Walkthrough od R33.
        let pozycje = [
            (Ikona::Graj, t.odpal, t.odpal_opis, Pozycja::Odpal),
            (Ikona::Zapis, t.zapisz, t.zapisz_opis, Pozycja::Zapisz),
            (Ikona::Folder, t.wczytaj, t.wczytaj_opis, Pozycja::Wczytaj),
            (
                Ikona::Lista,
                t.walkthrough.pozycja,
                t.walkthrough.pozycja_opis,
                Pozycja::Walkthrough,
            ),
            (Ikona::Stop, t.zatrzymaj, t.zatrzymaj_opis, Pozycja::Zatrzymaj),
        ];
        let mut wybrana = None;
        for (numer, (ikona, napis, opis, pozycja)) in pozycje.into_iter().enumerate() {
            if numer > 0 {
                y += wys + przerwa;
            }
            if pozycja_menu(ui, &p, pos2(x, y), (ikona, napis, opis), numer == 0, &tlo) {
                wybrana = Some(pozycja);
            }
        }
        match wybrana {
            Some(Pozycja::Odpal) => {
                let ctx = ui.ctx().clone();
                self.odpal(&ctx);
            }
            Some(Pozycja::Zapisz) => self.zapisz_gre(),
            Some(Pozycja::Wczytaj) => self.wczytaj_gre(),
            Some(Pozycja::Walkthrough) => self.walkthrough.otwarty = true,
            Some(Pozycja::Zatrzymaj) => self.zatrzymaj(),
            None => {}
        }
        y += wys + przerwa + 12.0;
        ui.painter().line_segment(
            [
                pos2(x + BOK_PANELU, y + 0.5),
                pos2(x + SZEROKOSC_PANELU - BOK_PANELU, y + 0.5),
            ],
            egui::Stroke::new(1.0, zmieszaj(tlo(y), p.tekst_drugi, 0.18)),
        );
        y += 18.0;
        if pozycja_dolna(ui, &p, pos2(x, y), Ikona::Info, t.o_projekcie, &tlo) {
            self.o_projekcie = true;
        }
        y += POZYCJA_DOLNA.0 + przerwa;
        if pozycja_dolna(ui, &p, pos2(x, y), Ikona::Wyjscie, t.zakoncz, &tlo) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// #2 Zapisz grę: prośba `SaveGame` do gry (zapis, gdy gracz stoi na mapie; plik zapisuje wątek gry).
    fn zapisz_gre(&mut self) {
        match &self.gra {
            Some(gra) => {
                if let Ok(mut p) = gra.wspolne.prosba.lock() {
                    *p = Some(HostRequest::SaveGame);
                }
            }
            None => self.konsola.push(self.t().zapis_bez_gry.to_owned()),
        }
    }

    /// #3 Wczytaj grę: okno wyboru pliku `.sav` (D98); wybrany plik wątek gry czyta i sprawdza, potem gra wchodzi
    /// na mapę z zapisu.
    fn wczytaj_gre(&mut self) {
        self.wybor_zapisu.otworz(self.liczba_map);
    }

    /// Karta stanu gry (`rysuj_karte_informacji` w PyRed `app.py:366–405`).
    fn karta_stanu(&self, ui: &Ui, p: &Paleta, lewo: f32, y: f32, tlo: &dyn Fn(f32) -> Color32) {
        let t = self.t();
        let (x0, x1) = (lewo + BOK_PANELU, lewo + SZEROKOSC_PANELU - BOK_PANELU);
        let wys = WYSOKOSC_KARTY_STANU;
        let kolor_karty = zmieszaj(tlo(y + wys / 2.0), p.karta, 0.92);
        let rect = Rect::from_min_max(pos2(x0, y), pos2(x1, y + wys));
        let malarz = ui.painter();
        rysunek::cien(
            malarz,
            rect,
            16.0,
            Cien {
                tlo: tlo(y + wys),
                kolor: CZARNY,
                krycie: p.krycie_cienia,
                rozmycie: 8.0,
                przesuniecie: 4.0,
            },
        );
        rysunek::prostokat_obrys(
            malarz,
            rect,
            16.0,
            kolor_karty,
            zmieszaj(kolor_karty, BIALY, p.krycie_obrysu),
            1.0,
        );
        rysunek::ikona(
            malarz,
            Ikona::Mapa,
            pos2(x0 + 30.0, y + 34.0),
            24.0,
            p.akcent_mocny,
            kolor_karty,
        );
        let (tytul, podtytul, pozycja, ostatnia) = match &self.stan {
            Some(stan) => (
                nazwa_mapy(&stan.mapa),
                stan.mapa.clone(),
                format!("({}, {})", stan.x, stan.y),
                stan.ostatnia.clone().unwrap_or_else(|| "-".to_owned()),
            ),
            None => (
                t.brak_stanu.to_owned(),
                String::new(),
                "-".to_owned(),
                "-".to_owned(),
            ),
        };
        let szer = x1 - 16.0 - (x0 + 58.0);
        malarz.text(
            pos2(x0 + 58.0, y + 25.0),
            Align2::LEFT_CENTER,
            kontrolki::skroc(ui, &tytul, Czcionka::NaglowekKarty, szer),
            Czcionka::NaglowekKarty.id(),
            p.tekst,
        );
        malarz.text(
            pos2(x0 + 58.0, y + 44.0),
            Align2::LEFT_CENTER,
            kontrolki::skroc(ui, &podtytul, Czcionka::KodMaly, szer),
            Czcionka::KodMaly.id(),
            p.tekst_drugi,
        );
        self.wiersze_karty_stanu(ui, p, (x0, x1), y, kolor_karty, (pozycja, ostatnia));
    }

    /// Cztery wiersze karty stanu: ikona, etykieta, wartość z prawej (status w akcencie, gdy gra działa).
    fn wiersze_karty_stanu(
        &self,
        ui: &Ui,
        p: &Paleta,
        (x0, x1): (f32, f32),
        y: f32,
        kolor_karty: Color32,
        (pozycja, ostatnia): (String, String),
    ) {
        let t = self.t();
        let malarz = ui.painter();
        let dziala = self.gra.is_some();
        let brak = self.brak_danych();
        let mapy = if self.liczba_map > 0 {
            self.liczba_map.to_string()
        } else {
            "-".to_owned()
        };
        let wiersze = [
            (
                Ikona::Graj,
                t.status,
                if brak {
                    t.brak_danych.to_owned()
                } else if dziala {
                    t.dziala.to_owned()
                } else {
                    t.zatrzymana.to_owned()
                },
                dziala,
            ),
            (Ikona::Pinezka, t.pozycja, pozycja, false),
            (Ikona::Mapa, t.last_map, ostatnia, false),
            (Ikona::Lista, t.mapy, mapy, false),
        ];
        let mut srodek_y = y + 16.0 + 36.0 + 14.0 + 8.0;
        for (ikona, etykieta, wartosc, wyroznij) in wiersze {
            let kolor_ikony = if wyroznij { p.akcent } else { p.tekst_drugi };
            rysunek::ikona(
                malarz,
                ikona,
                pos2(x0 + 25.0, srodek_y),
                14.0,
                kolor_ikony,
                kolor_karty,
            );
            malarz.text(
                pos2(x0 + 44.0, srodek_y),
                Align2::LEFT_CENTER,
                etykieta,
                Czcionka::Tekst.id(),
                p.tekst_drugi,
            );
            malarz.text(
                pos2(x1 - 16.0, srodek_y),
                Align2::RIGHT_CENTER,
                wartosc,
                Czcionka::Tekst.id(),
                if wyroznij { p.akcent } else { p.tekst },
            );
            srodek_y += 32.0;
        }
    }

    // -----------------------------------------------------------------------------------------------------------
    // Obszar główny (DESIGN_SPEC §6, PyRed `utworz_panel_glowny`)
    // -----------------------------------------------------------------------------------------------------------

    /// Obszar główny: przewijana kolumna z paskiem PL|EN i motywu, tytułem, kartą gry, konsolą i LOKACJAMI.
    fn obszar_glowny(&mut self, ui: &mut Ui) {
        let p = *self.paleta();
        ui.painter().rect_filled(ui.max_rect(), 0.0, p.tlo);
        egui::ScrollArea::vertical()
            .id_salt("obszar_glowny")
            .auto_shrink(false)
            .show(ui, |ui| {
                let szer = ui.available_width();
                let poczatek = ui.cursor().min;
                let kolumna = Rect::from_min_max(
                    pos2(poczatek.x + BRZEG, poczatek.y + GORA),
                    pos2(poczatek.x + szer - BRZEG, poczatek.y + 1_000_000.0),
                );
                let wynik = ui.scope_builder(UiBuilder::new().max_rect(kolumna), |ui| self.kolumna(ui, &p));
                ui.advance_cursor_after_rect(Rect::from_min_max(
                    poczatek,
                    pos2(poczatek.x + szer, wynik.response.rect.max.y + DOL),
                ));
            });
    }

    /// Zawartość kolumny obszaru głównego.
    fn kolumna(&mut self, ui: &mut Ui, p: &Paleta) {
        let t = self.t();
        self.pasek_gorny(ui, p);
        // Tytuł: pierwsza część w kolorze tekstu, druga w akcencie (jak „Wyszukiwanie Łańcuchów”).
        let wys = wysokosc_wiersza(ui, Czcionka::Tytul);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), wys), Sense::hover());
        let pierwsze = ui.painter().text(
            pos2(rect.min.x + WCIECIE_ETYKIETY, rect.center().y),
            Align2::LEFT_CENTER,
            t.tytul,
            Czcionka::Tytul.id(),
            p.tekst,
        );
        ui.painter().text(
            // „RustRed” jednym słowem: „Red” w akcencie zaraz za „Rust” (decyzja P7).
            pos2(pierwsze.max.x, rect.center().y),
            Align2::LEFT_CENTER,
            t.tytul_akcent,
            Czcionka::Tytul.id(),
            p.akcent,
        );
        odstep(ui, ODSTEP_PODTYTULU);
        akapit(ui, t.podtytul, Czcionka::Podtytul, p.tekst_drugi);
        odstep(ui, ODSTEP_PODTYTULU);
        self.wybor_trybu(ui, p);

        odstep(ui, ODSTEP_SEKCJI);
        naglowek_sekcji(ui, p, t.gra, None);
        odstep(ui, ODSTEP_PODPOWIEDZI);
        akapit(ui, t.sterowanie, Czcionka::Opis, p.tekst_drugi);
        karta(ui, p, ODSTEP_KARTY, None, |ui| self.karta_gry(ui, p));

        odstep(ui, ODSTEP_SEKCJI);
        if naglowek_sekcji(ui, p, t.konsola, Some(t.wyczysc)) {
            self.konsola.clear();
            if let Some(gra) = &self.gra
                && let Ok(mut linie) = gra.wspolne.konsola.lock()
            {
                linie.clear();
            }
        }
        karta(ui, p, KARTA_KONSOLI.0, Some(KARTA_KONSOLI.1), |ui| {
            self.karta_konsoli(ui, p);
        });

        odstep(ui, ODSTEP_SEKCJI);
        naglowek_sekcji(ui, p, t.kroki.naglowek, None);
        odstep(ui, ODSTEP_PODPOWIEDZI);
        akapit(ui, t.kroki.opis, Czcionka::Opis, p.tekst_drugi);
        karta(ui, p, KARTA_KROKOW.0, None, |ui| self.karta_krokow(ui, p));

        odstep(ui, ODSTEP_SEKCJI);
        let lokacje = self.gra.as_ref().map_or_else(Vec::new, |g| {
            g.wspolne
                .lokacje
                .lock()
                .map_or_else(|_| Vec::new(), |l| l.clone())
        });
        let wiersze = wiersze_lokacji(&lokacje, &self.szukaj);
        let liczba = wiersze.iter().filter(|w| w.pasuje && w.lokacja.depth > 0).count();
        naglowek_sekcji(ui, p, &format!("{} ({liczba})", t.lokacje), None);
        odstep(ui, ODSTEP_PODPOWIEDZI);
        akapit(ui, t.lokacje_opis, Czcionka::Opis, p.tekst_drugi);
        karta(ui, p, KARTA_LOKACJI.0, Some(KARTA_LOKACJI.1), |ui| {
            self.karta_lokacji(ui, p, &lokacje, &wiersze);
        });
        #[cfg(feature = "zrzuty")]
        if self.zrzut.as_ref().is_some_and(|z| z.przewin) {
            ui.scroll_to_cursor(Some(egui::Align::BOTTOM));
        }
    }

    /// Wybór trybu PAIN | PORSCHE pod opisem (decyzja właściciela 2026-11-28): przełącznik jak PL|EN i opis trybu.
    /// Tryb wynika z przyspieszaczy (D44): wszystkie włączone = PORSCHE, wszystkie wyłączone = PAIN.
    fn wybor_trybu(&mut self, ui: &mut Ui, p: &Paleta) {
        let t = self.t();
        let m = MARGINES_CIENIA;
        let pole = ["PAIN", "PORSCHE"]
            .iter()
            .map(|n| kontrolki::szerokosc(ui, n, Czcionka::TekstPogrubiony))
            .fold(0.0, f32::max)
            + 28.0;
        let wciecie = PRZELACZNIK_JEZYKA.4;
        let (wiersz, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), PRZELACZNIK_JEZYKA.1 + 2.0 * m),
            Sense::hover(),
        );
        let obudowa = Rect::from_min_size(
            pos2(wiersz.min.x + WCIECIE_ETYKIETY, wiersz.min.y + m),
            vec2(2.0 * pole + 2.0 * wciecie, PRZELACZNIK_JEZYKA.1),
        );
        // Tryb wynika z przyspieszaczy (D44): wszystkie wł. = PORSCHE, wszystkie wył. = PAIN, inaczej żaden.
        let aktywny = if self.porsche == Porsche::PORSCHE {
            Some(1)
        } else if self.porsche == Porsche::PAIN {
            Some(0)
        } else {
            None
        };
        if let Some(i) =
            kontrolki::przelacznik_segmentowy(ui, p, obudowa, pole, &["PAIN", "PORSCHE"], aktywny, "tryb")
        {
            self.porsche = if i == 1 { Porsche::PORSCHE } else { Porsche::PAIN };
            self.przekaz_porsche();
        }
        let opis = match aktywny {
            Some(1) => t.opis_porsche,
            Some(_) => t.opis_pain,
            None => t.opis_wlasne,
        };
        let wolne = (wiersz.max.x - obudowa.max.x - 3.0 * m).max(0.0);
        ui.painter().text(
            pos2(obudowa.max.x + 2.0 * m + WCIECIE_ETYKIETY, obudowa.center().y),
            Align2::LEFT_CENTER,
            kontrolki::skroc(ui, opis, Czcionka::Opis, wolne),
            Czcionka::Opis.id(),
            p.tekst_drugi,
        );
    }

    /// Pasek górny wyrównany do prawej: PL|EN i przycisk motywu (płótna z marginesem na cień).
    fn pasek_gorny(&mut self, ui: &mut Ui, p: &Paleta) {
        let m = MARGINES_CIENIA;
        let (rect, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), PRZYCISK_MOTYWU.1 + 2.0 * m),
            Sense::hover(),
        );
        let x1 = rect.max.x;
        let motyw_rect = Rect::from_min_size(
            pos2(x1 - PRZYCISK_MOTYWU.0, rect.min.y + m),
            vec2(PRZYCISK_MOTYWU.0, PRZYCISK_MOTYWU.1),
        );
        let szer_jezyka = PRZELACZNIK_JEZYKA.0 * 2.0 + 2.0 * PRZELACZNIK_JEZYKA.4;
        let jezyk_rect = Rect::from_min_size(
            pos2(motyw_rect.min.x - 2.0 * m - szer_jezyka, rect.min.y + m),
            vec2(szer_jezyka, PRZELACZNIK_JEZYKA.1),
        );
        if let Some(pl) = kontrolki::przelacznik_jezyka(ui, p, jezyk_rect, self.jezyk == Jezyk::Pl) {
            self.jezyk = if pl { Jezyk::Pl } else { Jezyk::En };
        }
        if kontrolki::przycisk_motywu(ui, p, motyw_rect, self.ciemny) {
            let ctx = ui.ctx().clone();
            self.ustaw_motyw(&ctx, !self.ciemny);
        }
    }

    /// Karta gry: ekran 160×144 × powiększenie w ramce, etykietki pod ekranem, licznik klatek (`utworz_karte_gry`).
    #[allow(clippy::too_many_lines)] // ekran, komunikat braku danych lub pobierania i etykietki pod ekranem
    fn karta_gry(&mut self, ui: &mut Ui, p: &Paleta) {
        let t = self.t();
        let skala = f32::from(self.powiekszenie);
        let (ramka, pod) = RAMKA_EKRANU;
        let ekran = vec2(160.0 * skala, 144.0 * skala);
        let (wiersz, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), ekran.y + 2.0 * ramka + pod),
            Sense::hover(),
        );
        let obudowa = Rect::from_min_size(
            pos2(wiersz.center().x - ekran.x / 2.0 - ramka, wiersz.min.y),
            ekran + vec2(2.0 * ramka, 2.0 * ramka),
        );
        let obraz = obudowa.shrink(ramka);
        let mut powrot = false;
        let malarz = ui.painter();
        malarz.rect_filled(obudowa, 0.0, zmieszaj(p.karta, p.tekst, 0.85));
        if self.osobne.otwarte() {
            malarz.rect_filled(obraz, 0.0, BIALY);
            powrot = crate::okno_gry::zamiast_ekranu(ui, obraz, &t.okno_gry);
        } else if self.gra.is_some() && self.tekstura.is_some() {
            self.ekran_gry(malarz, obraz, skala);
        } else {
            // Płótno gry ma białe tło (`bg="#ffffff"`, PyRed `app.py:855`) w obu motywach.
            malarz.rect_filled(obraz, 0.0, BIALY);
            if self.brak_danych() {
                // Brak danych pokered: zamiast „kliknij Odpal grę” — co zrobić albo stan pobierania (D61).
                let rozmiar = Czcionka::Opis.id().size;
                let pobrane;
                let blad;
                let linie: [&str; 2] = match self.pobieranie.as_deref() {
                    Some(p) if p.etap() == crate::pobieranie::Etap::Trwa => {
                        let mb = p.pobrane.load(Ordering::Relaxed) / 1024 / 1024;
                        pobrane = format!("{} {mb} MB", t.pobieranie);
                        [&pobrane, t.pobieranie_opis]
                    }
                    Some(p) => {
                        blad = p.blad.lock().ok().and_then(|b| b.clone()).unwrap_or_default();
                        [t.blad_pobierania, &blad]
                    }
                    None => t.brak_danych_opis,
                };
                for (kierunek, linia) in [-1.0, 1.0].into_iter().zip(linie) {
                    let przesuniecie = kierunek * rozmiar;
                    malarz.text(
                        obraz.center() + vec2(0.0, przesuniecie),
                        Align2::CENTER_CENTER,
                        linia,
                        Czcionka::Opis.id(),
                        motyw::JASNY.tekst_drugi,
                    );
                }
            } else {
                malarz.text(
                    obraz.center(),
                    Align2::CENTER_CENTER,
                    t.gra_nie_dziala,
                    Czcionka::Opis.id(),
                    motyw::JASNY.tekst_drugi,
                );
            }
        }
        let mut otworz_ustawienia = false;
        let mut otworz_edytor = false;
        let mut interakcja = false;
        let mut pobierz = false;
        let mut osobne_okno = false;
        let mozna_przeniesc =
            !self.osobne.otwarte() && crate::okno_gry::dostepne(self.gra.is_some(), self.brak_danych());
        let pokaz_pobierz = self.brak_danych()
            && self
                .pobieranie
                .as_deref()
                .is_none_or(|p| p.etap() == crate::pobieranie::Etap::Blad);
        przeplyw(ui, |ui| {
            if pokaz_pobierz {
                pobierz = kontrolki::etykietka(ui, p, t.pobierz_dane, Czcionka::Tekst, true).clicked();
            }
            if let Some(gra) = &self.gra {
                let w = &gra.wspolne;
                let pauza = w.pauza.load(Ordering::Relaxed);
                let (ikona, napis) = if pauza {
                    (Ikona::Graj, t.graj_dalej)
                } else {
                    (Ikona::Pauza, t.pauza)
                };
                if kontrolki::etykietka_z_ikona(ui, p, Some(ikona), napis, Czcionka::Tekst, false).clicked() {
                    w.pauza.store(!pauza, Ordering::Relaxed);
                }
                // #16, #18 i #17+ (`docs/DECYZJE-MENU.md`): prośba wykonywana przez grę, gdy gracz stoi na mapie.
                for (napis, prosba) in [
                    (t.dzika_walka, HostRequest::WildBattle),
                    (t.nastepny_dziki, HostRequest::NextGrass),
                ] {
                    if kontrolki::etykietka(ui, p, napis, Czcionka::Tekst, false).clicked()
                        && let Ok(mut p) = w.prosba.lock()
                    {
                        *p = Some(prosba);
                    }
                }
                // #17 Następna interakcja (ETAP R32): pierwszy krok kolejki „Następne kroki gry”.
                interakcja = kontrolki::etykietka(ui, p, t.kroki.nastepna_interakcja, Czcionka::Tekst, false)
                    .clicked();
                if kontrolki::etykietka(ui, p, t.nastepny_przeciwnik, Czcionka::Tekst, false).clicked()
                    && let Ok(mut p) = w.prosba.lock()
                {
                    *p = Some(HostRequest::NextTrainer);
                }
            }
            // #19 Podgląd save'ów (ETAP R31): także bez gry — źródło „Plik .sav…”.
            otworz_edytor = kontrolki::etykietka(ui, p, t.edytor.podglad, Czcionka::Tekst, false).clicked();
            // #10 Osobne okno (ETAP R35; PyRed `app.py:873` — przed Ustawieniami).
            osobne_okno = mozna_przeniesc
                && kontrolki::etykietka_z_ikona(
                    ui,
                    p,
                    Some(Ikona::OsobneOkno),
                    t.okno_gry.otworz,
                    Czcionka::Tekst,
                    false,
                )
                .clicked();
            otworz_ustawienia = kontrolki::etykietka_z_ikona(
                ui,
                p,
                Some(Ikona::Zebatka),
                t.ustawienia,
                Czcionka::Tekst,
                false,
            )
            .clicked();
        });
        if osobne_okno {
            self.osobne.otworz(self.gra.is_some(), self.brak_danych());
        }
        if powrot {
            self.zamknij_okno_gry(ui.ctx());
        }
        if otworz_ustawienia {
            self.ustawienia = true;
        }
        if otworz_edytor {
            self.edytor.otworz(self.gra.as_ref());
        }
        if interakcja {
            match self.kolejka.pierwszy() {
                Some(n) => {
                    let ctx = ui.ctx().clone();
                    self.wykonaj_krok(&ctx, n, true);
                }
                None => self.loguj(t.kroki.koniec.to_owned()),
            }
        }
        if pobierz {
            let ctx = ui.ctx().clone();
            self.pobierz_dane(&ctx);
        }
        // #13 Nakładka debugowania (PyRed `app.py:886`: `PoleWyboru` w wierszu pod ekranem, `pady=(12, 0)`).
        odstep(ui, motyw::HUD_NAKLADKI.1);
        if kontrolki::pole_wyboru_z_opisem(ui, p, t.nakladka.pole, self.nakladka).clicked() {
            self.nakladka = !self.nakladka;
        }
        if self.nakladka {
            crate::nakladka::legenda(ui, p, &t.nakladka);
            if self.gra.is_some()
                && let Some(dane) = &self.dane_nakladki
            {
                odstep(ui, motyw::HUD_NAKLADKI.0);
                let linie = crate::nakladka::linie_hud(&t.nakladka, &dane.hud).join("\n");
                akapit(ui, &linie, Czcionka::KodMaly, p.tekst_drugi);
            }
        }
        if let Some(gra) = &self.gra {
            odstep(ui, 8.0);
            let klatki = gra.wspolne.klatki.load(Ordering::Relaxed);
            akapit(
                ui,
                &format!("{klatki} {}", t.klatki),
                Czcionka::KodMaly,
                p.tekst_drugi,
            );
        }
    }

    /// Ekran gry w prostokącie `obraz` (okno główne albo osobne okno #10): ostatnia klatka i nakładka F1.
    fn ekran_gry(&self, malarz: &egui::Painter, obraz: Rect, skala: f32) {
        let Some(tekstura) = &self.tekstura else {
            malarz.rect_filled(obraz, 0.0, BIALY);
            return;
        };
        malarz.image(
            tekstura.id(),
            obraz,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        if self.nakladka
            && let Some(dane) = &self.dane_nakladki
        {
            crate::nakladka::rysuj(&malarz.with_clip_rect(obraz), obraz, skala, dane);
        }
    }

    /// Konsola gry (#23): monospace, linie wyróżnione jak `tag_linii` w PyRed, przewijanie do dołu.
    fn karta_konsoli(&self, ui: &mut Ui, p: &Paleta) {
        let t = self.t();
        let linie = match &self.gra {
            Some(gra) => gra
                .wspolne
                .konsola
                .lock()
                .map_or_else(|_| Vec::new(), |l| l.clone()),
            None => self.konsola.clone(),
        };
        let wys = ui.available_height();
        egui::ScrollArea::vertical()
            .id_salt("konsola")
            .max_height(wys)
            .auto_shrink(false)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                // `padx=12, pady=8` pola tekstu tkintera; `spacing1=2, spacing3=2`.
                odstep(ui, 8.0);
                let szer = (ui.available_width() - 24.0).max(1.0);
                let wiersz = |ui: &mut Ui, tekst: &str, kolor: Color32| {
                    let galeria = ui
                        .painter()
                        .layout(tekst.to_owned(), Czcionka::Kod.id(), kolor, szer);
                    let (rect, _) = ui.allocate_exact_size(
                        vec2(ui.available_width(), galeria.size().y + 4.0),
                        Sense::hover(),
                    );
                    ui.painter()
                        .galley(pos2(rect.min.x + 12.0, rect.min.y + 2.0), galeria, kolor);
                };
                if linie.is_empty() {
                    wiersz(ui, t.pusta_konsola, p.tekst_drugi);
                }
                for linia in &linie {
                    wiersz(ui, linia, kolor_linii(p, linia));
                }
                odstep(ui, 8.0);
            });
    }

    /// Kolejka „Następne kroki gry” (#11 + #20, ETAP R32) jak karta teleportów PyRed (`wypelnij_teleporty`): następne
    /// kroki (pierwszy aktywny), pod nimi „Wykonane:” z ostatnimi krokami i „od nowa”.
    fn karta_krokow(&mut self, ui: &mut Ui, p: &Paleta) {
        let t = self.t();
        let mut klik: Option<(usize, bool)> = None;
        let mut od_nowa = false;
        let nastepne = self.kolejka.nastepne(crate::kroki::NASTEPNE);
        przeplyw(ui, |ui| {
            if nastepne.is_empty() {
                akapit(ui, t.kroki.koniec, Czcionka::Opis, p.tekst_drugi);
            }
            for (i, &n) in nastepne.iter().enumerate() {
                let nazwa = t.kroki.nazwy.get(n).copied().unwrap_or("?");
                let dziala = rustred_core::story::STORY_STEPS.get(n).is_some_and(|s| s.works);
                let napis = if dziala {
                    format!("{}. {nazwa}", n + 1)
                } else {
                    format!("{}. {nazwa} ({})", n + 1, t.kroki.nie_dziala)
                };
                if kontrolki::etykietka(ui, p, &napis, Czcionka::Tekst, i == 0).clicked() {
                    klik = Some((n, true));
                }
            }
        });
        if self.kolejka.ma_wykonane() {
            odstep(ui, KARTA_KROKOW.1);
            przeplyw_z_wierszem(ui, KARTA_KROKOW.2, |ui| {
                akapit_w_rzedzie(ui, t.kroki.wykonane, p);
                for &n in self.kolejka.ostatnie_wykonane(crate::kroki::OSTATNIE_WYKONANE) {
                    let nazwa = t.kroki.nazwy.get(n).copied().unwrap_or("?");
                    if kontrolki::etykietka(ui, p, nazwa, Czcionka::Maly, false).clicked() {
                        klik = Some((n, false));
                    }
                }
                od_nowa = kontrolki::etykietka(ui, p, t.kroki.od_nowa, Czcionka::Maly, false).clicked();
            });
        }
        if let Some((n, do_wykonanych)) = klik {
            let ctx = ui.ctx().clone();
            self.wykonaj_krok(&ctx, n, do_wykonanych);
        }
        if od_nowa {
            self.kolejka.od_nowa();
            self.zapisz_kolejke();
        }
    }

    /// LOKACJE (#21): wyszukiwarka i lista z grupami jak w PyRed (`utworz_liste_lokacji`, `wypelnij_lokacje`).
    fn karta_lokacji(
        &mut self,
        ui: &mut Ui,
        p: &Paleta,
        lokacje: &[Location],
        wiersze: &[WierszLokacji<'_>],
    ) {
        let t = self.t();
        kontrolki::pole_tekstowe(ui, p, &mut self.szukaj, t.szukaj);
        odstep(ui, 4.0);
        let Some(gra) = &self.gra else {
            akapit(ui, t.lokacje_po_starcie, Czcionka::KodMaly, p.tekst_drugi);
            return;
        };
        let obecna = self.stan.as_ref().map(|s| s.mapa.clone());
        let mut liczba_w_grupie = std::collections::HashMap::<&str, usize>::new();
        for lok in lokacje.iter().filter(|l| l.depth > 0) {
            *liczba_w_grupie.entry(lok.group.as_str()).or_default() += 1;
        }
        let jezyk = self.jezyk;
        let mut wybor = None;
        let wys = ui.available_height();
        egui::ScrollArea::vertical()
            .id_salt("lokacje")
            .max_height(wys)
            .auto_shrink(false)
            .show(ui, |ui| {
                if wiersze.is_empty() {
                    akapit(ui, t.brak_lokacji, Czcionka::KodMaly, p.tekst_drugi);
                }
                let mut inne_wypisane = false;
                for w in wiersze {
                    let lok = w.lokacja;
                    if lok.group.is_empty() && !inne_wypisane {
                        inne_wypisane = true;
                        wiersz_listy(
                            ui,
                            p,
                            tekst_job(&[(t.inne, Czcionka::Pozycja, p.tekst)]),
                            10.0,
                            false,
                            false,
                        );
                    }
                    let teraz = obecna.as_deref() == Some(lok.label.as_str());
                    let mut czesci: Vec<(String, Czcionka, Color32)> = Vec::new();
                    if lok.depth == 0 {
                        czesci.push(("▸ ".into(), Czcionka::PozycjaZwykla, p.akcent_mocny));
                        czesci.push((nazwa_mapy(&lok.label), Czcionka::Pozycja, p.tekst));
                        let n = liczba_w_grupie.get(lok.label.as_str()).copied().unwrap_or(0);
                        czesci.push((
                            format!("   {}", jezyk.miejsca(n)),
                            Czcionka::KodMaly,
                            p.tekst_drugi,
                        ));
                    } else {
                        czesci.push((
                            "      ".repeat(usize::from(lok.depth)),
                            Czcionka::PozycjaZwykla,
                            p.tekst,
                        ));
                        czesci.push(("› ".into(), Czcionka::PozycjaZwykla, p.akcent_mocny));
                        czesci.push((nazwa_mapy(&lok.label), Czcionka::PozycjaZwykla, p.tekst));
                        if let Some(warp) = lok.warp {
                            czesci.push((format!("   warp {warp}"), Czcionka::KodMaly, p.tekst_drugi));
                        }
                    }
                    if teraz {
                        czesci.push((format!("   {}", t.teraz), Czcionka::KodMaly, p.akcent));
                    }
                    let odwolania: Vec<(&str, Czcionka, Color32)> =
                        czesci.iter().map(|(s, c, k)| (s.as_str(), *c, *k)).collect();
                    let odstep_gory = if lok.depth == 0 { 10.0 } else { 3.0 };
                    if wiersz_listy(ui, p, tekst_job(&odwolania), odstep_gory, teraz, true) {
                        wybor = Some(w.indeks);
                    }
                }
            });
        if let Some(indeks) = wybor
            && let Ok(mut teleport) = gra.wspolne.teleport.lock()
        {
            *teleport = Some(indeks);
        }
    }

    // -----------------------------------------------------------------------------------------------------------
    // Okna Ustawień i „O projekcie” (osobne okna systemowe jak w PyRed)
    // -----------------------------------------------------------------------------------------------------------

    /// Osobne okno gry #10 (ETAP R35): ekran tej samej gry, jej klawiatura i etykietka powrotu; zamknięcie okna też
    /// jest powrotem.
    fn okno_gry(&mut self, ctx: &egui::Context) {
        if !self.osobne.otwarte() {
            return;
        }
        let t = self.t();
        let skala = f32::from(self.powiekszenie);
        let budowa = crate::okno_gry::budowa(&t.okno_gry, skala);
        let powrot = ctx.show_viewport_immediate(crate::okno_gry::identyfikator(), budowa, |ui, klasa| {
            self.osobne.narysowane(klasa);
            self.klawiatura(ui.ctx());
            self.skroty(ui.ctx());
            let p = *self.paleta();
            if klasa == egui::ViewportClass::EmbeddedWindow {
                ui.set_min_size(crate::okno_gry::rozmiar(skala));
            }
            let okno = ui.max_rect();
            ui.painter().rect_filled(okno, 0.0, p.tlo);
            let obudowa = crate::okno_gry::obudowa(okno, skala);
            ui.painter()
                .rect_filled(obudowa, 0.0, zmieszaj(p.karta, p.tekst, 0.85));
            self.ekran_gry(ui.painter(), obudowa.shrink(RAMKA_EKRANU.0), skala);
            let srodek = pos2(okno.center().x, f32::midpoint(obudowa.max.y, okno.max.y));
            crate::okno_gry::etykietka_powrotu(ui, &p, &t.okno_gry, srodek)
                || ui.input(|i| i.viewport().close_requested())
        });
        if powrot {
            self.zamknij_okno_gry(ctx);
        }
        #[cfg(feature = "zrzuty")]
        if let Some(plan) = &mut self.zrzut {
            plan.krok(ctx, crate::zrzuty::Cel::Gra, self.klatki_okna);
        }
    }

    /// Powrót ekranu gry do okna głównego, które wychodzi na wierzch (także zminimalizowane).
    fn zamknij_okno_gry(&mut self, ctx: &egui::Context) {
        self.osobne.zamknij();
        ctx.send_viewport_cmd_to(ViewportId::ROOT, egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd_to(ViewportId::ROOT, egui::ViewportCommand::Focus);
        ctx.request_repaint_of(ViewportId::ROOT);
    }

    /// Okno Ustawień (`settings_window.py`): tytuł, karta z wyborami, stopka ze skrótem.
    fn okno_ustawien(&mut self, ctx: &egui::Context) {
        if !self.ustawienia {
            return;
        }
        let t = self.t();
        let budowa = ViewportBuilder::default()
            .with_title(t.ustawienia_tytul)
            .with_inner_size(OKNO_USTAWIEN)
            .with_resizable(false);
        ctx.show_viewport_immediate(ViewportId::from_hash_of("ustawienia"), budowa, |ui, klasa| {
            let p = *self.paleta();
            if klasa == egui::ViewportClass::EmbeddedWindow {
                ui.set_min_size(vec2(OKNO_USTAWIEN[0], OKNO_USTAWIEN[1]));
            }
            ui.painter().rect_filled(ui.max_rect(), 0.0, p.tlo);
            if ui.input(|i| i.viewport().close_requested() || i.key_pressed(egui::Key::Escape)) {
                self.ustawienia = false;
            }
            // `tresc.pack(padx=16, pady=12)`; etykiety `padx=10`; karta na całą szerokość.
            let r = ui.max_rect();
            let kolumna = Rect::from_min_max(
                pos2(r.min.x + 26.0, r.min.y + 12.0),
                pos2(r.max.x - 26.0, r.max.y),
            );
            ui.scope_builder(UiBuilder::new().max_rect(kolumna), |ui| {
                let wys = wysokosc_wiersza(ui, Czcionka::Tytul);
                let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), wys), Sense::hover());
                ui.painter().text(
                    pos2(rect.min.x + WCIECIE_ETYKIETY, rect.center().y),
                    Align2::LEFT_CENTER,
                    t.ustawienia_tytul,
                    Czcionka::Tytul.id(),
                    p.tekst,
                );
                karta(ui, &p, ODSTEP_KARTY_USTAWIEN, None, |ui| {
                    let mut predkosc = self.predkosc;
                    wiersz_wyboru(ui, &p, t.predkosc, &[1, 2, 4], &mut predkosc);
                    self.predkosc = predkosc;
                    if let Some(gra) = &self.gra {
                        gra.wspolne.predkosc.store(self.predkosc, Ordering::Relaxed);
                    }
                    let mut zoom = self.powiekszenie;
                    wiersz_wyboru(ui, &p, t.powiekszenie, &[1, 2, 3, 4], &mut zoom);
                    self.powiekszenie = zoom;
                    // #25 Jakość PAIN / BEST (PyRed `settings_window.py:15`, „OG / BEST”).
                    let mut jakosc = Some(self.jakosc);
                    wiersz_opcji(
                        ui,
                        &p,
                        t.jakosc,
                        &[("PAIN", Jakosc::Pain), ("BEST", Jakosc::Best)],
                        &mut jakosc,
                    );
                    self.jakosc = jakosc.unwrap_or(self.jakosc);
                    // Tryb PAIN | PORSCHE jest w oknie głównym pod opisem; tu przyspieszacze osobno (#24, #27–#29).
                    let wl_wyl = [(t.wyl, false), (t.wl, true)];
                    let mut nowe = self.porsche;
                    for (opis, pole) in [
                        (t.szybki_tekst, &mut nowe.szybki_tekst),
                        (t.szybkie_walki, &mut nowe.szybkie_walki),
                    ] {
                        let mut wartosc = Some(*pole);
                        wiersz_opcji(ui, &p, opis, &wl_wyl, &mut wartosc);
                        *pole = wartosc.unwrap_or(*pole);
                    }
                    wiersz_wyboru(ui, &p, t.animacje, &[1, 2, 4], &mut nowe.animacje);
                    let mut a = Some(nowe.a_pomija);
                    wiersz_opcji(ui, &p, t.a_pomija, &wl_wyl, &mut a);
                    nowe.a_pomija = a.unwrap_or(nowe.a_pomija);
                    if nowe != self.porsche {
                        self.porsche = nowe;
                        self.przekaz_porsche();
                    }
                });
                akapit(ui, t.skrot_ustawien, Czcionka::Opis, p.tekst_drugi);
            });
            #[cfg(feature = "zrzuty")]
            if let Some(plan) = &mut self.zrzut {
                plan.krok(ui.ctx(), crate::zrzuty::Cel::Ustawienia, self.klatki_okna);
            }
        });
    }

    /// Okno edytora save'ów #19 (ETAP R31).
    fn okno_edytora(&mut self, ctx: &egui::Context) {
        let p = *self.paleta();
        let t = self.t();
        let budzik = ctx.clone();
        #[cfg(feature = "zrzuty")]
        self.edytor.przyklad_krok();
        self.edytor
            .pokaz(ctx, &p, t, self.gra.as_ref(), move || budzik.request_repaint());
        #[cfg(feature = "zrzuty")]
        if let Some(plan) = &mut self.zrzut
            && self.edytor.gotowy()
        {
            plan.krok(ctx, crate::zrzuty::Cel::Edytor, self.klatki_okna);
        }
    }

    /// Walkthrough #4 (ETAP R33): warunki kroków z gry (zawsze), okno i teleport przez kolejkę kroków.
    fn okno_walkthrough(&mut self, ctx: &egui::Context) {
        let p = *self.paleta();
        let t = self.t();
        let blad_obserwacji = self.walkthrough.obserwuj(self.gra.as_ref());
        let (teleport, blad_okna) = self.walkthrough.pokaz(ctx, &p, t);
        for blad in [blad_obserwacji, blad_okna].into_iter().flatten() {
            self.loguj(format!("{}{blad}", t.walkthrough.blad_pliku));
        }
        if let Some(n) = teleport {
            self.wykonaj_krok(ctx, n, false);
        }
        #[cfg(feature = "zrzuty")]
        if let Some(plan) = &mut self.zrzut {
            plan.krok(ctx, crate::zrzuty::Cel::Walkthrough, self.klatki_okna);
        }
    }

    /// Okno wyboru zapisu #3 (ETAP R33, D98): wybrany plik trafia do wątku gry.
    fn okno_wczytywania(&mut self, ctx: &egui::Context) {
        let p = *self.paleta();
        let t = self.t();
        if let Some(plik) = self
            .wybor_zapisu
            .pokaz(ctx, &p, t, self.gra.as_ref(), self.liczba_map)
            && let Some(gra) = &self.gra
            && let Ok(mut w) = gra.wspolne.wczytaj.lock()
        {
            *w = Some(plik);
        }
        #[cfg(feature = "zrzuty")]
        if let Some(plan) = &mut self.zrzut {
            plan.krok(ctx, crate::zrzuty::Cel::Wczytaj, self.klatki_okna);
        }
    }

    /// Okno „O projekcie” jak `messagebox.showinfo` PyRed: logo, pogrubiony tekst z `\n` × 7 i „PainPorsche”, OK.
    fn okno_o_projekcie(&mut self, ctx: &egui::Context) {
        if !self.o_projekcie {
            return;
        }
        let t = self.t();
        let logo_lokalne = self.logo_lokalne.clone();
        let budowa = ViewportBuilder::default()
            .with_title(t.o_projekcie)
            .with_inner_size(OKNO_O_PROJEKCIE)
            .with_resizable(false)
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false);
        ctx.show_viewport_immediate(ViewportId::from_hash_of("o_projekcie"), budowa, |ui, klasa| {
            let p = *self.paleta();
            let osadzone = klasa == egui::ViewportClass::EmbeddedWindow;
            let r = if osadzone {
                Rect::from_min_size(ui.max_rect().min, vec2(OKNO_O_PROJEKCIE[0], OKNO_O_PROJEKCIE[1]))
            } else {
                ui.max_rect()
            };
            ui.painter().rect_filled(r, 0.0, p.tlo);
            // Treść jak w PyRed: f"{NAZWA} {WERSJA}\n\n{opis}" + "\n" * 7 + AUTOR.
            let tresc = format!(
                "RustRed v{}\n\n{}{}PainPorsche",
                env!("CARGO_PKG_VERSION"),
                t.opis,
                "\n".repeat(7)
            );
            let szer = r.width() - 40.0;
            let mut job = LayoutJob::simple(tresc, Czcionka::TekstPogrubiony.id(), p.tekst, szer);
            job.halign = egui::Align::Center;
            let galeria = ui.ctx().fonts_mut(|f| f.layout_job(job));
            let logo = Rect::from_min_size(
                pos2(r.center().x - 32.0, r.min.y + 28.0),
                vec2(64.0, 64.0 * 92.0 / 72.0),
            );
            rysuj_logo(
                ui.painter(),
                logo_lokalne.as_ref(),
                logo,
                motyw::LOGO_OBRAZ_O_PROJEKCIE,
                &p,
            );
            let y_tekstu = logo.max.y + 16.0;
            let wys_tekstu = galeria.size().y;
            ui.painter()
                .galley(pos2(r.center().x, y_tekstu), galeria, p.tekst);
            let przycisk = Rect::from_min_size(
                pos2(r.min.x + 20.0, y_tekstu + wys_tekstu + 20.0),
                vec2(szer, 28.0),
            );
            rysunek::gradient_poziomy(ui.painter(), przycisk, 8.0, p.akcent_mocny, p.akcent);
            ui.painter().text(
                przycisk.center(),
                Align2::CENTER_CENTER,
                t.ok,
                Czcionka::TekstPogrubiony.id(),
                BIALY,
            );
            let ok = ui
                .interact(przycisk, ui.make_persistent_id("ok"), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked();
            let wysokosc = przycisk.max.y + 20.0 - r.min.y;
            if osadzone {
                ui.allocate_rect(
                    Rect::from_min_size(r.min, vec2(r.width(), wysokosc)),
                    Sense::hover(),
                );
            } else if (wysokosc - r.height()).abs() > 1.0 {
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(r.width(), wysokosc)));
            }
            let zamknij = ui.input(|i| {
                i.viewport().close_requested()
                    || i.key_pressed(egui::Key::Escape)
                    || i.key_pressed(egui::Key::Enter)
            });
            if ok || zamknij {
                self.o_projekcie = false;
            }
            #[cfg(feature = "zrzuty")]
            if let Some(plan) = &mut self.zrzut {
                plan.krok(ui.ctx(), crate::zrzuty::Cel::OProjekcie, self.klatki_okna);
            }
        });
    }
}

impl eframe::App for Okno {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.klatki_okna = self.klatki_okna.saturating_add(1);
        self.dopasuj_rozmiar(&ctx);
        if !self.osobne.otwarte() {
            self.klawiatura(&ctx);
        }
        self.odbierz_klatke(&ctx);
        self.sprawdz_pobieranie(&ctx);
        self.skroty(&ctx);
        egui::Panel::left("panel_boczny")
            .resizable(false)
            .exact_size(SZEROKOSC_PANELU)
            .show_separator_line(false)
            .frame(egui::Frame::NONE)
            .show(ui, |ui| self.panel_boczny(ui));
        egui::CentralPanel::no_frame().show(ui, |ui| self.obszar_glowny(ui));
        self.okno_gry(&ctx);
        self.okno_ustawien(&ctx);
        self.okno_o_projekcie(&ctx);
        self.okno_edytora(&ctx);
        self.okno_walkthrough(&ctx);
        self.okno_wczytywania(&ctx);
        self.zapamietaj_ustawienia();
        #[cfg(feature = "zrzuty")]
        self.zrzut_teleport();
        #[cfg(feature = "zrzuty")]
        if let Some(plan) = &mut self.zrzut {
            plan.krok(&ctx, crate::zrzuty::Cel::Glowne, self.klatki_okna);
            ctx.request_repaint();
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.zapamietaj_ustawienia();
        self.zatrzymaj();
    }
}

/// Komunikat konsoli po odczycie pliku ustawień.
#[derive(Debug)]
enum Komunikat {
    /// Liczba pominiętych linii (wartości domyślne).
    Pominiete(usize),
    /// Plik nieczytelny (cały pominięty).
    Blad(String),
}

/// Ustawienia przy starcie okna (R30): z pliku po walidacji albo domyślne; komunikat, gdy coś pominięto.
fn wczytaj_ustawienia(sciezka: Option<&std::path::Path>) -> (Ustawienia, Option<Komunikat>) {
    let Some(sciezka) = sciezka else {
        return (Ustawienia::default(), None);
    };
    match crate::ustawienia::wczytaj(sciezka) {
        Ok(odczyt) if odczyt.pominiete == 0 => (odczyt.ustawienia, None),
        Ok(odczyt) => (odczyt.ustawienia, Some(Komunikat::Pominiete(odczyt.pominiete))),
        Err(blad) => (Ustawienia::default(), Some(Komunikat::Blad(blad))),
    }
}

/// Kolor tła panelu w wierszu `y` (`kolor_tla`): gradient nagłówka, potem przejście do `panel_gora`.
fn kolor_tla_panelu(p: &Paleta, y: f32, wysokosc: f32) -> Color32 {
    if y < WYSOKOSC_NAGLOWKA_PANELU {
        return rysunek::kolor_naglowka(p, y);
    }
    let (krycie_gora, krycie_dol) = p.krycie_dolu_panelu;
    let gora = zmieszaj(p.panel_gora, p.panel_dol, krycie_gora);
    let dol = zmieszaj(p.panel_gora, p.panel_gora, krycie_dol);
    zmieszaj(
        gora,
        dol,
        f64::from((y - WYSOKOSC_NAGLOWKA_PANELU) / (wysokosc - WYSOKOSC_NAGLOWKA_PANELU).max(1.0)),
    )
}

/// Pozycja menu panelu bocznego (przyciski #1, #2, #3, #5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pozycja {
    /// #1 Odpal grę.
    Odpal,
    /// #2 Zapisz grę.
    Zapisz,
    /// #3 Wczytaj grę.
    Wczytaj,
    /// #4 Walkthrough (ETAP R33).
    Walkthrough,
    /// #5 Zatrzymaj grę.
    Zatrzymaj,
}

/// Pozycja menu panelu (`rysuj_pozycje_menu`): bąbel z ikoną, tytuł, opis, chevron; aktywna = różowy gradient.
fn pozycja_menu(
    ui: &Ui,
    p: &Paleta,
    lewy_gorny: egui::Pos2,
    (ikona, tytul, opis): (Ikona, &str, &str),
    aktywna: bool,
    tlo: &dyn Fn(f32) -> Color32,
) -> bool {
    let (wys, _, promien) = POZYCJA_MENU;
    let (x0, y) = (lewy_gorny.x + BOK_PANELU, lewy_gorny.y);
    let x1 = lewy_gorny.x + SZEROKOSC_PANELU - BOK_PANELU;
    let rect = Rect::from_min_max(pos2(x0, y), pos2(x1, y + wys));
    let odp = ui
        .interact(rect, ui.make_persistent_id(("pozycja", tytul)), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let spoczynek = tlo(y + 28.0);
    let malarz = ui.painter();
    let (babelek, kolor_ikony, kolor_tytulu, kolor_opisu, kolor_strzalki) = if aktywna {
        rysunek::cien(
            malarz,
            rect,
            promien,
            Cien {
                tlo: spoczynek,
                kolor: p.akcent_mocny,
                krycie: 0.30,
                rozmycie: 8.0,
                przesuniecie: 4.0,
            },
        );
        rysunek::gradient_poziomy(malarz, rect, promien, p.akcent_mocny, p.akcent);
        (
            zmieszaj(p.akcent_mocny, BIALY, 0.25),
            BIALY,
            BIALY,
            zmieszaj(p.akcent, BIALY, 0.85),
            zmieszaj(p.akcent, BIALY, 0.9),
        )
    } else {
        let kolor = if odp.hovered() {
            zmieszaj(spoczynek, BIALY, p.krycie_najechania)
        } else {
            spoczynek
        };
        rysunek::prostokat(malarz, rect, promien, kolor);
        (
            p.akcent_tlo,
            p.akcent_mocny,
            p.tekst,
            p.tekst_drugi,
            zmieszaj(spoczynek, p.tekst_drugi, 0.6),
        )
    };
    rysunek::prostokat(
        malarz,
        Rect::from_min_max(pos2(x0 + 12.0, y + 10.0), pos2(x0 + 48.0, y + 46.0)),
        10.0,
        babelek,
    );
    rysunek::ikona(
        malarz,
        ikona,
        pos2(x0 + 30.0, y + 28.0),
        16.0,
        kolor_ikony,
        babelek,
    );
    malarz.text(
        pos2(x0 + 60.0, y + 20.0),
        Align2::LEFT_CENTER,
        tytul,
        Czcionka::Pozycja.id(),
        kolor_tytulu,
    );
    malarz.text(
        pos2(x0 + 60.0, y + 38.0),
        Align2::LEFT_CENTER,
        opis,
        Czcionka::Maly.id(),
        kolor_opisu,
    );
    rysunek::ikona(
        malarz,
        Ikona::Strzalka,
        pos2(x1 - 18.0, y + 28.0),
        11.0,
        kolor_strzalki,
        spoczynek,
    );
    odp.clicked()
}

/// Pozycja dolna panelu (`rysuj_przycisk_informacji`): ikona, tekst, rozjaśnienie przy najechaniu.
fn pozycja_dolna(
    ui: &Ui,
    p: &Paleta,
    lewy_gorny: egui::Pos2,
    ikona: Ikona,
    tekst: &str,
    tlo: &dyn Fn(f32) -> Color32,
) -> bool {
    let (wys, promien) = POZYCJA_DOLNA;
    let (x0, y) = (lewy_gorny.x + BOK_PANELU, lewy_gorny.y);
    let rect = Rect::from_min_max(
        pos2(x0, y),
        pos2(lewy_gorny.x + SZEROKOSC_PANELU - BOK_PANELU, y + wys),
    );
    let odp = ui
        .interact(rect, ui.make_persistent_id(("dolna", tekst)), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let spoczynek = tlo(y + 18.0);
    let kolor = if odp.hovered() {
        zmieszaj(spoczynek, BIALY, p.krycie_najechania)
    } else {
        spoczynek
    };
    let malarz = ui.painter();
    rysunek::prostokat(malarz, rect, promien, kolor);
    rysunek::ikona(
        malarz,
        ikona,
        pos2(x0 + 30.0, y + 18.0),
        17.0,
        p.tekst_drugi,
        kolor,
    );
    malarz.text(
        pos2(x0 + 60.0, y + 18.0),
        Align2::LEFT_CENTER,
        tekst,
        Czcionka::PozycjaZwykla.id(),
        p.tekst,
    );
    odp.clicked()
}

/// Wiersz wyboru w Ustawieniach (`WYBORY` w `settings_window.py`): opis + etykietki z opcjami „N×”.
fn wiersz_wyboru(ui: &mut Ui, p: &Paleta, opis: &str, opcje: &[u8], wartosc: &mut u8) {
    odstep(ui, 10.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
        let szer = kontrolki::szerokosc(ui, opis, Czcionka::Opis) + 2.0 * WCIECIE_ETYKIETY + 2.0;
        let (rect, _) = ui.allocate_exact_size(vec2(szer, motyw::ETYKIETKA.1), Sense::hover());
        ui.painter().text(
            pos2(rect.min.x + WCIECIE_ETYKIETY, rect.center().y),
            Align2::LEFT_CENTER,
            opis,
            Czcionka::Opis.id(),
            p.tekst_drugi,
        );
        for &opcja in opcje {
            if etykietka(ui, p, &format!("{opcja}×"), Czcionka::Tekst, *wartosc == opcja).clicked() {
                *wartosc = opcja;
            }
        }
    });
}

/// Wiersz z opisem i etykietkami opcji (tryb PAIN | PORSCHE, przyspieszacze): zaznaczona ta, której wartość
/// równa się `wartosc`.
fn wiersz_opcji<T: Copy + PartialEq>(
    ui: &mut Ui,
    p: &Paleta,
    opis: &str,
    opcje: &[(&str, T)],
    wartosc: &mut Option<T>,
) {
    odstep(ui, 10.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
        let szer = kontrolki::szerokosc(ui, opis, Czcionka::Opis) + 2.0 * WCIECIE_ETYKIETY + 2.0;
        let (rect, _) = ui.allocate_exact_size(vec2(szer, motyw::ETYKIETKA.1), Sense::hover());
        ui.painter().text(
            pos2(rect.min.x + WCIECIE_ETYKIETY, rect.center().y),
            Align2::LEFT_CENTER,
            opis,
            Czcionka::Opis.id(),
            p.tekst_drugi,
        );
        for &(nazwa, opcja) in opcje {
            if etykietka(ui, p, nazwa, Czcionka::Tekst, *wartosc == Some(opcja)).clicked() {
                *wartosc = Some(opcja);
            }
        }
    });
}

/// Wiersz listy LOKACJI: tło przy najechaniu (`akcent_tlo`) i dla bieżącej mapy; zwraca kliknięcie.
fn wiersz_listy(
    ui: &mut Ui,
    p: &Paleta,
    job: LayoutJob,
    odstep_gory: f32,
    aktualna: bool,
    klikalny: bool,
) -> bool {
    let galeria = ui.ctx().fonts_mut(|f| f.layout_job(job));
    let wys = galeria.size().y + odstep_gory + 3.0;
    let zmysl = if klikalny { Sense::click() } else { Sense::hover() };
    let (rect, odp) = ui.allocate_exact_size(vec2(ui.available_width(), wys), zmysl);
    let tlo = Rect::from_min_max(pos2(rect.min.x, rect.min.y + odstep_gory), rect.max);
    if klikalny && odp.hovered() {
        ui.painter().rect_filled(tlo, 0.0, p.akcent_tlo);
    } else if aktualna {
        ui.painter()
            .rect_filled(tlo, 0.0, zmieszaj(p.karta, p.akcent_tlo, 0.6));
    }
    ui.painter()
        .galley(pos2(rect.min.x + 6.0, rect.min.y + odstep_gory), galeria, p.tekst);
    klikalny && odp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// Tekst z fragmentów w różnych czcionkach i kolorach.
fn tekst_job(czesci: &[(&str, Czcionka, Color32)]) -> LayoutJob {
    let mut job = LayoutJob::default();
    for &(tekst, czcionka, kolor) in czesci {
        job.append(tekst, 0.0, egui::TextFormat::simple(czcionka.id(), kolor));
    }
    job
}

/// Widoczny wiersz listy LOKACJI.
struct WierszLokacji<'a> {
    /// Indeks w pełnej liście (do teleportu).
    indeks: usize,
    /// Lokacja.
    lokacja: &'a Location,
    /// Czy pasuje do wyszukiwania (nagłówki grup mogą być widoczne bez dopasowania).
    pasuje: bool,
}

/// Krótki opis w rzędzie etykietek (PyRed `etykieta(…, "opis", tekst_drugi)` w `Przeplyw`).
fn akapit_w_rzedzie(ui: &mut Ui, tekst: &str, p: &Paleta) {
    ui.label(
        egui::RichText::new(tekst)
            .font(Czcionka::Opis.id())
            .color(p.tekst_drugi),
    );
}

/// Wiersze do pokazania: pasujące miejsca razem z nagłówkiem ich mapy zewnętrznej (PyRed `wypelnij_lokacje`).
fn wiersze_lokacji<'a>(lokacje: &'a [Location], szukaj: &str) -> Vec<WierszLokacji<'a>> {
    let fraza = szukaj.trim().to_lowercase();
    let pasuje = |l: &Location| {
        fraza.is_empty()
            || [&l.label, &nazwa_mapy(&l.label), &l.group, &nazwa_mapy(&l.group)]
                .iter()
                .any(|s| s.to_lowercase().contains(&fraza))
    };
    let grupy: std::collections::HashSet<&str> = lokacje
        .iter()
        .filter(|l| pasuje(l))
        .map(|l| l.group.as_str())
        .collect();
    lokacje
        .iter()
        .enumerate()
        .filter_map(|(indeks, l)| {
            let dopasowana = pasuje(l);
            (dopasowana || (l.depth == 0 && grupy.contains(l.label.as_str()))).then_some(WierszLokacji {
                indeks,
                lokacja: l,
                pasuje: dopasowana,
            })
        })
        .collect()
}

/// Kolor linii konsoli (`tag_linii` w PyRed): zdarzenia w akcencie, pozostałe zwykłym tekstem.
fn kolor_linii(p: &Paleta, linia: &str) -> Color32 {
    if ["▶", "■", "[WARP]", "[A]", "[MAP]", "[TELEPORT]"]
        .iter()
        .any(|z| linia.starts_with(z))
    {
        p.akcent
    } else if ["hJoy5", "START MENU", "OVERWORLD"]
        .iter()
        .any(|z| linia.starts_with(z))
    {
        p.tekst_drugi
    } else {
        p.tekst
    }
}

/// Nazwa do wyświetlenia z etykiety mapy: `PalletTown` → `Pallet Town`, `RedsHouse1F` → `Reds House 1F`.
pub(crate) fn nazwa_mapy(etykieta: &str) -> String {
    let mut wynik = String::with_capacity(etykieta.len() + 4);
    let mut poprzedni: Option<char> = None;
    for znak in etykieta.chars() {
        if poprzedni.is_some_and(|p| p.is_lowercase() && (znak.is_uppercase() || znak.is_ascii_digit())) {
            wynik.push(' ');
        }
        wynik.push(znak);
        poprzedni = Some(znak);
    }
    wynik
}

/// Logo: lokalny obrazek (kwadrat `bok` na środku miejsca konsoli) albo konsola rysowana wektorowo w `konsola`.
fn rysuj_logo(
    malarz: &egui::Painter,
    lokalne: Option<&TextureHandle>,
    konsola: Rect,
    bok: f32,
    p: &motyw::Paleta,
) {
    match lokalne {
        Some(t) => {
            malarz.image(
                t.id(),
                Rect::from_center_size(konsola.center(), vec2(bok, bok)),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        None => rysunek::logo(
            malarz,
            konsola,
            p.akcent_miekki,
            p.akcent_mocny,
            zmieszaj(p.panel_gora, BIALY, 0.6),
        ),
    }
}

/// Klatka DMG (odcienie 0–3) jako obraz RGB dla tekstury: szarości DMG (PAIN) albo kolory palety SGB (#25 BEST —
/// odcień `n` → kolor `n` palety, jak PyRed `sgb.colorize`).
fn obraz_rgb(klatka: &Frame, sgb: Option<[[u8; 3]; 4]>) -> egui::ColorImage {
    let rgb: Vec<u8> = klatka
        .pixels
        .iter()
        .flat_map(|&odcien| {
            let indeks = usize::from(odcien & 3);
            sgb.and_then(|p| p.get(indeks).copied()).unwrap_or_else(|| {
                let szary = SZAROSCI.get(indeks).copied().unwrap_or(0);
                [szary, szary, szary]
            })
        })
        .collect();
    egui::ColorImage::from_rgb([SCREEN_WIDTH_PX, SCREEN_HEIGHT_PX], &rgb)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lokacja do testów.
    fn lok(group: &str, label: &str, depth: u8) -> Location {
        Location {
            group: group.into(),
            label: label.into(),
            warp: None,
            last_map: None,
            depth,
        }
    }

    #[test]
    fn wyszukiwanie_pokazuje_naglowek_grupy_pasujacego_miejsca() {
        let lista = [
            lok("PalletTown", "PalletTown", 0),
            lok("PalletTown", "OaksLab", 1),
            lok("ViridianCity", "ViridianCity", 0),
        ];
        let wiersze = wiersze_lokacji(&lista, "oak");
        let etykiety: Vec<&str> = wiersze.iter().map(|w| w.lokacja.label.as_str()).collect();
        assert_eq!(etykiety, ["PalletTown", "OaksLab"]);
        assert!(!wiersze[0].pasuje && wiersze[1].pasuje);
        assert_eq!(wiersze_lokacji(&lista, "").len(), 3);
    }

    #[test]
    fn tlo_panelu_jak_w_strings_finder() {
        // Pierwszy wiersz nagłówka i ostatni wiersz panelu = panel_gora; pod nagłówkiem 55% panel_dol.
        let p = &motyw::JASNY;
        assert_eq!(kolor_tla_panelu(p, 0.0, 700.0), p.panel_gora);
        assert_eq!(kolor_tla_panelu(p, 700.0, 700.0), p.panel_gora);
        assert_eq!(
            kolor_tla_panelu(p, 202.0, 700.0),
            zmieszaj(p.panel_gora, p.panel_dol, 0.55)
        );
    }
}
