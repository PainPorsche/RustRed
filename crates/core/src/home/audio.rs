//! `home/audio.asm`, `home/delay.asm`: efekty dźwiękowe jako czas (ETAP R9a, R17).
//!
//! Dźwięk nie jest przeniesiony. Procedury czekające na koniec efektu (`WaitForSoundToFinish`) potrzebują jednak
//! jego długości: w walce [`play_sound`] uruchamia efekt w silniku czasu `Audio2` ([`crate::audio::engine_2`], ETAP R17
//! — liczniki nut z danych pokered, jak na sprzęcie), poza walką zapamiętuje klatkę końca z tabeli zmierzonej
//! w emulatorze (jak D49); [`wait_for_sound_to_finish`] czeka przerwaniami VBlank na oba.

use crate::home::vblank::vblank_interrupt;
use crate::mem::Gb;
use crate::ram::{W_IS_IN_BATTLE, W_LOW_HEALTH_ALARM};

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
    /// `SFX_GET_ITEM_1` poza walką (`TX_SOUND_GET_ITEM_1`; ETAP R16, zmierzony w R23).
    GetItem1,
    /// `SFX_GET_ITEM_2` (ewolucja: „evolved into …!”; ETAP R16).
    GetItem2,
    /// `SFX_SWAP` („1, 2 and… Poof!”; ETAP R16).
    Swap,
    /// `SFX_TINK` (początek ewolucji; ETAP R16).
    Tink,
    /// `SFX_HEAL_HP` (mikstury; ETAP R20).
    HealHp,
    /// `SFX_HEAL_AILMENT` (leki na statusy; ETAP R20).
    HealAilment,
    /// `SFX_BALL_TOSS` (rzut Poké Ballem; ETAP R21).
    BallToss,
    /// `SFX_CAUGHT_MON` („All right! X was caught!”; ETAP R21).
    CaughtMon,
    /// `SFX_DEX_PAGE_ADDED` („New #DEX data will be added…”; ETAP R21).
    DexPageAdded,
    /// `SFX_PURCHASE` (kupno i sprzedaż w sklepie; ETAP R27).
    Purchase,
    /// `SFX_SAVE` (zapis gry, ETAP R29).
    Save,
    /// `SFX_HEALING_MACHINE` (Poké Ball w maszynie Centrum Pokémon, Itemfinder; ETAP R37).
    HealingMachine,
    /// `SFX_TURN_ON_PC` (włączenie komputera; ETAP R38).
    TurnOnPc,
    /// `SFX_ARROW_TILES` (wejście na strzałkę obracającą; ETAP R44).
    ArrowTiles,
    /// `SFX_SHRINK` (Cell Separator w PC Billa; ETAP R44).
    Shrink,
    /// `SFX_SWITCH` (Cell Separator w PC Billa; ETAP R44).
    Switch,
    /// `SFX_TURN_OFF_PC` (wyłączenie komputera; ETAP R38).
    TurnOffPc,
    /// `SFX_ENTER_PC` (wejście do PC z menu komputera; ETAP R38).
    EnterPc,
    /// `SFX_WITHDRAW_DEPOSIT` (przedmiot do PC albo z PC; ETAP R38).
    WithdrawDeposit,
    /// `SFX_DENIED` (TM, którego Pokémon nie może się nauczyć; ETAP R36).
    Denied,
    /// `SFX_TELEPORT_EXIT_1` (gracz znika w górze ekranu; ETAP R39).
    TeleportExit1,
    /// `SFX_TELEPORT_EXIT_2` (obrót w miejscu przed ucieczką; ETAP R39).
    TeleportExit2,
    /// `SFX_TELEPORT_ENTER_1` (gracz spada z góry ekranu; ETAP R39).
    TeleportEnter1,
    /// `SFX_TELEPORT_ENTER_2` (lądowanie; ETAP R39).
    TeleportEnter2,
    /// `SFX_CUT` (ścięcie drzewa, kurz spod głazu; ETAP R41).
    Cut,
    /// `SFX_PUSH_BOULDER` (pchnięcie głazu; ETAP R41).
    PushBoulder,
    /// `SFX_FLY` (skrzydła ptaka przy locie; ETAP R42).
    Fly,
    /// `SFX_GO_INSIDE` (przełącznik w Pokémon Mansion; ETAP R43).
    GoInside,
    /// `SFX_SAFARI_ZONE_PA` (dzwonek windy po drżeniu; ETAP R43).
    SafariZonePa,
    /// `SFX_TRADE_MACHINE` (Poké Ball wymiany po potrząśnięciu; ETAP R43).
    TradeMachine,
}

