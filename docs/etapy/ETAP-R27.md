# ETAP R27 — Sklep i Pokédex z menu START

Data: 2026-12-10. Decyzja: D91 (podział: AREA → R28, `.sav` → R29, pełny launcher → R30).

## Commity

| Hash | Tytuł |
|---|---|
| `3df441d` | ETAP R27: sklep, Pokédex z menu START, ocena Pokédexu u Oaka |
| (ten commit) | ETAP R27 — dokumentacja |

## Co zrobiono

- **Sklep** (`engine::events::pokemart`): `TX_SCRIPT_MART` w `DisplayTextID` (asortyment z `data/items/marts.asm`,
  makro `script_mart`), „Hi there!”, ramka pieniędzy (`DisplayMoneyBox`), BUY / SELL / QUIT (`DoBuySellQuitMenu`),
  lista z cenami (`PRICEDITEMLISTMENU`), ilość z łączną ceną (dodawanie BCD, pół ceny przy sprzedaży), YES/NO,
  `SFX_PURCHASE`, „Here you are!”, „You don't have enough money.”, pełna torba, przedmioty kluczowe i HM nie do
  sprzedania, „Is there anything else…”, „Thank you!”. Sprzedawca w Viridian Mart po paczce otwiera sklep.
- **BCD**: `SubBCD`, ogólne `DivideBCD` (także połowa pieniędzy po porażce), `StringCmp`.
- **Pokédex z menu START** (`engine::menus::pokedex`): `ShowPokedexMenu`, lista z SEEN/OWN, numerami, Poké Ballem przy
  złapanych i kreskami przy niewidzianych, przewijanie (góra/dół, lewo/prawo o 7), menu boczne DATA (strona danych
  z R8b), CRY, QUIT; po wyjściu `ReloadMapData` i powrót do menu START.
- **Ocena Pokédexu** (`engine::events::pokedex_rating`): „#DEX completion is: N #MON seen, M #MON owned”, tekst oceny
  z `DexRatingsTable`, czekanie na A/B; po Hall of Fame zapis liczników do `wDexRatingNumMonsSeen…`.
- **Numeracja (D91)**: odwołania `[R28]`/`[R29]` w kodzie, PLAN, README, DESIGN_SPEC i PROGRESS przesunięte o jeden.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `sklep` (1554 klatki): kupno 2 POKé BALLi, BURN HEAL ×99 — za mało pieniędzy, sprzedaż 2 POTION za pół ceny, paczka nie do sprzedania, QUIT | zgodny klatka w klatkę | lokalnie |
| `pokedex_menu` (716): START → POKéDEX, lista, przewijanie, CRY, DATA (dwie strony opisu), QUIT, powrót do menu START | zgodny | lokalnie |
| `ocena` (962): rozmowa z Oakiem, ocena dla 11 złapanych | zgodny | lokalnie |
| 65 dotychczasowych golden trace'ów i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `sklep_pokedex_ocena_bez_wyroczni`: kupno przy ladzie (pieniądze − 200 ¥ na sztukę), Pokédex z menu START, ocena u Oaka — w grze bez wyroczni | przechodzi | lokalnie |
| Testy jednostkowe: `script_mart`, odejmowanie BCD (`daa` po `sbc`), progi oceny | przechodzą | lokalnie |
| `cargo test --workspace` z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **310 testów, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit` | bez uwag | lokalnie |
| gitleaks (hook pre-commit) | bez uwag | lokalnie |
| Sklep i Pokédex w oknie launchera | — | nie uruchomiono (UI bez zmian) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- AREA (mapa gniazd) — R28: w menu bocznym komunikat w konsoli i powrót do menu bocznego.
- VBlank w długiej pracy (pętla ceny × ilość, `UpdateSprites` w ramkach sklepu, rysowanie listy Pokédexu) w testach
  z wyroczni `# pc`, w grze przybliżenia (D91) — przy innych gatunkach lub ilościach gra może różnić się o klatkę.
- Dźwięk: `SFX_PURCHASE` jako czas (19 klatek); krzyk w CRY i dźwięk oceny nie grają.
- Bez trace'u: pełna torba w sklepie, NO w YES/NO, B w wyborze ilości i w menu bocznym, gatunek niewidziany na liście,
  sklepy z TM (ceny i nazwy TM — `[R30]`), ocena po Hall of Fame, pusta torba przy SELL.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Parser `script_mart`: liczba przedmiotów przez `u8::try_from`, wartości przez `eval` z limitem, `$FF` na końcu; błąd = tekst nieobsługiwany, bez paniki (`proptest` parsera tekstów) | brak podatności | lokalnie (testy, clippy) |
| `LoadItemList`: kopia asortymentu do `wItemList` najwyżej 64 bajty, do `$FF` | brak podatności | lokalnie |
| BCD (`sub_bcd`, `divide_bcd`): arytmetyka `wrapping`/`checked`, dzielenie przez 0 bez paniki | brak podatności | lokalnie (testy) |
| Lista Pokédexu: szukanie ostatniego widzianego gatunku ograniczone do 256 bajtów, indeksy przez `get()` | brak podatności | lokalnie |
| Zależności | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
