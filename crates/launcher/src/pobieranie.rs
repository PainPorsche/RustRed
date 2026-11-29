//! „Pobierz dane gry” (D61): jedno pobranie HTTPS archiwum pret/pokered dla przypiętego commita, na wyraźne
//! kliknięcie, z weryfikacją SHA-256 każdego pliku i bezpiecznym rozpakowaniem do katalogu danych użytkownika.
//!
//! Granica zaufania: archiwum z sieci to dane niezaufane. Zapisywane są tylko pliki z wbudowanej listy
//! (`pokered_sha256.txt`, wygenerowanej z pokered `3c81434`) o zgodnym skrócie; ścieżki z `..`, bezwzględne,
//! dowiązania i inne typy wpisów przerywają pobieranie. Najpierw katalog tymczasowy, na miejsce trafia dopiero
//! komplet sprawdzonych plików (zmiana nazwy). Bez powłoki i procesów potomnych.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};
use std::time::Duration;

use sha2::{Digest, Sha256};

/// Jedyny adres, z którego program pobiera dane: archiwum pret/pokered na commicie `3c81434` (`codeload.github.com`,
/// bez przekierowań).
const URL: &str = "https://codeload.github.com/pret/pokered/tar.gz/3c814341c81307b3193a9ea890ff3a197b09b4e3";
/// Skróty SHA-256 wszystkich plików pokered na przypiętym commicie: linie `skrót ścieżka`.
const LISTA: &str = include_str!("pokered_sha256.txt");
/// Najwięcej bajtów archiwum (spakowanego) z sieci.
const MAX_ARCHIWUM: u64 = 64 * 1024 * 1024;
/// Najwięcej bajtów jednego pliku po rozpakowaniu.
const MAX_PLIK: u64 = 16 * 1024 * 1024;
/// Najwięcej bajtów wszystkich plików po rozpakowaniu.
const MAX_RAZEM: u64 = 256 * 1024 * 1024;
/// Najwięcej wpisów w archiwum.
const MAX_WPISOW: usize = 10_000;
/// Czas na nawiązanie połączenia.
const CZAS_POLACZENIA: Duration = Duration::from_secs(20);
/// Czas na całe pobieranie.
const CZAS_CALOSCI: Duration = Duration::from_mins(15);

/// Etap pobierania (wartość [`Postep::etap`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Etap {
    /// Pobieranie i sprawdzanie plików.
    Trwa,
    /// Dane na miejscu.
    Gotowe,
    /// Błąd — opis w [`Postep::blad`].
    Blad,
}

/// Stan pobierania wspólny z oknem.
#[derive(Debug, Default)]
pub struct Postep {
    /// Pobrane bajty archiwum.
    pub pobrane: AtomicU64,
    /// [`Etap`] jako liczba (0 = trwa, 1 = gotowe, 2 = błąd).
    etap: AtomicU8,
    /// Opis błędu.
    pub blad: Mutex<Option<String>>,
}

impl Postep {
    /// Bieżący etap.
    pub fn etap(&self) -> Etap {
        match self.etap.load(Ordering::Relaxed) {
            0 => Etap::Trwa,
            1 => Etap::Gotowe,
            _ => Etap::Blad,
        }
    }

    /// Ustawia wynik pobierania.
    fn zakoncz(&self, wynik: Result<(), String>) {
        match wynik {
            Ok(()) => self.etap.store(1, Ordering::Relaxed),
            Err(blad) => {
                if let Ok(mut b) = self.blad.lock() {
                    *b = Some(blad);
                }
                self.etap.store(2, Ordering::Relaxed);
            }
        }
    }
}

/// Docelowy katalog pobranych danych: `pokered/` w katalogu danych użytkownika.
pub fn katalog_docelowy() -> Option<PathBuf> {
    rustred_asm::fs::user_data_dir().map(|d| d.join("pokered"))
}

/// Pobiera dane w osobnym wątku; postęp i wynik w zwróconym [`Postep`]. `odswiez` budzi okno.
pub fn uruchom(odswiez: impl Fn() + Send + 'static) -> std::sync::Arc<Postep> {
    let postep = std::sync::Arc::new(Postep::default());
    let w = std::sync::Arc::clone(&postep);
    let watek = std::thread::Builder::new()
        .name("rustred-pobieranie".into())
        .spawn(move || {
            let wynik = katalog_docelowy()
                .ok_or_else(|| "nie da się ustalić katalogu danych użytkownika".to_owned())
                .and_then(|cel| pobierz(&cel, &w, &odswiez));
            w.zakoncz(wynik);
            odswiez();
        });
    if watek.is_err() {
        postep.zakoncz(Err("nie udało się uruchomić wątku pobierania".into()));
    }
    postep
}

/// Lista skrótów: ścieżka → skrót (hex).
fn lista() -> HashMap<&'static str, &'static str> {
    LISTA
        .lines()
        .filter_map(|l| l.split_once(' '))
        .map(|(skrot, sciezka)| (sciezka, skrot))
        .collect()
}

