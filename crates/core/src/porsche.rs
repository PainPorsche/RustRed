//! Przyspieszacze trybu PORSCHE po stronie hosta (#27–#29, D82): tempo klatek i wirtualne naciśnięcie A.
//!
//! Silnik oznacza odcinki gry ([`Odcinek`]) w [`HostPort`], ale ich nie przyspiesza — każda klatka, każde `Random`
//! w VBlank i każdy krok silnika dźwięku zostają jak na Game Boyu. [`Przyspieszacz`] mówi hostowi, ile klatek
//! policzyć w czasie jednej klatki rzeczywistej ([`Przyspieszacz::mnoznik`]), i podaje grze przyciski
//! ([`Przyspieszacz::przyciski`]): A użyte do pominięcia odcinka nie trafia do gry, a w walce po pauzie
//! przyspieszacz naciska A za gracza (jak gracz, który przewija tekst).

use crate::hw::PAD_A;
use crate::port::{HostPort, Odcinek, Porsche};

/// Mnożnik tempa przy pomijaniu odcinka klawiszem A (#29): 64 klatki GB na klatkę rzeczywistą (127 klatek
/// falującego ekranu w ok. 33 ms).
pub const POMIJANIE: u8 = 64;

/// Pauza przed wirtualnym A przy szybkich walkach (#27), w klatkach — jak `fast_pause` w PyRed (`battle.py`).
pub const PAUZA_TEKSTU: u16 = 14;

/// Stan przyspieszaczy między klatkami (jeden na sesję gry).
///
/// # Zgodność ze sprzętem
/// Gra widzi tylko przyciski: albo te od gracza, albo bez A (pominięcie), albo z A (wirtualne naciśnięcie). Każdy
/// taki ciąg wejść mógłby wpisać gracz na Game Boyu, więc pamięć gry zostaje zgodna z modelem GB.
///
/// # Uproszczenia
/// Brak — to narzędzie hosta, nie procedura z ROM-u.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Przyspieszacz {
    /// Numer odcinka pomijanego klawiszem A (#29).
    pominiety: Option<u32>,
    /// A trzymane od pominięcia: ukryte przed grą do puszczenia klawisza.
    maska_a: bool,
    /// Numer odcinka czekania na przycisk i liczba klatek czekania (#27).
    czekanie: Option<(u32, u16)>,
}

