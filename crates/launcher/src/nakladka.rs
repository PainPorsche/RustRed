//! Nakładka debugowania F1 (#13, ETAP R34): warstwy pól i obiektów na obrazie gry, legenda i HUD — jak PyRed
//! (`Overworld.draw_debug`, `overworld.py:687`; legenda `app.py:998`; HUD `hud_lines`, `game.py:70`).
//!
//! Tylko rysowanie: dane liczy wątek gry ([`rustred_core::tools::debug_overlay`], sam odczyt pamięci), okno
//! rysuje je na teksturze ekranu. Kolory są kolorami narzędzia na obrazie gry (stałe w `motyw.rs`), nie motywem UI.

use eframe::egui::{Align2, Color32, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use rustred_core::hw::{BIT_EXITING_DOOR, BIT_STANDING_ON_DOOR, BIT_STANDING_ON_WARP};
use rustred_core::tools::{DebugHud, DebugMark, DebugOverlay};

use crate::kontrolki::{przeplyw_z_wierszem, szerokosc};
use crate::motyw::{Czcionka, LEGENDA_NAKLADKI, NAKLADKA_KOLORY, NAKLADKA_POLE, Paleta, zmieszaj};
use crate::rysunek;
use crate::teksty::TekstyNakladki;

/// Rodzaje zaznaczeń w kolejności legendy i [`NAKLADKA_KOLORY`].
const RODZAJE: [DebugMark; 6] = [
    DebugMark::Blocked,
    DebugMark::Warp,
    DebugMark::Sign,
    DebugMark::Object,
    DebugMark::CutTree,
    DebugMark::Hidden,
];

/// Kolor zaznaczenia (RGBA z PyRed, przezroczystość bez mnożenia).
#[must_use]
pub fn kolor(rodzaj: DebugMark) -> Color32 {
    let indeks = RODZAJE.iter().position(|r| *r == rodzaj).unwrap_or(0);
    let [r, g, b, a] = NAKLADKA_KOLORY.get(indeks).copied().unwrap_or([0; 4]);
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

/// Czy zaznaczenie jest wypełnieniem pola (zablokowane, drzewo), a nie obrysem.
#[must_use]
pub fn wypelnione(rodzaj: DebugMark) -> bool {
    matches!(rodzaj, DebugMark::Blocked | DebugMark::CutTree)
}

/// Prostokąt pola mapy (`x`, `y`) na ekranie: obraz gry zaczyna się w `poczatek`, piksel GB = `skala` punktów.
#[must_use]
pub fn prostokat_pola(poczatek: Pos2, skala: f32, origin: (i16, i16), x: i16, y: i16) -> Rect {
    let bok = NAKLADKA_POLE.0;
    let lewo = f32::from(x) * bok - f32::from(origin.0);
    let gora = f32::from(y) * bok - f32::from(origin.1);
    Rect::from_min_size(
        pos2(poczatek.x + lewo * skala, poczatek.y + gora * skala),
        vec2(bok * skala, bok * skala),
    )
}

/// Rysuje zaznaczenia na obrazie gry `obraz` (malarz przycięty do obrazu): pola wypełnione, obiekty obrysem
/// 2 px wciętym o 2 px (piksele GB, jak PyRed). Zaznaczenia są nad sprite'ami (PyRed: pod nimi).
pub fn rysuj(malarz: &Painter, obraz: Rect, skala: f32, nakladka: &DebugOverlay) {
    let (_, wciecie, grubosc) = NAKLADKA_POLE;
    for &(x, y, rodzaj) in &nakladka.marks {
        let pole = prostokat_pola(obraz.min, skala, nakladka.origin, x, y);
        if !pole.intersects(obraz) {
            continue;
        }
        if wypelnione(rodzaj) {
            malarz.rect_filled(pole, 0.0, kolor(rodzaj));
        } else {
            malarz.rect_stroke(
                pole.shrink(wciecie * skala),
                0.0,
                Stroke::new(grubosc * skala, kolor(rodzaj)),
                StrokeKind::Inside,
            );
        }
    }
}

/// Legenda pod ekranem (PyRed `utworz_legende`): próbka 14×14 — wypełnienie `zmieszaj(karta, kolor, 0.45)` albo
/// obrys 2 px — i nazwa (`maly`, `tekst_drugi`).
pub fn legenda(ui: &mut Ui, p: &Paleta, t: &TekstyNakladki) {
    let (odstep, wiersz, nad, bok, promien, udzial) = LEGENDA_NAKLADKI;
    crate::kontrolki::odstep(ui, nad);
    przeplyw_z_wierszem(ui, wiersz, |ui| {
        ui.spacing_mut().item_spacing.x = odstep;
        for (rodzaj, nazwa) in RODZAJE.iter().zip(t.legenda) {
            let napis = format!("{nazwa}  ");
            let szer = bok + odstep + szerokosc(ui, &napis, Czcionka::Maly);
            let (rect, _) = ui.allocate_exact_size(vec2(szer, wiersz), Sense::hover());
            let probka = Rect::from_min_size(pos2(rect.min.x, rect.center().y - bok / 2.0), vec2(bok, bok));
            let [czer, ziel, nieb, _] = kolor(*rodzaj).to_srgba_unmultiplied();
            let pelny = Color32::from_rgb(czer, ziel, nieb);
            if wypelnione(*rodzaj) {
                rysunek::prostokat(
                    ui.painter(),
                    probka.shrink(1.0),
                    promien,
                    zmieszaj(p.karta, pelny, udzial),
                );
            } else {
                rysunek::prostokat_obrys(ui.painter(), probka.shrink(2.0), promien, p.karta, pelny, 2.0);
            }
            ui.painter().text(
                pos2(probka.max.x + odstep, rect.center().y),
                Align2::LEFT_CENTER,
                napis,
                Czcionka::Maly.id(),
                p.tekst_drugi,
            );
        }
    });
}

/// Linie HUD-u (PyRed `hud_lines`): mapa i pozycja, tileset i kafelek pod graczem, flagi ruchu, liczniki
/// animacji, pole przed graczem, `hJoyHeld`.
#[must_use]
pub fn linie_hud(t: &TekstyNakladki, h: &DebugHud) -> Vec<String> {
    let [zewnetrzna, wewnetrzna] = t.zewnetrzna;
    let [wolny, zablokowany] = t.wolny;
    let flagi: Vec<&str> = [
        (
            "STANDING_ON_WARP",
            h.movement_flags & (1 << BIT_STANDING_ON_WARP) != 0,
        ),
        (
            "STANDING_ON_DOOR",
            h.movement_flags & (1 << BIT_STANDING_ON_DOOR) != 0,
        ),
        ("EXITING_DOOR", h.movement_flags & (1 << BIT_EXITING_DOOR) != 0),
        ("SCRIPTED", h.scripted),
    ]
    .into_iter()
    .filter_map(|(nazwa, wl)| wl.then_some(nazwa))
    .collect();
    vec![
        format!(
            "{}  X {}  Y {}  wLastMap {}",
            h.map,
            h.x,
            h.y,
            h.last_map.as_deref().unwrap_or("-")
        ),
        format!(
            "tileset {}  {}  {} {:#04x}{}",
            h.tileset,
            if h.outside { zewnetrzna } else { wewnetrzna },
            t.pod_graczem,
            h.tile,
            if h.door {
                format!("  {}", t.drzwi)
            } else {
                String::new()
            }
        ),
        format!(
            "wMovementFlags: {}",
            if flagi.is_empty() {
                "-".to_owned()
            } else {
                flagi.join(" ")
            }
        ),
        format!(
            "wWalkCounter {}  anim {}  img {:#04x}",
            h.walk_counter, h.anim, h.image
        ),
        format!(
            "{} ({}, {}) {} {:#04x} {}",
            t.przed_graczem,
            h.front.0,
            h.front.1,
            t.kafelek,
            h.front_tile,
            if h.front_passable { wolny } else { zablokowany }
        ),
        format!("hJoyHeld {:08b}", h.joy_held),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hud() -> DebugHud {
        DebugHud {
            map: "PalletTown".into(),
            x: 5,
            y: 6,
            last_map: None,
            tileset: "Overworld".into(),
            outside: true,
            tile: 0x2C,
            door: false,
            movement_flags: 1 << BIT_STANDING_ON_DOOR,
            scripted: true,
            walk_counter: 0,
            anim: 3,
            image: 0x0A,
            front: (5, 7),
            front_tile: 0x10,
            front_passable: false,
            joy_held: 0b1000_0001,
        }
    }

    #[test]
    fn hud_jak_pyred() {
        let t = &crate::teksty::Jezyk::Pl.teksty().nakladka;
        let linie = linie_hud(t, &hud());
        assert_eq!(
            linie,
            [
                "PalletTown  X 5  Y 6  wLastMap -",
                "tileset Overworld  zewnętrzna  kafelek pod graczem 0x2c",
                "wMovementFlags: STANDING_ON_DOOR SCRIPTED",
                "wWalkCounter 0  anim 3  img 0x0a",
                "przed graczem (5, 7) kafelek 0x10 zablokowany",
                "hJoyHeld 10000001",
            ]
        );
        let mut h = hud();
        h.door = true;
        h.movement_flags = 0;
        h.scripted = false;
        h.last_map = Some("Route1".into());
        let en = linie_hud(&crate::teksty::Jezyk::En.teksty().nakladka, &h);
        assert_eq!(en[0], "PalletTown  X 5  Y 6  wLastMap Route1");
        assert!(en[1].ends_with("tile under player 0x2c  DOOR"), "{}", en[1]);
        assert_eq!(en[2], "wMovementFlags: -");
    }

    #[test]
    fn pole_na_ekranie_z_przesunieciem_i_skala() {
        // Gracz na (5, 6), stoi: lewy górny róg ekranu = ((5 − 4)·16, (6 − 4)·16); jego pole w (64, 64).
        let origin = (16, 32);
        let r = prostokat_pola(pos2(100.0, 50.0), 3.0, origin, 5, 6);
        assert_eq!(r.min, pos2(100.0 + 64.0 * 3.0, 50.0 + 64.0 * 3.0));
        assert_eq!(r.size(), vec2(48.0, 48.0));
        // Pole poza mapą (ujemne) — ujemne współrzędne względem obrazu.
        let r = prostokat_pola(pos2(0.0, 0.0), 1.0, (-24, 0), -2, 0);
        assert_eq!(r.min.x, -8.0);
    }

    #[test]
    fn kolory_i_wypelnienia_jak_pyred() {
        assert_eq!(
            kolor(DebugMark::Blocked),
            Color32::from_rgba_unmultiplied(230, 40, 70, 90)
        );
        assert_eq!(
            kolor(DebugMark::Hidden),
            Color32::from_rgba_unmultiplied(170, 60, 220, 170)
        );
        assert!(wypelnione(DebugMark::CutTree) && !wypelnione(DebugMark::Warp));
    }
}
