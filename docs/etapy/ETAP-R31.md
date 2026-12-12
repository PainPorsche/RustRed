# ETAP R31 — edytor save'ów (#19)

Data: 2026-12-13. Decyzja: D95 (podział dawnego R31 „pełny launcher”: R31 edytor save'ów, R32 kolejka kroków gry,
R33 Walkthrough, R34 nakładka F1, osobne okno, jakość PAIN / BEST, LOKACJE).

## Commity

| Hash | Tytuł |
|---|---|
| `9e66569` | ETAP R31: edytor save'ów (#19, E1–E9) — Gra na żywo i plik .sav, drużyna, imiona, pieniądze |
| (ten commit) | ETAP R31 — dokumentacja |

## Co zrobiono

- **Okno „Podgląd save'ów”** (`launcher/okno_edytora.rs`, etykietka pod obrazem gry, także bez gry): osobne,
  niemodalne okno 900×780 jak `OknoEdytora` w PyRed — tytuł dwukolorowy, źródła, karta trenera, 6 slotów drużyny,
  karta edycji. Dane pokered wczytuje osobny wątek; gra nie czeka.
- **E1** „Gra na żywo” (migawka WRAM w układzie SRAM co 0,5 s) i „Plik .sav…” (pole ścieżki + „Otwórz”; zwykły plik,
  dokładnie 32 KiB; suma kontrolna pokazana w karcie). **E2** „Wczytaj do gry” (tylko z pliku): `validate_sav` +
  gatunki, ruchy, HP, pozycja na mapie, potem jak #3. **E3** „Zapisz”: plik atomowo (0600) z nową sumą; gra na żywo —
  zmiany do gry, potem zapis jak #2. **E4** „Zastosuj” / „Dodaj do slotu” (statystyki `CalcStat`, PP z `Moves`,
  doświadczenie `CalcExperience`, ruchy domyślne jak `WriteMonMoves`), **E5** „Ulecz” (`HealParty` +
  `RestoreBonusPP`), **E6** „Usuń”, **E7** gatunki według numeru Pokédexu, **E8** pola: imię 1–7 znaków z `charmap`,
  pieniądze 0–999999, **E9** listy gatunku i ruchów z wyszukiwarką (bez „grab”).
- **Model** `launcher/edytor_zapisu.rs` (`Katalog` z danych pokered, `Zapis` nad obrazem SRAM — odczyty przez `get()`,
  walidacja, suma `CalcCheckSum` po każdej zmianie).
- **Rdzeń**: `tools::{editor_snapshot, editor_apply}`, `HostRequest::{EditorRead, EditorWrite}` (wykonywane w pętli
  `OverworldLoop`, gdy gracz stoi — jak inne narzędzia launchera; SRAM gry bez zmian); czyste odpowiedniki
  `write_moves_from_learnset`, `experience_for_level`; `calc_stat_with_exp` i `sram_index` publiczne. Zachowanie gry
  bez zmian.
- Znaczniki przyszłych kroków `[R31]` w konsoli i rustdoc → `[R34]` (ostatni krok planu, jak przy D93).

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| Model: imiona (7 znaków, `@`, ESC, znaki spoza `charmap`), pieniądze BCD, dodaj/zastosuj/ulecz/usuń, złe wartości nie zmieniają zapisu, `sprawdz_do_gry` (ruch, pozycja, mapa, poziom, suma, MissingNo) | przechodzą | lokalnie |
| `proptest`: dowolne 32 KiB i dowolne imiona — bez paniki, drużyna ≤ 6, imię 1–7 bajtów bez `@` | przechodzą | lokalnie |
| Katalog z prawdziwego pokered: 151 gatunków według Pokédexu, 165 ruchów, CHARMANDER poz. 5 → HP 19, SCRATCH/GROWL | przechodzi | lokalnie |
| Ścieżka zapisu (`.sav`, istniejący katalog, nie katalog, nie dowiązanie, znaki sterujące) i zapis/odczyt w `tempfile` | przechodzą | lokalnie |
| `tools`: migawka bez zmiany SRAM gry; `editor_apply` zapisuje tylko imiona, pieniądze, drużynę; złe obrazy odrzucone | przechodzą | lokalnie |
| `edytor_na_zywo`: `EditorRead`/`EditorWrite` w `overworld_loop` (stan z trace'u `zapis`), odrzucenie złego obrazu | przechodzi | lokalnie |
| 72 golden trace'y i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `cargo test --workspace` (release) z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **353 testy, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| Zrzuty okna edytora (przykładowy zapis) i okna głównego: jasny/ciemny × PL/EN | OK | lokalnie (`zrzuty/r31_*`, poza gitem) |
| Klikanie w prawdziwym oknie: listy, pola, „Otwórz”/„Zapisz” pliku, gra na żywo | — | nie uruchomiono (logika w testach) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- Wybór pliku przez pole ścieżki zamiast systemowego okna (bez nowej zależności, bez blokowania).
- Sloty bez obrazków gatunków (PyRed pokazywał przedni obrazek).
- Nowy Pokémon z edytora: DV trenera `$98/$88` zamiast losowych; PP bez PP Up; przezwisko = nazwa gatunku.
- Komunikaty walidacji pliku (`validate_sav`, `sprawdz_do_gry`) tylko po polsku; reszta okna PL/EN.
- Prośby edytora korzystają z jedynego miejsca na prośbę hosta — przycisk #2/#16/#17+/#18 w tej samej chwili może je
  zastąpić (edytor ponawia zapis przy następnym odczycie).
- Okno główne: nowa etykietka „Podgląd save'ów” obok „Ustawienia” (#19 z `DECYZJE-MENU.md`; inne przyciski bez zmian).

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Plik ze ścieżki z pola: `read_regular_file`, dokładnie 32 KiB; pola z pliku przez `get()`, drużyna przycięta do 6 | brak podatności | lokalnie (testy, `proptest`) |
| Imiona z pliku tylko przez `charmap` (CWE-150); komunikaty okna czyszczone ze znaków sterujących | brak podatności | lokalnie |
| Pola edytora: tylko znaki gry, bez `@` i bajtów poleceń tekstu; liczby z zakresów; gatunki i ruchy z list | brak podatności | lokalnie |
| Zmiany na żywo: gra sprawdza obraz sama (`editor_apply`) i pisze tylko imiona, pieniądze, drużynę | brak podatności | lokalnie (`edytor_na_zywo`) |
| Zapis: rozszerzenie `.sav`, istniejący katalog, bez dowiązań i katalogów jako celu, zapis atomowy 0600 | brak podatności | lokalnie (test w `tempfile`) |
| Testy piszą tylko do `tempfile`; nowych zależności brak | zgodne z zasadami | lokalnie (`cargo deny`, `cargo audit`) |
