//! `audio/engine_2.asm`: drugi silnik dźwięku (bank walki) — tylko czas kanałów efektów 5–8 (ETAP R17).
//!
//! Dźwięk nie gra. Stan kanałów leży w WRAM pod adresami `wChannel…` jak na sprzęcie. Silnik czyta polecenia efektów bajt po bajcie (dane z [`crate::data::SfxData`]) i liczy
//! liczniki nut, pętle, wywołania i koniec efektu dokładnie jak `Audio2_UpdateMusic` w każdym VBlank, więc
//! `WaitForSoundToFinish` (zero w `wChannelSoundIDs` kanałów 5, 6 i 8) kończy się w tej samej klatce co na sprzęcie
//! — także przy modyfikatorach tempa (`wTempoModifier`) dźwięków ruchów i krzyków.

use crate::mem::Gb;
use crate::ram::{
    W_CHANNEL_COMMAND_POINTERS as PTR, W_CHANNEL_COMMAND_POINTERS, W_CHANNEL_FLAGS1 as F1,
    W_CHANNEL_FLAGS2 as F2, W_CHANNEL_LOOP_COUNTERS as LOOP, W_CHANNEL_NOTE_DELAY_COUNTERS as CNT,
    W_CHANNEL_NOTE_DELAY_COUNTERS, W_CHANNEL_NOTE_DELAY_COUNTERS_FRACTIONAL_PART as FRAC,
    W_CHANNEL_NOTE_SPEEDS as SPD, W_CHANNEL_RETURN_ADDRESSES as RET, W_CHANNEL_SOUND_IDS,
    W_FREQUENCY_MODIFIER, W_LOW_HEALTH_ALARM, W_SFX_TEMPO, W_TEMPO_MODIFIER,
};

/// `CHAN4` (kanał szumu muzyki).
const CHAN4: u8 = 3;
/// `CHAN5` (pierwszy kanał efektów).
const CHAN5: u8 = 4;
/// `CHAN8` (kanał szumu efektów).
const CHAN8: u8 = 7;
/// `BIT_SOUND_CALL` (`wChannelFlags1`).
const SOUND_CALL: u8 = 1 << 1;
/// `BIT_NOISE_OR_SFX` (`wChannelFlags1`).
const NOISE_OR_SFX: u8 = 1 << 2;
/// `BIT_EXECUTE_MUSIC` (`wChannelFlags2`).
const EXECUTE_MUSIC: u8 = 1;
/// `SFX_STOP_ALL_MUSIC`.
pub const SFX_STOP_ALL_MUSIC: u8 = 0xFF;

/// Numer efektu na kanale `c` (`wChannelSoundIDs`).
fn sound_id(gb: &Gb, c: u8) -> u8 {
    gb.r8(W_CHANNEL_SOUND_IDS.wrapping_add(u16::from(c)))
}

/// Ustawia numer efektu na kanale `c`.
fn set_sound_id(gb: &mut Gb, c: u8, id: u8) {
    gb.w8(W_CHANNEL_SOUND_IDS.wrapping_add(u16::from(c)), id);
}

/// Bajt tablicy kanału `base` (np. `wChannelFlags1`) dla kanału `c`.
fn get(gb: &Gb, base: u16, c: u8) -> u8 {
    gb.r8(base.wrapping_add(u16::from(c)))
}

/// Zapis bajtu tablicy kanału.
fn set(gb: &mut Gb, base: u16, c: u8, value: u8) {
    gb.w8(base.wrapping_add(u16::from(c)), value);
}

/// Słowo (little endian) tablicy kanału `base` (`wChannelCommandPointers`, `wChannelReturnAddresses`).
fn get16(gb: &Gb, base: u16, c: u8) -> u16 {
    let at = base.wrapping_add(2 * u16::from(c));
    u16::from_le_bytes([gb.r8(at), gb.r8(at.wrapping_add(1))])
}

/// Zapis słowa tablicy kanału.
fn set16(gb: &mut Gb, base: u16, c: u8, value: u16) {
    let at = base.wrapping_add(2 * u16::from(c));
    let [lo, hi] = value.to_le_bytes();
    gb.w8(at, lo);
    gb.w8(at.wrapping_add(1), hi);
}

/// `Audio2_OverwriteChannelPointer`: wskaźnik poleceń kanału `c` (od 0) na przesunięcie `ptr` w kodzie efektów
/// (`Music_PokeFluteInBattle`, ETAP R39).
///
/// # Źródło asm
/// `audio/poke_flute.asm` → `Audio2_OverwriteChannelPointer`.
pub fn overwrite_channel_pointer(gb: &mut Gb, c: u8, ptr: u16) {
    set16(gb, PTR, c, ptr);
}

