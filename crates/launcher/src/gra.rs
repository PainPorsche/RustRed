//! Wątek gry: stały krok 59,7275 kl./s niezależny od okna (decyzja D13).
//!
//! Okno nigdy nie zatrzymuje gry: wątek UI tylko zapisuje stan klawiszy do [`Wspolne`] (atomiki) i odbiera
//! ostatnią gotową klatkę. Silnik (`rustred-core`) żyje w całości w wątku gry — jego typy nie przechodzą między
//! wątkami.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use rustred_asm::fs::PokeredDir;
use rustred_asm::loader::load_game_data;
use rustred_core::clock::FrameClock;
use rustred_core::data::GameData;
use rustred_core::exec::GameResult;
use rustred_core::exec::{Interrupt, Step, Task};
use rustred_core::home::init::{init, soft_reset};
use rustred_core::home::overworld::overworld_loop;
use rustred_core::mem::{DivModel, Gb};
use rustred_core::porsche::{POMIJANIE, Przyspieszacz};
use rustred_core::port::{HostPort, HostRequest, MapStatus, Porsche};
use rustred_core::render::Frame;
use rustred_core::tools::{
    Location, init_new_game, locations, outdoor_start, place_player, place_player_on_warp,
};

/// Najwięcej linii w konsoli (starsze są usuwane).
const MAX_LINII_KONSOLI: usize = 500;
/// Co ile wątek gry sprawdza zegar, gdy nie ma klatki do policzenia.
const DRZEMKA: Duration = Duration::from_millis(1);

/// Stan wspólny okna i wątku gry.
#[derive(Debug, Default)]
pub struct Wspolne {
    /// Przyciski trzymane teraz (bity `PAD_*`).
    pub trzymane: AtomicU8,
    /// Przyciski wciśnięte od ostatniej klatki (stuknięcie krótsze niż klatka liczy się raz).
    pub stukniete: AtomicU8,
    /// Pauza.
    pub pauza: AtomicBool,
    /// Prośba o zakończenie wątku.
    pub stop: AtomicBool,
    /// Wątek nie znalazł albo nie wczytał danych pokered (okno pokazuje „Brak danych” zamiast obrazu).
    pub brak_danych: AtomicBool,
    /// Prędkość z Ustawień: 1, 2 albo 4.
    pub predkosc: AtomicU8,
    /// Trzymana spacja: 4× niezależnie od Ustawień (#9; nie należy do przełącznika PAIN/PORSCHE).
    pub spacja: AtomicBool,
    /// #24 Szybki tekst (przyspieszacz trybu PORSCHE): litery bez opóźnienia.
    pub szybki_tekst: AtomicBool,
    /// #27 Szybkie walki (przyspieszacz trybu PORSCHE).
    pub szybkie_walki: AtomicBool,
    /// #28 Przyspieszenie animacji ataków: 1, 2 albo 4.
    pub animacje: AtomicU8,
    /// #29 A pomija przejście, animacje i pasek HP.
    pub a_pomija: AtomicBool,
    /// Liczba policzonych klatek.
    pub klatki: AtomicU64,
    /// Ostatnia klatka obrazu.
    pub obraz: Mutex<Option<Frame>>,
    /// Konsola gry.
    pub konsola: Mutex<Vec<String>>,
    /// Lista LOKACJI (wypełnia wątek gry po wczytaniu danych).
    pub lokacje: Mutex<Vec<Location>>,
    /// Prośba o teleport do LOKACJI o tym indeksie.
    pub teleport: Mutex<Option<usize>>,
    /// Mapa i pozycja gracza do karty stanu gry (odświeżane z każdą klatką obrazu).
    pub stan: Mutex<Option<StanMapy>>,
    /// Liczba map wczytanych z pokered (wiersz „Mapy w pokered”).
    pub liczba_map: AtomicUsize,
    /// Prośba do gry z przycisków #16 „Dzika walka” i #18 „Następny dziki” (wykonuje ją gra, gdy gracz stoi).
    pub prosba: Mutex<Option<HostRequest>>,
}

