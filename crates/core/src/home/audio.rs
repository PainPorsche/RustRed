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
    /// `SFX_DAMAGE` (trafienie zwykłe; ETAP R9b1, długość z trace'u `dziki_leczenie`).
    Damage,
    /// `SFX_SUPER_EFFECTIVE`.
    SuperEffective,
    /// `SFX_NOT_VERY_EFFECTIVE`.
    NotVeryEffective,
    /// `SFX_POISONED` (trucizna poza walką; ETAP R12).
    Poisoned,
    /// `SFX_LEVEL_UP` (awans i nauka ruchu w walce, `TX_SOUND_LEVEL_UP`; ETAP R16).
    LevelUp,
    /// `SFX_GET_ITEM_1` poza walką (`TX_SOUND_GET_ITEM_1`; ETAP R16 — niezmierzony).
    GetItem1,
    /// `SFX_GET_ITEM_2` (ewolucja: „evolved into …!”; ETAP R16).
    GetItem2,
    /// `SFX_SWAP` („1, 2 and… Poof!”; ETAP R16).
    Swap,
    /// `SFX_TINK` (początek ewolucji; ETAP R16).
    Tink,
}

impl Sfx {
    /// Długość efektu w klatkach (golden trace'y walki, ETAP R9a; dźwięki trafienia z modyfikatorami częstotliwości
    /// i tempa z `PlayApplyingAttackSound` — ETAP R12; `SFX_LEVEL_UP` 133 i `SFX_GET_ITEM_2` 181 z trace'ów
    /// `dziki_nauka` i `dziki_ewolucja` — ETAP R16). `SFX_RUN`, `SFX_BALL_POOF`, `SFX_POISONED`, `SFX_SWAP`
    /// i `SFX_TINK` kończą się w trace'ach przed następnym `WaitForSoundToFinish`, a `SFX_GET_ITEM_1` poza walką nie
    /// występuje w trace'ach — długość niezmierzona, 0.
    #[must_use]
    pub const fn frames(self) -> u8 {
        match self {
            Self::Run | Self::BallPoof | Self::Poisoned | Self::GetItem1 | Self::Swap | Self::Tink => 0,
            Self::LevelUp => 133,
            Self::GetItem2 => 181,
            Self::Damage => 23,
            Self::SuperEffective => 22,
            Self::NotVeryEffective => 34,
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

/// Klatki wyciszania muzyki w `StopMusic` przy `wAudioFadeOutControl = 8` (golden trace `dziki_porazka`: pętla
/// `StopMusic.wait` od wywołania do zera licznika; ETAP R10).
pub const STOP_MUSIC_FADE_8_FRAMES: u64 = 72;

/// Wycisza muzykę: `wAudioFadeOutControl = fade`, `SFX_STOP_ALL_MUSIC`, czekanie na koniec wyciszania.
///
/// # Źródło asm
/// `home/overworld.asm` → `StopMusic` (`.wait` na `wAudioFadeOutControl`, `StopAllSounds`).
///
/// # Zgodność ze sprzętem
/// Pętla bez `DelayFrame` — licznik zeruje silnik dźwięku w VBlank, więc czas liczy się przerwaniami.
///
/// # Uproszczenia
/// Dźwięk nie gra: długość wyciszenia z pomiaru ([`STOP_MUSIC_FADE_8_FRAMES`], tylko `fade = 8`; inne wartości —
/// ta sama długość, do zmierzenia z kolejnymi trasami). `StopAllSounds` kończy też efekty dźwiękowe.
pub async fn stop_music(gb: &mut Gb, fade: u8) {
    gb.w8(crate::ram::W_AUDIO_FADE_OUT_CONTROL, fade);
    let end = gb.frame.saturating_add(STOP_MUSIC_FADE_8_FRAMES);
    while gb.frame < end {
        vblank_interrupt(gb).await;
    }
    gb.w8(crate::ram::W_AUDIO_FADE_OUT_CONTROL, 0);
    gb.sound_end = gb.frame;
}

/// `CRY_SFX_END` (`SFX_CRY_25 + 3`): identyfikator „koniec dźwięku” wpisywany na kanał 5 przez alarm.
const CRY_SFX_END: u8 = 0x86;
/// `DISABLE_LOW_HEALTH_ALARM`.
const DISABLE_LOW_HEALTH_ALARM: u8 = 0xFF;

/// Alarm niskiego HP w VBlank: licznik 30 klatek w `wLowHealthAlarm` (ton wysoki przy 0, niski przy 20), kanał 5
/// zajęty przez `CRY_SFX_END`; `$FF` wyłącza alarm.
///
/// # Źródło asm
/// `audio/low_health_alarm.asm` → `Music_DoLowHealthAlarm` (`.notToneHi`, `.noTone`, `.resetTimer`,
/// `.disableAlarm`); `home/vblank.asm` → `VBlank.audio2`.
///
/// # Zgodność ze sprzętem
/// VBlank woła procedurę tylko przy banku muzyki `Audio2` (muzyka walk) — port: tylko w walce (`wIsInBattle` ≠ 0).
///
/// # Uproszczenia
/// Rejestry kanału 1 (ton alarmu) pominięte — dźwięk nie gra.
pub fn music_do_low_health_alarm(gb: &mut Gb) {
    if gb.r8(crate::ram::W_IS_IN_BATTLE) == 0 {
        return;
    }
    let alarm = gb.r8(W_LOW_HEALTH_ALARM);
    if alarm == DISABLE_LOW_HEALTH_ALARM {
        gb.w8(W_LOW_HEALTH_ALARM, 0);
        gb.w8(crate::ram::W_CHANNEL_SOUND_IDS + 4, 0);
        return;
    }
    if alarm & 0x80 == 0 {
        return;
    }
    let timer = alarm & 0x7F;
    let next = if timer == 0 {
        30
    } else {
        gb.w8(crate::ram::W_CHANNEL_SOUND_IDS + 4, CRY_SFX_END);
        timer - 1
    };
    gb.w8(W_LOW_HEALTH_ALARM, next | 0x80);
}
