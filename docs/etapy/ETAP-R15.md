# ETAP R15 — Transform i Substitute

Data: 2026-12-02. Decyzja: D79.

## Commity

| Hash | Tytuł |
|---|---|
| `22b1363` | ETAP R15: Transform i Substitute |
| (ten commit) | ETAP R15 — dokumentacja |

## Co zrobiono

- **Substitute** (`SubstituteEffect_`): 50 klatek, ¼ maksymalnego HP do `w…SubstituteHP`, `HAS_SUBSTITUTE_UP`,
  „It created a SUBSTITUTE!”, „has a SUBSTITUTE!”, „Too weak to make a SUBSTITUTE!”, HUD-y.
- **`AttackSubstitute`**: „The SUBSTITUTE took damage for…”, przy obrażeniach ponad HP zastępcy (albo > $FF) „…'s
  SUBSTITUTE broke!”, zjazd zastępcy z odwróconą turą, zerowanie efektu ruchu atakującego.
- **Transform** (`TransformEffect_`): gatunek, typy, `CatchRate`, ruchy z PP 5, DV (przeciwnik zapisuje własne
  w `wTransformedEnemyMonOriginalDVs`), statystyki bez poziomu i max HP, statystyki niezmienione i modyfikatory,
  `TRANSFORMED`, „transformed into …!”.
- **Animacje obrazka** (`engine/battle/animations.asm`): `AnimationSubstitute` (`MonsterSprite` w `wTempPic`),
  `AnimationMinimizeMon` (`MinimizedMonSprite`), `AnimationSlideMonOff`, `AnimationSlideMonDown`, `ChangeMonPic`,
  `AnimationFlashMonPic`, `AnimationTransformMon`, `HideSubstituteShowMonAnim`, `ReshowSubstituteAnim`,
  `CopyTempPicToMonPic`; zastępca chowany i pokazywany wokół animacji ruchu, Minimize i Transform.
- **Dane** z pokered w czasie działania: `gfx/sprites/monster.png`, `MinimizedMonSprite` (nowy parser
  `read_bit_rows`: `db %…` z `pusho b.X`, limity, `proptest`); adresy `wTempPic`, `wChangeMonPic…Species`
  w `rustred_core::ram`.
- **Wyrocznie VBlank** (D79): status w HUD-zie gracza (wejście i powrót), `PrintLevelCommon` HUD-u przeciwnika,
  `CopyData` danych ruchu w `GetCurrentMove`, `GetName.otherEntries`, czas dekompresji obrazka z tyłu.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `cargo test --workspace` z `POKERED_DIR` | **228 testów, 0 nieudanych** | lokalnie |
| `cargo test --workspace` na czystym klonie pokered (`3c81434`, bez `make red`) | 228 testów, 0 nieudanych | lokalnie |
| Golden **dziki_substytut** (nowy) | **8729 klatek**: zastępca, „has a SUBSTITUTE!” ×2, TAIL WHIP na zastępcę („But, it failed!”), Minimize z zastępcą ×2 (ścieżka „flash” i „minimize”), TACKLE z chowaniem zastępcy, „took damage for” ×3, „SUBSTITUTE broke!”, „Too weak…” | lokalnie |
| Golden **dziki_transform** (nowy) | **4356 klatek**: zastępca, TRANSFORM z chowaniem i pokazywaniem zastępcy, obrazek z tyłu RATTATY, „transformed into RATTATA!”, menu TACKLE / TAIL WHIP, kolejność tur ze skopiowaną szybkością, zwycięstwo do tekstu EXP | lokalnie |
| Pozostałe 34 golden | zgodne | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| CI | — | nie uruchomiono (commity lokalne) |

Nie sprawdzono trace'em: Transform i Substitute przeciwnika (dzikie Pokémony z Route 1 ich nie znają), Transform
na zastępcę przeciwnika, obu ruchów przy włączonych animacjach (efekty specjalne — R17), zastępcy z 0 HP, końca
walki po Transform z awansem (D78); gry w oknie wzrokowo.

## Rozbieżności i uproszczenia

- Nowe miejsca VBlank i czas dekompresji obrazka z wyroczni działają tylko w testach; w grze bez VBlank w tych
  miejscach i czas z tabeli pomiaru — gra bywa o klatkę szybsza albo wolniejsza niż Game Boy (jak D57/D64/D67).
- Odświeżenie obrazka przeciwnika z zastępcą albo po Minimize po ekranie statusu w menu drużyny — R18 (menu drużyny).
- Odtworzone z asm (błędy oryginału): sprawdzenie `INVULNERABLE` w Transform czyta zły bajt; `wPlayerMoveListIndex`
  = 0 po Transform gracza; HP zastępcy zapisane także przy „Too weak”; HP równe ćwiartce daje zastępcę i 0 HP;
  `AttackSubstitute` wybiera zastępcę według `hWhoseTurn`; prawy dolny kafelek obrazka gracza znika przy wysuwaniu;
  `wTempPic` nadpisuje `wOverworldMap` (unia).

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowy parser `read_bit_rows` (crate `asm`): `Result`, limit 16 bajtów, opcja `pusho` sprawdzana, test `proptest` bez paniki | brak podatności | lokalnie (testy, clippy z `arithmetic_side_effects`) |
| Nowy kod gry czyta i pisze tylko pamięć gry (`r8`/`w8`), indeksy przez `get()`, arytmetyka `wrapping`/`overflowing`; brak `unwrap`, `unsafe`, I/O, sieci | brak podatności | lokalnie (clippy) |
| Brakujący kafelek `MonsterSprite` albo pusty `MinimizedMonSprite` → loader zwraca błąd (min. 8 kafelków), w grze pusty kafelek zamiast paniki | brak wpływu | lokalnie (przegląd) |
| Wyrocznie — tylko w testach, w grze `false` bez skutku | brak wpływu na aplikację | lokalnie |
| Zależności, sieć, I/O | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
