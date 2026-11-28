# ETAP R3 — chodzenie klatka w klatkę

Data: 2026-11-27.

## Commity

| Hash | Tytuł |
|---|---|
| `8fe1693` | ETAP R3: OverworldLoop, kolizje, półki i golden trace z emulatora |
| `6bd7ef9` | ETAP R3: obraz LCD ze sprite'ami i minimalny launcher |
| (ten commit) | ETAP R3 — dokumentacja |

## Co zrobiono

- **Chodzenie po mapie 1:1 z asm**: `OverworldLoop` (dwie klatki na iterację, obrót o 180° w miejscu, chodzenie
  w miejscu przy ścianie, liczenie kroków), `JoypadOverworld` z symulowanymi przyciskami, `CollisionCheckOnLand`,
  `CheckTilePassable`, pary kafelków (z błędem odczytu tabeli z oryginału), `HandleLedges` i `_HandleMidJump`,
  `AdvancePlayerSprite` z przewijaniem `hSCX/hSCY` i przerysowaniem wiersza/kolumny w VBlank, `UpdatePlayerSprite`
  (animacja co 4 wywołania, trawa zasłaniająca nogi), `DetectCollisionBetweenSprites`, pełny `PrepareOAMData`,
  `RedrawRowOrColumn`, OAM DMA, `CopyVideoDataDouble`, paski sąsiednich map w `LoadTileBlockMap`.
- **Klatka „lag”**: na GB `LoadCurrentMapView` w pierwszej iteracji kroku nie mieści się w klatce, więc krok trwa
  17 klatek (przy skoku z półki 16). Port odtwarza to przerwaniem VBlank w środku procedury (D32).
- **Model pamięci**: dostęp po adresie GB do każdej zmiennej (tabela `SYMBOLS` z długościami, aliasy), `vBGMap0`,
  kafelki sprite'ów, OAM, flagi zdarzeń; wstrzykiwanie `hRandomAdd/Sub` w testach (D11).
- **Golden trace**: narzędzie `rustred-golden` (emulator `boytacean`, D29) wykonuje skrypt wejść na ROM-ie z pokered
  i zapisuje 64 kolumny RAM na klatkę. Test portu buduje stan z chwili `start` i porównuje każdą kolumnę w każdej
  klatce. Format i zasady nagrań: D31.
- **Obraz LCD**: tło z przewinięciem i sprite'y (odbicia, palety, przezroczystość, priorytet trawy, 10 sprite'ów
  na linię), liczony na początku VBlank i oddawany przez `HostPort` (D34).
- **Launcher `rustred`** (`eframe`/`egui`, D30): gra w osobnym wątku w stałym kroku, sterowanie z klawiatury i przyciski
  z R0b, które działają na tym etapie (tabela niżej). Start w pokoju Reda (D35).

### Przyciski launchera w R3

| # (R0b) | Element | Stan |
|---|---|---|
| 1 | ▶ Odpal grę (tylko panel boczny) | działa |
| 5 | ■ Zatrzymaj grę (tylko panel boczny) | działa |
| 6 | ⏸ Pauza / ▶ Graj dalej | działa |
| 9 | Prędkość 1×/2×/4× w Ustawieniach, trzymana spacja = 4× | działa |
| 12 | Powiększenie 1–4× w Ustawieniach, domyślnie 3× | działa |
| 23 | Konsola gry + Wyczyść | działa (komunikaty startu, błędy danych, soft reset) |
| — | tryb ciemny, PL/EN, O projekcie, Zakończ | działa |
| 2, 3, 4, 10, 11, 13, 16–21, 24, 25, 27–29, PAIN/PORSCHE | zapis/odczyt, Walkthrough, osobne okno, kolejka kroków, nakładka F1, teleporty, LOKACJE, edytor, przyspieszacze | dojdą razem z funkcjami gry (bez pustych przycisków) |

Sterowanie: strzałki/WASD — ruch, Z/J — A, X/K — B, Enter — START, Backspace/Shift — SELECT (egui nie odróżnia lewego
i prawego Shift), trzymana spacja — 4×.

## asm → Rust

