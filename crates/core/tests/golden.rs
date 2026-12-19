//! Golden trace'y: silnik RustRed klatka po klatce wobec prawdziwego ROM-u w emulatorze (ETAP R3).
//!
//! Pliki `tests/golden/*.wej` (skrypt wejść) i `*.csv` (trace z `rustred-golden`) są w repozytorium; ROM nie.
//! Test buduje stan portu ze stanu w chwili `start` (linia `# stan:`), podaje te same przyciski i porównuje każdą
//! kolumnę w każdej klatce. Losowość (`hRandomAdd/Sub`) jest wstrzykiwana z trace'u (decyzja D11).
//!
//! Wymaga danych z lokalnej kopii pokered (mapy, tilesety): `POKERED_DIR` albo `pokered/` w katalogu repozytorium.
//! Gdy jej nie ma (np. w CI), test wypisuje powód i kończy się bez sprawdzania.

// Kod testowy: przerwanie testu przez unwrap/panic to oczekiwany sposób zgłoszenia błędu.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]

use std::fmt::Write as _;
use std::path::PathBuf;
use std::rc::Rc;

use rustred_asm::fs::PokeredDir;
use rustred_asm::loader::load_game_data;
use rustred_core::data::GameData;
use rustred_core::exec::{Step, Task};
use rustred_core::golden::{Script, TraceFile, fnv1a};
use rustred_core::home::overworld::{load_current_map_view, overworld_loop};
use rustred_core::home::overworld_maps::copy_tile_map_to_bg_map;
use rustred_core::hw::PAD_A;
use rustred_core::mem::{DivModel, Gb, RandomScript};
use rustred_core::porsche::Przyspieszacz;
use rustred_core::port::{HostPort, Odcinek, Porsche};
use rustred_core::tools::place_player;

/// Dane gry z pokered albo `None`, gdy go nie ma.
fn game_data() -> Option<GameData> {
    let path = std::env::var_os("POKERED_DIR").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../pokered"),
        PathBuf::from,
    );
    match PokeredDir::open(&path).and_then(|dir| load_game_data(&dir)) {
        Ok(data) => Some(data),
        // Jawnie wskazane dane muszą się wczytać — inaczej błąd parsera ukryłby się jako „pominięty test”.
        Err(error) if std::env::var_os("POKERED_DIR").is_some() => {
            panic!("POKERED_DIR: dane się nie wczytały: {error}")
        }
        Err(error) => {
            eprintln!("pomijam: brak pokered ({error})");
            None
        }
    }
}

/// Kolumny R5 bez wpływu na chodzenie, których wartość startowa pochodzi z intro (nieodtwarzanego w porcie).
const R5_FROM_FIRST_ROW: &[&str] = &[
    "wTextDest",
    "wTextDest+1",
    "wCurrentMenuItem",
    "wLastMenuItem",
    "wMaxMenuItem",
    "wTopMenuItemX",
    "wTopMenuItemY",
    "wMenuCursorLocation",
    "wMenuCursorLocation+1",
    "wTileBehindCursor",
    "wOptionsTextSpeedCursorX",
    "wOptionsBattleAnimCursorX",
    "wOptionsBattleStyleCursorX",
    "hAutoBGTransferPortion",
];

/// Wynik przebiegu: trace portu w kolumnach golden trace'u.
fn run_port(data: GameData, script: &Script, golden: &TraceFile) -> Vec<Vec<Option<u32>>> {
    run_port_with(data, script, golden, None).0
}

/// Pomiar przebiegu z przyspieszaczami PORSCHE (ETAP R18).
#[derive(Debug, Default)]
struct PomiarPorsche {
    /// Czas rzeczywisty w 1/64 klatki GB (klatka z mnożnikiem `m` trwa `64 / m`).
    czas: u64,
    /// Klatki w odcinku animacji ataku.
    animacja: u64,
    /// Klatki w odcinku paska HP.
    pasek: u64,
    /// Klatki w odcinku pauzy po chybionym ruchu.
    pauza: u64,
    /// Klatki liczone z mnożnikiem pomijania (#29).
    pominiete: u64,
}

impl PomiarPorsche {
    /// Dolicza klatkę liczoną w odcinku `odcinek` z mnożnikiem `mnoznik`.
    fn dolicz(&mut self, odcinek: Odcinek, mnoznik: u8) {
        self.czas += u64::from(64 / mnoznik.max(1));
        match odcinek {
            Odcinek::AnimacjaAtaku => self.animacja += 1,
            Odcinek::PasekHp => self.pasek += 1,
            Odcinek::PauzaPoRuchu => self.pauza += 1,
            _ => {}
        }
        if mnoznik == rustred_core::porsche::POMIJANIE {
            self.pominiete += 1;
        }
    }
}

/// Jak [`run_port`], a z `porsche = Some((ustawienia, a))` przyciski skryptu idą przez [`Przyspieszacz`]
/// (z `a` = gracz trzyma A w każdej animacji i przy pasku HP) i powstaje pomiar czasu rzeczywistego.
fn run_port_with(
    data: GameData,
    script: &Script,
    golden: &TraceFile,
    porsche: Option<(Porsche, bool)>,
) -> (Vec<Vec<Option<u32>>>, PomiarPorsche) {
    let port = Rc::new(HostPort::new());
    let data = Rc::new(data);
    let mut gb = Gb::after_init(port.clone(), data.clone(), DivModel::default());
    let map_id = golden.state("wCurMap").unwrap();
    let label = data.map(map_id).unwrap().label.clone();
    place_player(
        &mut gb,
        &label,
        golden.state("wXCoord").unwrap(),
        golden.state("wYCoord").unwrap(),
    )
    .unwrap();
    for (name, value) in &golden.start_state {
        assert!(
            gb.write_symbol(name, *value),
            "stan startowy: {name} nie ma w modelu"
        );
    }
    // Zmienne menu i tekstu zostawione przez intro (ETAP R5): stan z pierwszego wiersza trace'u.
    for name in R5_FROM_FIRST_ROW {
        if let (Some(i), Some(row)) = (golden.columns.iter().position(|c| c == name), golden.rows.first()) {
            assert!(gb.write_symbol(name, u8::try_from(row[i]).unwrap()), "{name}");
        }
    }
    // Widok i BG map z przywróconych wskaźników (w emulatorze widoczne okno = wTileMap od wMapViewVRAMPointer).
    load_current_map_view(&mut gb);
    copy_tile_map_to_bg_map(&mut gb);
    // `start walka` (ETAP R9a): bloki pamięci z emulatora — drużyna, Pokédex, cała VRAM i OAM.
    apply_start_memory(&mut gb, golden);

    // Wynik każdego `Random` z emulatora (ETAP R6: VBlank i NPC), w kolejności wywołań.
    let values = golden.randoms.iter().map(|&(_, add, sub)| (add, sub)).collect();
    let frames = golden.randoms.iter().map(|&(frame, _, _)| frame).collect();
    let interrupted = golden.random_interrupts.clone();
    gb.random_script = Some(RandomScript {
        values,
        next: 0,
        frames,
        interrupted,
    });
    gb.sprite_interrupts = Some(golden.sprite_interrupts.clone());
    gb.view_interrupts = Some(golden.view_interrupts.clone());
    gb.stat_interrupts = Some(golden.stat_interrupts.clone());
    gb.joypad_interrupts = Some(golden.joypad_interrupts.clone());
    // ETAP R24: `poke` po `start walka` (np. walka z trenerem z `wCurOpponent`).
    gb.trace_pokes = Some(
        script
            .recorded_pokes()
            .into_iter()
            .map(|(frame, target, value)| (frame, Gb::address_of(&target).unwrap(), value))
            .collect(),
    );
    gb.vblank_regs = Some(
        golden
            .vblank_regs
            .iter()
            .map(|&(k, bc, de, offset)| (k, (bc, de, offset)))
            .collect(),
    );
    gb.vblank_labels = Some(
        golden
            .vblank_labels
            .iter()
            .map(|(k, l, hl)| (*k, (l.clone(), *hl)))
            .collect(),
    );
    gb.vblank_expected = Some((golden.columns.clone(), golden.rows.clone()));
    // Kolumny golden trace'u + cały wTileMap (tylko port: do sprawdzenia przerwanej kopii w klatkach lag).
    let tile_map: Vec<String> = (0..360).map(|i| format!("wTileMap+{i}")).collect();
    let mut columns: Vec<&str> = golden.columns.iter().map(String::as_str).collect();
    columns.extend(tile_map.iter().map(String::as_str));
    // Diagnostyka (ETAP R24): `RUSTRED_PORT_KOLUMNY=etykieta+n,…` — dodatkowe bajty portu (po `wTileMap`).
    let extra: Vec<String> = std::env::var("RUSTRED_PORT_KOLUMNY")
        .map_or_else(|_| Vec::new(), |v| v.split(',').map(str::to_owned).collect());
    columns.extend(extra.iter().map(String::as_str));
    gb.start_trace(&columns);

    let inputs = script.recorded_inputs();
    let mut pomiar = PomiarPorsche::default();
    {
        let mut przyspieszacz = Przyspieszacz::new();
        // ETAP R29: soft reset (CONTINUE po zapisie) na tej samej pamięci — SRAM i WRAM1 zostają.
        let mut task = Task::new(async {
            let wynik = overworld_loop(&mut gb).await;
            rustred_core::home::init::soft_reset_loop(&mut gb, wynik).await
        });
        assert_eq!(task.step(), Step::Running); // kod do pierwszego DelayFrame
        for buttons in &inputs {
            let mut wejscie = *buttons;
            if let Some((ustawienia, a)) = porsche {
                port.set_porsche(ustawienia);
                let odcinek = port.odcinek().0;
                if a && matches!(
                    odcinek,
                    Odcinek::AnimacjaAtaku | Odcinek::PasekHp | Odcinek::PauzaPoRuchu
                ) {
                    wejscie |= PAD_A;
                }
                wejscie = przyspieszacz.przyciski(&port, ustawienia, wejscie);
                pomiar.dolicz(odcinek, przyspieszacz.mnoznik(&port, ustawienia));
            }
            port.set_exact(wejscie);
            assert_eq!(task.step(), Step::Running);
        }
    }
    (gb.trace.unwrap().rows, pomiar)
}

/// Zapisuje bloki pamięci stanu startowego (`# pamiec`): kafelki VRAM jako 2bpp, OAM bezpośrednio, resztę po adresie.
fn apply_start_memory(gb: &mut Gb, golden: &TraceFile) {
    for (address, bytes) in &golden.start_memory {
        for (byte, address) in bytes.iter().zip(*address..) {
            match address {
                0x8000..=0x97FF => gb.vram.set_byte_2bpp(usize::from(address - 0x8000), *byte),
                0xFE00..=0xFE9F => {
                    if let Some(slot) = gb.vram.oam.get_mut(usize::from(address - 0xFE00)) {
                        *slot = *byte;
                    }
                }
                _ => assert!(
                    gb.write_address(address, *byte),
                    "pamięć startowa: ${address:04X} poza modelem"
                ),
            }
        }
    }
}

/// Przebieg od włączenia konsoli (`start wlaczenie`, ETAP R7a): port startuje od `Init` na wyzerowanej pamięci.
///
/// Od ETAPU R7b procedura nie kończy się (nowa gra przechodzi w `OverworldLoop`); gdyby skończyła się wcześniej niż
/// skrypt, dalsze klatki nie mają wiersza.
fn run_port_power_on(data: GameData, script: &Script, golden: &TraceFile) -> Vec<Vec<Option<u32>>> {
    let port = Rc::new(HostPort::new());
    let mut gb = Gb::after_init(port.clone(), Rc::new(data), DivModel::default());
    let values = golden.randoms.iter().map(|&(_, add, sub)| (add, sub)).collect();
    let frames = golden.randoms.iter().map(|&(frame, _, _)| frame).collect();
    let interrupted = golden.random_interrupts.clone();
    gb.random_script = Some(RandomScript {
        values,
        next: 0,
        frames,
        interrupted,
    });
    gb.sprite_interrupts = Some(golden.sprite_interrupts.clone());
    gb.view_interrupts = Some(golden.view_interrupts.clone());
    gb.stat_interrupts = Some(golden.stat_interrupts.clone());
    gb.joypad_interrupts = Some(golden.joypad_interrupts.clone());
    gb.vblank_labels = Some(
        golden
            .vblank_labels
            .iter()
            .map(|(k, l, hl)| (*k, (l.clone(), *hl)))
            .collect(),
    );
    // Jak w `run_port`: dodatkowo cały wTileMap (przerwana kopia widoku w klatkach lag — od ETAPU R8a na mapie).
    let tile_map: Vec<String> = (0..360).map(|i| format!("wTileMap+{i}")).collect();
    let mut columns: Vec<&str> = golden.columns.iter().map(String::as_str).collect();
    columns.extend(tile_map.iter().map(String::as_str));
    gb.start_trace(&columns);
    let inputs = script.recorded_inputs();
    {
        let mut task = Task::new(rustred_core::home::init::init(&mut gb));
        if task.step() == Step::Running {
            for buttons in &inputs {
                port.set_exact(*buttons);
                if task.step() != Step::Running {
                    break;
                }
            }
        }
    }
    gb.trace.unwrap().rows
}

/// Bajty `wTileMap` portu w klatce `frame` (dodatkowe kolumny za kolumnami golden trace'u).
fn port_tile_map(port: &[Vec<Option<u32>>], columns: usize, frame: usize) -> Option<Vec<u8>> {
    port.get(frame)?
        .get(columns..)?
        .iter()
        .map(|v| v.and_then(|v| u8::try_from(v).ok()))
        .collect()
}

/// Czy skrót emulatora to kopia przerwana przez VBlank: pierwsze `k` bajtów nowego widoku i reszta starego.
///
/// Port przerywa `LoadCurrentMapView` po całej kopii (stan „nowy” w klatce lag); emulator — w bajcie zależnym od
/// cykli procesora. Stary widok to stan portu klatkę wcześniej.
fn interrupted_copy(port: &[Vec<Option<u32>>], columns: usize, frame: usize, want: u32) -> bool {
    let Some(new) = port_tile_map(port, columns, frame) else {
        return false;
    };
    // Stary widok: klatkę albo — gdy kopię przerwały dwa VBlanki (laboratorium, D57) — dwie klatki wcześniej.
    (1..=2).any(|back| {
        frame
            .checked_sub(back)
            .and_then(|f| port_tile_map(port, columns, f))
            .is_some_and(|old| {
                (0..=new.len()).any(|k| fnv1a(new[..k].iter().chain(&old[k..]).copied()) == want)
            })
    })
}

/// Kolumny tylko dla wyroczni portu (ETAP R23): liczniki migania ▼ w `$FF8B`/`$FF8C` — bajtach w unii z innymi
/// zmiennymi HRAM (D37), których port poza pętlami oczekiwania nie odtwarza; nie są porównywane.
const ORACLE_COLUMNS: [&str; 2] = ["hDownArrowBlinkCount1", "hDownArrowBlinkCount2"];

/// Porównuje trace'y; zwraca opis pierwszych rozbieżności i liczbę klatek z przerwaną kopią widoku.
fn compare(golden: &TraceFile, port: &[Vec<Option<u32>>], power_on: bool) -> (Option<String>, usize) {
    let columns = golden.columns.len();
    let mut interrupted = 0;
    // Mapa okna (`vBGMap1`) zawiera w emulatorze ekran z intro; porównujemy ją od pierwszego pokazania okna
    // (`DisplayTextIDInit` kopiuje wtedy cały widoczny obszar).
    let wy = golden.columns.iter().position(|c| c == "hWY");
    let mut window_shown = power_on;
    for (frame, (expected, actual)) in golden.rows.iter().zip(port).enumerate() {
        let mut diff = String::new();
        window_shown |= wy.and_then(|i| expected.get(i)) == Some(&0);
        for ((name, want), got) in golden.columns.iter().zip(expected).zip(actual) {
            match got {
                Some(got) if got == want => {}
                Some(_) if ORACLE_COLUMNS.contains(&name.as_str()) => {}
                Some(_) if name == "#okno" && !window_shown => {}
                Some(_) if name == "#wTileMap" && interrupted_copy(port, columns, frame, *want) => {
                    interrupted += 1;
                }
                Some(got) => {
                    let _ = write!(diff, "\n  {name}: emulator {want}, port {got}");
                }
                None => {
                    let _ = write!(diff, "\n  {name}: brak w modelu portu");
                }
            }
        }
        if !diff.is_empty() {
            // Kontekst: te same kolumny w kilku poprzednich klatkach.
            let mut context = String::new();
            for (name, column) in golden.columns.iter().zip(0..) {
                let differs = expected.get(column) != actual.get(column).and_then(|v| v.as_ref())
                    && !ORACLE_COLUMNS.contains(&name.as_str());
                if !differs {
                    continue;
                }
                let history: Vec<String> = (frame.saturating_sub(6)..=frame)
                    .map(|f| {
                        let e = golden
                            .rows
                            .get(f)
                            .and_then(|r| r.get(column))
                            .copied()
                            .unwrap_or(0);
                        let p = port
                            .get(f)
                            .and_then(|r| r.get(column))
                            .copied()
                            .flatten()
                            .unwrap_or(0);
                        format!("{f}:{e}/{p}")
                    })
                    .collect();
                let _ = write!(context, "\n  {name} (emulator/port): {}", history.join(" "));
            }
            let at = |name: &str| golden.columns.iter().position(|c| c == name);
            let _ = write!(context, "\n  wejścia od klatki {}:", frame.saturating_sub(6));
            if let Some(joy) = at("hJoyHeld") {
                for f in frame.saturating_sub(6)..=frame {
                    let _ = write!(
                        context,
                        " {}",
                        golden.rows.get(f).and_then(|r| r.get(joy)).copied().unwrap_or(0)
                    );
                }
            }
            return (Some(format!("klatka {frame}:{diff}{context}")), interrupted);
        }
    }
    (None, interrupted)
}

