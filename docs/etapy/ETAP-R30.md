# ETAP R30 — zapamiętywanie ustawień launchera

Data: 2026-12-12. Decyzja: D94 (bez podziału).

## Commity

| Hash | Tytuł |
|---|---|
| `755f493` | ETAP R30: zapamiętywanie ustawień launchera i walidacja RustRed.sav przy starcie |
| (ten commit) | ETAP R30 — dokumentacja |

## Co zrobiono

- **`launcher/ustawienia.rs`**: plik `ustawienia.txt` (`klucz=wartość`, bez nowych zależności — serde nie ma
  w drzewie launchera) w katalogu danych użytkownika: motyw, język, prędkość (#9), powiększenie (#12), tryb
  PAIN/PORSCHE, Szybki tekst (#24), Szybkie walki (#27), animacje 1/2/4 (#28), A pomija (#29). Odczyt
  `read_regular_file` (4 KiB), tylko UTF-8, do 64 linii; linia ze znakiem sterującym, nieznany klucz albo wartość
  spoza zakresu → pominięta (domyślne: jasny, PL, 1×, 3×, PORSCHE), liczba pominiętych linii w konsoli.
- **`launcher/pliki.rs`**: wspólny zapis atomowy (plik tymczasowy 0600, `sync_all`, `rename`, katalog 0700) dla
  `.sav` i ustawień (przeniesiony z `zapis.rs`).
- **Okno**: wczytanie przy starcie, zapis po każdej zmianie (porównanie raz na klatkę okna, D94) i w `on_exit`;
  wątek gry nie czeka. Tryb zrzutów nie czyta ani nie zapisuje pliku. Funkcje przycisków bez zmian.
- **`RustRed.sav` przy starcie** (przegląd v0.23.0): `zapis::sram_na_start` przepuszcza plik przez `validate_sav` —
  pola poza zakresem → pusty SRAM i komunikat; brak imienia i zła suma zostają (gra sama reaguje jak na Game Boyu).

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| Testy `ustawienia`: tekst ↔ parser w obie strony, złe wartości → domyślne (11 pominiętych), znaki sterujące (ESC, NUL, tabulator; CRLF przyjęty), `tryb` przed przyspieszaczami, limit linii | przechodzą | lokalnie |
| `proptest`: dowolny tekst i dowolne bajty — bez paniki, wartości zawsze z zakresu | przechodzą | lokalnie |
| Zapis i odczyt w `tempfile`: brak pliku → domyślne, nadpisanie bez pliku tymczasowego, prawa 0600; za duży plik, katalog, nie-UTF-8 → błąd | przechodzą | lokalnie |
| `sram_na_start`: poprawny plik, pusty SRAM, zła suma → przyjęte; `wCurMap` poza listą map → odrzucony | przechodzi | lokalnie |
| 72 golden trace'y i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `cargo test --workspace` (release) z `POKERED_DIR` | **339 testów, 0 nieudanych** | lokalnie |
| `cargo test --workspace` na czystym klonie pokered (`3c81434`, release) | 339, 0 nieudanych | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| Próba dymna okna z `HOME` w scratchpadzie i plikiem z jedną złą linią: start bez błędu, plik bez zmian (brak zmiany = brak zapisu) | OK | lokalnie |
| Zrzut trybu zrzutów przy „ciemnym” pliku ustawień: domyślny jasny PL 3×, plik nietknięty | OK | lokalnie (`zrzuty/`, poza gitem) |
| Wygląd okna z wczytanym ciemnym motywem/EN, klikanie Ustawień i zapis po zmianie w prawdziwym oknie | — | nie uruchomiono (bez interakcji z oknem; logika w testach) |
| CI | — | nie uruchomiono (commity lokalne) |

Wygląd okna się nie zmienił — kompletu zrzutów jasny/ciemny × PL/EN nie robiono.

## Rozbieżności i uproszczenia

- Położenie i rozmiar okna nie są zapamiętywane (nie było w zakresie R30).
- Zapis w wątku okna (plik ~200 B, `sync_all`); przy bardzo wolnym dysku może opóźnić jedną klatkę okna, nie gry.
- Komunikat o pominiętych liniach trafia do konsoli okna i znika po „Odpal grę” (konsola gry zaczyna od nowa).

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Odczyt ustawień: zwykły plik, limit 4 KiB, UTF-8, 64 linie, dokładne dopasowanie wartości, liczby z listy dozwolonych | brak podatności | lokalnie (testy, `proptest`) |
| Znaki sterujące (CWE-150): linia odrzucona, wartości z pliku nigdy nie trafiają do konsoli (tylko liczba linii albo opis błędu bez treści pliku) | brak podatności | lokalnie |
| Zapis: `create_new` 0600, `sync_all`, `rename`; katalog 0700 | brak podatności | lokalnie (test uprawnień) |
| `RustRed.sav` przy starcie przez `validate_sav` (znalezisko przeglądu v0.23.0, waga niska) | naprawione | lokalnie |
| Testy piszą tylko do `tempfile`; ścieżka wstrzykiwana, testy nie czytają `user_data_dir` | zgodne z zasadami | przegląd kodu |
| Zależności: `proptest` tylko jako dev-dependency launchera (był już w drzewie) | bez nowych crate'ów | lokalnie (`cargo deny`, `cargo audit`) |
