# ETAP R12 — efekty jednoturowe i trucizna poza walką

Data: 2026-12-02. Decyzja: D75.

## Commity

| Hash | Tytuł |
|---|---|
| `a02890b` | ETAP R12: efekty jednoturowe i trucizna poza walką |
| (ten commit) | ETAP R12 — dokumentacja |

## Co zrobiono

- **Trucizna poza walką** (`engine::events::poison`): `ApplyOutOfBattlePoisonDamage` po każdym kroku (co 4 kroki
  1 HP zatrutym, `ChangeBGPalColor0_4Frames`, `SFX_POISONED` jako czas, `IncrementDayCareMonExp`), „… fainted!”
  i „… blacked out!” przez `DisplayTextID` (`TEXT_MON_FAINTED`, `TEXT_BLACKED_OUT`), potem `HandleBlackOut`.
- **Efekty** (`engine::battle::effects`, `move_effects/`): Haze, Reflect / Light Screen, Mist, Focus Energy,
  Recover / Softboiled / Rest (z błędem porównania HP z oryginału), wysysanie HP (Absorb, Mega Drain, Leech Life,
  Dream Eater), odrzut (z Struggle), Pay Day (BCD, `AddBCD`, „picked up ¥” w `EndOfBattle`, `text_bcd`
  i `PrintBCDNumber`), Conversion, Splash, Disable, Hyper Beam, wzdrygnięcie, Minimize (`w…MonMinimized`), OHKO
  (`JumpToOHKOMoveEffect`), Jump Kick (crash 1 HP — błąd oryginału), Explosion / Selfdestruct
  (`HandleExplodingAnimation`), Teleport / Roar / Whirlwind.
- **Zamiana ruchów SELECT** (`SwapMovesInMenu`): ruchy i PP w walce i w drużynie, poprawka blokady Disable.
- **Dźwięki trafienia** (D49): `SFX_DAMAGE` 23, `SFX_SUPER_EFFECTIVE` 22, `SFX_NOT_VERY_EFFECTIVE` 34 klatki;
  `EndLowHealthAlarm` (zerowany kanał 5) kończy bieżący efekt.
- **Wyrocznie VBlank (D75)**: stan kolumn trace'u w chwili VBlank rozstrzyga miejsca o tej samej etykiecie
  (`expected_column`, `hud_state_oracle`), kopie nazw ruchów rozróżnia HL (źródło w `MoveNames`), `FormatMovesString`
  zapisuje napis bajt po bajcie; nowe miejsca VBlank w ramce tekstu, `PrintNumber`, `GetName`, `GetCurrentMove`,
  `DisplayUsedMoveText`, pasku HP, `AdjustDamageForMoveType`, `LoadEnemyMonData`, `LoadTilesetHeader`.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `cargo test --workspace` z `POKERED_DIR` | **218 testów, 0 nieudanych** | lokalnie |
| `cargo test --workspace` na czystym klonie pokered (`3c81434`, bez `make red`) | 218 testów, 0 nieudanych | lokalnie |
| Golden **trucizna_mapa** (nowy) | **1676 klatek**: zatruty starter (2 HP) w Pallet Town, tiki trucizny z mignięciem, „fainted!”, „blacked out!”, powrót do domu | lokalnie |
| Golden **dziki_ochrona** (nowy) | **5207 klatek**: FOCUS ENERGY, MIST (TAIL WHIP zablokowany), REFLECT, SPLASH; powtórki „But, it failed!” / „No effect!” | lokalnie |
| Golden **dziki_haze** (nowy) | **5161 klatek**: DISABLE (i koniec blokady), CONVERSION, HAZE, zamiana ruchów SELECT, ucieczka TELEPORT | lokalnie |
| Golden **dziki_leczenie** (nowy) | **7413 klatek**: ABSORB ×3, MINIMIZE, REST ×2 (sen i przebudzenie) i nieudany przy pełnym HP, DOUBLE-EDGE z odrzutem, wygrana i awans | lokalnie |
| Golden **dziki_pay_day** (nowy) | **7039 klatek**: PAY DAY ×2, HYPER BEAM z ładowaniem, wzdrygnięcia po HEADBUTT, HORN DRILL chybiony i „One-hit KO!”, „RED picked up ¥24!” | lokalnie |
| Golden **dziki_wybuch** (nowy) | **5675 klatek**: DREAM EATER na przytomnego (chybienie) i śpiącego, SPORE, JUMP KICK super skuteczny, SELFDESTRUCT i porażka | lokalnie |
| Golden **dziki_jump_kick** (nowy) | **3525 klatek**: JUMP KICK na PIDGEY („not very effective”), chybienie z „kept going and crashed!” | lokalnie |
| Pozostałe 22 golden | zgodne | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| CI | — | nie uruchomiono (commity lokalne) |

Nie sprawdzono trace'em: Light Screen i Recover (wspólny kod z Reflect i Rest), Struggle, OHKO wolniejszego
atakującego, Roar / Whirlwind, nieudany Teleport i walki z trenerem, Explosion (wspólny kod z Selfdestruct), efektów
użytych przez przeciwnika poza TAIL WHIP i GUST, trucizny przy Pokémonie w żłobku; gry w oknie wzrokowo.

## Rozbieżności i uproszczenia

- **Substitute** (efekt, `AttackSubstitute`, animacje obrazka) przeniesiony do R13 razem z Transform — wspólna
  grafika `MonsterSprite` i animacje suwania obrazka (D75, bez przenumerowania jak D73; do potwierdzenia).
- Nowe miejsca VBlank działają tylko w testach; w grze ich brak — gra bywa o klatkę szybsza niż Game Boy (jak
  D57/D64/D67/D73).
- `SFX_POISONED` bez długości — w żadnym trace'ie nic na niego nie czeka.
- Skrypty trace'ów wciskają A tuż po tekście z ▼: przy długim czekaniu model 44,8 obrotu pętli (D64) rozjeżdża
  miganie ▼ o klatkę.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowy kod gry czyta i pisze tylko pamięć gry (`r8`/`w8`, tablice przez `get()`), arytmetyka `wrapping`/`saturating`/`checked`; brak `unwrap`, `unsafe`, I/O | brak podatności | lokalnie (clippy) |
| `text_bcd` / `PrintBCDNumber`: długość z bajtu flag (≤ 31 bajtów), zapis do `wTileMap` przez `poke` (poza buforem — bez zmian) | brak podatności | lokalnie |
| Wyrocznia stanu kolumn (`Gb::vblank_expected`) — tylko w testach, `None` w grze | brak wpływu na aplikację | lokalnie |
| Zależności, sieć, I/O | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