Pełna tabela: [docs/asm-do-rust.md](../asm-do-rust.md) (w tym etapie 27 wierszy procedur i 5 grup danych).

## Jak zweryfikowano

| Kontrola | Wynik |
|---|---|
| `cargo test --workspace` (z `POKERED_DIR`) | **125 testów, 0 nieudanych**: 64 jednostkowe w `core`, 43 w `asm`, 8 regresji bezpieczeństwa, 5 na prawdziwym pokered (w tym ok. 60 stałych R3 i adresy wszystkich symboli modelu), 2 golden trace'y, 2 w launcherze, 1 w narzędziu golden |
| Golden trace **Pallet Town** (`crates/core/tests/golden/pallet_town.*`) | **626 klatek × 64 kolumny zgodne z emulatorem**: kroki we wszystkich kierunkach, obroty, chodzenie w miejscu przy tabliczce i drzewach, skos, B, szybkie stuknięcia, obrót o 180° z postoju; 18 klatek lag z przerwaną kopią widoku (sprawdzone osobno, D32) |
| Golden trace **Route 1** (`crates/core/tests/golden/route1.*`) | **494 klatki × 64 kolumny zgodne**: trawa zasłaniająca nogi (priorytet zmienia się w 3. klatce kroku), kolizja z półką od dołu, skok przez półkę (16 klatek kroku, cień w OAM 36–39, `Delay3`), paski Pallet Town w widoku; 16 klatek lag |
| Kolumny trace'ów | przyciski, losowość, `hSCX/hSCY`, `rSCX/rSCY`, palety, tryb i cel przerysowania, mapa, `wWalkCounter`, współrzędne i połówki bloku, kierunki, `wCheckFor180DegreeTurn`, `wMiscFlags`, `wMovementFlags`, `wStatusFlags5`, `wJoyIgnore`, wskaźniki widoku i VRAM, przesunięcia od warpu, symulowane przyciski, skok, kafelek przed graczem, licznik kroków, 13 pól `wSpritePlayerStateData1`, 8 pól `…Data2`, skróty OAM gracza i cienia, `wTileMap` i widocznego okna `vBGMap0` |
| ROM do nagrań | SHA-1 `ea9bcae…9a48b9a` = `roms.sha1` w pokered (sprawdzane przez narzędzie) |
| Narzędzie golden | wektory FIPS 180-4 dla SHA-1; błąd synchronizacji wejść (VBlank *k* czytał przyciski klatki *k+1*) znaleziony i poprawiony przed nagraniem trace'ów |
| Launcher | test wątku gry: ok. 60 klatek w 1 s (tempo GB), obraz oddany, konsola; okno uruchomione na 6 s bez błędów |
| `cargo clippy -D warnings`, `cargo doc -D warnings`, `cargo fmt --check` | bez uwag |
| `cargo deny check` | advisories, bans, licenses, sources — ok (wyjątki D29, D30) |
| `cargo audit` | 0 podatności; 1 dopuszczone ostrzeżenie (`chrono` bez opiekuna, tylko narzędzie golden) |
| gitleaks | brak wycieków |

Czego nie sprawdzono: interaktywnej gry w oknie oczami (okno uruchomione tylko automatycznie — proszę o próbę),
budowania na Linuksie i Windowsie oraz CI (przygotowane, nieuruchomione; okno na Linuksie wymaga bibliotek X11/Wayland
i OpenGL). W CI golden testy pomijają się bez kopii pokered.

## Pomiary: Python (PyRed) vs Rust (RustRed)

Ten sam Mac (Intel), RustRed `--release`, 2400 klatek, 3 przebiegi (`rustred-headless pomiar`).