/// `Audio2_GetNextMusicByte`: bajt polecenia kanału `c` i przesunięcie wskaźnika.
fn next_byte(gb: &mut Gb, c: u8) -> u8 {
    let pointer = get16(gb, PTR, c);
    let byte = gb
        .data
        .battle
        .sfx
        .code
        .get(usize::from(pointer))
        .copied()
        .unwrap_or(0xFF);
    set16(gb, PTR, c, pointer.wrapping_add(1));
    byte
}

/// `Audio2_IsCry`: na kanale 5 gra krzyk (`CRY_SFX_START` ≤ numer < `CRY_SFX_END`).
fn is_cry(gb: &Gb) -> bool {
    let id = sound_id(gb, CHAN5);
    let sfx = &gb.data.battle.sfx;
    id >= sfx.cry_sfx_start && id < sfx.cry_sfx_end
}

/// `Audio2_IsBattleSFX`: (`wChannelSoundIDs + CHAN8` | `+ CHAN5`) w zakresie efektów walki.
fn is_battle_sfx(gb: &Gb) -> bool {
    let id = sound_id(gb, CHAN8) | sound_id(gb, CHAN5);
    let sfx = &gb.data.battle.sfx;
    id >= sfx.battle_sfx_start && id < sfx.battle_sfx_end
}

/// Aktualizacja kanałów efektów w VBlank (kanały muzyki pominięte — muzyka nie jest przeniesiona).
///
/// # Źródło asm
/// `audio/engine_2.asm` → `Audio2_UpdateMusic`, `Audio2_ApplyMusicAffects` (licznik nuty), `Audio2_PlayNextNote`.
///
/// # Uproszczenia
/// Wibrato, przesuwanie wysokości i rejestry sprzętu pominięte — nie wpływają na czas.
pub fn audio2_update_music(gb: &mut Gb) {
    for c in CHAN5..=CHAN8 {
        if sound_id(gb, c) == 0 {
            continue;
        }
        let counter = get(gb, CNT, c);
        if counter == 1 {
            // Audio2_PlayNextNote (tylko w tej kopii silnika: kanał 5 stoi przy alarmie niskiego HP)
            if c == CHAN5 && gb.r8(W_LOW_HEALTH_ALARM) & 0x80 != 0 {
                continue;
            }
            sound_ret(gb, c);
        } else {
            set(gb, CNT, c, counter.wrapping_sub(1));
        }
    }
}

/// Wykonuje polecenia kanału `c` do najbliższej nuty albo końca efektu.
///
/// # Źródło asm
/// `audio/engine_2.asm` → `Audio2_sound_ret` … `Audio2_note` (łańcuch porównań numeru polecenia).
fn sound_ret(gb: &mut Gb, c: u8) {
    // Pętla zamiast `jp Audio2_sound_ret` po poleceniach bez czasu; limit chroni przed złymi danymi.
    for _ in 0..1024 {
        let d = next_byte(gb, c);
        match d {
            0xFF => {
                if sound_ret_end(gb, c) {
                    return;
                }
            }
            0xFD => {
                let lo = next_byte(gb, c);
                let hi = next_byte(gb, c);
                let back = get16(gb, PTR, c);
                set16(gb, RET, c, back);
                set16(gb, PTR, c, u16::from_le_bytes([lo, hi]));
                let flags = get(gb, F1, c);
                set(gb, F1, c, flags | SOUND_CALL);
            }
            0xFE => {
                let count = next_byte(gb, c);
                let counter = get(gb, LOOP, c);
                if count != 0 && counter == count {
                    set(gb, LOOP, c, 1);
                    next_byte(gb, c);
                    next_byte(gb, c);
                    continue;
                }
                if count != 0 {
                    set(gb, LOOP, c, counter.wrapping_add(1));
                }
                let lo = next_byte(gb, c);
                let hi = next_byte(gb, c);
                set16(gb, PTR, c, u16::from_le_bytes([lo, hi]));
            }
            _ if d & 0xF0 == 0xD0 => {
                // note_type: prędkość; parametr na każdym kanale poza CHAN4
                set(gb, SPD, c, d & 0xF);
                if c != CHAN4 {
                    next_byte(gb, c);
                }
            }
            0xE8 | 0xF8 => {
                if d == 0xF8 {
                    let f2 = get(gb, F2, c);
                    set(gb, F2, c, f2 | EXECUTE_MUSIC);
                }
            }
            0xEA => {
                next_byte(gb, c);
                next_byte(gb, c);
            }
            0xEB => {
                // pitch_slide: dwa parametry, potem nuta
                next_byte(gb, c);
                next_byte(gb, c);
                let note = next_byte(gb, c);
                note_length(gb, c, note);
                return;
            }
            0xEC | 0xEE | 0xF0 | 0xFC => {
                next_byte(gb, c);
            }
            0xEF => {
                // unknownmusic0xef: efekt na innych kanałach (nieużywane w efektach walki)
                next_byte(gb, c);
            }
            0xED => {
                let hi = next_byte(gb, c);
                let lo = next_byte(gb, c);
                gb.w8(W_SFX_TEMPO, hi);
                gb.w8(W_SFX_TEMPO + 1, lo);
                for k in CHAN5..=CHAN8 {
                    set(gb, FRAC, k, 0);
                }
            }
            _ if d & 0xF0 == 0xE0 => {} // octave
            _ if d & 0xF0 == 0x20 && get(gb, F2, c) & EXECUTE_MUSIC == 0 => {
                // sfx_note: długość, potem głośność i częstotliwość (na kanale szumu 1 bajt)
                note_length(gb, c, d);
                next_byte(gb, c);
                next_byte(gb, c);
                if c != CHAN8 {
                    next_byte(gb, c);
                }
                return;
            }
            0x10 if get(gb, F2, c) & EXECUTE_MUSIC == 0 => {
                next_byte(gb, c); // pitch_sweep
            }
            _ => {
                // Audio2_note (nuta albo pauza) — kanały efektów nie są kanałem CHAN4
                note_length(gb, c, d);
                return;
            }
        }
    }
    set_sound_id(gb, c, 0);
}

