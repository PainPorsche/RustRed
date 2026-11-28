# ETAP R2 — fundament sprzętowy

Data: 2026-11-27.

## Commity

| Hash | Tytuł |
|---|---|
| `d598f34` | ETAP R2: zegar, DelayFrame, joypad, palety i Random w rustred-core |
| `6aa2b8f` | ETAP R2: bezpieczny parser pokered w rustred-asm |
| `dc99355` | ETAP R2: mapy, tilesety i render tła do PNG |
| (ten commit) | ETAP R2 — dokumentacja |

## Co zrobiono

- **Zegar** (`core::clock::FrameClock`): stały krok 59,7275 kl./s liczony w liczbach całkowitych (ns × `CPU_HZ`), bez
  dryfu — test: 70 224 s = dokładnie 4 194 304 klatki; limit nadrabiania 4 klatki × prędkość.
- **`DelayFrame` jako `async`/`.await`** (`core::exec`, decyzje D12 i D18): własny wykonawca bez `unsafe` i bez tokio;
  procedury gry mają pamięć na wyłączność, host używa portu z polami `Cell`.
- **Joypad 1:1**: `ReadJoypad`, `Joypad`/`_Joypad`, `DiscardButtonPresses`, `TrySoftReset`, `JoypadLowSensitivity`.
- **Pamięć gry** (`core::mem::Gb`): HRAM/WRAM/I/O nazwane jak etykiety, adresy z `pokered.sym`, tabela `SYMBOLS`,
  `wTileMap`, `wOverworldMap`, `wSurroundingTiles`, model `rDIV`, rejestrator `Trace`.
- **Palety i fade'y**: `GBPalNormal`, `GBPalWhiteOut`, `Delay3`, `LoadGBPal`, cztery fade'y z `rOBP1`.
- **Losowość**: `Random`/`Random_` z flagą przeniesienia (D21) i modelem `rDIV` (D22).
- **Czas gry**: `TrackPlayTime`, `CountDownIgnoreInputBitReset`.
- **Mapa i widok**: `LoadTileBlockMap`, `DrawTileBlock`, `LoadCurrentMapView`, `event_displacement`; render tła z
  `wTileMap` i `rBGP`.
- **Bezpieczny parser pokered** (`rustred-asm`): odczyt plików z limitami, parser wyrażeń RGBDS bez `eval`, stałe
  i makra `const_*`, warunki `IF`, palety, `pokered.sym`, mapy (z „przelaniem” bloków), tilesety (PNG, `.bst`).
- **`rustred-headless`**: `render` (PNG) i `pomiar`.

## asm → Rust

Pełna tabela: [docs/asm-do-rust.md](../asm-do-rust.md) (20 procedur i 7 grup danych w tym etapie).

## Jak zweryfikowano

