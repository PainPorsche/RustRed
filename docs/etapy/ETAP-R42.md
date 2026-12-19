# ETAP R42 — Rower, Surf, Fly i wędki

Data: 2026-12-19. Decyzja: D108 (bez podziału).

## Commity

| Hash | Tytuł |
|---|---|
| `5b1d520` | ETAP R42: Rower, Surf, Fly i wędki |
| (ten commit) | ETAP R42 — dokumentacja |

## Co zrobiono

- **Rower** (`ItemUseBicycle`): z torby wsiadanie („got on the BICYCLE!”) tam, gdzie `IsBikeRidingAllowed` (tilesety
  z `BikeRidingTilesets`, Route 23, Indigo Plateau), inaczej „No cycling allowed here.”; zsiadanie; w walce i na
  wodzie „This isn't the time…”. Jazda dwa razy szybciej (`DoBikeSpeedup` było od R3), grafika `RedBikeSprite`
  w `LoadPlayerSpriteGraphics` (rower poza dozwolonym miejscem i Surf bez `hTileAnimations` → pieszo).
  `CheckForceBikeOrSurf` w `EnterMap`: wymuszony rower na wejściach na Cycling Road (`BIT_ALWAYS_ON_BIKE`) i Surf
  na prądach Seafoam B3F/B4F (`ForcedBikeOrSurfMaps`).
- **SURF** z menu drużyny (`IsSurfingAllowed` — „Cycling is fun! Forget SURFing!”, „The current is much too fast!”;
  `ItemUseSurfboard`, `IsNextTileShoreOrWater`, `TilePairCollisionsWater`): wejście na wodę krokiem symulowanym
  przyciskiem, grafika `SeelSprite`, pływanie (`CollisionCheckOnWater` w pętli mapy), zejście krokiem na przechodni
  ląd albo ponownym SURF („There's no place to get off!”); „No SURFing on X here!”.
- **FLY** z menu drużyny: poza mapą zewnętrzną „X can't FLY here.”, mapa lotu (`ChooseFlyDestination`,
  `LoadTownMap_Fly`, `BuildFlyLocationsList` — tylko odwiedzone miasta, ▲▼, „To NAZWA”), B wraca do menu drużyny,
  A — `BIT_FLY_WARP`/`BIT_USED_FLY`; odlot ptaka w `_LeaveMapAnim` (machanie w miejscu, `FlyAnimationScreenCoords1/2`)
  i lądowanie w `EnterMapAnim` (`FlyAnimationEnterScreenCoords`), `LoadBirdSpriteGraphics`, `DoFlyAnimation`.
- **Wędki** (`ItemUseOldRod` — MAGIKARP poz. 5, `ItemUseGoodRod` — `GoodRodMons`, `ItemUseSuperRod` —
  `ReadSuperRodData`; `FishingInit`, `RodResponse`, `FishingAnim` z `RedFishingTiles`, wędką w OAM 39, drganiem
  i dymkiem „!”): „Not even a nibble!”, „Looks like there's nothing here.”, „Oh! It's a bite!” i walka po zamknięciu
  menu (`wCurOpponent`). Walki na wodzie (`wWaterRate`, `wWaterMons`) działały od R9.
- Parser `rustred_asm::travel` (`TravelData`), `Sfx::Fly` (32), `PlayDefaultMusic` jako czekanie na efekt, 5 nowych
  kolumn trace'u (`wWalkBikeSurfState`, `wWalkBikeSurfStateCopy`, `wRodResponse`, `wFlyAnimCounter`,
  `wFlyAnimBirdSpriteImageIndex`).

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `rower` (1734 klatki): dom Reda „No cycling allowed here.”, Pallet Town — wsiadanie, jazda (9 klatek na krok), zsiadanie | zgodny klatka w klatkę | lokalnie |
| `surf` (1856): „No SURFing on PIDGEY here!”, wejście na wodę z brzegu (6, 13), pływanie, zejście krokiem na ląd (7, 13) | zgodny | lokalnie |
| `lot` (2478): „PIDGEY can't FLY here.”, mapa lotu góra/góra/dół/B, znowu FLY, Viridian City — odlot ptaka i lądowanie | zgodny | lokalnie |
| `wedka` (4256): OLD ROD — branie, dymek, walka z MAGIKARPEM i ucieczka; GOOD ROD i SUPER ROD — „Not even a nibble!” | zgodny | lokalnie |
| 94 dotychczasowe golden trace'y i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `podroze_bez_wyroczni`: przyciski i poki z 4 nagrań w grze bez wyroczni — ten sam stan końcowy (mapa, pozycja, stan pieszo/rower/Surf, `wRodResponse`, flagi, ekran) | przechodzi | lokalnie |
| Testy jednostkowe (`read_force_bike_surf`, `read_super_rod_data` + `proptest`, lista miast lotu z zawijaniem, wymuszony rower i Surf, woda i brzeg przed graczem), dane pokered (`podroze_z_pokered`: tabele, grafiki = `.2bpp`) | przechodzą | lokalnie |
| `cargo test --workspace` (release) z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **496 testów, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| Rower, Surf, lot i wędki w oknie launchera, PORSCHE | — | nie uruchomiono (UI bez zmian) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- Nowe miejsce VBlank: `UpdateSpriteImage` wołane z `CheckSpriteAvailability` (przed odliczeniem opóźnienia ruchu
  NPC) — w testach rozpoznane po rejestrze B (≠ stan ruchu NPC), całe przeliczenie sprite'a po przerwaniu (D108).
- Muzyka (rower, Surf, mapa) nie gra — `PlayDefaultMusic` to czekanie na koniec efektu; `SFX_FLY` 32 klatki z sumy
  nut (nic na niego nie czeka w nagraniach); `SFX_COLLISION` bez czasu.
- Bez nagrania: wymuszony rower na Cycling Road i „Cycling is fun!”, prądy Seafoam B3F/B4F i „The current is much too
  fast!” (skrypty prądów — R59), zejście z wody ponownym SURF i „There's no place to get off!”, trap S.S. Anne
  (`SHIP_PORT`), „Looks like there's nothing here.” (mapa bez `SuperRodData`), branie z GOOD/SUPER ROD, walka na wodzie
  w trakcie Surfa, wędka zwrócona w górę (chowanie wędki na czas dymku), FLY z zawinięciem listy w dół.
- Nagrania startują w domu Reda: po warpie emulatora gracz nie ma `BIT_STANDING_ON_WARP`, więc wychodzi krokiem
  w górę i w dół na dywan.
- Kolejka #11/#20 i Walkthrough bez zmian: kroki „jeszcze nie działa” czekają na skrypty map (rower ze sklepu — R47,
  HM-y z fabuły — R49 i dalej).

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowe dane z pokered (`force_bike_surf.asm`, `super_rod.asm`, `good_rod.asm`, tabele tilesetów, współrzędne animacji, 7 PNG) przez `PokeredDir` z limitami (256 wpisów, 16 ryb w grupie, liczba kafelków); zła tabela → błąd, nie panika (`proptest`); grupa bez ryb odrzucona (w asm pętla losowania bez końca) | brak podatności | lokalnie (testy) |
| Indeksy z pamięci gry (lista miast lotu, kierunek gracza → `FishingRodOAM`, numer ryby, sprite przed graczem) przez `get()`/`wrapping_*`, pętle ograniczone | brak paniki przy złym stanie (`.sav`) | lokalnie (clippy, testy) |
| Bez `unsafe`, nowego I/O poza parserem, sieci, procesów i zależności | brak podatności | lokalnie (`cargo deny`, `cargo audit`) |
