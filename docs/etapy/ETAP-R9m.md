# ETAP R9m — pomiar czasów obrazków i krzyków 151 gatunków

Data: 2026-11-30. Decyzja: D66.

## Commity

| Hash | Tytuł |
|---|---|
| `08a04db` | ETAP R9m: pomiar czasów obrazków i krzyków 151 gatunków (rustred-golden pomiar) |
| (ten commit) | ETAP R9m — dokumentacja |

## Co zrobiono

- **`rustred-golden pomiar --skrypt PRZYGOTOWANIE.wej --out PLIK.rs`**: przygotowanie ze skryptu (do `start walka`,
  tu `dziki_ucieczka.wej` — gracz przed trawą na Route 1), zapis stanu emulatora, potem dla każdego gatunku ten sam
  stan, sloty trawy i Pokémon w drużynie tego gatunku, spotkanie, A przez tekst. Liczone są przerwania VBlank poza
  `DelayFrame` od wejścia w `LoadMonFrontSprite`, `PlayCry` (przeciwnik), `LoadMonBackPic`, `PlayCry` (gracz) do
  pierwszego `DelayFrame`. Całość ok. 1 minuty.
- **`crates/core/src/home/pomiary.rs`** (plik generowany): `BATTLE_UNCOMPRESS_FRAMES`, `BACK_UNCOMPRESS_FRAMES`,
  `ENEMY_CRY_FRAMES`, `SEND_OUT_CRY_FRAMES` — po 151 gatunków.
- Port w walce bierze czasy z tych tabel (obrazek z przodu przy `wIsInBattle` ≠ 0, obrazek z tyłu, krzyk przeciwnika
  i krzyk po „Go!”); poza walką zostają tabele z tytułu i przemowy (D49). Ręczne wpisy R9a (RATTATA, CHARMANDER)
  zastąpione pomiarem; zostaje obrazek gracza z tyłu (RED 14 + 1).

## Jak zweryfikowano

| Kontrola | Wynik |
|---|---|
| Pomiar a ręczne wartości z trace'u | RATTATA 19 / 23, CHARMANDER z tyłu 15, krzyk 45 — zgodne |
| Krzyki z pomiaru a tabela tytułu (17 wspólnych gatunków) | identyczne |
| Powtórzenie pomiaru | plik identyczny bajt w bajt |
| `cargo test --workspace` (z `POKERED_DIR`) | 200 testów, 0 nieudanych (17 golden) |
| clippy (z cechami i bez), rustdoc, fmt, gitleaks | bez uwag |

## Rozbieżności

- Obrazki z przodu w walce są o 1–3 klatki krótsze niż na tytule (inna muzyka w VBlank) — stąd osobne tabele.
- Krzyk Pokémona gracza po „Go!” jest u 32 gatunków o klatkę dłuższy niż ten sam krzyk przeciwnika (miejsce
  `PlaySound` względem VBlank) — osobna kolumna.
- Pomiar w jednym kontekście (dzika walka, muzyka dzikiej walki); walki z trenerami i liderami (inna muzyka) mogą się
  różnić o ±1 klatkę — do sprawdzenia w R10.

## Bezpieczeństwo

Nowych znalezisk nie ma. Narzędzie deweloperskie (nie trafia do wydań); pisze tylko wskazany plik (zapis atomowy).
