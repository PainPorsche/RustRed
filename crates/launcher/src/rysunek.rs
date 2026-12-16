//! Rysowanie na `Painter` 1:1 z funkcjami Strings Finder / PyRed (`rysuj_prostokat`, `rysuj_cien`,
//! `rysuj_gradient_poziomy`, fale nagłówka, `rysuj_logo`, `rysuj_ikone`) — `docs/DESIGN_SPEC.md` §3, §5, §9.

use eframe::egui::{Color32, ColorImage, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, pos2, vec2};

use crate::motyw::{BIALY, Paleta, SZEROKOSC_PANELU, WYSOKOSC_NAGLOWKA_PANELU, zmieszaj};

/// Zaokrąglony prostokąt wypełniony (`rysuj_prostokat` bez obrysu).
pub fn prostokat(p: &Painter, r: Rect, promien: f32, kolor: Color32) {
    p.rect_filled(r, promien, kolor);
}

/// Zaokrąglony prostokąt z obrysem (`rysuj_prostokat(…, obrys=…, grubosc=…)`).
pub fn prostokat_obrys(p: &Painter, r: Rect, promien: f32, kolor: Color32, obrys: Color32, grubosc: f32) {
    p.rect(r, promien, kolor, Stroke::new(grubosc, obrys), StrokeKind::Inside);
}

/// Parametry cienia (`rysuj_cien`): tło pod cieniem, kolor cienia, krycie, rozmycie, przesunięcie w dół.
#[derive(Debug, Clone, Copy)]
pub struct Cien {
    /// Kolor tła, na którym leży cień.
    pub tlo: Color32,
    /// Kolor cienia (czarny albo akcent).
    pub kolor: Color32,
    /// Krycie najciemniejszej warstwy.
    pub krycie: f64,
    /// Rozmycie.
    pub rozmycie: f32,
    /// Przesunięcie w dół.
    pub przesuniecie: f32,
}

/// Kształty cienia: 5 warstw coraz ciemniejszych i węższych (`strings_finder_gui.py:306–312`).
#[must_use]
pub fn ksztalty_cienia(r: Rect, promien: f32, c: Cien) -> Vec<Shape> {
    const WARSTWY: u8 = 5;
    (1..=WARSTWY)
        .map(|numer| {
            let rozszerzenie = c.rozmycie * 0.7 * f32::from(WARSTWY - numer) / f32::from(WARSTWY);
            let kolor = zmieszaj(c.tlo, c.kolor, c.krycie * f64::from(numer) / f64::from(WARSTWY));
            let prostokat = r.expand(rozszerzenie).translate(vec2(0.0, c.przesuniecie));
            Shape::rect_filled(prostokat, promien + rozszerzenie, kolor)
        })
        .collect()
}

/// Cień pod prostokątem.
pub fn cien(p: &Painter, r: Rect, promien: f32, c: Cien) {
    p.extend(ksztalty_cienia(r, promien, c));
}

/// Poziomy gradient przycięty do zaokrąglenia (`rysuj_gradient_poziomy`, `strings_finder_gui.py:296–303`).
pub fn gradient_poziomy(p: &Painter, r: Rect, promien: f32, od: Color32, do_: Color32) {
    let mut mesh = Mesh::default();
    let kolumny = r.width().floor().max(1.0);
    let mut i = 0.0_f32;
    while i < kolumny {
        let x = r.min.x + i + 0.5;
        let odleglosc = (r.min.x + promien - x).max(x - (r.max.x - promien)).max(0.0);
        let wciecie = if odleglosc > 0.0 {
            promien - (promien * promien - odleglosc * odleglosc).max(0.0).sqrt()
        } else {
            0.0
        };
        let kolor = zmieszaj(od, do_, f64::from(i / (kolumny - 1.0).max(1.0)));
        mesh.add_colored_rect(
            Rect::from_min_max(
                pos2(r.min.x + i, r.min.y + wciecie),
                pos2(r.min.x + i + 1.0, r.max.y - wciecie),
            ),
            kolor,
        );
        i += 1.0;
    }
    p.add(Shape::mesh(mesh));
}

