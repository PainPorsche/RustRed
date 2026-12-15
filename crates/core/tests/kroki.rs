//! ETAP R32: kolejka „Następne kroki gry” na danych pokered — teleport, „stan po” wcześniejszych krokach, kroki
//! w działającej grze i etapy intro. Bez pokered (np. w CI) testy są pomijane.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]

use std::path::PathBuf;
use std::rc::Rc;

use rustred_asm::fs::PokeredDir;
use rustred_asm::loader::load_game_data;
use rustred_core::data::GameData;
use rustred_core::exec::{Step, Task};
use rustred_core::home::overworld::run_overworld;
use rustred_core::home::overworld_maps::Next;
use rustred_core::hw::{self, PAD_A, PAD_DOWN, PAD_UP};
use rustred_core::mem::{DivModel, Gb};
use rustred_core::port::{HostPort, HostRequest};
use rustred_core::story::{IntroStage, StepTarget, start_at_intro_stage, story_step};
use rustred_core::tools::{init_new_game, passable, place_player};

/// Dane gry z pokered albo `None`, gdy go nie ma.
fn game_data() -> Option<Rc<GameData>> {
    let path = std::env::var_os("POKERED_DIR").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../pokered"),
        PathBuf::from,
    );
    match PokeredDir::open(&path).and_then(|dir| load_game_data(&dir)) {
        Ok(data) => Some(Rc::new(data)),
        Err(error) if std::env::var_os("POKERED_DIR").is_some() => {
            panic!("POKERED_DIR: dane się nie wczytały: {error}")
        }
        Err(error) => {
            eprintln!("pomijam: brak pokered ({error})");
            None
        }
    }
}

/// Nowa gra (bez intro) na danych `data`.
fn nowa_gra(data: &Rc<GameData>) -> (Rc<HostPort>, Gb) {
    let port = Rc::new(HostPort::new());
    port.set_lcd_enabled(true);
    let mut gb = Gb::after_init(Rc::clone(&port), Rc::clone(data), DivModel::default());
    init_new_game(&mut gb);
    (port, gb)
}

/// Numer kroku o kluczu `klucz`.
fn krok(data: &GameData, klucz: &str) -> usize {
    data.story.iter().position(|s| s.key == klucz).unwrap()
}

/// Etykieta bieżącej mapy.
fn mapa(gb: &Gb) -> String {
    gb.data.map(gb.wram.cur_map).unwrap().label.clone()
}

/// `klatki` klatek zadania z przyciskami `przyciski(klatka)`.
fn graj(port: &HostPort, zadanie: &mut Task<'_>, klatki: usize, przyciski: impl Fn(usize) -> u8) {
    for k in 0..klatki {
        port.set_exact(przyciski(k));
        if let Step::Finished(wynik) = zadanie.step() {
            panic!("gra się skończyła: {wynik:?}");
        }
    }
}

#[test]
fn kazdy_krok_fabuly_stawia_gracza_na_mapie() {
    let Some(data) = game_data() else { return };
    for (n, step) in data.story.iter().enumerate() {
        let (_, mut gb) = nowa_gra(&data);
        let postawiony = story_step(&mut gb, n);
        if matches!(step.target, StepTarget::Intro(_)) {
            assert!(!postawiony, "{}", step.key);
            continue;
        }
        assert!(postawiony, "{}", step.key);
        let m = gb.data.map(gb.wram.cur_map).unwrap();
        if let StepTarget::At(label, x, y, _) = step.target {
            assert_eq!(
                (m.label.as_str(), gb.wram.x_coord, gb.wram.y_coord),
                (label, x, y)
            );
            assert!(
                passable(&gb.data, m, x, y),
                "{}: pole ({x}, {y}) nieprzejezdne",
                step.key
            );
        }
    }
}

#[test]
fn stan_po_wczesniejszych_krokach() {
    let Some(data) = game_data() else { return };
    let (_, mut gb) = nowa_gra(&data);
    assert!(story_step(&mut gb, krok(&data, "starter")));
    assert!(gb.wram.event(hw::EVENT_FOLLOWED_OAK_INTO_LAB));
    assert!(!gb.wram.event(hw::EVENT_GOT_STARTER));
    assert_eq!(gb.read_symbol("wOaksLabCurScript"), Some(6));
    assert_eq!(gb.wram.party_count, 0);

    assert!(story_step(&mut gb, krok(&data, "rywal_w_laboratorium")));
    assert!(gb.wram.event(hw::EVENT_GOT_STARTER));
    assert_eq!(gb.wram.party_count, 1);
    assert_eq!(gb.wram.party_species[..2], [0xB0, 0xFF]); // CHARMANDER
    assert_eq!(gb.wram.party_mons[33], 5); // poziom
    assert_ne!(gb.wram.party_mons[8], 0); // pierwszy ruch
    assert_eq!((gb.wram.player_starter, gb.wram.rival_starter), (0xB0, 0xB1));
    assert_eq!(gb.read_symbol("wOaksLabCurScript"), Some(10));

    // Paczka w torbie po kroku „paczka”, zabrana po kroku „paczka dla Oaka”.
    assert!(story_step(&mut gb, krok(&data, "paczka_dla_oaka")));
    assert_eq!(gb.wram.bag_items[..3], [0x46, 1, 0xFF]);
    assert!(story_step(&mut gb, krok(&data, "las")));
    // Zostaje tylko mapa regionu z kroku „Mapa od Daisy” (TOWN_MAP = 5).
    assert_eq!(gb.wram.bag_items[..3], [5, 1, 0xFF]);
    assert!(gb.wram.event(hw::EVENT_GOT_POKEDEX));
    assert_eq!(
        gb.wram.party_count, 1,
        "drużyna nie rośnie przy kolejnych krokach"
    );

    assert!(story_step(&mut gb, krok(&data, "hall_of_fame")));
    assert_eq!(gb.wram.obtained_badges[0], 0xFF);
    assert_eq!(mapa(&gb), "HallOfFame");
}

