//! `RustRed` bez okna: render mapy do PNG i pomiary wydajności.
//!
//! ```text
//! rustred-headless render --map PalletTown --x 5 --y 6 --out zrzuty/pallet.png [--scale 2] [--pokered DIR]
//! rustred-headless pomiar [--klatki 1200] [--pokered DIR]
//! rustred-headless intro --klatki 300 --out zrzuty/intro.png [--scale 2] [--skrypt X.wej] [--pokered DIR]
//! ```
//!
//! `--skrypt`: przyciski klatka po klatce ze skryptu golden trace'u od włączenia konsoli (`start wlaczenie`).
//!
//! Katalog pokered: `--pokered`, potem zmienna `POKERED_DIR`, potem `pokered/` w bieżącym katalogu, obok programu
//! i w katalogach nad nim. Program niczego nie pobiera
//! i nie łączy się z siecią; zapisuje tylko plik wskazany w `--out`.

#![forbid(unsafe_code)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;
use std::time::Instant;

use rustred_asm::fs::PokeredDir;
use rustred_asm::loader::load_game_data;
use rustred_asm::text::sanitize;
use rustred_core::exec::{Step, Task};
use rustred_core::home::overworld::overworld_loop;
use rustred_core::hw::{PAD_DOWN, PAD_LEFT, PAD_RIGHT, PAD_UP};
use rustred_core::mem::{DivModel, Gb};
use rustred_core::port::HostPort;
use rustred_core::render::{Frame, SCREEN_HEIGHT_PX, SCREEN_WIDTH_PX, render};
use rustred_core::tools::{init_new_game, place_player};

/// Odcienie DMG 0–3 jako szarości PNG (te same co w PNG z pokered: biały, jasnoszary, ciemnoszary, czarny).
const GRAYS: [u8; 4] = [255, 170, 85, 0];

/// Opcje z wiersza poleceń.
#[derive(Debug, Default)]
struct Options {
    /// Polecenie: `render`, `pomiar` albo `intro`.
    command: String,
    /// Etykieta mapy.
    map: String,
    /// Pozycja X w krokach.
    x: u8,
    /// Pozycja Y w krokach.
    y: u8,
    /// Plik wyjściowy PNG.
    out: Option<PathBuf>,
    /// Powiększenie PNG (1–8).
    scale: u8,
    /// Liczba klatek pomiaru.
    frames: u32,
    /// Katalog pokered.
    pokered: Option<PathBuf>,
    /// Skrypt `.wej` z przyciskami dla `intro`.
    script: Option<PathBuf>,
}

/// Największy skrypt `.wej` (golden trace'y mają kilka KiB).
const SCRIPT_LIMIT: u64 = 1024 * 1024;

/// Czyta argumenty; zwraca opis błędu dla użytkownika.
fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        map: "PalletTown".into(),
        x: 5,
        y: 6,
        scale: 1,
        frames: 1200,
        ..Options::default()
    };
    let mut iter = args.iter();
    options.command = iter
        .next()
        .cloned()
        .ok_or("brak polecenia (render, pomiar albo intro)")?;
    while let Some(flag) = iter.next() {
        let mut value = || {
            iter.next()
                .ok_or_else(|| format!("{} wymaga wartości", sanitize(flag)))
        };
        let number = |text: &str| {
            text.parse::<u32>()
                .map_err(|_| format!("{} to nie liczba", sanitize(text)))
        };
        match flag.as_str() {
            "--map" => options.map.clone_from(value()?),
            "--x" => options.x = u8::try_from(number(value()?)?).map_err(|_| "--x poza zakresem 0–255")?,
            "--y" => options.y = u8::try_from(number(value()?)?).map_err(|_| "--y poza zakresem 0–255")?,
            "--out" => options.out = Some(PathBuf::from(value()?)),
            "--scale" => {
                let scale = number(value()?)?;
                options.scale = u8::try_from(scale)
                    .ok()
                    .filter(|s| (1..=8).contains(s))
                    .ok_or("--scale 1–8")?;
            }
            "--klatki" => options.frames = number(value()?)?.clamp(1, 1_000_000),
            "--pokered" => options.pokered = Some(PathBuf::from(value()?)),
            "--skrypt" => options.script = Some(PathBuf::from(value()?)),
            other => return Err(format!("nieznana opcja {}", sanitize(other))),
        }
    }
    Ok(options)
}

/// Katalog pokered: `--pokered`, `POKERED_DIR`, potem szukanie jak w [`rustred_asm::fs::find_pokered_dir`].
fn pokered_path(options: &Options) -> PathBuf {
    rustred_asm::fs::find_pokered_dir(
        options
            .pokered
            .clone()
            .or_else(|| std::env::var_os("POKERED_DIR").map(PathBuf::from)),
    )
}

