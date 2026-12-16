//! ETAP R34: lista LOKACJI (#21) na danych pokered porównana z `pyred/locations.py`. Bez pokered testy są pomijane.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]

use std::path::PathBuf;

use rustred_asm::fs::PokeredDir;
use rustred_asm::loader::load_game_data;
use rustred_core::data::GameData;
use rustred_core::tools::locations;

/// Dane gry z pokered albo `None`, gdy go nie ma.
fn game_data() -> Option<GameData> {
    let path = std::env::var_os("POKERED_DIR").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../pokered"),
        PathBuf::from,
    );
    match PokeredDir::open(&path).and_then(|dir| load_game_data(&dir)) {
        Ok(data) => Some(data),
        Err(error) if std::env::var_os("POKERED_DIR").is_some() => {
            panic!("POKERED_DIR: dane się nie wczytały: {error}")
        }
        Err(error) => {
            eprintln!("pomijam: brak pokered ({error})");
            None
        }
    }
}

/// 221 pozycji jak `pyred/locations.py` (porównanie całej listy z PyRed: ETAP R34, `docs/etapy/ETAP-R34.md`).
#[test]
fn lokacje_221_jak_pyred() {
    let Some(data) = game_data() else { return };
    let lista = locations(&data);
    assert_eq!(lista.len(), 221);
    // Każda mapa raz.
    let mut etykiety: Vec<&str> = lista.iter().map(|l| l.label.as_str()).collect();
    etykiety.sort_unstable();
    etykiety.dedup();
    assert_eq!(etykiety.len(), 221);
    let ostatnia = lista.last().unwrap();
    assert_eq!(
        (ostatnia.group.as_str(), ostatnia.label.as_str(), ostatnia.warp),
        ("", "UndergroundPathRoute7Copy", Some(0))
    );
    let pierwsza = lista.first().unwrap();
    assert_eq!((pierwsza.label.as_str(), pierwsza.warp), ("PalletTown", None));
}

/// Numery map są jednoznaczne; `UndergroundPathRoute7Copy` ma `$4E` z `MapHeaderPointers` (nagłówek podaje stałą
/// `UNDERGROUND_PATH_ROUTE_7` = `$4D`).
#[test]
fn numery_map_bez_powtorzen() {
    let Some(data) = game_data() else { return };
    let mut numery: Vec<u8> = data.maps.iter().map(|m| m.id).collect();
    numery.sort_unstable();
    let przed = numery.len();
    numery.dedup();
    assert_eq!(numery.len(), przed);
    assert_eq!(
        data.map(0x4E).map(|m| m.label.as_str()),
        Some("UndergroundPathRoute7Copy")
    );
    assert_eq!(
        data.map(0x4D).map(|m| m.label.as_str()),
        Some("UndergroundPathRoute7")
    );
}
