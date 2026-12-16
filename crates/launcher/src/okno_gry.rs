//! Osobne okno gry #10 (ETAP R35, D100): ta sama działająca gra pokazana w drugim oknie systemowym tego samego
//! procesu. PyRed (`app.py:1368`) zatrzymywał grę i uruchamiał drugi proces — tu przenosi się tylko ekran
//! i klawiatura, wątek gry o niczym nie wie.
//!
//! Moduł trzyma stan okna, wymiary i odczyt klawiszy; rysowanie obrazu gry jest wspólne z oknem głównym (`okno.rs`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui::{self, Align2, Rect, Ui, UiBuilder, Vec2, ViewportBuilder, ViewportId, pos2, vec2};
use rustred_core::hw::{PAD_A, PAD_B, PAD_DOWN, PAD_LEFT, PAD_RIGHT, PAD_SELECT, PAD_START, PAD_UP};

use crate::kontrolki::{etykietka_z_ikona, szerokosc_etykietki};
use crate::motyw::{self, Czcionka, ETYKIETKA, OKNO_GRY, Paleta, RAMKA_EKRANU};
use crate::rysunek::Ikona;
use crate::teksty::TekstyOknaGry;

/// Klawisze komputera → przyciski Game Boya (prośba właściciela w specyfikacji ETAPU R3).
const KLAWISZE: &[(egui::Key, u8)] = &[
    (egui::Key::ArrowUp, PAD_UP),
    (egui::Key::W, PAD_UP),
    (egui::Key::ArrowDown, PAD_DOWN),
    (egui::Key::S, PAD_DOWN),
    (egui::Key::ArrowLeft, PAD_LEFT),
    (egui::Key::A, PAD_LEFT),
    (egui::Key::ArrowRight, PAD_RIGHT),
    (egui::Key::D, PAD_RIGHT),
    (egui::Key::Z, PAD_A),
    (egui::Key::J, PAD_A),
    (egui::Key::X, PAD_B),
    (egui::Key::K, PAD_B),
    (egui::Key::Enter, PAD_START),
    (egui::Key::Backspace, PAD_SELECT),
];

/// Stan klawiatury jednego okna dla wątku gry.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Klawisze {
    /// Przyciski trzymane teraz (bity `PAD_*`).
    pub trzymane: u8,
    /// Przyciski wciśnięte w tej klatce okna.
    pub wcisniete: u8,
    /// Spacja (4×).
    pub spacja: bool,
}

/// Klawisze okna, którego klatka właśnie trwa (`ctx` w trakcie klatki okna głównego albo okna gry). Okno bez
/// fokusu i okno, w którym pole tekstowe ma fokus, nie naciska niczego.
#[must_use]
pub fn klawisze(ctx: &egui::Context) -> Klawisze {
    if ctx.egui_wants_keyboard_input() {
        return Klawisze::default();
    }
    ctx.input(|i| {
        if !i.focused {
            return Klawisze::default();
        }
        let mut k = Klawisze {
            spacja: i.key_down(egui::Key::Space),
            ..Klawisze::default()
        };
        for &(klawisz, bit) in KLAWISZE {
            if i.key_down(klawisz) {
                k.trzymane |= bit;
            }
            if i.key_pressed(klawisz) {
                k.wcisniete |= bit;
            }
        }
        // egui nie rozróżnia lewego i prawego Shift — każdy Shift to SELECT.
        if i.modifiers.shift {
            k.trzymane |= PAD_SELECT;
        }
        k
    })
}

/// Stan osobnego okna gry (nie jest zapamiętywany między uruchomieniami).
#[derive(Debug, Default)]
pub struct OknoGry {
    /// Czy ekran gry jest w osobnym oknie.
    otwarte: bool,
    /// Czy okno istnieje jako okno systemowe — czyta to wątek gry, gdy prosi o odświeżenie.
    systemowe: Arc<AtomicBool>,
}

impl OknoGry {
    /// Czy ekran i klawiatura gry są teraz w osobnym oknie.
    #[must_use]
    pub fn otwarte(&self) -> bool {
        self.otwarte
    }

    /// Przenosi ekran gry do osobnego okna; bez gry albo bez jej danych nic nie robi.
    pub fn otworz(&mut self, gra: bool, brak_danych: bool) {
        if dostepne(gra, brak_danych) {
            self.otwarte = true;
        }
    }

    /// Ekran gry wraca do okna głównego.
    pub fn zamknij(&mut self) {
        self.otwarte = false;
        self.systemowe.store(false, Ordering::Relaxed);
    }

