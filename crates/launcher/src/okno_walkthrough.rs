//! Okno Walkthrough #4 (ETAP R33) w wyglądzie launchera: rozdziały zwijane strzałką, kroki z polem wyboru
//! (ręczne odhaczanie), teleport „→ mapa” przy kroku i siatka postępu jak „contributions” na `GitHubie`. Układ jak
//! `OknoWalkthrough` w PyRed (`walkthrough_window.py`), kontrolki według `docs/DESIGN_SPEC.md` (MP `CheckBox`,
//! pasek postępu).
//!
//! Okno jest niemodalne i nie blokuje gry. Warunki kroków sprawdza [`crate::walkthrough::Postep::obserwuj`]
//! z każdą klatką okna — także przy zamkniętym oknie; teleport to krok kolejki „Następne kroki gry” (ten sam
//! mechanizm, `HostRequest::StoryStep`).

use std::fmt::Write as _;
use std::path::PathBuf;

use eframe::egui::{
    self, Align2, CursorIcon, Rect, Sense, Shape, Stroke, Ui, UiBuilder, ViewportBuilder, ViewportId, pos2,
    text::LayoutJob, vec2,
};
use rustred_core::story::{STORY_STEPS, StepTarget};
use rustred_core::walkthrough::WALKTHROUGH;

use crate::gra::Gra;
use crate::kontrolki::{akapit, karta, naglowek_sekcji, odstep, szerokosc, wysokosc_wiersza};
use crate::motyw::{
    BIALY, BRZEG_WALKTHROUGH, Czcionka, KARTA_SIATKI, KARTA_WALKTHROUGH, OKNO_WALKTHROUGH, PASEK_POSTEPU,
    POLE_ZAZNACZENIA, Paleta, SIATKA, WCIECIE_ETYKIETY, WIERSZ_WALKTHROUGH, zmieszaj,
};
use crate::rysunek::{self, Ikona};
use crate::teksty::{Teksty, TekstyWalkthrough};
use crate::walkthrough::{Postep, kroki, liczba_krokow};

/// Stan okna Walkthrough.
#[derive(Debug)]
pub struct Walkthrough {
    /// Czy okno jest otwarte.
    pub otwarty: bool,
    /// Ukończone kroki.
    postep: Postep,
    /// Zwinięte rozdziały.
    zwiniete: Vec<bool>,
    /// Plik stanu (`walkthrough.txt`); `None` — stan tylko do zamknięcia okna (brak katalogu danych, zrzuty).
    plik: Option<PathBuf>,
}

impl Walkthrough {
    /// Stan z pliku `plik` (brak pliku — pusty); błąd odczytu zwraca opis, stan jest wtedy pusty.
    #[must_use]
    pub fn nowy(plik: Option<PathBuf>) -> (Self, Option<String>) {
        let (postep, blad) = match plik.as_deref().map(crate::walkthrough::wczytaj) {
            Some(Ok(postep)) => (postep, None),
            Some(Err(blad)) => (Postep::nowy(), Some(blad)),
            None => (Postep::nowy(), None),
        };
        let stan = Self {
            otwarty: false,
            postep,
            zwiniete: vec![false; WALKTHROUGH.len()],
            plik,
        };
        (stan, blad)
    }

    /// Sprawdza warunki kroków z działającą grą (każda klatka okna); zapisuje plik, gdy coś doszło. Zwraca opis
    /// błędu zapisu.
    pub fn obserwuj(&mut self, gra: Option<&Gra>) -> Option<String> {
        let gra = gra?;
        let w = &gra.wspolne;
        let mapa = w
            .stan
            .lock()
            .ok()
            .and_then(|s| s.as_ref().map(|s| s.mapa.clone()));
        let postep = w.postep.lock().ok().and_then(|p| p.clone());
        let kroki_gry = w.walkthrough.lock().map_or_default(|k| k.clone());
        if self.postep.obserwuj(&kroki_gry, postep.as_ref(), mapa.as_deref()) {
            return self.zapisz();
        }
        None
    }

