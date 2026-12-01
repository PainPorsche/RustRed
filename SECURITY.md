# Polityka bezpieczeństwa / Security policy

[Wersja PL](#wersja-pl) | [Wersja ENG](#wersja-eng)

## Wersja PL

### Wspierane wersje

Projekt jest w budowie (ETAP R7a, brak wydań). Po pierwszym wydaniu poprawki bezpieczeństwa trafiają tylko do najnowszego.

### Zgłaszanie podatności

Nie zgłaszaj podatności w publicznych issues. Użyj prywatnego zgłoszenia: zakładka **Security → Report a vulnerability**
w repozytorium na GitHubie. Opisz wersję, kroki do odtworzenia (najlepiej z przykładowym plikiem, np. `.sav`) i skutki.
Odpowiedź powinna przyjść w ciągu 7 dni.

### Model zagrożeń

RustRed to aplikacja desktopowa: port Pokémon Red z dekompilacji pret/pokered. Pełny opis:
[docs/bezpieczenstwo/model-zagrozen.md](docs/bezpieczenstwo/model-zagrozen.md).

- **Dane niezaufane:** pliki pokered (ktoś może podsunąć zmodyfikowany klon), pliki `.sav` (mogą pochodzić z internetu),
  JSON z ustawieniami i postępem, zmienne środowiskowe, ścieżki wybrane w oknie.
- **Sieć tylko na żądanie, bez uprawnień administratora, bez powłoki, bez procesów potomnych, bez `unsafe`**
  (`#![forbid(unsafe_code)]` w każdym crate). Jedyne połączenie: przycisk „Pobierz dane gry” — HTTPS do
  `codeload.github.com` (przypięty commit pret/pokered, bez przekierowań), archiwum traktowane jako niezaufane: zapisywane
  są tylko pliki z wbudowanej listy o zgodnym SHA-256, ścieżki z `..`, bezwzględne i dowiązania przerywają pobieranie,
  limity rozmiaru, instalacja dopiero po sprawdzeniu całości (D61). `deny.toml` pozwala na `ureq`/`rustls` tylko tam.
- **Skrypt `scripts/pobierz-pokered.sh` / `.ps1`** (uruchamiany ręcznie) wykonuje tylko `git clone` pret/pokered z github.com
  i sprawdza przypięty commit `3c81434`; nie uruchamia kodu z pobranego repozytorium.
- **Dane Nintendo nie są w programie ani w repozytorium.** Program czyta je w czasie działania z lokalnej kopii pokered.
- **Odczyt plików:** tylko zwykłe pliki (bez urządzeń i potoków), limit rozmiaru na typ, ścieżka nie wychodzi poza katalog
  pokered. Wyrażenia RGBDS liczy własny parser z kontrolą przepełnień — bez `eval`.
- **Zapis plików:** aplikacja na tym etapie niczego nie zapisuje; narzędzia (`rustred-headless`, `rustred-golden`)
  zapisują tylko plik wskazany w `--out`, atomowo (nowy plik tymczasowy w tym samym katalogu + zmiana nazwy), PNG
  z uprawnieniami `0600`. Wyjątek: tryb zrzutów okna (funkcja Cargo `zrzuty`, tylko build deweloperski) zapisuje do `zrzuty/`.

### Proces wytwarzania

- CI: `rustfmt`, `clippy` (`-D warnings`, m.in. zakaz `unwrap`/`expect`/`panic` poza testami), testy na Linuksie, macOS
  i Windows, `cargo doc` bez ostrzeżeń, `cargo-deny`, `cargo-audit`, gitleaks, CodeQL (Rust i workflowy), OpenSSF Scorecard.
- `Cargo.lock` w repozytorium, Rust przypięty w `rust-toolchain.toml`, akcje GitHuba przypięte do SHA, Dependabot;
  `cargo-deny` i `cargo-audit` także co tydzień (workflow „Audyt zależności”).
- Gałąź `main` przyjmuje tylko commity z zielonym CI (ruleset „Ochrona main”: wymagane kontrole, bez force-push
  i usuwania).
- Wydania (workflow przygotowany): budowane z taga bez prawa zapisu (publikacja w osobnym jobie), `SHA256SUMS`,
  atestacja pochodzenia (SLSA), SBOM w formacie CycloneDX, próba na sucho przed każdym wydaniem; macOS: podpis ad hoc
  z Hardened Runtime, bez notaryzacji.

### Znane ryzyka szczątkowe

- Commity i tagi nie są podpisane.
- Inny proces na Twoim koncie ma dostęp do Twoich plików; RustRed mimo to waliduje swoje pliki i nie panikuje na złych danych.

## Wersja ENG

### Supported versions

The project is under construction (stage R7a, no releases). After the first release only the latest one gets security fixes.

### Reporting a vulnerability

Please do not open a public issue. Use **Security → Report a vulnerability** in the GitHub repository. Describe the
version, the steps to reproduce (ideally with a sample file such as a `.sav`) and the impact. You should get a reply within 7 days.

### Threat model

RustRed is a desktop app: a port of Pokémon Red from the pret/pokered disassembly. Full description (Polish):
[docs/bezpieczenstwo/model-zagrozen.md](docs/bezpieczenstwo/model-zagrozen.md).

- **Untrusted data:** pokered files (someone may hand over a modified clone), `.sav` files (may come from the internet),
  settings and progress JSON, environment variables, paths chosen in a dialog.
- **Network only on demand, no administrator rights, no shell, no child processes, no `unsafe`** (`#![forbid(unsafe_code)]`
  in every crate). The only connection: the “Download game data” button — HTTPS to `codeload.github.com` (pinned
  pret/pokered commit, no redirects); the archive is treated as untrusted: only files from the built-in list with a
  matching SHA-256 are written, paths with `..`, absolute paths and links abort the download, size limits apply, and the
  data is installed only after the whole set is verified (D61). `deny.toml` allows `ureq`/`rustls` only there.
- **The `scripts/pobierz-pokered.sh` / `.ps1` script** (run manually) only does `git clone` of pret/pokered from github.com
  and verifies the pinned commit `3c81434`; it does not run any code from the downloaded repository.
- **No Nintendo data in the program or the repository.** It is read at run time from a local pokered copy.
- **File reading:** regular files only (no devices or pipes), a size limit per file type, paths cannot leave the pokered
  directory. RGBDS expressions are evaluated by a custom parser with overflow checks — no `eval`.
- **File writing:** the application writes nothing at this stage; the tools (`rustred-headless`, `rustred-golden`)
  write only the file given in `--out`, atomically (new temporary file in the same directory + rename), PNG with
  permissions `0600`. Exception: the window screenshot mode (Cargo feature `zrzuty`, development build only) writes to `zrzuty/`.

### Development process

- CI: `rustfmt`, `clippy` (`-D warnings`, including no `unwrap`/`expect`/`panic` outside tests), tests on Linux, macOS and
  Windows, warning-free `cargo doc`, `cargo-deny`, `cargo-audit`, gitleaks, CodeQL (Rust and workflows), OpenSSF Scorecard.
- `Cargo.lock` is committed, Rust is pinned in `rust-toolchain.toml`, GitHub Actions are pinned to commit SHAs, Dependabot.
- Releases (workflow prepared): built from a tag, `SHA256SUMS`, build provenance attestation (SLSA); macOS: ad hoc signature
  with the Hardened Runtime, not notarized.

### Known residual risks

- Commits and tags are not signed.
- Another process under your account can access your files; RustRed still validates its own files and never panics on bad data.
