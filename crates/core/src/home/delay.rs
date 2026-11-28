//! `home/delay.asm`: czekanie przez kilka klatek.

use crate::home::vblank::delay_frame;
use crate::mem::Gb;

/// Czeka `c` klatek.
///
/// # Źródło asm
/// `home/delay.asm` → `DelayFrames` (`call DelayFrame` / `dec c` / `jr nz, DelayFrames`).
///
/// # Zgodność ze sprzętem
/// Dokładnie `c` klatek; jak w asm `c = 0` daje **256** klatek (`dec c` przekręca 0 na $FF).
///
/// # Uproszczenia
/// Brak.
pub async fn delay_frames(gb: &mut Gb, c: u8) {
    let mut c = c;
    loop {
        delay_frame(gb).await;
        c = c.wrapping_sub(1); // dec c — przekręcenie zamierzone, jak w asm
        if c == 0 {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec::{Step, Task};
    use crate::mem::tests::test_gb;

    /// Ile kroków wykonawcy trwa `delay_frames(c)`.
    fn frames_for(c: u8) -> u32 {
        let mut gb = test_gb();
        let mut task = Task::new(async move {
            delay_frames(&mut gb, c).await;
            Ok(())
        });
        let mut steps = 0;
        while task.step() == Step::Running {
            steps += 1;
        }
        steps
    }

    #[test]
    fn delay_frames_trwa_c_klatek() {
        assert_eq!(frames_for(1), 1);
        assert_eq!(frames_for(8), 8);
        assert_eq!(frames_for(255), 255);
    }

    #[test]
    fn delay_frames_zero_to_256_klatek() {
        assert_eq!(frames_for(0), 256);
    }
}
