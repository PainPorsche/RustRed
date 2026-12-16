//! Port hosta: jedyne miejsce, przez które świat zewnętrzny (launcher, testy) przekazuje grze stan przycisków.
//!
//! Gra posiada swoją pamięć na wyłączność (`&mut Gb`), a host ma tylko wspólny [`HostPort`]: przyciski w polach
//! [`Cell`] i ostatnią klatkę obrazu (zamiana `Option` przez [`Cell::take`]/[`Cell::set`] — bez pożyczek, które
//! mogłyby się zderzyć i spowodować panikę).

use std::cell::Cell;

use crate::render::Frame;

/// Stan przycisków widziany przez host (klawiatura) i odczytywany przez `ReadJoypad` raz na klatkę.
///
/// # Zgodność ze sprzętem
/// Na Game Boyu `ReadJoypad` czyta matrycę przycisków raz na klatkę (w VBlank); przycisk wciśnięty i puszczony
/// między dwoma odczytami ginie. Klawiatura komputera daje zdarzenia w dowolnej chwili, więc port pamięta
/// także stuknięcia od ostatniego odczytu: stuknięcie krótsze niż klatka jest widoczne w **jednym** odczycie
/// (decyzja „zatrzask klawiszy” w `docs/DECYZJE-MENU.md`; PyRed trzymał je przez 3 odczyty).
#[derive(Default)]
pub struct HostPort {
    /// Przyciski trzymane teraz (bity jak `hJoyInput`: 1 = wciśnięty).
    held: Cell<u8>,
    /// Przyciski wciśnięte od ostatniego odczytu (także te już puszczone).
    tapped: Cell<u8>,
    /// Czy VBlank ma liczyć obraz (host z oknem); testy i pomiary bez obrazu są szybsze.
    lcd_enabled: Cell<bool>,
    /// Ostatnia klatka LCD (z początku ostatniego VBlank), jeszcze nieodebrana przez hosta.
    screen: Cell<Option<Frame>>,
    /// Mapa i pozycja gracza z chwili ostatniej klatki (tylko do wyświetlenia przez hosta).
    map_status: Cell<MapStatus>,
    /// Komunikaty silnika dla konsoli hosta (np. elementy z kolejnych etapów), odbierane przez [`HostPort::take_messages`].
    messages: Cell<Vec<String>>,
    /// Przyspieszacze trybu PORSCHE ustawiane przez hosta (w trybie PAIN wszystkie wyłączone).
    porsche: Cell<Porsche>,
    /// Prośba hosta wykonywana przez grę, gdy gracz stoi na mapie (przyciski launchera #16, #18).
    request: Cell<Option<HostRequest>>,
    /// Odcinek gry, który przyspieszacze PORSCHE mogą przyspieszyć (znacznik silnika; gra go nie czyta, D82).
    odcinek: Cell<Odcinek>,
    /// Numer kolejnego ustawienia odcinka (odróżnia dwie animacje następujące po sobie).
    odcinek_numer: Cell<u32>,
    /// SRAM po ostatnim `SaveGameData` (32 KiB), jeszcze nieodebrany przez hosta — host zapisuje go jako `.sav`
    /// (ETAP R29).
    saved_sram: Cell<Option<Vec<u8>>>,
    /// SRAM z pliku `.sav` (już sprawdzony przez hosta) do wczytania prośbą [`HostRequest::LoadGame`].
    loaded_sram: Cell<Option<Vec<u8>>>,
    /// Migawka WRAM w układzie SRAM dla edytora save'ów (ETAP R31), jeszcze nieodebrana przez hosta.
    editor_snapshot: Cell<Option<Vec<u8>>>,
    /// Obraz SRAM z edytora save'ów do zapisania w WRAM prośbą [`HostRequest::EditorWrite`] (ETAP R31).
    editor_write: Cell<Option<Vec<u8>>>,
    /// Flagi zdarzeń i odwiedzonych miast z chwili ostatniej klatki (walkthrough, ETAP R33; gra tego nie czyta).
    progress: Cell<Option<Box<crate::walkthrough::GameProgress>>>,
    /// Czy VBlank ma liczyć nakładkę debugowania F1 (#13, ETAP R34; włącza host).
    debug_enabled: Cell<bool>,
    /// Nakładka policzona na końcu VBlank — dla klatki, którą LCD narysuje jako następną.
    debug_pending: Cell<Option<crate::tools::DebugOverlay>>,
    /// Nakładka ostatniej klatki ([`HostPort::present`]), jeszcze nieodebrana przez hosta.
    debug: Cell<Option<crate::tools::DebugOverlay>>,
}