/// Mapa i pozycja gracza w postaci do wyświetlenia (etykiety map z `MapHeaderPointers`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StanMapy {
    /// Etykieta bieżącej mapy, np. `PalletTown`.
    pub mapa: String,
    /// `wXCoord`.
    pub x: u8,
    /// `wYCoord`.
    pub y: u8,
    /// Etykieta mapy z `wLastMap` albo `None`, gdy numer nie jest mapą.
    pub ostatnia: Option<String>,
}

impl Wspolne {
    /// Bieżące przyspieszacze PORSCHE (zmieniane przez okno w dowolnej chwili).
    pub fn porsche(&self) -> Porsche {
        Porsche {
            szybki_tekst: self.szybki_tekst.load(Ordering::Relaxed),
            szybkie_walki: self.szybkie_walki.load(Ordering::Relaxed),
            animacje: self.animacje.load(Ordering::Relaxed),
            a_pomija: self.a_pomija.load(Ordering::Relaxed),
        }
    }

    /// Zapisuje przyspieszacze PORSCHE z okna.
    pub fn ustaw_porsche(&self, porsche: Porsche) {
        self.szybki_tekst.store(porsche.szybki_tekst, Ordering::Relaxed);
        self.szybkie_walki.store(porsche.szybkie_walki, Ordering::Relaxed);
        self.animacje.store(porsche.animacje, Ordering::Relaxed);
        self.a_pomija.store(porsche.a_pomija, Ordering::Relaxed);
    }

    /// Dopisuje linię do konsoli; znaki sterujące są zamieniane (CWE-150), najstarsze linie usuwane.
    pub fn loguj(&self, tekst: &str) {
        let czysty: String = tekst
            .chars()
            .map(|c| if c.is_control() { '?' } else { c })
            .collect();
        if let Ok(mut linie) = self.konsola.lock() {
            linie.push(czysty);
            let nadmiar = linie.len().saturating_sub(MAX_LINII_KONSOLI);
            linie.drain(..nadmiar);
        }
    }
}

/// Uruchomiona gra: wspólny stan i wątek.
#[derive(Debug)]
pub struct Gra {
    /// Stan wspólny z oknem.
    pub wspolne: Arc<Wspolne>,
    /// Wątek gry.
    watek: Option<JoinHandle<()>>,
}

impl Gra {
    /// Uruchamia wątek gry. `odswiez` budzi okno po nowej klatce.
    pub fn uruchom(predkosc: u8, porsche: Porsche, odswiez: impl Fn() + Send + 'static) -> Self {
        let wspolne = Arc::new(Wspolne {
            predkosc: AtomicU8::new(predkosc),
            ..Wspolne::default()
        });
        wspolne.ustaw_porsche(porsche);
        let w = Arc::clone(&wspolne);
        let watek = std::thread::Builder::new()
            .name("rustred-gra".into())
            .spawn(move || watek_gry(&w, &odswiez))
            .ok();
        if watek.is_none() {
            wspolne.loguj("Błąd: nie udało się uruchomić wątku gry.");
        }
        Self { wspolne, watek }
    }

    /// Zatrzymuje wątek i czeka na jego koniec.
    pub fn zatrzymaj(&mut self) {
        self.wspolne.stop.store(true, Ordering::Relaxed);
        if let Some(watek) = self.watek.take() {
            let _ = watek.join();
        }
    }
}

impl Drop for Gra {
    fn drop(&mut self) {
        self.zatrzymaj();
    }
}

/// Katalog pokered: `POKERED_DIR` albo `pokered/` w katalogu bieżącym.
fn katalog_pokered() -> PathBuf {
    rustred_asm::fs::find_pokered_dir(std::env::var_os("POKERED_DIR").map(PathBuf::from))
}

