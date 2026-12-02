# ETAP R14 — ruchy kopiujące i nieposłuszeństwo

Data: 2026-12-02. Decyzja: D78.

## Commity

| Hash | Tytuł |
|---|---|
| `df893e1` | ETAP R14: Mirror Move, Metronome, MIMIC, nieposłuszeństwo |
| (ten commit) | ETAP R14 — dokumentacja |

## Co zrobiono

- **Podział (D78, D71)**: Transform i Substitute (grafika obrazka Pokémona) przeniesione do R15, dalsze kroki o jeden
  wyżej (R16–R22); odwołania `[R…]` w kodzie i dokumentach przepisane.
- **Mirror Move** (`MirrorMoveCopyMove`, `ReloadMoveData`, `IncrementMovePP`): ostatni ruch celu
  (`wEnemyUsedMove` / `wPlayerUsedMove`), „The MIRROR MOVE failed!” przy zerze (pierwsza tura, sen) albo Mirror Move.
- **Metronome** (`MetronomePickMove`): animacja METRONOME, losowanie z pominięciem 0, METRONOME i ≥ STRUGGLE.
- **Powrót do `Check…NeedsToChargeUp`**: nowy punkt `Resume::NeedsToChargeUp` i wynik `Tail` z `execute_move_tail`
  (pętla w `execute_player_move` / `execute_enemy_move`; skopiowany ruch dwuturowy ładuje się normalnie).
- **MIMIC** (`MimicEffect`): 50 klatek, test celności, menu ruchów przeciwnika (`wMoveMenuType` = 1, ramka w (0,7),
  „WHICH TECHNIQUE?”, tylko ↑↓A), ruch w miejscu MIMIC, „learned …!”; przeciwnik losuje.
- **Nieposłuszeństwo** (`CheckForDisobedience`): inny OT i poziom ponad limit odznak — wszystkie gałęzie asm
  (posłuszny, inny ruch z „instead,”, drzemka, „won't obey!” z raną w siebie, cztery teksty „nic nie robi”).
- **Wyrocznie VBlank**: `CheckTargetSubstitute`, `DrawEnemyHUDAndHPBar.skipPrintLevel`,
  `PrintStatusConditionNotFainted` (HUD przeciwnika), `callfar PlaceEnemyHUDTiles` (`Bankswitch`, HL = $6919).

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `cargo test --workspace` z `POKERED_DIR` | **223 testy, 0 nieudanych** | lokalnie |
| `cargo test --workspace` na czystym klonie pokered (`3c81434`, bez `make red`) | 223 testy, 0 nieudanych | lokalnie |
| Golden **dziki_kopiujace** (nowy) | **9211 klatek**: Mirror Move (porażka w 1. turze, kopia TACKLE z krytykiem), Metronome (AGILITY, LEECH SEED, REST, DREAM EATER, LEECH LIFE), MIMIC (menu, wybór TAIL WHIP, użycie), zwycięstwo do zamknięcia tekstu EXP | lokalnie |
| Golden **dziki_nieposluszenstwo** (nowy) | **8557 klatek**: poziom 40, inny OT — „ignored orders!”, „won't obey!” + rana w siebie, „turned away!”, „is loafing around.”, inny ruch („used instead, TACKLE!”) ×2, posłuszne SCRATCH, porażka | lokalnie |
| Pozostałe 32 golden | zgodne | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| CI | — | nie uruchomiono (commity lokalne) |

Nie sprawdzono trace'em: drzemki z nieposłuszeństwa („began to nap!” — nie wylosowała się), Mirror Move, Metronome
i MIMIC przeciwnika (dzikie Pokémony z Route 1 ich nie znają), Metronome losującego Mirror Move, awansu po walce
z ruchem kopiującym; gry w oknie wzrokowo.

## Rozbieżności i uproszczenia

- Nowe miejsca VBlank działają tylko w testach; w grze ich brak — gra bywa o klatkę szybsza niż Game Boy (jak
  D57/D64/D67/D73/D75/D77).
- VBlank w `_Divide` w `CalcLevelFromExperience` przy awansie nie daje się rozstrzygnąć rejestrem D (dzielenie go
  nadpisuje) — `dziki_kopiujace` kończy się na zamknięciu tekstu EXP; do rozwiązania w R16 (awans).
- Transform i Substitute nadal zapisują `[R15]` w konsoli.
- Odtworzone z asm: Mirror Move zapisuje numer ruchu w `w…SelectedMove` także przy porażce; `IncrementMovePP`
  zwiększa PP w drużynie także po Transform; MIMIC gracza wstawia ruch w miejsce `wCurrentMenuItem` sprzed menu.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowy kod czyta i pisze tylko pamięć gry (`r8`/`w8`), arytmetyka `wrapping`/`saturating`, indeksy przez `get()`; brak `unwrap`, `unsafe`, I/O, sieci | brak podatności | lokalnie (clippy) |
| Pętle losowania (Metronome, `.loop1`/`.loop2`/`.chooseMove`, MIMIC `.getRandomMove`) kończą się jak w oryginale; przy uszkodzonym stanie (wszystkie ruchy celu puste, wszystkie PP 0) mogą się zapętlić — jak na Game Boyu, tylko z pamięci gry, bez wejścia z zewnątrz (brak `.sav` do R21) | ryzyko akceptowane (wierność); do ponownej oceny przy walidacji `.sav` w R21 | lokalnie (przegląd) |
| Wyrocznie — tylko w testach, w grze `false` bez skutku | brak wpływu na aplikację | lokalnie |
| Zależności, sieć, I/O | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
