//! Kontrolki w stylu Strings Finder / PyRed (`Karta`, `Etykietka`, `PoleTekstowe`, `PrzelacznikJezyka`,
//! `PrzyciskMotywu`, nagłówki sekcji) — `docs/DESIGN_SPEC.md` §6–§7.

use eframe::egui::{
    self, Align2, Color32, CursorIcon, Rect, Response, Sense, Shape, Ui, UiBuilder, pos2, vec2,
};

use crate::motyw::{
    self, BIALY, CIEN_KARTY, CZARNY, Czcionka, ETYKIETKA, LISTA_WYBORU, MARGINES_CIENIA, POLE_TEKSTOWE,
    PROMIEN_KARTY, PRZELACZNIK_JEZYKA, PRZYCISK_MOTYWU, Paleta, WCIECIE_ETYKIETY, zmieszaj,
};
use crate::rysunek::{self, Cien, Ikona};

/// Miejsce na ikonę przed napisem etykietki.
const MIEJSCE_IKONY: f32 = 18.0;

/// Wysokość wiersza tekstu danej czcionki.
#[must_use]
pub fn wysokosc_wiersza(ui: &Ui, czcionka: Czcionka) -> f32 {
    ui.ctx().fonts_mut(|f| f.row_height(&czcionka.id()))
}

/// Szerokość napisu w danej czcionce.
#[must_use]
pub fn szerokosc(ui: &Ui, tekst: &str, czcionka: Czcionka) -> f32 {
    ui.painter()
        .layout_no_wrap(tekst.to_owned(), czcionka.id(), Color32::PLACEHOLDER)
        .size()
        .x
}

/// Skraca napis „…” w środku, żeby zmieścił się w `max` (`skroc_tekst`).
#[must_use]
pub fn skroc(ui: &Ui, tekst: &str, czcionka: Czcionka, max: f32) -> String {
    if szerokosc(ui, tekst, czcionka) <= max {
        return tekst.to_owned();
    }
    let znaki: Vec<char> = tekst.chars().collect();
    let polowa = znaki.len() / 2;
    let (mut lewa, mut prawa) = (
        znaki.get(..polowa).unwrap_or(&[]).to_vec(),
        znaki.get(polowa..).unwrap_or(&[]).to_vec(),
    );
    loop {
        let kandydat: String = lewa.iter().chain(['…'].iter()).chain(prawa.iter()).collect();
        if lewa.is_empty() || prawa.is_empty() || szerokosc(ui, &kandydat, czcionka) <= max {
            return kandydat;
        }
        lewa.pop();
        prawa.remove(0);
    }
}

/// Akapit zawijany do szerokości kolumny (etykieta tkintera z `wraplength`), z wcięciem `padx=3`.
pub fn akapit(ui: &mut Ui, tekst: &str, czcionka: Czcionka, kolor: Color32) {
    let szer = (ui.available_width() - 2.0 * WCIECIE_ETYKIETY).max(1.0);
    let galeria = ui.painter().layout(tekst.to_owned(), czcionka.id(), kolor, szer);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), galeria.size().y), Sense::hover());
    ui.painter()
        .galley(pos2(rect.min.x + WCIECIE_ETYKIETY, rect.min.y), galeria, kolor);
}

/// Pionowy odstęp.
pub fn odstep(ui: &mut Ui, wysokosc: f32) {
    ui.allocate_exact_size(vec2(ui.available_width(), wysokosc), Sense::hover());
}

