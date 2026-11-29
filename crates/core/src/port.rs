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
}

/// Prośba hosta do gry (narzędzia launchera spoza ROM-u, ETAP R9a).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostRequest {
    /// #16 Dzika walka: spotkanie z losowym slotem dzikich Pokémonów bieżącej mapy.
    WildBattle,
    /// #18 Następny dziki: gracz na kolejne pole trawy bieżącej mapy (w kółko).
    NextGrass,
}

/// Przyspieszacze trybu PORSCHE (`docs/DECYZJE-MENU.md`). Domyślnie wszystkie wyłączone — zachowanie 1:1 z GB.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Porsche {
    /// #24 Szybki tekst: litery bez opóźnienia (`PrintLetterDelay` wraca od razu, jak przy `BIT_NO_TEXT_DELAY`).
    pub szybki_tekst: bool,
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
    fn set_exact_nie_pamieta_stukniec() {
        let port = HostPort::new();
        port.press(PAD_A);
        port.set_exact(PAD_B);
        assert_eq!(port.read_matrix(), PAD_B);
    }
}
