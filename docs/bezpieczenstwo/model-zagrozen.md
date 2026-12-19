# Model zagrożeń RustRed

Stan: v0.38.0 (2026-12-19; R44: pomocnicy Oaka, strzałki, lornetki, PC Billa, skamieliny i szkoła tylko w pamięci gry — nowe wejścia z pokered przez `PokeredDir`: `data/tilesets/spinner_tiles.asm`, `engine/overworld/spinners.asm`, `gfx/overworld/spinners.png`, pola strzałek w `scripts/{ViridianGym,RocketHideoutB2F,RocketHideoutB3F}.asm`, obrazki skamielin i teksty `engine/events/oaks_aide.asm` (`rustred_asm::map_events`: dokładnie 8 wpisów `spinner`, kafelek animacji < 4, najwyżej 128 pól i 32 pary ruchu, ruch bez etykiety albo bez `db -1` = błąd, `proptest`); indeksy z pamięci gry (`wSpritePlayerStateData1ImageIndex`, pozycja menu tablicy, argument tekstu predef) przez `get()`, pozycja poza tabelą kończy menu; bez nowych zależności, I/O i sieci; PoC v0.38.0: 9 wpisów `spinner`, kafelek animacji 4, cel 300, ruch bez etykiety, brak tabeli, 200 pól, 40 par ruchu, obcięty `spinners.png`, 3 bajty kierunków, brak obrazka skamieliny → czysty błąd z nazwą pliku; strzałka 32 × 255 kroków (zapis RLE poza bufor, zawinięcie jak w asm), indeks obrazka gracza $FF i menu tablicy → bez paniki w debug. v0.37.0 — R43: wymiany z NPC, ukryte teksty, winda i podmiana bloków tylko w pamięci gry — nowe wejścia z pokered przez `PokeredDir`: `trades.asm`, `bench_guys.asm`, `badge_maps.asm`, skrypty wind, grafiki i tilemapy wymiany (`rustred_asm::map_events`: limit 64 wpisów, przezwisko ≤ 10 znaków, zestaw tekstów 0–2, liczba pięter 1–11 zgodna z celami, wymagany terminator, długości tilemap i liczby kafelków sprawdzane; zła tabela → błąd, nie panika, `proptest`); indeksy z pamięci gry (`wWhichTrade`, bloki `ReplaceTileBlock`, piętro windy, tabela ławek z odtworzonym błędem przesunięcia) przez `get()`/`wrapping_*`, odczyt poza tabelą ławek kończy procedurę; bez nowych zależności, I/O i sieci; PoC v0.37.0: przezwisko 16 znaków, zestaw tekstów 7, 70 wymian, `TRADE_FOR` 200, brak `db -1` ławek, 12 pięter windy, obcięte tilemapy i PNG → czysty błąd z nazwą pliku. v0.36.0 — R42: rower, Surf, Fly i wędki tylko w pamięci gry — nowe wejścia z pokered przez `PokeredDir`: `force_bike_surf.asm`, `super_rod.asm`, `good_rod.asm`, pary kafelków wody, grafiki roweru, Seela, ptaka, wędki i strzałki (`rustred_asm::travel`: limit 256 wpisów, wymagany terminator `db -1`, liczba ryb grupy 1–16 zgodna z wierszami — grupa pusta byłaby w asm pętlą bez końca, stała liczba kafelków, `proptest`); PoC v0.36.0: grupa ryb 0 i 200, brak terminatora i obcięty PNG ptaka → czysty błąd; lista miast lotu z pamięci przechodzona z limitem kroków; v0.35.0, R41: ruchy pola tylko w pamięci gry — nowe wejścia z pokered przez `PokeredDir`: `DungeonWarpList`/`DungeonWarpData` (`special_warps.asm`, `read_dungeon_warps` z limitem 64 wpisów i `proptest`), `CutTreeBlockSwaps` i `smoke.png`; zły stan z `.sav` (warp lochu do nieistniejącej mapy, indeks głazu, wskaźnik widoku przy CUT) bez paniki — PoC w przeglądzie v0.35.0; R40: karta trenera i TOWN MAP tylko w pamięci gry — nowe wejścia z pokered przez `PokeredDir`: 5 PNG karty, kursor mapy i `data/maps/town_map_order.asm` (`rustred_asm::trainer_card`, `read_town_map_order`: dokładna liczba kafelków, najwyżej 256 wpisów, nieznana stała = błąd; PoC v0.34.0: podrobione pliki → czysty błąd, pieniądze nie-BCD, 255 h i nieznana mapa z `.sav` → bez paniki); v0.33.0, R39: pozostałe przedmioty tylko w pamięci gry — nowe wejście z pokered przez `PokeredDir`: etykiety `SFX_Pokeflute_Ch5`–`_Ch7` w parserze dźwięku z limitami; Escape Rope prowadzi do `wLastBlackoutMap` z `.sav` jak porażka od R10 — zła mapa nie powoduje paniki (PoC v0.33.0); v0.32.0, R38: pudełka z banków 2 i 3 pliku `.sav` trafiają do gry — `validate_sav` sprawdza liczbę Pokémonów w każdym, numer bieżącego pudełka i liczbę przedmiotów w PC, a pętle po listach mają ograniczenia; v0.31.0, R37: nowe wejścia z pokered przez `PokeredDir` — `hidden_item`/`hidden_coin`, `dbsprite` i grafika maszyny leczącej, `rest_house_maps` (`rustred_asm::events`: limity `MAX_HIDDEN_ITEMS`/`MAX_HIDDEN_COINS`, stała liczba kafelków i wpisów OAM); v0.30.0, R36: nowe wejścia z pokered przez `PokeredDir` — `add_tm`/`add_hm`, makro `tmhm`, `data/items/tm_prices.asm` (`rustred_asm::machines`: dokładna liczba maszyn i cen, nieznany ruch = błąd); v0.29.0, R35: osobne okno gry w tym samym procesie — bez nowych wejść, plików, procesów i sieci; v0.28.0, R34: nowe wejście z pokered — `data/sgb/sgb_palettes.asm` przez `PokeredDir` z limitami (`rustred_asm::sgb`: 12 wartości 0–31 na linię, najwyżej 64 palety, liczba = `NUM_SGB_PALS`); `ustawienia.txt` ma dwa nowe klucze (`jakosc`, `nakladka`) z tą samą walidacją; nakładka F1 tylko odczytuje pamięć gry; zapis nowego `RustRed-NNNN.sav` — numer ze wszystkich nazw katalogu (stała pamięć), plik tymczasowy 0600 + twarde dowiązanie pod wolną nazwę (system odmawia przy istniejącym celu — poprawka znaleziska z przeglądu v0.27.0); v0.27.0, R33: nowe wejścia — plik `walkthrough.txt` w katalogu danych (jak `kroki.txt`: 4 KiB, UTF-8, 64 linie, nieznane klucze pomijane; zapis atomowy 0600) i przeglądanie katalogów w oknie wyboru zapisu (dowolny katalog wskazany kliknięciem: ukryte nazwy i dowiązania symboliczne pomijane, najwyżej 1000 wpisów, opis z najwyżej 100 plików przez `read_regular_file` 32 KiB i `validate_sav`, nazwy bez znaków sterujących); nowe wyjście — każdy zapis to nowy plik `RustRed-NNNN.sav` (nic nie jest nadpisywane ani kasowane); v0.26.0, R32: nowe wejście — plik `kroki.txt` w katalogu danych użytkownika (granica zaufania 3, odczyt `read_regular_file` do 4 KiB, UTF-8, do 64 linii, nieznane klucze pomijane; zapis atomowy 0600), tabela kroków fabuły rozwiązywana z pokered z limitami (`rustred_asm::story`); v0.25.0, R31: nowe wejścia — plik `.sav` wskazany ścieżką w edytorze save'ów i pola edytora (imiona, pieniądze, poziom), nowe wyjście — zapis `.sav` pod ścieżką z pola; v0.24.0, R30: nowe wejście — plik `ustawienia.txt` w katalogu danych użytkownika (granica zaufania 3), `RustRed.sav` przy starcie przez `validate_sav`; R29: nowe wejście — plik `RustRed.sav` w katalogu danych użytkownika, odczyt i zapis niżej w „Pliki `.sav`”; R11–R28 bez zmian powierzchni ataku — R28: mapa regionu i AREA tylko w pamięci gry, nowe pliki danych `gfx/town_map/town_map.rle`, `data/maps/town_map_entries.asm` i `data/maps/names.asm` przez `PokeredDir` z limitami (`rustred_asm::town_map`); R27: sklep, Pokédex z menu START i ocena tylko w pamięci gry, nowy plik danych `data/items/marts.asm` (`script_mart`) przez `PokeredDir` z limitami; R26: paczka, Pokédex i mama tylko w pamięci gry, parser tabel tekstów `scripts/*.asm` (`dw`, `const_def`, `TextPointers2`) przez `PokeredDir` z limitami; R25: trenerzy na mapie i „Następny przeciwnik” tylko w pamięci gry, nowy parser nagłówków trenerów `scripts/*.asm` przez `PokeredDir` z limitami; R24: walka z trenerem tylko w pamięci gry, nowe parsery `data/trainers/*.asm` przez `PokeredDir` z limitami; R23: torba z menu START, witaminy i Rare Candy tylko w pamięci gry, bez nowych wejść; R22: ekran statusu i menu drużyny tylko w pamięci gry, nowy plik danych `gfx/font/P.png` przez istniejący parser PNG z limitami; R21: łapanie i pudełko PC tylko w pamięci gry, bez nowych wejść; R20: torba i leki tylko w pamięci gry, nowe parsery `data/items/*.asm` przez `PokeredDir` z limitami; R19: menu drużyny i zmiana Pokémona tylko w pamięci gry, bez nowych wejść; R18: przyspieszacze PORSCHE tylko w pamięci, bez nowych wejść; R17: parser efektów dźwiękowych przez `PokeredDir` z limitami; D72: STRIDE, SBOM, wymagane CI przed `main`, cotygodniowy audyt; budowanie wydań bez prawa zapisu od v0.4.1; pobieranie danych gry od v0.3.0, D61; pierwsza wersja w ETAPIE R1). Krok 1 z zasad przeglądu bezpieczeństwa właściciela projektu, zastosowany **projektowo**:
to nowy kod, więc wymagania poniżej obowiązują od pierwszego commita.

## Rozpoznanie

| Pytanie | Odpowiedź |
|---|---|
| Język / framework | Rust 1.100.0 (edycja 2024), GUI `eframe/egui` od ETAPU R3 |
| Typ aplikacji | aplikacja desktopowa, jeden proces; dodatkowo narzędzie wiersza poleceń `rustred-headless` |
| Dystrybucja | źródła; binarki z GitHub Releases (`release.yml` przy każdym wydaniu: `SHA256SUMS`, atestacja): macOS (uniwersalna, podpis ad hoc + Hardened Runtime), Linux, Windows |
| Zależności | `png` 0.18 (D25), `eframe`/`egui` 0.37 w launcherze — bez schowka, linków i zapisu ustawień (D30); `ureq` 3.5 + `rustls` (ring, `webpki-roots`), `flate2` (miniz_oxide), `tar`, `sha2` w launcherze do pobierania danych (D61); w testach `proptest`, `tempfile`; narzędzie deweloperskie `rustred-golden`: emulator `boytacean` 0.15 (D29, poza wydaniami); każda nowa → `docs/DECYZJE.md` + `cargo-deny` |
| Sieć | tylko przycisk „Pobierz dane gry” (D61): jedno HTTPS do `codeload.github.com` na kliknięcie, bez przekierowań; `ureq`/`rustls` dozwolone w `deny.toml` tylko w launcherze, inne crate'y sieciowe zakazane |
| Uprawnienia | brak `sudo`, brak hasła; dostęp tylko do katalogu pokered (odczyt), katalogu danych aplikacji i plików wskazanych w oknie wyboru. Na macOS pokered w `~/Documents` może wywołać systemowe pytanie o dostęp do folderu (TCC) |
| Trwałe zmiany w systemie | tylko własny katalog danych aplikacji (ustawienia, postęp, zapisy); opis usuwania w README → „Cofanie zmian” |

## Zasoby

- pliki użytkownika: zapisy `.sav`, ustawienia i postęp,
- dostępność aplikacji: brak zawieszeń, brak wyczerpania pamięci, brak panik,
- treść pokazywana w UI i konsoli,
- integralność wydań (podrobiona binarka).

## Granice zaufania i dane niezaufane

1. **Katalog pokered** (`POKERED_DIR` albo wybór w UI) — zmodyfikowany klon może zawierać złośliwe wyrażenia,
   ogromne pliki, symlinki poza katalog, pliki specjalne.
2. **Pliki `.sav`** — mogą pochodzić z internetu: zły rozmiar, zła suma kontrolna, wartości poza zakresem, imiona ze znakami
   sterującymi.
3. **Plik ustawień** (`ustawienia.txt`, `klucz=wartość`, R30: limit 4 KiB, UTF-8, wartości spoza zakresu → domyślne) i postęp w katalogu danych aplikacji — mogą być uszkodzone albo zmienione.
4. **Zmienne środowiskowe i ścieżki** z okien wyboru pliku (od R33 także okno wyboru zapisu — przegląda katalogi tylko do odczytu).
5. **Łańcuch dostaw:** crates.io, GitHub Actions, narzędzie golden trace (emulator tylko w narzędziu deweloperskim,
   nie w binarce aplikacji; `release.yml` pakuje jawną listę binarek).
6. **Archiwum pret/pokered z sieci** (D61) — podmienione lub uszkodzone (MITM mimo TLS, przejęte repo): wpisy z `..`,
   ścieżki bezwzględne, dowiązania, ogromne pliki, brakujące pliki. Obrona: zapis tylko plików z wbudowanej listy SHA-256
   (wygenerowanej z `git archive` commita `3c81434`), odrzucenie innych typów wpisów, limity (64 MiB archiwum, 16 MiB plik,
   256 MiB razem, 10 000 wpisów), katalog tymczasowy i `rename` po sprawdzeniu całości, katalog danych `0700`.
7. **Pliki golden trace'ów** (`*.wej`, `*.csv` w repozytorium) — czytane przez testy i narzędzie; parsery z limitami
   linii, klatek i kolumn, bez paniki (`proptest`). ROM dla narzędzia: zwykły plik ≤ 2 MiB, SHA-1 zgodne z `roms.sha1`.

## Atakujący

| Atakujący | Co może zrobić | Obrona |
|---|---|---|
| autor złośliwego forka pokered | zawiesić lub wysypać program przy wczytywaniu danych | własne parsery bez `eval`, `checked_*`, limity, `Result` zamiast paniki, testy `proptest` |
| autor złośliwego `.sav` | wysypać program, pokazać fałszywe dane, wstrzyknąć znaki sterujące do konsoli | rozmiar dokładnie 32 KiB, suma `CalcCheckSum`, zakresy pól, czyszczenie znaków sterujących (CWE-150) |
| przejęta zależność / akcja | wykonać kod przy budowaniu lub w binarce | minimum zależności, `Cargo.lock`, `cargo-deny` (licencje, advisories, tylko crates.io), `cargo-audit` (przy pushu i co tydzień), akcje przypięte do SHA, Dependabot, SBOM w każdym wydaniu |
| podrobiona binarka | podszyć się pod wydanie | `SHA256SUMS`, atestacja pochodzenia (SLSA), podpis ad hoc z Hardened Runtime na macOS |
| inny proces na tym samym koncie | i tak ma dostęp do plików użytkownika — nie jest realnym wektorem | mimo to walidacja własnych plików, zapis atomowy `0600` |

## STRIDE (D72)

Te same granice zaufania ułożone według STRIDE. RustRed nie ma kont, serwera ani danych innych osób, więc część
kategorii jest wąska.

| Kategoria | Zagrożenie w RustRed | Obrona | Stan |
|---|---|---|---|
| **S** — fałszowanie tożsamości | podrobione wydanie albo podszyty serwer danych gry | atestacja pochodzenia (SLSA, Sigstore), `SHA256SUMS`, SBOM w wydaniu; HTTPS z `webpki-roots` do jednej domeny, bez przekierowań | ✅; brak Developer ID / Authenticode i podpisanych commitów (ryzyko szczątkowe) |
| **T** — manipulacja | podmienione archiwum pokered, złośliwy fork, zmieniony `.sav` lub JSON, przejęta zależność lub akcja | wbudowana lista SHA-256 każdego pliku, parsery z limitami i `Result`, suma `CalcCheckSum`, `Cargo.lock`, `cargo-deny`, akcje przypięte do SHA, wymagane zielone CI przed `main` | ✅ |
| **R** — wyparcie się | — (brak kont i działań innych osób); po stronie projektu: kto wydał paczkę | historia gita, atestacja wiąże paczkę z commitem i workflowem | ✅ |
| **I** — ujawnienie informacji | ścieżki z nazwą użytkownika lub prywatne dane w repo, logach, zrzutach | gitleaks (CI, hook `pre-commit`, push protection), brak telemetrii, jedyne połączenie nie wysyła danych użytkownika, obrazy bez metadanych | ✅ |
| **D** — odmowa usługi | ogromne lub specjalne pliki, wyrażenia bez końca, zawieszenie na sieci | limity rozmiarów i liczby wpisów, tylko zwykłe pliki, `checked_*`, limity czasu sieci, `proptest`; `timeout-minutes` w CI | ✅ |
| **E** — podniesienie uprawnień | wykonanie kodu z danych, ścieżka poza katalog | `forbid(unsafe_code)`, brak powłoki i procesów potomnych, `canonicalize` + sprawdzenie prefiksu, brak `sudo`; CI z minimalnymi uprawnieniami (zapis tylko w jobie publikacji) | ✅ |

## Wymagania (obowiązują w całym kodzie)

- `#![forbid(unsafe_code)]` w każdym crate; brak powłoki i procesów potomnych; sieć tylko w przycisku „Pobierz dane gry”
  (D61).
- clippy: `-D warnings`, `unwrap_used`, `expect_used`, `panic`, `todo`, `print_stdout` jako `deny`; w parserach
  (`rustred-asm`) dodatkowo `indexing_slicing` i `arithmetic_side_effects`.
- Odczyt: tylko zwykłe pliki (sprawdzenie przed i po otwarciu), limity rozmiaru: `.asm` ≤ 2 MiB, `.png` ≤ 1 MiB,
  `.blk` ≤ 64 KiB, `pokered.sym` ≤ 4 MiB, `.sav` = 32 KiB; `canonicalize` i sprawdzenie, że ścieżka nie wychodzi poza
  katalog pokered (CWE-22, 59, 400, 770).
- Wszystkie indeksy z danych przez `get()`; złe dane → `Result` z czytelnym błędem w UI.
- Zapis: plik tymczasowy w tym samym katalogu + `rename`, uprawnienia `0600` (CWE-377, 732).
- Napisy z `.sav`/JSON czyszczone ze znaków sterujących i ANSI przed wypisaniem (CWE-150).
- Od ETAPU R29 (`.sav`): odczyt `launcher/zapis.rs` przez `read_regular_file` (tylko zwykły plik, limit i dokładnie
  32 KiB), przed wczytaniem przyciskiem #3 `engine::menus::save::validate_sav` (imię, suma `CalcCheckSum`, `wCurMap`,
  drużyna, gatunki, poziomy, torba, pudełko; `proptest` bez paniki); CONTINUE po starcie sprawdza tylko sumę, jak gra
  (przegląd v0.23.0: plik z poprawną sumą i `wCurMap` poza zakresem — gra działa dalej bez paniki, waga niska;
  od R30 `validate_sav` także przy starcie: pola poza zakresem → pusty SRAM, `launcher/zapis.rs::sram_na_start`); zapis atomowy (plik tymczasowy 0600, `sync_all`,
  `rename`, katalog 0700). Bajty z pliku trafiają tylko do pamięci gry (dostęp przez `get()`/`w8`), imiona są
  rysowane kafelkami na ekranie gry — do konsoli nie trafia żaden napis z pliku.