/// Zapisuje klatkę jako PNG w skali szarości z powiększeniem `scale`.
fn write_png(frame: &Frame, path: &Path, scale: u8) -> Result<(), String> {
    let scale = usize::from(scale);
    let (width, height) = (SCREEN_WIDTH_PX * scale, SCREEN_HEIGHT_PX * scale);
    let mut data = Vec::with_capacity(width * height);
    for y in 0..height {
        for x in 0..width {
            let shade = frame.shade(x / scale, y / scale).unwrap_or(0);
            data.push(GRAYS.get(usize::from(shade)).copied().unwrap_or(0));
        }
    }
    let w = u32::try_from(width).map_err(|_| "za duży obraz")?;
    let h = u32::try_from(height).map_err(|_| "za duży obraz")?;
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, w, h);
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer.write_image_data(&data).map_err(|e| e.to_string())?;
    }
    write_atomic(path, &bytes)
}

/// Zapis atomowy z uprawnieniami 0600: nowy plik tymczasowy w tym samym katalogu (`create_new` — nie podąża za
/// podłożonym symlinkiem), potem `rename` na miejsce docelowe (CWE-377, CWE-59, CWE-732).
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = path
        .file_name()
        .ok_or("zła ścieżka wyjścia")?
        .to_string_lossy()
        .into_owned();
    let temp = dir.join(format!(".{name}.tmp"));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options
        .open(&temp)
        .map_err(|e| format!("nie można utworzyć pliku: {e}"))?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    if let Err(e) = written.and_then(|()| std::fs::rename(&temp, path)) {
        let _ = std::fs::remove_file(&temp);
        return Err(format!("nie można zapisać pliku: {e}"));
    }
    Ok(())
}

/// Ile klatek pętli wykonać przed zrzutem: NPC potrzebują dwóch iteracji `OverworldLoop` (inicjalizacja, potem
/// obraz), a OAM trafia do LCD w kolejnym VBlank; 40 klatek wystarcza z zapasem.
const RENDER_WARMUP_FRAMES: u32 = 40;

/// Wczytuje dane i stawia gracza na mapie; zwraca stan i czas wczytania danych.
fn prepare(options: &Options) -> Result<(Gb, std::time::Duration), String> {
    let start = Instant::now();
    let dir = PokeredDir::open(&pokered_path(options)).map_err(|e| e.to_string())?;
    let data = load_game_data(&dir).map_err(|e| e.to_string())?;
    let elapsed = start.elapsed();
    let mut gb = Gb::after_init(Rc::new(HostPort::new()), Rc::new(data), DivModel::default());
    init_new_game(&mut gb);
    place_player(&mut gb, &options.map, options.x, options.y).map_err(|e| e.to_string())?;
    Ok((gb, elapsed))
}

/// Polecenie `render`: kilka klatek `OverworldLoop` (OAM z graczem po pierwszym VBlank), potem obraz LCD.
fn render_map(options: &Options, out: &mut impl Write) -> Result<(), String> {
    let path = options.out.clone().ok_or("render wymaga --out PLIK.png")?;
    let (mut gb, _) = prepare(options)?;
    let port = gb.port.clone();
    port.set_lcd_enabled(true);
    {
        let mut task = Task::new(overworld_loop(&mut gb));
        for _ in 0..RENDER_WARMUP_FRAMES {
            if task.step() != Step::Running {
                return Err("zadanie skończyło się przedwcześnie".into());
            }
        }
    }
    let frame = port.take_frame().ok_or("brak klatki z VBlank")?;
    write_png(&frame, &path, options.scale)?;
    writeln!(
        out,
        "zapisano {} ({} ({}, {}))",
        sanitize(&path.display().to_string()),
        options.map,
        options.x,
        options.y
    )
    .map_err(|e| e.to_string())
}

/// Statystyki czasów w milisekundach: średnia, mediana, p95, maksimum.
fn stats(mut values: Vec<f64>) -> String {
    values.sort_by(f64::total_cmp);
    let n = values.len().max(1);
    let mean = values.iter().sum::<f64>() / f64::from(u32::try_from(n).unwrap_or(u32::MAX));
    let at = |q: usize| {
        values
            .get((n * q / 100).min(n.saturating_sub(1)))
            .copied()
            .unwrap_or(0.0)
    };
    format!(
        "śr {mean:.4} ms, mediana {:.4} ms, p95 {:.4} ms, max {:.4} ms",
        at(50),
        at(95),
        values.last().unwrap_or(&0.0)
    )
}

