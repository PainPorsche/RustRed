# ETAP R28 — AREA w Pokédexie

Data: 2026-12-11/12. Decyzja: D92 (bez podziału).

## Commity

| Hash | Tytuł |
|---|---|
| `bf17ecc` | ETAP R28: AREA w Pokédexie — mapa regionu z gniazdami gatunku |
| (ten commit) | ETAP R28 — dokumentacja |

## Co zrobiono

- **Dane mapy regionu** (`rustred_asm::town_map`, `TownMapData`): RLE `CompressedMap` (`gfx/town_map/town_map.rle`),
  kafelki `WorldMapTileGraphics` i ikona gniazda z PNG, `ExternalMapEntries` / `InternalMapEntries` z nazwami
  z `data/maps/names.asm`; parser stałych zna `end_indoor_group` (`INDOORGROUP_*`).
- **AREA** (`engine::items::town_map`): `LoadTownMap_Nest` — `LoadTownMap` (ramka, VRAM przy wyłączonym LCD, mapa
  z RLE), `DisplayWildLocations` (`FindWildLocationsOfMon` po trawie i wodzie 248 map, `ZeroOutDuplicatesInList`,
  ikona dla każdej mapy poza Cerulean Cave albo ramka „AREA UNKNOWN”), gracz nad bieżącą mapą
  (`DrawPlayerOrBirdSprite`, `WriteTownMapSpriteOAM`), „<NAZWA>'s NEST”, czekanie na A/B z miganiem co 25 klatek
  (`TownMapSpriteBlinkingAnimation` w `WaitForTextScrollButtonPress`), `ExitTownMap`; menu boczne wraca z `b = 0`
  (ponowne kafelki Pokédexu).
- **VBlank w długiej pracy** (D92): w testach wyrocznia `# pc` (numer mapy w C, HL i DE pętli zerowania), w grze
  zegar cykli M policzony z instrukcji asm (pierwszy VBlank po ≈ 13 900 cyklach, kolejne co ≈ 14 070).
- **Lista Pokédexu**: nowe miejsca VBlank z wyroczni — koniec `GetMonName`, `.skipGettingName`, `Predef`.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `area_nieznany` (389 klatek): BULBASAUR → AREA, „AREA UNKNOWN”, A, powrót do listy, B, B | zgodny klatka w klatkę | lokalnie |
| `area_gniazda` (599): PIDGEY (prawo ×2, dół ×6) → AREA, gniazda migające, gracz nad Pallet Town, B, B | zgodny | lokalnie |
| 68 dotychczasowych golden trace'ów i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `area_bez_wyroczni`: w grze bez wyroczni 11 (PIDGEY) i 10 (BULBASAUR) klatek od wygaszenia do migania jak w emulatorze, miganie, OAM gracza, napisy | przechodzi | lokalnie |
| Testy jednostkowe: RLE, wpisy mapy regionu, `end_indoor_group`, OAM gracza, zerowanie powtórzeń; `proptest` parsera | przechodzą | lokalnie |
| `cargo test --workspace` z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **318 testów, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit` | bez uwag | lokalnie |
| gitleaks (hook pre-commit) | bez uwag | lokalnie |
| AREA w oknie launchera | — | nie uruchomiono (UI bez zmian) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- VBlank w `DisplayWildLocations` w grze z zegara cykli (D92) — przy innej fazie przerwania przed pracą (muzyka,
  sprite'y) albo bardzo długiej liście gniazd gra może różnić się o klatkę; nowe miejsca VBlank listy Pokédexu tylko
  w testach.
- Palety SGB (`SET_PAL_TOWN_MAP`) pominięte; zapis `TownMapCoordsToOAMCoords` pod adres nazwy w ROM-ie (rejestr MBC,
  bez skutku) pominięty; dwa wiersze ramki 20 × 20 poza `wTileMap` pominięte (nadpisuje je kopia OAM).
- Bez trace'u: gniazda w wodzie, pominięcie Cerulean Cave, AREA z mapy wewnętrznej poza Pallet Town, 64 gniazda.
- TOWN MAP z torby (`DisplayTownMap`) i FLY (`LoadTownMap_Fly`) — wspólny kod gotowy, bez kroku w planie (D92).

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Parser `town_map`: RLE do bajtu 0 najwyżej 4096 bajtów, najwyżej 256 wpisów i 1024 nazwy, współrzędne 0–15, grupy przez `u8::try_from`, błąd zamiast paniki (`proptest`) | brak podatności | lokalnie (testy, clippy) |
| RLE w silniku: zapis przez `Gb::w8` (adres poza modelem ignorowany), bez indeksowania; seria 0 = 256 bajtów jak w asm | brak podatności | lokalnie |
| `FindWildLocationsOfMon`: lista do `wBuffer` przez `w8` z `wrapping_add` (jak w asm, bez paniki przy długiej liście) | brak podatności | lokalnie |
| Zależności | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
