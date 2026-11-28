# ETAP R5 — tekst, tabliczki, menu START i przełącznik PAIN/PORSCHE

Data: 2026-11-28.

## Commity

| Hash | Tytuł |
|---|---|
| `74d43dd` | ETAP R5: tekst, tabliczki, menu START, OPTION i przełącznik PAIN/PORSCHE |
| (ten commit) | ETAP R5 — dokumentacja |

## Co zrobiono

- **Silnik tekstu 1:1 z asm**: `TextBoxBorder`, `PlaceString` ze wszystkimi znakami sterującymi (`<PLAYER>`, `<RIVAL>`,
  `<PARA>`, `<CONT>`, `<DONE>`…), `TextCommandProcessor` (`TX_FAR`, `TX_START_ASM`, `TX_LINE`, `TX_PROMPT_BUTTON`…),
  `PrintLetterDelay` z TEXT SPEED (`wOptions`), migające ▼ (`HandleDownArrowBlinkTiming`), przewijanie wierszy.
- **Okno** (`vBGMap1` od `rWY`), `AutoBgMapTransfer`, `VBlankCopyBgMap`, czcionka i ramki ładowane przez VBlank
  (`CopyVideoData(Double)`) z modelem `rLCDC` (D41).
- **Tabliczki, regały, ukryte teksty predef, drzwi na kartę** (`CheckForHiddenEventOrBookshelfOrCardKeyDoor`),
  `DisplayTextID`, `CloseTextDisplay`, `InitMapSprites` po tekście (zestawy sprite'ów map zewnętrznych).
- **Menu START** (`DrawStartMenu`, `HandleMenuInput`, kursory ▶/▷) i **OPTION** (TEXT SPEED, BATTLE ANIMATION, BATTLE
  STYLE). POKéDEX, ITEM, karta trenera, SAVE i drużyna — komunikat w konsoli („kolejny etap”).
- **Dane z pokered**: teksty z makr `macros/scripts/text.asm`, charmap, czcionka, `TextPointers`, `bg_event`,
  `hidden_event`, `BookshelfTileIDs`, `TextPredefs`, arkusze i zestawy sprite'ów, animacje tilesetów, banki z `pokered.sym`.
- **Launcher**: przełącznik **PAIN | PORSCHE** w oknie głównym pod opisem (domyślnie PORSCHE), w Ustawieniach **#24 Szybki tekst**; tryb ustawia
  wszystkie przyspieszacze naraz, przyspieszacz da się przełączyć osobno. Start gry z `InitOptions` (TEXT SPEED MEDIUM)
  i imionami RED/BLUE; komunikaty silnika trafiają do konsoli.

## asm → Rust

[docs/asm-do-rust.md](../asm-do-rust.md) — 24 nowe wiersze procedur, 6 grup danych.

## Jak zweryfikowano

| Kontrola | Wynik |
|---|---|
| `cargo test --workspace` (z `POKERED_DIR`) | **149 testów, 0 nieudanych** (w tym 7 golden trace'ów) |
| Golden **menu START i OPTION** (`menu_start.*`) | **419 klatek × 144 kolumny zgodne**: otwarcie menu, ruch kursora, OPTION (wszystkie trzy opcje, CANCEL), zamknięcie |
| Golden **tekst SNES** (`tekst_snes.*`) | **613 klatek zgodne**: ukryty tekst predef w pokoju Reda, litery co klatkę, ▼, zamknięcie okna |
| Golden **tabliczka Pallet** (`tabliczka_pallet.*`) | **688 klatek zgodne**: tabliczka na mapie zewnętrznej, `InitMapSprites` (2 klatki na sprite), tempo ▼ przy animacji wody |
| Golden R3/R4 (4 trace'y) | dalej zgodne po nagraniu od nowa z kolumnami R5 |
| clippy (z `zrzuty` i bez), rustdoc `-D warnings`, fmt, `cargo deny`, gitleaks | bez uwag |
| Zrzut Ustawień (jasny, ciemny, EN) | wiersze Tryb i Szybki tekst w stylu reszty okna |

Nie sprawdzono: tekstów NPC (etap R6), skryptów tekstowych (sklep, Centrum Pokémon, PC), Szybkiego tekstu w oknie
na żywo (logika ma test jednostkowy) — proszę o próbę: A przy tabliczce w Pallet Town, START → OPTION.

## Rozbieżności i uproszczenia

- Pętle bez `DelayFrame` (czekanie na przycisk, menu): jeden obrót z odczytem `Joypad` na klatkę + stała liczba obrotów
  migania ▼ — 42 na klatkę, 40 przy animacji kafelków (D40).
- Rysowanie OPTION przerywane VBlankiem w stałym miejscu (D42).
- `InitMapSprites` na mapach wewnętrznych: sloty NPC puste do R6 (D43).
- `hTextID` ($FF8C) i `hDownArrowBlinkCount1/2` bez kolumn w golden — bajty robocze wielu procedur (D44).
- Dźwięki (`SFX_PRESS_AB`, litery), liczby BCD/`TX_NUM` (komunikat w konsoli) — kolejne etapy.

## Bezpieczeństwo

Nowych znalezisk nie ma. Parsery tekstów, sprite'ów i ukrytych obiektów mają limity i testy (w tym `proptest`); znaki
sterujące z komunikatów silnika czyści konsola (CWE-150); nieznane bajty tekstu kończą tekst zamiast paniki.
