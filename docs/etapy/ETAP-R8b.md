# ETAP R8b — wybór startera

Data: 2026-11-29.

## Commity

| Hash | Tytuł |
|---|---|
| `4cbb263` | ETAP R8b: wybór startera, strona Pokédexu, przezwisko i wyzwanie rywala |
| (ten commit) | ETAP R8b — dokumentacja |

## Co zrobiono

- **Poké Balle** (`OaksLabSelectedPokeBallScript`): przed mową Oaka „Those are POKé BALLs”, po starterze „last
  POKéMON”; w trakcie wyboru Oak patrzy w dół, rywal w prawo, **strona Pokédexu** (`StarterDex`/`ShowPokedexData`:
  ramka, nazwa, gatunek, numer, odbity obrazek, krzyk, wzrost, waga, opis z `dex`), `ReloadMapData`, „So! You want…”,
  **menu YES/NO** (`DisplayTwoOptionMenu`), chowanie Poké Balla, „energetic”, „received” z dźwiękiem.
- **`AddPartyMon`**: OT, przezwisko (`AskName`: YES/NO i **ekran `NAME_MON_SCREEN`** z ikoną i nazwą gatunku, 10 znaków),
  `GetMonHeader`, flagi Pokédexu, DV z `Random`, `CalcStat`/`CalcStats`, `CalcExperience`, `WriteMonMoves`, PP z `Moves`.
- **Rywal** (kroki 8–11): droga do Poké Balla zależna od startera i pozycji, „I'll take this one!”, „received”,
  `EVENT_GOT_STARTER`; przy `wYCoord` = 6 „I'll take you on!” i podejście (`FindPathToPlayer`). Krok 11 zapisuje
  w konsoli `[R10]` i nie zaczyna walki (D59).
- **Dane z pokered**: nazwy, `PokedexOrder`, `BaseStats`, wpisy i opisy Pokédexu, ruchy z poziomami, `Moves`,
  `GrowthRateTable`, ikony drużyny, grafika Pokédexu.
- **Czas pracy z emulatora (D60)**: VBlank w `CalcStat` (nowa linia trace'u), w `_Joypad` po `AddPartyMon`, zerowanie
  `wSpriteFlipped` przy dekompresji odbitego obrazka; dźwięk `get_key_item` 121 klatek.

## Jak zweryfikowano

| Kontrola | Wynik |
|---|---|
| `cargo test --workspace` (z `POKERED_DIR`) | **187 testów, 0 nieudanych** (w tym 15 golden trace'ów) |
| Golden **starter** | **10920 klatek** od włączenia konsoli: Pokédex, YES, bez przezwiska, rywal, wyzwanie i podejście |
| Golden **przezwisko** | **10428 klatek**: przezwisko „AAAAAAAAAA” na ekranie wpisywania |
| Pozostałe 13 trace'ów | zgodne (5 od włączenia konsoli nagrane od nowa — nowe kolumny drużyny i Pokédexu) |
| Obraz (`rustred-headless intro --skrypt`) | strona Pokédexu, YES/NO, ekran przezwiska, rywal — jak w oryginale |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, gitleaks | bez uwag |

Nie sprawdzono: SQUIRTLE'A i BULBASAURA (czas dekompresji odbitego obrazka i krzyk tylko z tabel tytułu), drogi rywala
z innych pozycji gracza, gry w oknie launchera wzrokowo.

## Rozbieżności i uproszczenia

- Miejsca VBlanków w `AddPartyMon` w testach z emulatora, w grze przybliżone (D60); dźwięk pominięty.
- Flagi TM/HM i wskaźniki obrazków w `wMonHeader` zerowe (nie trafiają do drużyny); drużyna przeciwnika — etapy walk.

## Bezpieczeństwo

Nowych znalezisk nie ma. Nowe dane gatunków i ruchów czytane z limitami (`Result`, bez paniki); nowa linia trace'u
parsowana z limitem liczby wpisów.