    /// Zapamiętuje, czy okno narysowano jako okno systemowe (w trybie zrzutów jest osadzone w oknie głównym).
    pub fn narysowane(&self, klasa: egui::ViewportClass) {
        self.systemowe
            .store(klasa == egui::ViewportClass::Immediate, Ordering::Relaxed);
    }

    /// Znacznik dla wątku gry do [`cel_odswiezania`].
    #[must_use]
    pub fn znacznik(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.systemowe)
    }
}

/// Czy grę można pokazać w osobnym oknie: wątek gry działa i ma dane pokered.
#[must_use]
pub fn dostepne(gra: bool, brak_danych: bool) -> bool {
    gra && !brak_danych
}

/// Identyfikator okna gry.
#[must_use]
pub fn identyfikator() -> ViewportId {
    ViewportId::from_hash_of("okno_gry")
}

/// Okno, o którego odświeżenie prosi wątek gry po każdej klatce. Przy osobnym oknie — tylko ono: `eframe` rysuje
/// wtedy okno główne razem z oknem gry, a zminimalizowane okno główne nie ogranicza odświeżania do 10 razy
/// na sekundę (prośba o okno główne byłaby wtedy opóźniana).
#[must_use]
pub fn cel_odswiezania(systemowe: &AtomicBool) -> ViewportId {
    if systemowe.load(Ordering::Relaxed) {
        identyfikator()
    } else {
        ViewportId::ROOT
    }
}

/// Rozmiar ekranu gry z ramką przy powiększeniu `skala`.
fn rozmiar_obudowy(skala: f32) -> Vec2 {
    vec2(160.0 * skala, 144.0 * skala) + Vec2::splat(2.0 * RAMKA_EKRANU.0)
}

/// Rozmiar treści okna gry przy powiększeniu `skala`: ekran z ramką, pod nim wiersz z etykietką powrotu.
#[must_use]
pub fn rozmiar(skala: f32) -> Vec2 {
    let (bok, pion, min_szerokosc) = OKNO_GRY;
    let obudowa = rozmiar_obudowy(skala);
    vec2(
        (obudowa.x + 2.0 * bok).max(min_szerokosc),
        obudowa.y + 3.0 * pion + ETYKIETKA.1,
    )
}

/// Ramka ekranu gry w oknie `okno`: pośrodku w poziomie, u góry; pełne punkty, żeby piksele gry były równe.
#[must_use]
pub fn obudowa(okno: Rect, skala: f32) -> Rect {
    let wymiary = rozmiar_obudowy(skala);
    Rect::from_min_size(
        pos2(
            (okno.center().x - wymiary.x / 2.0).round(),
            (okno.min.y + OKNO_GRY.1).round(),
        ),
        wymiary,
    )
}

/// Opis okna systemowego; zmiana powiększenia w Ustawieniach zmienia rozmiar otwartego okna.
#[must_use]
pub fn budowa(t: &TekstyOknaGry, skala: f32) -> ViewportBuilder {
    ViewportBuilder::default()
        .with_title(t.tytul)
        .with_inner_size(rozmiar(skala))
        .with_resizable(false)
}

/// Etykietka powrotu wyśrodkowana w `srodek`; nie zajmuje miejsca w układzie. Zwraca kliknięcie.
pub fn etykietka_powrotu(ui: &mut Ui, p: &Paleta, t: &TekstyOknaGry, srodek: egui::Pos2) -> bool {
    let szer = szerokosc_etykietki(ui, true, t.powrot, Czcionka::Tekst);
    let pole = Rect::from_center_size(srodek, vec2(szer, ETYKIETKA.1));
    let mut wewnatrz = ui.new_child(UiBuilder::new().max_rect(pole));
    etykietka_z_ikona(
        &mut wewnatrz,
        p,
        Some(Ikona::OsobneOkno),
        t.powrot,
        Czcionka::Tekst,
        false,
    )
    .clicked()
}

