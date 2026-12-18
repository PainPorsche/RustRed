# ETAP R40 — Karta trenera i TOWN MAP z torby

Data: 2026-12-18. Decyzja: D106 (bez podziału).

## Commity

| Hash | Tytuł |
|---|---|
| `ad99ff6` | ETAP R40: Karta trenera i TOWN MAP z torby |
| (ten commit) | ETAP R40 — dokumentacja |

## Co zrobiono

- **Karta trenera** w menu START (`StartMenu_TrainerInfo`, `DrawTrainerInfo`, `TrainerInfo_*`): zdjęcie gracza
  (`RedPicFront` w prawym górnym rogu), NAME / MONEY / TIME (`PrintBCDNumber`, `PrintNumber`), dwie ramki karty,
  „BADGES” z kółkami; A albo B wraca do menu START (`ReloadMapData`, `RedisplayStartMenu`).
- **`DrawBadges`** (`engine/menus/draw_badges.rs`): numery 1–8, twarze liderów, a w miejscu zdobytych — odznaki.
- **TOWN MAP z torby** (`ItemUseTownMap` → `DisplayTownMap`): mapa regionu, gracz nad bieżącą mapą, migający kursor
  przesuwany góra / dół po `TownMapOrder` z zawinięciem i powtarzaniem przytrzymanego kierunku, nazwa miejsca w górnym
  wierszu; A/B wraca do torby. W walce — „This isn't the time…” (jak dotąd).
- Parser `rustred_asm::trainer_card` (grafika karty z PNG; `BlankLeaderNames` razem z kółkiem, jak w ROM-ie), kursor
  i `TownMapOrder` w `TownMapData`.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `karta_trenera` (818 klatek): karta bez odznak, po `poke wObtainedBadges $A5` z odznakami 1, 3, 6, 8; pieniądze 12345, czas 12:34 | zgodny klatka w klatkę | lokalnie |
| `town_map` (1048): mapa z Pallet Town, 3 × góra, przytrzymana góra (powtarzanie), 12 × dół z zawinięciem na POWER PLANT, B do torby | zgodny | lokalnie |
| 88 dotychczasowych golden trace'ów i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `karta_i_town_map_bez_wyroczni`: przyciski z obu nagrań w grze bez wyroczni — ten sam stan końcowy (ekran, VRAM, odznaki, zmienne karty i mapy) | przechodzi | lokalnie |
| `draw_badges` (test jednostkowy), `kolejnosc_miejsc` + `proptest`, `grafika_karty_trenera_i_kursora` (PNG = `.2bpp`/`.1bpp` z `make red`) | przechodzą | lokalnie |
| `cargo test --workspace` (release) z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **472 testy, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| Karta i TOWN MAP w oknie launchera, PORSCHE | — | nie uruchomiono (UI bez zmian) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- Dekompresja `RedPicFront` na karcie trwa 36 klatek (w przemowie Oaka 32): w grze stała, w testach wyrocznia.
- VBlank w `UpdateSprites` listy torby przy wielu NPC (laboratorium) tylko z trace'u w testach — w grze lista może
  otworzyć się klatkę wcześniej niż na GB.
- Palety SGB karty i mapy pominięte (jak dotąd). Bez nagrania: TOWN MAP z mapy zewnętrznej i w lochu, w walce,
  karta z 8 odznakami i czasem ≥ 100 godzin.
- Kolejka #11/#20 i Walkthrough bez zmian: „mapa_od_daisy” wymaga skryptu Daisy (R46); teleport kroku daje TOWN MAP,
  którego teraz można użyć. FLY (`LoadTownMap_Fly`) — R42.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowe pliki pokered (5 PNG karty, kursor, `town_map_order.asm`) czytane przez `PokeredDir` z limitami; zła liczba kafelków albo stała → błąd, nie panika (`proptest` dla `TownMapOrder`) | brak podatności | lokalnie (testy) |
| `wWhichTownMapLocation` i tablice odznak z pamięci gry: indeksy przez `get()`, adresy `wrapping_*` | brak paniki przy złym stanie pamięci (np. z `.sav`) | lokalnie (clippy, testy) |
| Bez `unsafe`, nowego I/O poza parserem, sieci, procesów i zależności | brak podatności | lokalnie (`cargo deny`, `cargo audit`) |