/// Pionowe pasy kolorów jednym kawałkiem siatki: dla każdego wiersza `y` kolor `kolor(y)`.
pub fn pasy_pionowe(p: &Painter, r: Rect, kolor: impl Fn(f32) -> Color32) {
    let mut mesh = Mesh::default();
    let mut y = r.min.y.floor();
    while y < r.max.y {
        mesh.add_colored_rect(
            Rect::from_min_max(pos2(r.min.x, y), pos2(r.max.x, y + 1.0)),
            kolor(y),
        );
        y += 1.0;
    }
    p.add(Shape::mesh(mesh));
}

/// Punkt krzywej Béziera 3. stopnia.
fn bezier(p: [(f32, f32); 4], t: f32) -> (f32, f32) {
    let u = 1.0 - t;
    let [p0, p1, p2, p3] = p;
    (
        u * u * u * p0.0 + 3.0 * u * u * t * p1.0 + 3.0 * u * t * t * p2.0 + t * t * t * p3.0,
        u * u * u * p0.1 + 3.0 * u * u * t * p1.1 + 3.0 * u * t * t * p2.1 + t * t * t * p3.1,
    )
}

/// Wysokość krzywej nad środkiem każdej kolumny (`profil_krzywej`, 600 kroków); `skala` = piksele na punkt.
fn profil_krzywej(p: [(f32, f32); 4], liczba_kolumn: usize, skala: f32) -> Vec<f32> {
    let punkty: Vec<(f32, f32)> = (0_u16..=600).map(|k| bezier(p, f32::from(k) / 600.0)).collect();
    let mut profil = Vec::with_capacity(liczba_kolumn);
    let mut indeks = 0_usize;
    let mut kolumna = 0.0_f32;
    for _ in 0..liczba_kolumn {
        let srodek = (kolumna + 0.5) / skala;
        while indeks + 2 < punkty.len() && punkty.get(indeks + 1).is_some_and(|q| q.0 < srodek) {
            indeks += 1;
        }
        let a = punkty.get(indeks).copied().unwrap_or_default();
        let b = punkty.get(indeks + 1).copied().unwrap_or_default();
        let t = if (b.0 - a.0).abs() > f32::EPSILON {
            (srodek - a.0) / (b.0 - a.0)
        } else {
            0.0
        };
        profil.push(a.1 + (b.1 - a.1) * t);
        kolumna += 1.0;
    }
    profil
}

/// Kolor gradientu nagłówka w wierszu `y` (`kolor_naglowka`).
#[must_use]
pub fn kolor_naglowka(p: &Paleta, y: f32) -> Color32 {
    zmieszaj(
        p.panel_gora,
        p.panel_dol,
        f64::from(y / (WYSOKOSC_NAGLOWKA_PANELU - 1.0)),
    )
}

