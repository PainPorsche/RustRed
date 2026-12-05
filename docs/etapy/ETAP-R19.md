# ETAP R19 — drużyna w walce

Data: 2026-12-05. Decyzja: D83 (podział dawnego R19 „PKMN, ITEM, łapanie”).

## Commity

| Hash | Tytuł |
|---|---|
| `c606ad9` | ETAP R19: drużyna w walce (menu drużyny, zmiana Pokémona, wybór po omdleniu) |
| (ten commit) | ETAP R19 — dokumentacja |

## Podział (D83)

R19 drużyna w walce · R20 torba i łapanie (`ITEM`, Poké Ball, przezwisko, Pokédex, mikstury) · R21 ekran statusu
i menu drużyny z menu START · R22 trenerzy · R23 paczka, Pokédex, mama · R24 `.sav` · R25 pełny launcher.

## Co zrobiono

- **Menu drużyny** (`DisplayPartyMenu`, `GoBackToPartyMenu`, `RedrawPartyMenu_`): imiona, ikony (grafiki wczytywane
  przy wyłączonym LCD), animacja ikony wybranego Pokémona zależna od koloru paska (`AnimatePartyMon` w
  `HandleMenuInput_` — przyciski raz na klatkę), status albo „FNT”, pasek HP z liczbami na prawo (`DrawHP2`), poziom,
  komunikat „Choose a #MON.” / „Bring out which #MON?”, pakiet SGB `wPartyMenuBlkPacket` (pisany także na DMG).
- **`PkMn` w walce** (`PartyMenuOrRockOrRun`): B — powrót do menu walki; podmenu SWITCH / STATS / CANCEL; B w podmenu —
  powrót do menu drużyny; „X is already out!”; omdlały — „There's no will to fight!”; SWITCH — `SwitchPlayerMon`
  („X enough! / Come back! / OK! / good!” według HP straconego przez przeciwnika, 50 klatek, zmniejszanie obrazka,
  flagi doświadczenia, „Go! Y!”), tura zużyta — rusza się przeciwnik.
- **Po omdleniu** (D70): „Use next #MON?” z YES/NO; YES — `ChooseNextMon` („Bring out which #MON?”, omdlały
  odrzucony), wypuszczenie i dalej `MainInBattleLoop`; NO — próba ucieczki z szybkością `wPartyMon1Speed` (błąd
  oryginału).
- STATS zapisuje `[R21]` w konsoli i wraca do menu drużyny (jak po ekranie statusu). ITEM — `[R20]`.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `dziki_druzyna` (4695 klatek): B w menu, „already out”, B w podmenu, CANCEL, SWITCH na PIDGEYA, walka do końca, EXP dla dwóch Pokémonów | zgodny klatka w klatkę | lokalnie |
| `dziki_nastepny` (3840): omdlenie, YES, omdlały wybrany, PIDGEY, zwycięstwo | zgodny | lokalnie |
| `dziki_nastepny_ucieczka` (2418): omdlenie, NO, „Got away safely!” | zgodny | lokalnie |
| 44 dotychczasowe golden trace'y i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `cargo test --workspace` z `POKERED_DIR` | **253 testy, 0 nieudanych** (w tym 50 golden) | lokalnie |
| `cargo test --workspace` na czystym klonie pokered (`3c81434`) | **253 testy, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit` | bez uwag | lokalnie |
| gitleaks (hook pre-commit) | 1 fałszywy alarm `generic-api-key` (etykieta asm w rustdoc) — zdanie przeredagowane, bez wyjątku w konfiguracji; potem bez uwag | lokalnie |
| Gra w oknie launchera z dwoma Pokémonami | — | nie uruchomiono (w grze nie da się jeszcze złapać drugiego — R20) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- Drugi Pokémon w trace'ach wpisany `poke` (D83, OT ID 0 — EXP „boosted”); łapanie przyjdzie w R20.
- Nowe miejsca VBlank (rysowanie menu drużyny, dzielenie EXP przy dwóch Pokémonach, `CalcLevelFromExperience`,
  `.noFaintCheck`) działają z wyroczni tylko w testach; w grze VBlank w menu przy dzieleniu paska drugiego wpisu —
  przy innej drużynie gra może się różnić o klatkę.
- Najstarszy bajt `hMultiplicand` w `PlayerMon2Text` przyjęty jako 0 (w oryginale pozostałość po poprzednim mnożeniu).
- Zamiana kolejności (`wMenuItemToSwap`), menu TM/HM i kamieni, komunikaty użycia przedmiotów — R20/R21.
- Skrypty trace'ów wciskają A zaraz po ▼ (D75): przy dłuższym czekaniu model migania ▼ rozjeżdża się o klatkę.

## Wydanie

Decyzja właściciela (2026-12-05): podział D83 zostaje, wydań nie łączymy — R19 to osobne wydanie v0.13.0 (na prośbę).

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowy kod: bez `unsafe`, I/O, sieci; indeksy przez `get()`, arytmetyka `wrapping_*`/`checked_div` | brak podatności | lokalnie (clippy) |
| Pętle menu kończą się tylko wyborem gracza — jak w oryginale (soft reset przerywa) | brak podatności | lokalnie (testy) |
| Zależności | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