/// Uruchamia jeden golden trace.
fn check(script_text: &str, csv_text: &str) {
    let Some(data) = game_data() else { return };
    let script = Script::parse(script_text).unwrap();
    let golden = TraceFile::parse(csv_text).unwrap();
    assert_eq!(
        script.recorded_inputs().len(),
        golden.rows.len(),
        "skrypt i trace z innego nagrania"
    );
    let power_on = script.power_on();
    let port = if power_on {
        run_port_power_on(data, &script, &golden)
    } else {
        run_port(data, &script, &golden)
    };
    // Diagnostyka: `RUSTRED_KLATKA=N` wypisuje `wTileMap` portu w klatce N (20 × 18, hex).
    if let Some(frame) = std::env::var("RUSTRED_KLATKA")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        && let Some(map) = port_tile_map(&port, golden.columns.len(), frame)
    {
        for row in map.chunks(20) {
            let line: Vec<String> = row.iter().map(|b| format!("{b:02X}")).collect();
            eprintln!("{}", line.join(" "));
        }
    }
    // Diagnostyka: `RUSTRED_KOLUMNY=a,b RUSTRED_OD=n RUSTRED_DO=m` — wartości emulator/port w klatkach n–m.
    if let Ok(names) = std::env::var("RUSTRED_KOLUMNY") {
        let get = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let (from, to) = (get("RUSTRED_OD", 0), get("RUSTRED_DO", golden.rows.len()));
        for name in names.split(',') {
            let Some(i) = golden.columns.iter().position(|c| c == name) else {
                continue;
            };
            let values: Vec<String> = (from..=to.min(golden.rows.len().saturating_sub(1)))
                .map(|f| {
                    let e = golden.rows.get(f).and_then(|r| r.get(i)).copied().unwrap_or(0);
                    let p = port.get(f).and_then(|r| r.get(i)).copied().flatten().unwrap_or(0);
                    if e == p {
                        format!("{f}:{e}")
                    } else {
                        format!("{f}:{e}/{p}!")
                    }
                })
                .collect();
            eprintln!("{name}: {}", values.join(" "));
        }
    }
    if let Ok(names) = std::env::var("RUSTRED_PORT_KOLUMNY") {
        let get = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let (from, to) = (get("RUSTRED_OD", 0), get("RUSTRED_DO", golden.rows.len()));
        for (j, name) in names.split(',').enumerate() {
            let i = golden.columns.len() + 360 + j;
            let values: Vec<String> = (from..=to.min(port.len().saturating_sub(1)))
                .map(|f| format!("{f}:{:?}", port.get(f).and_then(|r| r.get(i)).copied().flatten()))
                .collect();
            eprintln!("port {name}: {}", values.join(" "));
        }
    }
    let (report, interrupted) = compare(&golden, &port, power_on || script.battle());
    if let Some(report) = report {
        panic!("port różni się od emulatora ({}):\n{report}", golden.origin);
    }
    assert_eq!(port.len(), golden.rows.len(), "liczba klatek");
    eprintln!(
        "{} klatek zgodnych, w tym {interrupted} z kopią widoku przerwaną przez VBlank",
        golden.rows.len()
    );
}

#[test]
fn pallet_town_klatka_w_klatke() {
    check(
        include_str!("golden/pallet_town.wej"),
        include_str!("golden/pallet_town.csv"),
    );
}

#[test]
fn route1_trawa_i_polka_klatka_w_klatke() {
    check(
        include_str!("golden/route1.wej"),
        include_str!("golden/route1.csv"),
    );
}

#[test]
fn dom_reda_schody_i_drzwi_klatka_w_klatke() {
    check(
        include_str!("golden/dom_reda.wej"),
        include_str!("golden/dom_reda.csv"),
    );
}

#[test]
fn polaczenia_pallet_route1_klatka_w_klatke() {
    check(
        include_str!("golden/polaczenia.wej"),
        include_str!("golden/polaczenia.csv"),
    );
}

#[test]
fn menu_start_i_option_klatka_w_klatke() {
    check(
        include_str!("golden/menu_start.wej"),
        include_str!("golden/menu_start.csv"),
    );
}

#[test]
fn tekst_snes_klatka_w_klatke() {
    check(
        include_str!("golden/tekst_snes.wej"),
        include_str!("golden/tekst_snes.csv"),
    );
}

#[test]
fn tabliczka_pallet_klatka_w_klatke() {
    check(
        include_str!("golden/tabliczka_pallet.wej"),
        include_str!("golden/tabliczka_pallet.csv"),
    );
}

#[test]
fn rozmowa_z_mama_i_npc_klatka_w_klatke() {
    check(
        include_str!("golden/rozmowa_mama.wej"),
        include_str!("golden/rozmowa_mama.csv"),
    );
}

#[test]
fn wlaczenie_intro_i_tytul_klatka_w_klatke() {
    check(
        include_str!("golden/wlaczenie.wej"),
        include_str!("golden/wlaczenie.csv"),
    );
}

#[test]
fn menu_glowne_i_option_od_wlaczenia_klatka_w_klatke() {
    check(
        include_str!("golden/menu_glowne.wej"),
        include_str!("golden/menu_glowne.csv"),
    );
}

#[test]
fn przemowa_oaka_imiona_z_listy_klatka_w_klatke() {
    check(
        include_str!("golden/przemowa.wej"),
        include_str!("golden/przemowa.csv"),
    );
}

#[test]
fn ekran_wpisywania_imion_klatka_w_klatke() {
    check(
        include_str!("golden/imiona.wej"),
        include_str!("golden/imiona.csv"),
    );
}

#[test]
fn oak_prowadzi_do_laboratorium_klatka_w_klatke() {
    check(
        include_str!("golden/pallet_oak.wej"),
        include_str!("golden/pallet_oak.csv"),
    );
}

#[test]
fn wybor_startera_i_wyzwanie_rywala_klatka_w_klatke() {
    check(
        include_str!("golden/starter.wej"),
        include_str!("golden/starter.csv"),
    );
}

#[test]
fn dzika_walka_i_ucieczka_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_ucieczka.wej"),
        include_str!("golden/dziki_ucieczka.csv"),
    );
}

/// Dzika walka do zwycięstwa (ETAP R9b1): animacje wyłączone, SCRATCH do omdlenia RATTATY, TACKLE i TAIL WHIP
/// przeciwnika, doświadczenie, powrót na Route 1.
#[test]
fn dzika_walka_wygrana_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_wygrana.wej"),
        include_str!("golden/dziki_wygrana.csv"),
    );
}

/// Przegrana dzika walka (ETAP R10): starter z 1 HP, SCRATCH, TACKLE RATTATY, omdlenie startera, „blacked out”,
/// ściemnienie, wyciszenie muzyki, połowa pieniędzy, leczenie i warp do Pallet Town.
#[test]
fn dzika_walka_przegrana_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_porazka.wej"),
        include_str!("golden/dziki_porazka.csv"),
    );
}

/// Menu drużyny w walce (ETAP R19): drugi Pokémon (PIDGEY) z `poke`, `PkMn` → B, „is already out!”, B w podmenu,
/// CANCEL, zmiana na PIDGEYA („enough! Come back!”), tura przeciwnika i walka do końca.
#[test]
fn dzika_walka_druzyna_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_druzyna.wej"),
        include_str!("golden/dziki_druzyna.csv"),
    );
}

/// Wybór następnego Pokémona po omdleniu (ETAP R19): „Use next #MON?” → YES, menu „Bring out which #MON?”, omdlały
/// starter („There's no will to fight!”), PIDGEY, walka do zwycięstwa.
#[test]
fn dzika_walka_nastepny_pokemon_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_nastepny.wej"),
        include_str!("golden/dziki_nastepny.csv"),
    );
}

/// Ucieczka po omdleniu (ETAP R19): „Use next #MON?” → NO, próba ucieczki z szybkością `wPartyMon1Speed`, „Got away
/// safely!”, powrót na Route 1.
#[test]
fn dzika_walka_ucieczka_po_omdleniu_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_nastepny_ucieczka.wej"),
        include_str!("golden/dziki_nastepny_ucieczka.csv"),
    );
}

/// Torba w walce (ETAP R20): ITEM → B, przewijanie listy do CANCEL, B w menu drużyny, mikstura bez efektu
/// („It won't have any effect.”), mikstura na Pokémona w walce (pasek HP w menu drużyny), tura przeciwnika.
#[test]
fn dzika_walka_torba_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_torba.wej"),
        include_str!("golden/dziki_torba.csv"),
    );
}

/// Leki w walce (ETAP R20): zamiana pozycji torby (SELECT) i połączenie dwóch ANTIDOTE, REVIVE bez efektu, REVIVE na
/// omdłego PIDGEYA (pasek od 0), ANTIDOTE na zatrutego Pokémona w walce, trucizna i tura przeciwnika.
#[test]
fn dzika_walka_torba_leki_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_torba_leki.wej"),
        include_str!("golden/dziki_torba_leki.csv"),
    );
}

/// Ekran statusu w walce (ETAP R22): `PkMn`, PIDGEY, STATS (dwie strony, obrazek przeciwnika od nowa), powrót do menu
/// drużyny, B, ucieczka.
#[test]
fn dzika_walka_statystyki_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_statystyki.wej"),
        include_str!("golden/dziki_statystyki.csv"),
    );
}

/// Menu drużyny z menu START (ETAP R22): STATS startera, ruchy pola FLY i STRENGTH bez odznak („No! A new BADGE is
/// required.”), SWITCH (zamiana kolejności, anulowanie B), B w podmenu, CANCEL.
#[test]
fn druzyna_z_menu_start_klatka_w_klatke() {
    check(
        include_str!("golden/druzyna_start.wej"),
        include_str!("golden/druzyna_start.csv"),
    );
}

/// Torba z menu START (ETAP R23): przewijanie listy, USE POTION poza walką (pasek HP w menu drużyny,
/// `ReloadMapData`), TOSS z wyborem ilości (NO i YES), „too important to toss”, Poké Ball poza walką, B w USE / TOSS.
#[test]
fn torba_z_menu_start_klatka_w_klatke() {
    check(
        include_str!("golden/torba_start.wej"),
        include_str!("golden/torba_start.csv"),
    );
}

/// Witaminy, Rare Candy i Softboiled z menu START (ETAP R23): HP UP, Rare Candy z awansem PIDGEYA (ramka
/// statystyk), SOFTBOILED z podmenu Pokémona (pasek użytkownika maleje, celu rośnie).
#[test]
fn torba_witaminy_klatka_w_klatke() {
    check(
        include_str!("golden/torba_witaminy.wej"),
        include_str!("golden/torba_witaminy.csv"),
    );
}

/// Rare Candy z nauką ruchu i ewolucją poza walką (ETAP R23): poziom 15 i LEER, poziom 16 i ewolucja CHARMANDERA
/// (`TryEvolvingMon`).
#[test]
fn torba_ewolucja_klatka_w_klatke() {
    check(
        include_str!("golden/torba_ewolucja.wej"),
        include_str!("golden/torba_ewolucja.csv"),
    );
}

/// TM z torby (ETAP R36): NO w „Teach…?”, PIDGEY „is not compatible” (NOT ABLE), B; CHARMANDER uczy się MEGA PUNCH
/// w wolnym miejscu i TM01 znika.
#[test]
fn tm_nauka_klatka_w_klatke() {
    check(
        include_str!("golden/tm_nauka.wej"),
        include_str!("golden/tm_nauka.csv"),
    );
}

/// HM przy czterech ruchach (ETAP R36): lista ruchów, ruch HM nie do zapomnienia, CUT zamiast SCRATCH, HM01 zostaje,
/// „knows CUT!”, TOSS — „too important”.
#[test]
fn hm_lista_klatka_w_klatke() {
    check(
        include_str!("golden/hm_lista.wej"),
        include_str!("golden/hm_lista.csv"),
    );
}

/// Kamień ewolucyjny (ETAP R36): B, CHARMANDER bez efektu, PIKACHU ewoluuje w RAICHU (B nie przerywa), jeden kamień
/// mniej.
#[test]
fn kamien_klatka_w_klatke() {
    check(
        include_str!("golden/kamien.wej"),
        include_str!("golden/kamien.csv"),
    );
}

/// Sklep z TM w Celadon (ETAP R36): nazwy i ceny TM, kupno, za mało pieniędzy, sprzedaż TM za pół ceny, HM nie do
/// sprzedania.
#[test]
fn sklep_tm_klatka_w_klatke() {
    check(
        include_str!("golden/sklep_tm.wej"),
        include_str!("golden/sklep_tm.csv"),
    );
}

/// Centrum Pokémon (ETAP R37): siostra leczy drużynę (maszyna z dwiema kulami), druga rozmowa — CANCEL; recepcja klubu
/// kablowego bez Pokédexu.
#[test]
fn centrum_pokemon_klatka_w_klatke() {
    check(
        include_str!("golden/centrum.wej"),
        include_str!("golden/centrum.csv"),
    );
}

/// PC w pokoju Reda (ETAP R38): TOSS, WITHDRAW i DEPOSIT przedmiotów, LOG OFF.
#[test]
fn pc_gracza_klatka_w_klatke() {
    check(
        include_str!("golden/pc_gracz.wej"),
        include_str!("golden/pc_gracz.csv"),
    );
}

/// Komputer w Centrum (ETAP R38): DEPOSIT, STATS i WITHDRAW, RELEASE w PC Billa, ocena w PC Oaka, LOG OFF.
#[test]
fn pc_billa_i_oaka_klatka_w_klatke() {
    check(
        include_str!("golden/pc_bill.wej"),
        include_str!("golden/pc_bill.csv"),
    );
}

/// CHANGE BOX (ETAP R38): pierwsza zmiana zeruje 12 pudełek, druga przenosi; SRAM banków 1–3 w każdej klatce.
#[test]
fn zmiana_pudelka_klatka_w_klatke() {
    check(
        include_str!("golden/pc_pudelko.wej"),
        include_str!("golden/pc_pudelko.csv"),
    );
}

/// UP+SELECT+B na ekranie tytułowym (ETAP R38): „Clear all saved data?”, YES i `Init` od nowa.
#[test]
fn kasowanie_zapisu_klatka_w_klatke() {
    check(
        include_str!("golden/kasowanie_zapisu.wej"),
        include_str!("golden/kasowanie_zapisu.csv"),
    );
}

/// REPEL z menu START (ETAP R39): „RED used REPEL!”, kroki w trawie bez walk i „REPEL's effect wore off.”.
#[test]
fn repel_i_wygasniecie_klatka_w_klatke() {
    check(include_str!("golden/repel.wej"), include_str!("golden/repel.csv"));
}

/// PP UP, ETHER, MAX ETHER i ELIXER z menu START (ETAP R39): „maxed out”, menu ruchów, PP z bonusem PP Up.
#[test]
fn pp_up_i_ether_klatka_w_klatke() {
    check(
        include_str!("golden/pp_przedmioty.wej"),
        include_str!("golden/pp_przedmioty.csv"),
    );
}

/// Przedmioty w walce (ETAP R39): `POKé FLUTE` budzi CHARMANDERA (melodia), X ATTACK, X ACCURACY, `POKé DOLL` kończy walkę.
#[test]
fn przedmioty_w_walce_klatka_w_klatke() {
    check(
        include_str!("golden/przedmioty_walka.wej"),
        include_str!("golden/przedmioty_walka.csv"),
    );
}

/// ESCAPE ROPE w Viridian Forest (ETAP R39): menu START się zamyka, obrót i odlot gracza, warp do ostatniego Centrum.
#[test]
fn escape_rope_klatka_w_klatke() {
    check(include_str!("golden/lina.wej"), include_str!("golden/lina.csv"));
}

/// EXP. ALL w torbie (ETAP R39): połowa EXP dla walczącego, potem „with EXP.ALL” dla całej drużyny.
#[test]
fn exp_all_klatka_w_klatke() {
    check(
        include_str!("golden/exp_all.wej"),
        include_str!("golden/exp_all.csv"),
    );
}

/// Karta trenera z menu START (ETAP R40): zdjęcie, imię, pieniądze, czas, twarze liderów; po `poke wObtainedBadges`
/// cztery odznaki zamiast twarzy.
#[test]
fn karta_trenera_klatka_w_klatke() {
    check(
        include_str!("golden/karta_trenera.wej"),
        include_str!("golden/karta_trenera.csv"),
    );
}