impl Przyspieszacz {
    /// Nowy stan: nic nie jest pomijane.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            pominiety: None,
            maska_a: false,
            czekanie: None,
        }
    }

    /// Przyciski dla gry w następnej klatce: `fizyczne` (trzymane i stuknięte) po zastosowaniu #27 i #29.
    ///
    /// Wołane przed każdą klatką. W trybie PAIN ([`Porsche::PAIN`]) zwraca `fizyczne` bez zmian.
    pub fn przyciski(&mut self, port: &HostPort, porsche: Porsche, fizyczne: u8) -> u8 {
        let (odcinek, numer) = port.odcinek();
        let przyspieszany = matches!(
            odcinek,
            Odcinek::PrzejscieDoWalki | Odcinek::AnimacjaAtaku | Odcinek::PasekHp | Odcinek::PauzaPoRuchu
        );
        if porsche.a_pomija && przyspieszany && fizyczne & PAD_A != 0 {
            self.pominiety = Some(numer);
            self.maska_a = true;
        }
        if self.pominiety != Some(numer) {
            self.pominiety = None;
        }
        let mut wynik = fizyczne;
        if self.maska_a {
            if fizyczne & PAD_A == 0 {
                self.maska_a = false;
            } else {
                wynik &= !PAD_A;
            }
        }
        if porsche.szybkie_walki && odcinek == Odcinek::CzekanieNaPrzycisk {
            let klatki = match self.czekanie {
                Some((n, k)) if n == numer => k.saturating_add(1),
                _ => 0,
            };
            self.czekanie = Some((numer, klatki));
            // Naciśnięcie co drugą klatkę: `JoypadLowSensitivity` widzi nowe A, nawet gdy gra przegapi jedno.
            if klatki >= PAUZA_TEKSTU && (klatki - PAUZA_TEKSTU).is_multiple_of(2) {
                wynik |= PAD_A;
            }
        } else {
            self.czekanie = None;
        }
        wynik
    }

    /// Ile klatek GB policzyć w czasie jednej klatki rzeczywistej w bieżącym odcinku (1 = tempo GB).
    #[must_use]
    pub fn mnoznik(&self, port: &HostPort, porsche: Porsche) -> u8 {
        let (odcinek, numer) = port.odcinek();
        if self.pominiety == Some(numer) {
            return POMIJANIE;
        }
        match odcinek {
            Odcinek::PrzejscieDoWalki if porsche.szybkie_walki => 2,
            Odcinek::PasekHp if porsche.szybkie_walki => 4,
            Odcinek::AnimacjaAtaku => porsche.animacje.clamp(1, 4),
            _ => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hw::PAD_B;

    #[test]
    fn pain_nie_zmienia_przyciskow_ani_tempa() {
        let port = HostPort::new();
        let mut p = Przyspieszacz::new();
        for odcinek in [
            Odcinek::PrzejscieDoWalki,
            Odcinek::AnimacjaAtaku,
            Odcinek::PasekHp,
            Odcinek::PauzaPoRuchu,
            Odcinek::CzekanieNaPrzycisk,
        ] {
            let poprzedni = port.zacznij_odcinek(odcinek);
            for _ in 0..40 {
                assert_eq!(p.przyciski(&port, Porsche::PAIN, PAD_A), PAD_A);
                assert_eq!(p.przyciski(&port, Porsche::PAIN, 0), 0);
                assert_eq!(p.mnoznik(&port, Porsche::PAIN), 1);
            }
            port.zakoncz_odcinek(poprzedni);
        }
    }

    #[test]
    fn mnozniki_odcinkow_w_porsche() {
        let port = HostPort::new();
        let p = Przyspieszacz::new();
        let porsche = Porsche::PORSCHE;
        assert_eq!(p.mnoznik(&port, porsche), 1);
        port.zacznij_odcinek(Odcinek::PrzejscieDoWalki);
        assert_eq!(p.mnoznik(&port, porsche), 2);
        port.zacznij_odcinek(Odcinek::PasekHp);
        assert_eq!(p.mnoznik(&port, porsche), 4);
        port.zacznij_odcinek(Odcinek::AnimacjaAtaku);
        assert_eq!(p.mnoznik(&port, porsche), 4);
        let dwa = Porsche {
            animacje: 2,
            ..porsche
        };
        assert_eq!(p.mnoznik(&port, dwa), 2);
        port.zacznij_odcinek(Odcinek::CzekanieNaPrzycisk);
        assert_eq!(p.mnoznik(&port, porsche), 1);
    }

    #[test]
    fn a_pomija_odcinek_i_nie_trafia_do_gry() {
        let port = HostPort::new();
        let mut p = Przyspieszacz::new();
        let porsche = Porsche::PORSCHE;
        let poprzedni = port.zacznij_odcinek(Odcinek::AnimacjaAtaku);
        assert_eq!(p.przyciski(&port, porsche, PAD_A | PAD_B), PAD_B);
        assert_eq!(p.mnoznik(&port, porsche), POMIJANIE);
        // A puszczone: odcinek dalej pomijany do końca.
        assert_eq!(p.przyciski(&port, porsche, 0), 0);
        assert_eq!(p.mnoznik(&port, porsche), POMIJANIE);
        port.zakoncz_odcinek(poprzedni);
        assert_eq!(p.przyciski(&port, porsche, 0), 0);
        assert_eq!(p.mnoznik(&port, porsche), 1);
        // Następna animacja nie jest pomijana bez nowego A.
        port.zacznij_odcinek(Odcinek::AnimacjaAtaku);
        assert_eq!(p.przyciski(&port, porsche, 0), 0);
        assert_eq!(p.mnoznik(&port, porsche), 4);
    }

    #[test]
    fn a_trzymane_po_pominieciu_jest_ukryte_do_puszczenia() {
        let port = HostPort::new();
        let mut p = Przyspieszacz::new();
        let porsche = Porsche::PORSCHE;
        let poprzedni = port.zacznij_odcinek(Odcinek::PasekHp);
        assert_eq!(p.przyciski(&port, porsche, PAD_A), 0);
        port.zakoncz_odcinek(poprzedni);
        assert_eq!(p.przyciski(&port, porsche, PAD_A), 0);
        assert_eq!(p.przyciski(&port, porsche, 0), 0);
        assert_eq!(p.przyciski(&port, porsche, PAD_A), PAD_A);
    }

    #[test]
    fn a_pomija_pauze_po_chybionym_ruchu() {
        let port = HostPort::new();
        let mut p = Przyspieszacz::new();
        let porsche = Porsche::PORSCHE;
        let poprzedni = port.zacznij_odcinek(Odcinek::PauzaPoRuchu);
        // Bez A pauza trwa jak na GB (30 klatek, tempo 1×).
        assert_eq!(p.przyciski(&port, porsche, 0), 0);
        assert_eq!(p.mnoznik(&port, porsche), 1);
        assert_eq!(p.przyciski(&port, porsche, PAD_A), 0);
        assert_eq!(p.mnoznik(&port, porsche), POMIJANIE);
        port.zakoncz_odcinek(poprzedni);
        assert_eq!(p.mnoznik(&port, porsche), 1);
        // W PAIN A trafia do gry, a pauza ma tempo GB.
        let mut q = Przyspieszacz::new();
        port.zacznij_odcinek(Odcinek::PauzaPoRuchu);
        assert_eq!(q.przyciski(&port, Porsche::PAIN, PAD_A), PAD_A);
        assert_eq!(q.mnoznik(&port, Porsche::PAIN), 1);
    }

    #[test]
    fn bez_a_pomija_a_trafia_do_gry() {
        let port = HostPort::new();
        let mut p = Przyspieszacz::new();
        let porsche = Porsche {
            a_pomija: false,
            ..Porsche::PORSCHE
        };
        port.zacznij_odcinek(Odcinek::AnimacjaAtaku);
        assert_eq!(p.przyciski(&port, porsche, PAD_A), PAD_A);
        assert_eq!(p.mnoznik(&port, porsche), 4);
    }

    #[test]
    fn szybkie_walki_naciskaja_a_po_pauzie() {
        let port = HostPort::new();
        let mut p = Przyspieszacz::new();
        port.zacznij_odcinek(Odcinek::CzekanieNaPrzycisk);
        let wejscia: Vec<u8> = (0..20).map(|_| p.przyciski(&port, Porsche::PORSCHE, 0)).collect();
        let pierwsze = wejscia.iter().position(|&b| b == PAD_A);
        assert_eq!(pierwsze, Some(usize::from(PAUZA_TEKSTU)));
        assert_eq!(wejscia.get(15), Some(&0));
        assert_eq!(wejscia.get(16), Some(&PAD_A));
        // Bez #27 przyspieszacz nie naciska A.
        let mut q = Przyspieszacz::new();
        let bez = Porsche {
            szybkie_walki: false,
            ..Porsche::PORSCHE
        };
        assert!((0..40).all(|_| q.przyciski(&port, bez, 0) == 0));
    }
}
