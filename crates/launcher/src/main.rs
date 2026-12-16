//! RustRed — launcher: okno z grą wbudowaną na środku.
//!
//! Stan: ETAP R4 + wygląd z etapu W (Strings Finder / PyRed \[Hardware\], `docs/DESIGN_SPEC.md`) — chodzenie,
//! warpy, LOKACJE, przyciski z decyzji R0b, które działają na tym etapie.
//!
//! Dane gry program czyta z lokalnej kopii pokered (`POKERED_DIR` albo `pokered/` w katalogu bieżącym).
//! Nie uruchamia innych programów; sieć tylko w przycisku „Pobierz dane gry” (D61). Zapisuje wyłącznie w katalogu
//! danych użytkownika: zapisy `RustRed-NNNN.sav` (R29, od R33 każdy zapis to nowy plik), `ustawienia.txt` (R30),
//! `kroki.txt` (R32) i `walkthrough.txt` (R33), a edytor save'ów (R31) — w pliku `.sav` wskazanym przez użytkownika.

#![forbid(unsafe_code)]

mod edytor_zapisu;
mod gra;
mod kontrolki;
mod kroki;
mod logo;
mod motyw;
mod nakladka;
mod okno;
mod okno_edytora;
mod okno_gry;
mod okno_walkthrough;
mod okno_wczytywania;
mod pliki;
mod pobieranie;
mod rysunek;
mod teksty;
mod ustawienia;
mod walkthrough;
mod zapis;
#[cfg(feature = "zrzuty")]
mod zrzuty;

use std::process::ExitCode;

use eframe::egui;

/// Otwiera okno launchera.
///
/// # Errors
/// Gdy nie da się utworzyć okna (np. brak sterownika OpenGL), kończy z kodem 1 i opisem błędu na stderr.
fn main() -> ExitCode {
    let opcje = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("RustRed")
            // Ikona okna i Docka: lokalne logo (jeśli jest) albo konsola z panelu bocznego.
            .with_icon(std::sync::Arc::new(
                logo::wczytaj_lokalne()
                    .unwrap_or_else(logo::ikona_konsoli)
                    .ikona(),
            ))
            .with_inner_size(motyw::OKNO)
            .with_min_inner_size(motyw::OKNO_MIN)
            // macOS: treść pod przezroczystym paskiem tytułu, światła okna nad panelem bocznym (jak Strings Finder).
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false),
        ..eframe::NativeOptions::default()
    };
    match eframe::run_native("RustRed", opcje, Box::new(|cc| Ok(Box::new(okno::Okno::new(cc))))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(blad) => {
            #[allow(clippy::print_stderr)] // jedyny sposób zgłoszenia, gdy okno nie powstało
            {
                eprintln!("błąd: nie udało się otworzyć okna: {blad}");
            }
            ExitCode::FAILURE
        }
    }
}