/// Miejsce ekranu w oknie głównym, gdy gra jest w osobnym oknie: informacja i etykietka powrotu na białym płótnie
/// (kolory motywu jasnego w obu motywach, jak napis „Gra nie działa”). Zwraca kliknięcie powrotu.
pub fn zamiast_ekranu(ui: &mut Ui, obraz: Rect, t: &TekstyOknaGry) -> bool {
    let odstep = ETYKIETKA.1 / 2.0 + OKNO_GRY.1;
    ui.painter().text(
        obraz.center() - vec2(0.0, odstep),
        Align2::CENTER_CENTER,
        t.gra_w_oknie,
        Czcionka::Opis.id(),
        motyw::JASNY.tekst_drugi,
    );
    etykietka_powrotu(ui, &motyw::JASNY, t, obraz.center() + vec2(0.0, odstep / 2.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Jedna klatka okna z podanymi zdarzeniami; zwraca odczytane klawisze.
    fn klatka(ctx: &egui::Context, fokus: bool, zdarzenia: Vec<egui::Event>) -> Klawisze {
        let wejscie = egui::RawInput {
            focused: fokus,
            events: zdarzenia,
            ..egui::RawInput::default()
        };
        let mut odczyt = Klawisze::default();
        let mut wynik = ctx.run_ui(wejscie, |ui| odczyt = klawisze(ui.ctx()));
        // Tekstury czcionek bez malarza — porzucone celowo.
        wynik.textures_delta.clear();
        odczyt
    }

    /// Naciśnięcie albo puszczenie klawisza.
    fn klawisz(key: egui::Key, pressed: bool) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        }
    }

    #[test]
    fn klawisze_trzymane_wcisniete_i_spacja() {
        let ctx = egui::Context::default();
        let k = klatka(
            &ctx,
            true,
            vec![
                klawisz(egui::Key::ArrowUp, true),
                klawisz(egui::Key::Z, true),
                klawisz(egui::Key::Space, true),
            ],
        );
        assert_eq!(k.trzymane, PAD_UP | PAD_A);
        assert_eq!(k.wcisniete, PAD_UP | PAD_A);
        assert!(k.spacja);
        // Następna klatka: Z puszczone, strzałka dalej trzymana i nie liczy się drugi raz jako wciśnięta.
        let k = klatka(&ctx, true, vec![klawisz(egui::Key::Z, false)]);
        assert_eq!((k.trzymane, k.wcisniete, k.spacja), (PAD_UP, 0, true));
        // Shift = SELECT.
        let shift = egui::Event::ModifiersChanged(egui::Modifiers::SHIFT);
        assert_eq!(klatka(&ctx, true, vec![shift]).trzymane, PAD_UP | PAD_SELECT);
    }

    #[test]
    fn okno_bez_fokusu_puszcza_klawisze() {
        let ctx = egui::Context::default();
        let k = klatka(&ctx, true, vec![klawisz(egui::Key::D, true)]);
        assert_eq!(k.trzymane, PAD_RIGHT);
        let k = klatka(&ctx, false, vec![egui::Event::WindowFocused(false)]);
        assert_eq!(k, Klawisze::default());
    }

    #[test]
    fn otwieranie_tylko_z_dzialajaca_gra() {
        let mut okno = OknoGry::default();
        okno.otworz(false, false);
        assert!(!okno.otwarte());
        okno.otworz(true, true);
        assert!(!okno.otwarte());
        okno.otworz(true, false);
        assert!(okno.otwarte());
        okno.zamknij();
        assert!(!okno.otwarte());
    }

    #[test]
    fn watek_gry_odswieza_okno_z_ekranem() {
        let mut okno = OknoGry::default();
        let znacznik = okno.znacznik();
        okno.otworz(true, false);
        // Otwarte, ale jeszcze nienarysowane — okna systemowego nie ma.
        assert_eq!(cel_odswiezania(&znacznik), ViewportId::ROOT);
        okno.narysowane(egui::ViewportClass::Immediate);
        assert_eq!(cel_odswiezania(&znacznik), identyfikator());
        okno.narysowane(egui::ViewportClass::EmbeddedWindow);
        assert_eq!(cel_odswiezania(&znacznik), ViewportId::ROOT);
        okno.narysowane(egui::ViewportClass::Immediate);
        okno.zamknij();
        assert_eq!(cel_odswiezania(&znacznik), ViewportId::ROOT);
    }

    #[test]
    fn ekran_miesci_sie_w_oknie_przy_kazdym_powiekszeniu() {
        for skala in [1.0, 2.0, 3.0, 4.0] {
            let okno = Rect::from_min_size(pos2(0.0, 0.0), rozmiar(skala));
            let ramka = obudowa(okno, skala);
            assert!(okno.contains_rect(ramka), "{skala}: {ramka:?} poza {okno:?}");
            // Pod ekranem zostaje miejsce na etykietkę powrotu z odstępem nad i pod nią.
            assert!(okno.max.y - ramka.max.y >= ETYKIETKA.1 + 2.0 * OKNO_GRY.1);
            let obraz = ramka.shrink(RAMKA_EKRANU.0);
            assert_eq!(obraz.size(), vec2(160.0 * skala, 144.0 * skala));
            assert_eq!(obraz.min, obraz.min.round());
        }
    }
}
