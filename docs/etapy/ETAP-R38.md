# ETAP R38 — Komputery PC

Data: 2026-12-17. Decyzja: D104 (bez podziału).

## Commity

| Hash | Tytuł |
|---|---|
| `a4a317e` | ETAP R38: Komputery PC |
| (ten commit) | ETAP R38 — dokumentacja |

## Co zrobiono

- **Komputer w Centrum Pokémon**: „turned on the PC”, menu SOMEONE's / BILL's PC, PC gracza, PROF.OAK's PC (po
  Pokédexie), PKMN LEAGUE (po Hall of Fame) i LOG OFF.
- **PC Billa**: DEPOSIT, WITHDRAW (poziom i statystyki liczone od nowa), RELEASE, CHANGE BOX i SEE YA!; podmenu ze STATS
  — ekran statusu także dla Pokémona z pudełka.
- **12 pudełek w SRAM** (banki 2 i 3 z sumami kontrolnymi): pierwsza zmiana zeruje wszystkie, każda zapisuje grę —
  w launcherze powstaje nowy plik `.sav`, jak przy SAVE.
- **PC gracza** (w Centrum i w pokoju Reda): WITHDRAW, DEPOSIT i TOSS ITEM, 50 miejsc.
- **PC Oaka**: ocena Pokédexu.
- **MEW** ma statystyki (`MewBaseStats`, luka z R36) — także ABLE / NOT ABLE przy TM i edytor save'ów.
- **Kasowanie zapisu**: UP+SELECT+B na ekranie tytułowym → „Clear all saved data?” NO / YES. Kasuje SRAM działającej
  gry; pliki `.sav` na dysku zostają.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `pc_gracz` (2335 klatek): TOSS POTION ×2, WITHDRAW POTION ×2 i ANTIDOTE, DEPOSIT TOWN MAP i POKé BALL ×8, LOG OFF | zgodny klatka w klatkę | lokalnie |
| `pc_bill` (3234): DEPOSIT, STATS i WITHDRAW z pudełka, RELEASE, ocena w PC Oaka, LOG OFF | zgodny | lokalnie |
| `pc_pudelko` (1619): BOX 1 → 3 (zerowanie 12 pudełek) i BOX 3 → 9, z zapisem gry; SRAM banków 1–3 w każdej klatce | zgodny | lokalnie |
| `kasowanie_zapisu` (1884): od włączenia konsoli, YES, start od nowa | zgodny (bez kolumny SRAM) | lokalnie |
| 79 dotychczasowych golden trace'ów i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `komputery_pc_bez_wyroczni`: te same przyciski w grze bez wyroczni — przedmioty, drużyna, pudełko, SRAM pudełek jak w emulatorze; koniec zapisu pudełek ±1 klatka | przechodzi | lokalnie |
| `mew_z_pudelka_i_pelne_listy`, `pozycje_menu_komputera`, `kasowanie_czysci_caly_sram`, usuwanie z pełnych list i z listy uszkodzonej, walidacja pudełek w `.sav` | przechodzą | lokalnie |
| Dane: statystyki 151 gatunków bajt w bajt z ROM-em (MEW z `MewBaseStats`) | zgodne | lokalnie |
| `cargo test --workspace` (release) z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **459 testów, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| Komputery w oknie launchera, PORSCHE | — | nie uruchomiono (UI bez zmian) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- PKMN LEAGUE jest w menu, ale pisze tylko w konsoli — sam PC ligi powstanie z Hall of Fame (R62).
- Żłobek w `_MoveMon` — R47.
- W grze (bez wyroczni) VBlanki w pracy na pudełkach wynikają z liczby cykli, a czasy dźwięków i krzyków z tabel —
  pojedyncze klatki mogą się różnić.
- Bez nagrania z emulatora: pełne pudełko, pełna drużyna, pełny plecak albo PC, odmowa odłożenia ostatniego Pokémona,
  NO przy RELEASE, BILL's PC po poznaniu Billa, menu bez Pokédexu z PC Oaka.
- Błędy oryginału odtworzone: pierwsza lista w PC kasuje „tekst bez opóźnienia” (dalsze teksty są wolniejsze), po zmianie
  pudełka wskaźnik tekstów mapy przez chwilę pokazuje na zły adres (bez skutku).
- Kolejka #11/#20 i Walkthrough bez zmian: żaden krok „jeszcze nie działa” nie czekał na ten etap.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Gra czyta teraz pudełka z banków 2 i 3 pliku `.sav` (dane niezaufane) | `validate_sav` odrzuca plik z ponad 20 Pokémonami w pudełku, numerem pudełka ponad 11 albo ponad 50 przedmiotami w PC | lokalnie (testy) |
| Uszkodzone listy w pamięci (brak `$FF`, numer poza listą): w asm pętla bez końca albo nadpisanie pamięci | pętle ograniczone do długości listy, numer pudełka modulo 12 | lokalnie (testy) |
| Parser: `MewBaseStats` z `mew.asm` tymi samymi regułami co reszta gatunków (ścieżki tylko w `base_stats/`, limity) | brak podatności | lokalnie (testy) |
| Bez `unsafe`, nowego I/O, sieci, procesów i zależności | brak podatności | lokalnie (`cargo deny`, `cargo audit`) |