/// Odcinek gry oznaczony przez silnik dla przyspieszaczy PORSCHE (D82). Znacznik nie zmienia pamięci gry:
/// przyspieszacz skraca tylko czas rzeczywisty tych klatek ([`crate::porsche::Przyspieszacz`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Odcinek {
    /// Zwykła gra (tempo z Ustawień).
    #[default]
    Brak,
    /// `BattleTransition` (#27 — 2×, #29 — A pomija).
    PrzejscieDoWalki,
    /// `MoveAnimation`: animacja z czekaniem na dźwięk albo 30 klatek przy wyłączonych animacjach (#28, #29).
    AnimacjaAtaku,
    /// `UpdateHPBar2`: opadanie albo wzrost paska HP (#27 — 4×, #29 — A pomija).
    PasekHp,
    /// `…CheckIfFlyOrChargeEffect`: 30 klatek po „X used Y!”, gdy ruch chybił (#29 — A pomija).
    PauzaPoRuchu,
    /// `WaitForTextScrollButtonPress` w walce (#27: po pauzie przyspieszacz sam naciska A).
    CzekanieNaPrzycisk,
}

/// Prośba hosta do gry (narzędzia launchera spoza ROM-u, ETAP R9a).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostRequest {
    /// #16 Dzika walka: spotkanie z losowym slotem dzikich Pokémonów bieżącej mapy.
    WildBattle,
    /// #18 Następny dziki: gracz na kolejne pole trawy bieżącej mapy (w kółko).
    NextGrass,
    /// #17+ Następny przeciwnik (ETAP R25): gracz przed kolejnym niepokonanym trenerem bieżącej mapy.
    NextTrainer,
    /// #2 Zapisz grę (ETAP R29): `SaveGameData` bez menu, SRAM do hosta ([`HostPort::take_saved_sram`]).
    SaveGame,
    /// #3 Wczytaj grę (ETAP R29): SRAM z [`HostPort::load_sram`], `TryLoadSaveFile` i wejście na mapę jak CONTINUE.
    LoadGame,
    /// #19 edytor save'ów, źródło „Gra na żywo” (ETAP R31): migawka WRAM w układzie SRAM do hosta
    /// ([`HostPort::take_editor_snapshot`]).
    EditorRead,
    /// #19 edytor save'ów (ETAP R31): imiona, pieniądze i drużyna z [`HostPort::editor_write`] do WRAM, potem nowa
    /// migawka.
    EditorWrite,
    /// Kolejka „Następne kroki gry” (ETAP R32): „stan po” wcześniejszych krokach i gracz na miejscu kroku o tym
    /// numerze (od 0, [`crate::data::GameData::story`]).
    StoryStep(u8),
}

/// Przyspieszacze trybu PORSCHE (`docs/DECYZJE-MENU.md`, D82). Domyślnie wszystkie wyłączone — zachowanie 1:1 z GB
/// ([`Porsche::PAIN`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Porsche {
    /// #24 Szybki tekst: litery bez opóźnienia (`PrintLetterDelay` wraca od razu, jak przy `BIT_NO_TEXT_DELAY`).
    pub szybki_tekst: bool,
    /// #27 Szybkie walki: w walce litery bez opóźnienia, tekst sam przechodzi dalej po krótkiej pauzie, przejście
    /// do walki 2×, pasek HP 4×.
    pub szybkie_walki: bool,
    /// #28 Przyspieszenie animacji ataków: 1, 2 albo 4 (wł./wył. animacji — tylko OPTION gry, `wOptions` bit 7).
    pub animacje: u8,
    /// #29 A pomija przejście do walki, animację ataku i ruch paska HP.
    pub a_pomija: bool,
}