/// Polecenie `sound_ret` kanału `c`: powrót z `sound_call` (`false` — dalej polecenia) albo koniec efektu (`true`;
/// przy krzyku kanały 6–8 cofają się o polecenie, dopóki gra kanał 5).
///
/// # Źródło asm
/// `audio/engine_2.asm` → `Audio2_sound_ret` (`.returnFromCall`, `.noiseOrSfxChannel`, `.afterDisable`, `.cry`,
/// `Audio2_GoBackOneCommandIfCry`, `.skipCry`).
fn sound_ret_end(gb: &mut Gb, c: u8) -> bool {
    let flags = get(gb, F1, c);
    if flags & SOUND_CALL != 0 {
        set(gb, F1, c, flags & !SOUND_CALL);
        let back = get16(gb, RET, c);
        set16(gb, PTR, c, back);
        return false;
    }
    set(gb, F1, c, flags & !NOISE_OR_SFX);
    let f2 = get(gb, F2, c);
    set(gb, F2, c, f2 & !EXECUTE_MUSIC);
    if is_cry(gb) && c != CHAN5 {
        let p = get16(gb, PTR, c);
        set16(gb, PTR, c, p.wrapping_sub(1));
        return true;
    }
    set_sound_id(gb, c, 0);
    true
}

/// Licznik nuty: (`d` & $F + 1) × prędkość × tempo + część ułamkowa.
///
/// # Źródło asm
/// `audio/engine_2.asm` → `Audio2_note_length`, `Audio2_MultiplyAdd`, `Audio2_SetSfxTempo`.
fn note_length(gb: &mut Gb, c: u8, d: u8) {
    let length = u16::from((d & 0xF) + 1);
    let speed = u16::from(get(gb, SPD, c));
    let product = (length.wrapping_mul(speed) & 0xFF) as u8; // `ld a, l`
    let tempo: u16 = if c == CHAN8 {
        0x100
    } else {
        audio2_set_sfx_tempo(gb);
        u16::from_be_bytes([gb.r8(W_SFX_TEMPO), gb.r8(W_SFX_TEMPO + 1)])
    };
    let fraction = u16::from(get(gb, FRAC, c));
    let total = fraction.wrapping_add(u16::from(product).wrapping_mul(tempo));
    let [hi, lo] = total.to_be_bytes();
    set(gb, FRAC, c, lo);
    set(gb, CNT, c, hi);
}

/// `Audio2_SetSfxTempo`: przy krzyku albo efekcie walki tempo $80 + `wTempoModifier`, inaczej $100.
fn audio2_set_sfx_tempo(gb: &mut Gb) {
    let [hi, lo] = if is_cry(gb) || is_battle_sfx(gb) {
        (0x80_u16 + u16::from(gb.r8(W_TEMPO_MODIFIER))).to_be_bytes()
    } else {
        [1, 0]
    };
    gb.w8(W_SFX_TEMPO, hi);
    gb.w8(W_SFX_TEMPO + 1, lo);
}

