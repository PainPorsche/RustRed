//! `home/audio.asm`, `home/delay.asm`: efekty dźwiękowe jako czas (ETAP R9a).
//!
//! Dźwięk nie jest przeniesiony. Procedury czekające na koniec efektu (`WaitForSoundToFinish`) potrzebują jednak
//! jego długości: [`play_sound`] zapamiętuje klatkę końca z tabeli zmierzonej w emulatorze (jak D49), a
//! [`wait_for_sound_to_finish`] czeka do niej przerwaniami VBlank.

use crate::home::vblank::vblank_interrupt;
use crate::mem::Gb;
use crate::ram::W_LOW_HEALTH_ALARM;

/// Efekt dźwiękowy z długością w klatkach (od `PlaySound` do zera w `wChannelSoundIDs` kanałów 5, 6 i 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sfx {
    /// `SFX_RUN` (ucieczka z walki).
    Run,
    /// `SFX_BALL_POOF` (Poké Ball otwiera się przy wypuszczeniu Pokémona).
    BallPoof,
    /// `SFX_PRESS_AB` (A/B w menu i w przewijaniu tekstu).
    PressAb,
    /// `SFX_DAMAGE` (trafienie zwykłe; ETAP R9b1).
    Damage,
    /// `SFX_SUPER_EFFECTIVE`.
    SuperEffective,
    /// `SFX_NOT_VERY_EFFECTIVE`.
    NotVeryEffective,
}

impl Sfx {
    /// Długość efektu w klatkach (golden trace'y walki, ETAP R9a). `SFX_RUN` i `SFX_BALL_POOF` kończą się w trace'ach
    /// przed następnym `WaitForSoundToFinish` (tekst „Got away safely!”, reszta animacji) — długość niezmierzona, 0.
    #[must_use]
    pub const fn frames(self) -> u8 {
        match self {
            Self::Run | Self::BallPoof | Self::Damage | Self::SuperEffective | Self::NotVeryEffective => 0,
            Self::PressAb => 17,
        }
    }
}

/// Uruchamia efekt dźwiękowy: koniec za [`Sfx::frames`] klatek.
///
/// # Źródło asm
/// `home/audio.asm` → `PlaySound` (efekt na kanałach 5–8).
///
/// # Uproszczenia
/// Dźwięk nie gra; zapamiętany jest tylko czas trwania.
pub fn play_sound(gb: &mut Gb, sfx: Sfx) {
    gb.sound_end = gb.frame.saturating_add(u64::from(sfx.frames()));
}

/// Czeka, aż skończy się efekt dźwiękowy (przy włączonym alarmie niskiego HP — od razu).
///
/// # Źródło asm
/// `home/delay.asm` → `WaitForSoundToFinish` (`wLowHealthAlarm & $80`, pętla na `wChannelSoundIDs + CHAN5/6/8`).
///
/// # Zgodność ze sprzętem
/// Pętla bez `DelayFrame` — koniec efektu przychodzi w VBlank (silnik dźwięku), więc czas liczy się przerwaniami.
///
/// # Uproszczenia
/// Koniec efektu z tabeli [`Sfx::frames`], nie z silnika dźwięku.
pub async fn wait_for_sound_to_finish(gb: &mut Gb) {
    if gb.r8(W_LOW_HEALTH_ALARM) & 0x80 != 0 {
        return;
    }
    while gb.frame < gb.sound_end {
        vblank_interrupt(gb).await;
    }
}

/// `PlaySoundWaitForCurrent`: czeka na koniec bieżącego efektu i uruchamia następny.
///
/// # Źródło asm
/// `home/delay.asm` → `PlaySoundWaitForCurrent`.
pub async fn play_sound_wait_for_current(gb: &mut Gb, sfx: Sfx) {
    wait_for_sound_to_finish(gb).await;
    play_sound(gb, sfx);
}
