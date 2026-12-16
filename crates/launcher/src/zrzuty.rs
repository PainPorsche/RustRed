//! Tryb zrzutów okna do porównań ze wzorcami w `docs/design/` (tylko build z funkcją `zrzuty`, nie w wydaniach).
//!
//! Sterowanie zmiennymi środowiskowymi:
//! - `RUSTRED_ZRZUT=<nazwa>` — nazwa pliku (litery, cyfry, `_`, `-`); obraz trafia do `zrzuty/<nazwa>.png`
//!   (katalog w `.gitignore`, bo zrzut z grą zawiera grafikę Nintendo);
//! - `RUSTRED_MOTYW=jasny|ciemny`, `RUSTRED_JEZYK=pl|en`;
//! - `RUSTRED_OKNO=glowne|ustawienia|o_projekcie|edytor|walkthrough|wczytaj|gra` — które okno sfotografować;
//! - `RUSTRED_GRA=1` — uruchom grę przed zrzutem;
//! - `RUSTRED_OSOBNE=1` — z `RUSTRED_GRA=1`: gra w osobnym oknie systemowym (#10), zrzut okna głównego; samo okno
//!   gry: `RUSTRED_OKNO=gra`;
//! - `RUSTRED_PRZEWIN=1` — przewiń obszar główny na dół (konsola i LOKACJE);
//! - `RUSTRED_MAPA=<etykieta>` — z `RUSTRED_GRA=1`: teleport z LOKACJI na mapę (np. `PalletTown`, ETAP R34);
//! - `RUSTRED_NAKLADKA=1` — nakładka F1 (#13); `RUSTRED_JAKOSC=BEST` — palety SGB (#25);
//! - `RUSTRED_POWIEKSZENIE=1…4` — powiększenie obrazu gry (domyślnie 3×).
//!
//! Po zapisaniu obrazu program się zamyka. Nie ma dostępu do sieci ani innych katalogów.

use std::io::BufWriter;
use std::sync::Arc;

use eframe::egui::{self, ColorImage, ViewportCommand, ViewportId};

/// Okno, którego dotyczy zrzut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cel {
    /// Okno główne.
    Glowne,
    /// Okno Ustawień.
    Ustawienia,
    /// Okno „O projekcie”.
    OProjekcie,
    /// Okno edytora save'ów z przykładowym zapisem (ETAP R31).
    Edytor,
    /// Okno Walkthrough z przykładowym postępem (ETAP R33).
    Walkthrough,
    /// Okno wyboru zapisu z przykładową listą (ETAP R33).
    Wczytaj,
    /// Osobne okno gry #10 (ETAP R35).
    Gra,
}

/// Plan jednego zrzutu.
#[derive(Debug)]
#[allow(clippy::struct_excessive_bools)] // niezależne przełączniki ze zmiennych środowiskowych
pub struct Plan {
    /// Nazwa pliku bez rozszerzenia.
    nazwa: String,
    /// Okno do sfotografowania.
    pub cel: Cel,
    /// Motyw ciemny.
    pub ciemny: bool,
    /// Język polski.
    pub pl: bool,
    /// Czy uruchomić grę.
    pub gra: bool,
    /// Czy przenieść grę do osobnego okna systemowego (#10).
    pub osobne: bool,
    /// Czy przewinąć obszar główny na dół.
    pub przewin: bool,
    /// Mapa z LOKACJI, na którą gra ma się przenieść (etykieta z białej listy map; tylko litery i cyfry).
    pub mapa: Option<String>,
    /// Nakładka F1.
    pub nakladka: bool,
    /// Jakość BEST.
    pub best: bool,
    /// Powiększenie obrazu gry 1–4 (`None` — domyślne).
    pub powiekszenie: Option<u8>,
    /// Czy prośba o zrzut już poszła.
    wyslano: bool,
}

