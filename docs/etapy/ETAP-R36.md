# ETAP R36 — TM/HM i kamienie ewolucyjne

Data: 2026-12-16. Decyzja: D102 (podział znaczników `[R36]` według planu D101).

## Commity

| Hash | Tytuł |
|---|---|
| `a5674d2` | ETAP R36: TM/HM i kamienie ewolucyjne |
| (ten commit) | ETAP R36 — dokumentacja |

## Co zrobiono

- **TM i HM z torby** (`ItemUseTMHM`): „Booted up a TM!” / „an HM!”, „It contained X! Teach X to a #MON?”, YES/NO, menu
  drużyny z ABLE / NOT ABLE, nauka przez `LearnMove` z R16. TM znika po nauce, HM zostaje. Pokémon, który nie może się
  nauczyć ruchu („is not compatible…”) albo już go zna („knows X!”), wraca do wyboru.
- **Kamienie ewolucyjne** (`ItemUseEvoStone`): menu drużyny z ABLE / NOT ABLE, ewolucja przez `TryEvolvingMon`, której
  B nie przerywa, „It won't have any effect.” bez zużycia kamienia.
- **Nazwy i ceny maszyn**: `GetMachineName` („TM01”, „HM05”) w torbie, sklepie i tekstach, `GetMachinePrice`
  w sklepach z TM; HM bez ilości na liście, nie do wyrzucenia i nie do sprzedania.
- **Dane** (`rustred_asm::machines`): `TechnicalMachines` z makr `add_tm`/`add_hm`, flagi nauki gatunków (`tmhm`), ceny
  TM (`nybble`).
- **Znaczniki `[R36]`** odłożonych części mają numery z planu: R37 (Itemfinder), R39 (pozostałe przedmioty, EXP. ALL),
  R40 i R41 (ruchy pola, rower, wędki), R45 (pokaz starca), R53 (duch), R55 (Safari Zone); kabel — poza 1.0.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `tm_nauka` (1758 klatek): TM01 — NO; YES i PIDGEY (NOT ABLE, „not compatible”), B; YES i CHARMANDER — MEGA PUNCH w wolnym miejscu, TM znika | zgodny klatka w klatkę | lokalnie |
| `hm_lista` (2341): HM01 przy czterech ruchach, STRENGTH nie do zapomnienia, CUT zamiast SCRATCH, HM zostaje, „knows CUT!”, TOSS „too important” | zgodny | lokalnie |
| `kamien` (2020 klatek): THUNDERSTONE — B, CHARMANDER bez efektu, PIKACHU → RAICHU (B w animacji nie przerywa), jeden kamień mniej | zgodny | lokalnie |
| `sklep_tm` (2317): Celadon Mart 2F — nazwy i ceny TM, kupno, za mało pieniędzy, HM nie do sprzedania, TM za pół ceny | zgodny | lokalnie |
| 71 dotychczasowych golden trace'ów i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `tm_hm_kamien_bez_wyroczni`: te same przyciski w grze bez wyroczni — ruchy, PP, gatunki i torba jak w emulatorze | przechodzi | lokalnie |
| `TechnicalMachines`, 50 cen TM i flagi 150 gatunków bajt w bajt z ROM-em (`make red`) | zgodne | lokalnie (na czystym klonie tylko wybrane wartości) |
| `cargo test --workspace` (release) z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **429 testów, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| TM i kamienie w oknie launchera, PORSCHE | — | nie uruchomiono (UI bez zmian) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- VBlank w rysowaniu menu z ABLE / NOT ABLE: przy dwóch Pokémonach nie wypada; przy sześciu zmierzony w emulatorze
  (TM: 3. i 5. wpis, kamień: 3. i 6.) i wpisany jako stałe miejsca — inna drużyna może różnić się o klatkę.
- Nowe miejsca VBlank tylko w testach: cyfry `PrintBCDNumber` (ramka pieniędzy), `FormatMovesString.done`.
- `SFX_HEAL_AILMENT` poza walką trwa 26 klatek (dotąd 0), w grze po kamieniu; na Game Boyu bywa dłużej o perkusję muzyki
  (D86). `SFX_DENIED` 28 klatek z sumy nut — nic na niego nie czeka.
- Za danymi ewolucji krótszymi niż 13 bajtów port wpisuje do `wEvoDataBuffer` zera zamiast następnego gatunku z ROM-u.
- **Znaleziona stara luka**: port nie ma statystyk MEW (`MewBaseStats`, osobny plik), więc `GetMonHeader` zostawia
  nagłówek poprzedniego Pokémona — MEW z edytora zapisu pokaże złe ABLE / NOT ABLE. Do poprawienia w R38 (PC).
- Bez trace'u: rezygnacja z nauki („did not learn”) z TM — TM zostaje, kamień Eevee, MOON STONE, TM w walce („This
  isn't the time…”), pełna torba przy kupnie TM.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowe parsery (`machines.rs`): pliki przez `PokeredDir`, dokładna liczba maszyn i cen, ceny 0–9, nieznany ruch = błąd; `proptest` | brak podatności | lokalnie (testy, clippy z `arithmetic_side_effects`) |
| Numery z gry (`wCurItem`, `wWhichPokemon`, gatunek) — także z `.sav`: tabele przez `get()`, adresy `wrapping`, pętla wpisów ewolucji skraca dane w każdym obrocie | brak podatności | lokalnie (testy, clippy) |
| Bez `unsafe`, I/O, sieci, procesów i nowych zależności | brak podatności | lokalnie (`cargo deny`, `cargo audit`) |
