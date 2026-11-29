//! `engine/joypad.asm`: `_Joypad`, `DiscardButtonPresses`, `TrySoftReset`.

use crate::exec::{GameResult, Interrupt};
use crate::home::vblank::delay_frame;
use crate::hw::{BIT_DISABLE_JOYPAD, PAD_BUTTONS};
use crate::mem::Gb;

/// Liczy `hJoyReleased`, `hJoyPressed`, `hJoyHeld` z `hJoyInput` i `hJoyLast`.
///
/// # Źródło asm
/// `engine/joypad.asm` → `_Joypad`, `DiscardButtonPresses`, `TrySoftReset`.
///
/// # Zgodność ze sprzętem
/// - `hJoyReleased = (hJoyLast ^ hJoyInput) & hJoyLast`, `hJoyPressed = (hJoyLast ^ hJoyInput) & hJoyInput`,
///   `hJoyLast = hJoyInput`.
/// - Bit `BIT_DISABLE_JOYPAD` w `wStatusFlags5` zeruje held/pressed/released (`hJoyLast` już zmienione).
/// - `wJoyIgnore` maskuje tylko `hJoyHeld` i `hJoyPressed`; `hJoyReleased` i `hJoyLast` zostają bez maski.
/// - `hJoyInput == PAD_BUTTONS` (A+B+START+SELECT, bez kierunków): `TrySoftReset` czeka **jedną klatkę**,
///   zmniejsza `hSoftReset` i woła `Joypad` od nowa — gra stoi, dopóki przyciski są trzymane. Licznik nie wraca
///   do 16 po puszczeniu (ustawia go tylko `Init`), więc trzymanie „na raty” też prowadzi do resetu — jak w oryginale.
///   PyRed zamiast czekać zerował przyciski i wracał od razu.
///
/// # Uproszczenia
/// Brak.
///
/// # Errors
/// [`Interrupt::SoftReset`], gdy `hSoftReset` dojdzie do zera (`jp z, SoftReset`).
pub async fn joypad_(gb: &mut Gb) -> GameResult {
    loop {
        let input = gb.hram.joy_input;
        if input == PAD_BUTTONS {
            // TrySoftReset
            delay_frame(gb).await;
            gb.hram.soft_reset = gb.hram.soft_reset.wrapping_sub(1); // dec [hl]
            if gb.hram.soft_reset == 0 {
                return Err(Interrupt::SoftReset);
            }
            continue; // jp Joypad
        }
        let last = gb.hram.joy_last;
        let changed = last ^ input;
        gb.hram.joy_released = changed & last;
        gb.hram.joy_pressed = changed & input;
        gb.hram.joy_last = input;
        if std::mem::take(&mut gb.vblank_in_next_joypad) {
            // Praca sprzed `Joypad` przekroczyła klatkę (D60): VBlank tutaj, `hJoyHeld` jeszcze stare.
            crate::home::vblank::vblank_interrupt(gb).await;
        }

        if gb.wram.status_flags5 & (1 << BIT_DISABLE_JOYPAD) != 0 {
            discard_button_presses(gb);
            return Ok(());
        }
        gb.hram.joy_held = gb.hram.joy_last;
        let ignore = gb.wram.joy_ignore;
        if ignore != 0 {
            let mask = !ignore;
            gb.hram.joy_held &= mask;
            gb.hram.joy_pressed &= mask;
        }
        return Ok(());
    }
}

/// Zeruje `hJoyHeld`, `hJoyPressed` i `hJoyReleased`.
///
/// # Źródło asm
/// `engine/joypad.asm` → `DiscardButtonPresses`.
///
/// # Uproszczenia
/// Brak.
fn discard_button_presses(gb: &mut Gb) {
    gb.hram.joy_held = 0;
    gb.hram.joy_pressed = 0;
    gb.hram.joy_released = 0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec::{Step, Task};
    use crate::hw::{PAD_A, PAD_B, PAD_DOWN, PAD_START};
    use crate::mem::tests::test_gb;
    use std::cell::RefCell;

    /// Wykonuje `joypad_` dla kolejnych wartości `hJoyInput` i zwraca (held, pressed, released) po każdej.
    fn run(inputs: &[u8], ignore: u8, disabled: bool) -> Vec<(u8, u8, u8)> {
        let mut gb = test_gb();
        gb.wram.joy_ignore = ignore;
        if disabled {
            gb.wram.status_flags5 |= 1 << BIT_DISABLE_JOYPAD;
        }
        let mut out = Vec::new();
        for &input in inputs {
            gb.hram.joy_input = input;
            let mut task = Task::new(async { joypad_(&mut gb).await });
            assert_eq!(task.step(), Step::Finished(Ok(())));
            drop(task);
            out.push((gb.hram.joy_held, gb.hram.joy_pressed, gb.hram.joy_released));
        }
        out
    }

    #[test]
    fn wcisniecie_trzymanie_puszczenie() {
        let out = run(&[PAD_A, PAD_A, 0], 0, false);
        assert_eq!(out, vec![(PAD_A, PAD_A, 0), (PAD_A, 0, 0), (0, 0, PAD_A)]);
    }

    #[test]
    fn joy_ignore_maskuje_held_i_pressed_ale_nie_released() {
        let out = run(&[PAD_A | PAD_DOWN, 0], PAD_A, false);
        assert_eq!(out, vec![(PAD_DOWN, PAD_DOWN, 0), (0, 0, PAD_A | PAD_DOWN)]);
    }

    #[test]
    fn wylaczony_joypad_zeruje_wszystko() {
        let out = run(&[PAD_B, PAD_B | PAD_START], 0, true);
        assert_eq!(out, vec![(0, 0, 0), (0, 0, 0)]);
    }

    #[test]
    fn soft_reset_po_16_klatkach_trzymania() {
        let mut gb = test_gb();
        gb.port.set_exact(PAD_BUTTONS);
        gb.hram.joy_input = PAD_BUTTONS;
        let frames = RefCell::new(0_u32);
        let mut task = Task::new(async { joypad_(&mut gb).await });
        loop {
            match task.step() {
                Step::Running => *frames.borrow_mut() += 1,
                Step::Finished(result) => {
                    assert_eq!(result, Err(Interrupt::SoftReset));
                    break;
                }
            }
        }
        // 1. krok: kod do pierwszego DelayFrame; potem 16 przerwań VBlank, w 16. hSoftReset = 0.
        assert_eq!(*frames.borrow(), 16);
    }

    #[test]
    fn puszczenie_przed_resetem_wraca_normalnie_a_licznik_zostaje() {
        let mut gb = test_gb();
        let port = gb.port.clone();
        port.set_exact(PAD_BUTTONS);
        gb.hram.joy_input = PAD_BUTTONS;
        {
            let mut task = Task::new(async { joypad_(&mut gb).await });
            for _ in 0..5 {
                assert_eq!(task.step(), Step::Running);
            }
            port.set_exact(PAD_A);
            assert_eq!(task.step(), Step::Finished(Ok(())));
        }
        // 5 przerwań VBlank z A+B+START+SELECT: licznik zmniejszony 5 razy i nie wraca do 16.
        assert_eq!(gb.hram.soft_reset, 16 - 5);
        assert_eq!(gb.hram.joy_pressed, PAD_A);
        assert_eq!(gb.hram.joy_held, PAD_A);
    }
}
