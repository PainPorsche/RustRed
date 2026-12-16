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
use rustred_core::exec::{Step, Task};
use rustred_core::home::init::{init, soft_reset_loop};
use rustred_core::home::overworld::overworld_loop;
use rustred_core::home::overworld::run_overworld;
use rustred_core::home::overworld_maps::Next;
use rustred_core::mem::{DivModel, Gb};
use rustred_core::porsche::{POMIJANIE, Przyspieszacz};
use rustred_core::port::{HostPort, HostRequest, MapStatus, Porsche};
use rustred_core::render::Frame;
use rustred_core::story::{IntroStage, StepTarget, start_at_intro_stage, story_step};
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
    /// #3 Wczytaj grę: plik `.sav` wybrany w oknie wyboru (ETAP R33, D98); wątek gry czyta go i sprawdza, potem
    /// prosi grę o wczytanie (ETAP R29).
    pub wczytaj: Mutex<Option<PathBuf>>,
    /// Prośba edytora save'ów #19 do wątku gry (ETAP R31).
    pub edytor: Mutex<Option<ProsbaEdytora>>,
    /// Migawka działającej gry dla edytora save'ów (obraz SRAM 32 KiB), jeszcze nieodebrana przez okno.
    pub migawka: Mutex<Option<Vec<u8>>>,
    /// Kolejka „Następne kroki gry” (ETAP R32): prośba o krok o tym numerze (`GameData::story`).
    pub krok: Mutex<Option<usize>>,
    /// Walkthrough (ETAP R33): kroki z warunkami po sprawdzeniu z pokered (wypełnia wątek gry po wczytaniu danych).
    pub walkthrough: Mutex<Vec<rustred_core::walkthrough::WalkStep>>,
    /// Flagi zdarzeń i odwiedzonych miast z ostatniej klatki (warunki walkthrough).
    pub postep: Mutex<Option<rustred_core::walkthrough::GameProgress>>,
    /// #13 Nakładka debugowania F1 (ETAP R34): czy gra ma ją liczyć.
    pub nakladka: AtomicBool,
    /// Nakładka F1 ostatniej klatki (`None` — F1 wyłączone albo gracz nie chodzi po mapie).
    pub dane_nakladki: Mutex<Option<rustred_core::tools::DebugOverlay>>,
}

/// Prośba edytora save'ów #19 (ETAP R31); obraz SRAM sprawdza okno przed wysłaniem, gra sprawdza go jeszcze raz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProsbaEdytora {
    /// Źródło „Gra na żywo”: migawka WRAM w układzie SRAM (gdy gracz stoi na mapie).
    Odczyt,
    /// Imiona, pieniądze i drużyna z obrazu do działającej gry.
    Zastosuj(Vec<u8>),
    /// E3 przy źródle „Gra na żywo”: zmiany do gry, potem zapis gry jak #2 (nowy plik `RustRed-NNNN.sav`, D98).
    Zapisz(Vec<u8>),
    /// E2 „Wczytaj do gry”: obraz (po walidacji) wczytany jak #3 — gra wchodzi na mapę z zapisu.
    WczytajDoGry(Vec<u8>),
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
    /// Kolory palety SGB mapy dla odcieni DMG 0–3 (#25 BEST, ETAP R34).
    pub sgb: Option<[[u8; 3]; 4]>,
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
pub(crate) fn katalog_pokered() -> PathBuf {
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
    if let Ok(mut w) = wspolne.walkthrough.lock() {
        w.clone_from(&dane.walkthrough);
    }
    odswiez();
    let mut sram = wczytaj_sav_na_start(wspolne, dane.maps.len());
    let mut start = Start::Wlaczenie;
    while !wspolne.stop.load(Ordering::Relaxed) {
        match sesja(wspolne, &dane, &start, &mut sram, odswiez) {
            Koniec::Teleport(indeks) => {
                if let Some(lokacja) = lista.get(indeks)
                    && let Some(nowy) = start_lokacji(&dane, lokacja)
                {
                    wspolne.loguj(&format!("[TELEPORT] {}", lokacja.label));
                    start = nowy;
                }
            }
            Koniec::Krok(n) => {
                if let Some(krok) = dane.story.get(n) {
                    start = match krok.target {
                        StepTarget::Intro(etap) => Start::Etap(etap),
                        _ => Start::Krok(n),
                    };
                    wspolne.loguj(&format!(
                        "[KROK] {}. {} — gra od nowa od tego kroku",
                        n + 1,
                        krok.key
                    ));
                }
            }
            Koniec::Stop => break,
        }
    }
}