/// Polecenie `pomiar`: czas wczytania danych, logiki klatki `OverworldLoop` (gracz chodzi w kółko) i renderu LCD.
fn measure(options: &Options, out: &mut impl Write) -> Result<(), String> {
    let (gb, load) = prepare(options)?;
    let frames = options.frames;
    let mut logic = Vec::new();
    let mut render_times = Vec::new();
    let mut gb = gb;
    let port = gb.port.clone();
    {
        let mut task = Task::new(overworld_loop(&mut gb));
        // Kwadrat: po 64 klatki w prawo, w dół, w lewo, w górę (z kolizjami, jeśli są na drodze).
        let pattern = [PAD_RIGHT, PAD_DOWN, PAD_LEFT, PAD_UP];
        for frame in 0..frames {
            port.set_exact(
                pattern
                    .get(usize::try_from((frame / 64) % 4).unwrap_or(0))
                    .copied()
                    .unwrap_or(0),
            );
            let start = Instant::now();
            if task.step() != Step::Running {
                return Err("zadanie skończyło się przedwcześnie".into());
            }
            logic.push(start.elapsed().as_secs_f64() * 1000.0);
        }
    }
    for _ in 0..frames {
        let start = Instant::now();
        let frame = render(&gb);
        render_times.push(start.elapsed().as_secs_f64() * 1000.0);
        std::hint::black_box(frame);
    }
    let text = format!(
        "wczytanie pokered (stałe, palety, {} map, {} tilesetów): {:.1} ms\nlogika klatki (OverworldLoop, chodzenie): {}\nrender LCD 160×144 (tło + sprite'y): {}\n",
        gb.data.maps.len(),
        gb.data.tilesets.len(),
        load.as_secs_f64() * 1000.0,
        stats(logic),
        stats(render_times)
    );
    out.write_all(text.as_bytes()).map_err(|e| e.to_string())
}

/// Polecenie `intro`: włączenie konsoli (`Init`) z przyciskami ze skryptu `--skrypt` (albo bez) i obraz LCD po
/// `--klatki` klatkach.
fn render_intro(options: &Options, out: &mut impl Write) -> Result<(), String> {
    let path = options.out.as_ref().ok_or("brak --out")?;
    let dir = PokeredDir::open(&pokered_path(options)).map_err(|e| e.to_string())?;
    let data = load_game_data(&dir).map_err(|e| e.to_string())?;
    let port = Rc::new(HostPort::new());
    port.set_lcd_enabled(true);
    let mut gb = Gb::after_init(Rc::clone(&port), Rc::new(data), DivModel::default());
    let inputs = match &options.script {
        Some(file) => {
            let bytes = rustred_asm::fs::read_regular_file(file, SCRIPT_LIMIT).map_err(|e| e.to_string())?;
            let text = String::from_utf8(bytes).map_err(|_| "skrypt nie jest w UTF-8")?;
            let script = rustred_core::golden::Script::parse(&text).map_err(|e| e.to_string())?;
            if !script.power_on() {
                return Err("skrypt musi zaczynać się od `start wlaczenie`".into());
            }
            script.recorded_inputs()
        }
        None => Vec::new(),
    };
    let mut last = None;
    {
        let mut task = Task::new(rustred_core::home::init::init(&mut gb));
        for frame in 0..options.frames {
            port.set_exact(
                usize::try_from(frame)
                    .ok()
                    .and_then(|f| inputs.get(f))
                    .copied()
                    .unwrap_or(0),
            );
            if task.step() != Step::Running {
                break;
            }
            if let Some(frame) = port.take_frame() {
                last = Some(frame);
            }
        }
    }
    let frame = last.ok_or("brak klatki obrazu")?;
    write_png(&frame, path, options.scale)?;
    writeln!(out, "zapisano {} (klatka {})", path.display(), options.frames).map_err(|e| e.to_string())
}

/// Uruchamia polecenie i zwraca kod wyjścia; błędy trafiają na stderr (oczyszczone ze znaków sterujących).
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut stdout = std::io::stdout().lock();
    let result = parse_args(&args).and_then(|options| match options.command.as_str() {
        "render" => render_map(&options, &mut stdout),
        "pomiar" => measure(&options, &mut stdout),
        "intro" => render_intro(&options, &mut stdout),
        other => Err(format!(
            "nieznane polecenie {} (render, pomiar albo intro)",
            sanitize(other)
        )),
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            let _ = writeln!(std::io::stderr().lock(), "błąd: {}", sanitize(&message));
            ExitCode::FAILURE
        }
    }
}
