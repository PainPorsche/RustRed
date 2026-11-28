//! Logo w panelu bocznym i ikona aplikacji (okno, Dock).
//!
//! Domyślnie logo to rysowana wektorowo konsola przenośna ([`crate::rysunek::logo`]), a ikona aplikacji to ta sama
//! konsola zrasteryzowana na zaokrąglonym kwadracie. Jeśli obok programu (albo w bieżącym katalogu) leży lokalny plik
//! [`PLIK_LOKALNY`], launcher pokazuje go w panelu i używa jako ikony — tak właściciel używa logo z PyRed, które nie
//! trafia do repozytorium (postać Nintendo, decyzja P3 w `docs/DESIGN_SPEC.md`).

use std::path::{Path, PathBuf};

use eframe::egui::{Color32, IconData};

use crate::motyw::{self, BIALY, zmieszaj};

/// Lokalny plik logo (poza gitem), szukany jak katalog pokered.
pub const PLIK_LOKALNY: &str = "assets-lokalne/logo.png";
/// Największy przyjmowany rozmiar pliku logo.
const LIMIT_PLIKU: u64 = 8 * 1024 * 1024;
/// Największy bok obrazka logo w pikselach.
const MAX_BOK: u32 = 2048;
/// Ile katalogów nad plikiem programu przeszukać.
const GLEBOKOSC: usize = 4;
/// Nadpróbkowanie przy rasteryzacji ikony konsoli (na bok piksela).
const NADPROBKOWANIE: u8 = 4;

/// Obrazek RGBA (nieprzemnożona alfa), wiersz po wierszu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Obraz {
    /// Szerokość w pikselach.
    pub szer: u32,
    /// Wysokość w pikselach.
    pub wys: u32,
    /// Piksele RGBA.
    pub rgba: Vec<u8>,
}

impl Obraz {
    /// Ikona okna dla `eframe`.
    #[must_use]
    pub fn ikona(&self) -> IconData {
        IconData {
            rgba: self.rgba.clone(),
            width: self.szer,
            height: self.wys,
        }
    }
}

/// Lokalne logo: [`PLIK_LOKALNY`] w bieżącym katalogu, obok programu albo w katalogach nad nim; `None`, gdy go nie
/// ma albo jest nieprawidłowy (zły PNG, za duży, nie zwykły plik).
#[must_use]
pub fn wczytaj_lokalne() -> Option<Obraz> {
    let mut kandydaci = vec![PathBuf::from(PLIK_LOKALNY)];
    if let Some(katalog) = std::env::current_exe()
        .ok()
        .and_then(|e| e.canonicalize().ok())
        .and_then(|e| e.parent().map(Path::to_path_buf))
    {
        kandydaci.extend(
            katalog
                .ancestors()
                .take(GLEBOKOSC + 1)
                .map(|k| k.join(PLIK_LOKALNY)),
        );
    }
    kandydaci.iter().find_map(|sciezka| dekoduj(sciezka))
}

/// Czyta PNG jako RGBA z limitami (zwykły plik, rozmiar, wymiary).
fn dekoduj(sciezka: &Path) -> Option<Obraz> {
    let bajty = rustred_asm::fs::read_regular_file(sciezka, LIMIT_PLIKU).ok()?;
    let mut dekoder = png::Decoder::new_with_limits(
        std::io::Cursor::new(bajty),
        png::Limits {
            bytes: usize::try_from(MAX_BOK * MAX_BOK * 4).ok()?,
        },
    );
    dekoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut czytnik = dekoder.read_info().ok()?;
    let mut bufor = vec![0_u8; czytnik.output_buffer_size()?];
    let klatka = czytnik.next_frame(&mut bufor).ok()?;
    let (szer, wys) = (klatka.width, klatka.height);
    if szer == 0 || wys == 0 || szer > MAX_BOK || wys > MAX_BOK {
        return None;
    }
    let piksele = bufor.get(..klatka.buffer_size())?;
    let rgba = match klatka.color_type {
        png::ColorType::Rgba => piksele.to_vec(),
        png::ColorType::GrayscaleAlpha => piksele
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|&[jasnosc, alfa]| [jasnosc, jasnosc, jasnosc, alfa])
            .collect(),
        _ => return None,
    };
    Some(Obraz { szer, wys, rgba })
}

/// Ikona aplikacji z konsoli przenośnej (jak [`crate::rysunek::logo`]) na zaokrąglonym kwadracie w kolorach panelu.
#[must_use]
pub fn ikona_konsoli() -> Obraz {
    let paleta = motyw::JASNY;
    let bok = motyw::IKONA;
    let gestosc = f32::from(NADPROBKOWANIE);
    let bok_f = f32::from(u16::try_from(bok).unwrap_or(u16::MAX));
    let kolory = Kolory {
        tlo: (paleta.panel_gora, paleta.panel_dol),
        konsola: (paleta.akcent_miekki, paleta.akcent_mocny),
        jasny: zmieszaj(paleta.panel_gora, BIALY, 0.6),
    };
    let mut rgba = Vec::with_capacity(usize::try_from(bok * bok * 4).unwrap_or(0));
    for wiersz in 0..u16::try_from(bok).unwrap_or(0) {
        for kolumna in 0..u16::try_from(bok).unwrap_or(0) {
            let mut suma = [0.0_f32; 4];
            for pod_y in 0..NADPROBKOWANIE {
                for pod_x in 0..NADPROBKOWANIE {
                    let px = (f32::from(kolumna) + (f32::from(pod_x) + 0.5) / gestosc) / bok_f;
                    let py = (f32::from(wiersz) + (f32::from(pod_y) + 0.5) / gestosc) / bok_f;
                    let kolor = probka(px, py, &kolory);
                    let alfa = f32::from(kolor.a()) / 255.0;
                    suma[0] += f32::from(kolor.r()) * alfa;
                    suma[1] += f32::from(kolor.g()) * alfa;
                    suma[2] += f32::from(kolor.b()) * alfa;
                    suma[3] += alfa;
                }
            }
            let alfa = suma[3] / (gestosc * gestosc);
            for kanal in &suma[..3] {
                let wartosc = if suma[3] > 0.0 { kanal / suma[3] } else { 0.0 };
                rgba.push(na_bajt(wartosc));
            }
            rgba.push(na_bajt(alfa * 255.0));
        }
    }
    Obraz {
        szer: bok,
        wys: bok,
        rgba,
    }
}