/// Uruchamia efekt `id` na jego kanałach (z pierwszeństwem efektu o niższym numerze) albo zatrzymuje wszystko
/// (`SFX_STOP_ALL_MUSIC`).
///
/// # Źródło asm
/// `audio/engine_2.asm` → `Audio2_PlaySound` (`.playSfx`, `.sfxChannelLoop`, `.playChannel`, `.playSoundCommon`,
/// `.cry`, `.stopAllAudio`).
///
/// # Uproszczenia
/// Muzyka (numery powyżej efektów) nie jest przeniesiona — tylko efekty.
pub fn audio2_play_sound(gb: &mut Gb, id: u8) {
    if id == SFX_STOP_ALL_MUSIC {
        // .stopAllAudio: $A0 bajtów od `wChannelCommandPointers` = 0, liczniki nut, pętli i prędkości = 1
        // (części ułamkowe zostają), `wSfxTempo` = $100
        gb.fill_mem(W_CHANNEL_COMMAND_POINTERS, 0xA0, 0);
        gb.fill_mem(W_CHANNEL_NOTE_DELAY_COUNTERS, 0x18, 1);
        gb.w8(W_SFX_TEMPO, 1);
        gb.w8(W_SFX_TEMPO + 1, 0);
        return;
    }
    let base = usize::from(id) * 3;
    let header = |gb: &Gb, i: usize| gb.data.battle.sfx.headers.get(base + i).copied().unwrap_or(0);
    let count = usize::from(header(gb, 0) >> 6);
    // .sfxChannelLoop: kanały od ostatniego do pierwszego
    for k in (0..=count).rev() {
        let c = header(gb, k * 3) & 0xF;
        let current = sound_id(gb, c);
        if current != 0 {
            let noise_end = gb.data.battle.sfx.noise_instruments_end;
            if c == CHAN8 {
                if id < noise_end {
                    return;
                }
                if current > noise_end && id > current {
                    return;
                }
            } else if id > current {
                return;
            }
        }
        // .playChannel
        set16(gb, RET, c, 0);
        set16(gb, PTR, c, 0);
        set_sound_id(gb, c, 0);
        set(gb, F1, c, 0);
        set(gb, F2, c, 0);
        set(gb, LOOP, c, 1);
        set(gb, CNT, c, 1);
        set(gb, SPD, c, 1);
    }
    // .playSoundCommon
    for k in 0..=count {
        let c = header(gb, k * 3) & 0xF;
        set_sound_id(gb, c, id);
        if c >= CHAN4 {
            let f = get(gb, F1, c);
            set(gb, F1, c, f | NOISE_OR_SFX);
        }
        let pointer = u16::from_le_bytes([header(gb, k * 3 + 1), header(gb, k * 3 + 2)]);
        set16(gb, PTR, c, pointer);
    }
    let sfx = &gb.data.battle.sfx;
    if id >= sfx.cry_sfx_start && id < sfx.cry_sfx_end {
        let cry_ret = sfx.cry_ret;
        for c in CHAN5..=CHAN8 {
            set_sound_id(gb, c, id);
        }
        set16(gb, PTR, CHAN5 + 2, cry_ret);
    }
}

/// `GetCryData` + krzyk: numer efektu krzyku gatunku `species` i modyfikatory `wFrequencyModifier`,
/// `wTempoModifier` z `CryData`.
///
/// # Źródło asm
/// `home/pokemon.asm` → `GetCryData`.
pub fn get_cry_data(gb: &mut Gb, species: u8) -> u8 {
    let [cry, pitch, length] = gb
        .data
        .battle
        .sfx
        .cries
        .get(usize::from(species.wrapping_sub(1)))
        .copied()
        .unwrap_or_default();
    gb.w8(W_FREQUENCY_MODIFIER, pitch);
    gb.w8(W_TEMPO_MODIFIER, length);
    cry.wrapping_mul(3).wrapping_add(gb.data.battle.sfx.cry_sfx_start)
}

/// Kanały 5, 6 albo 8 wciąż grają (warunek pętli `WaitForSoundToFinish`).
#[must_use]
pub fn sfx_playing(gb: &Gb) -> bool {
    sound_id(gb, CHAN5) | sound_id(gb, CHAN5 + 1) | sound_id(gb, CHAN8) != 0
}
