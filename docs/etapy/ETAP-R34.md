# ETAP R34 — nakładka F1, jakość PAIN / BEST, LOKACJE i zapisy bez nadpisania

Data: 2026-12-16. Decyzja: D99 (podział D71: osobne okno #10 → R35; znaczniki `[R34]` dalszej gry → `[R36]`).

## Commity

| Hash | Tytuł |
|---|---|
| `00cee7a` | ETAP R34: nakładka debugowania F1 (#13) — warstwy pól i obiektów, legenda i HUD jak PyRed; jakość PAIN / BEST (#25) — paleta SGB mapy z SetPal_Overworld; LOKACJE 221 jak PyRed (numer mapy z MapHeaderPointers); zapis nowego pliku bez nadpisania przy ponad 1000 wpisach (przegląd v0.27.0) |
| (ten commit) | ETAP R34 — dokumentacja |

## Podział (D99)

Dawny R34 miał cztery części i poprawkę. Nakładka F1, BEST, LOKACJE i poprawka zapisów dotyczą obrazu gry albo
danych i zostały w R34. **Osobne okno (#10)** to osobny viewport z własną klawiaturą i cyklem życia okna — **R35**.
Znaczniki `[R34]` dalszej gry w kodzie (Safari Zone, TM/HM, ruchy pola, …) → `[R36]` (zakres do ustalenia).

## Co zrobiono

- **#13 Nakładka F1** (PyRed `overworld.py:687`, `game.py:70`, `app.py:886/998`): gra liczy dane na końcu VBlank
  (`tools::debug_overlay` — tylko odczyt; `HostPort::{set_debug_enabled, present_debug, take_debug}`), więc pasują do
  następnej klatki LCD, także w trakcie kroku (`2 · (8 − wWalkCounter)` px). Pola zablokowane (lewy dolny kafelek
  z `wOverworldMap`, także ramka i paski sąsiednich map), drzewa Cut (`$3D`/`$50` z `UsedCut`), warpy, tabliczki,
  NPC, ukryte obiekty — kolory PyRed. Pod ekranem pole „Nakładka debugowania (F1)” (MP `CheckBox`), legenda i HUD
  (6 linii `hud_lines`). F1 przełącza; stan w `ustawienia.txt` (`nakladka=`).
- **#25 Jakość PAIN / BEST**: `SuperPalettes` z `data/sgb/sgb_palettes.asm` (`rustred_asm::sgb`, wersja RED, liczba
  = `NUM_SGB_PALS` = 37), `SetPal_Overworld` przeniesione jako `engine/gfx/palettes.rs::set_pal_overworld` (miasto
  = numer + 1, trasa, `wLastMap` dla budynków, jaskinie, Pokémon Tower, Lorelei/Bruno). Kolory w `MapStatus::sgb`;
  launcher koloruje teksturę (odcień `n` → kolor `n`, jak `sgb.colorize`). Ustawienia → „Jakość obrazu”,
  `jakosc=PAIN|BEST`.
- **LOKACJE 220 vs 221**: PyRed uruchomiony na kopii w katalogu tymczasowym i porównany pozycja po pozycji. Różnica: nagłówek
  `UndergroundPathRoute7Copy` podaje stałą `UNDERGROUND_PATH_ROUTE_7`, więc loader nadawał mu numer `$4D` (zajęty).
  Numer mapy = pozycja w `MapHeaderPointers` (`maps::map_number`) → `$4E`, 221 pozycji, cała lista (grupa, mapa,
  warp, `wLastMap`, głębokość) identyczna z PyRed.
- **Zapisy (przegląd v0.27.0)**: `zapis::przeglad_numerow` czyta wszystkie nazwy katalogu (stała pamięć), numer
  zajmuje też katalog o nazwie zapisu; `zapis::zapisz_nowy` + `pliki::zapisz_atomowo_nowy` — plik tymczasowy 0600,
  `sync_all`, twarde dowiązanie pod nazwę celu (system odmawia, gdy cel istnieje → kolejny numer).
- Zrzuty: nowe zmienne `RUSTRED_MAPA`, `RUSTRED_NAKLADKA`, `RUSTRED_JAKOSC`, `RUSTRED_POWIEKSZENIE`.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| LOKACJE: 221 pozycji, każda mapa raz, ostatnia `UndergroundPathRoute7Copy`; numery map bez powtórzeń | przechodzi | lokalnie (`tests/lokacje.rs`) |
| LOKACJE: cała lista porównana z `read_locations()` PyRed (kopia w katalogu tymczasowym) | 221 = 221, 0 różnic | lokalnie (jednorazowo) |
| Nakładka na danych: pola zablokowane = `tools::passable` dla całego ekranu, warp/tabliczka/NPC, przesunięcie 2 px w kroku | przechodzi | lokalnie (`tests/obraz.rs`) |
| Nakładka wyłączona nic nie liczy; z nakładką ta sama pamięć gry (pozycja, sprite'y, `hSCY`) | przechodzi | lokalnie |
| `SetPal_Overworld`: miasta, trasa, budynek (`wLastMap`), jaskinie, Lorelei, Bruno, Cemetery; 37 palet; kolory 8-bit | przechodzi | lokalnie |
| Parser `SuperPalettes`: `IF DEF(_RED)`, złe wartości, limity, `proptest` | przechodzi | lokalnie |
| HUD PL/EN, prostokąt pola, kolory; `ustawienia.txt` z `jakosc`/`nakladka` (obie strony, złe wartości) | przechodzi | lokalnie |
| Zapisy: 1500 plików → `RustRed-1501.sav`, stare nietknięte; zajęta nazwa (katalog) pominięta; `Istnieje` bez zmian pliku | przechodzi | lokalnie (`tempfile`) |
| 72 golden trace'y i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `cargo test --workspace` (release) z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **411 testów, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| Zrzuty: główne z grą (F1 + BEST, 3× i 2× z HUD-em), Ustawienia — jasny/ciemny × PL/EN | OK | lokalnie (`zrzuty/r34_*`, poza gitem) |
| Ręczne klikanie F1 i chodzenie w prawdziwym oknie | — | nie uruchomiono (zrzuty + testy) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- Zaznaczenia nakładki są nad sprite'ami (PyRed: pod nimi); nakładka znika w walce i gdy okno (`rWY` < 144) zasłania
  tło — przy tekście i menu (PyRed rysował ją pod tekstem). HUD i legenda tylko przy włączonej nakładce (PyRed:
  legenda zawsze). NPC na polu z `MAPX/MAPY`, ukryte obiekty także po podniesieniu (jak PyRed).
- BEST: jedna paleta mapy na cały ekran także w walce i menu (jak PyRed); w intro szarości.
- Zrzuty porównane ze stylem `docs/design/` (karty, etykietki, paleta z `motyw.rs`): nowy wiersz Ustawień jak
  pozostałe; pole wyboru jak MP `CheckBox` z R33; kolory nakładki to kolory narzędzia na obrazie gry (stałe
  w `motyw.rs`), nie motyw UI.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Znalezisko z przeglądu v0.27.0 (nadpisanie zapisu przy > 1000 wpisach) | naprawione: wszystkie nazwy + zapis bez nadpisania | lokalnie (test 1500 plików) |
| `sgb_palettes.asm` niezaufany: 12 wartości 0–31, ≤ 64 palety, liczba = `NUM_SGB_PALS`, indeksy przez `get()` | brak podatności | lokalnie (testy, `proptest`) |
| Nowe klucze `ustawienia.txt` przez tę samą walidację (biała lista wartości) | brak podatności | lokalnie (`proptest`) |
| Nakładka i BEST tylko czytają pamięć gry; bez nowych zależności, sieci, procesów, `unsafe` | zgodne z zasadami | lokalnie (`cargo deny`, `cargo audit`) |
