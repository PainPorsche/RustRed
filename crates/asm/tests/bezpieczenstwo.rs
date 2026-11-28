//! Testy regresji bezpieczeństwa — po jednym na zagrożenie z modelu (`docs/bezpieczenstwo/model-zagrozen.md`)
//! i na znaleziska PY-1, PY-2 w PyRed. Pracują wyłącznie w katalogach tymczasowych.

// Kod testowy: przerwanie testu przez unwrap/panic to oczekiwany sposób zgłoszenia błędu.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]

use std::time::{Duration, Instant};

use rustred_asm::consts::Constants;
use rustred_asm::error::ErrorKind;
#[cfg(unix)]
use rustred_asm::fs::read_regular_file;
use rustred_asm::fs::{FileKind, PokeredDir};

#[test]
fn py1_zlosliwe_wyrazenie_w_pliku_stalych_nie_zawiesza_programu() {
    // W PyRed `DEF X EQU 9**9**9**9` w constants/hardware.inc zawieszało import (eval).
    let start = Instant::now();
    let mut c = Constants::new();
    c.read("DEF X EQU 9**9**9**9\nDEF Y EQU 1<<10**10\nDEF Z EQU 1\n")
        .unwrap();
    assert_eq!(c.get("X"), None);
    assert_eq!(c.get("Y"), None);
    assert_eq!(c.get("Z"), Some(1));
    assert!(start.elapsed() < Duration::from_millis(100));
}

#[cfg(unix)]
#[test]
fn py2_fifo_jest_odrzucane_bez_zawieszenia() {
    // W PyRed SavFile.load na FIFO bez pisarza zawieszało program (open() blokuje).
    let dir = tempfile::tempdir().unwrap();
    let fifo = dir.path().join("zapis.sav");
    let status = std::process::Command::new("mkfifo").arg(&fifo).status().unwrap();
    assert!(status.success());
    let start = Instant::now();
    assert_eq!(
        read_regular_file(&fifo, 32 * 1024).unwrap_err().kind,
        ErrorKind::NotRegularFile
    );
    assert!(start.elapsed() < Duration::from_secs(1));
}

#[cfg(unix)]
#[test]
fn urzadzenie_dev_zero_jest_odrzucane() {
    let start = Instant::now();
    let error = read_regular_file(std::path::Path::new("/dev/zero"), 32 * 1024).unwrap_err();
    assert_eq!(error.kind, ErrorKind::NotRegularFile);
    assert!(start.elapsed() < Duration::from_secs(1));
}

#[cfg(unix)]
#[test]
fn symlink_poza_katalog_pokered_jest_odrzucany() {
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("tajne.asm"), "DEF X EQU 1").unwrap();
    let root = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(outside.path().join("tajne.asm"), root.path().join("link.asm")).unwrap();
    std::os::unix::fs::symlink(outside.path(), root.path().join("katalog")).unwrap();
    let pokered = PokeredDir::open(root.path()).unwrap();
    assert_eq!(
        pokered.read("link.asm", FileKind::Asm).unwrap_err().kind,
        ErrorKind::OutsideRoot
    );
    assert_eq!(
        pokered.read("katalog/tajne.asm", FileKind::Asm).unwrap_err().kind,
        ErrorKind::OutsideRoot
    );
}

#[test]
fn sciezka_z_kropkami_jest_odrzucana() {
    let root = tempfile::tempdir().unwrap();
    let pokered = PokeredDir::open(root.path()).unwrap();
    for path in ["../x.asm", "data/../../x.asm"] {
        assert_eq!(
            pokered.read(path, FileKind::Asm).unwrap_err().kind,
            ErrorKind::BadRelativePath
        );
    }
}

#[test]
fn za_duzy_plik_jest_odrzucany_przed_odczytem() {
    let root = tempfile::tempdir().unwrap();
    let file = std::fs::File::create(root.path().join("duzy.asm")).unwrap();
    file.set_len(FileKind::Asm.limit() + 1).unwrap(); // plik rzadki — nie zajmuje miejsca
    let pokered = PokeredDir::open(root.path()).unwrap();
    let error = pokered.read("duzy.asm", FileKind::Asm).unwrap_err();
    assert!(matches!(error.kind, ErrorKind::TooLarge { .. }));
}

#[test]
fn plik_nie_utf8_to_czytelny_blad() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("zly.asm"), [0xFF, 0xFE, 0x00]).unwrap();
    let pokered = PokeredDir::open(root.path()).unwrap();
    assert_eq!(
        pokered.read_text("zly.asm", FileKind::Asm).unwrap_err().kind,
        ErrorKind::NotUtf8
    );
}

#[test]
fn komunikat_bledu_nie_przenosi_znakow_sterujacych() {
    let root = tempfile::tempdir().unwrap();
    let pokered = PokeredDir::open(root.path()).unwrap();
    let error = pokered.read("nie\u{1b}[2Jma.asm", FileKind::Asm).unwrap_err();
    assert!(!error.to_string().contains('\u{1b}'));
}