/// Wartość 0–255 jako bajt (zaokrąglona i przycięta).
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // po `clamp(0, 255)` wartość mieści się w bajcie
fn na_bajt(wartosc: f32) -> u8 {
    wartosc.round().clamp(0.0, 255.0) as u8
}

/// Kolory ikony konsoli.
struct Kolory {
    /// Tło zaokrąglonego kwadratu (góra, dół).
    tlo: (Color32, Color32),
    /// Obudowa konsoli (góra, dół).
    konsola: (Color32, Color32),
    /// Jasne elementy: krzyżak, przyciski, ekran.
    jasny: Color32,
}

/// Kolor ikony w punkcie (`px`, `py`) ∈ [0, 1]² (bez wygładzania — robi je nadpróbkowanie).
fn probka(px: f32, py: f32, kolory: &Kolory) -> Color32 {
    // Zaokrąglony kwadrat ikony (margines 9 %, promień 20 % — jak ikona PyRed i Strings Findera).
    if !w_zaokraglonym(px, py, (0.09, 0.09, 0.91, 0.91), 0.82 * 0.2) {
        return Color32::TRANSPARENT;
    }
    let tlo = zmieszaj(kolory.tlo.0, kolory.tlo.1, f64::from((py - 0.09) / 0.82));
    // Obudowa konsoli 0,56 × 0,72 na środku.
    let (lewo, gora, szer, wys) = (0.22, 0.14, 0.56, 0.72);
    if !w_zaokraglonym(px, py, (lewo, gora, lewo + szer, gora + wys), szer * 0.16) {
        return tlo;
    }
    let (jasny, mocny) = (kolory.jasny, kolory.konsola.1);
    let (u, v) = ((px - lewo) / szer, (py - gora) / szer);
    let linia = |numer: f32| (v - (0.28 + 0.12 * numer)).abs() < 0.025 && u > 0.26 && u < 0.64 - 0.16 * numer;
    if linia(0.0) {
        return zmieszaj(jasny, mocny, 0.55);
    }
    if linia(1.0) {
        return zmieszaj(jasny, mocny, 0.35);
    }
    if w_zaokraglonym(u, v, (0.14, 0.12, 0.86, 0.62), 0.06) {
        return zmieszaj(jasny, mocny, 0.12);
    }
    let dol = wys / szer;
    let (krzyz_x, krzyz_y) = (0.3, dol - 0.3);
    let krzyzak = ((u - krzyz_x).abs() < 0.1 && (v - krzyz_y).abs() < 0.035)
        || ((v - krzyz_y).abs() < 0.1 && (u - krzyz_x).abs() < 0.035);
    let przycisk = [(0.64, 0.25), (0.78, 0.36)]
        .iter()
        .any(|&(bx, by)| (u - bx).hypot(v - (dol - by)) < 0.055);
    if krzyzak || przycisk {
        return jasny;
    }
    zmieszaj(kolory.konsola.0, mocny, f64::from((py - gora) / wys))
}

/// Czy punkt (`px`, `py`) leży w zaokrąglonym prostokącie (lewo, góra, prawo, dół) o promieniu `promien`.
fn w_zaokraglonym(px: f32, py: f32, (lewo, gora, prawo, dol): (f32, f32, f32, f32), promien: f32) -> bool {
    if px < lewo || px > prawo || py < gora || py > dol {
        return false;
    }
    let dx = (lewo + promien - px).max(px - (prawo - promien)).max(0.0);
    let dy = (gora + promien - py).max(py - (dol - promien)).max(0.0);
    dx * dx + dy * dy <= promien * promien
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ikona_konsoli_ma_przezroczyste_rogi_i_pelny_srodek() {
        let ikona = ikona_konsoli();
        assert_eq!(ikona.rgba.len(), (ikona.szer * ikona.wys * 4) as usize);
        assert_eq!(ikona.rgba[3], 0); // lewy górny róg
        let srodek = ((ikona.wys / 2 * ikona.szer + ikona.szer / 2) * 4) as usize;
        assert_eq!(ikona.rgba[srodek + 3], 255);
    }

    #[test]
    fn zly_plik_logo_jest_pomijany() {
        let katalog = tempfile::tempdir().unwrap();
        let plik = katalog.path().join("logo.png");
        std::fs::write(&plik, b"nie png").unwrap();
        assert!(dekoduj(&plik).is_none());
        assert!(dekoduj(&katalog.path().join("brak.png")).is_none());
    }
}
