# ETAP R4 — warpy, przejścia map i LOKACJE

Data: 2026-11-27.

## Commity

| Hash | Tytuł |
|---|---|
| `3c96dce` | ETAP R4: warpy, przejścia między mapami i LOKACJE |
| (ten commit) | ETAP R4 — dokumentacja |

## Co zrobiono

- **Warpy 1:1 z asm**: schody i drzwi (`CheckWarpsNoCollision` z dodatkowym `Joypad`, `CheckWarpsCollision`,
  `WarpFound2`), wyjścia `LAST_MAP` z `wLastMap`, ściemnienie `GBFadeOutToBlack`, pół sekundy bez wejścia, krok wyjścia
  z drzwi (`PlayerStepOutFromDoor` przez `RunNPCMovementScript`).
- **Wczytanie mapy**: `EnterMap`, `LoadMapData` (4 klatki na grafikę gracza po włączeniu LCD), `LoadMapHeader`
  (nagłówki połączeń w WRAM, warpy, `wNumSprites`), `LoadTilesetHeader` z `LoadDestinationWarpPosition`,
  `ClearVariablesOnEnterMap`.
- **Połączenia map** (`CheckMapConnections`): nowe współrzędne i wskaźnik widoku z nagłówka, `OverworldLoopLessDelay`;
  `LoadTileBlockMap` czyta paski z WRAM.
- **Model klatek** (D36): lag kroku zależy od liczby NPC na mapie; przy przejściu przez połączenie VBlank przerywa
  wczytanie po wypełnieniu bufora ramką.
- **LOKACJE** (#21): 220 miejsc z grafu warpów, wyszukiwarka, teleport (D39).
- **Poprawka z R3**: długość paska sąsiedniej mapy z ujemnym przesunięciem (`_len − _src`).

## asm → Rust

[docs/asm-do-rust.md](../asm-do-rust.md) — 18 nowych wierszy procedur i 3 grupy danych.

## Jak zweryfikowano

| Kontrola | Wynik |
|---|---|
| `cargo test --workspace` (z `POKERED_DIR`) | **132 testy, 0 nieudanych** (w tym 4 golden trace'y) |
| Golden **dom Reda** (`dom_reda.*`) | **834 klatki × 120 kolumn zgodne**: schody 2F→1F, drzwi na zewnątrz z krokiem wyjścia, wejście przez drzwi z zewnątrz, ponowne wyjście; ściemnienia, 4 klatki kopii grafiki, `wLastMap`, `wIgnoreInputCounter` |
| Golden **połączenia** (`polaczenia.*`) | **412 klatek zgodne**: Pallet Town → Route 1 i z powrotem; nagłówki połączeń, `#wOverworldMap` (paski map), wskaźnik widoku, klatka przerwania wczytania |
| Golden R3 (Pallet Town, Route 1) | dalej zgodne po nagraniu od nowa z nowymi kolumnami |
| Nagranie po zmianach narzędzia | wszystkie 4 pliki CSV identyczne bajt w bajt |
| clippy, rustdoc, fmt, `cargo deny`, gitleaks | bez uwag |

Nie sprawdzono: teleportów LOKACJI na wszystkich 220 mapach (lista i start policzone, przejście ręczne — proszę o próbę),
map z NPC wymagających skryptów (np. Oak na północy Pallet Town — skrypty map to kolejny etap).

## Pomiary

Logika klatki `OverworldLoop` śr. 0,0002 ms, obraz LCD 0,08 ms (bez zmian względem R3); wczytanie mapy przy warpie bez
zauważalnego kosztu (całe dane w pamięci).

## Rozbieżności i uproszczenia

- Model kosztu klatki (D36) jest potwierdzony na 4 mapach; mapy z wieloma NPC i skryptami mogą mieć inne klatki lag —
  następne golden trace'y (etap NPC) to sprawdzą.
- `$FF8B` (D37): zapisy numeru banku ROM pominięte.
- Pominięte do kolejnych etapów: NPC (dane obiektów, `InitMapSprites`), tabliczki, skrypty map, dzikie Pokémony
  (`LoadWildData`), muzyka i dźwięki, animacje lotu i padów teleportu, wymuszony rower/Surf, czas pracy przy wyłączonym
  LCD (po stronie hosta nowa mapa pojawia się od razu po ściemnieniu).
- LOKACJE: 220 pozycji wobec 221 w PyRed (D39).

## Bezpieczeństwo

Nowych znalezisk nie ma. Nowe parsery (`warp_event`, listy kafelków, tabele wskaźników, `fly_warp`) mają limity i testy
`proptest`; arytmetyka makra `connection` przez `checked_*`. Teleport z launchera przechodzi przez `Mutex` bez paniki;
wyszukiwarka blokuje wysyłanie klawiszy do gry.
