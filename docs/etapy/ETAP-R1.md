# ETAP R1 — szkielet repozytorium i bezpieczeństwo

Data: 2026-11-27.

## Commity

| Hash | Tytuł |
|---|---|
| `9fe9121` | ETAP R1: szkielet repozytorium i zabezpieczenia |
| (ten commit) | ETAP R1 — dokumentacja |

Poprzedzające etapy bez commitów (repozytorium jeszcze nie istniało): **R0a** — rozpoznanie i pomiary PyRed
([PLAN.md](../PLAN.md)); **R0b** — decyzje o przyciskach launchera ([DECYZJE-MENU.md](../DECYZJE-MENU.md)).

## Co zrobiono

- `git init` w katalogu projektu; `.gitignore` zapisany przed pierwszym `git add` (pokered, stara wersja
  w Pythonie, ROM-y, `.sav`, `.sym`, zrzuty, prompty z lokalnymi ścieżkami); `git status` i `gitleaks dir` sprawdzone
  przed commitem.
- Workspace Cargo z czterema crate'ami bez logiki gry; Rust 1.100.0 w `rust-toolchain.toml`; linty w `[workspace.lints]`
  (decyzja D7), `clippy.toml`, `rustfmt.toml`, profile z `overflow-checks` (D8).
- `deny.toml` (D9), workflowy CI, CodeQL, Scorecard, wydań, Dependabot (D16, D17) — przygotowane, nieuruchomione
  (repozytorium nie jest na GitHubie).
- `LICENSE` (MIT), `SECURITY.md`, `README.md`, `CHANGELOG.md` (PL i ENG), `docs/`.
- Przygotowanie środowiska (poza repo): rustup z Homebrew, `cargo-deny` 0.22.1, `cargo-audit` 0.23.0; klon pret/pokered
  na commicie `3c81434` zbudowany `make red` (SHA1 `pokered.gbc` = `ea9bcae617fdf159b045185467ae58b2e4a48b9a`, zgodny
  z `roms.sha1`).

## asm → Rust

Brak — w tym etapie nie przeniesiono żadnej procedury.

## Jak zweryfikowano

| Kontrola | Wynik |
|---|---|
| `cargo fmt --all --check` | bez zmian |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | bez ostrzeżeń |
| `cargo test --workspace --locked` | 6 zestawów, 0 testów (brak logiki) |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | bez ostrzeżeń |
| `cargo deny check` | advisories ok, bans ok, licenses ok, sources ok |
| `cargo audit` | 0 podatności (1568 advisories w bazie), 4 crate'y — wszystkie własne |
| `cargo tree --workspace` | brak zależności zewnętrznych, więc i sieciowych |
| `gitleaks dir .` (8.30.1) | brak wycieków |
| YAML workflowów | składnia poprawna (Ruby `YAML.load_file`); działania na GitHubie nie sprawdzono |

Nie dało się sprawdzić: przebiegu workflowów w GitHub Actions (repozytorium lokalne, bez zgody na publikację), podpisu
i atestacji wydań.

## Uproszczenia i przyspieszenia

Brak — etap nie zawiera logiki gry. Przyspieszenia rozgrywki (tryb PORSCHE) zostały tylko zaplanowane w DECYZJE-MENU.md.
