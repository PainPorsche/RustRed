# ETAP R6 — NPC: ruch losowy, obiekty przełączane i rozmowa

Data: 2026-11-28.

## Commity

| Hash | Tytuł |
|---|---|
| `31ed074` | Launcher: przełącznik PAIN \| PORSCHE pod opisem w oknie głównym (prośba właściciela przed R6) |
| `a042d75` | ETAP R6: NPC — ruch losowy, obiekty przełączane i rozmowa |
| (ten commit) | ETAP R6 — dokumentacja |

## Co zrobiono

- **Launcher** (przed R6): przełącznik **PAIN | PORSCHE** pod opisem w oknie głównym, nad sekcją Gra, z opisem trybu;
  w Ustawieniach zostaje osobny przełącznik Szybki tekst.
- **NPC na mapach**: `LoadMapHeader` wczytuje `object_event` do slotów sprite'ów, `wMapSpriteData`
  i `wMapSpriteExtraData`; obiekty przełączane (`MarkTownVisitedAndLoadToggleableObjects`, `IsObjectHidden`, flagi
  nowej gry) — np. Oak w Pallet Town jest ukryty na starcie.
- **Ruch 1:1 z `movement.asm`**: losowe kroki i obroty (`UpdateNPCSprite`, `TryWalking`), odliczanie
  (`UpdateSpriteMovementDelay`), animacja kroku, widoczność (`CheckSpriteAvailability`), kolizje z innymi sprite'ami
  i **limit oddalenia z błędami oryginału** (`CanWalkOntoTile`: po 4 krokach w górę NPC „utyka”, w prawo i w dół
  limitu nie ma).
- **Rozmowa**: A przed NPC — obrót do gracza (`MakeNPCFacePlayer`), tekst z `wMapSpriteData`, tekst mamy
  (`text_asm`); `UpdateSpriteFacingOffsetAndDelayMovement` z zachowanym błędem (działa na ostatni slot pętli).
- **`InitMapSprites` slot po slocie** z kopiami VBlank jak w asm, także przy połączeniach map; grafiki sprite'ów
  krótsze niż dwie połowy dostają dalszą część ROM-u (mama kopiuje 12 kafelków następnej grafiki).
- **Golden**: nagrywarka zapisuje wynik każdego `Random` (linie `# losowe K: …`), port wstrzykuje je wywołanie po
  wywołaniu; stan NPC i pełne OAM w stanie startowym; nowe kolumny `#wSpriteStateData1/2`, `#wShadowOAM`.

## asm → Rust

[docs/asm-do-rust.md](../asm-do-rust.md) — 11 nowych wierszy procedur, 3 grupy danych.

## Jak zweryfikowano

| Kontrola | Wynik |
|---|---|
| `cargo test --workspace` (z `POKERED_DIR`) | **159 testów, 0 nieudanych** (w tym 8 golden trace'ów) |
| Golden **rozmowa z mamą** (`rozmowa_mama.*`) | **1615 klatek × 146 kolumn zgodne**: schody, obrót mamy do gracza, 3 strony tekstu, zamknięcie okna z kopią grafik, wyjście do Pallet Town z chodzącymi NPC |
| Golden R3–R5 (7 trace'ów) | zgodne z pełnym stanem wszystkich sprite'ów i OAM w każdej klatce — NPC w Pallet Town, na Route 1 i w domu Reda chodzą i obracają się jak w emulatorze |
| Powtórne nagranie | wszystkie 8 plików CSV identyczne bajt w bajt |
| Render (`rustred-headless`) | mama na parterze, dziewczyna w Pallet Town, Oak ukryty |
| clippy (z `zrzuty` i bez), rustdoc `-D warnings`, fmt, `cargo deny`, gitleaks | bez uwag |

Nie sprawdzono: rozmowy z NPC chodzącym (dziewczyna w Pallet — logika ta sama co u mamy, różni się tylko tekst),
trenerów i przedmiotów (walki i podnoszenie — R9/R10), map z wieloma NPC poza Pallet/Route 1 — proszę o próbę w oknie.

## Rozbieżności i uproszczenia

- **Ruch skryptowy** (`wNPCMovementDirections`, `DoScriptedNPCMovement`) przeniesiony do R8 (D45).
- Tempo pętli bez `DelayFrame`: 42 − animacja kafelków − widoczne NPC (D40, uogólnione w R6).
- Leczenie u mamy po otrzymaniu startera (`RedsHouse1FMomHealScript`) — R8.

## Bezpieczeństwo

Nowych znalezisk nie ma. Parser obiektów ma limity (16 obiektów na mapę, 256 obiektów przełączanych) i test `proptest`;
linie `# losowe` w trace'ach mają limit liczby wartości i długości linii.
