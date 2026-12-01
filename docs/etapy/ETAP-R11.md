# ETAP R11 — statusy w walce

Data: 2026-12-01. Decyzja: D73.

## Commity

| Hash | Tytuł |
|---|---|
| `b101778` | ETAP R11: statusy w walce — sen, trucizna, oparzenie, zamrożenie, paraliż, dezorientacja, Leech Seed |
| (ten commit) | ETAP R11 — dokumentacja |

## Co zrobiono

- **Statusy przed ruchem** (`engine::battle::core::status`): `CheckPlayerStatusConditions` i
  `CheckEnemyStatusConditions` — sen (licznik, „is fast asleep!” z animacją `SLP_PLAYER_ANIM` / `SLP_ANIM` w kolejności
  jak w oryginale, „woke up!”), zamrożenie, uwięzienie przez Wrap przeciwnika, wzdrygnięcie, ładowanie po Hyper Beam,
  licznik i koniec blokady (Disable), dezorientacja (licznik, `CONF_ANIM`, rana w siebie 50%, „confused no more!”),
  zablokowany wybrany ruch, pełny paraliż 25%, animacja `STATUS_AFFECTED_ANIM` przy Fly / ładowaniu z poprzedniej
  tury (błąd oryginału zachowany).
- **Rana w siebie** (`HandleSelfConfusionDamage` i wersja przeciwnika): moc 40 bez typu, krytyka i losowości, własna
  obrona w miejscu obrony celu, POUND od strony przeciwnej, `ApplyDamageTo…Pokemon` (wydzielone z `apply_attack`).
- **Po ruchu** (`HandlePoisonBurnLeechSeed`): oparzenie i trucizna (1/16 maks. HP jak w asm, Toxic × licznik),
  Leech Seed (ABSORB od przeciwnika, HP przechodzi na drugą stronę, licznik Toxic także tu — błąd oryginału),
  omdlenie od statusu.
- **Efekty** (`engine::battle::effects`, `engine::battle::move_effects`): `SleepEffect`, `PoisonEffect` (Toxic,
  efekty uboczne 20%/40%), `FreezeBurnParalyzeEffect` (10%/30%, odporność typu, `CheckDefrost`, `ClearHyperBeam`),
  `ConfusionEffect` / `ConfusionSideEffect`, `ParalyzeEffect_` (ELECTRIC na GROUND), `LeechSeedEffect_` (GRASS);
  `QuarterSpeedDueToParalysis` i `HalveAttackDueToBurn` jako osobne procedury.
- **Poprawki z wcześniejszych etapów** wykryte trace'ami: parser `TypeNames` nie rozwijał `REPT` (typy od FIRE miały
  złe nazwy w ramce TYPE), `GetCurrentMove` zapisywał `wNamedObjectIndex` zamiast `wNameListIndex`,
  `STATUS_AFFECTED_ANIM` miał numer `$C6` zamiast `$A7`.
- **Wyrocznie VBlank (D73)**: `# pc K: Etykieta $HL $BC $DE +N` (rozszerzenie D67) i nowe miejsca VBlank w długiej
  pracy (budowa menu ruchów z dalekimi ruchami, HUD-y, paski HP, `CalculateDamage`, `CalcHitChance`, kopia nazwy).

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `cargo test --workspace` z `POKERED_DIR` | **210 testów, 0 nieudanych** | lokalnie |
| `cargo test --workspace` na czystym klonie pokered (`3c81434`, bez `make red`) | 210 testów, 0 nieudanych | lokalnie |
| Golden **dziki_statusy** (nowy) | **7741 klatek**: oparzony starter (obrażenia co turę), CONFUSE RAY ×4 (dezorientacja ×2, „But, it failed!” ×2, rana w siebie, „confused no more!”), LEECH SEED (obsianie, wysysanie), TOXIC (ciężkie zatrucie, obrażenia), RATTATA mdleje od Leech Seed | lokalnie |
| Golden **dziki_sen** (nowy) | **5137 klatek**: starter śpi („is fast asleep!”) i się budzi, SPORE ×2 (przeciwnik zasypia, „is fast asleep!”, „already asleep!”, budzi się), SCRATCH do zwycięstwa | lokalnie |
| Golden **dziki_paraliz** (nowy) | **5385 klatek**: sparaliżowany starter (pełny paraliż), THUNDER WAVE ×2 (paraliż przeciwnika, „It didn't affect”), pełny paraliż przeciwnika, SCRATCH do zwycięstwa | lokalnie |
| Pozostałe 19 golden | zgodne | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| CI | — | nie uruchomiono (commity lokalne) |

Nie sprawdzono trace'em: zamrożenia, oparzenia i paraliżu jako efektów ubocznych (10%/30%), rozmrażania ogniem,
trucizny i omdlenia Pokémona gracza od statusu, Hyper Beam, Disable, wzdrygnięcia, Substitute przy statusach; gry
w oknie wzrokowo.

## Rozbieżności i uproszczenia

- Trucizna poza walką (`ApplyOutOfBattlePoisonDamage`: co 4 kroki, mignięcie palety, `SFX_POISONED`, omdlenie
  i porażka na mapie) — przeniesiona do R12 bez przenumerowania (D73, do potwierdzenia). Do tego czasu zatruty
  Pokémon nie traci HP na mapie.
- Bide, Thrash, Wrap i Rage w sprawdzeniu statusów (skoki do innych miejsc tury) — R12, `[R12]` w konsoli.
- Nowe miejsca VBlank działają tylko w testach (wyrocznia z emulatora); w grze ich brak — przy ruchach o wysokich
  numerach menu ruchów może pojawić się klatkę wcześniej niż na Game Boyu (D73, jak D57/D64/D67).

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Parser `TypeNames` z `REPT`: liczba powtórzeń z wyrażenia stałych, limit 64 typów, błąd przy zagnieżdżeniu, braku `ENDR` i `ENDR` bez `REPT` (test jednostkowy) | brak podatności; `Result` zamiast paniki | lokalnie |
| Parser linii `# pc` z rejestrami (tylko testy i narzędzie deweloperskie): pola liczbowe `u16`, `+N` jako liczba, nadmiarowe pola = błąd | brak podatności | lokalnie |
| Nowy kod gry czyta i pisze tylko pamięć gry (`r8`/`w8`, adresy poza modelem → 0), tabele przez `get()`, arytmetyka `wrapping`/`saturating` | brak | lokalnie |
| Zależności, sieć, I/O | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