/// Karta: biały zaokrąglony prostokąt z cieniem; treść z wcięciem `odstep` (`class Karta`).
///
/// Jak płótno tkintera: wokół karty jest margines na cień (`MARGINES_CIENIA`) u góry i u dołu; w poziomie karta
/// wypełnia kolumnę. `wysokosc` (płótna, z marginesami) — stała, inaczej dopasowana do treści.
pub fn karta<R>(
    ui: &mut Ui,
    p: &Paleta,
    odstep_karty: f32,
    wysokosc: Option<f32>,
    tresc: impl FnOnce(&mut Ui) -> R,
) -> R {
    let m = MARGINES_CIENIA;
    let x0 = ui.cursor().min.x;
    let x1 = x0 + ui.available_width();
    let gora = ui.cursor().min.y + m;
    let tlo = ui.painter().add(Shape::Noop);
    let wnetrze_max = Rect::from_min_max(
        pos2(x0 + odstep_karty, gora + odstep_karty),
        pos2(
            x1 - odstep_karty,
            wysokosc.map_or(gora + 100_000.0, |w| gora - m + w - m - odstep_karty),
        ),
    );
    let odpowiedz = ui.scope_builder(UiBuilder::new().max_rect(wnetrze_max), |ui| {
        if wysokosc.is_some() {
            ui.set_min_height(wnetrze_max.height());
        }
        tresc(ui)
    });
    let wewnatrz = odpowiedz.response.rect;
    let dol = wysokosc.map_or(wewnatrz.max.y + odstep_karty, |w| gora - m + w - m);
    let prostokat = Rect::from_min_max(pos2(x0, gora), pos2(x1, dol));
    let mut ksztalty = rysunek::ksztalty_cienia(
        prostokat,
        PROMIEN_KARTY,
        Cien {
            tlo: p.tlo,
            kolor: CZARNY,
            krycie: p.krycie_cienia,
            rozmycie: CIEN_KARTY.0,
            przesuniecie: CIEN_KARTY.1,
        },
    );
    ksztalty.push(Shape::rect_filled(prostokat, PROMIEN_KARTY, p.karta));
    ui.painter().set(tlo, Shape::Vec(ksztalty));
    ui.advance_cursor_after_rect(Rect::from_min_max(pos2(x0, gora - m), pos2(x1, dol + m)));
    odpowiedz.inner
}

/// Mały przycisk z tekstem (`class Etykietka`): spoczynek `akcent_tlo`, najechanie `akcent_miekki`,
/// aktywna `akcent` z białym tekstem.
pub fn etykietka(ui: &mut Ui, p: &Paleta, tekst: &str, czcionka: Czcionka, aktywna: bool) -> Response {
    etykietka_z_ikona(ui, p, None, tekst, czcionka, aktywna)
}

/// Szerokość etykietki z napisem i ewentualną ikoną.
#[must_use]
pub fn szerokosc_etykietki(ui: &Ui, ikona: bool, tekst: &str, czcionka: Czcionka) -> f32 {
    szerokosc(ui, tekst, czcionka) + ETYKIETKA.0 + if ikona { MIEJSCE_IKONY } else { 0.0 }
}

/// Etykietka z ikoną przed tekstem (zamiast znaków „⚙”, „⏸”, „▶” z PyRed, których nie ma w SF Pro).
pub fn etykietka_z_ikona(
    ui: &mut Ui,
    p: &Paleta,
    ikona: Option<Ikona>,
    tekst: &str,
    czcionka: Czcionka,
    aktywna: bool,
) -> Response {
    let (_, wysokosc, promien, _) = ETYKIETKA;
    let miejsce_ikony = if ikona.is_some() { MIEJSCE_IKONY } else { 0.0 };
    let rozmiar = vec2(
        szerokosc_etykietki(ui, ikona.is_some(), tekst, czcionka),
        wysokosc,
    );
    let (rect, odp) = ui.allocate_exact_size(rozmiar, Sense::click());
    let (tlo, kolor) = if aktywna {
        (p.akcent, BIALY)
    } else if odp.hovered() {
        (p.akcent_miekki, p.akcent)
    } else {
        (p.akcent_tlo, p.akcent)
    };
    rysunek::prostokat(ui.painter(), rect, promien, tlo);
    let srodek = rect.center() + vec2(miejsce_ikony / 2.0, 0.0);
    if let Some(ikona) = ikona {
        let szer_tekstu = szerokosc(ui, tekst, czcionka);
        rysunek::ikona(
            ui.painter(),
            ikona,
            pos2(srodek.x - szer_tekstu / 2.0 - 10.0, rect.center().y),
            12.0,
            kolor,
            tlo,
        );
    }
    ui.painter()
        .text(srodek, Align2::CENTER_CENTER, tekst, czcionka.id(), kolor);
    odp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Rząd etykietek z zawijaniem (`class Przeplyw`, odstęp 6, wiersz 34).
pub fn przeplyw<R>(ui: &mut Ui, tresc: impl FnOnce(&mut Ui) -> R) -> R {
    przeplyw_z_wierszem(ui, crate::motyw::WIERSZ_PRZEPLYWU, tresc)
}

/// [`przeplyw`] z inną wysokością wiersza (`Przeplyw(…, wysokosc_wiersza=…)`).
pub fn przeplyw_z_wierszem<R>(ui: &mut Ui, wiersz: f32, tresc: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(ETYKIETKA.3, (wiersz - ETYKIETKA.1).max(0.0));
        tresc(ui)
    })
    .inner
}