/// TOWN MAP z torby (ETAP R40): gracz i migający kursor, przewijanie `TownMapOrder` w obie strony z zawinięciem,
/// powtarzanie przytrzymanej góry, wyjście B do torby.
#[test]
fn town_map_klatka_w_klatke() {
    check(
        include_str!("golden/town_map.wej"),
        include_str!("golden/town_map.csv"),
    );
}

/// CUT z menu drużyny na Route 2 (ETAP R41): bez odznaki „No! A new BADGE is required.”, potem drzewo i trawa —
/// tekst, liście w OAM, podmiana bloku mapy i przerysowanie widoku.
#[test]
fn ciecie_klatka_w_klatke() {
    check(
        include_str!("golden/ciecie.wej"),
        include_str!("golden/ciecie.csv"),
    );
}

/// TELEPORT (ETAP R41): w bramie lasu „can't use TELEPORT now.”, na Route 2 teleport do ostatniego Centrum.
#[test]
fn teleport_klatka_w_klatke() {
    check(
        include_str!("golden/teleport.wej"),
        include_str!("golden/teleport.csv"),
    );
}

/// FLASH i DIG w ciemnym Rock Tunnel 1F (ETAP R41): `wMapPalOffset` = 0, potem ucieczka jak Escape Rope.
#[test]
fn flash_i_dig_klatka_w_klatke() {
    check(
        include_str!("golden/flash_dig.wej"),
        include_str!("golden/flash_dig.csv"),
    );
}

/// STRENGTH i dziura w Seafoam Islands 1F (ETAP R41): tekst z krzykiem, `BoulderText`, pchanie głazu z kurzem,
/// głaz w dziurze spada na B1F (`HideObject`/`ShowObject`), gracz spada przez warp lochu (`LeaveMapThroughHoleAnim`).
#[test]
fn sila_i_dziura_klatka_w_klatke() {
    check(
        include_str!("golden/sila_dziura.wej"),
        include_str!("golden/sila_dziura.csv"),
    );
}

/// Rower (ETAP R42): w domu Reda „No cycling allowed here.”, na Pallet Town wsiadanie, jazda dwa razy szybciej
/// (drugi krok `AdvancePlayerSprite` w `DoBikeSpeedup`) i zsiadanie.
#[test]
fn rower_klatka_w_klatke() {
    check(include_str!("golden/rower.wej"), include_str!("golden/rower.csv"));
}

/// SURF (ETAP R42): twarzą do lądu „No `SURFing` on PIDGEY here!”, potem wejście na wodę (krok symulowanym
/// przyciskiem), pływanie (`CollisionCheckOnWater`) i zejście na ląd krokiem na brzeg.
#[test]
fn surf_klatka_w_klatke() {
    check(include_str!("golden/surf.wej"), include_str!("golden/surf.csv"));
}

/// FLY (ETAP R42): w domu „can't FLY here.”, mapa lotu (góra, góra, dół, B — powrót do drużyny), znowu FLY, wybór
/// Viridian City, odlot ptaka (`_LeaveMapAnim`) i lądowanie (`EnterMapAnim`).
#[test]
fn lot_klatka_w_klatke() {
    check(include_str!("golden/lot.wej"), include_str!("golden/lot.csv"));
}

/// Wędki (ETAP R42): OLD ROD — `FishingAnim` z braniem, dymek „!”, walka z MAGIKARPEM i ucieczka; GOOD ROD i SUPER
/// ROD — „Not even a nibble!”.
#[test]
fn wedka_klatka_w_klatke() {
    check(include_str!("golden/wedka.wej"), include_str!("golden/wedka.csv"));
}

/// ETAP R43: ukryty tekst ławki w Centrum w Viridian (`PrintBenchGuyText`).
#[test]
fn lawka_klatka_w_klatke() {
    check(include_str!("golden/lawka.wej"), include_str!("golden/lawka.csv"));
}

/// ETAP R43: mapa regionu na ścianie domu Blue (`TownMapText` → `DisplayTownMap`).
#[test]
fn mapa_na_scianie_klatka_w_klatke() {
    check(
        include_str!("golden/mapa_sciana.wej"),
        include_str!("golden/mapa_sciana.csv"),
    );
}

/// ETAP R44: pomocnik profesora Oaka w bramie Route 15 2F — „Uh-oh!”, EXP.ALL i objaśnienie (`OaksAideScript`).
#[test]
fn pomocnik_oaka_klatka_w_klatke() {
    check(
        include_str!("golden/pomocnik.wej"),
        include_str!("golden/pomocnik.csv"),
    );
}

/// ETAP R44: lornetki w bramie Route 15 2F — krzyk i obrazek ARTICUNO w okienku (`DisplayMonFrontSpriteInBox`), prawa lornetka.
#[test]
fn lornetka_klatka_w_klatke() {
    check(
        include_str!("golden/lornetka.wej"),
        include_str!("golden/lornetka.csv"),
    );
}

/// ETAP R44: tabliczka KANGASKHANA w Fuchsia City — strona Pokédexu z mapy (`DisplayPokedex`).
#[test]
fn pokedex_z_tabliczki_klatka_w_klatke() {
    check(
        include_str!("golden/pokedex_tablica.wej"),
        include_str!("golden/pokedex_tablica.csv"),
    );
}

/// ETAP R44: strzałki obracające w Viridian Gym — 9 kroków w górę i 9 w dół z wirowaniem (`LoadSpinnerArrowTiles`).
#[test]
fn strzalki_klatka_w_klatke() {
    check(
        include_str!("golden/strzalki.wej"),
        include_str!("golden/strzalki.csv"),
    );
}

/// ETAP R44: zeszyt (YES, YES, NO) i tablica statusów w szkole w Viridian City.
#[test]
fn szkola_klatka_w_klatke() {
    check(
        include_str!("golden/szkola.wej"),
        include_str!("golden/szkola.csv"),
    );
}

/// ETAP R44: komputer Billa — lista EEVEE i strona Pokédexu.
#[test]
fn pc_billa_klatka_w_klatke() {
    check(
        include_str!("golden/pc_billa.wej"),
        include_str!("golden/pc_billa.csv"),
    );
}

/// ETAP R43: przełącznik w Pokémon Mansion 1F — YES/NO, podmiana bloków bram (`ReplaceTileBlock`, `RedrawMapView`).
#[test]
fn przelacznik_klatka_w_klatke() {
    check(
        include_str!("golden/przelacznik.wej"),
        include_str!("golden/przelacznik.csv"),
    );
}

/// ETAP R43: winda w Celadon Mart (`DisplayElevatorFloorMenu`, `ShakeElevator`).
#[test]
fn winda_klatka_w_klatke() {
    check(include_str!("golden/winda.wej"), include_str!("golden/winda.csv"));
}

/// ETAP R43: wymiana z NPC z animacją (`DoInGameTradeDialogue`, `InternalClockTradeAnim`).
#[test]
fn wymiana_klatka_w_klatke() {
    check(
        include_str!("golden/wymiana.wej"),
        include_str!("golden/wymiana.csv"),
    );
}

/// Viridian Forest przy pełnym plecaku (ETAP R37): ukryty przedmiot i kula z mapy zostają, po zwolnieniu miejsca
/// `POKé BALL` trafia do plecaka, a obiekt znika.
#[test]
fn przedmiot_mapa_klatka_w_klatke() {
    check(
        include_str!("golden/przedmiot_mapa.wej"),
        include_str!("golden/przedmiot_mapa.csv"),
    );
}

/// Itemfinder „Nope!” i „Yes!”, ukryty przedmiot do plecaka (ETAP R37).
#[test]
fn ukryty_przedmiot_i_itemfinder_klatka_w_klatke() {
    check(
        include_str!("golden/ukryty_przedmiot.wej"),
        include_str!("golden/ukryty_przedmiot.csv"),
    );
}

/// Ukryte monety w Game Corner (ETAP R37).
#[test]
fn ukryte_monety_klatka_w_klatke() {
    check(
        include_str!("golden/monety.wej"),
        include_str!("golden/monety.csv"),
    );
}

/// Walka z rywalem w laboratorium do zwycięstwa (ETAP R24): wyzwanie, „wants to fight!”, rywal wypuszcza
/// SQUIRTLE'a, „no running from a trainer battle”, Poké Ball zablokowany, SCRATCH do omdlenia, awans, „RED defeated
/// GARY!”, tekst rywala, nagroda, „Smell you later!” i wyjście rywala z laboratorium.
#[test]
fn rywal_w_laboratorium_wygrana_klatka_w_klatke() {
    check(
        include_str!("golden/rywal_wygrana.wej"),
        include_str!("golden/rywal_wygrana.csv"),
    );
}

/// Walka z rywalem w laboratorium do porażki (ETAP R24): omdlenie startera bez „blacked out” (`OPP_RIVAL1`),
/// tekst rywala, powrót do laboratorium, leczenie drużyny, wyjście rywala.
#[test]
fn rywal_w_laboratorium_porazka_klatka_w_klatke() {
    check(
        include_str!("golden/rywal_porazka.wej"),
        include_str!("golden/rywal_porazka.csv"),
    );
}

/// Walka z trenerem z dwoma Pokémonami (ETAP R24): BUG CATCHER z `poke wCurOpponent` na Route 1, omdlenie WEEDLE,
/// „is about to use CATERPIE! Will RED change #MON?” → YES → PIDGEY, zwycięstwo, „RED defeated BUG CATCHER!”,
/// nagroda.
#[test]
fn trener_zmiana_pokemona_klatka_w_klatke() {
    check(
        include_str!("golden/trener_zmiana.wej"),
        include_str!("golden/trener_zmiana.csv"),
    );
}

/// Trener na mapie widzi gracza (ETAP R25): Viridian Forest, wykrzyknik, podejście, tekst, walka z BUG CATCHEREM,
/// tekst po walce, flaga pokonanego trenera, ponowna rozmowa (A) — tekst „po walce” bez walki.
#[test]
fn trener_widzi_gracza_klatka_w_klatke() {
    check(
        include_str!("golden/trener_wzrok.wej"),
        include_str!("golden/trener_wzrok.csv"),
    );
}

/// Rozmowa z trenerem na mapie (ETAP R25): gracz staje nad BUG CATCHEREM poza jego wzrokiem, A — tekst przed
/// walką, walka (NO w pytaniu o zmianę Pokémona), tekst po walce, flaga; ponowne A — tekst „po walce” bez walki.
#[test]
fn trener_rozmowa_klatka_w_klatke() {
    check(
        include_str!("golden/trener_rozmowa.wej"),
        include_str!("golden/trener_rozmowa.csv"),
    );
}

/// Paczka Oaka (ETAP R26): wyjście z Centrum Pokémon w Viridian City, śpiący starzec zawraca gracza („You can't go
/// through here!”, krok w dół), Viridian Mart — sprzedawca zatrzymuje gracza, gracz podchodzi do lady, paczka
/// w torbie, ponowna rozmowa.
#[test]
fn paczka_klatka_w_klatke() {
    check(
        include_str!("golden/paczka.wej"),
        include_str!("golden/paczka.csv"),
    );
}

/// Pokédex od Oaka (ETAP R26): oddanie paczki („custom `POKé` BALL”), rywal „Gramps!” wchodzi do laboratorium,
/// rozmowa, Pokédexy znikają ze stołu, rywal wychodzi; ponowna rozmowa z Oakiem i menu START z `POKéDEX`.
#[test]
fn pokedex_klatka_w_klatke() {
    check(
        include_str!("golden/pokedex.wej"),
        include_str!("golden/pokedex.csv"),
    );
}

/// Leczenie u mamy (ETAP R26): „You should take a quick rest.”, ściemnienie do bieli, `HealParty` (HP, trucizna,
/// PP), melodia leczenia, rozjaśnienie, „looking great!”.
#[test]
fn mama_leczenie_klatka_w_klatke() {
    check(include_str!("golden/mama.wej"), include_str!("golden/mama.csv"));
}

/// Sklep w Viridian Mart (ETAP R27): „Hi there!”, BUY — lista z cenami, 2 `POKé BALL`e (YES, `SFX_PURCHASE`,
/// „Here you are!”), BURN HEAL ×99 — „You don't have enough money.”; SELL — 2 POTION za pół ceny, paczka „I can't put
/// a price on that.”; QUIT — „Thank you!”.
#[test]
fn sklep_klatka_w_klatke() {
    check(include_str!("golden/sklep.wej"), include_str!("golden/sklep.csv"));
}

/// Pokédex z menu START (ETAP R27): lista z SEEN/OWN, przewijanie (dół, prawo, lewo), menu boczne — CRY, DATA
/// (strona danych z dwiema stronami opisu), QUIT; powrót do menu START.
#[test]
fn pokedex_menu_klatka_w_klatke() {
    check(
        include_str!("golden/pokedex_menu.wej"),
        include_str!("golden/pokedex_menu.csv"),
    );
}

/// Ocena Pokédexu u Oaka (ETAP R27): „How is your #DEX coming?”, „#DEX completion is:”, ocena dla 11 złapanych
/// gatunków, A — koniec rozmowy.
#[test]
fn ocena_pokedexu_klatka_w_klatke() {
    check(include_str!("golden/ocena.wej"), include_str!("golden/ocena.csv"));
}

/// AREA w Pokédexie, gatunek bez gniazd (ETAP R28): mapa regionu z RLE, „BULBASAUR's NEST”, ramka „AREA UNKNOWN”,
/// A wraca do listy.
#[test]
fn area_nieznany_klatka_w_klatke() {
    check(
        include_str!("golden/area_nieznany.wej"),
        include_str!("golden/area_nieznany.csv"),
    );
}

/// AREA w Pokédexie, PIDGEY (ETAP R28): gniazda z danych dzikich Pokémonów, gracz nad Pallet Town, miganie co 25
/// klatek, `VBlank` w `FindWildLocationsOfMon` i `ZeroOutDuplicatesInList`, B wraca do listy.
#[test]
fn zapis_z_menu_start_klatka_w_klatke() {
    check(include_str!("golden/zapis.wej"), include_str!("golden/zapis.csv"));
}

#[test]
fn wczytaj_continue_po_soft_resecie_klatka_w_klatke() {
    check(
        include_str!("golden/wczytaj.wej"),
        include_str!("golden/wczytaj.csv"),
    );
}

#[test]
fn area_gniazda_klatka_w_klatke() {
    check(
        include_str!("golden/area_gniazda.wej"),
        include_str!("golden/area_gniazda.csv"),
    );
}

/// Łapanie (ETAP R21): Ultra, Great i Poké Ball nieudane (2 i 3 potrząśnięcia), Poké Ball łapie RATTATĘ — strona
/// Pokédexu, NO na przezwisko, drugi Pokémon w drużynie, koniec walki.
#[test]
fn dzika_walka_lapanie_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_lapanie.wej"),
        include_str!("golden/dziki_lapanie.csv"),
    );
}

/// Łapanie z przezwiskiem (ETAP R21): gatunek już w Pokédexie (bez strony), YES i ekran wpisywania, trzeci Pokémon
/// w drużynie.
#[test]
fn dzika_walka_lapanie_przezwisko_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_przezwisko.wej"),
        include_str!("golden/dziki_przezwisko.csv"),
    );
}

/// Łapanie przy pełnej drużynie (ETAP R21): `SendNewMonToBox` przesuwa dwa Pokémony w pudełku, przezwisko NO,
/// „transferred to someone's PC!”.
#[test]
fn dzika_walka_lapanie_pc_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_pc.wej"),
        include_str!("golden/dziki_pc.csv"),
    );
}

/// Statusy w dzikiej walce (ETAP R11): oparzenie gracza, dezorientacja z raną w siebie, Leech Seed, Toxic,
/// omdlenie przeciwnika od Leech Seed.
#[test]
fn dzika_walka_statusy_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_statusy.wej"),
        include_str!("golden/dziki_statusy.csv"),
    );
}

/// Sen w dzikiej walce (ETAP R11): starter śpi i się budzi, SPORE usypia przeciwnika, „already asleep!”.
#[test]
fn dzika_walka_sen_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_sen.wej"),
        include_str!("golden/dziki_sen.csv"),
    );
}

/// Paraliż w dzikiej walce (ETAP R11): pełny paraliż obu stron, THUNDER WAVE, „It didn't affect”.
#[test]
fn dzika_walka_paraliz_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_paraliz.wej"),
        include_str!("golden/dziki_paraliz.csv"),
    );
}

/// Trucizna poza walką (ETAP R12): zatruty starter traci HP co 4 kroki, mdleje na mapie, porażka i powrót.
#[test]
fn trucizna_poza_walka_klatka_w_klatke() {
    check(
        include_str!("golden/trucizna_mapa.wej"),
        include_str!("golden/trucizna_mapa.csv"),
    );
}

/// Efekty ochronne w dzikiej walce (ETAP R12): Focus Energy, Mist (blokuje Tail Whip), Reflect, Splash, nieudane
/// powtórki.
#[test]
fn dzika_walka_ochrona_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_ochrona.wej"),
        include_str!("golden/dziki_ochrona.csv"),
    );
}

/// Disable, Conversion, Haze, zamiana ruchów SELECT i ucieczka Teleportem (ETAP R12).
#[test]
fn dzika_walka_haze_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_haze.wej"),
        include_str!("golden/dziki_haze.csv"),
    );
}