/// Pobiera, sprawdza i instaluje dane w `cel`.
fn pobierz(cel: &Path, postep: &Postep, odswiez: &dyn Fn()) -> Result<(), String> {
    if cel.exists() {
        return Err(format!(
            "{} już istnieje — usuń ten katalog, jeśli dane są uszkodzone",
            cel.display()
        ));
    }
    let rodzic = cel.parent().ok_or("zła ścieżka katalogu danych")?;
    utworz_katalog_danych(rodzic)?;
    let tymczasowy = rodzic.join(format!(".pokered-pobieranie-{}", std::process::id()));
    if tymczasowy.exists() {
        fs::remove_dir_all(&tymczasowy).map_err(|e| format!("katalog tymczasowy: {e}"))?;
    }
    fs::create_dir(&tymczasowy).map_err(|e| format!("katalog tymczasowy: {e}"))?;
    let wynik = pobierz_do(&tymczasowy, postep, odswiez)
        .and_then(|()| fs::rename(&tymczasowy, cel).map_err(|e| format!("przeniesienie danych: {e}")));
    if wynik.is_err() {
        let _ = fs::remove_dir_all(&tymczasowy);
    }
    wynik
}

/// Katalog danych z uprawnieniami tylko dla właściciela (Unix: 0700).
fn utworz_katalog_danych(katalog: &Path) -> Result<(), String> {
    fs::create_dir_all(katalog).map_err(|e| format!("katalog danych {}: {e}", katalog.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(katalog, fs::Permissions::from_mode(0o700))
            .map_err(|e| format!("uprawnienia katalogu danych: {e}"))?;
    }
    Ok(())
}

/// Czytnik liczący pobrane bajty.
struct Licznik<'a, R> {
    /// Źródło.
    zrodlo: R,
    /// Postęp do aktualizacji.
    postep: &'a Postep,
    /// Budzenie okna.
    odswiez: &'a dyn Fn(),
}

impl<R: Read> Read for Licznik<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.zrodlo.read(buf)?;
        self.postep
            .pobrane
            .fetch_add(u64::try_from(n).unwrap_or(0), Ordering::Relaxed);
        (self.odswiez)();
        Ok(n)
    }
}

/// Pobiera archiwum i zapisuje sprawdzone pliki do `katalog`.
fn pobierz_do(katalog: &Path, postep: &Postep, odswiez: &dyn Fn()) -> Result<(), String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(CZAS_POLACZENIA))
        .timeout_global(Some(CZAS_CALOSCI))
        .max_redirects(0)
        .https_only(true)
        .user_agent("RustRed")
        .build()
        .into();
    let odpowiedz = agent.get(URL).call().map_err(|e| format!("pobieranie: {e}"))?;
    let strumien = odpowiedz
        .into_body()
        .into_with_config()
        .limit(MAX_ARCHIWUM)
        .reader();
    let licznik = Licznik {
        zrodlo: strumien,
        postep,
        odswiez,
    };
    let mut archiwum = tar::Archive::new(flate2::read::GzDecoder::new(licznik));
    let oczekiwane = lista();
    let mut zapisane: HashSet<String> = HashSet::new();
    let mut razem: u64 = 0;
    let wpisy = archiwum.entries().map_err(|e| format!("archiwum: {e}"))?;
    for (numer, wpis) in wpisy.enumerate() {
        if numer >= MAX_WPISOW {
            return Err("archiwum: za dużo wpisów".into());
        }
        let mut wpis = wpis.map_err(|e| format!("archiwum: {e}"))?;
        let rodzaj = wpis.header().entry_type();
        if rodzaj.is_pax_global_extensions() || rodzaj.is_dir() {
            continue;
        }
        if !rodzaj.is_file() {
            return Err("archiwum: niedozwolony rodzaj wpisu (dowiązanie albo urządzenie)".into());
        }
        let sciezka = wpis.path().map_err(|e| format!("archiwum: {e}"))?.into_owned();
        let wzgledna = sciezka_w_repo(&sciezka)?;
        // Limit obejmuje każdy wpis (także pomijany) — bez rozpakowywania dowolnie dużych danych (CWE-400).
        let rozmiar = wpis.size();
        razem = razem.saturating_add(rozmiar);
        if rozmiar > MAX_PLIK || razem > MAX_RAZEM {
            return Err(format!("archiwum: {wzgledna} — za duży"));
        }
        let Some(skrot) = oczekiwane.get(wzgledna.as_str()) else {
            continue; // plik spoza listy — nie jest potrzebny, nie zapisujemy
        };
        let mut tresc = Vec::with_capacity(usize::try_from(rozmiar).unwrap_or(0));
        (&mut wpis)
            .take(MAX_PLIK)
            .read_to_end(&mut tresc)
            .map_err(|e| format!("archiwum: {e}"))?;
        let policzony = Sha256::digest(&tresc).iter().fold(String::new(), |mut s, b| {
            use std::fmt::Write as _;
            let _ = write!(s, "{b:02x}");
            s
        });
        if policzony != *skrot {
            return Err(format!("{wzgledna}: skrót SHA-256 się nie zgadza"));
        }
        if !zapisane.insert(wzgledna.clone()) {
            return Err(format!("archiwum: {wzgledna} powtórzony"));
        }
        zapisz(katalog, &wzgledna, &tresc)?;
    }
    if zapisane.len() != oczekiwane.len() {
        return Err(format!(
            "archiwum niekompletne: {} z {} plików",
            zapisane.len(),
            oczekiwane.len()
        ));
    }
    Ok(())
}

