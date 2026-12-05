# ETAP R20 — torba i leki w walce

Data: 2026-12-05. Decyzja: D84 (podział dawnego R20 „torba i łapanie”).

## Commity

| Hash | Tytuł |
|---|---|
| `617be95` | ETAP R20: torba i leki w walce (lista przedmiotów, mikstury, leki na statusy, REVIVE) |
| (ten commit) | ETAP R20 — dokumentacja |

## Podział (D84)

R20 torba i leki w walce · R21 Poké Ball i łapanie (`ItemUseBall`, rzut i potrząsanie, przezwisko, Pokédex, PC) ·
R22 ekran statusu, drużyna i torba z menu START · R23 trenerzy · R24 paczka, Pokédex, mama · R25 `.sav` · R26 pełny
launcher.

## Co zrobiono

- **Torba w walce** (`BagWasSelected`, `DisplayBagMenu`, `UseBagItem`): lista z `DisplayListMenuID` — nazwy
  z `ItemNames`, ilości „×NN” (bez ilości dla przedmiotów kluczowych, `IsKeyItem`), CANCEL, przewijanie z ▼,
  zapamiętana pozycja (`wBagSavedMenuItem`), B i CANCEL wracają do menu walki, zamiana i łączenie pozycji klawiszem
  SELECT (`HandleItemListSwapping`, ▷ przy pierwszej pozycji). Użycie zabiera turę (rusza się przeciwnik), licznik
  ruchu wiążącego maleje; użycie nieudane wraca do torby.
- **Leki** (`UseItem_`, `ItemUseMedicine`): menu drużyny „Use item on which #MON?”; mikstury, napoje i FULL RESTORE
  z paskiem HP rosnącym w menu drużyny (`BIT_PARTY_MENU_HP_BAR`, liczby na prawo od paska, `SFX_HEAL_HP`) i „X
  recovered by N!”; ANTIDOTE, BURN HEAL, ICE HEAL, AWAKENING, PARLYZ HEAL, FULL HEAL („was cured of poison!” i inne,
  `SFX_HEAL_AILMENT`; u Pokémona w walce statystyki kopiowane z drużyny); REVIVE i MAX REVIVE dla omdlałych (flaga
  doświadczenia); „It won't have any effect.”; witaminy i przedmioty bez użycia w walce — „This isn't the time…”.
- Dane z pokered: `data/items/names.asm`, `key_items.asm` (`bit_array`), `prices.asm` (`bcd3`).
- Poké Ball zapisuje `[R21]`, pozostałe przedmioty (X…, Poké Flute, PP, TM/HM, rower, wędki) `[R26]` i wracają do torby.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `dziki_torba` (2015 klatek): ITEM → B, przewinięcie do CANCEL, B w menu drużyny, POTION na pełne HP („no effect”), POTION na CHARMANDERA (pasek 8→22), tura przeciwnika | zgodny klatka w klatkę | lokalnie |
| `dziki_torba_leki` (2439): trucizna na mapie, SELECT — zamiana i połączenie dwóch ANTIDOTE, REVIVE bez efektu, REVIVE na omdlałego PIDGEYA (pasek 0→9), trucizna po turze, ANTIDOTE na zatrutego CHARMANDERA | zgodny | lokalnie |
| 47 dotychczasowych golden trace'ów i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `cargo test --workspace` z `POKERED_DIR` | **259 testów, 0 nieudanych** (w tym 52 w teście `golden`) | lokalnie |
| `cargo test --workspace` na czystym klonie pokered (`3c81434`) | **259 testów, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit` | bez uwag | lokalnie |
| gitleaks (hook pre-commit) | bez uwag (commit kodu) | lokalnie |
| Torba w oknie launchera | — | nie uruchomiono |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- Pętla `HandleMenuInput_.loop2` w walce robi 76 obrotów na klatkę (pomiar licznika migania ▼ w emulatorze, D84);
  poza walką model bez zmian — torba z menu START (R22) zmierzy swoją wartość.
- `IsKeyItem_` nadpisuje `wBuffer` 15 bajtami: 11 bajtów flag i 4 bajty kodu z ROM-u za tablicą (D84).
- `GetItemPrice` poza sklepem czyta spod wskaźnika zero (bajty z początku ROM-u) — port nie zapisuje wtedy
  `hItemPrice` (bajty są nadpisywane przed odczytem).
- Nowe miejsca VBlank (`IsKeyItem`, kopie nazw i flag, `GetName`, `PrintNumber` ilości, CANCEL, `DisplayListMenuIDLoop`
  po wydruku, `GetMonHeader` i wejście `Divide` w menu drużyny, HUD-y po torbie, `AddNTimes` drugiego ruchu w
  `LoadMovePPs`) z wyroczni tylko w testach; w grze bez — przy innej zawartości torby gra może się różnić o klatkę.
- `FIRST_PARTY_MENU_TEXT_ID` w porcie był $F8 (asm: $F0) — poprawione, bez wpływu na wcześniejsze etapy.
- Bez trace'u: FULL RESTORE, MAX/HYPER/SUPER POTION, napoje, leki na oparzenie, zamrożenie, sen i paraliż, FULL HEAL,
  MAX REVIVE, „This isn't the time…”, łączenie pozycji ponad 99, lek przy wiązaniu (Wrap).
- Skrypt `dziki_torba` wciska A przy drugim mignięciu ▼ po „appeared!” — trace przechodzi; `dziki_torba_leki` przy
  pierwszym (D75).

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowy kod: bez `unsafe`, I/O, sieci; indeksy przez `get()`, arytmetyka `wrapping_*` | brak podatności | lokalnie (clippy) |
| Parsery `key_items.asm` i `prices.asm`: `Result`, limity (256 bitów, 256 cen, cena ≤ 999999), `proptest` | brak paniki | lokalnie (testy) |
| Pętle przesuwania torby ograniczone do 100 par (brak `$FF` w uszkodzonej pamięci nie zapętla gry) | brak podatności | lokalnie (testy) |
| Limit kolumn trace'u podniesiony z 256 do 320 (parser trace'ów, narzędzie deweloperskie) | bez wpływu na grę | lokalnie |
| Zależności | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