/// Absorb, Minimize, Rest (sen, nieudany przy pełnym HP) i Double-Edge z odrzutem do zwycięstwa (ETAP R12).
#[test]
fn dzika_walka_leczenie_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_leczenie.wej"),
        include_str!("golden/dziki_leczenie.csv"),
    );
}

/// Pay Day (monety po walce), Hyper Beam z ładowaniem, wzdrygnięcie po Headbutt, chybiony i trafiony Horn Drill
/// (ETAP R12).
#[test]
fn dzika_walka_pay_day_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_pay_day.wej"),
        include_str!("golden/dziki_pay_day.csv"),
    );
}

/// Dream Eater (chybiony na przytomnego, wysysanie ze śpiącego), Jump Kick super skuteczny, Selfdestruct i porażka
/// (ETAP R12).
#[test]
fn dzika_walka_wybuch_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_wybuch.wej"),
        include_str!("golden/dziki_wybuch.csv"),
    );
}

/// Jump Kick na PIDGEY (ETAP R12): „not very effective”, chybienie z „kept going and crashed!” i odrzutem 1 HP.
#[test]
fn dzika_walka_jump_kick_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_jump_kick.wej"),
        include_str!("golden/dziki_jump_kick.csv"),
    );
}

/// Thrash z dezorientacją, Bide i Wrap w dzikiej walce (ETAP R13).
#[test]
fn dzika_walka_wiazanie_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_wiazanie.wej"),
        include_str!("golden/dziki_wiazanie.csv"),
    );
}

/// Ruchy dwuturowe w dzikiej walce (ETAP R13): Fly i Dig (nietykalność — chybienia przeciwnika), Skull Bash, Solar
/// Beam; teksty ładowania i ruch w drugiej turze bez menu.
#[test]
fn dzika_walka_dwuturowe_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_dwuturowe.wej"),
        include_str!("golden/dziki_dwuturowe.csv"),
    );
}

/// Ataki wielokrotne i Rage w dzikiej walce (ETAP R13): Twineedle, Fury Attack (2 i 5 trafień, chybienie),
/// „Hit the enemy X times!”, Rage z „RAGE is building!” i wzrostem ataku do zwycięstwa.
#[test]
fn dzika_walka_wielokrotne_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_wielokrotne.wej"),
        include_str!("golden/dziki_wielokrotne.csv"),
    );
}

/// Ruchy kopiujące w dzikiej walce (ETAP R14): Mirror Move (porażka przed pierwszym ruchem celu, potem kopia ruchu
/// celu), Metronome (losowy ruch), MIMIC (menu ruchów przeciwnika „WHICH TECHNIQUE?”, „learned …!”).
#[test]
fn dzika_walka_kopiujace_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_kopiujace.wej"),
        include_str!("golden/dziki_kopiujace.csv"),
    );
}

/// Nieposłuszeństwo w dzikiej walce (ETAP R14): Pokémon z innym OT i poziomem 40 bez odznak — „ignored orders!”,
/// „won't obey!” z raną w siebie, „turned away!”, „is loafing around.”, inny ruch („used instead,”).
#[test]
fn dzika_walka_nieposluszenstwo_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_nieposluszenstwo.wej"),
        include_str!("golden/dziki_nieposluszenstwo.csv"),
    );
}

/// Substitute w dzikiej walce (ETAP R15): „It created a SUBSTITUTE!”, „has a SUBSTITUTE!”, ataki w zastępcę
/// („took damage for”), Minimize i TACKLE z chowaniem i pokazywaniem zastępcy, „SUBSTITUTE broke!”, „Too weak…”.
#[test]
fn dzika_walka_substytut_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_substytut.wej"),
        include_str!("golden/dziki_substytut.csv"),
    );
}

/// Transform w dzikiej walce (ETAP R15): zastępca, potem TRANSFORM z chowaniem i pokazywaniem zastępcy, obrazek
/// z tyłu gatunku przeciwnika, „transformed into RATTATA!”, skopiowane ruchy z PP 5 do zwycięstwa i tekstu EXP.
#[test]
fn dzika_walka_transform_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_transform.wej"),
        include_str!("golden/dziki_transform.csv"),
    );
}

/// Nauka ruchu przy awansie (ETAP R16): CHARMANDER awansuje na poziom 9 z czterema ruchami — „trying to learn
/// EMBER!”, NO i „Abandon learning EMBER?” NO, YES i B w liście ruchów, znowu NO, potem zapomnienie GROWL („1, 2
/// and… Poof!”, „forgot GROWL!”, „And…”, „learned EMBER!”).
#[test]
fn dzika_walka_nauka_ruchu_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_nauka.wej"),
        include_str!("golden/dziki_nauka.csv"),
    );
}

/// Ewolucja po walce (ETAP R16): CHARMANDER awansuje na poziom 16 — „What? CHARMANDER is evolving!”, animacja,
/// „CHARMANDER evolved into CHARMELEON!”, nowe statystyki, nazwa i wpis w Pokédeksie.
#[test]
fn dzika_walka_ewolucja_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_ewolucja.wej"),
        include_str!("golden/dziki_ewolucja.csv"),
    );
}

/// Przerwana ewolucja (ETAP R16): B w animacji — „Huh? CHARMANDER stopped evolving!”.
#[test]
fn dzika_walka_ewolucja_przerwana_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_ewolucja_stop.wej"),
        include_str!("golden/dziki_ewolucja_stop.csv"),
    );
}

/// Animacje ruchów (ETAP R17, animacje włączone — `wOptions` $03): SCRATCH gracza, TAIL WHIP przeciwnika (przesunięcie
/// obrazka), EMBER gracza z omdleniem RATTATY; podanimacje, dźwięki ruchów, animacje trafienia.
#[test]
fn dzika_walka_animacje_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_animacje.wej"),
        include_str!("golden/dziki_animacje.csv"),
    );
}

/// Efekty specjalne animacji (ETAP R17, animacje włączone): DOUBLE TEAM (drganie obrazka), FOCUS ENERGY (kule
/// spiralą, błysk), GROWL (krzyk jako dźwięk ruchu, kopia nut w OAM), MIST (krople wody, paleta), ruchy RATTATY.
#[test]
fn dzika_walka_animacje_efekty_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_animacje_efekty.wej"),
        include_str!("golden/dziki_animacje_efekty.csv"),
    );
}

/// Efekty obrazka i ekranu (ETAP R17, animacje włączone): SPLASH (podskoki obrazka), ACID ARMOR (zsuwanie
/// i znikanie), AGILITY (jasna paleta), NIGHT SHADE (długi błysk, falujący ekran), ruchy RATTATY.
#[test]
fn dzika_walka_animacje_ekran_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_animacje_ekran.wej"),
        include_str!("golden/dziki_animacje_ekran.csv"),
    );
}

/// Efekty po blokach klatek (ETAP R17, animacje włączone): RAZOR LEAF (spadające liście), ROCK SLIDE (potrząsanie
/// i błysk), THUNDERBOLT (błysk co 8 bloków), SEISMIC TOSS (obrazek przeciwnika znika i mruga) z omdleniem RATTATY.
#[test]
fn dzika_walka_animacje_ataki_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_animacje_ataki.wej"),
        include_str!("golden/dziki_animacje_ataki.csv"),
    );
}

/// Błyski i palety (ETAP R17, animacje włączone): HAZE (krople, ciemna paleta obrazka), BLIZZARD (błyski co
/// 4 bloki), HYPER BEAM (błyski, kule spiralą, odpoczynek), MEGA PUNCH (błysk po każdym bloku).
#[test]
fn dzika_walka_animacje_blyski_klatka_w_klatke() {
    check(
        include_str!("golden/dziki_animacje_blyski.wej"),
        include_str!("golden/dziki_animacje_blyski.csv"),
    );
}

/// Narzędzia launchera #16 i #18 (ETAP R9a): ze stanu trace'u `dziki_ucieczka` (Route 1, CHARMANDER) prośba
/// „Następny dziki” stawia gracza na trawie, a „Dzika walka” zaczyna walkę bez trace'u (losowość z modelu `rDIV`).
#[test]
fn narzedzia_dzika_walka_i_nastepny_dziki() {
    use rustred_core::port::HostRequest;
    let Some(data) = game_data() else { return };
    let golden = TraceFile::parse(include_str!("golden/dziki_ucieczka.csv")).unwrap();
    let port = Rc::new(HostPort::new());
    let data = Rc::new(data);
    let mut gb = Gb::after_init(port.clone(), data.clone(), DivModel::default());
    let map = data.map(golden.state("wCurMap").unwrap()).unwrap().label.clone();
    place_player(
        &mut gb,
        &map,
        golden.state("wXCoord").unwrap(),
        golden.state("wYCoord").unwrap(),
    )
    .unwrap();
    for (name, value) in &golden.start_state {
        gb.write_symbol(name, *value);
    }
    apply_start_memory(&mut gb, &golden);
    let grass = rustred_core::tools::grass_positions(&data, data.map_by_label("Route1").unwrap());
    assert!(grass.len() > 10, "Route 1 ma pola trawy");
    let mut task = Task::new(overworld_loop(&mut gb));
    assert_eq!(task.step(), Step::Running);
    port.request(HostRequest::NextGrass);
    for _ in 0..10 {
        assert_eq!(task.step(), Step::Running);
    }
    port.request(HostRequest::WildBattle);
    for _ in 0..1200 {
        assert_eq!(task.step(), Step::Running);
    }
    drop(task);
    assert!(
        grass.contains(&(gb.wram.x_coord, gb.wram.y_coord)),
        "gracz nie stoi na trawie"
    );
    assert_ne!(
        gb.read_symbol("wEnemyMonSpecies2"),
        Some(0),
        "brak dzikiego Pokémona"
    );
    // `StartBattle` wypuścił CHARMANDERA (wBattleMonSpecies2), walka czeka w menu (`wIsInBattle` = 1).
    assert_eq!(
        gb.read_symbol("wBattleMonSpecies2"),
        gb.read_symbol("wPartySpecies")
    );
    assert_eq!(gb.read_symbol("wIsInBattle"), Some(1));
}

#[test]
fn przezwisko_startera_klatka_w_klatke() {
    check(
        include_str!("golden/przezwisko.wej"),
        include_str!("golden/przezwisko.csv"),
    );
}

/// Ustawienia PORSCHE, które nie zmieniają liczby klatek (#28 i #29; #24 i #27 skracają tekst — D82).
const PORSCHE_BEZ_TEKSTU: Porsche = Porsche {
    szybki_tekst: false,
    szybkie_walki: false,
    ..Porsche::PORSCHE
};

/// Golden trace przez przyspieszacz PORSCHE: każda kolumna w każdej klatce jak w emulatorze; zwraca pomiar.
fn check_porsche(script_text: &str, csv_text: &str, a: bool) -> Option<PomiarPorsche> {
    let data = game_data()?;
    let script = Script::parse(script_text).unwrap();
    let golden = TraceFile::parse(csv_text).unwrap();
    let (port, pomiar) = run_port_with(data, &script, &golden, Some((PORSCHE_BEZ_TEKSTU, a)));
    let (report, _) = compare(&golden, &port, script.battle());
    if let Some(report) = report {
        panic!("PORSCHE zmienił pamięć gry ({}):\n{report}", golden.origin);
    }
    eprintln!(
        "{} klatek, czas rzeczywisty {} klatek, animacje {}, pasek HP {}, pominięte {}",
        golden.rows.len(),
        pomiar.czas / 64,
        pomiar.animacja,
        pomiar.pasek,
        pomiar.pominiete
    );
    Some(pomiar)
}

