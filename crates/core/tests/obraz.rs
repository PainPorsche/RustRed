//! ETAP R34: nakładka debugowania F1 (#13) i paleta SGB (#25 BEST) na danych pokered — w działającej grze, bez
//! zmiany pamięci gry. Bez pokered testy są pomijane.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]

use std::path::PathBuf;
use std::rc::Rc;

use rustred_asm::fs::PokeredDir;
use rustred_asm::loader::load_game_data;
use rustred_core::data::GameData;
use rustred_core::exec::{Step, Task};
use rustred_core::home::overworld::run_overworld;
use rustred_core::home::overworld_maps::Next;
use rustred_core::hw::PAD_DOWN;
use rustred_core::mem::{DivModel, Gb};
use rustred_core::port::HostPort;
use rustred_core::tools::{DebugMark, init_new_game, passable, place_player};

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

/// Gra na mapie `label` w polu (`x`, `y`) z portem liczącym obraz.
fn gra(data: &Rc<GameData>, label: &str, x: u8, y: u8) -> (Rc<HostPort>, Gb) {
    let port = Rc::new(HostPort::new());
    port.set_lcd_enabled(true);
    let mut gb = Gb::after_init(Rc::clone(&port), Rc::clone(data), DivModel::default());
    init_new_game(&mut gb);
    place_player(&mut gb, label, x, y).unwrap();
    (port, gb)
}

/// `klatki` klatek z przyciskami `przyciski(klatka)`.
fn graj(port: &HostPort, zadanie: &mut Task<'_>, klatki: usize, przyciski: impl Fn(usize) -> u8) {
    for k in 0..klatki {
        port.set_exact(przyciski(k));
        if let Step::Finished(wynik) = zadanie.step() {
            panic!("gra się skończyła: {wynik:?}");
        }
    }
}

#[test]
fn nakladka_zgodna_z_mapa_i_bez_zmiany_pamieci() {
    let Some(data) = game_data() else { return };
    let (port, gb) = gra(&data, "PalletTown", 5, 6);
    let mapa = data.map_by_label("PalletTown").unwrap().clone();
    port.set_debug_enabled(true);
    let mut gb = gb;
    let mut zadanie = Task::new(run_overworld(&mut gb, Next::OverworldLoop));
    graj(&port, &mut zadanie, 30, |_| 0);
    let n = port.take_debug().expect("nakładka na mapie");
    assert_eq!(n.origin, (16, 32));
    assert_eq!((n.hud.map.as_str(), n.hud.x, n.hud.y), ("PalletTown", 5, 6));
    assert!(n.hud.outside);
    // Każde pole widoczne w granicach mapy: zablokowane ⇔ nieprzejezdne w danych mapy.
    let zablokowane: Vec<(i16, i16)> = n
        .marks
        .iter()
        .filter(|m| matches!(m.2, DebugMark::Blocked | DebugMark::CutTree))
        .map(|m| (m.0, m.1))
        .collect();
    for y in 2..=10_i16 {
        for x in 1..=10_i16 {
            let wolne = passable(&data, &mapa, u8::try_from(x).unwrap(), u8::try_from(y).unwrap());
            assert_eq!(zablokowane.contains(&(x, y)), !wolne, "pole ({x}, {y})");
        }
    }
    assert!(n.marks.iter().any(|m| m.2 == DebugMark::Warp));
    assert!(n.marks.iter().any(|m| m.2 == DebugMark::Sign));
    assert!(n.marks.iter().any(|m| m.2 == DebugMark::Object));
    drop(zadanie);
    // Krok w dół: w trakcie ekran przesuwa się o 2 piksele na klatkę.
    let mut zadanie = Task::new(run_overworld(&mut gb, Next::OverworldLoop));
    let mut przesuniecia = Vec::new();
    for _ in 0..12 {
        graj(&port, &mut zadanie, 1, |_| PAD_DOWN);
        if let Some(n) = port.take_debug() {
            przesuniecia.push(n.origin.1);
        }
    }
    assert!(
        przesuniecia.windows(2).any(|w| w[1] == w[0] + 2),
        "{przesuniecia:?}"
    );
}

#[test]
fn nakladka_wylaczona_nic_nie_liczy_i_nie_zmienia_gry() {
    let Some(data) = game_data() else { return };
    let (port_a, mut a) = gra(&data, "ViridianCity", 20, 20);
    let (port_b, mut b) = gra(&data, "ViridianCity", 20, 20);
    port_b.set_debug_enabled(true);
    {
        let mut za = Task::new(run_overworld(&mut a, Next::OverworldLoop));
        let mut zb = Task::new(run_overworld(&mut b, Next::OverworldLoop));
        graj(&port_a, &mut za, 120, |k| if k % 40 < 20 { PAD_DOWN } else { 0 });
        graj(&port_b, &mut zb, 120, |k| if k % 40 < 20 { PAD_DOWN } else { 0 });
    }
    assert!(port_a.take_debug().is_none());
    assert!(port_b.take_debug().is_some());
    // Ta sama pamięć gry z nakładką i bez.
    assert_eq!(a.wram.x_coord, b.wram.x_coord);
    assert_eq!(a.wram.y_coord, b.wram.y_coord);
    assert_eq!(a.wram.sprite_state_data1, b.wram.sprite_state_data1);
    assert_eq!(a.hram.scy, b.hram.scy);
}

#[test]
fn paleta_sgb_mapy() {
    let Some(data) = game_data() else { return };
    assert_eq!(data.sgb.palettes.len(), 37); // NUM_SGB_PALS
    // PAL_PALLET: RGB 31,29,31, 25,28,27, 20,26,31, 03,02,02.
    assert_eq!(data.sgb.palettes[1][1], [25, 28, 27]);
    for (mapa, x, y, paleta) in [
        ("PalletTown", 5, 6, 1),
        ("Route1", 5, 10, 0),
        ("ViridianCity", 20, 20, 2),
    ] {
        let (port, mut gb) = gra(&data, mapa, x, y);
        {
            let mut zadanie = Task::new(run_overworld(&mut gb, Next::OverworldLoop));
            graj(&port, &mut zadanie, 5, |_| 0);
        }
        assert_eq!(
            rustred_core::engine::gfx::palettes::set_pal_overworld(&gb),
            paleta,
            "{mapa}"
        );
        let kolory = port.map_status().sgb.unwrap();
        assert_eq!(kolory[0], [255, 239, 255], "{mapa}"); // 31,29,31: round(29 · 255 / 31) = 239
    }
}