/// Nagłówek sekcji: tekst WERSALIKAMI w akcencie i opcjonalny link z prawej (zwraca kliknięcie linku).
pub fn naglowek_sekcji(ui: &mut Ui, p: &Paleta, tekst: &str, link: Option<&str>) -> bool {
    let wys = wysokosc_wiersza(ui, Czcionka::TekstPogrubiony);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), wys), Sense::hover());
    let malarz = ui.painter();
    malarz.text(
        pos2(rect.min.x + WCIECIE_ETYKIETY, rect.center().y),
        Align2::LEFT_CENTER,
        tekst,
        Czcionka::TekstPogrubiony.id(),
        p.akcent,
    );
    let Some(link) = link else { return false };
    let szer = szerokosc(ui, link, Czcionka::Opis) + 2.0 * WCIECIE_ETYKIETY;
    let obszar = Rect::from_min_max(pos2(rect.max.x - szer, rect.min.y), rect.max);
    let odp = ui
        .interact(obszar, ui.make_persistent_id(("link", tekst)), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let kolor = if odp.hovered() { p.akcent } else { p.tekst_drugi };
    ui.painter().text(
        pos2(obszar.max.x - WCIECIE_ETYKIETY, obszar.center().y),
        Align2::RIGHT_CENTER,
        link,
        Czcionka::Opis.id(),
        kolor,
    );
    odp.clicked()
}

/// Pole tekstowe z podpowiedzią i różową ramką przy fokusie (`class PoleTekstowe`); Esc czyści.
pub fn pole_tekstowe(ui: &mut Ui, p: &Paleta, tekst: &mut String, podpowiedz: &str) -> Response {
    let (wys_plotna, wys_pola, promien, wciecie) = POLE_TEKSTOWE;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), wys_plotna), Sense::hover());
    let pole = Rect::from_min_max(
        pos2(rect.min.x + 1.0, rect.min.y + 1.0),
        pos2(rect.max.x - 1.0, rect.min.y + 1.0 + wys_pola),
    );
    let tlo_ksztaltu = ui.painter().add(Shape::Noop);
    let edycja = Rect::from_center_size(
        pos2(pole.center().x, rect.min.y + 17.0),
        vec2(
            pole.width() - 2.0 * wciecie,
            wysokosc_wiersza(ui, Czcionka::Kod) + 2.0,
        ),
    );
    let odp = ui.put(
        edycja,
        egui::TextEdit::singleline(tekst)
            .frame(egui::Frame::NONE)
            .font(Czcionka::Kod.id())
            .text_color(p.tekst)
            .desired_width(edycja.width()),
    );
    if odp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        tekst.clear();
    }
    if tekst.is_empty() {
        ui.painter().text(
            pos2(edycja.min.x, edycja.center().y),
            Align2::LEFT_CENTER,
            podpowiedz,
            Czcionka::Kod.id(),
            p.tekst_drugi,
        );
    }
    let mut ksztalty = rysunek::ksztalty_cienia(
        pole,
        promien,
        Cien {
            tlo: p.karta,
            kolor: CZARNY,
            krycie: p.krycie_cienia,
            rozmycie: 4.0,
            przesuniecie: 2.0,
        },
    );
    if odp.has_focus() {
        ksztalty.push(Shape::rect_filled(pole, promien, p.tlo));
        ksztalty.push(Shape::rect_stroke(
            pole,
            promien,
            egui::Stroke::new(1.0, p.akcent),
            egui::StrokeKind::Inside,
        ));
    } else {
        ksztalty.push(Shape::rect_filled(pole, promien, p.tlo));
    }
    ui.painter().set(tlo_ksztaltu, Shape::Vec(ksztalty));
    odp
}