impl Sfx {
    /// Nazwa stałej efektu w pokered (`constants/music_constants.asm`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Run => "SFX_RUN",
            Self::BallPoof => "SFX_BALL_POOF",
            Self::PressAb => "SFX_PRESS_AB",
            Self::Damage => "SFX_DAMAGE",
            Self::SuperEffective => "SFX_SUPER_EFFECTIVE",
            Self::NotVeryEffective => "SFX_NOT_VERY_EFFECTIVE",
            Self::Poisoned => "SFX_POISONED",
            Self::LevelUp => "SFX_LEVEL_UP",
            Self::GetItem1 => "SFX_GET_ITEM_1",
            Self::GetItem2 => "SFX_GET_ITEM_2",
            Self::Swap => "SFX_SWAP",
            Self::Tink => "SFX_TINK",
            Self::HealHp => "SFX_HEAL_HP",
            Self::HealAilment => "SFX_HEAL_AILMENT",
            Self::BallToss => "SFX_BALL_TOSS",
            Self::CaughtMon => "SFX_CAUGHT_MON",
            Self::DexPageAdded => "SFX_DEX_PAGE_ADDED",
            Self::Purchase => "SFX_PURCHASE",
            Self::Save => "SFX_SAVE",
            Self::HealingMachine => "SFX_HEALING_MACHINE",
            Self::Denied => "SFX_DENIED",
            Self::TurnOnPc => "SFX_TURN_ON_PC",
            Self::ArrowTiles => "SFX_ARROW_TILES",
            Self::Shrink => "SFX_SHRINK",
            Self::Switch => "SFX_SWITCH",
            Self::TurnOffPc => "SFX_TURN_OFF_PC",
            Self::EnterPc => "SFX_ENTER_PC",
            Self::WithdrawDeposit => "SFX_WITHDRAW_DEPOSIT",
            Self::TeleportExit1 => "SFX_TELEPORT_EXIT_1",
            Self::TeleportExit2 => "SFX_TELEPORT_EXIT_2",
            Self::TeleportEnter1 => "SFX_TELEPORT_ENTER_1",
            Self::TeleportEnter2 => "SFX_TELEPORT_ENTER_2",
            Self::Cut => "SFX_CUT",
            Self::PushBoulder => "SFX_PUSH_BOULDER",
            Self::Fly => "SFX_FLY",
            Self::GoInside => "SFX_GO_INSIDE",
            Self::SafariZonePa => "SFX_SAFARI_ZONE_PA",
            Self::TradeMachine => "SFX_TRADE_MACHINE",
        }
    }

    /// Długość efektu w klatkach (golden trace'y walki, ETAP R9a; dźwięki trafienia z modyfikatorami częstotliwości
    /// i tempa z `PlayApplyingAttackSound` — ETAP R12; `SFX_LEVEL_UP` 133 i `SFX_GET_ITEM_2` 181 z trace'ów
    /// `dziki_nauka` i `dziki_ewolucja` — ETAP R16). `SFX_RUN`, `SFX_BALL_POOF`, `SFX_POISONED`, `SFX_SWAP`
    /// `SFX_TINK`, `SFX_HEAL_HP` (poza walką — ETAP R20), `SFX_BALL_TOSS`, `SFX_CAUGHT_MON`
    /// i `SFX_DEX_PAGE_ADDED` (grają tylko w walce, przez silnik `Audio2` — ETAP R21)
    /// kończą się w trace'ach przed następnym `WaitForSoundToFinish`; `SFX_GET_ITEM_1` poza walką 73 (trace'y
    /// `torba_witaminy` i `torba_ewolucja` — ETAP R23; raz 75 przez perkusję muzyki, D86); `SFX_PURCHASE` 19 (trace
    /// `sklep` — ETAP R27); `SFX_HEAL_AILMENT` 26 (trace `kamien` — ETAP R36), `SFX_DENIED` 28 (suma nut
    /// `SFX_Denied_1_Ch5`, nic na niego nie czeka — ETAP R36) i `SFX_HEALING_MACHINE` 11 (kanał 5 w trace'ie
    /// `ukryty_przedmiot` — ETAP R37); `SFX_ENTER_PC` 22, `SFX_TURN_OFF_PC` 18 i `SFX_WITHDRAW_DEPOSIT` 32 (trace'y
    /// `pc_bill` i `pc_gracz` — ETAP R38), `SFX_TURN_ON_PC` 69 (suma nut; gracz zwykle przerywa go dźwiękiem A);
    /// `SFX_TELEPORT_EXIT_1` i `SFX_TELEPORT_ENTER_1` 80 (5 nut × 16 na kanale 5; koniec `ENTER_1` zgodny z trace'em
    /// `lina` — ETAP R39), `SFX_TELEPORT_EXIT_2` 16, `SFX_TELEPORT_ENTER_2` 11 (kanał 8, suma nut); `SFX_CUT` 24 i
    /// `SFX_PUSH_BOULDER` 51 (kanał 8, suma nut — ETAP R41); `SFX_FLY` 32 (kanał 8, 16 nut po 2 klatki — ETAP R42); `SFX_GO_INSIDE` (nic na niego nie czeka),
    /// `SFX_SAFARI_ZONE_PA` 90 (trace `winda`), `SFX_HEAL_HP` i `SFX_TRADE_MACHINE` 33 (dwie nuty po 16 klatek i jedna na
    /// `sound_ret`; trace `wymiana` — ETAP R43).
    #[must_use]
    pub const fn frames(self) -> u8 {
        match self {
            Self::Run
            | Self::BallPoof
            | Self::Poisoned
            | Self::Tink
            | Self::BallToss
            | Self::CaughtMon
            | Self::DexPageAdded
            | Self::GoInside => 0,
            Self::SafariZonePa => SFX_SAFARI_ZONE_PA_FRAMES,
            Self::HealHp | Self::TradeMachine => 33,
            Self::TeleportExit1 | Self::TeleportEnter1 => 80,
            Self::HealAilment => 26,
            Self::HealingMachine | Self::TeleportEnter2 => 11,
            Self::Denied => 28,
            Self::TurnOnPc => 69,
            Self::TurnOffPc => 18,
            Self::WithdrawDeposit | Self::Fly => 32,
            Self::LevelUp => 133,
            Self::Swap => 13,
            Self::GetItem2 => 181,
            Self::GetItem1 => 73,
            Self::Damage => 23,
            Self::SuperEffective | Self::EnterPc => 22,
            Self::NotVeryEffective => 34,
            Self::PressAb => 17,
            Self::Purchase => 19,
            Self::Save => SFX_SAVE_FRAMES,
            Self::Cut => 24,
            Self::PushBoulder => 51,
            // ETAP R44: suma długości nut + 1 (bez nagrania poza strzałkami).
            Self::TeleportExit2 | Self::ArrowTiles | Self::Switch => 16,
            Self::Shrink => 76,
        }
    }
}