/// Ścieżka wpisu bez pierwszego katalogu (`pokered-<commit>/`), tylko zwykłe składniki, rozdzielone `/`.
fn sciezka_w_repo(sciezka: &Path) -> Result<String, String> {
    let mut skladniki = sciezka.components();
    match skladniki.next() {
        Some(Component::Normal(_)) => {}
        _ => return Err(format!("archiwum: niedozwolona ścieżka {}", sciezka.display())),
    }
    let mut czesci = Vec::new();
    for skladnik in skladniki {
        match skladnik {
            Component::Normal(c) => czesci.push(
                c.to_str()
                    .ok_or_else(|| format!("archiwum: ścieżka spoza UTF-8 {}", sciezka.display()))?,
            ),
            _ => return Err(format!("archiwum: niedozwolona ścieżka {}", sciezka.display())),
        }
    }
    if czesci.is_empty() {
        return Err(format!("archiwum: niedozwolona ścieżka {}", sciezka.display()));
    }
    Ok(czesci.join("/"))
}

/// Zapisuje plik `wzgledna` (już sprawdzoną) pod `katalog`; nie nadpisuje istniejących.
fn zapisz(katalog: &Path, wzgledna: &str, tresc: &[u8]) -> Result<(), String> {
    let cel = wzgledna.split('/').fold(katalog.to_path_buf(), |p, c| p.join(c));
    if let Some(rodzic) = cel.parent() {
        fs::create_dir_all(rodzic).map_err(|e| format!("{wzgledna}: {e}"))?;
    }
    let mut plik = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&cel)
        .map_err(|e| format!("{wzgledna}: {e}"))?;
    plik.write_all(tresc).map_err(|e| format!("{wzgledna}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lista_jest_kompletna_i_bez_dziwnych_sciezek() {
        let l = lista();
        assert_eq!(l.len(), LISTA.lines().count());
        assert!(l.contains_key("data/pokemon/names.asm"));
        for (sciezka, skrot) in &l {
            assert_eq!(skrot.len(), 64, "{sciezka}");
            assert!(
                !sciezka.split('/').any(|c| c == ".." || c.is_empty()),
                "{sciezka}"
            );
        }
    }

    #[test]
    fn sciezki_z_archiwum() {
        assert_eq!(
            sciezka_w_repo(Path::new("pokered-3c81434/data/a.asm")),
            Ok("data/a.asm".to_owned())
        );
        assert!(sciezka_w_repo(Path::new("pokered-3c81434/../x")).is_err());
        assert!(sciezka_w_repo(Path::new("/etc/passwd")).is_err());
        assert!(sciezka_w_repo(Path::new("pokered-3c81434")).is_err());
    }

    /// Prawdziwe pobranie z github.com do katalogu tymczasowego (sieć — tylko ręcznie: `cargo test -- --ignored`).
    #[test]
    #[ignore = "łączy się z github.com"]
    fn pobieranie_z_sieci() {
        let dir = tempfile::tempdir().unwrap();
        let cel = dir.path().join("dane").join("pokered");
        let postep = Postep::default();
        pobierz(&cel, &postep, &|| {}).unwrap();
        assert!(cel.join("data/pokemon/names.asm").is_file());
        assert_eq!(walkdir_count(&cel), LISTA.lines().count());
        assert!(!dir.path().join("dane").read_dir().unwrap().any(|e| {
            e.unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".pokered-pobieranie")
        }));
    }

    /// Liczba zwykłych plików w drzewie.
    fn walkdir_count(dir: &Path) -> usize {
        fs::read_dir(dir)
            .unwrap()
            .map(|e| {
                let e = e.unwrap();
                if e.file_type().unwrap().is_dir() {
                    walkdir_count(&e.path())
                } else {
                    1
                }
            })
            .sum()
    }

    #[test]
    fn zapis_nie_nadpisuje() {
        let dir = tempfile::tempdir().unwrap();
        zapisz(dir.path(), "a/b.txt", b"x").unwrap();
        assert_eq!(fs::read(dir.path().join("a").join("b.txt")).unwrap(), b"x");
        assert!(zapisz(dir.path(), "a/b.txt", b"y").is_err());
    }
}