/// Karta z cieniem na tle obszaru głównego (pasek górny: `rysuj_cien(…, krycie_cienia * 1.2, 4, 2)`, promień 9).
fn karta_paska(ui: &Ui, p: &Paleta, rect: Rect) {
    rysunek::cien(
        ui.painter(),
        rect,
        PRZYCISK_MOTYWU.2,
        Cien {
            tlo: p.tlo,
            kolor: CZARNY,
            krycie: p.krycie_cienia * 1.2,
            rozmycie: 4.0,
            przesuniecie: 2.0,
        },
    );
    rysunek::prostokat(ui.painter(), rect, PRZYCISK_MOTYWU.2, p.karta);
}

/// Przełącznik PL|EN (`class PrzelacznikJezyka`); `rect` = widoczna obudowa. Zwraca kliknięty język.
pub fn przelacznik_jezyka(ui: &mut Ui, p: &Paleta, rect: Rect, aktywny_pl: bool) -> Option<bool> {
    let aktywny = Some(usize::from(!aktywny_pl));
    przelacznik_segmentowy(ui, p, rect, PRZELACZNIK_JEZYKA.0, &["PL", "EN"], aktywny, "jezyk").map(|i| i == 0)
}

/// Przełącznik segmentowy w wyglądzie PL|EN: pola szerokości `pole` w obudowie `rect`, zaznaczone pole `aktywny`
/// (`None` = żadne). Zwraca indeks klikniętego pola.
pub fn przelacznik_segmentowy(
    ui: &mut Ui,
    p: &Paleta,
    rect: Rect,
    pole: f32,
    opcje: &[&str],
    aktywny: Option<usize>,
    id: &str,
) -> Option<usize> {
    let (_, _, _, promien_pola, wciecie) = PRZELACZNIK_JEZYKA;
    karta_paska(ui, p, rect);
    let mut wybor = None;
    for (numer, &napis) in opcje.iter().enumerate() {
        #[allow(clippy::cast_precision_loss)] // kilka pól
        let x0 = rect.min.x + wciecie + pole * numer as f32;
        let obszar = Rect::from_min_max(
            pos2(x0, rect.min.y + wciecie),
            pos2(x0 + pole, rect.max.y - wciecie),
        );
        let aktywny = aktywny == Some(numer);
        if aktywny {
            rysunek::prostokat(ui.painter(), obszar, promien_pola, p.akcent);
        }
        let kolor = if aktywny { BIALY } else { p.tekst_drugi };
        ui.painter().text(
            obszar.center(),
            Align2::CENTER_CENTER,
            napis,
            Czcionka::TekstPogrubiony.id(),
            kolor,
        );
        let odp = ui
            .interact(obszar, ui.make_persistent_id((id, napis)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        if odp.clicked() {
            wybor = Some(numer);
        }
    }
    wybor
}

/// Przycisk motywu z księżycem (jasny) albo słońcem (ciemny) (`class PrzyciskMotywu`).
pub fn przycisk_motywu(ui: &mut Ui, p: &Paleta, rect: Rect, ciemny: bool) -> bool {
    karta_paska(ui, p, rect);
    let kolor = zmieszaj(p.karta, p.tekst, 0.7);
    rysunek::ikona(
        ui.painter(),
        if ciemny { Ikona::Slonce } else { Ikona::Ksiezyc },
        rect.center(),
        18.0,
        kolor,
        p.karta,
    );
    ui.interact(rect, ui.make_persistent_id("motyw"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .clicked()
}

/// Kolumna o stałej szerokości z opisem nad polem (`grid(row=0)` opis, `grid(row=1)` pole w edytorze PyRed).
pub fn kolumna_pola<R>(
    ui: &mut Ui,
    p: &Paleta,
    szer: f32,
    opis: &str,
    tresc: impl FnOnce(&mut Ui) -> R,
) -> R {
    let wys = wysokosc_wiersza(ui, Czcionka::Opis) + POLE_TEKSTOWE.0;
    ui.allocate_ui_with_layout(vec2(szer, wys), egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_width(szer);
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let (rect, _) =
            ui.allocate_exact_size(vec2(szer, wysokosc_wiersza(ui, Czcionka::Opis)), Sense::hover());
        ui.painter().text(
            pos2(rect.min.x + 1.0, rect.center().y),
            Align2::LEFT_CENTER,
            opis,
            Czcionka::Opis.id(),
            p.tekst_drugi,
        );
        tresc(ui)
    })
    .inner
}

/// Pole wyboru z listy (E9): wygląd pola tekstowego z wartością i strzałką; kliknięcie otwiera listę
/// z wyszukiwarką ([`wybor_z_listy`]) pod wierszem pól — bez modalnego okna i bez globalnego „grab”.
pub fn pole_wyboru(ui: &mut Ui, p: &Paleta, tekst: &str, otwarte: bool) -> Response {
    let (wys_plotna, wys_pola, promien, wciecie) = POLE_TEKSTOWE;
    let (rect, odp) = ui.allocate_exact_size(vec2(ui.available_width(), wys_plotna), Sense::click());
    let pole = Rect::from_min_max(
        pos2(rect.min.x + 1.0, rect.min.y + 1.0),
        pos2(rect.max.x - 1.0, rect.min.y + 1.0 + wys_pola),
    );
    let mut ksztalty = rysunek::ksztalty_cienia(
        pole,
        promien,
        Cien {
            tlo: p.karta,
            kolor: CZARNY,
            krycie: p.krycie_cienia,
            rozmycie: 4.0,
            przesuniecie: 2.0,
        },
    );
    ksztalty.push(Shape::rect_filled(pole, promien, p.tlo));
    if otwarte || odp.hovered() {
        ksztalty.push(Shape::rect_stroke(
            pole,
            promien,
            egui::Stroke::new(1.0, p.akcent),
            egui::StrokeKind::Inside,
        ));
    }
    ui.painter().extend(ksztalty);
    let miejsce_strzalki = 14.0;
    let napis = skroc(
        ui,
        tekst,
        Czcionka::Kod,
        pole.width() - 2.0 * wciecie - miejsce_strzalki,
    );
    ui.painter().text(
        pos2(pole.min.x + wciecie, pole.center().y),
        Align2::LEFT_CENTER,
        napis,
        Czcionka::Kod.id(),
        p.tekst,
    );
    rysunek::ikona(
        ui.painter(),
        Ikona::Strzalka,
        pos2(pole.max.x - wciecie / 2.0 - 4.0, pole.center().y),
        10.0,
        if otwarte { p.akcent } else { p.tekst_drugi },
        p.tlo,
    );
    odp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Lista z wyszukiwarką (E9): pole „Szukaj…” (fokus od razu) i przewijana lista pozycji zawierających szukany
/// tekst (bez względu na wielkość liter). Zwraca indeks klikniętej pozycji w `opcje`.
pub fn wybor_z_listy(
    ui: &mut Ui,
    p: &Paleta,
    opcje: &[String],
    wybrana: Option<usize>,
    szukaj: &mut String,
    podpowiedz: &str,
) -> Option<usize> {
    let (wiersz, max_wys, promien) = LISTA_WYBORU;
    let pole = pole_tekstowe(ui, p, szukaj, podpowiedz);
    if !pole.has_focus() && szukaj.is_empty() {
        pole.request_focus();
    }
    let fraza = szukaj.to_lowercase();
    let pasujace: Vec<usize> = opcje
        .iter()
        .enumerate()
        .filter(|(_, o)| fraza.is_empty() || o.to_lowercase().contains(&fraza))
        .map(|(i, _)| i)
        .collect();
    let mut wynik = None;
    egui::ScrollArea::vertical()
        .id_salt(("lista_wyboru", opcje.len()))
        .max_height(max_wys)
        .auto_shrink([false, true])
        .show_rows(ui, wiersz, pasujace.len(), |ui, zakres| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            for &i in pasujace.get(zakres).unwrap_or(&[]) {
                let tekst = opcje.get(i).map_or("", String::as_str);
                let (rect, odp) = ui.allocate_exact_size(vec2(ui.available_width(), wiersz), Sense::click());
                let zaznaczona = wybrana == Some(i);
                let tlo = if zaznaczona {
                    p.akcent_tlo
                } else if odp.hovered() {
                    zmieszaj(p.karta, p.akcent_tlo, 0.6)
                } else {
                    p.karta
                };
                rysunek::prostokat(ui.painter(), rect, promien / 2.0, tlo);
                ui.painter().text(
                    pos2(rect.min.x + WCIECIE_ETYKIETY * 3.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    tekst,
                    Czcionka::Kod.id(),
                    if zaznaczona { p.akcent } else { p.tekst },
                );
                if odp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    wynik = Some(i);
                }
            }
        });
    wynik
}

/// Pole wyboru (MP `CheckBox`): włączone — pełny `akcent` z białym ✓; wyłączone — `karta` z obrysem `linia` 1,5
/// (najechanie: obrys `akcent`).
pub fn pole_zaznaczenia(ui: &Ui, p: &Paleta, r: Rect, wlaczone: bool, najechane: bool) {
    let (promien, grubosc) = motyw::POLE_ZAZNACZENIA;
    let malarz = ui.painter();
    if wlaczone {
        rysunek::prostokat(malarz, r, promien, p.akcent);
        rysunek::ikona(malarz, Ikona::Zaznaczenie, r.center(), 14.0, BIALY, p.akcent);
    } else {
        let obrys = if najechane { p.akcent } else { p.linia };
        rysunek::prostokat_obrys(malarz, r, promien, p.karta, obrys, grubosc);
    }
}

/// Pole wyboru z opisem (PyRed `PoleWyboru`, `widgets.py:341`): kwadrat 22×22 i napis `tekst` w kolorze `tekst`
/// (`padx=8`); klik w kwadrat albo napis przełącza (zwraca odpowiedź z `clicked`).
pub fn pole_wyboru_z_opisem(ui: &mut Ui, p: &Paleta, tekst: &str, wlaczone: bool) -> Response {
    let (bok, odstep_napisu) = motyw::POLE_WYBORU_Z_OPISEM;
    let szer = bok + odstep_napisu + szerokosc(ui, tekst, Czcionka::Tekst) + odstep_napisu;
    let (rect, odp) = ui.allocate_exact_size(vec2(szer, bok), Sense::click());
    let kwadrat = Rect::from_min_size(rect.min, vec2(bok, bok));
    pole_zaznaczenia(ui, p, kwadrat, wlaczone, odp.hovered());
    ui.painter().text(
        pos2(kwadrat.max.x + odstep_napisu, rect.center().y),
        Align2::LEFT_CENTER,
        tekst,
        Czcionka::Tekst.id(),
        p.tekst,
    );
    odp.on_hover_cursor(CursorIcon::PointingHand)
}