/// Główna funkcja wątku: wczytanie danych i sesje gry aż do zatrzymania.
fn watek_gry(wspolne: &Wspolne, odswiez: &dyn Fn()) {
    let start = Instant::now();
    let dane = match PokeredDir::open(&katalog_pokered()).and_then(|dir| load_game_data(&dir)) {
        Ok(dane) => Rc::new(dane),
        Err(blad) => {
            wspolne.brak_danych.store(true, Ordering::Relaxed);
            wspolne.loguj(&format!("Błąd danych pokered: {blad}"));
            wspolne.loguj(
                "Program szuka pokered/ w katalogu danych, w bieżącym katalogu i obok pliku programu; można też \
                 ustawić POKERED_DIR.",
            );
            wspolne.loguj("Dane gry pobierze przycisk „Pobierz dane gry” pod obrazem gry.");
            odswiez();
            return;
        }
    };
    wspolne.loguj(&format!(
        "Wczytano pokered: {} map, {} tilesetów ({} ms).",
        dane.maps.len(),
        dane.tilesets.len(),
        start.elapsed().as_millis()
    ));
    wspolne.loguj(
        "Gra od włączenia konsoli: intro, ekran tytułowy, NEW GAME z przemową Oaka, Pallet Town i wybór startera; \
         dzikie walki: spotkanie, menu walki i ucieczka (tura walki — kolejny etap).",
    );
    wspolne.liczba_map.store(dane.maps.len(), Ordering::Relaxed);
    let lista = locations(&dane);
    if let Ok(mut l) = wspolne.lokacje.lock() {
        l.clone_from(&lista);
    }
    odswiez();
    let mut start = Start::Wlaczenie;
    while !wspolne.stop.load(Ordering::Relaxed) {
        match sesja(wspolne, &dane, &start, odswiez) {
            Koniec::SoftReset => {
                wspolne.loguj("Soft reset (A+B+START+SELECT) — powrót do ekranu tytułowego.");
                start = Start::SoftReset;
            }
            Koniec::Teleport(indeks) => {
                if let Some(lokacja) = lista.get(indeks)
                    && let Some(nowy) = start_lokacji(&dane, lokacja)
                {
                    wspolne.loguj(&format!("[TELEPORT] {}", lokacja.label));
                    start = nowy;
                }
            }
            Koniec::Stop => break,
        }
    }
}

/// Miejsce startu sesji.
#[derive(Debug, Clone)]
enum Start {
    /// Włączenie konsoli: `Init`, ekran copyright, intro, ekran tytułowy (przycisk „Odpal grę”).
    Wlaczenie,
    /// `SoftReset` (A+B+START+SELECT): biel, 32 klatki i `Init`.
    SoftReset,
    /// Mapa i pole (X, Y).
    Mapa(String, u8, u8),
    /// Mapa, numer warpu wejściowego, `wLastMap`.
    Warp(String, usize, Option<u8>),
}

/// Start dla LOKACJI: warp wejściowy albo (dla map zewnętrznych) punkt lądowania lotu.
fn start_lokacji(dane: &GameData, lokacja: &Location) -> Option<Start> {
    if let Some(warp) = lokacja.warp {
        return Some(Start::Warp(lokacja.label.clone(), warp, lokacja.last_map));
    }
    let mapa = dane.map_by_label(&lokacja.label)?;
    let (x, y) = outdoor_start(dane, mapa)?;
    Some(Start::Mapa(lokacja.label.clone(), x, y))
}

/// Dlaczego sesja się skończyła.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Koniec {
    /// Zatrzymanie gry albo błąd startu.
    Stop,
    /// Soft reset z gry.
    SoftReset,
    /// Teleport do LOKACJI.
    Teleport(usize),
}

/// Gra od włączenia konsoli albo soft resetu: intro, tytuł, menu główne, a po NEW GAME przemowa Oaka, imiona
/// i pokój Reda — jak w ROM-ie (ETAP R7b, `StartNewGame`).
async fn od_wlaczenia(gb: &mut Gb, reset: bool) -> GameResult {
    if reset {
        soft_reset(gb).await
    } else {
        init(gb).await
    }
}

