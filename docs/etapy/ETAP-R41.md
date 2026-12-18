# ETAP R41 — Ruchy pola: Cut, Strength, Flash, Dig, Teleport

Data: 2026-12-18. Decyzja: D107 (bez podziału).

## Commity

| Hash | Tytuł |
|---|---|
| `cc7d168` | ETAP R41: Ruchy pola |
| (ten commit) | ETAP R41 — dokumentacja |

## Co zrobiono

- **Menu drużyny** (`StartMenu_Pokemon.choseOutOfBattleMove`): odznaka z `wObtainedBadges` („No! A new BADGE is
  required.”), CUT, STRENGTH, FLASH, DIG, TELEPORT; po udanym ruchu menu START zamyka się przez `CloseTextDisplay`
  (`StartSubMenuExit::Closed`). FLY i SURF — R42 (zapis w konsoli).
- **CUT** (`engine/overworld/cut.rs`, `cut2.rs`): drzewo ($3D, w sali $50) albo trawa ($52) przed graczem, „X hacked
  away with CUT!”, liście / połówki drzewa w OAM 36–39 z miganiem `rOBP1`, `ReplaceTreeTileBlock`
  (`CutTreeBlockSwaps`), `RedrawMapView` (9 klatek po dwa wiersze przez VBlank); „There isn't anything to CUT!”.
- **STRENGTH** (`field_move_messages.rs`, `push_boulder.rs`, `dust_smoke.rs`, `player_state.rs`): tekst z krzykiem
  (`text_asm` w trakcie tekstu), `BIT_STRENGTH_ACTIVE`, pchanie głazu przy drugiej próbie (`TryPushingBoulder`,
  `CheckForCollisionWhenPushingBoulder`, `CheckForBoulderCollisionWithSprites`, `MoveSprite`), kurz
  (`AnimateBoulderDust`), `BIT_PUSHED_BOULDER`; `BoulderText` przy A.
- **FLASH**: `wMapPalOffset` = 0 (ciemne jaskinie — Rock Tunnel — były od R4). **DIG**: Escape Rope jako
  `wPseudoItemID`. **TELEPORT**: tylko na mapie zewnętrznej, „Warp to the last #MON CENTER.”, 60 klatek, warp ucieczki.
- **Dziury i warpy lochów**: `IsPlayerOnDungeonWarp`, `.usedDungeonWarp` w `LoadSpecialWarpData`
  (`DungeonWarpList`/`DungeonWarpData` z parsera), `LeaveMapThroughHoleAnim`; skrypty Seafoam Islands 1F, B1F, B2F
  (głaz w dziurze znika i pojawia się piętro niżej, zdarzenia `EVENT_SEAFOAM*_BOULDER*_DOWN_HOLE`).
- Parser: `read_dungeon_warps`, `CutTreeBlockSwaps`, kafelek kurzu (`smoke.png`) w `OverworldData`; `Sfx::Cut` (24)
  i `Sfx::PushBoulder` (51 — suma nut); limit kolumn trace'u 320 → 400; 6 nowych kolumn (`wStatusFlags1`, `wCutTile`,
  `wBoulderSpriteIndex`, `wTileInFrontOfBoulderAndBoulderCollisionResult`, `wDungeonWarpDestinationMap`,
  `wWhichDungeonWarp`).

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `ciecie` (2126 klatek): Route 2 — CUT bez odznaki, drzewo (5, 10) i trawa (3, 7) | zgodny klatka w klatkę | lokalnie |
| `teleport` (1654): w bramie lasu „can't use TELEPORT now.”, na Route 2 teleport do Viridian City | zgodny | lokalnie |
| `flash_dig` (1442): ciemny Rock Tunnel 1F — FLASH, potem DIG do Viridian City | zgodny | lokalnie |
| `sila_dziura` (2104): Seafoam 1F — STRENGTH z krzykiem, `BoulderText`, głaz 5 razy do dziury (17, 6), gracz spada na B1F | zgodny | lokalnie |
| 90 dotychczasowych golden trace'ów i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `ruchy_pola_bez_wyroczni`: przyciski i poki z 4 nagrań w grze bez wyroczni — ten sam stan końcowy (mapa, pozycja, `wOverworldMap`, paleta, flagi, obiekty, ekran) | przechodzi | lokalnie |
| Testy jednostkowe (`read_dungeon_warps` + `proptest`, przesunięcia animacji, `ReplaceTreeTileBlock`, dziura, piętra Seafoam), dane pokered (`ruchy_pola_z_pokered`: 12 warpów lochów, 9 bloków drzew, kurz = `.2bpp`) | przechodzą | lokalnie |
| `cargo test --workspace` (release) z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **484 testy, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| Ruchy pola w oknie launchera, PORSCHE | — | nie uruchomiono (UI bez zmian) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- VBlank w `CopyData` po `LoadCurrentMapView` w CUT: w grze zawsze (praca po `Delay3` nie mieści się w klatce),
  w testach z wyroczni. Inne miejsca VBlank przy CUT i głazie zgodne bez wyroczni.
- `SFX_CUT` 24 i `SFX_PUSH_BOULDER` 51 klatek z sumy nut (nic na nie nie czeka w nagraniach); krzyk STRENGTH z tabeli
  krzyków; palety SGB (`RunDefaultPaletteCommand`) pominięte.
- Bez nagrania: CUT w sali (Cerulean / Vermilion — drzewo $50), STRENGTH przy kolizji za głazem (schody, różnica
  wysokości, inny sprite), głaz przy dolnej krawędzi (błąd `AdjustOAMBlockYPos2`), DIG z budynku i odmowa DIG,
  TELEPORT na Indigo Plateau, dziury Victory Road 3F i Pokémon Mansion 3F (skrypty z trenerami i przełącznikami —
  R60, R61), Seafoam B3F/B4F (prądy wody — R42/R59).
- Kolejka #11/#20 i Walkthrough bez zmian: kroki „jeszcze nie działa” czekają na skrypty map, nie na ruchy pola.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowe dane z pokered (`special_warps.asm`, `cut_tree_blocks.asm`, `smoke.png`) przez `PokeredDir` z limitami (64 warpy, `rows`, liczba kafelków); zła tabela → błąd, nie panika (`proptest` dla `read_dungeon_warps`) | brak podatności | lokalnie (testy) |
| Adresy z pamięci gry (`wCurrentTileBlockMapViewPointer`, indeks głazu, dziury) liczone `wrapping_*`, tablice przez `get()`; mapa spoza `DungeonWarpList` (np. z `.sav`) — pozycja bez zmian zamiast czytania dalej | brak paniki przy złym stanie | lokalnie (clippy, testy) |
| Limit kolumn trace'u 400 (narzędzie testowe, nie aplikacja) | bez wpływu na wydanie | lokalnie |
| Bez `unsafe`, nowego I/O poza parserem, sieci, procesów i zależności | brak podatności | lokalnie (`cargo deny`, `cargo audit`) |
