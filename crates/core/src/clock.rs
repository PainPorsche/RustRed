//! Zegar klatek: ile klatek Game Boya wykonać po upływie danego czasu rzeczywistego.
//!
//! Gra chodzi w stałym kroku 59,7275 kl./s (`CPU_HZ / CYCLES_PER_FRAME`), niezależnie od odświeżania monitora.
//! Akumulator liczy w jednostkach „nanosekunda × `CPU_HZ`”, więc nie ma błędu zaokrągleń ani dryfu: po
//! dokładnie 70 224 sekundach rzeczywistych wychodzi dokładnie 4 194 304 klatek.

use crate::hw::{CPU_HZ, CYCLES_PER_FRAME};

/// Ile nanosekund ma sekunda.
const NANOS_PER_SECOND: u128 = 1_000_000_000;

/// Koszt jednej klatki w jednostkach akumulatora (ns × `CPU_HZ`).
const FRAME_COST: u128 = CYCLES_PER_FRAME as u128 * NANOS_PER_SECOND;

/// Zegar klatek ze stałym krokiem i limitem nadrabiania.
///
/// # Zgodność ze sprzętem
/// Tempo jest dokładnie tempem DMG. Gdy program nie nadąża (np. okno było zasłonięte), zegar wykonuje najwyżej
/// [`FrameClock::max_catch_up`] klatek naraz, a resztę zaległości porzuca — tak jak PyRed (`game_view.py`),
/// żeby po przerwie gra nie „pędziła”.
///
/// # Uproszczenia
/// Brak — to narzędzie hosta, nie procedura z ROM-u.
#[derive(Debug, Clone)]
pub struct FrameClock {
    /// Zaległy czas w jednostkach ns × `CPU_HZ`.
    accumulator: u128,
    /// Mnożnik prędkości (1 = tempo GB; 2 i 4 = przyspieszenie z Ustawień albo trzymanej spacji).
    speed: u8,
    /// Ile klatek najwyżej wykonać w jednym wywołaniu [`FrameClock::advance`] przy prędkości 1×.
    max_catch_up: u8,
}

impl Default for FrameClock {
    fn default() -> Self {
        Self::new()
    }
}

impl FrameClock {
    /// Nowy zegar: prędkość 1×, nadrabianie najwyżej 4 klatek.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            accumulator: 0,
            speed: 1,
            max_catch_up: 4,
        }
    }

    /// Ustawia mnożnik prędkości; 0 jest traktowane jak 1. Zaległość w akumulatorze jest przeliczana na nowe tempo
    /// (ten sam czas rzeczywisty daje teraz `nowa / stara` razy więcej klatek).
    pub fn set_speed(&mut self, speed: u8) {
        let speed = speed.max(1);
        if speed != self.speed {
            self.accumulator =
                self.accumulator.saturating_mul(u128::from(speed)) / u128::from(self.speed.max(1));
        }
        self.speed = speed;
    }

    /// Oddaje `frames` klatek wydanych przez [`FrameClock::advance`], ale niepoliczonych (host przerwał partię, bo
    /// zmieniło się tempo — przyspieszacze PORSCHE, D82); wrócą w następnym wywołaniu.
    pub fn give_back(&mut self, frames: u32) {
        self.accumulator = self
            .accumulator
            .saturating_add(u128::from(frames).saturating_mul(FRAME_COST));
    }

    /// Bieżący mnożnik prędkości.
    #[must_use]
    pub const fn speed(&self) -> u8 {
        self.speed
    }

    /// Limit nadrabiania przy prędkości 1× (przy prędkości N limit to N razy więcej).
    #[must_use]
    pub const fn max_catch_up(&self) -> u8 {
        self.max_catch_up
    }

    /// Zapomina zaległy czas (np. po pauzie).
    pub fn reset(&mut self) {
        self.accumulator = 0;
    }

    /// Dodaje `elapsed_nanos` czasu rzeczywistego i zwraca, ile klatek trzeba teraz wykonać.
    ///
    /// Nadmiar ponad limit nadrabiania jest porzucany, a w akumulatorze zostaje najwyżej zaległość mniejsza niż
    /// jedna klatka.
    pub fn advance(&mut self, elapsed_nanos: u64) -> u32 {
        let scaled = u128::from(elapsed_nanos)
            .saturating_mul(u128::from(CPU_HZ))
            .saturating_mul(u128::from(self.speed));
        self.accumulator = self.accumulator.saturating_add(scaled);
        let due = self.accumulator / FRAME_COST;
        let limit = u128::from(self.max_catch_up) * u128::from(self.speed);
        if due > limit {
            self.accumulator %= FRAME_COST;
            u32::try_from(limit).unwrap_or(u32::MAX)
        } else {
            self.accumulator -= due * FRAME_COST;
            u32::try_from(due).unwrap_or(u32::MAX)
        }
    }

    /// Długość jednej klatki w nanosekundach (zaokrąglona w dół), np. do usypiania wątku gry.
    #[must_use]
    pub fn frame_nanos() -> u64 {
        // 70 224 × 10⁹ / 4 194 304 = 16 742 706,29… ns — zawsze mieści się w u64.
        u64::try_from(FRAME_COST / u128::from(CPU_HZ)).unwrap_or(u64::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn klatka_trwa_16_742_706_ns() {
        assert_eq!(FrameClock::frame_nanos(), 16_742_706);
    }

    #[test]
    fn sekunda_daje_59_lub_60_klatek_a_dlugi_czas_jest_dokladny() {
        let mut clock = FrameClock::new();
        // 70 224 s w krokach po 1/60 s bez gubienia czasu: dokładnie 4 194 304 klatek.
        let mut frames: u64 = 0;
        let step = 16_666_666_u64; // ok. 1/60 s
        let mut elapsed: u64 = 0;
        let total: u64 = 70_224 * 1_000_000_000;
        while elapsed + step <= total {
            frames += u64::from(clock.advance(step));
            elapsed += step;
        }
        frames += u64::from(clock.advance(total - elapsed));
        assert_eq!(frames, 4_194_304);
    }

    #[test]
    fn nadrabianie_ma_limit_a_nadmiar_przepada() {
        let mut clock = FrameClock::new();
        assert_eq!(clock.advance(10_000_000_000), 4); // 10 s przerwy → tylko 4 klatki
        assert_eq!(clock.advance(0), 0); // zaległość porzucona
    }

    #[test]
    fn predkosc_4x_daje_4_razy_wiecej_klatek() {
        let mut clock = FrameClock::new();
        clock.set_speed(4);
        assert_eq!(clock.advance(FrameClock::frame_nanos() + 1), 4);
        clock.set_speed(0);
        assert_eq!(clock.speed(), 1);
    }

    #[test]
    fn zmiana_tempa_i_zwrot_klatek_nie_gubia_czasu() {
        let mut clock = FrameClock::new();
        let klatka = FrameClock::frame_nanos();
        assert_eq!(clock.advance(klatka * 3 / 4 + 100), 0);
        // 3/4 klatki przy 1× to 3 klatki przy 4×.
        clock.set_speed(4);
        assert_eq!(clock.advance(0), 3);
        // Host oddaje 3 niepoliczone klatki i wraca do 1×: znów 3/4 klatki zaległości.
        clock.give_back(3);
        clock.set_speed(1);
        assert_eq!(clock.advance(klatka / 4 + 100), 1);
    }
}
