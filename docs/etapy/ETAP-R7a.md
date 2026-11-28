# ETAP R7a — włączenie konsoli, intro, ekran tytułowy i menu główne

Data: 2026-11-28.

## Commity

| Hash | Tytuł |
|---|---|
| `d129932` | ETAP R7a: włączenie konsoli, intro, ekran tytułowy i menu główne |
| (ten commit) | ETAP R7a — dokumentacja |

## Co zrobiono

- **Włączenie konsoli 1:1 z asm**: `Init` (czyszczenie pamięci, `LCDC_DEFAULT`), `LoadSGB`/`CheckSGB` na DMG (47 klatek
  busy-wait, w tym 39 bez odpytywania joypada), `PlayIntro`: ekran copyright (180 klatek), czarne paski, logo Game Freak
  ze spadającą gwiazdą i falami gwiazdek, walka Nidorino z Gengarem (`IntroMoveMon`, `AnimateIntroNidorino`,
  `CopyTileIDsFromList`); A/START przerywa jak w oryginale (`CheckForUserInterruption`).
- **Ekran tytułowy**: odbicie logo (`hSCY`), wjazd „Red Version” efektem rastrowym `rSCX`, Charmander, zjazd i wjazd
  Pokémona (`TitleScroll`), podskok Poké Balla, losowe Pokémony z `TitleMons`, krzyk, wybielenie.
- **Menu główne bez zapisu**: NEW GAME / OPTION, B wraca do tytułu, OPTION z menu głównego.
- **Pełny model VRAM**: 384 kafelki `vChars0–2`, cały `rLCDC` (mapa tła i okna, blok kafelków), render z VRAM;
  tileset trafia do `vChars2` jak w `LoadTilesetTilePatternData`.
- **Dane intro z pokered**: PNG przekształcone jak w `Makefile` (`--columns`, `tools/gfx --remove-duplicates --preserve`,
  `--trim-whitespace`) — test: bajt w bajt równe `.2bpp`/`.1bpp` z `make`; tabele z `db`, `dbsprite`, `next`.
- **Launcher**: „Odpal grę” startuje od ekranu copyright, soft reset wraca do tytułu. NEW GAME do czasu R7b zaczyna
  w pokoju Reda z imionami RED/BLUE (opcje z OPTION zostają). Karta stanu pokazuje mapę dopiero w grze.
- **Narzędzia**: `rustred-golden nagraj … --pc PLIK` (adres przerwanego kodu w każdej klatce — diagnoza klatek „lag”),
  `start wlaczenie` w skryptach, `rustred-headless intro --klatki N --out …`.

## Jak zweryfikowano

| Kontrola | Wynik |
|---|---|
| `cargo test --workspace` (z `POKERED_DIR`) | **170 testów, 0 nieudanych** (w tym 10 golden trace'ów) |
| Golden **wlaczenie** (bez przycisków) | **1496 klatek** × kolumny R3–R6 + `rLCDC`, VRAM (`#vChars0–2`, `#vBGMap0/1`), `#oam`, zmienne intro — zgodne: SGB, copyright, gwiazda, walka, tytuł, zjazd Charmandera, Poké Ball |
| Golden **menu_glowne** | **1810 klatek** zgodnych: A w locie gwiazdy i w walce, START na tytule, krzyk, menu, OPTION (TEXT SPEED), B do tytułu, NEW GAME |
| Golden R3–R6 (8 trace'ów) | zgodne po refaktorze VRAM |
| Powtórne nagranie | wszystkie 10 plików CSV identyczne bajt w bajt |
| Obraz (`rustred-headless intro`) | copyright, logo GF z gwiazdą, gwiazdki, walka, tytuł z logo, wersją i Charmanderem — zgodne z oryginałem |
| clippy (z `zrzuty` i bez), rustdoc `-D warnings`, fmt, `cargo deny`, gitleaks | bez uwag |

Nie sprawdzono: losowej zmiany Pokémona na tytule golden trace'em (±1 klatka zależna od muzyki, D49), UP+SELECT+B na
tytule (kasowanie zapisu — R11), launchera wzrokowo w oknie (UI bez zmian; sprawdzony automatycznym testem wątku gry).

## Rozbieżności i uproszczenia

- Dekompresja obrazków i krzyki: czas z tabel zmierzonych w emulatorze dla 16 Pokémonów z tytułu (D49); dźwięku nie ma.
- `CopyDebugName`: 6 bajtów kodu ROM-u za `"SONY@"` → zera (D50).
- Klatka „lag” w OPTION zależy od wywołującego (D51); SGB, palety SGB, zapis — R11/R12.

## Bezpieczeństwo

Nowych znalezisk nie ma. Nowe parsery (`dbsprite`, `next`, `"@"`, tilemapy `.tilemap` z limitem 64 KiB i rozmiarem
49 bajtów, obrazki ≤ 7×7 kafelków, ≤ 32 Pokémonów z tytułu) zwracają `Result`; testy `proptest` dla `dbsprite`/`next`
i przekształceń kafelków. Plik `--pc` zapisywany atomowo.