/// Jedna sesja klatka po klatce w tempie Game Boya — od włączenia konsoli albo od miejsca na mapie (LOKACJE) — do
/// zatrzymania, soft resetu albo teleportu.
fn sesja(wspolne: &Wspolne, dane: &Rc<GameData>, start: &Start, odswiez: &dyn Fn()) -> Koniec {
    let port = Rc::new(HostPort::new());
    port.set_lcd_enabled(true);
    let mut gb = Gb::after_init(Rc::clone(&port), Rc::clone(dane), DivModel::default());
    let w_grze = Rc::new(std::cell::Cell::new(false));
    let wynik = match start {
        Start::Wlaczenie | Start::SoftReset => Ok(()),
        Start::Mapa(mapa, x, y) => {
            init_new_game(&mut gb);
            w_grze.set(true);
            place_player(&mut gb, mapa, *x, *y)
        }
        Start::Warp(mapa, warp, last) => {
            init_new_game(&mut gb);
            w_grze.set(true);
            place_player_on_warp(&mut gb, mapa, *warp, *last)
        }
    };
    if let Err(blad) = wynik {
        wspolne.loguj(&format!("Błąd: {blad}"));
        return Koniec::Stop;
    }
    let mut zadanie = match start {
        Start::Wlaczenie => Task::new(od_wlaczenia(&mut gb, false)),
        Start::SoftReset => Task::new(od_wlaczenia(&mut gb, true)),
        Start::Mapa(..) | Start::Warp(..) => Task::new(overworld_loop(&mut gb)),
    };
    let mut zegar = FrameClock::new();
    let mut przyspieszacz = Przyspieszacz::new();
    let mut ostatnio = Instant::now();
    loop {
        if wspolne.stop.load(Ordering::Relaxed) {
            return Koniec::Stop;
        }
        if let Some(indeks) = wspolne.teleport.lock().ok().and_then(|mut t| t.take()) {
            return Koniec::Teleport(indeks);
        }
        let teraz = Instant::now();
        let uplynelo = u64::try_from(teraz.duration_since(ostatnio).as_nanos()).unwrap_or(u64::MAX);
        ostatnio = teraz;
        if wspolne.pauza.load(Ordering::Relaxed) {
            zegar.reset();
            std::thread::sleep(DRZEMKA * 5);
            continue;
        }
        let predkosc = if wspolne.spacja.load(Ordering::Relaxed) {
            4
        } else {
            wspolne.predkosc.load(Ordering::Relaxed)
        };
        // PORSCHE (D82): odcinek oznaczony przez silnik liczy więcej klatek w tym samym czasie rzeczywistym.
        let mnoznik = przyspieszacz.mnoznik(&port, wspolne.porsche());
        zegar.set_speed(tempo(predkosc, mnoznik));
        let mut do_policzenia = zegar.advance(uplynelo);
        if let Some(prosba) = wspolne.prosba.lock().ok().and_then(|mut p| p.take()) {
            port.request(prosba);
        }
        while do_policzenia > 0 {
            do_policzenia -= 1;
            let porsche = wspolne.porsche();
            port.set_porsche(porsche);
            let stukniete = wspolne.stukniete.swap(0, Ordering::Relaxed);
            let fizyczne = wspolne.trzymane.load(Ordering::Relaxed) | stukniete;
            port.set_exact(przyspieszacz.przyciski(&port, porsche, fizyczne));
            if let Step::Finished(wynik) = zadanie.step() {
                return if wynik == Err(Interrupt::SoftReset) {
                    Koniec::SoftReset
                } else {
                    Koniec::Stop
                };
            }
            wspolne.klatki.fetch_add(1, Ordering::Relaxed);
            // Nowe tempo (początek albo koniec odcinka, A pomija): reszta partii wraca do zegara.
            if przyspieszacz.mnoznik(&port, porsche) != mnoznik {
                zegar.give_back(do_policzenia);
                break;
            }
        }
        for komunikat in port.take_messages() {
            wspolne.loguj(&komunikat);
        }
        if let Some(klatka) = port.take_frame() {
            if let Ok(mut obraz) = wspolne.obraz.lock() {
                *obraz = Some(klatka);
            }
            if let Ok(mut stan) = wspolne.stan.lock() {
                // W intro, na tytule, w menu głównym i w przemowie Oaka nie ma jeszcze mapy.
                let status = port.map_status();
                *stan = if w_grze.get() || status.in_game {
                    stan_mapy(dane, status)
                } else {
                    None
                };
            }
            odswiez();
        }
        std::thread::sleep(DRZEMKA);
    }
}

