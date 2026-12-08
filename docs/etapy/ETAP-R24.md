# ETAP R24 — Walka z trenerem i rywal w laboratorium

Data: 2026-12-08. Decyzja: D88 (podział dawnego R24: R24 walka z trenerem i rywal, R25 trenerzy na mapie
i „Następny przeciwnik”, dalsze kroki o jeden wyżej; `poke` po `start walka`; nowe miejsca VBlank).

## Commity

| Hash | Tytuł |
|---|---|
| `d9201a5` | ETAP R24: walka z trenerem i rywal w laboratorium (dane trenerów, ReadTrainer, AI, zmiana Pokémona przeciwnika, nagroda, kroki 11–14 OaksLab) |
| (ten commit) | ETAP R24 — dokumentacja |

## Co zrobiono

- **Dane trenerów** (`rustred_asm::trainers`): drużyny w układzie ROM-u, nazwy, obrazki (`ChiefPic::` bez `INCBIN`
  = `ScientistPic`), nagrody `bcd3`, `TrainerClassMoveChoiceModifications`, `TrainerAIPointers`, `LoneMoves`,
  `TeamMoves`, `TrainerNamePointers`.
- **Początek walki z trenerem**: `InitBattleCommon` (`GetTrainerInformation`, `ReadTrainer` z `AddPartyMon` dla
  drużyny przeciwnika — stałe DV, OT = gracz, bez Pokédexu), przejście (spirala z licznikami w RAM), `_LoadTrainerPic`,
  „X wants to fight!” z `SFX_TRAINER_APPEARED` i Poké Ballami obu drużyn, `EnemySendOutFirstMon` (obrazek trenera
  zjeżdża, „X sent out Y!”), `LoadEnemyMonData` z HP, statusem i ruchami z drużyny.
- **Tura**: `AIEnemyTrainerChooseMoves` (modyfikacje 1–3, `ReadMove`), `TrainerAI` z procedurami wszystkich klas
  (mikstury, X…, FULL HEAL, GUARD SPEC., zmiana Pokémona); brak ucieczki i blokada Poké Balla (R21) z trace'em.
- **Omdlenia**: `SFX_FAINT_FALL` i `SFX_FAINT_THUD`, `AnyEnemyPokemonAliveCheck`, `ReplaceFaintedEnemyMon`,
  `EnemySendOut` z pytaniem „X is about to use Y! Will Z change #MON?” (styl SHIFT, YES → menu drużyny i zmiana),
  `TrainerBattleVictory` („X defeated Y!”, obrazek trenera wjeżdża, `PrintEndBattleText`, nagroda w `wPlayerMoney`),
  `HandlePlayerBlackOut` dla `OPP_RIVAL1` (tekst rywala, w laboratorium bez porażki).
- **Laboratorium**: kroki 11–14 `OaksLab` (start walki, koniec walki z `HealParty`, „Smell you later!”, rywal
  wychodzi, `SCRIPT_OAKSLAB_NOOP`); `OverworldLoop` sprawdza `wCurOpponent` po `JoypadOverworld` i w `.checkForOpponent`.
- **Narzędzie testów**: `poke` po `start walka` (emulator i port w VBlank tej samej klatki); diagnostyka
  `RUSTRED_PORT_KOLUMNY`; nowe kolumny trace'u trenera; nagrywarka wybiera etykietę kodu przy wspólnym adresie.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `rywal_wygrana` (4625 klatek, od laboratorium): wyzwanie, RUN („no running”), Poké Ball zablokowany, SCRATCH do omdlenia SQUIRTLE, awans, „RED defeated GARY!”, tekst rywala, ¥175, „Smell you later!”, wyjście rywala | zgodny klatka w klatkę | lokalnie |
| `rywal_porazka` (5765): CHARMANDER mdleje, „Yeah! Am I great or what?”, bez „blacked out”, leczenie, wyjście rywala | zgodny | lokalnie |
| `trener_zmiana` (4588, Route 1, `poke wCurOpponent` po `start walka`): BUG CATCHER (WEEDLE, CATERPIE), „Will RED change #MON?” → YES → PIDGEY, zwycięstwo, ¥60 | zgodny | lokalnie |
| 57 dotychczasowych golden trace'ów i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| Testy jednostkowe: AI wyboru ruchu (4), dane trenerów z pokered, parsery `proptest` | przechodzą | lokalnie |
| `cargo test --workspace` z `POKERED_DIR` | **292 testy, 0 nieudanych** (63 w teście `golden`) | lokalnie |
| `cargo test --workspace` na czystym klonie pokered (`3c81434`) | **292 testy, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit` | bez uwag | lokalnie |
| gitleaks (hook pre-commit) | bez uwag | lokalnie |
| Walka z rywalem w oknie launchera, PORSCHE | — | nie uruchomiono |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- `wTrainerPicPointer` zawiera numer klasy, a `wEndBattleWinTextPointer`/`…LoseTextPointer` numery tekstów — port
  nie ma ROM-u (żadna kolumna trace'u ich nie obejmuje).
- Czas obrazka trenera w grze z tabeli (Rival1Pic 31, BugCatcherPic 32 klatki; po walce emulator mierzy 33 i 34),
  inne klasy bez pomiaru. Obrazek Pokémona w walce z trenerem ma inną fazę niż w dzikiej (pomiar D66) — w testach
  z wyroczni.
- Nowe miejsca VBlank tylko w testach (D88): kopie `CopyData` w `AddPartyMon`, `LoadScreenTilesFromBuffer1`
  w `StartBattle`, HUD przeciwnika (`PrintStatusAilment`, początek `PlaceHUDTiles`), `CopyTileIDs` (TAIL WHIP), nazwa po
  awansie, start muzyki zwycięstwa, `CalcExperience`, `UpdateSpriteImage`; przeplatanie obrazka gracza z tyłu
  w testach z wyroczni (w walce z trenerem bez klatki).
- Bez trace'u: AI z przedmiotami i zmianą Pokémona (rywal i BUG CATCHER mają `GenericAI`), `LoneMoves`/`TeamMoves`,
  trener z poziomem per Pokémon, NO w pytaniu o zmianę, omdlenie obu Pokémonów w walce z trenerem. Muzyka pominięta.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Parser `data/trainers/*.asm`: `Result` zamiast paniki, limity (64 klasy, 8192 bajty drużyn), `proptest` | brak podatności | lokalnie (testy) |
| `ReadTrainer` z numerem trenera spoza klasy czyta kolejne bajty jak ROM — odczyt przez `get()`, pętla ograniczona długością danych | brak podatności | lokalnie (clippy, testy) |
| `poke` po `start` tylko w nagraniach `start walka` (narzędzie deweloperskie i testy); w grze `trace_pokes = None` | brak podatności | lokalnie |
| Zależności | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
