//! Wspólne operacje na plikach w katalogu danych użytkownika (ETAP R30): zapis atomowy `.sav` i ustawień; od ETAPU
//! R34 zapis nowego pliku bez nadpisywania ([`zapisz_atomowo_nowy`]).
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

/// Błąd [`zapisz_atomowo_nowy`].
#[derive(Debug)]
pub enum BladNowego {
    /// Cel już istnieje (plik, katalog albo dowiązanie) — nic nie zostało zmienione.
    Istnieje,
    /// Inny błąd wejścia-wyjścia (opis).
    Inny(String),
}

/// Zapisuje **nowy** plik atomowo i bez nadpisywania: jak [`zapisz_atomowo`], ale zamiast `rename` (który zastępuje
/// istniejący cel) twarde dowiązanie pliku tymczasowego pod nazwę celu — system odmawia, gdy cel istnieje; potem
/// plik tymczasowy jest usuwany.
///
/// # Errors
/// [`BladNowego::Istnieje`], gdy cel już jest; [`BladNowego::Inny`] przy innym błędzie (plik tymczasowy usunięty).
pub fn zapisz_atomowo_nowy(sciezka: &Path, dane: &[u8]) -> Result<(), BladNowego> {
    let katalog = sciezka
        .parent()
        .ok_or(BladNowego::Inny("brak katalogu pliku".into()))?;
    let nazwa = sciezka
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or(BladNowego::Inny("zła nazwa pliku".into()))?;
    utworz_katalog(katalog).map_err(BladNowego::Inny)?;
    if std::fs::symlink_metadata(sciezka).is_ok() {
        return Err(BladNowego::Istnieje);
    }
    let tymczasowy = katalog.join(format!(".{nazwa}.tmp"));
    let wynik = (|| {
        let mut plik = otworz_nowy(&tymczasowy).map_err(BladNowego::Inny)?;
        plik.write_all(dane)
            .map_err(|e| BladNowego::Inny(e.to_string()))?;
        plik.sync_all().map_err(|e| BladNowego::Inny(e.to_string()))?;
        drop(plik);
        std::fs::hard_link(&tymczasowy, sciezka).map_err(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                BladNowego::Istnieje
            } else {
                BladNowego::Inny(e.to_string())
            }
        })
    })();
    let _ = std::fs::remove_file(&tymczasowy);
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
