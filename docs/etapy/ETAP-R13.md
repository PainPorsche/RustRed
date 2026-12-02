# ETAP R13 — ruchy wieloturowe

Data: 2026-12-02. Decyzja: D77.

## Commity

| Hash | Tytuł |
|---|---|
| `cd62f50` | ETAP R13: ruchy wieloturowe |
| (ten commit) | ETAP R13 — dokumentacja |

## Co zrobiono

- **Punkt wznowienia tury** (`core::turn::Resume`): `CheckPlayerStatusConditions` / `CheckEnemyStatusConditions`
  zwracają, skąd toczy się ruch (`jp hl` w asm) — koniec, `…CanExecuteMove` (Rage), `…CalcMoveDamage` (Thrash),
  `HandleIf…MoveMissed` (Bide), `Get…AnimationType` (wiązanie); `execute_move_tail` przyjmuje to wejście i ma pętlę
  trafień (powrót do `Get…AnimationType` bez liczenia obrażeń i celności).
- **Wrap i ruchy wiążące** (`TrappingEffect`, `.MultiturnMoveCheck`, `CheckNumAttacksLeft`): 2–5 ataków, „can't move!”
  przeciwnika, „attack continues!” z obrażeniami z poprzedniego trafienia, chybienie kończy wiązanie.
- **Thrash / Petal Dance** (`ThrashPetalDanceEffect`, `.ThrashingAboutCheck`): 2–3 tury bez menu, numer ruchu THRASH
  (także dla Petal Dance), na końcu dezorientacja 2–5 tur.
- **Bide** (`BideEffect`, `.BideCheck`, `.UnleashEnergy`): 2–3 tury, suma `wDamage`, „unleashed energy!”, obrażenia
  × 2, przy zerze chybienie; zeruje efekty ruchów obu stron.
- **Rage** (`RageEffect`, `.RageCheck`, `HandleBuildingRage`): szał do końca walki (bez menu, bez PP), „RAGE is
  building!” i +1 do ataku po trafieniu.
- **Ruchy dwuturowe** (`ChargeEffect`, `ChargeMoveEffectText`, `PlayerCanExecuteChargingMove`,
  `EnemyCanExecuteChargingMove`): Fly i Dig z `INVULNERABLE`, teksty ładowania, druga tura bez menu i z PP.
- **Ataki wielokrotne** (`TwoToFiveAttacksEffect`, `MultiHitText`, `HitXTimesText`): Double Kick, Twineedle (efekt
  zmieniony na truciznę 20%), 2–5 trafień, „Hit the enemy X times!”, omdlenie w trakcie.
- **`ExecuteEnemyMoveDone`** nie zeruje `wActionResultOrTookBattleTurn` (port zerował też w turze przeciwnika).
- **Wyrocznie VBlank (D77)**: rozstrzyganie przez `hWhoseTurn` z trace'u (`whose_turn_matches`, kolumna
  w `hud_state_oracle`); nowe miejsca w pasku HP, ramce i poziomie HUD-u, `DrawPlayerHUDAndHPBar`, `DrawHP`,
  `GetHPBarLength`, `LoadScreenTilesFromBuffer1`, `CalcHitChance` (`callfar _Multiply`).

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `cargo test --workspace` z `POKERED_DIR` | **221 testów, 0 nieudanych** | lokalnie |
| `cargo test --workspace` na czystym klonie pokered (`3c81434`, bez `make red`) | 221 testów, 0 nieudanych | lokalnie |
| Golden **dziki_wiazanie** (nowy) | **9159 klatek**: THRASH (3 tury, krytyk, dezorientacja, rany w siebie), BIDE przerwany raną, BIDE z uwolnieniem 0 („attack missed!”), WRAP ×2 (wiązanie 2 i 4 tury, „can't move!”), omdlenie | lokalnie |
| Golden **dziki_dwuturowe** (nowy) | **4819 klatek**: FLY i DIG (chybienia przeciwnika), SKULL BASH ×2, SOLARBEAM, omdlenie | lokalnie |
| Golden **dziki_wielokrotne** (nowy) | **9831 klatek**: TWINEEDLE (krytyk, 2 trafienia), FURY ATTACK (2 trafienia, chybienie), RAGE z czterema „RAGE is building!”, zwycięstwo | lokalnie |
| Pozostałe 29 golden | zgodne | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| CI | — | nie uruchomiono (commity lokalne) |

Nie sprawdzono trace'em: ruchów wieloturowych przeciwnika (te same procedury; dzikie Pokémony z Route 1 ich nie
znają), Sky Attack i Razor Wind (inny tylko tekst), Petal Dance, Bind / Clamp / Fire Spin, Double Kick bez omdlenia
(widziany w nagraniu próbnym), trucizny od Twineedle, pełnego paraliżu w turze ładowania i przerwania Bide
paraliżem; gry w oknie wzrokowo.

## Rozbieżności i uproszczenia

- Nowe miejsca VBlank działają tylko w testach; w grze ich brak — gra bywa o klatkę szybsza niż Game Boy (jak
  D57/D64/D67/D73/D75). Po turze bez tekstu (Bide w toku, wiązanie, „But, it failed!”) praca zaczyna się w środku
  klatki, więc VBlank wypada w miejscach dotąd nieobserwowanych.
- Rzadkie sytuacje odtworzone z asm bez trace'u: nietykalność Fly/Dig do końca walki po pełnym paraliżu w turze
  ładowania, Bide liczący `wDamage` z poprzedniej tury, Rage przywracający ruch RAGE po MIMIC/Metronome (R14).
- Efekty z `NULL` w `MoveEffectPointerTable` (Mirror Move, Swift i inne) są nieosiągalne — zapis w konsoli.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowy kod gry czyta i pisze tylko pamięć gry (`r8`/`w8`, `r16be`/`w16be`), arytmetyka `wrapping`; brak `unwrap`, `unsafe`, I/O, sieci | brak podatności | lokalnie (clippy) |
| Pętla trafień w `execute_move_tail` kończy się licznikiem `w…NumAttacksLeft` (2–5, malejący) albo omdleniem; przy uszkodzonym stanie (0) zawija do 255 — jak w oryginale, ograniczona | brak podatności | lokalnie (przegląd) |
| `load_screen_tiles_from_buffer1_split` kopiuje przez `get(..len)` (pusty bufor = brak kopii) | brak podatności | lokalnie |
| Wyrocznie (`whose_turn_matches`, `hud_state_oracle`) — tylko w testach, w grze `true`/`false` bez skutku | brak wpływu na aplikację | lokalnie |
| Zależności, sieć, I/O | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