/// Obraz nagłówka panelu 300×202 pt z gradientem i dwiema falami (`utworz_obraz_naglowka`), liczony w pikselach
/// ekranu (`skala` = piksele na punkt), żeby na ekranie Retina krawędzie fal były ostre.
#[must_use]
pub fn obraz_naglowka(p: &Paleta, skala: f32) -> ColorImage {
    let skala = skala.clamp(1.0, 4.0);
    // Rozmiary dodatnie i małe (≤ 1200 × 808).
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let (szer, wys) = (
        (SZEROKOSC_PANELU * skala).round() as usize,
        (WYSOKOSC_NAGLOWKA_PANELU * skala).round() as usize,
    );
    let s = SZEROKOSC_PANELU;
    let fala_1 = profil_krzywej(
        [(0.0, 60.0), (s * 0.35, 10.0), (s * 0.65, 150.0), (s, 110.0)],
        szer,
        skala,
    );
    let fala_2 = profil_krzywej(
        [(0.0, 150.0), (s * 0.4, 110.0), (s * 0.6, 250.0), (s, 200.0)],
        szer,
        skala,
    );
    let mut piksele = Vec::with_capacity(szer * wys);
    let mut wiersz = 0.0_f32;
    for _ in 0..wys {
        let y = wiersz / skala;
        let baza = kolor_naglowka(p, y);
        for x in 0..szer {
            // Pokrycie liczone w pikselach ekranu (antyaliasing krawędzi fali).
            let pokrycie =
                |fala: &[f32]| f64::from(((fala.get(x).copied().unwrap_or(0.0) - y) * skala).clamp(0.0, 1.0));
            let biel = 1.0
                - (1.0 - p.krycie_fali_1 * pokrycie(&fala_1)) * (1.0 - p.krycie_fali_2 * pokrycie(&fala_2));
            piksele.push(zmieszaj(baza, BIALY, biel));
        }
        wiersz += 1.0;
    }
    ColorImage::new([szer, wys], piksele)
}

/// Logo RustRed: konsola przenośna z gradientem (`rysuj_logo` z `widgets.py:144–173` PyRed).
pub fn logo(p: &Painter, r: Rect, od: Color32, do_: Color32, tlo: Color32) {
    let s = r.width();
    let promien = s * 0.16;
    // Obudowa: 40 poziomych pasów gradientu przyciętych do zaokrąglonego prostokąta.
    let mut mesh = Mesh::default();
    let mut y = r.min.y;
    while y < r.max.y {
        let srodek = y + 0.5;
        let numer = ((srodek - r.min.y) / r.height() * 40.0).floor().clamp(0.0, 39.0);
        let kolor = zmieszaj(od, do_, f64::from((numer + 0.5) / 40.0));
        let odleglosc = (r.min.y + promien - srodek)
            .max(srodek - (r.max.y - promien))
            .max(0.0);
        let wciecie = if odleglosc > 0.0 {
            promien - (promien * promien - odleglosc * odleglosc).max(0.0).sqrt()
        } else {
            0.0
        };
        mesh.add_colored_rect(
            Rect::from_min_max(
                pos2(r.min.x + wciecie, y),
                pos2(r.max.x - wciecie, (y + 1.0).min(r.max.y)),
            ),
            kolor,
        );
        y += 1.0;
    }
    p.add(Shape::mesh(mesh));
    let (x0, y0, wys) = (r.min.x, r.min.y, r.height());
    prostokat(
        p,
        Rect::from_min_max(
            pos2(x0 + s * 0.14, y0 + s * 0.12),
            pos2(x0 + s * 0.86, y0 + s * 0.62),
        ),
        s * 0.06,
        zmieszaj(tlo, do_, 0.12),
    );
    for (i, krycie) in [(0.0_f32, 0.55), (1.0, 0.35)] {
        let yl = y0 + s * (0.28 + 0.12 * i);
        p.line_segment(
            [pos2(x0 + s * 0.26, yl), pos2(x0 + s * (0.64 - 0.16 * i), yl)],
            Stroke::new((s * 0.05).max(2.0), zmieszaj(tlo, do_, krycie)),
        );
    }
    let (cx, cy, ramie) = (x0 + s * 0.3, y0 + wys - s * 0.3, s * 0.1);
    let krzyzak = Stroke::new(s * 0.07, tlo);
    p.line_segment([pos2(cx - ramie, cy), pos2(cx + ramie, cy)], krzyzak);
    p.line_segment([pos2(cx, cy - ramie), pos2(cx, cy + ramie)], krzyzak);
    for (bx, by) in [(0.64, 0.25), (0.78, 0.36)] {
        p.circle_filled(pos2(x0 + s * bx, y0 + wys - s * by), s * 0.055, tlo);
    }
}