| Co | PyRed | RustRed |
|---|---|---|
| Logika klatki (`OverworldLoop`, chodzenie) | 0,060 ms | **0,0002–0,0003 ms** (p95 0,0007 ms) |
| Obraz klatki | 0,075 ms render + 3,57 ms konwersja PPM i Tk | **0,08–0,10 ms** pełny obraz LCD (tło z przewinięciem + sprite'y, bez pamięci podręcznej) |
| Wczytanie danych | leniwie, skoki 7–226 ms | **ok. 40 ms** całość, raz |
| Launcher | — | 55 MB RAM, 0,26 s CPU przez 8 s bez uruchomionej gry |
| Golden trace (1120 klatek, z wczytaniem danych) | — | 0,45 s; emulator ok. 2500 kl./s |

## Rozbieżności z Game Boyem i z PyRed

Zgodne z GB, a inne niż w PyRed:
- krok trwa 17 klatek (klatka lag), skok 16; początek skoku trwa klatkę dłużej (kopia grafiki cienia w VBlank),
- sprite'y są o klatkę za stanem gry (LCD pokazuje OAM skopiowany przez DMA przed `PrepareOAMData`),
- priorytet trawy zmienia się w 3. klatce kroku (kafelek pod lewym dolnym rogiem sprite'a),
- przy brzegu mapy widać pas sąsiedniej mapy (PyRed: ramka bloków obramowania),
- stuknięcie krótsze niż klatka liczy się raz (PyRed: trzy odczyty — mogło zamienić obrót w krok).

Znane uproszczenia (opisane w rustdoc):
- bajt, na którym VBlank przerywa kopię `wTileMap`, zależy od cykli procesora — port przerywa po całej kopii (D32);
  model kosztu klatki: lag po pełnym `CollisionCheckOnLand` (potwierdzony dla zwykłych kroków i skoku),
- brzeg mapy działa jak ściana, dopóki nie ma przejść między mapami (D33),
- poza zakresem R3 (kolejne etapy): skrypty map, teksty i menu START (A i START wykonują kod do `DisplayTextID`),
  ukryte obiekty, tabliczki, warpy, przejścia map, NPC, walki, Safari, trucizna poza walką, Surf, rower, dźwięk,
  animacja wody i kwiatów (`UpdateMovingBgTiles`), okno (`rWY`), kafelki tekstu w obrazie,
- golden trace'y nagrywane z NPC unieruchomionymi `poke`, bez Oaka na północy Pallet Town i bez dzikich walk (D31).

## Przyspieszenia (QoL)

| Przyspieszenie | Jak wyłączyć |
|---|---|
| Prędkość 2× / 4× (Ustawienia) | Ustawienia → Prędkość 1× (domyślnie) |
| Trzymana spacja = 4× | nie trzymać spacji |

Oba tylko przyspieszają zegar — liczba klatek i logika są takie same jak przy 1×.

## Bezpieczeństwo

Nowych podatności w kodzie projektu nie znaleziono. Nowe powierzchnie i ich ochrona:

| Waga | Miejsce | Problem + CWE | Scenariusz | Jak potwierdzono | Poprawka / stan |
|---|---|---|---|---|---|
| informacyjna | `crates/golden` (`boytacean` 0.15.0) | zależność czasu budowania `chrono` bez opiekuna (RUSTSEC-2026-0543), build script uruchamia `rustc`, `unsafe` w module diagnostyki, w źródłach obrazy boot ROM — CWE-1104 | przejęta zależność narzędzia wykonuje kod przy budowaniu na maszynie dewelopera | `cargo deny`, `cargo audit`, przegląd źródeł crate'a | narzędzie poza wydaniami (jawna lista binarek w `release.yml`), wyjątek w `deny.toml` z powodem, D29 |
| informacyjna | `release.yml:66` | kopiowanie binarek wzorcem `rustred*` mogło spakować `rustred-golden` (z emulatorem) do wydania | build w jobie wydania z innymi binarkami w `target/release` | przegląd workflowu | jawna lista `rustred`, `rustred-headless` |
| informacyjna | `deny.toml` | `eframe` → `winit` ciągnie `tokio` (zakazany) i fonty na licencjach OFL/UFL | — | `cargo deny check` | `tokio` tylko na WebAssembly (graf ograniczony do platform wydań); wyjątek licencji tylko dla `epaint_default_fonts` (D30) |

Parsery nowych danych (tabele, `connection`, skrypty wejść, trace'y) mają limity i testy `proptest`; arytmetyka na
danych pokered przez `checked_*`; launcher bez sieci, schowka, otwierania linków i zapisu plików.
