//! Wykonawca klatek: model `DelayFrame` jako `async`/`.await`.
//!
//! Na Game Boyu kod gry woła `DelayFrame` (`home/vblank.asm`) i procesor czeka (`halt`) na przerwanie VBlank.
//! W RustRed procedura gry to `async fn`, a `delay_frame(gb).await` oddaje sterowanie na jedną klatkę.
//! [`Task::step`] to jedna klatka: wznawia zadanie, które najpierw wykonuje VBlank, a potem kod gry aż do
//! następnego `DelayFrame`. Zagnieżdżone procedury (np. `GBFadeOutToBlack` → `DelayFrames`) to zwykłe `.await`,
//! więc kolejność i liczba klatek są takie jak w asm.
//!
//! Wykonawca nie używa `unsafe` ani zewnętrznych bibliotek: zadanie jest odpytywane raz na klatkę z „pustym”
//! [`Waker`] ([`Waker::noop`]), bo nie czeka na nic poza kolejną klatką.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

/// Powód przerwania zwykłego biegu procedury — odpowiednik skoku `jp`, z którego kod nie wraca.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interrupt {
    /// Skok do `SoftReset` (`home/init.asm`) po przytrzymaniu A+B+START+SELECT (`TrySoftReset`).
    SoftReset,
}

/// Wynik procedury gry: `Err` = przerwanie biegu (np. soft reset), które przechodzi w górę przez `?`.
pub type GameResult<T = ()> = Result<T, Interrupt>;

/// Future, który raz zwraca `Pending` (oddaje klatkę), a przy następnym odpytaniu kończy się.
#[derive(Debug, Default)]
pub struct YieldFrame {
    /// Czy klatka została już oddana.
    yielded: bool,
}

impl Future for YieldFrame {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
        if self.yielded {
            Poll::Ready(())
        } else {
            self.yielded = true;
            Poll::Pending
        }
    }
}

/// Oddaje sterowanie wykonawcy do następnej klatki (sam „halt”, bez VBlank).
///
/// Kod gry nie woła tego bezpośrednio — używa `home::vblank::delay_frame`, które po wznowieniu wykonuje VBlank.
#[must_use]
pub fn yield_frame() -> YieldFrame {
    YieldFrame::default()
}

/// Stan zadania po jednym kroku.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Zadanie czeka na następną klatkę.
    Running,
    /// Zadanie się skończyło (z wynikiem albo przerwaniem).
    Finished(GameResult),
}

/// Zadanie gry odpytywane raz na klatkę.
pub struct Task<'a> {
    /// Future procedury głównej.
    future: Pin<Box<dyn Future<Output = GameResult> + 'a>>,
    /// Wynik, gdy zadanie już się skończyło.
    finished: Option<GameResult>,
}

impl std::fmt::Debug for Task<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Task")
            .field("finished", &self.finished)
            .finish_non_exhaustive()
    }
}

impl<'a> Task<'a> {
    /// Tworzy zadanie z procedury głównej. Kod nie rusza, dopóki nie zostanie wywołane [`Task::step`].
    pub fn new(future: impl Future<Output = GameResult> + 'a) -> Self {
        Self {
            future: Box::pin(future),
            finished: None,
        }
    }

    /// Jedna klatka: wznawia zadanie i wykonuje kod do następnego `DelayFrame` (albo do końca).
    ///
    /// Pierwsze wywołanie uruchamia kod od początku aż do pierwszego `DelayFrame`. Po zakończeniu kolejne
    /// wywołania zwracają ten sam wynik i nic nie robią.
    pub fn step(&mut self) -> Step {
        if let Some(result) = self.finished {
            return Step::Finished(result);
        }
        let mut cx = Context::from_waker(Waker::noop());
        match self.future.as_mut().poll(&mut cx) {
            Poll::Pending => Step::Running,
            Poll::Ready(result) => {
                self.finished = Some(result);
                Step::Finished(result)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn kazde_await_to_jedna_klatka() {
        let counter = Cell::new(0_u32);
        let mut task = Task::new(async {
            for _ in 0..3 {
                yield_frame().await;
                counter.set(counter.get() + 1);
            }
            Ok(())
        });
        assert_eq!(task.step(), Step::Running); // kod do pierwszego yield
        assert_eq!(counter.get(), 0);
        assert_eq!(task.step(), Step::Running);
        assert_eq!(counter.get(), 1);
        assert_eq!(task.step(), Step::Running);
        assert_eq!(task.step(), Step::Finished(Ok(())));
        assert_eq!(counter.get(), 3);
        assert_eq!(task.step(), Step::Finished(Ok(())));
    }

    #[test]
    fn przerwanie_przechodzi_w_gore() {
        async fn inner() -> GameResult {
            yield_frame().await;
            Err(Interrupt::SoftReset)
        }
        let mut task = Task::new(async {
            inner().await?;
            Ok(())
        });
        assert_eq!(task.step(), Step::Running);
        assert_eq!(task.step(), Step::Finished(Err(Interrupt::SoftReset)));
    }
}