/// Po ilu klatkach okna robić zrzut (czas na wczytanie fontów, danych gry i kilka klatek obrazu).
const PO_KLATKACH: u64 = 20;
/// Po ilu klatkach okna robić zrzut z działającą grą (ok. 2 s).
const PO_KLATKACH_Z_GRA: u64 = 150;

impl Plan {
    /// Plan ze zmiennych środowiskowych albo `None`, gdy `RUSTRED_ZRZUT` nie ma albo nazwa jest niepoprawna.
    #[must_use]
    pub fn z_srodowiska() -> Option<Self> {
        let nazwa = std::env::var("RUSTRED_ZRZUT").ok()?;
        let poprawna = !nazwa.is_empty()
            && nazwa.len() <= 64
            && nazwa
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if !poprawna {
            return None;
        }
        let zmienna = |klucz: &str| std::env::var(klucz).unwrap_or_default();
        let cel = match zmienna("RUSTRED_OKNO").as_str() {
            "ustawienia" => Cel::Ustawienia,
            "o_projekcie" => Cel::OProjekcie,
            "edytor" => Cel::Edytor,
            "walkthrough" => Cel::Walkthrough,
            "wczytaj" => Cel::Wczytaj,
            "gra" => Cel::Gra,
            _ => Cel::Glowne,
        };
        Some(Self {
            nazwa,
            cel,
            ciemny: zmienna("RUSTRED_MOTYW") == "ciemny",
            pl: zmienna("RUSTRED_JEZYK") != "en",
            gra: zmienna("RUSTRED_GRA") == "1",
            osobne: zmienna("RUSTRED_OSOBNE") == "1",
            przewin: zmienna("RUSTRED_PRZEWIN") == "1",
            mapa: Some(zmienna("RUSTRED_MAPA"))
                .filter(|m| !m.is_empty() && m.len() <= 32 && m.chars().all(|c| c.is_ascii_alphanumeric())),
            nakladka: zmienna("RUSTRED_NAKLADKA") == "1",
            best: zmienna("RUSTRED_JAKOSC") == "BEST",
            powiekszenie: zmienna("RUSTRED_POWIEKSZENIE")
                .parse()
                .ok()
                .filter(|p| (1..=4).contains(p)),
            wyslano: false,
        })
    }

    /// Wołane w każdej klatce okna `cel`; gdy nadejdzie pora, prosi o zrzut tego okna.
    pub fn krok(&mut self, ctx: &egui::Context, cel: Cel, klatka: u64) {
        // Edytor czeka na dane pokered (osobny wątek) tak jak zrzut z grą.
        let pora = if self.gra || self.cel == Cel::Edytor {
            PO_KLATKACH_Z_GRA
        } else {
            PO_KLATKACH
        };
        if self.wyslano || cel != self.cel || klatka < pora {
            return;
        }
        self.wyslano = true;
        let sciezka = std::path::Path::new("zrzuty").join(format!("{}.png", self.nazwa));
        let ctx_zamkniecia = ctx.clone();
        ctx.request_screenshot(move |obraz| {
            let _ = zapisz(&sciezka, &obraz);
            ctx_zamkniecia.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Close);
            ctx_zamkniecia.request_repaint_of(ViewportId::ROOT);
        });
        ctx.request_repaint();
    }
}

/// Zapisuje obraz RGBA do PNG.
fn zapisz(sciezka: &std::path::Path, obraz: &Arc<ColorImage>) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(katalog) = sciezka.parent() {
        std::fs::create_dir_all(katalog)?;
    }
    let plik = BufWriter::new(std::fs::File::create(sciezka)?);
    let [szer, wys] = obraz.size;
    let mut koder = png::Encoder::new(plik, u32::try_from(szer)?, u32::try_from(wys)?);
    koder.set_color(png::ColorType::Rgba);
    koder.set_depth(png::BitDepth::Eight);
    let bajty: Vec<u8> = obraz
        .pixels
        .iter()
        .flat_map(egui::Color32::to_srgba_unmultiplied)
        .collect();
    koder.write_header()?.write_image_data(&bajty)?;
    Ok(())
}
