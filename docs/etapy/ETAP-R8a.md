# ETAP R8a — Oak prowadzi do laboratorium

Data: 2026-11-29.

## Commity

| Hash | Tytuł |
|---|---|
| `ff3554f` | ETAP R8a: Oak prowadzi do laboratorium, ruch skryptowy NPC |
| (ten commit) | ETAP R8a — dokumentacja |

## Co zrobiono

- **Pallet Town** (`scripts/PalletTown.asm`, wszystkie kroki): gracz na trawie (10, 1) zatrzymany, „Hey! Wait! Don't
  go out!” bez czekania na przycisk, 10 klatek, dymek „!” nad graczem, Oak pojawia się (`ShowObject`), obraca się,
  idzie do gracza drogą z `FindPathToPlayer`, „It's unsafe!”, a potem skrypt ruchu 1 prowadzi obu do laboratorium
  (gracz — symulowane przyciski z `RLEList_PlayerWalkToLab`, Oak — `DoScriptedNPCMovement` z
  `RLEList_ProfOakWalkToLab`), Oak znika przy drzwiach.
- **Laboratorium** (`scripts/OaksLab.asm`, kroki 0–7): Oak wchodzi trzy kroki (`MoveSprite`), zamiana Oaka przy
  wejściu na Oaka przy stole, gracz podchodzi 8 kroków, rywal i Oak patrzą, cztery teksty („Gramps! I'm fed up…”,
  „…choose one!”, „What about me?”, „Be patient!”), cofanie gracza przy próbie wyjścia.
- **Silnik**: ruch skryptowy NPC obiema metodami (lista `wNPCMovementDirections` w `UpdateNPCSprite`, ruch razem
  z graczem w `DoScriptedNPCMovement` z animacją), `ShowObject`/`HideObject`, `EmotionBubble`,
  `SetSpriteFacingDirectionAndDelay`, `DecodeRLEList` (z `hRLEByteValue` = `hPreviousTileset`), pełne
  `RunNPCMovementScript`, skrypty map asynchroniczne (teksty i opóźnienia w skryptach).
- **Poprawki z porównania VRAM**: animacja wody i kwiatów (`UpdateMovingBgTiles`), zerowanie licznika w
  `LoadTilesetHeader`, bloki spoza blocksetu z dalszych bajtów ROM-u.
- **Przerwania VBlank w środku pracy** (D57): nagrywarka zapisuje, w której klatce VBlank przerwał `UpdateSprites`
  (ile wywołań, przed którym sprite'em, czy w `Random`) albo `LoadCurrentMapView`; test podaje to portowi jak
  losowość, w grze działa przybliżenie. Pętle oczekiwania: koszt NPC n + ⌊n²/16⌋ (D58).

## Jak zweryfikowano

| Kontrola | Wynik |
|---|---|
| `cargo test --workspace` (z `POKERED_DIR`) | **184 testy, 0 nieudanych** (w tym 13 golden trace'ów) |
| Golden **pallet_oak** | **8682 klatki** od włączenia konsoli: przemowa, zejście z pokoju, Pallet Town, scena z Oakiem, laboratorium |
| Pozostałe 12 trace'ów | nagrane od nowa (nowe linie przerwań i stan startowy) — wiersze identyczne, zgodne |
| Pomiary w emulatorze | oś czasu cykli (`LoadCurrentMapView` 45,4 tys., `UpdateSprites` 9–40 tys., obsługa VBlank 12–24 tys.) |
| Obraz (`rustred-headless intro --skrypt`) | dymek „!”, Oak idący do gracza, prowadzenie, laboratorium — jak w oryginale |
| clippy (z `zrzuty` i bez), rustdoc `-D warnings`, fmt, `cargo deny`, gitleaks | bez uwag |

Nie sprawdzono: rozmowy z Oakiem i rywalem w laboratorium po mowie (R8b), gry w oknie launchera wzrokowo
(przybliżenie D57 bez danych z emulatora).

## Rozbieżności i uproszczenia

- Miejsca przerwań VBlank w testach z emulatora, w grze przybliżone (D57); dźwięk i muzyka pominięte.
- `NPC_CHANGE_FACING` w liście `MoveSprite`, kroki laboratorium od wyboru startera, teksty po Poké Ballach — R8b/R8c.

## Bezpieczeństwo

Nowych znalezisk nie ma. Nowe dane (kwiaty, dymki, bajty sekcji tilesetów) czytane z limitami plików; nowe linie
formatu trace'u parsowane z limitem liczby wpisów (`Result`, bez paniki).
