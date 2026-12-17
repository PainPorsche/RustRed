# ETAP R39 — Pozostałe przedmioty

Data: 2026-12-18. Decyzja: D105 (podział D71: karta trenera i TOWN MAP z torby → R40, dalsze kroki o jeden wyżej).

## Commity

| Hash | Tytuł |
|---|---|
| `a375682` | ETAP R39: Pozostałe przedmioty |
| (ten commit) | ETAP R39 — dokumentacja |

## Co zrobiono

- **ESCAPE ROPE** (w lesie, jaskiniach, na cmentarzu, w budynkach `FACILITY`/`INTERIOR`, nie u Agathy): menu START się
  zamyka, gracz obraca się w miejscu, odlatuje w górę ekranu i spada przed ostatnim Centrum Pokémon (`HandleFlyWarpOrDungeonWarp`,
  `_LeaveMapAnim`, `EnterMapAnim`). Ta sama ścieżka posłuży DIG (R41).
- **REPEL / SUPER REPEL / MAX REPEL**: 100 / 200 / 250 kroków, „REPEL's effect wore off.” po wygaśnięciu.
- **W walce**: X ATTACK / DEFEND / SPEED / SPECIAL (efekt ruchu podnoszącego statystykę z animacją), X ACCURACY,
  GUARD SPEC., DIRE HIT, POKé DOLL (ucieczka z dzikiej walki).
- **POKé FLUTE**: w walce budzi śpiące Pokémony (w walce z trenerem także drużynę przeciwnika) z melodią z silnika
  dźwięku walki; na mapie obok Snorlaxa na Route 12 i 16 ustawia zdarzenie walki (samą walkę uruchomią skrypty map, R55).
- **PP UP, ETHER, MAX ETHER, ELIXER, MAX ELIXER** z menu ruchów (`MoveSelectionMenu` dla przedmiotów), „maxed out”,
  bonus PP z PP Up; błąd oryginału MAX ETHER / MAX ELIXER przy ruchu z PP Up odtworzony.
- **EXP. ALL**: połowa EXP dla walczących, druga połowa „with EXP.ALL” dla całej drużyny.
- COIN CASE, Pokédex z torby, CARD KEY (zawsze „This isn't the time…” — błąd oryginału), „You don't have any #MON!”
  przy leku bez drużyny.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `repel` (580 klatek): REPEL z menu START, kroki w trawie Route 1, po skróceniu licznika „REPEL's effect wore off.” | zgodny klatka w klatkę | lokalnie |
| `przedmioty_walka` (3132): POKé FLUTE budzi CHARMANDERA (melodia), X ATTACK, X ACCURACY, POKé DOLL kończy walkę | zgodny | lokalnie |
| `pp_przedmioty` (1416): PP UP („maxed out” i wzrost), ETHER, MAX ETHER (błąd oryginału), ELIXER | zgodny | lokalnie |
| `lina` (639): ESCAPE ROPE w Viridian Forest — obrót, odlot, warp do Viridian City, lądowanie | zgodny | lokalnie |
| `exp_all` (2220): wygrana walka z EXP. ALL, CHARMANDER i PIDGEY | zgodny | lokalnie |
| 83 dotychczasowe golden trace'y i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `przedmioty_r39_bez_wyroczni`: przyciski z nagrań `repel`, `pp_przedmioty`, `lina` w grze bez wyroczni — ten sam stan | przechodzi | lokalnie |
| `przedmioty_r39_bez_nagrania`: X ACCURACY / GUARD SPEC. / DIRE HIT, Repel / PP UP / COIN CASE w walce, SUPER i MAX REPEL, POKé DOLL w walce z trenerem, Escape Rope poza lochem i u Agathy, DIG, lek bez drużyny, flet przy Snorlaxie, MAX ELIXER | przechodzi | lokalnie |
| `cargo test --workspace` (release) z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **466 testów, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| Przedmioty w oknie launchera, PORSCHE | — | nie uruchomiono (UI bez zmian) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- Nowe miejsca VBlank (początek `IsKeyItem_`, kopia ekranu we flecie, kopia widoku w `LoadCurrentMapView`, dzielenie
  w `DivideExpDataByNumMonsGainingExp`) tylko z wyroczni w testach — w grze możliwa różnica o klatkę.
- Melodia fletu na mapie (Snorlax) — 576 klatek z sumy nut, bez pomiaru; lot (ptak) i dziura w animacji warpu — R42, R41.
- Port liczy jeden czas końca efektu: `SFX_TELEPORT_ENTER_2` (kanał 8) nie nadpisuje `ENTER_1` (kanał 5), na który
  czeka `PlayDefaultMusic`.
- Bez nagrania z emulatora: X DEFEND / SPEED / SPECIAL, GUARD SPEC., DIRE HIT, flet w walce z trenerem, Snorlax,
  MAX ELIXER, ETHER bez efektu, Escape Rope na padzie teleportu, COIN CASE, CARD KEY, Pokédex z torby, EXP. ALL
  z awansem poziomu.
- Kolejka #11/#20 i Walkthrough bez zmian: „flet” (Pan Fuji, R54) i „snorlax” (Route 12, R55) czekają na skrypty map.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowe ścieżki czytają tylko pamięć gry i dane pokered (etykiety `SFX_Pokeflute_*` z limitami parsera audio) | brak podatności | lokalnie (testy) |
| Indeksy (kafelki widoku, lista kierunków obrotu, ruchy Pokémona) przez `get()` i `wrapping_*` | brak paniki przy złym stanie pamięci | lokalnie (clippy, testy) |
| Bez `unsafe`, nowego I/O, sieci, procesów i zależności | brak podatności | lokalnie (`cargo deny`, `cargo audit`) |
