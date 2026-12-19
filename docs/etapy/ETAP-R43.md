# ETAP R43 — Wspólne zdarzenia map

Data: 2026-12-19. Decyzja: D109 (podział D71: część odłożona to nowy R44, dawne R44–R66 to R45–R67).

## Commity

| Hash | Tytuł |
|---|---|
| `3caec5c` | ETAP R43: Wspólne zdarzenia map |
| (ten commit) | ETAP R43 — dokumentacja |

## Co zrobiono

- **Wymiany z NPC** (`DoInGameTradeDialogue`, `InGameTrade_DoTrade`, `InGameTrade_PrepareTradeData`,
  `InGameTrade_CopyDataToReceivedMon`, `InGameTrade_CheckForTradeEvo`): propozycja i YES/NO, wybór Pokémona,
  „connect the cable”, wymiana, „traded X for Y!”, podziękowanie, potem tekst po wymianie; odmowa i zły gatunek. Sześć
  NPC o prostym tekście (Route 2, Cerulean, Vermilion, Underground Path, Route 11, Route 18) rozpoznaje parser.
- **Animacja wymiany** `InternalClockTradeAnim` (`engine/movie/trade.asm`, `trade2.asm`): opis Pokémona, Poké Ball
  połyka Pokémona, otwarty kabel, piłka w kablu z pulsowaniem, przejście ikony w bańce między Game Boyami z miganiem
  kabla, teksty „went to TRAINER.”, „sends…”, „waves farewell…”, powrót i „Take good care of…”; efekty specjalne
  animacji `TradeHidePokemon`, `TradeShakePokeball`, `TradeJumpPokeball`.
- **Ukryte teksty z logiką**: posągi sal (`GymStatues`, z odznaką i bez), ławki w Centrach (`PrintBenchGuyText`
  z błędem oryginału), czasopisma, prawy plakat Oaka (liczba złapanych), mapa regionu na ścianie domu
  (`TownMapText`), posągi Indigo Plateau.
- **Winda** w Celadon Mart: `DisplayElevatorFloorMenu` (lista pięter `SPECIALLISTMENU`, `LoadItemList`, cele
  warpów), `ShakeElevator` (drżenie 100 × 2 klatki, dzwonek), skrypt mapy windy.
- **Podmiana bloków mapy** `ReplaceTileBlock` (z `RedrawMapView` przeniesionym do `update_map.rs`) i przełącznik
  w Pokémon Mansion 1F: „A secret switch! Press it?”, YES zamyka i otwiera bramy, skrypt mapy z trenerem.
- `DisplayTwoOptionMenu` dla wszystkich rodzajów menu (`TwoOptionMenuStrings`).
- Parser `rustred_asm::map_events` (`MapEventsData`), 9 nowych kolumn trace'u.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `wymiana` (4829 klatek): Route 2, ABRA za MR.MIME, cała animacja, „Hey thanks!”, druga rozmowa | zgodny klatka w klatkę | lokalnie |
| `winda` (1284): panel, „Which floor?”, 2F, drżenie, dzwonek, wyjście na Celadon Mart 2F | zgodny | lokalnie |
| `przelacznik` (2188): Mansion 1F, YES (bramy podmienione z `RedrawMapView`), drugi raz NO | zgodny | lokalnie |
| `lawka` (762): ławka w Centrum w Viridian | zgodny | lokalnie |
| `mapa_sciana` (1049): dom Blue, „A TOWN MAP.”, mapa regionu, B | zgodny | lokalnie |
| 98 dotychczasowych golden trace'ów i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `zdarzenia_map_bez_wyroczni`: przyciski i poki z 5 nagrań w grze bez wyroczni — ten sam stan końcowy (mapa, pozycja, gatunki, przezwiska i OT, flagi wymian i zdarzeń, warpy, bloki mapy, ekran) | przechodzi | lokalnie |
| Testy jednostkowe (parser `map_events` + `proptest`, ławki z błędem przesunięcia, `ReplaceTileBlock` z przerysowaniem i bez), dane pokered (`zdarzenia_map_z_pokered`: tabele, grafiki = `.2bpp`, adresy `TradeTextPointers1–3` = `pokered.sym`) | przechodzą | lokalnie |
| `cargo test --workspace` (release) z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **509 testów, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| Wymiana, winda i przełącznik w oknie launchera, PORSCHE | — | nie uruchomiono (UI bez zmian) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- Nowe miejsca VBlank (w testach z wyroczni `# pc`, w grze bez): `_AddPartyMon.writeEVsLoop` (po animacji) i
  `ClearScreen.loop`; D60 (VBlank w następnym `Joypad` po `AddPartyMon`) tylko, gdy wyrocznia nie wskazuje innego
  miejsca.
- Czasy efektów z sumy nut + 1 (zgodne z trace'ami): `SFX_HEAL_HP` i `SFX_TRADE_MACHINE` 33, `SFX_SAFARI_ZONE_PA` 90;
  dźwięk nadal nie gra.
- Błąd `PrintBenchGuyText` (brak `inc hl`) odtworzony w obrębie tabeli; gdy przesunięta pętla wyjdzie poza nią
  (w grze czyta dalej ROM i VRAM), procedura kończy się komunikatem w konsoli.
- `TRADE_CANCEL_MENU` ze zwykłą ramką (klub kablowy poza zakresem), `ExternalClockTradeAnim` bez portu.
- Poprawki przy okazji: `AddPartyMon` gracza zeruje EV i pomija `AskName` przy `wMonDataLocation` ≠ 0,
  `RedrawRowOrColumn` pisze też do `vBGMap1`.
- Bez nagrania: odmowa i zły gatunek przy wymianie, tekst po wymianie innego zestawu, posągi sal, czasopisma, prawy
  plakat Oaka, posągi Indigo Plateau, ławka z błędem przesunięcia, B w menu pięter.
- Odłożone do **R44**: pomocnicy Oaka, `display_pokedex`, kafelki obracające, lornetka, PC Billa, skamieliny,
  tablica i zeszyty w szkole. Kosze w Vermilion, quiz na Cinnabar, gra Safari, przełączniki Mansion 2F–B1F,
  automaty i wymiany z warunkami na Cinnabar — w krokach fabuły.
- Kolejka #11/#20 i Walkthrough bez zmian.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowe dane z pokered (`trades.asm`, `bench_guys.asm`, `badge_maps.asm`, skrypty wind, grafiki i tilemapy wymiany) przez `PokeredDir` z limitami (64 wpisy, przezwisko ≤ 10 znaków, zestaw 0–2, 1–11 pięter zgodnych z celami, długości tilemap, liczby kafelków); zła tabela → błąd, nie panika (`proptest`) | brak podatności | lokalnie (testy) |
| Indeksy z pamięci gry (`wWhichTrade`, numer zestawu tekstów, bloki `ReplaceTileBlock`, piętro windy, przesunięta tabela ławek) przez `get()`/`wrapping_*`, pętle ograniczone | brak paniki przy złym stanie (`.sav`) | lokalnie (clippy, testy) |
| Bez `unsafe`, nowego I/O poza parserem, sieci, procesów i zależności | brak podatności | lokalnie (`cargo deny`, `cargo audit`) |