    /// Zapisuje stan (zapis atomowy); zwraca opis błędu.
    fn zapisz(&self) -> Option<String> {
        let sciezka = self.plik.as_ref()?;
        crate::walkthrough::zapisz(sciezka, &self.postep).err()
    }

    /// Okno (osobne okno systemowe, niemodalne). Zwraca numer kroku kolejki do teleportu i opis błędu zapisu.
    pub fn pokaz(
        &mut self,
        ctx: &egui::Context,
        p: &Paleta,
        t: &'static Teksty,
    ) -> (Option<usize>, Option<String>) {
        if !self.otwarty {
            return (None, None);
        }
        let mut wynik = (None, None);
        let budowa = ViewportBuilder::default()
            .with_title(t.walkthrough.pozycja)
            .with_inner_size(OKNO_WALKTHROUGH)
            .with_min_inner_size([OKNO_WALKTHROUGH[0], OKNO_WALKTHROUGH[1] / 2.0]);
        ctx.show_viewport_immediate(ViewportId::from_hash_of("walkthrough"), budowa, |ui, klasa| {
            if klasa == egui::ViewportClass::EmbeddedWindow {
                ui.set_min_size(vec2(OKNO_WALKTHROUGH[0], OKNO_WALKTHROUGH[1]));
            }
            ui.painter().rect_filled(ui.max_rect(), 0.0, p.tlo);
            if ui.input(|i| i.viewport().close_requested() || i.key_pressed(egui::Key::Escape)) {
                self.otwarty = false;
            }
            let r = ui.max_rect();
            let (brzeg_x, brzeg_y) = BRZEG_WALKTHROUGH;
            let kolumna = Rect::from_min_max(
                pos2(r.min.x + brzeg_x, r.min.y + brzeg_y),
                pos2(r.max.x - brzeg_x, r.max.y),
            );
            ui.scope_builder(UiBuilder::new().max_rect(kolumna), |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("walkthrough_okno")
                    .auto_shrink([false, false])
                    .show(ui, |ui| wynik = self.tresc(ui, p, &t.walkthrough));
            });
        });
        wynik
    }

    /// Tytuł, podsumowanie z paskiem postępu, lista rozdziałów i siatka.
    fn tresc(&mut self, ui: &mut Ui, p: &Paleta, t: &TekstyWalkthrough) -> (Option<usize>, Option<String>) {
        tytul(ui, p, t.tytul, t.tytul_akcent);
        let ile = self.postep.ile_ukonczonych();
        let wszystkie = liczba_krokow();
        let mut opis = format!("{ile} {} {wszystkie} {}", t.z_krokow[0], t.z_krokow[1]);
        match self.postep.nastepny().and_then(|n| t.kroki.get(n)) {
            Some(krok) => {
                let _ = write!(opis, "  ·  {}{krok}", t.teraz);
            }
            None => {
                let _ = write!(opis, "  ·  {}", t.wszystko);
            }
        }
        odstep(ui, 4.0);
        akapit(ui, &opis, Czcionka::Podtytul, p.tekst_drugi);
        odstep(ui, 6.0);
        pasek_postepu(ui, p, ile, wszystkie);
        odstep(ui, 6.0);
        akapit(ui, t.opis, Czcionka::Opis, p.tekst_drugi);
        let mut teleport = None;
        let mut zmiana = false;
        karta(ui, p, KARTA_WALKTHROUGH.0, Some(KARTA_WALKTHROUGH.1), |ui| {
            egui::ScrollArea::vertical()
                .id_salt("walkthrough_lista")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let (k, z) = self.lista(ui, p, t);
                    teleport = k;
                    zmiana = z;
                });
        });
        odstep(ui, 12.0 - crate::motyw::MARGINES_CIENIA);
        let link = self.postep.ma_ukonczone().then_some(t.od_nowa);
        if naglowek_sekcji(ui, p, t.postep, link) {
            self.postep.od_nowa();
            zmiana = true;
        }
        karta(ui, p, KARTA_SIATKI, None, |ui| self.siatka(ui, p, t));
        let blad = if zmiana { self.zapisz() } else { None };
        (teleport, blad)
    }

    /// Lista rozdziałów i kroków. Zwraca krok kolejki do teleportu i czy zmieniono odhaczenia.
    fn lista(&mut self, ui: &mut Ui, p: &Paleta, t: &TekstyWalkthrough) -> (Option<usize>, bool) {
        let (wciecie, pole, za_polem, nad_rozdzialem, odstep_wiersza) = WIERSZ_WALKTHROUGH;
        let nastepny = self.postep.nastepny();
        let mut teleport = None;
        let mut przelacz = None;
        let mut numer = 0;
        for (c, rozdzial) in WALKTHROUGH.iter().enumerate() {
            let gotowe = (numer..numer + rozdzial.steps.len())
                .filter(|&n| self.postep.ukonczony(n))
                .count();
            let tytul = t.rozdzialy.get(c).copied().unwrap_or("?");
            if c > 0 {
                odstep(ui, nad_rozdzialem);
            }
            let wys = wysokosc_wiersza(ui, Czcionka::Pozycja);
            let (rect, odp) = ui.allocate_exact_size(vec2(ui.available_width(), wys), Sense::click());
            let zwiniety = self.zwiniete.get(c).copied().unwrap_or(false);
            let malarz = ui.painter();
            trojkat(malarz, pos2(rect.min.x + 8.0, rect.center().y), zwiniety, p.tekst);
            let x = rect.min.x + 20.0;
            malarz.text(
                pos2(x, rect.center().y),
                Align2::LEFT_CENTER,
                tytul,
                Czcionka::Pozycja.id(),
                if odp.hovered() { p.akcent } else { p.tekst },
            );
            malarz.text(
                pos2(
                    x + szerokosc(ui, tytul, Czcionka::Pozycja) + 12.0,
                    rect.center().y,
                ),
                Align2::LEFT_CENTER,
                format!("{gotowe}/{}", rozdzial.steps.len()),
                Czcionka::KodMaly.id(),
                p.tekst_drugi,
            );
            if odp.on_hover_cursor(CursorIcon::PointingHand).clicked()
                && let Some(z) = self.zwiniete.get_mut(c)
            {
                *z = !*z;
            }
            if zwiniety {
                numer += rozdzial.steps.len();
                continue;
            }
            for def in rozdzial.steps {
                let n = numer;
                numer += 1;
                let story = STORY_STEPS.iter().position(|s| s.key == def.key);
                let cel = story
                    .and_then(|s| STORY_STEPS.get(s))
                    .and_then(|s| mapa_celu(s.target));
                let link = cel.map(|m| format!("→ {}", crate::okno::nazwa_mapy(m)));
                let wiersz = Wiersz {
                    tekst: t.kroki.get(n).copied().unwrap_or("?"),
                    link: link.as_deref(),
                    zrobiony: self.postep.ukonczony(n),
                    nastepny: nastepny == Some(n),
                };
                let (klik_pola, klik_linku) =
                    wiersz_kroku(ui, p, &wiersz, (wciecie, pole, za_polem, odstep_wiersza));
                if klik_pola {
                    przelacz = Some(n);
                }
                if klik_linku {
                    teleport = story;
                }
            }
        }
        let zmiana = przelacz.is_some_and(|n| self.postep.przelacz(n));
        (teleport, zmiana)
    }

    /// Siatka jak „contributions”: kwadrat = krok, kolor = rozdział ukończonego kroku, obrys = następny krok;
    /// pod nią legenda „Mniej … Więcej” (`rysuj_siatke` w PyRed).
    fn siatka(&self, ui: &mut Ui, p: &Paleta, t: &TekstyWalkthrough) {
        let (kolumny, kafelek, przerwa, promien, kwadrat, krok_legendy, start_legendy) = SIATKA;
        let wszystkie = liczba_krokow();
        let rzedy = wszystkie.div_ceil(kolumny);
        let pole = kafelek + przerwa;
        #[allow(clippy::cast_precision_loss)] // najwyżej kilka rzędów i kolumn
        let wys = rzedy as f32 * pole + 26.0;
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), wys), Sense::hover());
        let malarz = ui.painter();
        let puste = zmieszaj(p.karta, p.tekst_drugi, 0.12);
        let odcienie = [0.45, 0.7, 0.85, 1.0].map(|u| zmieszaj(p.akcent_tlo, p.akcent, u));
        let nastepny = self.postep.nastepny();
        for (i, (rozdzial, _)) in kroki().enumerate() {
            #[allow(clippy::cast_precision_loss)]
            let (x, y) = ((i % kolumny) as f32 * pole, (i / kolumny) as f32 * pole);
            let kwadrat_kroku = Rect::from_min_size(rect.min + vec2(x, y), vec2(kafelek, kafelek));
            let kolor = if self.postep.ukonczony(i) {
                odcienie
                    .get(rozdzial % odcienie.len())
                    .copied()
                    .unwrap_or(p.akcent)
            } else {
                puste
            };
            if nastepny == Some(i) {
                rysunek::prostokat_obrys(malarz, kwadrat_kroku, promien, kolor, p.akcent, 2.0);
            } else {
                rysunek::prostokat(malarz, kwadrat_kroku, promien, kolor);
            }
        }
        #[allow(clippy::cast_precision_loss)]
        let y = rect.min.y + rzedy as f32 * pole + 6.0;
        malarz.text(
            pos2(rect.min.x, y + kwadrat / 2.0),
            Align2::LEFT_CENTER,
            t.mniej,
            Czcionka::Maly.id(),
            p.tekst_drugi,
        );
        let mut x = rect.min.x + start_legendy;
        for kolor in std::iter::once(puste).chain(odcienie) {
            rysunek::prostokat(
                malarz,
                Rect::from_min_size(pos2(x, y), vec2(kwadrat, kwadrat)),
                promien,
                kolor,
            );
            x += krok_legendy;
        }
        malarz.text(
            pos2(x + 4.0, y + kwadrat / 2.0),
            Align2::LEFT_CENTER,
            t.wiecej,
            Czcionka::Maly.id(),
            p.tekst_drugi,
        );
    }
}

