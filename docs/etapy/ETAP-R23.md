# ETAP R23 — Torba z menu START

Data: 2026-12-07. Decyzja: D87 (etap bez podziału; pętla menu poza walką, wyrocznia liczników migania, nowe miejsca
VBlank, długość `SFX_GET_ITEM_1`).

## Commity

| Hash | Tytuł |
|---|---|
| `ff12d8c` | ETAP R23: torba z menu START (USE / TOSS, leki poza walką, witaminy, Rare Candy z ewolucją, Softboiled) |
| (ten commit) | ETAP R23 — dokumentacja |

## Co zrobiono

- **ITEM z menu START** (`StartMenu_Item`, `ItemMenuLoop`): lista torby jak w walce (`DisplayListMenuID`, pozycja
  w `wBagSavedMenuItem`), po wyborze podmenu USE / TOSS (`USE_TOSS_MENU_TEMPLATE`), B wraca do listy, B na liście —
  do menu START. Przedmioty z `UsableItems_PartyMenu` pokazują menu drużyny, a po nim torba rysuje się od nowa
  (`RestoreScreenTilesAndReloadTilePatterns`); `UsableItems_CloseMenu` po udanym użyciu zamyka menu START.
- **TOSS**: wybór ilości (`DisplayChooseQuantityMenu`: ×01…, góra/dół z zawijaniem, B anuluje), `TossItem_` —
  „Is it OK to toss X?”, YES/NO, „Threw away X.”, przedmioty kluczowe i HM „That's too important to toss!”.
- **Leki poza walką** (`ItemUseMedicine` z `ReloadMapData`): mikstury z paskiem w menu drużyny, leki na statusy.
- **Witaminy** (`ItemUseVitamin`, `.useVitamin`): +2560 EXP statystyki, `CalcStats`, „X's HEALTH rose.”, bez efektu
  przy starszym bajcie ≥ 100.
- **Rare Candy** (`.useRareCandy`): poziom + 1, minimalne doświadczenie, statystyki i HP, „X grew to level N!”
  z `sound_get_item_1`, ramka statystyk (`PrintStatsBox`), nauka ruchu (`LearnMoveFromLevelUp`) i `TryEvolvingMon`.
- **Softboiled** z podmenu Pokémona: 1/5 max HP użytkownika (`Divide`), „Not healthy enough.”, menu drużyny przez
  `GoBackToPartyMenu`, pasek użytkownika maleje, cel leczy się jak miksturą.
- Poprawki `UseItem_` z R20: POKé FLUTE, LIFT KEY, EXP.ALL, OAK's PARCEL, X… poza walką (D87).

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `torba_start` (2426 klatek, od mapy): przewijanie listy z ▼, USE POTION na CHARMANDERA, TOSS z ilością (NO, YES), OAK's PARCEL „too important”, POKé BALL poza walką, B w USE / TOSS | zgodny klatka w klatkę | lokalnie |
| `torba_witaminy` (1657): HP UP, Rare Candy na PIDGEYA (poziom 6, ramka statystyk), SOFTBOILED na CHARMANDERA | zgodny | lokalnie |
| `torba_ewolucja` (2262): 2 × Rare Candy — poziom 15 i LEER, poziom 16 i ewolucja w CHARMELEONA | zgodny | lokalnie |
| 4 testy jednostkowe (krok migania jak `HandleDownArrowBlinkTiming`, obroty bez wyroczni, `IsItemHM`, tabele przedmiotów) | przechodzą | lokalnie |
| 54 dotychczasowe golden trace'y i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `cargo test --workspace` z `POKERED_DIR` | **282 testy, 0 nieudanych** (w tym 60 w teście `golden`) | lokalnie |
| `cargo test --workspace` na czystym klonie pokered (`3c81434`) | **282 testy, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit` | bez uwag | lokalnie |
| gitleaks (hook pre-commit) | bez uwag | lokalnie |
| Torba z menu START w oknie launchera, PORSCHE | — | nie uruchomiono |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- **Pętla `HandleMenuInput_.loop2` poza walką ≈ 68,9 obrotu na klatkę** (lista torby na Route 1; w walce 76, D84).
  Liczba waha się z długością VBlanku (muzyka), więc stała nie odtwarza migania ▼ na długiej liście: w grze 69,
  w testach wyrocznia z nowych kolumn `hDownArrowBlinkCount1/2` (tylko wyrocznia — bajty w unii HRAM, D37).
- **`SFX_PRESS_AB` przed `SFX_HEAL_HP`**: poza walką emulator nie czeka na dźwięk wyboru Pokémona (przy zamianie
  kolejności w R22 czekał 17 klatek); przyczyna nieustalona — w testach wyrocznia `# pc`, w grze tabela (lek z menu
  START może trwać o kilkanaście klatek dłużej niż na Game Boyu).
- `SFX_GET_ITEM_1` poza walką: 73 klatki (raz 75 — perkusja muzyki, D86).
- Nowe miejsca VBlank (tylko w testach): drugie przerwanie `CalcStat` przy dużym EXP statystyki, `_Multiply`
  w `GetHPBarLength`, `CopyData` kopii OAM ikon w `RedrawPartyMenu_`.
- `CopyData` nazwy statystyki witaminy kopiuje 10 bajtów — za „SPECIAL@” port wpisuje zera zamiast bajtów kodu ROM-u;
  `hExperience` przy Rare Candy nie jest zapisywane.
- Fałszywy alarm przy nagraniu: zrzut ekranu ostatniej próby `seq.py` pochodzi z nagrania sprzed ostatniego
  naciśnięcia (wyglądało na zawieszenie gry) — weryfikować pełnym nagraniem (`nagraj.sh`).

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowy kod: bez `unsafe`, I/O, sieci; pamięć przez `r8`/`w8`/`copy_mem`, tablice przez `get()` | brak podatności | lokalnie (clippy) |
| Indeksy z gry (`wWhichPokemon`, `wCurItem`, ilość) — adresy liczone `wrapping_*`, zapisy przez model pamięci; wyrocznia migania ograniczona do 400 obrotów | brak podatności | lokalnie (testy) |
| Nowe kolumny trace'u — parser CSV z limitami (`MAX_COLUMNS`), tylko narzędzie deweloperskie i testy | brak podatności | lokalnie |
| Zależności | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