| Kontrola | Wynik |
|---|---|
| `cargo test --workspace` | 90 testów, 0 nieudanych: 40 w `core`, 37 jednostkowych w `asm` (w tym `proptest`), 5 na prawdziwym pokered, 8 regresji bezpieczeństwa |
| Testy liczby klatek | `DelayFrames(8)` = 8, `DelayFrames(0)` = 256, fade'y 32 i 24 klatki z właściwą paletą w każdej klatce, soft reset po 16 klatkach, `JoypadLowSensitivity`: zgłoszenia w klatkach 0, 30, 35, 40 |
| Zgodność z pokered (test integracyjny) | bity `PAD_*`, `BIT_*`, rejestry `rBGP/rOBP0/rOBP1/rDIV` z `hardware.inc`; adresy wszystkich 41 zmiennych modelu z `pokered.sym`; palety; wszystkie pliki `constants/*.asm` (ponad 3000 stałych); 223 mapy i 24 tilesety |
| Render vs PyRed | PalletTown (5, 6), ViridianCity (23, 26), RedsHouse2F (3, 6), Route1 (9, 30): **0 różnych pikseli** z 23 040 (PyRed na kopii kodu, bez sprite'ów) |
| Render vs emulator | RedsHouse2F (3, 6) vs zrzut PyBoy z PyRed (`docs/ref/ref_02_pokoj_reda.png`, 320×288 z wygładzaniem): 52 różne piksele z 22 656 poza sprite'em gracza — **wszystkie na krawędziach obiektów**, czyli artefakt wygładzenia zrzutu; żaden kafelek się nie różni |
| Kolejność działań RGBDS vs Python | 760 wyrażeń `DEF` z `constants/`: 0 różnic (4 pominięte z `LOW`/`HIGH`) — PyRed nie miał przez `eval` błędów w stałych |
| `cargo clippy -D warnings`, `cargo doc -D warnings`, `cargo fmt --check` | bez uwag |
| `cargo deny check` | advisories, bans, licenses, sources — ok |
| `cargo audit` | 63 crate'y w `Cargo.lock`, 0 podatności |

Zrzuty i skrypty porównań leżały w katalogu tymczasowym poza repo; zrzuty z `rustred-headless` — w `zrzuty/` (w `.gitignore`).

## Pomiary: Python (PyRed) vs Rust (RustRed)

Ten sam Mac (Intel), PyRed na kopii kodu (Python 3.14.7, pygame-ce 2.5.8), RustRed `--release`, 1200 klatek, 3 przebiegi.

| Co | PyRed | RustRed |
|---|---|---|
| Start do pierwszej klatki | `import pygame` 385 ms + `import pyred.engine` 118 ms + mapa 48 ms; potem leniwie: każda nowa mapa 7–12 ms, pierwszy tekst 226 ms | **~40–43 ms** na wczytanie *wszystkiego* (stałe, palety, 223 mapy, 24 tilesety); cały proces 0,06 s, 2,2 MB RAM |
| Render tła 160×144 | 0,075 ms (z pamięcią podręczną bloków) + konwersja PPM 0,18 ms + Tk 3,39 ms | **0,016 ms** (bez pamięci podręcznej) |
| Logika klatki | 0,060 ms (cały `OverworldLoop`) | 0,0001 ms — **tylko VBlank + `JoypadLowSensitivity`**; uczciwe porównanie po przeniesieniu `OverworldLoop` w R3 |

## Rozbieżności z Game Boyem i z PyRed

Poprawione względem PyRed (zachowanie jak w asm):
- `TrySoftReset` czeka klatkę i woła `Joypad` od nowa; licznik `hSoftReset` nie wraca do 16 po puszczeniu (PyRed zerował przyciski).
- `CountDownIgnoreInputBitReset` czyści też `BIT_UNKNOWN_5_1/5_2` i zeruje `hJoyHeld/Pressed`, gdy joypad był wyłączony.
- Fade'y ustawiają też `rOBP1`; `LoadGBPal` uwzględnia `wMapPalOffset`.
- `DelayFrames(0)` = 256 klatek.
- Losowość z `Random_` (zamiast modułu `random` Pythona), z flagą C jak w VBlank.

Znane uproszczenia (opisane w rustdoc):
- `rDIV` z modelu (D22): losowość deterministyczna, ale nie ta sama sekwencja co na GB — wstrzykiwanie z golden trace'u w R3.
- VBlank: bez przewijania (`hSCX/hSCY`), kopiowania BG map, OAM DMA i dźwięku.
- `LoadTileBlockMap` bez pasków sąsiednich map (połączenia map poza zakresem).
- Render: bez sprite'ów, bez przewijania w trakcie kroku, kafelki od $60 (tekst) jako kolor 0.
- Przypadki wymagające bajtów ROM-u spoza danych (D28) dają bezpieczny wynik.

## Przyspieszenia (QoL)

`FrameClock::set_speed` obsługuje 2× i 4× (decyzja #9: wybór w Ustawieniach, trzymana spacja = 4×). Domyślnie 1×;
przycisk w launcherze — R3.

## Bezpieczeństwo

Nowych znalezisk nie ma. Testy regresji `crates/asm/tests/bezpieczenstwo.rs` zamykają znaleziska PY-1 (wyrażenia
`9**9**9**9`, `1<<10**10` → błąd w < 100 ms) i PY-2 (FIFO, `/dev/zero` → odrzucone), a także symlinki poza katalog
pokered, `..`, za duże pliki, pliki nie-UTF-8 i znaki sterujące w komunikatach błędów.