/// #28 (ETAP R18): animacje 4× przyspieszają tylko zegar — trace z animacjami zgodny klatka w klatkę, a czas
/// rzeczywisty krótszy o 3/4 klatek animacji.
#[test]
fn porsche_animacje_4x_ta_sama_pamiec_krotszy_czas() {
    let Some(pomiar) = check_porsche(
        include_str!("golden/dziki_animacje_ekran.wej"),
        include_str!("golden/dziki_animacje_ekran.csv"),
        false,
    ) else {
        return;
    };
    let klatki = include_str!("golden/dziki_animacje_ekran.csv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .count() as u64
        - 1;
    assert!(pomiar.animacja > 300, "falujący ekran i 4 animacje");
    assert_eq!(pomiar.pominiete, 0);
    assert_eq!(pomiar.czas, klatki * 64 - pomiar.animacja * 48);
}

/// #29 (ETAP R18): A trzymane w animacjach, przy pasku HP i w pauzie po chybionym ruchu pomija je (mnożnik 64),
/// ale nie trafia do gry — pamięć gry klatka w klatkę jak w emulatorze bez A.
#[test]
fn porsche_a_pomija_animacje_i_pasek_bez_zmiany_pamieci() {
    let Some(pomiar) = check_porsche(
        include_str!("golden/dziki_animacje.wej"),
        include_str!("golden/dziki_animacje.csv"),
        true,
    ) else {
        return;
    };
    assert!(pomiar.animacja > 0 && pomiar.pasek > 0);
    assert_eq!(pomiar.pauza, 30, "jeden chybiony ruch: pauza po „X used Y!”");
    assert_eq!(pomiar.pominiete, pomiar.animacja + pomiar.pasek + pomiar.pauza);
}

/// Stan ze `start walka` trace'u `dziki_ucieczka` bez wyroczni (gra jak w launcherze) i prośba #16 „Dzika walka”.
/// #17+ Następny przeciwnik (ETAP R25): w Viridian Forest gracz staje przed kolejnym niepokonanym trenerem
/// (w kółko, po pozycji), trener go zaczepia i zaczyna się walka; po pokonaniu wszystkich — komunikat, bez teleportu.
#[test]
fn narzedzia_nastepny_przeciwnik() {
    use rustred_core::port::HostRequest;
    let Some(data) = game_data() else { return };
    let golden = TraceFile::parse(include_str!("golden/trener_wzrok.csv")).unwrap();
    let start = |data: &Rc<GameData>, port: &Rc<HostPort>| {
        let mut gb = Gb::after_init(port.clone(), data.clone(), DivModel::default());
        let map = data.map(golden.state("wCurMap").unwrap()).unwrap().label.clone();
        place_player(
            &mut gb,
            &map,
            golden.state("wXCoord").unwrap(),
            golden.state("wYCoord").unwrap(),
        )
        .unwrap();
        for (name, value) in &golden.start_state {
            gb.write_symbol(name, *value);
        }
        apply_start_memory(&mut gb, &golden);
        gb
    };
    let data = Rc::new(data);
    let port = Rc::new(HostPort::new());
    let mut gb = start(&data, &port);
    // Cele: przed trenerami (30,33), (30,19) i (2,18) — wszyscy patrzą w lewo.
    let mut targets = rustred_core::tools::trainer_targets(&gb);
    targets.sort_unstable();
    assert_eq!(targets, vec![(1, 18, 1), (29, 19, 1), (29, 33, 1)]);
    let mut task = Task::new(overworld_loop(&mut gb));
    assert_eq!(task.step(), Step::Running);
    port.request(HostRequest::NextTrainer);
    // A co 40 klatek zamyka tekst trenera.
    for i in 0..1500 {
        port.set_exact(if i % 40 < 2 { rustred_core::hw::PAD_A } else { 0 });
        assert_eq!(task.step(), Step::Running);
    }
    drop(task);
    // Po (16, 47) nie ma celu dalej — pierwszy w kolejności (1, 18); trener (2, 18) zaczepia i zaczyna walkę.
    assert_eq!((gb.wram.x_coord, gb.wram.y_coord), (1, 18));
    assert_eq!(gb.read_symbol("wIsInBattle"), Some(2));
    assert_eq!(gb.read_symbol("wTrainerNo"), Some(3));
    // Wszyscy pokonani: komunikat, gracz zostaje.
    let port = Rc::new(HostPort::new());
    let mut gb = start(&data, &port);
    let forest = data
        .map_by_label("ViridianForest")
        .unwrap()
        .trainers
        .clone()
        .unwrap();
    for h in &forest.headers {
        let at = h.flag_byte + u16::from(h.flag_bit >> 3);
        let value = gb.read_address(at).unwrap();
        gb.write_address(at, value | 1 << (h.flag_bit & 7));
    }
    assert_eq!(rustred_core::tools::trainer_targets(&gb), Vec::new());
    let mut task = Task::new(overworld_loop(&mut gb));
    assert_eq!(task.step(), Step::Running);
    port.request(HostRequest::NextTrainer);
    for _ in 0..30 {
        assert_eq!(task.step(), Step::Running);
    }
    drop(task);
    assert_eq!((gb.wram.x_coord, gb.wram.y_coord), (16, 47));
    assert!(
        port.take_messages()
            .iter()
            .any(|m| m.contains("nie ma już niepokonanych trenerów")),
        "brak komunikatu"
    );
}

fn dzika_walka_bez_wyroczni(data: GameData) -> (Rc<HostPort>, Gb) {
    use rustred_core::port::HostRequest;
    let golden = TraceFile::parse(include_str!("golden/dziki_ucieczka.csv")).unwrap();
    let port = Rc::new(HostPort::new());
    let data = Rc::new(data);
    let mut gb = Gb::after_init(port.clone(), data.clone(), DivModel::default());
    let map = data.map(golden.state("wCurMap").unwrap()).unwrap().label.clone();
    place_player(
        &mut gb,
        &map,
        golden.state("wXCoord").unwrap(),
        golden.state("wYCoord").unwrap(),
    )
    .unwrap();
    for (name, value) in &golden.start_state {
        gb.write_symbol(name, *value);
    }
    apply_start_memory(&mut gb, &golden);
    port.request(HostRequest::WildBattle);
    (port, gb)
}

/// #27 (ETAP R18): bez żadnego przycisku PAIN stoi na pierwszym tekście walki („Wild … appeared!”), a PORSCHE
/// sam go przewija, wypuszcza Pokémona gracza i dochodzi do menu walki; przejście do walki liczone 2×.
#[test]
fn porsche_szybkie_walki_same_przewijaja_tekst() {
    for (porsche, oczekiwane_menu) in [(Porsche::PAIN, false), (Porsche::PORSCHE, true)] {
        let Some(data) = game_data() else { return };
        let (port, mut gb) = dzika_walka_bez_wyroczni(data);
        port.set_porsche(porsche);
        let mut przyspieszacz = Przyspieszacz::new();
        let mut czekania = 0;
        let mut ostatnie = None;
        let mut przejscie = 0;
        {
            let mut task = Task::new(overworld_loop(&mut gb));
            for _ in 0..1500 {
                let (odcinek, numer) = port.odcinek();
                if odcinek == Odcinek::CzekanieNaPrzycisk && ostatnie != Some(numer) {
                    czekania += 1;
                    ostatnie = Some(numer);
                }
                if odcinek == Odcinek::PrzejscieDoWalki {
                    przejscie += 1;
                    let mnoznik = przyspieszacz.mnoznik(&port, porsche);
                    assert_eq!(mnoznik, if oczekiwane_menu { 2 } else { 1 });
                }
                port.set_exact(przyspieszacz.przyciski(&port, porsche, 0));
                assert_eq!(task.step(), Step::Running);
            }
        }
        assert!(przejscie > 30, "przejście do walki oznaczone");
        assert_eq!(gb.read_symbol("wIsInBattle"), Some(1));
        let czeka = port.odcinek().0 == Odcinek::CzekanieNaPrzycisk;
        assert_eq!(czeka, !oczekiwane_menu, "{porsche:?}");
        assert_eq!(czekania, 1);
        // Menu walki: „FIGHT” (charmap: F $85, I $88, G $86, H $87, T $93) w `wTileMap`.
        let ekran: Vec<u8> = (0..18_u8)
            .flat_map(|y| (0..20_u8).map(move |x| (x, y)))
            .map(|(x, y)| gb.wram.tile(x.into(), y.into()).unwrap_or(0))
            .collect();
        let menu = ekran.windows(5).any(|w| w == [0x85, 0x88, 0x86, 0x87, 0x93]);
        assert_eq!(menu, oczekiwane_menu, "{porsche:?}");
    }
}

/// Stan portu z chwili `start` golden trace'u `csv` (jak w [`narzedzia_nastepny_przeciwnik`]), bez wyroczni.
fn start_without_oracle(data: &Rc<GameData>, port: &Rc<HostPort>, csv: &str) -> Gb {
    let golden = TraceFile::parse(csv).unwrap();
    let mut gb = Gb::after_init(port.clone(), data.clone(), DivModel::default());
    let map = data.map(golden.state("wCurMap").unwrap()).unwrap().label.clone();
    place_player(
        &mut gb,
        &map,
        golden.state("wXCoord").unwrap(),
        golden.state("wYCoord").unwrap(),
    )
    .unwrap();
    for (name, value) in &golden.start_state {
        gb.write_symbol(name, *value);
    }
    apply_start_memory(&mut gb, &golden);
    gb
}

/// Gracz na polu `(x, y)` mapy `map` twarzą w górę; `frames` klatek z A co 40 klatek (zamyka teksty).
fn mash_a_facing_up(gb: &mut Gb, port: &Rc<HostPort>, map: &str, x: u8, y: u8, frames: u32) {
    place_player(gb, map, x, y).unwrap();
    gb.wram.set_spr1(
        rustred_core::hw::sprite1::FACING_DIRECTION,
        rustred_core::hw::SPRITE_FACING_UP,
    );
    gb.wram.player_direction = rustred_core::hw::PLAYER_DIR_UP;
    let mut task = Task::new(overworld_loop(gb));
    assert_eq!(task.step(), Step::Running);
    for i in 0..frames {
        port.set_exact(if i % 40 < 2 { PAD_A } else { 0 });
        assert_eq!(task.step(), Step::Running);
    }
}

/// Paczka, Pokédex i mama w grze (ETAP R26, bez wyroczni testów): sprzedawca daje paczkę, Oak ją odbiera i daje
/// Pokédex (rywal wychodzi, starzec w Viridian wstaje, Pallet Town na krok Daisy), mama leczy drużynę (stała
/// melodii zamiast wyroczni).
#[test]
fn paczka_pokedex_mama_bez_wyroczni() {
    use rustred_core::hw::{EVENT_GOT_OAKS_PARCEL, EVENT_GOT_POKEDEX, EVENT_OAK_GOT_PARCEL};
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    // Viridian Mart: wejście z ulicy — sprzedawca, kroki do lady, paczka.
    let port = Rc::new(HostPort::new());
    let mut gb = start_without_oracle(&data, &port, include_str!("golden/paczka.csv"));
    mash_a_facing_up(&mut gb, &port, "ViridianMart", 3, 7, 900);
    assert_eq!(gb.read_symbol("wViridianMartCurScript"), Some(2));
    assert!(gb.wram.event(EVENT_GOT_OAKS_PARCEL));
    assert_eq!(&gb.wram.bag_items[..3], &[0x46, 1, 0xFF]);
    // Laboratorium: Oak odbiera paczkę, rywal przychodzi i odchodzi z Pokédexem.
    let port = Rc::new(HostPort::new());
    let mut gb = start_without_oracle(&data, &port, include_str!("golden/pokedex.csv"));
    mash_a_facing_up(&mut gb, &port, "OaksLab", 5, 3, 9000);
    assert_eq!(gb.read_symbol("wOaksLabCurScript"), Some(18));
    assert!(gb.wram.event(EVENT_GOT_POKEDEX) && gb.wram.event(EVENT_OAK_GOT_PARCEL));
    assert_eq!(gb.wram.num_bag_items, 0);
    assert_eq!(gb.read_symbol("wPalletTownCurScript"), Some(5));
    // Dom Reda: mama leczy (HP, trucizna, PP).
    let port = Rc::new(HostPort::new());
    let mut gb = start_without_oracle(&data, &port, include_str!("golden/mama.csv"));
    mash_a_facing_up(&mut gb, &port, "RedsHouse1F", 5, 5, 700);
    // HP (+1, +2), MaxHP (+34, +35) od początku wpisu Pokémona.
    let hp_at = rustred_core::ram::W_PARTY_MON1_HP;
    let hp = (gb.read_address(hp_at), gb.read_address(hp_at + 1));
    let max = (gb.read_address(hp_at + 33), gb.read_address(hp_at + 34));
    assert_eq!(hp, max);
    assert_eq!(gb.read_symbol("wPartyMon1Status"), Some(0));
    assert_ne!(gb.read_symbol("wPartyMon1PP"), Some(0));
}

/// Sklep, Pokédex z menu START i ocena u Oaka w grze (ETAP R27, bez wyroczni testów): A co 40 klatek przy ladzie
/// kupuje `POKé BALL`e (pieniądze maleją o 200 ¥ na sztukę), START i A otwierają Pokédex (lista, ostatni widziany
/// gatunek), rozmowa z Oakiem liczy widziane i złapane gatunki.
#[test]
fn sklep_pokedex_ocena_bez_wyroczni() {
    use rustred_core::hw::{PAD_START, PLAYER_DIR_LEFT, SPRITE_FACING_LEFT};
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    // Viridian Mart: lada, sprzedawca po lewej.
    let port = Rc::new(HostPort::new());
    let mut gb = start_without_oracle(&data, &port, include_str!("golden/sklep.csv"));
    place_player(&mut gb, "ViridianMart", 2, 5).unwrap();
    gb.wram
        .set_spr1(rustred_core::hw::sprite1::FACING_DIRECTION, SPRITE_FACING_LEFT);
    gb.wram.player_direction = PLAYER_DIR_LEFT;
    let mut task = Task::new(overworld_loop(&mut gb));
    assert_eq!(task.step(), Step::Running);
    for i in 0..3000 {
        port.set_exact(if i % 40 < 2 { PAD_A } else { 0 });
        assert_eq!(task.step(), Step::Running);
    }
    drop(task);
    let bag = &gb.wram.bag_items;
    let balls = bag
        .chunks(2)
        .take_while(|p| p[0] != 0xFF)
        .find(|p| p[0] == 0x04)
        .map_or(0, |p| u32::from(p[1]));
    assert!(balls > 0, "torba: {:02X?}", &bag[..8]);
    let money = rustred_core::engine::math::bcd::bcd_to_number(gb.wram.player_money);
    assert_eq!(money + 200 * balls, 3000);
    assert_eq!(gb.read_symbol("wBoughtOrSoldItemInMart"), Some(1));
    // Laboratorium: START → POKéDEX, potem A (lista, menu boczne, strona danych).
    let port = Rc::new(HostPort::new());
    let mut gb = start_without_oracle(&data, &port, include_str!("golden/pokedex_menu.csv"));
    let mut task = Task::new(overworld_loop(&mut gb));
    assert_eq!(task.step(), Step::Running);
    for i in 0..600 {
        let pad = match i {
            10..12 => PAD_START,
            40..42 => PAD_A,
            _ => 0,
        };
        port.set_exact(pad);
        assert_eq!(task.step(), Step::Running);
    }
    drop(task);
    assert_eq!(gb.read_symbol("wDexMaxSeenMon"), Some(12));
    // Oak: „How is your #DEX coming?” i ocena (12 widzianych, 11 złapanych).
    let port = Rc::new(HostPort::new());
    let mut gb = start_without_oracle(&data, &port, include_str!("golden/ocena.csv"));
    mash_a_facing_up(&mut gb, &port, "OaksLab", 5, 3, 2400);
    assert_eq!(gb.read_address(0xFFDB), Some(12));
    assert_eq!(gb.read_address(0xFFDC), Some(11));
}

/// TM, HM i kamień w grze (ETAP R36, bez wyroczni testów): przyciski z nagrań `tm_nauka`, `hm_lista` i `kamien` dają
/// ten sam wynik co emulator — ruchy i PP drużyny, gatunki i torbę.
#[test]
fn tm_hm_kamien_bez_wyroczni() {
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    let graj = |wej: &str, csv: &str| {
        let port = Rc::new(HostPort::new());
        let mut gb = start_without_oracle(&data, &port, csv);
        let mut task = Task::new(overworld_loop(&mut gb));
        assert_eq!(task.step(), Step::Running);
        for pad in Script::parse(wej).unwrap().recorded_inputs() {
            port.set_exact(pad);
            assert_eq!(task.step(), Step::Running);
        }
        drop(task);
        gb
    };
    let bajty = |gb: &Gb, name: &str, at: u16, n: u16| -> Vec<u8> {
        let from = Gb::address_of(name).unwrap() + at;
        (from..from + n).map(|a| gb.read_address(a).unwrap()).collect()
    };
    // TM01: MEGA PUNCH (5, 20 PP) w trzecim miejscu, w torbie zostaje POTION.
    let gb = graj(
        include_str!("golden/tm_nauka.wej"),
        include_str!("golden/tm_nauka.csv"),
    );
    assert_eq!(bajty(&gb, "wPartyMon1Moves", 0, 4), [10, 45, 5, 0]);
    assert_eq!(bajty(&gb, "wPartyMon1PP", 2, 1), [20]);
    assert_eq!(&gb.wram.bag_items[..3], [0x14, 1, 0xFF]);
    // HM01: CUT (15, 30 PP) zamiast SCRATCH, HM zostaje (także po próbie TOSS).
    let gb = graj(
        include_str!("golden/hm_lista.wej"),
        include_str!("golden/hm_lista.csv"),
    );
    assert_eq!(bajty(&gb, "wPartyMon1Moves", 0, 4), [15, 45, 70, 52]);
    assert_eq!(bajty(&gb, "wPartyMon1PP", 0, 1), [30]);
    assert_eq!(&gb.wram.bag_items[..5], [0xC4, 1, 0xE4, 3, 0xFF]);
    // THUNDERSTONE: CHARMANDER bez zmian, PIKACHU → RAICHU ($55), jeden kamień mniej.
    let gb = graj(
        include_str!("golden/kamien.wej"),
        include_str!("golden/kamien.csv"),
    );
    assert_eq!(bajty(&gb, "wPartySpecies", 0, 3), [0xB0, 0x55, 0xFF]);
    assert_eq!(&gb.wram.bag_items[..3], [0x21, 1, 0xFF]);
}

/// Centrum Pokémon, przedmioty i Itemfinder w grze (ETAP R37, bez wyroczni testów): przyciski z nagrań `centrum`,
/// `przedmiot_mapa`, `ukryty_przedmiot` i `monety` dają ten sam wynik co emulator — leczenie, miejsce powrotu po porażce,
/// torba, flagi i monety.
#[test]
fn centrum_i_przedmioty_bez_wyroczni() {
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    for (name, wej, csv) in [
        (
            "centrum",
            include_str!("golden/centrum.wej"),
            include_str!("golden/centrum.csv"),
        ),
        (
            "przedmiot_mapa",
            include_str!("golden/przedmiot_mapa.wej"),
            include_str!("golden/przedmiot_mapa.csv"),
        ),
        (
            "ukryty_przedmiot",
            include_str!("golden/ukryty_przedmiot.wej"),
            include_str!("golden/ukryty_przedmiot.csv"),
        ),
        (
            "monety",
            include_str!("golden/monety.wej"),
            include_str!("golden/monety.csv"),
        ),
    ] {
        let script = Script::parse(wej).unwrap();
        let golden = TraceFile::parse(csv).unwrap();
        let port = Rc::new(HostPort::new());
        let mut gb = start_without_oracle(&data, &port, csv);
        gb.trace_pokes = Some(
            script
                .recorded_pokes()
                .into_iter()
                .map(|(frame, target, value)| (frame, Gb::address_of(&target).unwrap(), value))
                .collect(),
        );
        gb.start_trace(&["wCurMap"]);
        let mut task = Task::new(overworld_loop(&mut gb));
        assert_eq!(task.step(), Step::Running);
        for pad in script.recorded_inputs() {
            port.set_exact(pad);
            assert_eq!(task.step(), Step::Running);
        }
        drop(task);
        for column in [
            "#wPartyMons",
            "wLastBlackoutMap",
            "#wBagItems:41",
            "wPlayerCoins",
            "wPlayerCoins+1",
            "#wObtainedHiddenItemsFlags:16",
            "#wToggleableObjectFlags:32",
            "wXCoord",
            "wYCoord",
            "wFontLoaded",
        ] {
            let at = golden.columns.iter().position(|c| c == column).unwrap();
            let want = golden.rows.last().unwrap()[at];
            assert_eq!(gb.read_column(column), Some(want), "{name}: {column}");
        }
    }
}

/// Komputery PC w grze (ETAP R38, bez wyroczni testów): przyciski z nagrań `pc_gracz`, `pc_bill` i `pc_pudelko` dają ten
/// sam wynik co emulator — przedmioty w PC i w plecaku, drużynę, pudełko, SRAM pudełek i klatkę końca zapisu.
#[test]
fn komputery_pc_bez_wyroczni() {
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    for (name, wej, csv) in [
        (
            "pc_gracz",
            include_str!("golden/pc_gracz.wej"),
            include_str!("golden/pc_gracz.csv"),
        ),
        (
            "pc_bill",
            include_str!("golden/pc_bill.wej"),
            include_str!("golden/pc_bill.csv"),
        ),
        (
            "pc_pudelko",
            include_str!("golden/pc_pudelko.wej"),
            include_str!("golden/pc_pudelko.csv"),
        ),
    ] {
        let golden = TraceFile::parse(csv).unwrap();
        let port = Rc::new(HostPort::new());
        let mut gb = start_without_oracle(&data, &port, csv);
        gb.start_trace(&["#sBoxes"]);
        let mut task = Task::new(overworld_loop(&mut gb));
        assert_eq!(task.step(), Step::Running);
        for pad in Script::parse(wej).unwrap().recorded_inputs() {
            port.set_exact(pad);
            assert_eq!(task.step(), Step::Running);
        }
        drop(task);
        let at = |column: &str| golden.columns.iter().position(|c| c == column).unwrap();
        for column in [
            "wNumBagItems",
            "#wBagItems:41",
            "#wNumBoxItems:102",
            "#wBoxCount:1122",
            "wPartyCount",
            "#wPartySpecies:7",
            "#wPartyMons",
            "#wPartyMonOT",
            "#wPartyMonNicks",
            "wCurrentBoxNum",
            "wMiscFlags",
            "wStatusFlags5",
            "wFontLoaded",
            "wXCoord",
            "wYCoord",
            "#sBoxes",
        ] {
            let want = golden.rows.last().unwrap()[at(column)];
            assert_eq!(gb.read_column(column), Some(want), "{name}: {column}");
        }
        // Suma kontrolna zapisu gry po zmianie pudełka.
        if name == "pc_pudelko" {
            use rustred_core::engine::menus::save::{S_MAIN_DATA_CHECK_SUM, game_data_check_sum, sram_index};
            assert_eq!(
                game_data_check_sum(&gb.sram),
                Some(gb.sram[sram_index(S_MAIN_DATA_CHECK_SUM)])
            );
        }
        // Klatki zmian SRAM pudełek (sumy kontrolne w tych samych klatkach albo obok — koniec najwyżej ±1).
        let want: Vec<u32> = golden.rows.iter().map(|r| r[at("#sBoxes")]).collect();
        let got: Vec<u32> = gb.trace.unwrap().rows.iter().map(|r| r[0].unwrap()).collect();
        let last = |v: &[u32]| (1..v.len()).rev().find(|&k| v[k] != v[k - 1]);
        match (last(&got), last(&want)) {
            (Some(a), Some(b)) => assert!(a.abs_diff(b) <= 1, "{name}: koniec w klatce {a} zamiast {b}"),
            (a, b) => assert_eq!(a, b, "{name}"),
        }
    }
}

/// Zadanie `task` do końca (najwyżej `frames` klatek bez przycisków).
fn do_konca(frames: u32, future: impl std::future::Future<Output = ()>) {
    let mut task = Task::new(async {
        future.await;
        Ok(())
    });
    for _ in 0..frames {
        if task.step() != Step::Running {
            return;
        }
    }
    panic!("zadanie trwa ponad {frames} klatek");
}

/// `_MoveMon` (ETAP R38): MEW z pudełka dostaje poziom i statystyki z `MewBaseStats`, powrót do pudełka zachowuje
/// poziom; pełna drużyna i pełne pudełko odmawiają bez zmian.
#[test]
fn mew_z_pudelka_i_pelne_listy() {
    use rustred_core::engine::pokemon::add_mon::{BOX_TO_PARTY, PARTY_TO_BOX, calc_experience, move_mon};
    use rustred_core::engine::pokemon::remove_mon::remove_pokemon;
    use rustred_core::ram::{
        W_BOX_COUNT, W_BOX_MONS, W_MOVE_MON_TYPE, W_PARTY_COUNT, W_PARTY_MONS, W_REMOVE_MON_FROM_BOX,
    };
    const MEW: u8 = 0x15;
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    let port = Rc::new(HostPort::new());
    let mut gb = start_without_oracle(&data, &port, include_str!("golden/pc_pudelko.csv"));
    let growth = data.pokemon.base_stats[150].growth_rate;
    let exp = calc_experience(&gb, growth, 30).to_be_bytes();
    let mut mon = [0_u8; 33];
    mon[0] = MEW;
    mon[2] = 90; // HP
    mon[3] = 30; // poziom w pudełku
    mon[14..17].copy_from_slice(&exp[1..]);
    mon[27..29].copy_from_slice(&[0xAA, 0xAA]); // DV 10
    gb.w8(W_BOX_COUNT, 1);
    gb.w8(W_BOX_COUNT + 1, MEW);
    gb.w8(W_BOX_COUNT + 2, 0xFF);
    gb.copy_bytes_to(W_BOX_MONS, &mon);
    gb.wram.which_pokemon = 0;
    gb.wram.cur_party_species = MEW;
    gb.w8(W_MOVE_MON_TYPE, BOX_TO_PARTY);
    let before = gb.r8(W_PARTY_COUNT);
    do_konca(120, async { assert!(move_mon(&mut gb).await) });
    assert_eq!(gb.r8(W_PARTY_COUNT), before + 1);
    let at = W_PARTY_MONS + u16::from(before) * 44;
    assert_eq!(gb.r8(at), MEW);
    assert_eq!(gb.r8(at + 2), 90);
    assert_eq!(gb.r8(at + 33), 30);
    // HP: (100 + 0) × 2 × 30 / 100 + 40 (DV HP z najmłodszych bitów = 0); reszta: (100 + 10) × 2 × 30 / 100 + 5.
    let stats: Vec<u16> = (0..5).map(|i| gb.r16be(at + 34 + i * 2)).collect();
    assert_eq!(stats, [100, 71, 71, 71, 71]);
    gb.w8(W_REMOVE_MON_FROM_BOX, 1);
    do_konca(10, remove_pokemon(&mut gb));
    assert_eq!((gb.r8(W_BOX_COUNT), gb.r8(W_BOX_COUNT + 1)), (0, 0xFF));
    // Z powrotem do pudełka.
    gb.wram.which_pokemon = before;
    gb.w8(W_MOVE_MON_TYPE, PARTY_TO_BOX);
    do_konca(10, async { assert!(move_mon(&mut gb).await) });
    assert_eq!((gb.r8(W_BOX_COUNT), gb.r8(W_BOX_COUNT + 1)), (1, MEW));
    assert_eq!(gb.r8(W_BOX_MONS + 3), 30);
    // Pełne listy.
    for (kind, count, full) in [(BOX_TO_PARTY, W_PARTY_COUNT, 6), (PARTY_TO_BOX, W_BOX_COUNT, 20)] {
        gb.w8(count, full);
        gb.w8(W_MOVE_MON_TYPE, kind);
        do_konca(10, async { assert!(!move_mon(&mut gb).await) });
        assert_eq!(gb.r8(count), full);
    }
}

/// `ClearAllSRAMBanks` (ETAP R38): wszystkie 4 banki SRAM to `$FF`, praca trwa 21 przerwań `VBlank` jak w `kasowanie_zapisu`.
#[test]
fn kasowanie_czysci_caly_sram() {
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    let port = Rc::new(HostPort::new());
    let mut gb = start_without_oracle(&data, &port, include_str!("golden/pc_pudelko.csv"));
    let before = gb.frame;
    do_konca(
        40,
        rustred_core::engine::menus::save::clear_all_sram_banks(&mut gb),
    );
    assert!(gb.sram.iter().all(|b| *b == 0xFF));
    assert_eq!(gb.frame - before, 21);
}

/// `DisplayPCMainMenu` (ETAP R38): pozycje i `wMaxMenuItem` zależą od Pokédexu, Billa i Hall of Fame.
#[test]
fn pozycje_menu_komputera() {
    use rustred_core::engine::pokemon::bills_pc::display_pc_main_menu;
    use rustred_core::home::text::{coord, peek};
    use rustred_core::hw::{EVENT_GOT_POKEDEX, EVENT_MET_BILL};
    use rustred_core::ram::W_NUM_HOF_TEAMS;
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    for (pokedex, bill, teams, max, log_off) in [
        (false, false, 0, 2, 6),
        (true, false, 0, 3, 8),
        (true, true, 1, 4, 10),
    ] {
        let port = Rc::new(HostPort::new());
        let mut gb = start_without_oracle(&data, &port, include_str!("golden/pc_pudelko.csv"));
        gb.wram.set_event(EVENT_GOT_POKEDEX, pokedex);
        gb.wram.set_event(EVENT_MET_BILL, bill);
        gb.w8(W_NUM_HOF_TEAMS, teams);
        do_konca(10, async { display_pc_main_menu(&mut gb).await.unwrap() });
        let row = |y: u8, text: &str| {
            let want = data.text.encode(text).unwrap();
            let x = if text == "LEAGUE" { 4 } else { 2 }; // za `<PKMN>` (dwa kafelki)
            let got: Vec<u8> = (x..).zip(&want).map(|(x, _)| peek(&gb, coord(x, y))).collect();
            assert_eq!(got, want, "wiersz {y}: {text}");
        };
        assert_eq!(gb.wram.max_menu_item, max);
        row(2, if bill { "BILL" } else { "SOMEONE" });
        row(log_off, "LOG OFF");
        if pokedex {
            row(6, "PROF.OAK");
        }
        if teams != 0 {
            row(8, "LEAGUE");
        }
    }
}

/// Gra z [`start_without_oracle`] na mapie `map`, w której działa sama procedura tekstu `index` mapy; przyciski co
/// klatkę daje `pad`.
fn graj_tekst(
    data: &Rc<GameData>,
    map: &str,
    przygotuj: impl Fn(&mut Gb),
    text: u8,
    pad: impl Fn(u32) -> u8,
) -> (Gb, Vec<u32>) {
    let port = Rc::new(HostPort::new());
    let mut gb = start_without_oracle(data, &port, include_str!("golden/centrum.csv"));
    place_player(&mut gb, map, 3, 4).unwrap();
    przygotuj(&mut gb);
    gb.hram.text_id = text;
    gb.start_trace(&["wSpritePlayerStateData1+50"]);
    let mut task = Task::new(rustred_core::home::text_script::display_text_id(&mut gb));
    for i in 0..6000 {
        port.set_exact(pad(i));
        if task.step() != Step::Running {
            break;
        }
    }
    drop(task);
    let rows = gb.trace.take().unwrap().rows;
    (gb, rows.iter().map(|r| r[0].unwrap_or(0)).collect())
}

/// Sprzedawca MAGIKARPA w Centrum przy Mt. Moon (ETAP R37): za 500 ¥ MAGIKARP na poziomie 5 w drużynie; przy pełnej
/// drużynie w pudełku; bez pieniędzy i po zakupie nic nie daje.
#[test]
fn magikarp_za_500() {
    use rustred_core::hw::{EVENT_BOUGHT_MAGIKARP, PAD_B};
    const MAGIKARP: u8 = 0x85;
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    // A do wyboru YES, potem B (bez przezwiska).
    let pad = |i: u32| {
        if i % 40 >= 2 {
            0
        } else if i < 700 {
            PAD_A
        } else {
            PAD_B
        }
    };
    let kup = |money: [u8; 3], party: u8, bought: bool| {
        let przygotuj = move |gb: &mut Gb| {
            gb.wram.player_money = money;
            gb.wram.party_count = party;
            gb.wram.set_event(EVENT_BOUGHT_MAGIKARP, bought);
        };
        graj_tekst(&data, "MtMoonPokecenter", przygotuj, 4, pad).0
    };
    let gb = kup([0x00, 0x05, 0x00], 2, false);
    assert!(gb.wram.event(EVENT_BOUGHT_MAGIKARP));
    assert_eq!(gb.wram.player_money, [0, 0, 0]);
    assert_eq!((gb.wram.party_count, gb.wram.party_species[2]), (3, MAGIKARP));
    assert_eq!(
        gb.read_address(rustred_core::ram::W_PARTY_MONS + 2 * 44 + 33),
        Some(5)
    );
    let gb = kup([0x00, 0x30, 0x00], 6, false);
    assert_eq!(gb.wram.player_money, [0, 0x25, 0]);
    assert_eq!((gb.wram.party_count, gb.wram.box_count), (6, 1));
    assert_eq!(
        gb.read_address(rustred_core::ram::W_BOX_COUNT + 1),
        Some(MAGIKARP)
    );
    for (money, bought) in [([0x00, 0x04, 0x99], false), ([0x00, 0x30, 0x00], true)] {
        let gb = kup(money, 2, bought);
        assert_eq!((gb.wram.player_money, gb.wram.party_count), (money, 2));
        assert_eq!(gb.wram.event(EVENT_BOUGHT_MAGIKARP), bought);
    }
}

/// JIGGLYPUFF w Pewter (ETAP R37): obraca się 17 razy co 24 klatki (w prawo od kierunku, w którym stoi).
#[test]
fn jigglypuff_spiewa_i_sie_obraca() {
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    let pad = |i: u32| if i % 40 < 2 && i < 200 { PAD_A } else { 0 };
    let (_, images) = graj_tekst(
        &data,
        "PewterPokecenter",
        |gb| gb.wram.set_spr1(0x32, 0x30),
        3,
        pad,
    );
    let mut zmiany: Vec<(u32, usize)> = Vec::new();
    for image in images {
        match zmiany.last_mut() {
            Some((last, n)) if *last == image => *n += 1,
            _ => zmiany.push((image, 1)),
        }
    }
    let obroty: Vec<u32> = zmiany.iter().filter(|(_, n)| *n == 24).map(|(i, _)| *i).collect();
    assert!(obroty.len() >= 15, "{zmiany:?}");
    assert!(
        obroty.windows(4).all(|w| {
            let mut k = w.to_vec();
            k.sort_unstable();
            k == [0x30, 0x34, 0x38, 0x3C]
        }),
        "{obroty:X?}"
    );
}

/// Recepcja klubu kablowego z Pokédexem (ETAP R37): próba połączenia trwa 89 klatek i kończy się bez kabla.
#[test]
fn recepcja_bez_kabla() {
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    let pad = |i: u32| if i % 40 < 2 { PAD_A } else { 0 };
    let przygotuj = |gb: &mut Gb| gb.wram.set_event(rustred_core::hw::EVENT_GOT_POKEDEX, true);
    let (gb, rows) = graj_tekst(&data, "PewterPokecenter", przygotuj, 4, pad);
    assert!((89..6000).contains(&rows.len()), "{}", rows.len());
    assert_eq!(gb.read_symbol("hSerialConnectionStatus"), Some(0xFF));
    assert_eq!(gb.wram.menu_joypad_poll_count, 0);
}

/// AREA w grze (ETAP R28, bez wyroczni testów): model cykli `DisplayWildLocations` daje tyle klatek od wygaszenia
/// palety do pierwszej klatki migania co emulator (PIDGEY — 11, BULBASAUR — 10, trace'y `area_*`); gniazda PIDGEYA
/// w OAM, ramka „AREA UNKNOWN” dla BULBASAURA, miganie co 25 klatek, B kończy i przywraca `wUpdateSpritesEnabled`.
#[test]
fn area_bez_wyroczni() {
    use rustred_core::engine::items::town_map::load_town_map_nest;
    use rustred_core::hw::PAD_B;
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    for (species, frames, nests) in [(0x24_u8, 11_usize, true), (0x99, 10, false)] {
        let port = Rc::new(HostPort::new());
        let mut gb = start_without_oracle(&data, &port, include_str!("golden/area_gniazda.csv"));
        gb.wram.pokedex_num = species;
        gb.hram.joy7 = 1;
        let enabled = gb.wram.update_sprites_enabled;
        gb.start_trace(&["wAnimCounter", "rBGP"]);
        let mut task = Task::new(load_town_map_nest(&mut gb));
        let mut finished = false;
        for i in 0..200_u32 {
            port.set_exact(if (150..152).contains(&i) { PAD_B } else { 0 });
            if task.step() != Step::Running {
                finished = true;
                break;
            }
        }
        drop(task);
        assert!(finished, "{species:#04X}: B nie zamknęło mapy");
        assert_eq!(gb.wram.update_sprites_enabled, enabled);
        let rows = gb.trace.take().unwrap().rows;
        let first_blink = rows.iter().position(|r| r[0] == Some(1)).unwrap();
        assert_eq!(first_blink, frames, "{species:#04X}: klatki do migania");
        let hidden = rows.iter().position(|r| r[0] == Some(25)).unwrap();
        assert_eq!(hidden, frames + 24);
        // Stan w 30. klatce migania: sprite'y 0–35 schowane, gracz (36–39) widoczny; ekran z nazwą albo ramką.
        let port = Rc::new(HostPort::new());
        let mut gb = start_without_oracle(&data, &port, include_str!("golden/area_gniazda.csv"));
        gb.wram.pokedex_num = species;
        gb.hram.joy7 = 1;
        let mut task = Task::new(load_town_map_nest(&mut gb));
        for _ in 0..frames + 30 {
            port.set_exact(0);
            assert_eq!(task.step(), Step::Running);
        }
        drop(task);
        let oam = gb.wram.shadow_oam;
        assert!(
            oam.chunks(4).take(36).all(|e| e[0] == 160),
            "{species:#04X}: miganie"
        );
        let text = |t: &str| gb.data.text.encode(t).unwrap();
        let row = |y: usize| gb.wram.tile_map[y * 20..y * 20 + 20].to_vec();
        if nests {
            assert_eq!(
                &oam[36 * 4..36 * 4 + 4],
                &[109, 36, 0, 0],
                "gracz nad Pallet Town"
            );
            assert_eq!(&row(0)[1..13], text("PIDGEY's NEST").as_slice());
        } else {
            assert_eq!(&row(9)[2..15], text(" AREA UNKNOWN").as_slice());
        }
    }
}

/// Zapis z menu START w grze (ETAP R29, bez wyroczni `# pc`): stan i losowania z trace'u `zapis`, przerwania `VBlank` w pracy
/// zapisu z zegara cykli — SRAM ma ostateczną zawartość w tej samej klatce co w emulatorze (14 przerwań na zapis,
/// 3 w `CheckPreviousSaveFile`), a na końcu jest bajt w bajt taki jak w emulatorze.
#[test]
fn zapis_bez_wyroczni() {
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    let csv = include_str!("golden/zapis.csv");
    let golden = TraceFile::parse(csv).unwrap();
    let script = Script::parse(include_str!("golden/zapis.wej")).unwrap();
    let port = Rc::new(HostPort::new());
    let mut gb = start_without_oracle(&data, &port, csv);
    gb.random_script = Some(RandomScript {
        values: golden.randoms.iter().map(|&(_, add, sub)| (add, sub)).collect(),
        next: 0,
        frames: golden.randoms.iter().map(|&(frame, _, _)| frame).collect(),
        interrupted: golden.random_interrupts.clone(),
    });
    gb.trace_pokes = Some(
        script
            .recorded_pokes()
            .into_iter()
            .map(|(frame, target, value)| (frame, Gb::address_of(&target).unwrap(), value))
            .collect(),
    );
    gb.start_trace(&["#sGameData"]);
    {
        let mut task = Task::new(overworld_loop(&mut gb));
        assert_eq!(task.step(), Step::Running);
        for buttons in script.recorded_inputs() {
            port.set_exact(buttons);
            assert_eq!(task.step(), Step::Running);
        }
    }
    let column = golden.columns.iter().position(|c| c == "#sGameData").unwrap();
    let want: Vec<u32> = golden.rows.iter().map(|r| r[column]).collect();
    let got: Vec<u32> = gb.trace.unwrap().rows.iter().map(|r| r[0].unwrap()).collect();
    // Klatki, w których SRAM osiąga zawartość z końca każdego zapisu.
    let done = |v: &[u32], from: usize| (from..v.len()).find(|&k| v[k] == v[v.len().min(from + 200) - 1]);
    for from in [230, 900] {
        assert_eq!(
            done(&got, from),
            done(&want, from),
            "koniec zapisu od klatki {from}"
        );
    }
    assert_eq!(got.last(), want.last());
}

/// CONTINUE po zapisie w grze (ETAP R29, bez wyroczni `# pc`): zapis, soft reset, intro, menu główne — wczytanie
/// z SRAM kończy się (`wSaveFileStatus` = 2) w tej samej klatce co w emulatorze (13 przerwań z zegara cykli), a gracz
/// wraca na mapę i pole z zapisu.
#[test]
fn wczytaj_bez_wyroczni() {
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    let csv = include_str!("golden/wczytaj.csv");
    let golden = TraceFile::parse(csv).unwrap();
    let script = Script::parse(include_str!("golden/wczytaj.wej")).unwrap();
    let port = Rc::new(HostPort::new());
    let mut gb = start_without_oracle(&data, &port, csv);
    gb.random_script = Some(RandomScript {
        values: golden.randoms.iter().map(|&(_, add, sub)| (add, sub)).collect(),
        next: 0,
        frames: golden.randoms.iter().map(|&(frame, _, _)| frame).collect(),
        interrupted: golden.random_interrupts.clone(),
    });
    let columns = ["wSaveFileStatus", "wCurMap", "wXCoord", "wYCoord", "#sGameData"];
    gb.start_trace(&columns);
    {
        let mut task = Task::new(async {
            let wynik = overworld_loop(&mut gb).await;
            rustred_core::home::init::soft_reset_loop(&mut gb, wynik).await
        });
        assert_eq!(task.step(), Step::Running);
        for buttons in script.recorded_inputs() {
            port.set_exact(buttons);
            assert_eq!(task.step(), Step::Running);
        }
    }
    let rows = gb.trace.unwrap().rows;
    let want = |name: &str| {
        let i = golden.columns.iter().position(|c| c == name).unwrap();
        golden.rows.iter().map(|r| r[i]).collect::<Vec<u32>>()
    };
    let got = |i: usize| rows.iter().map(|r| r[i].unwrap()).collect::<Vec<u32>>();
    // Klatka, od której `wSaveFileStatus` = 2 po soft resecie (zeruje go `Init`).
    let loaded = |v: &[u32]| (600..v.len()).find(|&k| v[k] == 2);
    assert_eq!(
        loaded(&got(0)),
        loaded(&want("wSaveFileStatus")),
        "koniec TryLoadSaveFile"
    );
    for (i, name) in columns.iter().enumerate().skip(1) {
        assert_eq!(got(i).last(), want(name).last(), "{name} na końcu");
    }
}

/// Przyciski launchera #2 „Zapisz grę” i #3 „Wczytaj grę” (ETAP R29): prośba `SaveGame` na mapie oddaje SRAM
/// z poprawną sumą kontrolną (plik przechodzi walidację), a `LoadGame` w innej grze wczytuje go i wchodzi na mapę
/// i pole z zapisu.
#[test]
fn przyciski_zapisz_i_wczytaj() {
    use rustred_core::engine::menus::save::validate_sav;
    use rustred_core::port::HostRequest;
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    let port = Rc::new(HostPort::new());
    let mut gb = start_without_oracle(&data, &port, include_str!("golden/zapis.csv"));
    let (map, x, y) = (gb.wram.cur_map, gb.wram.x_coord, gb.wram.y_coord);
    {
        let mut task = Task::new(overworld_loop(&mut gb));
        port.request(HostRequest::SaveGame);
        for _ in 0..40 {
            port.set_exact(0);
            assert_eq!(task.step(), Step::Running);
        }
    }
    let sram = port.take_saved_sram().expect("SaveGame oddaje SRAM");
    assert_eq!(sram, gb.sram);
    assert_eq!(validate_sav(&sram, data.maps.len()), Ok(()));

    let port = Rc::new(HostPort::new());
    let mut inna = Gb::after_init(port.clone(), data.clone(), DivModel::default());
    rustred_core::tools::init_new_game(&mut inna);
    place_player(&mut inna, "PalletTown", 5, 6).unwrap();
    {
        let mut task = Task::new(overworld_loop(&mut inna));
        port.load_sram(sram);
        port.request(HostRequest::LoadGame);
        for _ in 0..120 {
            port.set_exact(0);
            assert_eq!(task.step(), Step::Running);
        }
    }
    assert_eq!(inna.wram.save_file_status, 2);
    assert_eq!(
        (inna.wram.cur_map, inna.wram.x_coord, inna.wram.y_coord),
        (map, x, y)
    );
    assert_eq!(inna.wram.player_name, gb.wram.player_name);
}

/// Edytor save'ów #19 (ETAP R31), źródło „Gra na żywo”: `EditorRead` na mapie oddaje migawkę bez zmiany SRAM gry,
/// `EditorWrite` zapisuje pieniądze i drużynę z obrazu w WRAM i oddaje nową migawkę; zły obraz jest odrzucany.
#[test]
fn edytor_na_zywo() {
    use rustred_core::engine::menus::save::{
        S_MAIN_DATA, S_PARTY_DATA, W_MAIN_DATA_START, W_PARTY_DATA_START, sram_index,
    };
    use rustred_core::port::HostRequest;
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    let port = Rc::new(HostPort::new());
    let mut gb = start_without_oracle(&data, &port, include_str!("golden/zapis.csv"));
    let sram_gry = gb.sram.clone();
    let pieniadze = sram_index(S_MAIN_DATA + (0xD347 - W_MAIN_DATA_START));
    let poziom = sram_index(S_PARTY_DATA + (0xD16B + 33 - W_PARTY_DATA_START));
    let mut obraz;
    {
        let mut task = Task::new(overworld_loop(&mut gb));
        port.request(HostRequest::EditorRead);
        for _ in 0..3 {
            port.set_exact(0);
            assert_eq!(task.step(), Step::Running);
        }
        obraz = port.take_editor_snapshot().expect("EditorRead oddaje migawkę");
        obraz[pieniadze] = 0x99;
        obraz[poziom] = 42;
        port.editor_write(obraz.clone());
        port.request(HostRequest::EditorWrite);
        for _ in 0..3 {
            port.set_exact(0);
            assert_eq!(task.step(), Step::Running);
        }
        let po = port
            .take_editor_snapshot()
            .expect("EditorWrite oddaje nową migawkę");
        assert_eq!((po[pieniadze], po[poziom]), (0x99, 42));
        let mut zly = po;
        zly[sram_index(S_PARTY_DATA)] = 9; // wPartyCount
        port.editor_write(zly);
        port.request(HostRequest::EditorWrite);
        for _ in 0..3 {
            port.set_exact(0);
            assert_eq!(task.step(), Step::Running);
        }
    }
    assert_eq!((gb.wram.player_money[0], gb.r8(0xD16B + 33)), (0x99, 42));
    assert!(gb.wram.party_count <= 6);
    assert_eq!(gb.sram, sram_gry, "edytor nie zmienia SRAM gry");
    assert!(port.take_messages().iter().any(|m| m.contains("Odrzucono")));
}

/// Przedmioty ETAPU R39 w grze bez wyroczni: przyciski z nagrań `repel`, `pp_przedmioty` i `lina` dają ten sam stan co
/// emulator — torba, PP drużyny, licznik Repel, mapa i pozycja po Escape Rope.
#[test]
fn przedmioty_r39_bez_wyroczni() {
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    for (name, wej, csv) in [
        (
            "repel",
            include_str!("golden/repel.wej"),
            include_str!("golden/repel.csv"),
        ),
        (
            "pp_przedmioty",
            include_str!("golden/pp_przedmioty.wej"),
            include_str!("golden/pp_przedmioty.csv"),
        ),
        (
            "lina",
            include_str!("golden/lina.wej"),
            include_str!("golden/lina.csv"),
        ),
    ] {
        let script = Script::parse(wej).unwrap();
        let golden = TraceFile::parse(csv).unwrap();
        let port = Rc::new(HostPort::new());
        let mut gb = start_without_oracle(&data, &port, csv);
        // `poke wRepelRemainingSteps 3` w nagraniu `repel`.
        gb.trace_pokes = Some(
            script
                .recorded_pokes()
                .into_iter()
                .map(|(frame, target, value)| (frame, Gb::address_of(&target).unwrap(), value))
                .collect(),
        );
        gb.start_trace(&["wCurMap"]);
        let mut task = Task::new(overworld_loop(&mut gb));
        assert_eq!(task.step(), Step::Running);
        for pad in script.recorded_inputs() {
            port.set_exact(pad);
            assert_eq!(task.step(), Step::Running);
        }
        drop(task);
        let at = |column: &str| golden.columns.iter().position(|c| c == column).unwrap();
        for column in [
            "wNumBagItems",
            "#wBagItems:41",
            "#wPartyMons",
            "wRepelRemainingSteps",
            "wCurMap",
            "wXCoord",
            "wYCoord",
            "wStatusFlags6",
            "wIsInBattle",
        ] {
            let want = golden.rows.last().unwrap()[at(column)];
            assert_eq!(gb.read_column(column), Some(want), "{name}: {column}");
        }
    }
}

/// Karta trenera i TOWN MAP w grze bez wyroczni (ETAP R40): przyciski z nagrań `karta_trenera` i `town_map` dają
/// ten sam stan końcowy co w emulatorze (czas zdjęcia z tabeli, `UpdateSprites` listy bez przerwania); OAM pominięte —
/// NPC chodzą z losowością gry, nie z wartościami `Random` emulatora.
#[test]
fn karta_i_town_map_bez_wyroczni() {
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    for (name, wej, csv) in [
        (
            "karta_trenera",
            include_str!("golden/karta_trenera.wej"),
            include_str!("golden/karta_trenera.csv"),
        ),
        (
            "town_map",
            include_str!("golden/town_map.wej"),
            include_str!("golden/town_map.csv"),
        ),
    ] {
        let script = Script::parse(wej).unwrap();
        let golden = TraceFile::parse(csv).unwrap();
        let port = Rc::new(HostPort::new());
        let mut gb = start_without_oracle(&data, &port, csv);
        // `poke wObtainedBadges $A5` w nagraniu `karta_trenera`.
        gb.trace_pokes = Some(
            script
                .recorded_pokes()
                .into_iter()
                .map(|(frame, target, value)| (frame, Gb::address_of(&target).unwrap(), value))
                .collect(),
        );
        gb.start_trace(&["wCurMap"]);
        let mut task = Task::new(overworld_loop(&mut gb));
        assert_eq!(task.step(), Step::Running);
        for pad in script.recorded_inputs() {
            port.set_exact(pad);
            assert_eq!(task.step(), Step::Running);
        }
        drop(task);
        let at = |column: &str| golden.columns.iter().position(|c| c == column).unwrap();
        for column in [
            "wObtainedBadges",
            "#wBadgeNumberTile:20",
            "wTownMapSpriteBlinkingEnabled",
            "wUpdateSpritesEnabled",
            "hTileAnimations",
            "hJoy7",
            "wNumBagItems",
            "wCurMap",
            "#wTileMap",
            "#vChars2",
        ] {
            let want = golden.rows.last().unwrap()[at(column)];
            assert_eq!(gb.read_column(column), Some(want), "{name}: {column}");
        }
    }
}

/// Ruchy pola w grze bez wyroczni (ETAP R41): przyciski i poki z nagrań `ciecie`, `teleport`, `flash_dig`
/// i `sila_dziura` dają ten sam stan końcowy co emulator (mapa i pozycja, bloki po ścięciu, paleta jaskini, flagi
/// ruchów i warpów, obiekty po głazie w dziurze, ekran).
#[test]
fn ruchy_pola_bez_wyroczni() {
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    for (name, wej, csv) in [
        (
            "ciecie",
            include_str!("golden/ciecie.wej"),
            include_str!("golden/ciecie.csv"),
        ),
        (
            "teleport",
            include_str!("golden/teleport.wej"),
            include_str!("golden/teleport.csv"),
        ),
        (
            "flash_dig",
            include_str!("golden/flash_dig.wej"),
            include_str!("golden/flash_dig.csv"),
        ),
        (
            "sila_dziura",
            include_str!("golden/sila_dziura.wej"),
            include_str!("golden/sila_dziura.csv"),
        ),
    ] {
        let script = Script::parse(wej).unwrap();
        let golden = TraceFile::parse(csv).unwrap();
        let port = Rc::new(HostPort::new());
        let mut gb = start_without_oracle(&data, &port, csv);
        gb.trace_pokes = Some(
            script
                .recorded_pokes()
                .into_iter()
                .map(|(frame, target, value)| (frame, Gb::address_of(&target).unwrap(), value))
                .collect(),
        );
        gb.start_trace(&["wCurMap"]);
        let mut task = Task::new(overworld_loop(&mut gb));
        assert_eq!(task.step(), Step::Running);
        for pad in script.recorded_inputs() {
            port.set_exact(pad);
            assert_eq!(task.step(), Step::Running);
        }
        drop(task);
        let at = |column: &str| golden.columns.iter().position(|c| c == column).unwrap();
        for column in [
            "wCurMap",
            "wYCoord",
            "wXCoord",
            "wMapPalOffset",
            "wStatusFlags1",
            "wStatusFlags6",
            "wCutTile",
            "wWhichDungeonWarp",
            "#wOverworldMap",
            "#wToggleableObjectFlags:32",
            "#wEventFlags:320",
            "#wTileMap",
        ] {
            let want = golden.rows.last().unwrap()[at(column)];
            assert_eq!(gb.read_column(column), Some(want), "{name}: {column}");
        }
    }
}

/// Rower, Surf, lot i wędki w grze bez wyroczni (ETAP R42): przyciski i poki z nagrań `rower`, `surf`, `lot`
/// i `wedka` dają ten sam stan końcowy co emulator (mapa i pozycja, stan pieszo/rower/Surf, wynik wędki, flagi,
/// drużyna po walce, ekran).
#[test]
fn podroze_bez_wyroczni() {
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    for (name, wej, csv) in [
        (
            "rower",
            include_str!("golden/rower.wej"),
            include_str!("golden/rower.csv"),
        ),
        (
            "surf",
            include_str!("golden/surf.wej"),
            include_str!("golden/surf.csv"),
        ),
        (
            "lot",
            include_str!("golden/lot.wej"),
            include_str!("golden/lot.csv"),
        ),
        (
            "wedka",
            include_str!("golden/wedka.wej"),
            include_str!("golden/wedka.csv"),
        ),
    ] {
        let script = Script::parse(wej).unwrap();
        let golden = TraceFile::parse(csv).unwrap();
        let port = Rc::new(HostPort::new());
        let mut gb = start_without_oracle(&data, &port, csv);
        gb.trace_pokes = Some(
            script
                .recorded_pokes()
                .into_iter()
                .map(|(frame, target, value)| (frame, Gb::address_of(&target).unwrap(), value))
                .collect(),
        );
        gb.start_trace(&["wCurMap"]);
        let mut task = Task::new(overworld_loop(&mut gb));
        assert_eq!(task.step(), Step::Running);
        for pad in script.recorded_inputs() {
            port.set_exact(pad);
            assert_eq!(task.step(), Step::Running);
        }
        drop(task);
        let at = |column: &str| golden.columns.iter().position(|c| c == column).unwrap();
        for column in [
            "wCurMap",
            "wYCoord",
            "wXCoord",
            "wWalkBikeSurfState",
            "wRodResponse",
            "wStatusFlags6",
            "#wEventFlags:320",
            "#wTileMap",
        ] {
            let want = golden.rows.last().unwrap()[at(column)];
            assert_eq!(gb.read_column(column), Some(want), "{name}: {column}");
        }
    }
}

/// ETAP R43: przyciski i poki z nagrań `wymiana`, `winda`, `przelacznik`, `lawka` i `mapa_sciana` w grze bez
/// wyroczni dają ten sam stan końcowy co emulator (mapa i pozycja, gatunki, przezwiska i OT drużyny — DV i ID
/// otrzymanego Pokémona zależą od `Random`, flagi wymian i zdarzeń, warpy, bloki mapy, ekran).
#[test]
fn zdarzenia_map_bez_wyroczni() {
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    for (name, wej, csv) in [
        (
            "wymiana",
            include_str!("golden/wymiana.wej"),
            include_str!("golden/wymiana.csv"),
        ),
        (
            "winda",
            include_str!("golden/winda.wej"),
            include_str!("golden/winda.csv"),
        ),
        (
            "przelacznik",
            include_str!("golden/przelacznik.wej"),
            include_str!("golden/przelacznik.csv"),
        ),
        (
            "lawka",
            include_str!("golden/lawka.wej"),
            include_str!("golden/lawka.csv"),
        ),
        (
            "mapa_sciana",
            include_str!("golden/mapa_sciana.wej"),
            include_str!("golden/mapa_sciana.csv"),
        ),
    ] {
        let script = Script::parse(wej).unwrap();
        let golden = TraceFile::parse(csv).unwrap();
        let port = Rc::new(HostPort::new());
        let mut gb = start_without_oracle(&data, &port, csv);
        gb.trace_pokes = Some(
            script
                .recorded_pokes()
                .into_iter()
                .map(|(frame, target, value)| (frame, Gb::address_of(&target).unwrap(), value))
                .collect(),
        );
        gb.start_trace(&["wCurMap"]);
        let mut task = Task::new(overworld_loop(&mut gb));
        assert_eq!(task.step(), Step::Running);
        for pad in script.recorded_inputs() {
            port.set_exact(pad);
            assert_eq!(task.step(), Step::Running);
        }
        drop(task);
        let at = |column: &str| golden.columns.iter().position(|c| c == column).unwrap();
        for column in [
            "wCurMap",
            "wYCoord",
            "wXCoord",
            "#wPartySpecies:7",
            "#wPartyMonNicks",
            "#wPartyMonOT",
            "#wCompletedInGameTradeFlags:2",
            "#wEventFlags:320",
            "#wWarpEntries",
            "#wOverworldMap",
            "#wTileMap",
        ] {
            let want = golden.rows.last().unwrap()[at(column)];
            assert_eq!(gb.read_column(column), Some(want), "{name}: {column}");
        }
    }
}

/// ETAP R44: przyciski i poki z nagrań `pomocnik`, `lornetka`, `pokedex_tablica`, `strzalki`, `szkola` i `pc_billa`
/// w grze bez wyroczni — ten sam stan końcowy (mapa, pozycja, flagi zdarzeń, plecak, Pokédex, strzałki, ekran).
#[test]
fn pozostale_zdarzenia_map_bez_wyroczni() {
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    for (name, wej, csv) in [
        (
            "pomocnik",
            include_str!("golden/pomocnik.wej"),
            include_str!("golden/pomocnik.csv"),
        ),
        (
            "lornetka",
            include_str!("golden/lornetka.wej"),
            include_str!("golden/lornetka.csv"),
        ),
        (
            "pokedex_tablica",
            include_str!("golden/pokedex_tablica.wej"),
            include_str!("golden/pokedex_tablica.csv"),
        ),
        (
            "strzalki",
            include_str!("golden/strzalki.wej"),
            include_str!("golden/strzalki.csv"),
        ),
        (
            "szkola",
            include_str!("golden/szkola.wej"),
            include_str!("golden/szkola.csv"),
        ),
        (
            "pc_billa",
            include_str!("golden/pc_billa.wej"),
            include_str!("golden/pc_billa.csv"),
        ),
    ] {
        let script = Script::parse(wej).unwrap();
        let golden = TraceFile::parse(csv).unwrap();
        let port = Rc::new(HostPort::new());
        let mut gb = start_without_oracle(&data, &port, csv);
        gb.trace_pokes = Some(
            script
                .recorded_pokes()
                .into_iter()
                .map(|(frame, target, value)| (frame, Gb::address_of(&target).unwrap(), value))
                .collect(),
        );
        gb.start_trace(&["wCurMap"]);
        let mut task = Task::new(overworld_loop(&mut gb));
        assert_eq!(task.step(), Step::Running);
        for pad in script.recorded_inputs() {
            port.set_exact(pad);
            assert_eq!(task.step(), Step::Running);
        }
        drop(task);
        let at = |column: &str| golden.columns.iter().position(|c| c == column).unwrap();
        for column in [
            "wCurMap",
            "wYCoord",
            "wXCoord",
            "#wEventFlags:320",
            "#wBagItems:41",
            "#wPokedexSeen",
            "wViridianGymCurScript",
            "wMovementFlags",
            "#wTileMap",
        ] {
            let want = golden.rows.last().unwrap()[at(column)];
            assert_eq!(gb.read_column(column), Some(want), "{name}: {column}");
        }
    }
}

/// ETAP R44 bez nagrania: pomocnik Oaka przy pełnym plecaku (`OAKS_AIDE_BAG_FULL`, bez flagi), Cell Separator
/// w PC Billa (flaga), skamielina KABUTOPSA w okienku, tabliczka skamieliny w Fuchsia City (OMANYTE do widzianych),
/// nazwy miasta i lidera Viridian Gym z bajtami za napisem, pola strzałek.
#[test]
fn pozostale_zdarzenia_map_bez_nagrania() {
    use rustred_core::engine::events::hidden_events::{bills_house_pc, museum_fossils};
    use rustred_core::engine::events::oaks_aide::{OAKS_AIDE_BAG_FULL, gate_oaks_aide_text};
    use rustred_core::hw::{
        EVENT_BILL_SAID_USE_CELL_SEPARATOR, EVENT_GOT_DOME_FOSSIL, EVENT_GOT_HM05,
        EVENT_USED_CELL_SEPARATOR_ON_BILL, SPRITE_FACING_UP, sprite1,
    };
    use rustred_core::ram::{
        H_OAKS_AIDE_RESULT, W_BAG_ITEMS, W_GYM_CITY_NAME, W_GYM_LEADER_NAME, W_NUM_BAG_ITEMS,
    };
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    let nowa = |map: &str, x: u8, y: u8| {
        let port = Rc::new(HostPort::new());
        let mut gb = Gb::after_init(port.clone(), data.clone(), DivModel::default());
        place_player(&mut gb, map, x, y).unwrap();
        gb.wram.party_count = 1;
        gb.wram.set_spr1(sprite1::FACING_DIRECTION, SPRITE_FACING_UP);
        (gb, port)
    };
    // Pomocnik na Route 2: 19 gatunków złapanych, plecak pełny (20 różnych przedmiotów) — „no room”.
    let (mut gb, port) = nowa("Route2Gate", 1, 5);
    gb.wram.pokedex_owned = [0xFF; 19];
    gb.w8(W_NUM_BAG_ITEMS, 20);
    let bag: Vec<u8> = (1..=20).flat_map(|i| [i, 1]).chain([0xFF]).collect();
    gb.copy_bytes_to(W_BAG_ITEMS, &bag);
    do_konca_z_a(&port, 20_000, async {
        gate_oaks_aide_text(
            &mut gb,
            EVENT_GOT_HM05,
            10,
            0xC8,
            "_Route2GateOaksAideFlashExplanationText",
        )
        .await
        .unwrap();
    });
    assert_eq!(gb.r8(H_OAKS_AIDE_RESULT), OAKS_AIDE_BAG_FULL);
    assert!(!gb.wram.event(EVENT_GOT_HM05));
    assert_eq!(gb.r8(W_NUM_BAG_ITEMS), 20);
    // PC Billa po prośbie o Cell Separator.
    let (mut gb, port) = nowa("BillsHouse", 1, 5);
    gb.wram.set_event(EVENT_BILL_SAID_USE_CELL_SEPARATOR, true);
    do_konca_z_a(&port, 5000, async {
        bills_house_pc::bills_house_pc(&mut gb).await.unwrap();
    });
    assert!(gb.wram.event(EVENT_USED_CELL_SEPARATOR_ON_BILL));
    // Skamielina KABUTOPSA: okienko z obrazkiem (gatunek specjalny), po zamknięciu okno schowane.
    let (mut gb, port) = nowa("Museum1F", 2, 7);
    do_konca_z_a(&port, 5000, async {
        museum_fossils::kabutops_fossil(&mut gb).await.unwrap();
    });
    assert_eq!(gb.wram.cur_party_species, 0xB6);
    assert_eq!(gb.hram.wy, 0x90);
    // Tabliczka skamieliny po DOME FOSSIL: strona Pokédexu OMANYTE (nr 138) i flaga „widziany”.
    let (mut gb, port) = nowa("FuchsiaCity", 7, 8);
    gb.wram.set_event(EVENT_GOT_DOME_FOSSIL, true);
    do_konca_z_a(&port, 5000, async {
        rustred_core::scripts::fuchsia_city::fuchsia_city_text(&mut gb, "FuchsiaCityFossilSignText")
            .await
            .unwrap();
    });
    assert_ne!(gb.wram.pokedex_seen[137 / 8] & (1 << (137 % 8)), 0);
    // Nazwy z `LoadGymLeaderAndCityName`: `CopyData` czyta dalej niż napis.
    let (mut gb, _port) = nowa("ViridianGym", 16, 17);
    rustred_core::scripts::viridian_gym::load_gym_leader_and_city_name(
        &mut gb,
        "VIRIDIAN CITY@",
        "GIOVANNI@",
    );
    let city: Vec<u8> = (0..17).map(|i| gb.r8(W_GYM_CITY_NAME + i)).collect();
    let leader: Vec<u8> = (0..11).map(|i| gb.r8(W_GYM_LEADER_NAME + i)).collect();
    let text = &gb.data.text;
    assert_eq!(city, text.encode("VIRIDIAN CITY@GIO").unwrap());
    let mut want = text.encode("GIOVANNI@").unwrap();
    want.extend([0xAF, 0xEA]);
    assert_eq!(leader, want);
    // Pola strzałek: (19, 11) → 9 × w górę, poza strzałką $FF.
    gb.wram.y_coord = 11;
    gb.wram.x_coord = 19;
    assert!(rustred_core::scripts::viridian_gym::arrow_tile_movement(
        &mut gb,
        "ViridianGym"
    ));
    assert_eq!(gb.wram.simulated_joypad_states_index, 9); // DecodeRLEList: 9 + $FF, `dec a`
    assert_eq!(
        gb.wram.simulated_joypad_states[..10],
        [0x40; 9].iter().copied().chain([0xFF]).collect::<Vec<_>>()[..]
    );
    gb.wram.y_coord = 12;
    assert!(!rustred_core::scripts::viridian_gym::arrow_tile_movement(
        &mut gb,
        "ViridianGym"
    ));
}

/// Gra z przyciskiem A co 8 klatek (zamyka teksty) aż do końca zadania `future` (najwyżej `frames` klatek).
fn do_konca_z_a(port: &Rc<HostPort>, frames: u32, future: impl std::future::Future<Output = ()>) {
    let mut task = Task::new(async {
        future.await;
        Ok(())
    });
    for k in 0..frames {
        port.set_exact(if k % 8 < 2 { PAD_A } else { 0 });
        if task.step() != Step::Running {
            return;
        }
    }
    panic!("zadanie trwa ponad {frames} klatek");
}

/// Przedmioty ETAPU R39 bez nagrania: X ACCURACY, GUARD SPEC. i DIRE HIT tylko w walce (bity `wPlayerBattleStatus2`),
/// Repel, PP UP i COIN CASE nie w walce, Escape Rope nie poza lochem ani u Agathy, DIG (`wPseudoItemID`) nie zużywa
/// liny, lek bez drużyny, Poké Flute przy Snorlaxie na Route 12, MAX ELIXER, `POKé DOLL` tylko w dzikiej walce.
#[test]
fn przedmioty_r39_bez_nagrania() {
    use rustred_core::engine::items::item_effects::use_item_;
    use rustred_core::ram::{
        W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, W_BAG_ITEMS, W_CUR_ITEM, W_ESCAPED_FROM_BATTLE, W_IS_IN_BATTLE,
        W_NUM_BAG_ITEMS, W_PARTY_MON1_MOVES, W_PLAYER_BATTLE_STATUS2, W_PSEUDO_ITEM_ID,
        W_REPEL_REMAINING_STEPS,
    };
    let Some(data) = game_data() else { return };
    let data = Rc::new(data);
    let nowa = |map: &str, x: u8, y: u8, item: u8, quantity: u8| {
        let port = Rc::new(HostPort::new());
        let mut gb = Gb::after_init(port.clone(), data.clone(), DivModel::default());
        place_player(&mut gb, map, x, y).unwrap();
        gb.w8(W_NUM_BAG_ITEMS, 1);
        gb.copy_bytes_to(W_BAG_ITEMS, &[item, quantity, 0xFF]);
        gb.wram.party_count = 1;
        gb.w8(W_CUR_ITEM, item);
        (gb, port)
    };
    let uzyj = |gb: &mut Gb, port: &Rc<HostPort>| {
        do_konca_z_a(port, 3000, async {
            use_item_(gb).await.unwrap();
        });
        (gb.r8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN), gb.r8(W_NUM_BAG_ITEMS))
    };
    // X ACCURACY ($2E), GUARD SPEC. ($37), DIRE HIT ($3A): poza walką bez skutku, w walce bit i zużycie.
    for (item, bit) in [(0x2E, 0), (0x37, 1), (0x3A, 2)] {
        let (mut gb, port) = nowa("PalletTown", 5, 6, item, 1);
        assert_eq!(uzyj(&mut gb, &port), (0, 1), "{item:02X} poza walką");
        let (mut gb, port) = nowa("PalletTown", 5, 6, item, 1);
        gb.w8(W_IS_IN_BATTLE, 1);
        assert_eq!(uzyj(&mut gb, &port), (1, 0), "{item:02X} w walce");
        assert_eq!(gb.r8(W_PLAYER_BATTLE_STATUS2), 1 << bit);
    }
    // REPEL, PP UP, COIN CASE w walce — „This isn't the time…”.
    for item in [0x1E, 0x4F, 0x45] {
        let (mut gb, port) = nowa("PalletTown", 5, 6, item, 1);
        gb.w8(W_IS_IN_BATTLE, 1);
        assert_eq!(uzyj(&mut gb, &port), (0, 1), "{item:02X} w walce");
        assert_eq!(gb.r8(W_REPEL_REMAINING_STEPS), 0);
    }
    // SUPER REPEL i MAX REPEL poza walką.
    for (item, steps) in [(0x38, 200), (0x39, 250)] {
        let (mut gb, port) = nowa("PalletTown", 5, 6, item, 1);
        assert_eq!(uzyj(&mut gb, &port), (1, 0));
        assert_eq!(gb.r8(W_REPEL_REMAINING_STEPS), steps);
    }
    // POKé DOLL tylko w dzikiej walce.
    let (mut gb, port) = nowa("PalletTown", 5, 6, 0x33, 1);
    gb.w8(W_IS_IN_BATTLE, 2);
    assert_eq!(uzyj(&mut gb, &port), (0, 1));
    assert_eq!(gb.r8(W_ESCAPED_FROM_BATTLE), 0);
    // ESCAPE ROPE na mapie zewnętrznej i u Agathy — bez skutku; DIG w lesie — warp bez zużycia liny.
    let (mut gb, port) = nowa("PalletTown", 5, 6, 0x1D, 1);
    assert_eq!(uzyj(&mut gb, &port), (0, 1));
    let (mut gb, port) = nowa("AgathasRoom", 5, 5, 0x1D, 1);
    assert_eq!(uzyj(&mut gb, &port), (0, 1));
    let (mut gb, port) = nowa("ViridianForest", 15, 47, 0x1D, 1);
    gb.w8(W_PSEUDO_ITEM_ID, 0x1D);
    assert_eq!(uzyj(&mut gb, &port), (1, 1));
    assert_eq!(
        gb.wram.status_flags6 & 0b0100_1000,
        0b0100_1000,
        "BIT_FLY_WARP i BIT_ESCAPE_WARP"
    );
    // Lek bez drużyny: „You don't have any #MON!”, przedmiot zostaje.
    let (mut gb, port) = nowa("PalletTown", 5, 6, 0x14, 1);
    gb.wram.party_count = 0;
    assert_eq!(uzyj(&mut gb, &port), (0, 1));
    // Poké Flute obok Snorlaxa na Route 12: EVENT_FIGHT_ROUTE12_SNORLAX; daleko od niego nic.
    let (mut gb, port) = nowa("Route12", 10, 61, 0x49, 1);
    uzyj(&mut gb, &port);
    assert!(gb.wram.event(0x48E));
    let (mut gb, port) = nowa("Route12", 10, 50, 0x49, 1);
    uzyj(&mut gb, &port);
    assert!(!gb.wram.event(0x48E));
    // MAX ELIXER: wszystkie ruchy do maksimum (SCRATCH 35, GROWL 40 + 3 PP Up po 7 = 61).
    let (mut gb, port) = nowa("PalletTown", 5, 6, 0x53, 1);
    gb.copy_bytes_to(W_PARTY_MON1_MOVES, &[10, 45, 0, 0]);
    gb.copy_bytes_to(W_PARTY_MON1_MOVES + 21, &[3, 0xC0 | 2, 0, 0]);
    gb.copy_bytes_to(rustred_core::ram::W_PARTY_SPECIES, &[0xB0, 0xFF]);
    assert_eq!(uzyj(&mut gb, &port), (1, 0));
    assert_eq!(gb.r8(W_PARTY_MON1_MOVES + 21), 35);
    assert_eq!(gb.r8(W_PARTY_MON1_MOVES + 22), 0xC0 + 61);
}