/// Klatki `SFX_SAFARI_ZONE_PA` (dzwonek windy, `ShakeElevator.musicLoop`; golden trace `winda`, ETAP R43).
const SFX_SAFARI_ZONE_PA_FRAMES: u8 = 90;

/// Klatki `SFX_SAVE` poza walką (golden trace `zapis`, ETAP R29: pętla `WaitForSoundToFinish` 44 i 40 klatek —
/// kanał 8 sprawdza też perkusję muzyki; port bierze środek).
const SFX_SAVE_FRAMES: u8 = 42;

/// Uruchamia efekt dźwiękowy: w walce przez silnik czasu `Audio2` ([`crate::audio::engine_2`], ETAP R17), poza
/// walką — koniec za [`Sfx::frames`] klatek.
///
/// # Źródło asm
/// `home/audio.asm` → `PlaySound` (efekt na kanałach 5–8; przy `wAudioFadeOutControl` ≠ 0 efekt nie gra).
///
/// # Uproszczenia
/// Dźwięk nie gra; poza walką (banki `Audio1`/`Audio3`) czas z tabeli zmierzonej w emulatorze.
pub fn play_sound(gb: &mut Gb, sfx: Sfx) {
    if gb.r8(W_IS_IN_BATTLE) != 0 {
        if let Some(id) = gb.data.battle.sfx.id(sfx.name()) {
            play_sound_id(gb, id);
        }
        return;
    }
    gb.sound_end = gb.frame.saturating_add(u64::from(sfx.frames()));
}

/// `PlaySound` z numerem efektu banku walki (`Audio2_PlaySound`; np. dźwięki ruchów z `GetMoveSound`).
///
/// # Źródło asm
/// `home/audio.asm` → `PlaySound` (`.noFadeOut`, `Audio2_PlaySound`).
pub fn play_sound_id(gb: &mut Gb, id: u8) {
    if gb.r8(crate::ram::W_AUDIO_FADE_OUT_CONTROL) != 0 {
        return;
    }
    crate::audio::engine_2::audio2_play_sound(gb, id);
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
    while gb.frame < gb.sound_end || crate::audio::engine_2::sfx_playing(gb) {
        vblank_interrupt(gb).await;
    }
}

