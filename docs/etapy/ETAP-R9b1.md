# ETAP R9b1 — tura dzikiej walki: atak, obrażenia, doświadczenie, koniec walki

Data: 2026-12-01. Decyzja: D67.

## Commity

| Hash | Tytuł |
|---|---|
| `6d3d241` | ETAP R9b1: tura dzikiej walki — wybór ruchu, obrażenia, efekty statystyk, doświadczenie i koniec walki |
| (ten commit) | ETAP R9b1 — dokumentacja |

## Co zrobiono

- **Tura** (`engine::battle::core::turn`): `MainInBattleLoop` z obiema kolejnościami ruchów, `MoveSelectionMenu`
  (ramka TYPE/PP, `GetMaxPP` z bonusem PP Up, `FormatMovesString` przez `GetName`), `SelectEnemyMove` dzikiego
  Pokémona, kolejność (QUICK_ATTACK, COUNTER, szybkość, przy równej 50%), `ExecutePlayerMove`/`ExecuteEnemyMove`
  (z `SwapPlayerAndEnemyLevels`), `CriticalHitTest`, `GetDamageVarsFor*Attack`, `CalculateDamage` (z oryginalnym
  dodawaniem starszego bajtu `wDamage`), `AdjustDamageForMoveType` (STAB, `TypeEffects`), `RandomizeDamage`,
  `MoveHitTest`/`CalcHitChance`, `HandleCounterMove`, `ApplyAttackTo*Pokemon` (Super Fang, Seismic Toss, Night Shade,
  SonicBoom, Dragon Rage, Psywave), teksty krytyka i skuteczności, `DecrementPP`.
- **Tekst „X used Y!”** (`DisplayUsedMoveText`, `GetMoveGrammar`): `_MoveNameText` kończy się `text "@"` bez
  `text_end`, więc procesor czyta dalej bajty `_EndUsedMove1Text` — „!” drukuje się dwa razy w tym samym miejscu
  (3 klatki opóźnienia litery więcej), jak w ROM-ie.
- **Pasek HP** (`engine::gfx::hp_bar::update_hp_bar2`): animacja po 1 HP, liczba HP gracza co klatkę, pasek po
  2 klatki na piksel, rejestr `c` odtworzony (1 piksel przy zerze).
- **Efekty zmiany statystyk** (`engine::battle::effects`): `StatModifierUpEffect`, `StatModifierDownEffect` (25%
  chybienia przeciwnika, efekty uboczne 33%), „rose!/greatly rose!”, „fell!/greatly fell!”. Pozostałe efekty i statusy
  przed ruchem — zapis `[R9b2]` w konsoli.
- **Animacja trafienia przy wyłączonych animacjach** (`PlayApplyingAttackAnimation`): mrugnięcie obrazka przeciwnika,
  potrząsanie ekranem w pionie i poziomie (szybko/wolno), dźwięk trafienia jako czas.
- **Omdlenie przeciwnika i doświadczenie**: `FaintEnemyPokemon` (`SlideDownFaintedMonPic`, muzyka zwycięstwa),
  `GainExperience` (punkty statystyk, EXP × 1,5 dla wymienionych i w walce z trenerem, limit poziomu 100,
  `CalcLevelFromExperience`, awans z `CalcStats`, ramką statystyk i „grew to level”), `EvolutionAfterBattle` (pętla po
  drużynie), `EndOfBattle` (wyzerowany kanał 5 ucina efekt dźwiękowy).
- **Tekst**: `<USER>`/`<TARGET>` („Enemy ” + przeciwnik), `text_decimal` (`TX_NUM`).
- **Wyrocznie golden (D67)** w `rustred-golden` i teście: `# przerwane losowanie K: a/b` (VBlank w środku `Random`),
  `# przerwanie przycisków K` (VBlank w pętli `PrintLetterDelay` przed odczytem `hJoyInput`),
  `# pc K: Etykieta $HL` (procedura i HL przerwanego kodu; `work_vblank_at`, `work_vblank_at_hl`,
  `work_vblank_at_hl_in`). Wszystkie trace'y nagrane od nowa — dane klatek bez zmian.
- Dane (`rustred_asm::battle::load_turn_data`): nazwy ruchów i typów, `TypeEffects`, `StatModifierRatios`,
  `HighCriticalMoves`, `MoveGrammar`, `MonTiles`, listy efektów; stałe walki (`engine::battle::consts`) z testem
  zgodności z pokered.

## Jak zweryfikowano

| Kontrola | Wynik |
|---|---|
| `cargo test --workspace` (z `POKERED_DIR`) | **202 testy, 0 nieudanych** (1 pominięty jak dotąd) |
| Golden **dziki_wygrana** (nowy) | **2977 klatek**: OPTION (animacje wył.), spotkanie RATTATA 3, 4 tury SCRATCH / TACKLE / TAIL WHIP, pasek HP, „DEFENSE fell!”, omdlenie, „gained 24 EXP. Points!”, koniec walki, powrót na Route 1 |
| Pozostałe 17 golden | zgodne; po ponownym nagraniu dane klatek identyczne (tylko nowe linie komentarzy) |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, gitleaks | bez uwag |
| `cargo audit` | ostrzeżenie: `sha2 0.11.2` wycofany (yanked) z crates.io po poprzednim etapie; `Cargo.lock` bez zmian |

Nie sprawdzono trace'em: awansu poziomu (24 EXP to za mało do poziomu 6), trafienia krytycznego, chybienia,
skuteczności innej niż zwykła, Counter, ruchów o stałych obrażeniach, nauki ruchu; gry w oknie wzrokowo;
Windows/Linux.

## Rozbieżności i uproszczenia

- Długość `SFX_DAMAGE`, `SFX_SUPER_EFFECTIVE`, `SFX_NOT_VERY_EFFECTIVE` niezmierzona (0) — w trace'ie efekt kończy się
  przed następnym `WaitForSoundToFinish`.
- Miejsca VBlank w długiej pracy w grze (bez trace'u) to stałe przybliżenia (`default` w `work_vblank_at`): GetMaxPP,
  HUD przeciwnika, `SaveScreenTilesToBuffer1` po turze, ramka tekstu przeciwnika, `CalcExperience` (co drugi obrót) —
  mogą się mylić o klatkę (D64, D67).
- `PrintLetterDelay` w grze dalej czyta przyciski od nowa po VBlank (model R5); w testach decyduje wyrocznia (D54
  zastąpione w testach przez D67).
- Statusy, pozostałe efekty, nauka ruchu, ewolucja, omdlenie Pokémona gracza i porażka — R9b2 (zapis w konsoli).

## Bezpieczeństwo

| # | Waga | Miejsce | Znalezisko | Stan |
|---|---|---|---|---|
| 1 | średnia | `Cargo.lock` (`sha2 0.11.2`) | wersja wycofana (yanked) z crates.io — `cargo audit` ostrzega, `cargo deny` **blokuje** (CI czerwone od `424d418`; wcześniejszy zapis „przepuszcza” był błędny); bez znanej podatności (RUSTSEC) | poprawione przed v0.4.0: `sha2 0.11.3` |

Nowe parsery (`load_turn_data`, linie `# pc`, `# przerwane losowanie`, `# przerwanie przycisków`) zwracają `Result`
z limitem linii; etykiety `# pc` tylko ze znaków `[A-Za-z0-9_.]`, do 64 znaków. Wyrocznie działają tylko w testach.
