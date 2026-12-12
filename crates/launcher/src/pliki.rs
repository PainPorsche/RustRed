//! Wspólne operacje na plikach w katalogu danych użytkownika (ETAP R30): zapis atomowy `.sav` i ustawień.
//!
//! Plik tymczasowy w tym samym katalogu (uprawnienia 0600), `sync_all`, potem `rename` — przerwany zapis nie
//! niszczy poprzedniego pliku; katalog tworzony z prawami 0700.

use std::io::Write as _;
use std::path::Path;

/// Zapisuje plik atomowo: katalog (0700), plik tymczasowy 0600 obok celu, `sync_all`, `rename` na cel.
///
/// # Errors
/// Opis błędu wejścia-wyjścia; plik tymczasowy jest wtedy usuwany.
pub fn zapisz_atomowo(sciezka: &Path, dane: &[u8]) -> Result<(), String> {
    let katalog = sciezka.parent().ok_or("brak katalogu pliku")?;
    let nazwa = sciezka
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("zła nazwa pliku")?;
    utworz_katalog(katalog)?;
    let tymczasowy = katalog.join(format!(".{nazwa}.tmp"));
    let wynik = (|| {
        let mut plik = otworz_nowy(&tymczasowy)?;
        plik.write_all(dane).map_err(|e| e.to_string())?;
        plik.sync_all().map_err(|e| e.to_string())?;
        drop(plik);
        std::fs::rename(&tymczasowy, sciezka).map_err(|e| e.to_string())
    })();
    if wynik.is_err() {
        let _ = std::fs::remove_file(&tymczasowy);
    }
    wynik
}

/// Tworzy katalog (z rodzicami); na Uniksie z prawami 0700.
fn utworz_katalog(katalog: &Path) -> Result<(), String> {
    let mut budowniczy = std::fs::DirBuilder::new();
    budowniczy.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        budowniczy.mode(0o700);
    }
    budowniczy.create(katalog).map_err(|e| e.to_string())
}

/// Otwiera plik tymczasowy do zapisu od zera; na Uniksie z prawami 0600 (stary plik tymczasowy jest zastępowany).
fn otworz_nowy(sciezka: &Path) -> Result<std::fs::File, String> {
    let _ = std::fs::remove_file(sciezka);
    let mut opcje = std::fs::OpenOptions::new();
    opcje.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opcje.mode(0o600);
    }
    opcje.open(sciezka).map_err(|e| e.to_string())
}
