# Wydania RustRed — procedura (D71)

Krótka lista kontrolna każdego wydania od v0.4.1. Zasady bezpieczeństwa (`cybersec.md`) i zasady publikacji
właściciela są plikami lokalnymi; właściciel podaje je przy każdym wydaniu, a ta lista mówi, jak je stosować przy
kolejnych wydaniach (nie przy pierwszej publikacji).

## Rytm

- Po każdym zamkniętym etapie raport kończy się rekomendacją: wydać teraz albo (przy małym etapie bez zmian
  widocznych w programie) połączyć z następnym — najwyżej dwa etapy na wydanie.
- Wydanie to osobne zadanie: od commita wersji do opublikowania nie zaczyna się nowego etapu. Prośba o kolejny krok
  w tym czasie oznacza najpierw decyzję: dokończyć wydanie czy je wstrzymać.
- Numeracja kroków: R1, R2, … R(n) — liczby całkowite, bez liter i podnumerów (D71).

## Przed zgodą

1. Przegląd bezpieczeństwa według zasad właściciela dla **różnicy od poprzedniego taga** (`git diff vX.Y.Z..main`);
   raport w formacie z zasad (tabela znalezisk z kolumną „jak potwierdzono”).
2. Wersja: `Cargo.toml` (workspace) i zależności wewnętrzne w `crates/*/Cargo.toml`, `Cargo.lock`; CHANGELOG
   `[X.Y.Z] - data` (PL i ENG), README (stan), dokumentacja.
3. Kontrole lokalne łączone `&&` (gitleaks dodatkowo w lokalnym hooku `pre-commit`): `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`
   (też `--all-features`), `cargo test --workspace` (z `POKERED_DIR` i na czystym klonie pokered),
   `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, `cargo deny check`, `cargo audit`,
   `gitleaks protect --staged`.
4. Jeden podgląd: autor i e-mail, pełne wiadomości commitów (bez trailerów), lista plików, treść nowych plików,
   opis wydania (funkcje PL, „---”, ENG), wyniki kontroli z kolumną **gdzie sprawdzono** (lokalnie / CI / nie
   uruchomiono), zrzut ekranu przy zmianach widocznych w programie.

## „wyślij” = całe wydanie

Jedno „wyślij” obejmuje: commity → push → CI → próbę na sucho → `gh release create` → sprawdzenie wydania.
„czekaj” przerywa w każdej chwili.

1. Push na gałąź `git push origin HEAD:zmiany/<opis>` (np. `zmiany/v0.5.0`). `main` przyjmuje tylko commity
   z zielonym CI (D72), więc bezpośredni push nowego commita zostanie odrzucony.
2. CI na gałęzi pilnowane do końca. Czerwony job: diagnoza z logu, poprawka, nowy commit. Job anulowany z braku
   maszyny: zmiana runnera zamiast ponawiania w ciemno.
3. Próba na sucho na tej gałęzi: `gh workflow run release.yml --ref zmiany/<opis>` (budowanie, testy, archiwa,
   SBOM i sumy bez publikacji) — musi być zielona.
4. Fast-forward `main` tym samym commitem: `git push origin HEAD:main`; usunięcie gałęzi
   `git push origin --delete zmiany/<opis>`; sprawdzenie autora, committera, contributors i braku trailerów
   przez `gh api`.
5. `gh release create vX.Y.Z --target main --title "RustRed vX.Y.Z" --notes-file …` (tag tworzy GitHub).
6. Po workflow Release: 3 paczki + 2 SBOM (`*.cdx.json`) + `SHA256SUMS` + `rustred-X.Y.Z.sigstore.json`; `sha256sum -c SHA256SUMS`,
   `gh attestation verify`, w paczkach brak `rustred-golden`.
7. Raport: co opublikowano (link, commity, pliki), tabela kontroli z kolumną „gdzie sprawdzono”.