impl Porsche {
    /// Tryb PAIN: wszystkie przyspieszacze wyłączone.
    pub const PAIN: Self = Self {
        szybki_tekst: false,
        szybkie_walki: false,
        animacje: 1,
        a_pomija: false,
    };
    /// Tryb PORSCHE: wszystkie przyspieszacze włączone, animacje 4× (jak domyślnie w PyRed).
    pub const PORSCHE: Self = Self {
        szybki_tekst: true,
        szybkie_walki: true,
        animacje: 4,
        a_pomija: true,
    };
}

impl Default for Porsche {
    fn default() -> Self {
        Self::PAIN
    }
}

/// Mapa i pozycja gracza widziane przez hosta (karta stanu gry w launcherze); gra tego nie czyta.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MapStatus {
    /// `wCurMap`.
    pub map: u8,
    /// `wXCoord`.
    pub x: u8,
    /// `wYCoord`.
    pub y: u8,
    /// `wLastMap`.
    pub last_map: u8,
    /// Gra jest na mapie: `wStatusFlags6` bit `BIT_GAME_TIMER_COUNTING` (ustawia `SpecialEnterMap`, zeruje
    /// `PrepareTitleScreen` i `Init`) — w intro, na tytule, w menu i w przemowie Oaka `false`.
    pub in_game: bool,
    /// Kolory palety SGB bieżącej mapy dla odcieni DMG 0–3 (#25 BEST, ETAP R34,
    /// [`crate::engine::gfx::palettes::sgb_colors`]); `None` bez danych SGB. Liczone zawsze — w intro host jej
    /// nie używa.
    pub sgb: Option<[[u8; 3]; 4]>,
}

impl std::fmt::Debug for HostPort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HostPort")
            .field("held", &self.held.get())
            .field("tapped", &self.tapped.get())
            .field("lcd_enabled", &self.lcd_enabled.get())
            .finish_non_exhaustive()
    }
}

impl HostPort {
    /// Nowy port bez wciśniętych przycisków.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Zgłasza prośbę hosta (zastępuje niewykonaną).
    pub fn request(&self, request: HostRequest) {
        self.request.set(Some(request));
    }

    /// Odbiera prośbę hosta (gra — w bezpiecznym miejscu pętli `OverworldLoop`).
    pub fn take_request(&self) -> Option<HostRequest> {
        self.request.take()
    }

    /// Gra oddaje SRAM po zapisie (`SaveGameData`, ETAP R29).
    pub fn save_sram(&self, sram: Vec<u8>) {
        self.saved_sram.set(Some(sram));
    }

    /// Host odbiera SRAM ostatniego zapisu (do pliku `.sav`).
    pub fn take_saved_sram(&self) -> Option<Vec<u8>> {
        self.saved_sram.take()
    }

    /// Host podaje SRAM z pliku `.sav` (po walidacji) do wczytania prośbą [`HostRequest::LoadGame`].
    pub fn load_sram(&self, sram: Vec<u8>) {
        self.loaded_sram.set(Some(sram));
    }

    /// Gra odbiera SRAM z pliku `.sav`.
    pub fn take_loaded_sram(&self) -> Option<Vec<u8>> {
        self.loaded_sram.take()
    }

    /// Gra oddaje migawkę WRAM w układzie SRAM (edytor save'ów, ETAP R31).
    pub fn editor_snapshot(&self, sram: Vec<u8>) {
        self.editor_snapshot.set(Some(sram));
    }

    /// Host odbiera migawkę dla edytora save'ów.
    pub fn take_editor_snapshot(&self) -> Option<Vec<u8>> {
        self.editor_snapshot.take()
    }

    /// Host podaje obraz SRAM z edytora save'ów do prośby [`HostRequest::EditorWrite`].
    pub fn editor_write(&self, sram: Vec<u8>) {
        self.editor_write.set(Some(sram));
    }

