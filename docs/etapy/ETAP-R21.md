# ETAP R21 — Poké Ball i łapanie

Data: 2026-12-06. Decyzja: D85 (etap bez podziału).

## Commity

| Hash | Tytuł |
|---|---|
| `03e0a6f` | ETAP R21: Poké Ball i łapanie (wzór Gen 1, rzut i potrząsanie, Pokédex, przezwisko, drużyna albo PC) |
| (ten commit) | ETAP R21 — dokumentacja |

## Co zrobiono

- **Rzut Poké Ballem** (`ItemUseBall`): „RED used POKé BALL!”, wzór łapania Gen 1 — `Rand1` z zakresu kuli
  (MASTER BALL zawsze łapie, GREAT ≤ 200, ULTRA i SAFARI ≤ 150, losowanie ponowne), premia za status (12 albo 25),
  `W = MaxHP × 255 / BallFactor / max(HP / 4, 1)`, catch rate, `Rand2`; przy nieudanym rzucie liczba potrząśnięć
  z `CatchRate × 100 / BallFactor2` i premii za status. Komunikaty `ItemUseBallText00`–`04` („It dodged the thrown
  BALL!…”, „You missed the #MON!”, „Darn! The #MON broke free!”, „Aww! It appeared to be caught!”, „Shoot! It was
  so close too!”); kula znika z torby, tura przechodzi do przeciwnika.
- **Animacja** (`TossBallAnimation`): rzut (POKé BALL wysoko, GREAT BALL środkiem, ULTRA i MASTER BALL nisko,
  miganie `rOBP0`), `SFX_BALL_TOSS`, dym, zniknięcie obrazka przeciwnika, potrząsania z `SFX_TINK` i 40 klatkami
  (`DoBallShakeSpecialEffects` powtarza podanimację), dym i powrót obrazka przy wyrwaniu; w walce z trenerem rzut
  odbity (`.BlockBall`, bez trace'u).
- **Złapanie**: dane Pokémona od nowa (`LoadEnemyMonData` z zachowanym HP i statusem, błąd DITTO po Transform),
  „All right! X was caught!” z `SFX_CAUGHT_MON`, przy nowym gatunku „New #DEX data will be added…”
  (`SFX_DEX_PAGE_ADDED`) i strona Pokédexu, pytanie o przezwisko (w dzikiej walce czyszczony górny róg, ekran
  wpisywania kończy `LoadHudTilePatterns`), `AddPartyMon` z DV, HP, statusem i statystykami złapanego, a przy pełnej
  drużynie `SendNewMonToBox` (przesunięcie pudełka, OT, przezwisko, `box_struct`) i „X was transferred to someone's
  PC!” (BILL's PC po `EVENT_MET_BILL`). Walka kończy się jak po ucieczce (`wBattleResult` = 2).
- W kodzie bez trace'u: pokaz starca (imię gracza w `wGrassRate`), Safari Ball, duch MAROWAKA i walka z duchem
  („It dodged…”), „The #MON BOX is full!”, `ThrowBallAtTrainerMon`.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `dziki_lapanie` (4894 klatki): ULTRA BALL (2 potrząśnięcia), GREAT BALL (3), POKé BALL (2), POKé BALL łapie RATTATĘ, strona Pokédexu, NO na przezwisko, koniec walki | zgodny klatka w klatkę | lokalnie |
| `dziki_przezwisko` (3905): gatunek już w Pokédexie, dwa rzuty nieudane, złapanie, YES, przezwisko „AB”, trzeci Pokémon w drużynie | zgodny | lokalnie |
| `dziki_pc` (3530): pełna drużyna, dwa Pokémony w pudełku, rzut nieudany, złapanie, strona Pokédexu, NO, „transferred to someone's PC!” | zgodny (kolumny pudełka PC) | lokalnie |
| 7 testów jednostkowych wzoru łapania i przesuwania pudełka | przechodzą | lokalnie |
| 52 dotychczasowe golden trace'y i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `cargo test --workspace` z `POKERED_DIR` | **269 testów, 0 nieudanych** (w tym 55 w teście `golden`) | lokalnie |
| `cargo test --workspace` na czystym klonie pokered (`3c81434`) | **269 testów, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit` | bez uwag | lokalnie |
| gitleaks (hook pre-commit) | bez uwag (commit kodu) | lokalnie |
| Łapanie w oknie launchera, PORSCHE przy rzucie | — | nie uruchomiono |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- Nowe miejsca VBlank (tylko w testach, z wyroczni `# pc`): `AddNTimes` w `GetMonName` po `LoadEnemyMonData`
  przy złapaniu (DE = `wEnemyMonBaseExp`; przy wejściu do walki VBlank wypada w `LoadMovePPs`), `CenterMonName`
  w HUD-zie przeciwnika (trace z pełną drużyną). W grze bez — przy innym gatunku gra może się różnić o klatkę.
- `DoBallShakeSpecialEffects` cofa wskaźnik podanimacji (`wSubAnimSubEntryAddr`); port cofa indeks wpisu
  (efekt zwraca `true`), sam `wSubAnimSubEntryAddr` nie jest prowadzony w trakcie podanimacji (jak od R17).
- `rAUD1SWEEP` przy uniku ducha MAROWAKA i palety Super Game Boya pominięte (dźwięk nie gra).
- `_AddPartyMon` zapisuje poziom w pudełku i status (0) także poza walką — port wcześniej zostawiał starą zawartość
  (bez wpływu na trace'y `starter` i `przezwisko`).
- Wszystkie trzy trace'y łapią RATTATĘ (catch rate 255) — wynik rzutu zależy od chwili naciśnięcia; „You missed”
  (0 potrząśnięć) i jedno potrząśnięcie sprawdzone tylko testami jednostkowymi.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowy kod: bez `unsafe`, I/O, sieci; indeksy przez `get()`, adresy przez `r8`/`w8` (pamięć poza modelem = 0) | brak podatności | lokalnie (clippy) |
| Przesuwanie listy gatunków pudełka ograniczone do 21 bajtów, przesuwanych wpisów do 19 (uszkodzone `wBoxCount` nie wychodzi poza 20 miejsc pudełka) | brak podatności | lokalnie (testy) |
| Pętla `Rand1` bez limitu (jak w oryginale) — `Random` zmienia stan przy każdym wywołaniu | bez wpływu | lokalnie (testy) |
| Nowe kolumny trace'u (narzędzie deweloperskie `rustred-golden`) | bez wpływu na grę | lokalnie |
| Zależności | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
