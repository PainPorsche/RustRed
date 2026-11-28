//! `home/joypad2.asm`: `JoypadLowSensitivity` (menu, tekst).

use crate::exec::GameResult;
use crate::home::joypad::joypad;
use crate::hw::{PAD_A, PAD_B};
use crate::mem::Gb;

/// Przyciski „z niską czułością”: wynik w `hJoy5`.
///
/// # Źródło asm
/// `home/joypad2.asm` → `JoypadLowSensitivity` (`.storeButtonState`, `.noNewlyPressedButtons`, `.delayOver`,
/// `.setShortDelay`).
///
/// # Zgodność ze sprzętem
/// Trzy tryby jak w oryginale:
/// 1. `hJoy7 == 0`: `hJoy5 = hJoyPressed` (tylko nowo wciśnięte),
/// 2. `hJoy7 != 0`, `hJoy6 != 0`: `hJoy5 = hJoyHeld`; nowe wciśnięcie ustawia `hFrameCounter = 30`
///    (pół sekundy), potem zgłoszenie co 5 klatek (`hFrameCounter = 5`),
/// 3. `hJoy7 != 0`, `hJoy6 == 0`: jak 2, ale przy trzymanym A lub B `hJoy5 = 0`.
///
/// `hFrameCounter` zmniejsza VBlank, nie ta procedura. W `.delayOver` krótkie opóźnienie (5) jest ustawiane
/// także wtedy, gdy wynik został wyzerowany — jak w asm.
///
/// # Uproszczenia
/// Brak.
///
/// # Errors
/// Przekazuje [`crate::exec::Interrupt::SoftReset`] z [`joypad`].
pub async fn joypad_low_sensitivity(gb: &mut Gb) -> GameResult {
    joypad(gb).await?;
    let h = &mut gb.hram;
    h.joy5 = if h.joy7 == 0 { h.joy_pressed } else { h.joy_held };
    if h.joy_pressed != 0 {
        h.frame_counter = 30; // ld a, 30 ; half a second delay
        return Ok(());
    }
    if h.frame_counter != 0 {
        h.joy5 = 0; // delay not over
        return Ok(());
    }
    // .delayOver
    if h.joy_held & (PAD_A | PAD_B) != 0 && h.joy6 == 0 {
        h.joy5 = 0;
    }
    h.frame_counter = 5; // .setShortDelay: ld a, 5 ; 1/12 of a second delay
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec::{Step, Task};
    use crate::home::vblank::delay_frame;
    use crate::hw::PAD_DOWN;
    use crate::mem::tests::test_gb;

    /// Trzyma `buttons` przez `frames` klatek, wołając `JoypadLowSensitivity` raz na klatkę (jak pętla menu),
    /// i zwraca kolejne `hJoy5`.
    fn hold(buttons: u8, frames: usize, joy6: u8, joy7: u8) -> Vec<u8> {
        let mut gb = test_gb();
        gb.port.set_exact(buttons);
        gb.hram.joy6 = joy6;
        gb.hram.joy7 = joy7;
        let mut out = Vec::new();
        {
            let mut task = Task::new(async {
                for _ in 0..frames {
                    delay_frame(&mut gb).await;
                    joypad_low_sensitivity(&mut gb).await?;
                    out.push(gb.hram.joy5);
                }
                Ok(())
            });
            while task.step() == Step::Running {}
        }
        out
    }

    #[test]
    fn tryb_1_tylko_nowo_wcisniete() {
        let out = hold(PAD_DOWN, 4, 0, 0);
        assert_eq!(out, vec![PAD_DOWN, 0, 0, 0]);
    }

    #[test]
    fn tryb_2_powtarzanie_po_30_klatkach_co_5() {
        let out = hold(PAD_DOWN, 45, 1, 1);
        let reported: Vec<usize> = out
            .iter()
            .enumerate()
            .filter(|(_, v)| **v != 0)
            .map(|(i, _)| i)
            .collect();
        // Klatka 0: wciśnięcie (licznik = 30). VBlank zmniejsza licznik przed każdym odczytem,
        // więc pierwsze powtórzenie jest 30 klatek później, a kolejne co 5.
        assert_eq!(reported, vec![0, 30, 35, 40]);
    }

    #[test]
    fn tryb_3_trzymane_a_nic_nie_zglasza_po_opoznieniu() {
        let out = hold(PAD_A, 40, 0, 1);
        assert_eq!(out[0], PAD_A); // nowe wciśnięcie zgłoszone
        assert!(out[1..].iter().all(|v| *v == 0));
    }
}
