# ETAP R44 — Pozostałe wspólne zdarzenia map

Data: 2026-12-19. Decyzja: D110 (bez podziału — cały zakres z D109 w jednym etapie).

## Commity

| Hash | Tytuł |
|---|---|
| `70b53e0` | ETAP R44: Pozostałe wspólne zdarzenia map |
| (ten commit) | ETAP R44 — dokumentacja |

## Co zrobiono

- **Pomocnicy Oaka** (`OaksAideScript`): bramy Route 2 (HM05 za 10 gatunków), Route 11 (ITEMFINDER za 30) i Route 15
  (EXP. ALL za 50) — YES/NO, liczba złapanych (`CountSetBits`), „Uh-oh!”, nagroda do plecaka, „no room”, objaśnienie
  przedmiotu po nagrodzie; lornetki bram (`GateUpstairsScript_PrintIfFacingUp`, SNORLAX na Route 11).
- **Strona Pokédexu z mapy** (`DisplayPokedex`): tabliczki Pokémonów Safari i skamieliny w Fuchsia City, lista
  w komputerze Billa; gatunek trafia do „widzianych”.
- **Strzałki obracające**: `LoadSpinnerArrowTiles` w `.moveAhead` pętli mapy i w skrypcie wirowania (obrót gracza
  o 90°, 4 kafelki strzałek na klatkę animacji), `DecodeArrowMovementRLE`, skrypt Viridian Gym (strzałki, trenerzy,
  `LoadGymLeaderAndCityName`; krok Giovanniego — fabuła). Dane strzałek Rocket Hideout B2F/B3F już w parserze.
- **Ukryte zdarzenia**: lornetka Route 15 (tekst, krzyk ARTICUNO, obrazek w okienku `DisplayMonFrontSpriteInBox`),
  PC Billa (monitor, Cell Separator z dźwiękami, lista EEVEE i ewolucji ze stroną Pokédexu), skamieliny AERODACTYLA
  i KABUTOPSA w muzeum (gatunki specjalne `GetMonHeader`), zeszyt i tablica w szkole w Viridian, tablica o kablu
  i notes TM w domu na dachu Celadon Mansion (`hidden_text_predef` — argument to teraz numer tekstu predef).
- Parser: `rustred_asm::map_events` (tabele `spinner`, `SpinnerPlayerFacingDirections`, `spinners.png`, pola
  strzałek map), obrazki skamielin, teksty `oaks_aide.asm`; 6 nowych kolumn trace'u.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `pomocnik` (13151 klatek): brama Route 15 2F, „Uh-oh!” (1 gatunek), po poke 56 gatunków EXP.ALL i objaśnienie, trzecia rozmowa | zgodny klatka w klatkę | lokalnie |
| `lornetka` (2793): lewa lornetka — krzyk i okienko z ARTICUNO, chodzenie przy włączonym transferze tła, prawa lornetka | zgodny | lokalnie |
| `pokedex_tablica` (2334): wyjście ze sklepu w Fuchsia, tabliczka KANGASKHANA, strona Pokédexu | zgodny | lokalnie |
| `strzalki` (1376): Viridian Gym, strzałka (19, 11) — 9 kroków w górę z wirowaniem, strzałka (18, 2) — 9 w dół | zgodny | lokalnie |
| `szkola` (9525): zeszyt (YES, YES, NO), tablica — PRAWO, opis BRN, B | zgodny | lokalnie |
| `pc_billa` (1725): lista Billa, EEVEE — strona Pokédexu, B | zgodny | lokalnie |
| 103 dotychczasowe golden trace'y i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `pozostale_zdarzenia_map_bez_wyroczni`: przyciski i poki z 6 nagrań w grze bez wyroczni — ten sam stan końcowy (mapa, pozycja, flagi zdarzeń, plecak, Pokédex, skrypt sali, ekran) | przechodzi | lokalnie |
| `pozostale_zdarzenia_map_bez_nagrania`: pomocnik przy pełnym plecaku, Cell Separator, skamielina KABUTOPSA, tabliczka skamieliny (OMANYTE), nazwy sali, pola strzałek | przechodzi | lokalnie |
| Testy parsera (`strzalki` + `proptest`), dane pokered (`pozostale_zdarzenia_map_z_pokered`, `spinners.2bpp`, obrazki skamielin = `.2bpp`, stałe zdarzeń, banki procedur, adres `TilePairCollisionsLand` = `pokered.sym`) | przechodzą | lokalnie |
| `cargo test --workspace` (release) z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **519 testów, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| Pomocnik, strzałki i ukryte zdarzenia w oknie launchera, PORSCHE | — | nie uruchomiono (UI bez zmian) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- Nowe miejsca VBlank (w testach z wyroczni `# pc`, w grze bez — gra może być o klatkę szybsza na mapach z wieloma
  NPC): `CopyToRedrawRowOrColumnSrcTiles`, `AdvancePlayerSprite.checkForMoveToNorthBlock` (po `wYBlockCoord = 1`),
  `.spriteShiftLoop` (HL = sprite), `HandleLedges`, `predef` w `CheckForJumpingAndTilePairCollisions`, `predef
  TrainerEngage`, powrót z `_UpdateSprites`, `FillMemory` na początku dekompresji, `Audio1_PlaySound` przed krzykiem.
- Przy włączonym `hAutoBGTransferEnabled` (po okienku z obrazkiem) przerwana kopia widoku w testach zostawia część
  starego `wTileMap` (widać ją w mapie okna); w grze kopia kończy się przed VBlank.
- Krzyk ARTICUNO poza walką: w grze długość z tabeli pomiaru w walce (D66), w testach z wyroczni; dekompresja obrazka
  w okienku poza walką — w grze bez przerwań (tabela D49 jej nie zna), w testach z wyroczni.
- Czasy efektów z sumy nut + 1: `SFX_ARROW_TILES` i `SFX_SWITCH` 16, `SFX_SHRINK` 76 klatek; `SFX_TINK` poza walką
  bez czekania (jak dotąd). Dźwięk nadal nie gra.
- Kasa biletów w muzeum (`Museum1FScientist1Text`) — krok fabuły; na jej polu tylko komunikat w konsoli.
- Bez nagrania: odmowa i pełny plecak u pomocnika (pełny plecak — test bez nagrania), Route 2 i 11, skamieliny,
  Cell Separator, tablica o kablu, notes TM, tabliczka skamieliny, lewa lornetka Route 11.
- Skrypty Rocket Hideout B2F/B3F (strzałki), Giovanni w Viridian Gym — w krokach fabuły.
- Kolejka #11/#20 i Walkthrough bez zmian.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowe dane z pokered (`spinner_tiles.asm`, `spinners.asm`, `spinners.png`, pola strzałek w 3 skryptach, obrazki skamielin, `oaks_aide.asm`) przez `PokeredDir` z limitami (8 wpisów `spinner`, kafelek animacji < 4, ≤ 128 pól, ≤ 32 pary ruchu, ruch bez etykiety albo `db -1` = błąd, 4 kafelki); zła tabela → błąd, nie panika (`proptest`) | brak podatności | lokalnie (testy) |
| Indeksy z pamięci gry (indeks obrazka gracza dla obrotu, pozycja menu tablicy i listy Billa, argument tekstu predef, numer gatunku dla Pokédexu) przez `get()`/`wrapping_*`; pozycja poza tabelą kończy menu | brak paniki przy złym stanie (`.sav`) | lokalnie (clippy, testy) |
| Bez `unsafe`, nowego I/O poza parserem, sieci, procesów i zależności | brak podatności | lokalnie (`cargo deny`, `cargo audit`) |