/// Ikony rysowane wektorowo (`rysuj_ikone` w Strings Finder i PyRed) — tylko te, których używa RustRed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ikona {
    /// `graj` — trójkąt.
    Graj,
    /// `stop` — zaokrąglony kwadrat.
    Stop,
    /// `info` — kółko z „i”.
    Info,
    /// `mapa` — złożona mapa.
    Mapa,
    /// `pinezka`.
    Pinezka,
    /// `lista` — cztery linie.
    Lista,
    /// `strzalka` — chevron `›`.
    Strzalka,
    /// `ksiezyc`.
    Ksiezyc,
    /// `slonce`.
    Slonce,
    /// Wyjście (Zakończ) — dorysowane w tym samym stylu.
    Wyjscie,
    /// Zębatka (Ustawienia; w PyRed znak „⚙”, którego nie ma w SF Pro).
    Zebatka,
    /// Pauza (w PyRed znak „⏸”).
    Pauza,
    /// `folder` — Wczytaj grę (SF:379).
    Folder,
    /// `zapis` — Zapisz grę (SF:385).
    Zapis,
    /// `zaznaczenie` — ✓ (SF:426; pole wyboru Walkthrough, ETAP R33).
    Zaznaczenie,
    /// Dwa nachodzące okna (Osobne okno #10; w PyRed znak „⧉”, którego nie ma w SF Pro).
    OsobneOkno,
}