/// Tempo zegara: prędkość z Ustawień (albo spacji) razy mnożnik odcinka PORSCHE, najwyżej [`POMIJANIE`].
fn tempo(predkosc: u8, mnoznik: u8) -> u8 {
    u8::try_from(u16::from(predkosc).saturating_mul(u16::from(mnoznik)))
        .map_or(POMIJANIE, |t| t.min(POMIJANIE))
}

/// Etykiety map dla karty stanu gry (numer spoza listy map → brak).
fn stan_mapy(dane: &GameData, status: MapStatus) -> Option<StanMapy> {
    let etykieta = |numer: u8| dane.maps.iter().find(|m| m.id == numer).map(|m| m.label.clone());
    Some(StanMapy {
        mapa: etykieta(status.map)?,
        x: status.x,
        y: status.y,
        ostatnia: etykieta(status.last_map),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Czy jest lokalna kopia pokered (test uruchamiany z katalogu crate'a).
    fn pokered() -> bool {
        let sciezka = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../pokered");
        if PokeredDir::open(&sciezka).is_err() {
            eprintln!("pomijam: brak pokered");
            return false;
        }
        true
    }

    #[test]
    fn watek_gry_liczy_klatki_w_tempie_gb_i_oddaje_obraz() {
        if !pokered() || std::env::var_os("POKERED_DIR").is_none() {
            // Wątek czyta POKERED_DIR albo ./pokered (katalog bieżący testu to crates/launcher).
            eprintln!("pomijam: ustaw POKERED_DIR, żeby uruchomić test wątku gry");
            return;
        }
        let mut gra = Gra::uruchom(1, Porsche::PORSCHE, || {});
        // Wczytanie danych pokered (w buildzie debug kilka sekund) — czekamy na pierwszą klatkę.
        let start = std::time::Instant::now();
        while gra.wspolne.klatki.load(Ordering::Relaxed) == 0 && start.elapsed() < Duration::from_secs(30) {
            std::thread::sleep(Duration::from_millis(10));
        }
        let poczatek = gra.wspolne.klatki.load(Ordering::Relaxed);
        gra.wspolne
            .trzymane
            .store(rustred_core::hw::PAD_RIGHT, Ordering::Relaxed);
        std::thread::sleep(Duration::from_secs(1));
        gra.zatrzymaj();
        let klatki = gra.wspolne.klatki.load(Ordering::Relaxed) - poczatek;
        // ~1 s × 59,73 kl./s, z zapasem na planistę wątków.
        assert!((45..=75).contains(&klatki), "{klatki}");
        assert!(gra.wspolne.obraz.lock().is_ok_and(|o| o.is_some()));
        let konsola = gra.wspolne.konsola.lock().unwrap().join("\n");
        assert!(konsola.contains("Wczytano pokered"), "{konsola}");
    }

    #[test]
    fn konsola_czysci_znaki_sterujace_i_ma_limit() {
        let w = Wspolne::default();
        w.loguj("a\u{1b}[31mb");
        assert_eq!(w.konsola.lock().unwrap()[0], "a?[31mb");
        for i in 0..MAX_LINII_KONSOLI + 10 {
            w.loguj(&i.to_string());
        }
        assert_eq!(w.konsola.lock().unwrap().len(), MAX_LINII_KONSOLI);
    }
}
