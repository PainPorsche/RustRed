# ETAP R25 — Trenerzy na mapie

Data: 2026-12-09. Decyzja: D89 (bez podziału; ogólny skrypt trenerów dla 25 map, „Następny przeciwnik”, nowe miejsca
VBlank, poprawka `rDIV` w grze).

## Commity

| Hash | Tytuł |
|---|---|
| `4698eeb` | ETAP R25: trenerzy na mapie (wzrok, wykrzyknik, podejście, rozmowa, flagi, EndTrainerBattle, „Następny przeciwnik”) |
| (ten commit) | ETAP R25 — dokumentacja |

## Co zrobiono

- **Dane**: `rustred_asm::trainers::read_map_trainers` czyta z `scripts/*.asm` nagłówki trenerów (`def_trainers`,
  `trainer`, `db -1`), teksty `text_asm` z `TalkToTrainer` i rozpoznaje prosty skrypt mapy (sam
  `ExecuteCurMapScriptInTable` z krokami trenerów) — `MapData.trainers`; 68 map z trenerami, 25 z prostym skryptem.
- **Skrypt mapy** (`home::trainers::trainer_map_script`): `CheckFightingMapTrainers` (`CheckForEngagingTrainers`,
  `TrainerEngage`, wykrzyknik `EmotionBubble`, `TrainerWalkUpToPlayer` + `MoveSprite_`),
  `DisplayEnemyTrainerTextAndStartBattle`, `StartTrainerBattle`, `InitBattleEnemyParameters`, `EndTrainerBattle`
  (flaga pokonanego trenera, Voltorby-przedmioty), `ResetButtonPressedAndMapScript`.
- **Rozmowa**: `TalkToTrainer` (tekst przed walką i teksty końca walki z nagłówka; po walce tekst „po walce” bez walki).
- **Launcher**: przycisk „Następny przeciwnik” / „Next opponent” (`HostRequest::NextTrainer`, `tools::next_trainer`).
- **Narzędzie testów**: nagrywarka zapisuje `# pc K: DelayFrame` (VBlank przed `halt`); nowe kolumny trace'u R25.
- **Poprawka**: `Random_` w grze — kolejne losowania w klatce czytają `rDIV` później (zawieszenie `RandomizeDamage`).

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `trener_wzrok` (6882 klatki, Viridian Forest): trener widzi gracza na (26,33), wykrzyknik, podejście, tekst, przejście `Shrink`, walka (WEEDLE, CATERPIE; NO w „Will RED change #MON?”), tekst końca walki, nagroda, flaga, ponowna rozmowa — „Ssh! You'll scare the bugs away!” | zgodny klatka w klatkę | lokalnie |
| `trener_rozmowa` (10 904): rozmowa (A) z trenerem poza jego wzrokiem, walka (WEEDLE, KAKUNA, WEEDLE; nauka EMBER), flaga, ponowna rozmowa — tekst „po walce” | zgodny | lokalnie |
| 60 dotychczasowych golden trace'ów i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `narzedzia_nastepny_przeciwnik`: cele przed trzema trenerami lasu, teleport, trener zaczepia, walka; po pokonaniu wszystkich — komunikat bez teleportu | przechodzi | lokalnie |
| Parser trenerów: test jednostkowy, `proptest`, test na danych pokered (Viridian Forest, 68/25 map) | przechodzi | lokalnie |
| `cargo test --workspace` z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **297 testów, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit` | bez uwag | lokalnie |
| Zrzuty okna (jasny/ciemny, PL/EN) z nowym przyciskiem — styl jak sąsiednie etykietki | zgodne ze wzorcem | lokalnie (`zrzuty/`, poza gitem) |
| gitleaks (hook pre-commit) | bez uwag | lokalnie |
| „Następny przeciwnik” klikany w oknie launchera podczas gry | — | nie uruchomiono (tylko test) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- Trenerzy działają na 25 mapach o prostym skrypcie; 43 mapy (sale, rywal na Route 22/24, drzwi w Silph Co.
  i Mansion, Rocket Hideout) — z ich skryptami w kolejnych etapach („Następny przeciwnik” pokazuje tam komunikat).
- `wTrainerHeaderPtr` = numer nagłówka; muzyka spotkania pominięta.
- Nowe miejsca VBlank (D89) tylko w testach; `SlideTrainerPicOffScreen` dokładnie tylko w ostatnim wierszu (wcześniejszy
  zgadza się dopiero po całym kroku — przyczyna nieustalona).
- Bez trace'u: trener patrzący w pionie, Y = $FC, porażka z trenerem na mapie, Power Plant.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Parser `scripts/*.asm` (trenerzy): `Result` zamiast paniki, limit 32 nagłówków, `db -1` wymagane, arytmetyka `wrapping_*`, `proptest` | brak podatności | lokalnie (testy, clippy) |
| `talk_to_trainer` / `check_for_engaging_trainers`: nagłówek przez `get()`, pętla kończy się na końcu tabeli | brak podatności | lokalnie |
| `next_trainer`: teleport tylko w obrębie bieżącej mapy (`place_player` sprawdza granice), pole przejezdne | brak podatności | lokalnie (test) |
| Zależności | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
