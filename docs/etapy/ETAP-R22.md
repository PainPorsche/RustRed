# ETAP R22 — Ekran statusu i menu drużyny z menu START

Data: 2026-12-06. Decyzja: D86 (podział dawnego R22: torba z menu START → R23, dalsze kroki o jeden wyżej).

## Commity

| Hash | Tytuł |
|---|---|
| `473099b` | ETAP R22: ekran statusu i menu drużyny z menu START (STATS w walce i z START, zamiana kolejności, ruchy pola) |
| (ten commit) | ETAP R22 — dokumentacja |

## Co zrobiono

- **Ekran statusu** (`StatusScreen`, `StatusScreen2`): pierwsza strona — ramki `DrawLineBox`, imię, poziom, pasek HP
  z liczbami pod paskiem (`DrawHP`), status albo „OK”, „№.” z numerem Pokédexu, typy (`PrintMonType`, drugi typ
  zamazany przy jednym), OT i numer ID, statystyki (`PrintStatsBox`, wspólne z ramką po awansie), odbity obrazek
  i krzyk; druga strona — ruchy z „PP” i bieżącym/maks. PP (`GetMaxPP`), „EXP POINTS”, „LEVEL UP” z punktami do
  następnego poziomu (`CalcExpToLevelUp`), nazwa gatunku. Kafelki HUD i pogrubione „P” (`PTile`) kopiowane jak
  w oryginale.
- **STATS w walce**: po dwóch stronach obrazek przeciwnika od nowa (`LoadMonFrontSprite`), przy zastępcy albo
  Minimize — animacja strony `hWhoseTurn` (błąd oryginału, bez trace'u); powrót do menu drużyny.
- **`POKéMON` z menu START** (`StartMenu_Pokemon`): menu drużyny, podmenu z ruchami pola nad STATS / SWITCH / CANCEL
  (`DisplayFieldMoveMonMenu`, `GetMonFieldMoves` — ramka rośnie o dwa wiersze na ruch, kolumna według najdłuższej
  nazwy), B w podmenu wraca do drużyny, CANCEL i B w drużynie wracają do menu START
  (`RestoreScreenTilesAndReloadTilePatterns`), STATS kończy `ReloadMapData`.
- **Zamiana kolejności** (`SwitchPartyMon`): „Move #MON where?”, ▷ przy wybranym, A zamienia gatunek, strukturę,
  OT i przezwisko (`wSwitchPartyMonTempBuffer`), czyści oba wiersze i ikony z `SFX_SWAP`, B anuluje
  (`HandlePartyMenuInput.swappingPokemon`).
- **Ruchy pola**: bez odznaki „No! A new BADGE is required.”; z odznaką, DIG i TELEPORT — `[R27]`, SOFTBOILED —
  `[R23]` (zapis w konsoli, powrót do menu drużyny).

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `druzyna_start` (1086 klatek, od mapy): STATS startera (dwie strony), FLY i STRENGTH bez odznak, SWITCH (zamiana), SWITCH + B, B w podmenu, CANCEL, zamknięcie menu | zgodny klatka w klatkę | lokalnie |
| `dziki_statystyki` (1679): `PkMn`, PIDGEY, STATS (dwie strony), obrazek przeciwnika od nowa, B, ucieczka | zgodny | lokalnie |
| 4 testy jednostkowe (zamiana kolejności, zamiana z samym sobą, `DrawLineBox`, `StatusScreen_PrintPP`) | przechodzą | lokalnie |
| 52 dotychczasowe golden trace'y i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `cargo test --workspace` z `POKERED_DIR` | **275 testów, 0 nieudanych** (w tym 57 w teście `golden`) | lokalnie |
| `cargo test --workspace` na czystym klonie pokered (`3c81434`) | **275 testów, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit` | bez uwag | lokalnie |
| gitleaks (hook pre-commit) | bez uwag (commit kodu) | lokalnie |
| Ekran statusu i menu START w oknie launchera, PORSCHE | — | nie uruchomiono |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- **`WaitForSoundToFinish` poza walką czeka też na perkusję muzyki** (kanał 8, D86): przy zamianie `SFX_PRESS_AB`
  kończy się w klatce 630, a czekanie trwa do 631. Port nie odtwarza muzyki — w testach długość czekania z wyroczni
  `# pc` (dwa czekania jedno po drugim rozdziela zmiana `#wTileMap`), w grze tabela (`SFX_SWAP` = 13 klatek).
- Nowe miejsca VBlank (tylko w testach): mnożenia `CalcExperience` i `PrintNumber` na drugiej stronie ekranu statusu;
  odbity obrazek CHARMANDERA ma tu inną fazę klatki niż na stronie Pokédexu — czas z wyroczni, gdy trace ma stan
  kolumn. W grze ekran statusu bywa o klatkę szybszy.
- `StatusScreen` tylko dla drużyny (pudełko i żłobek z PC — kolejne etapy); głośność `rAUDVOL` i palety Super Game
  Boya pominięte (dźwięku i SGB nie ma).
- Pętla `HandleMenuInput_` poza walką na liście torby — pomiar w R23 (razem z torbą z menu START).

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowy kod: bez `unsafe`, I/O, sieci; pamięć przez `r8`/`w8`/`copy_mem` (adresy poza modelem = 0), tablice przez `get()` | brak podatności | lokalnie (clippy) |
| Zamiana kolejności: indeksy z `wCurrentMenuItem` i `wMenuItemToSwap` (najwyżej 255 × 44 bajty od `wPartyMons`) — zapisy przez model pamięci, bez paniki | brak podatności | lokalnie (testy) |
| Nowy plik danych `gfx/font/P.png` przez istniejący parser PNG z limitami, sprawdzona liczba kafelków | brak podatności | lokalnie (testy) |
| Zależności | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