/// Jeden krok listy.
#[derive(Debug)]
struct Wiersz<'a> {
    /// Treść kroku.
    tekst: &'a str,
    /// Napis teleportu („→ mapa”), gdy krok ma miejsce.
    link: Option<&'a str>,
    /// Krok ukończony (przekreślony, `tekst_drugi`).
    zrobiony: bool,
    /// Pierwszy nieukończony krok (tło `akcent_tlo`).
    nastepny: bool,
}

/// Rysuje krok: pole wyboru, treść (zawijana) i link teleportu. Zwraca kliknięcie pola i linku.
fn wiersz_kroku(ui: &mut Ui, p: &Paleta, w: &Wiersz<'_>, wymiary: (f32, f32, f32, f32)) -> (bool, bool) {
    let (wciecie, pole, za_polem, odstep_wiersza) = wymiary;
    let szer = ui.available_width();
    let x_tekstu = wciecie + pole + za_polem;
    let szer_linku = w.link.map_or(0.0, |l| szerokosc(ui, l, Czcionka::KodMaly) + 12.0);
    let kolor = if w.zrobiony { p.tekst_drugi } else { p.tekst };
    let mut job = LayoutJob::single_section(
        w.tekst.to_owned(),
        egui::TextFormat {
            font_id: Czcionka::PozycjaZwykla.id(),
            color: kolor,
            strikethrough: if w.zrobiony {
                Stroke::new(1.0, p.tekst_drugi)
            } else {
                Stroke::NONE
            },
            ..Default::default()
        },
    );
    job.wrap.max_width = (szer - x_tekstu - szer_linku - WCIECIE_ETYKIETY).max(40.0);
    let galeria = ui.painter().layout_job(job);
    let wys = galeria.size().y.max(pole) + 2.0 * odstep_wiersza;
    let (rect, _) = ui.allocate_exact_size(vec2(szer, wys), Sense::hover());
    if w.nastepny {
        rysunek::prostokat(ui.painter(), rect, POLE_ZAZNACZENIA.0, p.akcent_tlo);
    }
    let kwadrat = Rect::from_min_size(
        pos2(rect.min.x + wciecie, rect.center().y - pole / 2.0),
        vec2(pole, pole),
    );
    let odp_pola = ui
        .interact(kwadrat, ui.make_persistent_id(("pole", w.tekst)), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    pole_zaznaczenia(ui, p, kwadrat, w.zrobiony, odp_pola.hovered());
    let y_tekstu = rect.center().y - galeria.size().y / 2.0;
    ui.painter()
        .galley(pos2(rect.min.x + x_tekstu, y_tekstu), galeria, kolor);
    let mut klik_linku = false;
    if let Some(link) = w.link {
        let obszar = Rect::from_min_max(pos2(rect.max.x - szer_linku, rect.min.y), rect.max);
        let odp = ui
            .interact(obszar, ui.make_persistent_id(("link", w.tekst)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        ui.painter().text(
            pos2(obszar.max.x - WCIECIE_ETYKIETY, obszar.center().y),
            Align2::RIGHT_CENTER,
            link,
            Czcionka::KodMaly.id(),
            if odp.hovered() { p.akcent_mocny } else { p.akcent },
        );
        klik_linku = odp.clicked();
    }
    (odp_pola.clicked(), klik_linku)
}

/// Pole wyboru (MP `CheckBox`): włączone — pełny `akcent` z białym ✓; wyłączone — `karta` z obrysem `linia` 1,5
/// (najechanie: obrys `akcent`).
fn pole_zaznaczenia(ui: &Ui, p: &Paleta, r: Rect, wlaczone: bool, najechane: bool) {
    let (promien, grubosc) = POLE_ZAZNACZENIA;
    let malarz = ui.painter();
    if wlaczone {
        rysunek::prostokat(malarz, r, promien, p.akcent);
        rysunek::ikona(malarz, Ikona::Zaznaczenie, r.center(), 14.0, BIALY, p.akcent);
    } else {
        let obrys = if najechane { p.akcent } else { p.linia };
        rysunek::prostokat_obrys(malarz, r, promien, p.karta, obrys, grubosc);
    }
}

/// Strzałka rozdziału: w dół (rozwinięty, `▾`) albo w prawo (zwinięty, `▸`) — rysowana, bo znaków nie ma w SF.
fn trojkat(malarz: &egui::Painter, c: egui::Pos2, zwiniety: bool, kolor: egui::Color32) {
    let s = 4.0;
    let punkty = if zwiniety {
        vec![
            pos2(c.x - s * 0.6, c.y - s),
            pos2(c.x + s * 0.8, c.y),
            pos2(c.x - s * 0.6, c.y + s),
        ]
    } else {
        vec![
            pos2(c.x - s, c.y - s * 0.6),
            pos2(c.x + s, c.y - s * 0.6),
            pos2(c.x, c.y + s * 0.8),
        ]
    };
    malarz.add(Shape::convex_polygon(punkty, kolor, Stroke::NONE));
}

/// Pasek postępu (MP `Sidebar.swift:100–110`): tor `linia` 0,8 — kapsuła; wypełnienie gradientem
/// `akcent_mocny → akcent`, najmniej 4 px.
fn pasek_postepu(ui: &mut Ui, p: &Paleta, ile: usize, wszystkie: usize) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), PASEK_POSTEPU), Sense::hover());
    let tor = rect.shrink2(vec2(WCIECIE_ETYKIETY, 0.0));
    let promien = PASEK_POSTEPU / 2.0;
    rysunek::prostokat(ui.painter(), tor, promien, zmieszaj(p.tlo, p.linia, 0.8));
    if ile == 0 || wszystkie == 0 {
        return;
    }
    #[allow(clippy::cast_precision_loss)] // najwyżej kilkadziesiąt kroków
    let udzial = ile as f32 / wszystkie as f32;
    let szer = (tor.width() * udzial).max(PASEK_POSTEPU);
    let wypelnienie = Rect::from_min_size(tor.min, vec2(szer, PASEK_POSTEPU));
    rysunek::gradient_poziomy(ui.painter(), wypelnienie, promien, p.akcent_mocny, p.akcent);
}