- Od ETAPU R31 (edytor save'ów, D95): plik ze ścieżki z pola — `zapis::wczytaj` (zwykły plik, dokładnie 32 KiB);
  każdy odczyt pola przez `get()`, liczba Pokémonów przycięta do 6, imiona dekodowane tylko przez `charmap` (bez
  znaków sterujących); pola edytora: imię tylko ze znaków `charmap` ≥ $60 bez `@`, 1–7 znaków, pieniądze 0–999999,
  poziom 1–100, gatunek i ruchy tylko z list; przed wczytaniem do gry `validate_sav` + gatunki, ruchy, HP, pozycja na
  mapie; gra przyjmuje zmiany na żywo dopiero po własnej walidacji (`tools::editor_apply`: imiona z `@`, drużyna ≤ 6,
  gatunki 1–190, poziomy 1–100) i tylko do pól imion, pieniędzy i drużyny. Zapis: ścieżka bez znaków sterujących,
  rozszerzenie `.sav`, istniejący katalog, cel nie jest katalogiem ani dowiązaniem; `pliki::zapisz_atomowo` (0600).
  Komunikaty okna czyszczone ze znaków sterujących; `proptest` na dowolnych 32 KiB i dowolnych imionach.

## Znaleziska w poprzedniej wersji (PyRed, Python) — powód tych wymagań

Przegląd kodu PyRed (HEAD `50f323e`) w ETAPIE R0a; PoC na kopii kodu w katalogu tymczasowym, z limitem czasu.

| # | Waga | Plik:linia (PyRed) | Problem + CWE | Jak potwierdzono | Odpowiedź w RustRed |
|---|---|---|---|---|---|
| PY-1 | średnia | `pyred/asm.py:40-46` | `eval` z białą listą znaków przepuszcza `**` i `<<` bez limitu — CWE-400 | `9**9**9`: brak wyniku w 10 s, proces zabity; `1<<10**9`: 141 MB w 0,07 s (liniowo — `1<<10**11` ≈ 12,5 GB) | własny parser wyrażeń z `checked_*` i limitami |
| PY-2 | niska | `pyred/savfile.py:82-84` | odczyt `.sav` bez sprawdzenia typu i rozmiaru — CWE-400, CWE-20 | FIFO bez pisarza: zawieszenie, proces zabity po 5 s | tylko zwykły plik, dokładnie 32 KiB |
| PY-3 | niska | `pyred/savfile.py:75-95` | brak walidacji sumy kontrolnej i zakresów — CWE-20 | 40 000 losowych bajtów przyjęte jako `.sav` (`checksum_ok() = False`) | `CalcCheckSum` i zakresy przy odczycie |
| PY-4 | niska | 7 miejsc zapisu | zapis nieatomowy, uprawnienia 0644 — CWE-732 | 0644 potwierdzone; uciętego zapisu nie odtwarzano | zapis atomowy `0600` |
| PY-5 | niska, do weryfikacji | `pyred/overworld/map.py:26` | etykieta mapy z JSON w ścieżce pliku — CWE-22 | tylko analiza kodu | etykiety tylko z `MapHeaderPointers`, sprawdzenie prefiksu ścieżki |
