# ETAP R26 — Paczka, Pokédex, mama

Data: 2026-12-10. Decyzja: D90 (podział: sklep i Pokédex z menu START → R27, `.sav` → R28, pełny launcher → R29).

## Commity

| Hash | Tytuł |
|---|---|
| `452ccbf` | ETAP R26: paczka, Pokédex, mama (Viridian City, Viridian Mart, laboratorium, dom Reda) |
| (ten commit) | ETAP R26 — dokumentacja |

## Co zrobiono

- **Viridian City** (`scripts::viridian_city`): bez Pokédexu śpiący starzec na (19, 9) zawraca gracza („You can't go
  through here!”, krok w dół), zamknięta sala na (32, 8), siedem odznak otwiera salę; teksty NPC zależne od postępu.
- **Viridian Mart** (`scripts::viridian_mart`): sprzedawca zatrzymuje gracza, kroki do lady, „His order came in…”
  z dźwiękiem, `GiveItem` paczki (`home::give`); po dostarczeniu paczki druga tabela tekstów (sprzedawca = sklep).
- **Laboratorium** (kroki 15–17 `OaksLab`, `OaksLabOak1Text`): oddanie paczki, rywal „Gramps!” wchodzi drogą zależną
  od pozycji gracza, Pokédex (znikają ze stołu, `EVENT_GOT_POKEDEX`), starzec w Viridian wstaje, rywal na Route 22,
  Pallet Town na krok Daisy; `OaksLab_TextPointers2` po Poké Ballach od Oaka.
- **Mama** (`scripts::reds_house_1f`): „You should take a quick rest.”, ściemnienie do bieli, `HealParty`, melodia
  leczenia (136 klatek), rozjaśnienie, „looking great!”.
- **Dane**: tabela tekstów z `dw`/`const_def` (Viridian Mart nie miał tekstów) i `<Mapa>_TextPointers2`
  (`MapData.texts2`); `wCurMapTextPtr` z nagłówka mapy; `CountSetBits`, `IsItemInBag`, `GetQuantityOfItemInBag`.
- **Menu START z POKéDEX**: dłuższe menu kończy klatkę — VBlank przerywa `UpdateSprites` po `DrawStartMenu`
  (wyrocznia w testach, D57 w grze).
- **Numeracja (D90)**: odwołania `[R26]`–`[R28]` w kodzie, PLAN, README, DESIGN_SPEC i PROGRESS przesunięte o jeden.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `paczka` (2100 klatek): wyjście z Centrum Pokémon, starzec zawraca gracza, Viridian Mart — sprzedawca, kroki do lady, paczka, ponowna rozmowa | zgodny klatka w klatkę | lokalnie |
| `pokedex` (4694 klatki): oddanie paczki, „Gramps!”, rozmowa, Pokédex, rywal wychodzi, ponowna rozmowa z Oakiem, menu START z POKéDEX | zgodny | lokalnie |
| `mama` (819): leczenie (HP, trucizna, PP), melodia, ściemnienie i rozjaśnienie | zgodny | lokalnie |
| 62 dotychczasowe golden trace'y i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `paczka_pokedex_mama_bez_wyroczni`: te same sceny w grze (bez wyroczni, A co 40 klatek) — paczka, Pokédex, krok Daisy, leczenie | przechodzi | lokalnie |
| Parser tabel tekstów: test jednostkowy, `proptest`, dane pokered (Viridian Mart 5 + 3, laboratorium 27 + 11) | przechodzi | lokalnie |
| `cargo test --workspace` z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **303 testy, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit` | bez uwag | lokalnie |
| gitleaks (hook pre-commit) | bez uwag | lokalnie |
| Sceny w oknie launchera | — | nie uruchomiono (UI bez zmian) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- Melodia leczenia jako czas: w grze 136 klatek (pomiar), w testach z wyroczni `# pc`; muzyka rywala i mapy pominięta.
- Sprzedawca po paczce i ocena Pokédexu u Oaka (`DisplayDexRating`) zapisują komunikat w konsoli — R27.
- Pokaz łapania starca (kroki 1–2 Viridian City, `ViridianCityOldManText`) i TM42 rybaka — kolejne etapy.
- Golden `paczka` startuje w Centrum Pokémon w Viridian: warp w obrębie tego samego tilesetu nie zmienia pozycji gracza
  (`LoadDestinationWarpPosition` tylko przy zmianie tilesetu), a `wLastMap` trzeba wpisać `poke`.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Parser tabel tekstów (`dw`, `const_def`, `TextPointers2`): bez paniki, koniec na pierwszej obcej linii, `proptest` | brak podatności | lokalnie (testy, clippy) |
| `give_item`, `remove_parcel`, `get_quantity_of_item_in_bag`: listy przez `get()`/`chunks`, pełny plecak = `false` | brak podatności | lokalnie |
| `DisplayTextID` z drugą tabelą: numer tekstu przez `get()` (brak wpisu = brak tekstu) | brak podatności | lokalnie |
| Zależności | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