/// [`wait_for_sound_to_finish`], a w testach z wyrocznią `# pc` — tyle klatek, ile pętla `.waitLoop` trwała
/// w emulatorze, dopóki ekran (`wTileMap`) się nie zmienia (ETAP R22).
///
/// # Źródło asm
/// `home/delay.asm` → `WaitForSoundToFinish`.
///
/// # Zgodność ze sprzętem
/// Pętla sprawdza też kanał 8, na którym muzyka gra perkusję (instrumenty szumu jako efekty) — poza walką czas
/// zależy od muzyki, której port nie odtwarza; w grze długość efektu z tabeli.
pub async fn wait_for_sound_to_finish_oracle(gb: &mut Gb) {
    if gb.vblank_labels.is_none() {
        wait_for_sound_to_finish(gb).await;
        return;
    }
    // Dwa czekania jedno po drugim (`SwitchPartyMon_ClearGfx` × 2) — koniec pierwszego rozpoznaje stan ekranu:
    // VBlank, w którym emulator ma już inny `wTileMap`, wypada po nim.
    while crate::home::update_sprites::oracle(gb)
        .is_some_and(|(label, ..)| label.starts_with("WaitForSoundToFinish"))
        && crate::home::update_sprites::expected_column(gb, "#wTileMap")
            .is_none_or(|want| gb.read_column("#wTileMap") == Some(want))
    {
        vblank_interrupt(gb).await;
    }
    gb.sound_end = gb.frame;
}

/// Muzyka mapy (pieszo), roweru albo Surfa: najpierw czeka na koniec efektu dźwiękowego (ETAP R42).
///
/// # Źródło asm
/// `home/audio.asm` → `PlayDefaultMusic` (`WaitForSoundToFinish`, `PlayDefaultMusicCommon`).
///
/// # Uproszczenia
/// Muzyka nie gra — zostaje czas czekania na efekt ([`wait_for_sound_to_finish_oracle`]).
pub async fn play_default_music(gb: &mut Gb) {
    wait_for_sound_to_finish_oracle(gb).await;
}

/// `PlaySoundWaitForCurrent`: czeka na koniec bieżącego efektu i uruchamia następny.
///
/// # Źródło asm
/// `home/delay.asm` → `PlaySoundWaitForCurrent`.
pub async fn play_sound_wait_for_current(gb: &mut Gb, sfx: Sfx) {
    wait_for_sound_to_finish(gb).await;
    play_sound(gb, sfx);
}

/// Klatki wyciszania muzyki przy `wAudioFadeOutControl` = `fade`: 8 poziomów głośności (od `$77` do zera i koniec) po
/// `fade` + 1 klatek — 72 dla `fade` = 8 (golden trace `dziki_porazka`, ETAP R10), 40 dla 4 (`centrum`, ETAP R37).
///
/// # Źródło asm
/// `home/fade_audio.asm` → `FadeOutAudio` (`.fadingOut`, `.counterReachedZero`, `.fadeOutComplete`).
#[must_use]
pub const fn fade_out_frames(fade: u8) -> u64 {
    (fade as u64 + 1) * 8
}

/// Wycisza muzykę: `wAudioFadeOutControl = fade`, `SFX_STOP_ALL_MUSIC`, czekanie na koniec wyciszania.
///
/// # Źródło asm
/// `home/overworld.asm` → `StopMusic` (`.wait` na `wAudioFadeOutControl`, `StopAllSounds`).
///
/// # Zgodność ze sprzętem
/// Pętla bez `DelayFrame` — licznik zeruje silnik dźwięku w VBlank, więc czas liczy się przerwaniami.
///
/// # Uproszczenia
/// Dźwięk nie gra: długość wyciszenia z [`fade_out_frames`]. `StopAllSounds` kończy też efekty dźwiękowe.
pub async fn stop_music(gb: &mut Gb, fade: u8) {
    gb.w8(crate::ram::W_AUDIO_FADE_OUT_CONTROL, fade);
    let end = gb.frame.saturating_add(fade_out_frames(fade));
    while gb.frame < end {
        vblank_interrupt(gb).await;
    }
    gb.w8(crate::ram::W_AUDIO_FADE_OUT_CONTROL, 0);
    gb.sound_end = gb.frame;
}

/// Wycisza muzykę i czeka w pętli `label` na koniec wyciszania (ETAP R37): w testach tyle klatek, ile pętla trwała
/// w emulatorze (wyrocznia `# pc`), w grze [`fade_out_frames`].
///
/// # Źródło asm
/// `home/audio.asm` → `PlaySound` z `SFX_STOP_ALL_MUSIC` (`.fadeOut`); pętla wywołującego na `wAudioFadeOutControl`.
pub async fn fade_out_music(gb: &mut Gb, fade: u8, label: &str) {
    gb.w8(crate::ram::W_AUDIO_FADE_OUT_CONTROL, 0xFF); // SFX_STOP_ALL_MUSIC po `.fadeOut`
    let end = gb.frame.saturating_add(fade_out_frames(fade));
    if gb.vblank_labels.is_some() {
        while crate::home::update_sprites::oracle(gb).is_some_and(|(name, ..)| name == label) {
            vblank_interrupt(gb).await;
        }
    } else {
        while gb.frame < end {
            vblank_interrupt(gb).await;
        }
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