/// Nazwa pliku do konsoli (bez katalogu, znaki sterujące czyści [`Wspolne::loguj`]).
fn nazwa_pliku(sciezka: &std::path::Path) -> String {
    sciezka.file_name().map_or_else(
        || sciezka.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// SRAM z najnowszego pliku `.sav` w katalogu danych (ETAP R29; od R33 — najwyższy numer `RustRed-NNNN.sav`,
/// D98): plik o złym rozmiarze, nie zwykły albo z polami poza zakresem ([`crate::zapis::sram_na_start`], ETAP R30)
/// — pusty SRAM (gra zaczyna bez CONTINUE); sumę kontrolną sprawdza gra w menu głównym („The file data is
/// destroyed!”), jak na Game Boyu.
fn wczytaj_sav_na_start(wspolne: &Wspolne, liczba_map: usize) -> Vec<u8> {
    let pusty = vec![0; rustred_core::engine::menus::save::SRAM_SIZE];
    let Some(sciezka) = crate::zapis::sciezka_sav() else {
        return pusty;
    };
    if !sciezka.exists() {
        return pusty;
    }
    let nazwa = nazwa_pliku(&sciezka);
    match crate::zapis::wczytaj(&sciezka).and_then(|dane| crate::zapis::sram_na_start(dane, liczba_map)) {
        Ok(dane) => {
            wspolne.loguj(&format!(
                "[ZAPIS] Wczytano najnowszy zapis {nazwa} z katalogu danych."
            ));
            dane
        }
        Err(blad) => {
            wspolne.loguj(&format!("[ZAPIS] Pomijam {nazwa}: {blad}"));
            pusty
        }
    }
}

/// Zapisuje SRAM oddany przez grę po `SaveGameData` do **nowego** pliku `RustRed-NNNN.sav` (D98: numer o jeden
/// większy od największego; zapis atomowy, 0600).
fn zapisz_sav(wspolne: &Wspolne, dane: &[u8]) {
    let wynik = crate::zapis::katalog_danych()
        .ok_or_else(|| "brak katalogu danych użytkownika".to_owned())
        .and_then(|katalog| crate::zapis::zapisz_nowy(&katalog, dane));
    match wynik {
        Ok(sciezka) => wspolne.loguj(&format!(
            "[ZAPIS] Zapisano grę do nowego pliku {} w katalogu danych.",
            nazwa_pliku(&sciezka)
        )),
        Err(blad) => wspolne.loguj(&format!("[ZAPIS] Błąd zapisu: {blad}")),
    }
}

/// #3 Wczytaj grę: plik `.sav` wybrany w oknie wyboru, walidacja (rozmiar, imię, suma, zakresy) i prośba do gry.
fn prosba_wczytania(
    wspolne: &Wspolne,
    port: &HostPort,
    dane: &GameData,
    sram: &mut Vec<u8>,
    sciezka: &std::path::Path,
) {
    let wynik = crate::zapis::wczytaj(sciezka).and_then(|plik| {
        rustred_core::engine::menus::save::validate_sav(&plik, dane.maps.len())
            .map(|()| plik)
            .map_err(|e| e.to_string())
    });
    let nazwa = nazwa_pliku(sciezka);
    match wynik {
        Ok(plik) => {
            sram.clone_from(&plik);
            port.load_sram(plik);
            port.request(HostRequest::LoadGame);
            wspolne.loguj(&format!(
                "[ZAPIS] Wczytuję {nazwa} — gra wejdzie na mapę z pliku, gdy gracz stoi na mapie."
            ));
        }
        Err(blad) => wspolne.loguj(&format!("[ZAPIS] Nie wczytano {nazwa}: {blad}")),
    }
}

/// Stan próśb edytora save'ów w wątku gry (jedna prośba hosta naraz w [`HostPort`]).
#[derive(Debug, Default)]
struct StanEdycji {
    /// Wysłano zmiany do gry, migawki po nich jeszcze nie ma — odczyt nie może wtedy zastąpić prośby zapisu.
    czeka: bool,
    /// Po migawce z wykonanych zmian zapisać grę (E3 przy źródle „Gra na żywo”).
    zapisz_potem: bool,
}

/// Przekazuje prośbę edytora save'ów do gry (wykona ją, gdy gracz stoi na mapie).
fn prosba_edytora(
    wspolne: &Wspolne,
    port: &HostPort,
    prosba: ProsbaEdytora,
    sram: &mut Vec<u8>,
    edycja: &mut StanEdycji,
) {
    match prosba {
        // W trakcie czekania na wykonanie zmian odczyt ponawia prośbę zapisu (inny przycisk launchera mógł ją
        // zastąpić w jedynym miejscu na prośbę hosta).
        ProsbaEdytora::Odczyt if edycja.czeka => port.request(HostRequest::EditorWrite),
        ProsbaEdytora::Odczyt => port.request(HostRequest::EditorRead),
        ProsbaEdytora::Zastosuj(obraz) => {
            // Nowszy obraz zastępuje niewykonany (zawiera oba zestawy zmian).
            port.editor_write(obraz);
            port.request(HostRequest::EditorWrite);
            edycja.czeka = true;
        }
        ProsbaEdytora::Zapisz(obraz) => {
            port.editor_write(obraz);
            port.request(HostRequest::EditorWrite);
            edycja.czeka = true;
            edycja.zapisz_potem = true;
        }
        ProsbaEdytora::WczytajDoGry(obraz) => {
            sram.clone_from(&obraz);
            port.load_sram(obraz);
            port.request(HostRequest::LoadGame);
            wspolne.loguj(
                "[EDYTOR] Wczytuję zapis z edytora — gra wejdzie na mapę z zapisu, gdy gracz stoi na mapie.",
            );
        }
    }
}

/// Po partii klatek: migawka dla edytora save'ów (a po niej ewentualny zapis gry) i SRAM po `SaveGameData` do pliku.
fn odbierz_z_gry(wspolne: &Wspolne, port: &HostPort, sram: &mut Vec<u8>, edycja: &mut StanEdycji) {
    if let Some(migawka) = port.take_editor_snapshot() {
        if let Ok(mut m) = wspolne.migawka.lock() {
            *m = Some(migawka);
        }
        edycja.czeka = false;
        if std::mem::take(&mut edycja.zapisz_potem) {
            port.request(HostRequest::SaveGame);
        }
    }
    if let Some(nowy) = port.take_saved_sram() {
        zapisz_sav(wspolne, &nowy);
        *sram = nowy;
    }
}

/// Miejsce startu sesji.
#[derive(Debug, Clone)]
enum Start {
    /// Włączenie konsoli: `Init`, ekran copyright, intro, ekran tytułowy (przycisk „Odpal grę”).
    Wlaczenie,
    /// Mapa i pole (X, Y).
    Mapa(String, u8, u8),
    /// Mapa, numer warpu wejściowego, `wLastMap`.
    Warp(String, usize, Option<u8>),
    /// Kolejka kroków gry (ETAP R32): gra od etapu intro.
    Etap(IntroStage),
    /// Kolejka kroków gry: nowa gra ze „stanem po” krokach przed tym numerem, gracz na miejscu kroku.
    Krok(usize),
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
    /// Teleport do LOKACJI.
    Teleport(usize),
    /// Krok kolejki, którego gra nie wykona w działającej sesji (etap intro albo gra jeszcze bez mapy).
    Krok(usize),
}

/// Gra od włączenia konsoli: intro, tytuł, menu główne, a po NEW GAME przemowa Oaka, imiona i pokój Reda — jak
/// w ROM-ie (ETAP R7b, `StartNewGame`); soft reset na tej samej pamięci (SRAM i WRAM1 zostają, ETAP R29).
async fn od_wlaczenia(gb: &mut Gb) -> GameResult {
    let wynik = init(gb).await;
    soft_reset_loop(gb, wynik).await
}

/// Chodzenie od miejsca na mapie (LOKACJE), dalej przez soft resety.
async fn od_mapy(gb: &mut Gb) -> GameResult {
    let wynik = overworld_loop(gb).await;
    soft_reset_loop(gb, wynik).await
}

/// Gra od etapu intro (kolejka kroków gry, ETAP R32), dalej przez soft resety.
async fn od_etapu(gb: &mut Gb, etap: IntroStage) -> GameResult {
    let wynik = start_at_intro_stage(gb, etap).await;
    soft_reset_loop(gb, wynik).await
}

/// Chodzenie od wejścia na mapę (`EnterMap`: postacie i skrypt mapy) po kroku kolejki, dalej przez soft resety.
async fn od_wejscia(gb: &mut Gb) -> GameResult {
    let wynik = run_overworld(gb, Next::EnterMap).await;
    soft_reset_loop(gb, wynik).await
}

/// Prośba z kolejki kroków gry (ETAP R32): krok fabuły w działającej grze wykonuje gra, gdy gracz stoi na mapie
/// (drużyna i torba zostają); etap intro albo gra bez mapy — numer kroku do startu sesji od nowa.
fn prosba_kroku(wspolne: &Wspolne, port: &HostPort, dane: &GameData, w_grze: bool) -> Option<usize> {
    let n = wspolne.krok.lock().ok().and_then(|mut k| k.take())?;
    let intro = dane
        .story
        .get(n)
        .is_none_or(|k| matches!(k.target, StepTarget::Intro(_)));
    match u8::try_from(n) {
        Ok(numer) if !intro && (w_grze || port.map_status().in_game) => {
            port.request(HostRequest::StoryStep(numer));
            None
        }
        _ => Some(n),
    }
}

/// Stan gry przed pierwszą klatką sesji: nowa gra i gracz na mapie (LOKACJE, krok kolejki); od włączenia konsoli
/// i od etapu intro — bez zmian.
fn przygotuj_start(gb: &mut Gb, start: &Start) -> Result<(), rustred_core::tools::PlaceError> {
    match start {
        Start::Wlaczenie | Start::Etap(_) => Ok(()),
        Start::Krok(n) => {
            init_new_game(gb);
            if story_step(gb, *n) {
                Ok(())
            } else {
                Err(rustred_core::tools::PlaceError::OutsideMap)
            }
        }
        Start::Mapa(mapa, x, y) => {
            init_new_game(gb);
            place_player(gb, mapa, *x, *y)
        }
        Start::Warp(mapa, warp, last) => {
            init_new_game(gb);
            place_player_on_warp(gb, mapa, *warp, *last)
        }
    }
}

/// Jedna sesja klatka po klatce w tempie Game Boya — od włączenia konsoli albo od miejsca na mapie (LOKACJE) — do
/// zatrzymania, soft resetu albo teleportu.
fn sesja(
    wspolne: &Wspolne,
    dane: &Rc<GameData>,
    start: &Start,
    sram: &mut Vec<u8>,
    odswiez: &dyn Fn(),
) -> Koniec {
    let port = Rc::new(HostPort::new());
    port.set_lcd_enabled(true);
    let mut gb = Gb::after_init(Rc::clone(&port), Rc::clone(dane), DivModel::default());
    gb.sram.clone_from(sram);
    let w_grze = Rc::new(std::cell::Cell::new(false));
    let wynik = przygotuj_start(&mut gb, start);
    if wynik.is_ok() && !matches!(start, Start::Wlaczenie | Start::Etap(_)) {
        w_grze.set(true);
    }
    if let Err(blad) = wynik {
        wspolne.loguj(&format!("Błąd: {blad}"));
        return Koniec::Stop;
    }
    let mut zadanie = match start {
        Start::Wlaczenie => Task::new(od_wlaczenia(&mut gb)),
        Start::Mapa(..) | Start::Warp(..) => Task::new(od_mapy(&mut gb)),
        Start::Etap(etap) => Task::new(od_etapu(&mut gb, *etap)),
        Start::Krok(_) => Task::new(od_wejscia(&mut gb)),
    };
    let mut zegar = FrameClock::new();
    let mut przyspieszacz = Przyspieszacz::new();
    let mut ostatnio = Instant::now();
    let mut edycja = StanEdycji::default();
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
        if let Some(sciezka) = wspolne.wczytaj.lock().ok().and_then(|mut w| w.take()) {
            prosba_wczytania(wspolne, &port, dane, sram, &sciezka);
        }
        if let Some(prosba) = wspolne.edytor.lock().ok().and_then(|mut e| e.take()) {
            prosba_edytora(wspolne, &port, prosba, sram, &mut edycja);
        }
        if let Some(n) = prosba_kroku(wspolne, &port, dane, w_grze.get()) {
            return Koniec::Krok(n);
        }
        // F1 tylko na mapie (jak karta stanu: start z mapy albo `BIT_GAME_TIMER_COUNTING`), nie w intro.
        port.set_debug_enabled(
            wspolne.nakladka.load(Ordering::Relaxed) && (w_grze.get() || port.map_status().in_game),
        );
        while do_policzenia > 0 {
            do_policzenia -= 1;
            let porsche = wspolne.porsche();
            port.set_porsche(porsche);
            let stukniete = wspolne.stukniete.swap(0, Ordering::Relaxed);
            let fizyczne = wspolne.trzymane.load(Ordering::Relaxed) | stukniete;
            port.set_exact(przyspieszacz.przyciski(&port, porsche, fizyczne));
            if let Step::Finished(_) = zadanie.step() {
                return Koniec::Stop;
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
        odbierz_z_gry(wspolne, &port, sram, &mut edycja);
        if oddaj_klatke(wspolne, &port, dane, w_grze.get()) {
            odswiez();
        }
        std::thread::sleep(DRZEMKA);
    }
}

/// Przenosi nową klatkę do okna razem ze stanem mapy, postępem i nakładką F1; `true`, gdy klatka była.
fn oddaj_klatke(wspolne: &Wspolne, port: &HostPort, dane: &GameData, w_grze: bool) -> bool {
    let Some(klatka) = port.take_frame() else {
        return false;
    };
    if let Ok(mut obraz) = wspolne.obraz.lock() {
        *obraz = Some(klatka);
    }
    if let Ok(mut stan) = wspolne.stan.lock() {
        // W intro, na tytule, w menu głównym i w przemowie Oaka nie ma jeszcze mapy.
        let status = port.map_status();
        *stan = if w_grze || status.in_game {
            stan_mapy(dane, status)
        } else {
            None
        };
    }
    if let Ok(mut postep) = wspolne.postep.lock() {
        *postep = port.progress();
    }
    if let Ok(mut nakladka) = wspolne.dane_nakladki.lock() {
        *nakladka = port.take_debug();
    }
    true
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
        sgb: status.sgb,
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