/// Krok „Oak w trawie” w działającej grze: prośba hosta, teleport, potem krok w górę i Oak woła gracza.
#[test]
fn oak_w_trawie_w_dzialajacej_grze() {
    let Some(data) = game_data() else { return };
    let (port, mut gb) = nowa_gra(&data);
    place_player(&mut gb, "RedsHouse1F", 3, 3).unwrap();
    let n = u8::try_from(krok(&data, "oak_w_trawie")).unwrap();
    port.request(HostRequest::StoryStep(n));
    let mut zadanie = Task::new(run_overworld(&mut gb, Next::OverworldLoop));
    graj(&port, &mut zadanie, 30, |_| 0);
    graj(&port, &mut zadanie, 60, |k| if k < 20 { PAD_UP } else { 0 });
    drop(zadanie);
    assert_eq!(mapa(&gb), "PalletTown");
    assert!(gb.wram.event(hw::EVENT_OAK_APPEARED_IN_PALLET));
    assert_ne!(gb.read_symbol("wPalletTownCurScript"), Some(0));
}

/// Walkthrough (ETAP R33): teleport kroku walkthrough przez kolejkę w działającej grze; flagi z portu (VBlank)
/// zaliczają kroki przed nim i ten krok, mapa — krok „wyjdź z domu”.
#[test]
fn walkthrough_z_flag_dzialajacej_gry() {
    let Some(data) = game_data() else { return };
    let (port, mut gb) = nowa_gra(&data);
    place_player(&mut gb, "RedsHouse1F", 3, 3).unwrap();
    let pokedex = data.walkthrough.iter().find(|w| w.key == "pokedex").unwrap();
    port.request(HostRequest::StoryStep(u8::try_from(pokedex.story).unwrap()));
    let mut zadanie = Task::new(run_overworld(&mut gb, Next::OverworldLoop));
    graj(&port, &mut zadanie, 60, |_| 0);
    drop(zadanie);
    assert_eq!(mapa(&gb), "OaksLab");
    let postep = port.progress().expect("postęp z VBlank");
    let zaliczone: Vec<&str> = data
        .walkthrough
        .iter()
        .filter(|w| w.condition_met(Some(&postep), &|m| m == "PalletTown"))
        .map(|w| w.key)
        .collect();
    // Przed Pokédexem: Pallet Town (mapa i bit miasta), Oak, starter, rywal, Viridian City (bit miasta — nie: gracz
    // w nim nie był), paczka i paczka dla Oaka; sam krok Pokédexu zalicza dopiero skrypt laboratorium.
    assert_eq!(
        zaliczone,
        [
            "wyjdz_z_domu",
            "oak_w_trawie",
            "starter",
            "rywal_w_laboratorium",
            "paczka",
            "paczka_dla_oaka"
        ]
    );
}

/// Krok „Walka z rywalem” w działającej grze: krok w dół do wiersza 6 i rywal wyzywa gracza (skrypt 10 → 11).
#[test]
fn rywal_w_laboratorium_w_dzialajacej_grze() {
    let Some(data) = game_data() else { return };
    let (_, mut gb) = nowa_gra(&data);
    assert!(story_step(&mut gb, krok(&data, "rywal_w_laboratorium")));
    let port = Rc::clone(&gb.port);
    let mut zadanie = Task::new(run_overworld(&mut gb, Next::EnterMap));
    graj(&port, &mut zadanie, 30, |_| 0);
    graj(&port, &mut zadanie, 400, |k| match k {
        0..20 => PAD_DOWN,
        _ if k % 20 < 2 => PAD_A,
        _ => 0,
    });
    drop(zadanie);
    assert_eq!(mapa(&gb), "OaksLab");
    assert!(gb.read_symbol("wOaksLabCurScript").unwrap() > 10);
}

/// Etapy intro: gra startuje od wskazanego ekranu (napis na ekranie po kilkuset klatkach, bez przycisków).
#[test]
fn etapy_intro_startuja_od_wlasciwego_ekranu() {
    let Some(data) = game_data() else { return };
    for (etap, napis, klatki) in [
        (IntroStage::Title, None, 300),
        (IntroStage::Menu, Some("NEW GAME"), 200),
        (IntroStage::Oak, None, 200),
        (IntroStage::PlayerName, Some("your name?"), 400),
        (IntroStage::RivalName, Some("This is my"), 400),
    ] {
        let port = Rc::new(HostPort::new());
        port.set_lcd_enabled(true);
        let mut gb = Gb::after_init(Rc::clone(&port), Rc::clone(&data), DivModel::default());
        let mut zadanie = Task::new(start_at_intro_stage(&mut gb, etap));
        graj(&port, &mut zadanie, klatki, |_| 0);
        drop(zadanie);
        if let Some(napis) = napis {
            let szukane = gb.data.text.encode(napis).unwrap();
            let ekran = gb.wram.tile_map;
            assert!(
                ekran.windows(szukane.len()).any(|w| w == szukane.as_slice()),
                "{etap:?}: brak {napis} na ekranie"
            );
        }
        if etap == IntroStage::Title {
            assert_eq!(gb.wram.player_name[0], gb.data.text.encode("N").unwrap()[0]); // NINTEN
        }
    }
}