/// Tytuł okna z dwóch części (druga w kolorze akcentu), jak w edytorze save'ów.
pub fn tytul(ui: &mut Ui, p: &Paleta, pierwsza: &str, druga: &str) {
    let wys = wysokosc_wiersza(ui, Czcionka::Tytul);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), wys), Sense::hover());
    let x = rect.min.x + WCIECIE_ETYKIETY;
    let szer = szerokosc(ui, pierwsza, Czcionka::Tytul);
    let malarz = ui.painter();
    malarz.text(
        pos2(x, rect.center().y),
        Align2::LEFT_CENTER,
        pierwsza,
        Czcionka::Tytul.id(),
        p.tekst,
    );
    malarz.text(
        pos2(x + szer, rect.center().y),
        Align2::LEFT_CENTER,
        druga,
        Czcionka::Tytul.id(),
        p.akcent,
    );
}

/// Mapa miejsca kroku kolejki (do napisu „→ mapa”); etapy intro nie mają mapy.
fn mapa_celu(cel: StepTarget) -> Option<&'static str> {
    match cel {
        StepTarget::Intro(_) => None,
        StepTarget::At(mapa, ..) | StepTarget::Warp(mapa, _) | StepTarget::Map(mapa) => Some(mapa),
    }
}

/// Walkthrough z przykładowym postępem (tylko tryb zrzutów: `RUSTRED_OKNO=walkthrough`, bez plików użytkownika).
#[cfg(feature = "zrzuty")]
impl Walkthrough {
    /// Otwiera okno z siedmioma pierwszymi krokami ukończonymi i zwiniętym ostatnim rozdziałem.
    pub fn przyklad(&mut self) {
        self.otwarty = true;
        self.plik = None;
        self.postep = Postep::nowy();
        for n in [0, 1, 2, 3, 4, 5, 9] {
            self.postep.przelacz(n);
        }
        if let Some(z) = self.zwiniete.last_mut() {
            *z = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kazdy_krok_walkthrough_ma_mape_teleportu() {
        for (_, def) in kroki() {
            let krok = STORY_STEPS.iter().find(|s| s.key == def.key).unwrap();
            assert!(mapa_celu(krok.target).is_some(), "{}", def.key);
        }
    }

    #[test]
    fn stan_z_pliku_w_tempfile_i_blad_odczytu() {
        let dir = tempfile::tempdir().unwrap();
        let plik = dir.path().join(crate::walkthrough::PLIK_WALKTHROUGH);
        let (w, blad) = Walkthrough::nowy(Some(plik.clone()));
        assert!(blad.is_none() && !w.otwarty);
        let mut postep = Postep::nowy();
        postep.przelacz(3);
        crate::walkthrough::zapisz(&plik, &postep).unwrap();
        let (w, _) = Walkthrough::nowy(Some(plik));
        assert!(w.postep.ukonczony(3));
        let (w, blad) = Walkthrough::nowy(Some(dir.path().to_path_buf()));
        assert!(blad.is_some() && !w.postep.ma_ukonczone());
    }
}