#[allow(clippy::too_many_lines)] // jedna tablica kształtów jak `rysuj_ikone` w Strings Finder
/// Rysuje ikonę o środku `c` i rozmiarze `rozmiar` (grubość linii `max(1.4, rozmiar / 10)`).
pub fn ikona(p: &Painter, ikona: Ikona, c: Pos2, rozmiar: f32, kolor: Color32, kolor_tla: Color32) {
    let s = rozmiar / 2.0;
    let gr = (rozmiar / 10.0).max(1.4);
    let linia = Stroke::new(gr, kolor);
    let pt = |x: f32, y: f32| pos2(c.x + s * x, c.y + s * y);
    let lamana = |punkty: &[(f32, f32)]| {
        p.add(Shape::line(
            punkty.iter().map(|&(x, y)| pt(x, y)).collect(),
            linia,
        ));
    };
    match ikona {
        Ikona::Graj => {
            p.add(Shape::convex_polygon(
                vec![pt(-0.55, -0.8), pt(0.8, 0.0), pt(-0.55, 0.8)],
                kolor,
                linia,
            ));
        }
        Ikona::Stop => prostokat(
            p,
            Rect::from_min_max(pt(-0.7, -0.7), pt(0.7, 0.7)),
            s * 0.2,
            kolor,
        ),
        Ikona::Info => {
            p.circle_stroke(c, s * 0.9, linia);
            lamana(&[(0.0, -0.1), (0.0, 0.45)]);
            p.circle_filled(pt(0.0, -0.45), gr * 0.6, kolor);
        }
        Ikona::Mapa => {
            p.add(Shape::closed_line(
                [
                    (-1.0, -0.65),
                    (-0.35, -0.9),
                    (0.35, -0.65),
                    (1.0, -0.9),
                    (1.0, 0.65),
                    (0.35, 0.9),
                    (-0.35, 0.65),
                    (-1.0, 0.9),
                ]
                .iter()
                .map(|&(x, y)| pt(x, y))
                .collect(),
                linia,
            ));
            lamana(&[(-0.35, -0.9), (-0.35, 0.65)]);
            lamana(&[(0.35, -0.65), (0.35, 0.9)]);
        }
        Ikona::Pinezka => {
            p.add(Shape::ellipse_stroke(
                pt(0.0, -0.35),
                vec2(s * 0.65, s * 0.65),
                linia,
            ));
            lamana(&[(-0.5, -0.05), (0.0, 1.0), (0.5, -0.05)]);
            p.circle_filled(pt(0.0, -0.35), s * 0.2, kolor);
        }
        Ikona::Lista => {
            for (wys, dl) in [(-0.65, 1.0), (-0.2, 0.7), (0.25, 1.0), (0.7, 0.5)] {
                lamana(&[(-0.9, wys), (-0.9 + 1.8 * dl, wys)]);
            }
        }
        Ikona::Strzalka => lamana(&[(-0.25, -0.5), (0.25, 0.0), (-0.25, 0.5)]),
        Ikona::Zaznaczenie => lamana(&[(-0.6, 0.05), (-0.2, 0.45), (0.6, -0.45)]),
        Ikona::OsobneOkno => {
            p.add(Shape::closed_line(
                vec![pt(-0.9, -0.3), pt(0.3, -0.3), pt(0.3, 0.9), pt(-0.9, 0.9)],
                linia,
            ));
            lamana(&[(-0.3, -0.3), (-0.3, -0.9), (0.9, -0.9), (0.9, 0.3), (0.3, 0.3)]);
        }
        Ikona::Ksiezyc => {
            p.circle_filled(c, s * 0.8, kolor);
            p.add(Shape::ellipse_filled(
                pt(0.4, -0.3),
                vec2(s * 0.75, s * 0.75),
                kolor_tla,
            ));
        }
        Ikona::Slonce => {
            p.circle_filled(c, s * 0.42, kolor);
            for numer in 0_u8..8 {
                let kat = std::f32::consts::FRAC_PI_4 * f32::from(numer);
                let (sin, cos) = kat.sin_cos();
                lamana(&[(cos * 0.65, sin * 0.65), (cos * 0.95, sin * 0.95)]);
            }
        }
        Ikona::Zebatka => {
            p.circle_stroke(c, s * 0.55, linia);
            p.circle_filled(c, s * 0.18, kolor);
            for numer in 0_u8..8 {
                let kat = std::f32::consts::FRAC_PI_4 * f32::from(numer);
                let (sin, cos) = kat.sin_cos();
                p.line_segment(
                    [pt(cos * 0.55, sin * 0.55), pt(cos * 0.95, sin * 0.95)],
                    Stroke::new(gr * 1.6, kolor),
                );
            }
        }
        Ikona::Pauza => {
            for x in [-0.35, 0.35] {
                prostokat(
                    p,
                    Rect::from_min_max(pt(x - 0.18, -0.7), pt(x + 0.18, 0.7)),
                    s * 0.08,
                    kolor,
                );
            }
        }
        Ikona::Folder => {
            p.add(Shape::convex_polygon(
                [
                    (-1.0, -0.65),
                    (-0.2, -0.65),
                    (0.0, -0.4),
                    (1.0, -0.4),
                    (1.0, 0.7),
                    (-1.0, 0.7),
                ]
                .iter()
                .map(|&(x, y)| pt(x, y))
                .collect(),
                kolor,
                linia,
            ));
            p.line_segment(
                [pt(-0.95, -0.15), pt(0.95, -0.15)],
                Stroke::new((gr * 0.7).max(1.0), kolor_tla),
            );
        }
        Ikona::Zapis => {
            lamana(&[(0.0, -1.0), (0.0, 0.3)]);
            lamana(&[(-0.45, -0.15), (0.0, 0.3), (0.45, -0.15)]);
            lamana(&[(-0.95, 0.1), (-0.95, 0.9), (0.95, 0.9), (0.95, 0.1)]);
        }
        Ikona::Wyjscie => {
            lamana(&[
                (0.2, -0.55),
                (0.2, -0.9),
                (-0.9, -0.9),
                (-0.9, 0.9),
                (0.2, 0.9),
                (0.2, 0.55),
            ]);
            lamana(&[(-0.35, 0.0), (0.95, 0.0)]);
            lamana(&[(0.6, -0.35), (0.95, 0.0), (0.6, 0.35)]);
        }
    }
}