    /// Gra odbiera obraz SRAM z edytora save'ów.
    pub fn take_editor_write(&self) -> Option<Vec<u8>> {
        self.editor_write.take()
    }

    /// Klawisz (albo klawisze) wciśnięty: bity `PAD_*`.
    pub fn press(&self, buttons: u8) {
        self.held.set(self.held.get() | buttons);
        self.tapped.set(self.tapped.get() | buttons);
    }

    /// Klawisz (albo klawisze) puszczony: bity `PAD_*`.
    pub fn release(&self, buttons: u8) {
        self.held.set(self.held.get() & !buttons);
    }

    /// Ustawia dokładny stan przycisków (skrypty wejść w testach i trace'ach): bez pamięci stuknięć.
    pub fn set_exact(&self, buttons: u8) {
        self.held.set(buttons);
        self.tapped.set(0);
    }

    /// Ustawia przyspieszacze PORSCHE (host może je zmieniać między klatkami).
    pub fn set_porsche(&self, porsche: Porsche) {
        self.porsche.set(porsche);
    }

    /// Bieżące przyspieszacze PORSCHE.
    pub fn porsche(&self) -> Porsche {
        self.porsche.get()
    }

    /// Silnik oznacza początek odcinka; zwraca poprzedni (do przywrócenia przez [`HostPort::zakoncz_odcinek`]).
    pub fn zacznij_odcinek(&self, odcinek: Odcinek) -> Odcinek {
        let poprzedni = self.odcinek.get();
        self.ustaw_odcinek(odcinek);
        poprzedni
    }

    /// Silnik kończy odcinek i przywraca poprzedni.
    pub fn zakoncz_odcinek(&self, poprzedni: Odcinek) {
        self.ustaw_odcinek(poprzedni);
    }

    /// Ustawia odcinek i zwiększa jego numer.
    fn ustaw_odcinek(&self, odcinek: Odcinek) {
        self.odcinek.set(odcinek);
        self.odcinek_numer.set(self.odcinek_numer.get().wrapping_add(1));
    }

    /// Bieżący odcinek i jego numer (każde ustawienie zwiększa numer).
    pub fn odcinek(&self) -> (Odcinek, u32) {
        (self.odcinek.get(), self.odcinek_numer.get())
    }

    /// Włącza albo wyłącza liczenie obrazu w VBlank.
    pub fn set_lcd_enabled(&self, enabled: bool) {
        self.lcd_enabled.set(enabled);
    }

    /// Czy VBlank ma liczyć obraz.
    pub fn lcd_enabled(&self) -> bool {
        self.lcd_enabled.get()
    }

    /// Gra oddaje gotową klatkę (wołane z VBlank).
    pub fn present(&self, frame: Frame) {
        self.screen.set(Some(frame));
    }

    /// Host włącza albo wyłącza liczenie nakładki F1 (#13); wyłączenie czyści oczekujące nakładki.
    pub fn set_debug_enabled(&self, enabled: bool) {
        self.debug_enabled.set(enabled);
        if !enabled {
            self.debug_pending.set(None);
            self.debug.set(None);
        }
    }

    /// Czy VBlank ma liczyć nakładkę F1.
    pub fn debug_enabled(&self) -> bool {
        self.debug_enabled.get()
    }

    /// Gra oddaje nakładkę F1 policzoną na końcu VBlank (`None` — gracz nie chodzi po mapie).
    pub fn set_debug_pending(&self, overlay: Option<crate::tools::DebugOverlay>) {
        self.debug_pending.set(overlay);
    }

    /// Nakładka oczekująca staje się nakładką klatki właśnie oddanej przez [`HostPort::present`] (wołane z VBlank).
    pub fn present_debug(&self) {
        if self.debug_enabled.get() {
            self.debug.set(self.debug_pending.take());
        }
    }

    /// Host odbiera nakładkę F1 ostatniej klatki (`None`, gdy jej nie ma albo F1 jest wyłączone).
    pub fn take_debug(&self) -> Option<crate::tools::DebugOverlay> {
        self.debug.take()
    }

