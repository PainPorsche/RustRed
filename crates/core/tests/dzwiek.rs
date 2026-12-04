//! Silnik czasu efektów `Audio2` (ETAP R17) wobec długości zmierzonych w emulatorze (D49, D66, D75, D80).

#![allow(clippy::panic, clippy::unwrap_used)]

use std::path::PathBuf;
use std::rc::Rc;

use rustred_asm::fs::PokeredDir;
use rustred_asm::loader::load_game_data;
use rustred_core::audio::engine_2::{audio2_play_sound, audio2_update_music, get_cry_data, sfx_playing};
use rustred_core::data::GameData;
use rustred_core::mem::{DivModel, Gb};
use rustred_core::port::HostPort;
use rustred_core::ram::W_TEMPO_MODIFIER;

/// Dane pokered (`POKERED_DIR` albo `./pokered`); bez nich test się pomija.
fn game_data() -> Option<GameData> {
    let path = std::env::var_os("POKERED_DIR").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../pokered"),
        PathBuf::from,
    );
    match PokeredDir::open(&path).and_then(|dir| load_game_data(&dir)) {
        Ok(data) => Some(data),
        Err(error) if std::env::var_os("POKERED_DIR").is_some() => panic!("POKERED_DIR: {error}"),
        Err(_) => None,
    }
}

/// Liczba przerwań `VBlank` od `PlaySound` (efekt `id`) do końca `WaitForSoundToFinish`.
fn frames(gb: &mut Gb, id: u8) -> u32 {
    audio2_play_sound(gb, id);
    let mut n = 0;
    while sfx_playing(gb) && n < 2000 {
        audio2_update_music(gb);
        n += 1;
    }
    n
}

#[test]
fn dlugosci_efektow_jak_w_emulatorze() {
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    let mut gb = Gb::after_init(Rc::new(HostPort::new()), data.clone(), DivModel::default());
    let id = |n: &str| data.battle.sfx.id(n).unwrap();
    assert_eq!(frames(&mut gb, id("SFX_PRESS_AB")), 17);
    assert_eq!(frames(&mut gb, id("SFX_LEVEL_UP")), 133);
    assert_eq!(frames(&mut gb, id("SFX_GET_ITEM_2")), 181);
    for (name, tempo, expected) in [
        ("SFX_DAMAGE", 0x30, 23),
        ("SFX_SUPER_EFFECTIVE", 0xFF, 22),
        ("SFX_NOT_VERY_EFFECTIVE", 0x01, 34),
    ] {
        gb.w8(W_TEMPO_MODIFIER, tempo);
        assert_eq!(frames(&mut gb, id(name)), expected, "{name}");
    }
    // Krzyki przeciwnika (`PlayCry` w `PrintBeginningBattleText`, pomiar 151 gatunków — D66).
    let mut bad = Vec::new();
    let mut checked = 0;
    for (name, expected) in rustred_core::home::pomiary::ENEMY_CRY_FRAMES {
        let species = data
            .intro
            .mon_pics
            .iter()
            .find(|p| p.name == *name)
            .map(|p| p.species);
        let Some(species) = species else { continue };
        let cry = get_cry_data(&mut gb, species);
        // Pomiar zaczynał się od zerowych części ułamkowych liczników nut.
        gb.fill_mem(
            rustred_core::ram::W_CHANNEL_NOTE_DELAY_COUNTERS_FRACTIONAL_PART,
            8,
            0,
        );
        let got = frames(&mut gb, cry);
        checked += 1;
        if got != u32::from(*expected) {
            bad.push(format!("{name}: {got} ≠ {expected}"));
        }
    }
    assert_eq!(checked, 151);
    assert!(bad.is_empty(), "{bad:?}");
}
