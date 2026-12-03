# ETAP R16 — nauka ruchu i ewolucja

Data: 2026-12-03. Decyzja: D80.

## Commity

| Hash | Tytuł |
|---|---|
| `da93b6d` | ETAP R16: nauka ruchu i ewolucja |
| (ten commit) | ETAP R16 — dokumentacja |

## Co zrobiono

- **Nauka ruchu przy awansie** (`LearnMoveFromLevelUp`, `LearnMove`): ruch z listy gatunku dla nowego poziomu,
  wolny slot („learned …!” z `SFX_LEVEL_UP`), przy czterech ruchach „trying to learn…”, „Delete an older move…?”,
  YES/NO, lista ruchów do zapomnienia (B = rezygnacja, HM nie do zapomnienia), „1, 2 and… Poof!” (`SFX_SWAP`),
  „forgot …! And…”, „Abandon learning…?”, „did not learn…!”; w walce kopia ruchów i PP do `wBattleMonMoves`/`PP`.
- **Ewolucja po walce** (`EvolutionAfterBattle`, `EvolveMon`): wpisy ewolucji (poziom, przedmiot — błąd oryginału
  z `wCurItem`, wymiana), „What? … is evolving!”, animacja (obrazki obu gatunków, krzyk, przemiana tam i z powrotem
  w 8 seriach), przerwanie B („Huh? … stopped evolving!”, `ReloadTilesetTilePatterns`), „… evolved into …!”
  (`SFX_GET_ITEM_2`), nowa nazwa (`RenameEvolvedMon`, przezwisko zostaje), statystyki i HP, nauka ruchu nowego
  gatunku, typy (`SetPartyMonTypes`), Pokédex (złapany i widziany).
- **Awans 1:1**: VBlank w `CalcLevelFromExperience` (D78 rozwiązane), w `CalcStats` i `CalculateModifiedStats`,
  dźwięk awansu w `GrewLevelText`, `LoadMonData` z nagłówkiem gatunku.
- **Dane** z pokered w czasie działania: ewolucje z `EvosMovesPointerTable` (surowe bajty wpisów), `HMMoves`
  (`data/moves/hm_moves.asm`); nowe adresy (`wEvo*`, `wLearnMoveMonName`, `wMoveNum`, `wMonHIndex`, …)
  w `rustred_core::ram`.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `cargo test --workspace` z `POKERED_DIR` | **231 testów, 0 nieudanych** | lokalnie |
| `cargo test --workspace` na czystym klonie pokered (`3c81434`, bez `make red`) | 231 testów, 0 nieudanych | lokalnie |
| Golden **dziki_nauka** (nowy) | **4133 klatki**: awans na 9, ramka statystyk, „trying to learn EMBER!”, NO → „Abandon learning?” NO, YES → B w liście → „Abandon?” NO, YES → zapomnienie GROWL („Poof!”, „forgot”, „And…”), „learned EMBER!” | lokalnie |
| Golden **dziki_ewolucja** (nowy) | **2884 klatki**: awans na 16, „is evolving!”, cała animacja, „evolved into CHARMELEON!”, nowe statystyki, koniec walki | lokalnie |
| Golden **dziki_ewolucja_stop** (nowy) | **2408 klatek**: B w animacji, „Huh? CHARMANDER stopped evolving!” | lokalnie |
| Pozostałe 36 golden | zgodne | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| CI | — | nie uruchomiono (commity lokalne) |

Nie sprawdzono trace'em: nauki ruchu do wolnego slotu i „did not learn” (proste gałęzie tego samego kodu), HM
w liście, nauki ruchu nowego gatunku po ewolucji (CHARMELEON na 16 nic nie uczy), ewolucji przedmiotem i przez
wymianę, kilku Pokémonów w drużynie, ewolucji poza walką (`TryEvolvingMon` — R18), gry w oknie wzrokowo.

## Rozbieżności i uproszczenia

- Nowe miejsca VBlank (ramka `PrintText`, `GetPartyMonName`, `EndOfBattle.resetVariables`, dzielenia
  w `CalculateModifiedStats`) i czas dekompresji odbitego obrazka w ewolucji działają z wyroczni tylko w testach; w grze
  stałe miejsca (VBlank w `CalcStats` w 2. i 4. statystyce) i czasy z tabel — gra bywa o klatkę szybsza albo
  wolniejsza niż Game Boy (jak D57/D64/D67).
- `SFX_SWAP`, `SFX_TINK` i `SFX_GET_ITEM_1` poza walką bez długości (nic na nie nie czeka w trace'ach); muzyka
  ewolucji i palety SGB pominięte.
- Poprawione przy okazji (błędy portu bez trace'u od R9b1): `CalculateModifiedStats` pomijał stopień 7 i czytał zły
  adres statystyki niezmienionej; `GrewLevelText` nie czekał na dźwięk awansu.
- Odtworzone z asm: ewolucja przedmiotem po dzikiej walce (`wCurItem` = `wCurPartySpecies`), nauka tylko pierwszego
  ruchu z danym poziomem, `wBuffer` (dane ruchu) nadpisuje `wEvoOldSpecies`…`wEvoCancelled`.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Parser ewolucji i `HMMoves` (crate `asm`): `Result`, limity (32 bajty ewolucji, 16 ruchów HM, koniec listy wymagany), test zgodności z pokered | brak podatności | lokalnie (testy, clippy z `arithmetic_side_effects`) |
| Nowy kod gry: pamięć gry przez `r8`/`w8`, indeksy przez `get()`, przesunięcia `checked_shl`/`wrapping`; brak `unwrap`, `unsafe`, I/O, sieci | brak podatności | lokalnie (clippy) |
| Wyrocznie VBlank — tylko w testach, w grze `false` albo stałe miejsca | brak wpływu na aplikację | lokalnie |
| Zależności, sieć, I/O | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
