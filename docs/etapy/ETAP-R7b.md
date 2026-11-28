# ETAP R7b — przemowa Oaka, imiona i start nowej gry

Data: 2026-11-28.

## Commity

| Hash | Tytuł |
|---|---|
| `cb4b9f4` | ETAP R7b: przemowa Oaka, imiona i start nowej gry |
| (ten commit) | ETAP R7b — dokumentacja |

## Co zrobiono

- **Nowa gra 1:1 z asm**: `StartNewGame` → `OakSpeech` → `SpecialEnterMap` → `EnterMap` → `OverworldLoop`.
  `PrepareOakSpeech` (zerowanie ~2 klatki, przerwane przez VBlank — D53), `InitPlayerData2` (numer gracza, 3000 zł,
  puste listy), POTION do PC, `PrepareForSpecialWarp` (`NewGameWarp`), `hTileAnimations = 0`.
- **Przemowa**: Oak z `FadeInIntroPic`, Nidorino odbity (`LoadFlippedFrontSpriteByMonIndex`) i wsuwany oknem
  (`MovePicLeft`, `rWX` 119 → 7), Red, rywal, teksty z krzykiem Nidoriny, `OakSpeechText3`, zmniejszenie Reda
  (`ShrinkPic1/2`, `RedSprite` do VRAM) i mały sprite przez 50 klatek.
- **Imiona**: lista „NAME” (RED/ASH/JACK, BLUE/GARY/JOHN) z przesuwaniem obrazka i 20-bajtową kopią `GetDefaultName`;
  ekran wpisywania (`DisplayNamingScreen`): alfabet wielkich i małych liter, SELECT i przełącznik, B, zawijanie
  kursora, 7 liter → kursor na ED, START, puste imię = ekran od nowa; ikony drużyny w VRAM i ich animacja.
- **Wejście do pokoju**: skrypt `RedsHouse2FDefaultScript` (gracz patrzy w górę, D56), pełne
  `ClearVariablesOnEnterMap`, tileset w VRAM jak w ROM-ie ($600 bajtów, `--trim-whitespace`/`--preserve` z `Makefile`).
- **Poprawki z porównania VRAM**: `CopyVideoDataDouble` wyłącza `hAutoBGTransferEnabled`; `rWX` w modelu i w obrazie.
- **Launcher**: „Odpal grę” bez mostu `init_new_game` — od copyright do pokoju Reda; karta stanu pokazuje mapę od
  `SpecialEnterMap` (`MapStatus::in_game`).
- **Narzędzia**: kolumny R7b w nagrywarce (`rWX`, numer gracza, pieniądze, PC, zmienne ekranu imienia, bufory imion),
  `wRedsHouse2FCurScript` w stanie startowym; `rustred-headless intro --skrypt X.wej`.

## Jak zweryfikowano

| Kontrola | Wynik |
|---|---|
| `cargo test --workspace` (z `POKERED_DIR`) | **182 testy, 0 nieudanych** (w tym 12 golden trace'ów) |
| Golden **przemowa** | **4482 klatki** od włączenia konsoli: NEW GAME, przemowa, RED i GARY z list, pokój Reda, 3 kroki |
| Golden **imiona** | **4948 klatek**: wpisywanie z SELECT, B, zawijaniem i przełącznikiem; rywal — puste imię, 7 liter i ED |
| Pozostałe 10 trace'ów | nagrane od nowa (nowe kolumny i stan startowy) — wiersze identyczne bajt w bajt, zgodne |
| Dane | obrazki, ikony, czcionka HUD i ED bajt w bajt z `.2bpp`/`.1bpp` z `make`; tileset `reds_house` z ROM-em |
| Obraz (`rustred-headless intro --skrypt`) | Oak, Nidorino w połowie wjazdu, menu imion, rywal, zmniejszanie, pokój, ekrany imion — jak w oryginale |
| clippy (z `zrzuty` i bez), rustdoc `-D warnings`, fmt, `cargo deny`, gitleaks | bez uwag |

Czasy z emulatora (D49): dekompresja Oak 33, Nidorino 30, Red 32, rywal 33, `ShrinkPic1/2` po 28 VBlanków; krzyk
Nidoriny 38 klatek. Nie sprawdzono: launchera wzrokowo w oknie (UI bez zmian), A wciśniętego w klatce końca opóźnienia
litery (D54).

## Rozbieżności i uproszczenia

- Dźwięk i muzyka (Routes2, `SFX_SHRINK`, wyciszenie) pominięte; czasy dekompresji i krzyku z tabel (D49).
- Przerwania VBlank w `FillMemory` z czasu pętli, nie z licznika cykli (D53); A/B w klatce końca opóźnienia litery —
  zależne od cykli, golden omija (D54); 44 obroty pętli oczekiwania bez `PrepareOAMData` (D55).
- Przezwiska Pokémonów, dakuten, `StartNewGameDebug`, warpy lotu/lochu/kabla — późniejsze etapy.

## Bezpieczeństwo

Nowych znalezisk nie ma. Nowy parser `rustred_asm::oak_speech` (limity: ≤ 64 kopie ikon po ≤ 16 kafelków, imiona
≤ 10 znaków, obrazki ≤ 7×7, `Result` zamiast paniki), odczyt `Makefile` z limitem pliku `.asm`; testy jednostkowe
i `proptest` dla 2bpp. `rustred-headless --skrypt` czyta zwykły plik do 1 MiB, nie zapisuje nic poza `--out`.
