# ETAP R10 — omdlenie Pokémona gracza i porażka

Data: 2026-12-01. Decyzje: D69 (podział dawnego R10), D70.

## Commity

| Hash | Tytuł |
|---|---|
| `dd313b3` | Plan: R10 rozbity na R10–R13, dalsze kroki R14–R19 (D69) |
| `3ded648` | ETAP R10: omdlenie Pokémona gracza i porażka — blacked out, połowa pieniędzy, leczenie i powrót do Pallet Town |
| (ten commit) | ETAP R10 — dokumentacja |

## Co zrobiono

- **Omdlenie w walce** (`engine::battle::core::turn`): `HandlePlayerMonFainted`, `RemoveFaintedPlayerMon` (flagi
  EXP, wyłączenie alarmu, zsunięcie obrazka, krzyk, „X fainted!”), `HandlePlayerBlackOut` („is out of useable
  #MON! … blacked out!”, `ClearScreen`), `FaintEnemyPokemon` przy omdleniu obu Pokémonów (z błędem oryginału: muzyka
  zwycięstwa przed sprawdzeniem gracza), porażka już na starcie walki (`StartBattle`).
- **Porażka na mapie** (`home::overworld`): `.allPokemonFainted` (`wIsInBattle = $FF`, `RunMapScript`),
  `HandleBlackOut`: `GBFadeOutToBlack`, `StopMusic` (72 klatki wyciszenia), `ResetStatusAndHalveMoneyOnBlackout`
  (`engine::events::black_out`, połowa pieniędzy w BCD), `HealParty` z `RestoreBonusPP`
  (`engine::events::heal_party`), warp ucieczki do `wLastBlackoutMap` przez `FlyWarpDataPtr`
  (`engine::overworld::special_warps`), `SpecialEnterMap`.
- **Alarm niskiego HP** (`home::audio::music_do_low_health_alarm`) w VBlank; `WaitForSoundToFinish` po krzyku wraca od
  razu przy alarmie (krzyk po „Go!” przy czerwonym pasku nie czeka).
- VBlank w nazwie Pokémona w HUD-zie z wyroczni `# pc PlaceNextChar $HL` (wcześniej stała litera 2).
- Stałe `OPP_RIVAL1`, `BIT_ALWAYS_ON_BIKE`, `BIT_ESCAPE_WARP` w `engine::battle::consts` (test zgodności), adresy
  `wLastBlackoutMap`, `wNormalMaxPPList`, `wUsingPPUp`, `wAudioFadeOutControl` w `ram.rs`.

## Jak zweryfikowano

| Kontrola | Wynik |
|---|---|
| `cargo test --workspace` (z `POKERED_DIR`) i na czystym klonie pokered | **204 testy, 0 nieudanych** |
| Golden **dziki_porazka** (nowy) | **3577 klatek**: starter z 1 HP (`poke`), SCRATCH, TACKLE RATTATY, alarm niskiego HP, zsunięcie obrazka, „CHARMANDER fainted!”, „blacked out!”, ściemnienie, wyciszenie, ¥3175 → ¥1587, leczenie, Pallet Town |
| Pozostałe 18 golden | zgodne |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, gitleaks | bez uwag |

Nie sprawdzono trace'em: omdlenia obu Pokémonów naraz, porażki z alarmem wyłączonym, `wLastBlackoutMap` innego niż
Pallet Town, PP Up przy leczeniu; gry w oknie wzrokowo.

## Rozbieżności i uproszczenia

- Wybór następnego Pokémona (`DoUseNextMonDialogue`, `ChooseNextMon`) — R15 z menu drużyny (D70): `[R15]` w konsoli
  i koniec walki. Z jednym Pokémonem (jedyna możliwość w grze dziś) ścieżka nieosiągalna.
- `StopMusic`: zmierzone tylko `$08` (72 klatki); dźwięku nie ma.
- Alarm niskiego HP liczy tylko w walce (oryginał: przy banku muzyki `Audio2`); rejestry kanału 1 pominięte.
- Pierwsza walka z rywalem (`OPP_RIVAL1`) i walki z trenerami — R16; warp lochu — `[LOCH]` w konsoli.

## Bezpieczeństwo

Bez nowych zależności, I/O ani sieci. Nowy kod czyta tylko pamięć gry przez `r8`/`w8` (adresy poza modelem → 0),
indeksy tabel ruchów przez `get()`. Znalezisk brak.