    /// Gra zapisuje mapę i pozycję gracza razem z klatką (wołane z VBlank).
    pub fn set_map_status(&self, status: MapStatus) {
        self.map_status.set(status);
    }

    /// Dopisuje komunikat dla konsoli hosta (najwyżej 64 oczekujące; starsze są pomijane).
    pub fn log(&self, message: &str) {
        let mut messages = self.messages.take();
        if messages.len() < 64 {
            messages.push(message.to_owned());
        }
        self.messages.set(messages);
    }

    /// Odbiera oczekujące komunikaty.
    pub fn take_messages(&self) -> Vec<String> {
        self.messages.take()
    }

    /// Gra zapisuje `wEventFlags` i `wTownVisitedFlag` razem z klatką (wołane z VBlank; bufor tworzony raz).
    pub fn set_progress(&self, events: &[u8; 320], towns: [u8; 2]) {
        let mut bufor = self.progress.take().unwrap_or_else(|| {
            Box::new(crate::walkthrough::GameProgress {
                events: [0; 320],
                towns: [0; 2],
            })
        });
        bufor.events = *events;
        bufor.towns = towns;
        self.progress.set(Some(bufor));
    }

    /// Flagi zdarzeń i odwiedzonych miast z chwili ostatniej klatki (`None` przed pierwszą klatką z obrazem).
    pub fn progress(&self) -> Option<crate::walkthrough::GameProgress> {
        let bufor = self.progress.take();
        let kopia = bufor.as_deref().cloned();
        self.progress.set(bufor);
        kopia
    }

    /// Mapa i pozycja gracza z chwili ostatniej klatki.
    pub fn map_status(&self) -> MapStatus {
        self.map_status.get()
    }

    /// Host odbiera ostatnią klatkę (albo `None`, gdy od poprzedniego odbioru nie było nowej).
    pub fn take_frame(&self) -> Option<Frame> {
        self.screen.take()
    }

    /// Odczyt matrycy przez `ReadJoypad`: przyciski trzymane plus stuknięte od ostatniego odczytu.
    pub fn read_matrix(&self) -> u8 {
        let value = self.held.get() | self.tapped.get();
        self.tapped.set(0);
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hw::{PAD_A, PAD_B};

    #[test]
    fn stukniecie_miedzy_odczytami_jest_widoczne_raz() {
        let port = HostPort::new();
        port.press(PAD_A);
        port.release(PAD_A);
        assert_eq!(port.read_matrix(), PAD_A);
        assert_eq!(port.read_matrix(), 0);
    }

    #[test]
    fn trzymany_przycisk_jest_widoczny_w_kazdym_odczycie() {
        let port = HostPort::new();
        port.press(PAD_B);
        assert_eq!(port.read_matrix(), PAD_B);
        assert_eq!(port.read_matrix(), PAD_B);
        port.release(PAD_B);
        assert_eq!(port.read_matrix(), 0);
    }

    #[test]
    fn odcinek_przywraca_poprzedni_i_zmienia_numer() {
        let port = HostPort::new();
        assert_eq!(port.odcinek(), (Odcinek::Brak, 0));
        let poprzedni = port.zacznij_odcinek(Odcinek::PasekHp);
        assert_eq!(port.odcinek(), (Odcinek::PasekHp, 1));
        port.zakoncz_odcinek(poprzedni);
        assert_eq!(port.odcinek(), (Odcinek::Brak, 2));
        assert_eq!(port.porsche(), Porsche::PAIN);
    }

    #[test]
    fn postep_gry_jest_kopia_ostatniej_klatki() {
        let port = HostPort::new();
        assert!(port.progress().is_none());
        let mut flagi = [0; 320];
        flagi[1] = 4;
        port.set_progress(&flagi, [1, 0]);
        let p = port.progress().unwrap();
        assert!(p.event(10) && p.town(0) && !p.town(1));
        assert_eq!(port.progress(), Some(p));
    }

    #[test]
    fn set_exact_nie_pamieta_stukniec() {
        let port = HostPort::new();
        port.press(PAD_A);
        port.set_exact(PAD_B);
        assert_eq!(port.read_matrix(), PAD_B);
    }
}
