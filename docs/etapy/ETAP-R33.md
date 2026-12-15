# ETAP R33 — Walkthrough (#4) oraz zapisy z numerem i okno wyboru zapisu

Data: 2026-12-15. Decyzje: D97 (Walkthrough, bez podziału), D98 (zapisy z numerem — polecenie właściciela w tej sesji).

## Commity

| Hash | Tytuł |
|---|---|
| `7f21837` | ETAP R33: Walkthrough (#4) — 40 kroków w 12 rozdziałach z warunkami z flag gry i map, teleport przez kolejkę kroków, siatka postępu; zapisy z numerem RustRed-NNNN.sav i okno wyboru zapisu (D98) |
| (ten commit) | ETAP R33 — dokumentacja |

## Co zrobiono

- **Tabela** `core/walkthrough.rs` (`WALKTHROUGH`): 12 rozdziałów, 40 kroków jak `pyred/walkthrough.py`. Krok to klucz
  kroku kolejki R32 (teleport i „stan po” bez drugiej tabeli miejsc) i warunek: mapa albo flagi `EVENT_*` (wystarczy
  jedna — skamielina Dome/Helix, Snorlax Route 12/16).
- **Sprawdzenie z pokered** `asm/story.rs::resolve_walkthrough` (w `load_game_data` → `GameData::walkthrough`):
  klucze kolejki, flagi < 2560, mapy, bit `wTownVisitedFlag` dla miast; limity, `Result`, `proptest`.
- **Odczyt z gry**: `HostPort::set_progress` w VBlank (tylko gdy LCD liczy obraz) kopiuje `wEventFlags`
  i `wTownVisitedFlag`; gra tego nie czyta. Wątek gry podaje je oknu w `Wspolne::postep`.
- **Launcher**: pozycja „Walkthrough” (#4, ikona `lista`) w panelu; okno niemodalne 620×760 (`okno_walkthrough.rs`):
  podsumowanie „N z 40 kroków · teraz: …”, pasek postępu MP, rozdziały zwijane strzałką, MP CheckBox, przekreślone
  ukończone, tło następnego kroku, „→ mapa” = krok kolejki, siatka „contributions” z legendą, „od nowa”. Stan
  `walkthrough.txt` (`walkthrough.rs`): „odhaczone” ręcznie i „zaliczone” przez grę (sprawdzane z każdą klatką okna,
  także przy zamkniętym oknie).
- **Zapisy (D98)**: każdy zapis (SAVE w grze, #2, E3 edytora na żywo) → nowy `RustRed-NNNN.sav`; start gry i edytor
  biorą najnowszy; #3 otwiera okno wyboru zapisu (`okno_wczytywania.rs`): podkatalogi, `.sav` od najnowszego
  z odznakami, czasem gry, stanem pliku i czasem zapisu, „W górę”, „Katalog danych”, „Odśwież”, „Wczytaj do gry”
  (także podwójny klik). Wzorzec: RetroArch `savestate_auto_index` (indeks rośnie przy każdym zapisie, po starcie —
  najwyższy) i menu „Load State” mGBA/RetroArch (najnowszy na górze z opisem).
- Zrzuty: cele `RUSTRED_OKNO=walkthrough` i `wczytaj` (przykładowe dane, bez plików użytkownika).

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| Tabela: 12 rozdziałów, 40 kroków, klucze w kolejce, kolejność fabuły, bez powtórzeń | przechodzi | lokalnie |
| Resolver z pokered: 40 kroków, starter = `EVENT_GOT_STARTER`, Viridian City z bitem miasta 1, las bez bitu | przechodzi | lokalnie |
| Resolver: zły klucz, mapa, pusta lista flag, zła nazwa, flaga poza zakresem, za dużo rozdziałów → błąd; `proptest` | przechodzą | lokalnie |
| W działającej grze: teleport „Pokédex” przez `StoryStep` → flagi z portu zaliczają 6 wcześniejszych kroków | przechodzi | lokalnie |
| `walkthrough.rs`: przełączanie, zaliczanie z flag i map, zapis/odczyt w `tempfile` (0600), duży plik / katalog / nie UTF-8, `proptest` | przechodzą | lokalnie |
| `zapis.rs`: numery, następny plik, najnowszy, limit 9999, lista katalogu (ukryte, dowiązania, katalogi), opis zapisu | przechodzą | lokalnie (`tempfile`) |
| 72 golden trace'y i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `cargo test --workspace` (release) z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **394 testy, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| Zrzuty: główne, Walkthrough, wybór zapisu — jasny/ciemny × PL/EN | OK | lokalnie (`zrzuty/r33_*`, poza gitem) |
| Klikanie w prawdziwym oknie z grą (odhaczanie, teleport, zapis, wybór pliku) | — | nie uruchomiono (logika w testach) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- Kroki „mapa” zaliczają się przy działającej grze (mapa z karty stanu) albo z `wTownVisitedFlag` — mapa odwiedzona
  w zapisie poza miastem (np. Mt. Moon) nie jest widoczna, póki gracz na nią nie wejdzie.
- Kroki, których skryptów gra jeszcze nie ma, zaliczają się ręcznie albo po teleporcie (flagi „stanu po”).
- Okno wyboru zapisu jest w launcherze, bez systemowego okna dialogowego (`rfd` = nowa zależność — pytanie niżej);
  opis zapisu bez imienia gracza i mapy (wymagałyby danych pokered w wątku okna); czas zapisu słowami.
- Wczytanie nadal wymaga działającej gry (jak R29). Stare zapisy nie są kasowane (limit 9999 plików).

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| `walkthrough.txt` niezaufany: zwykły plik ≤ 4 KiB, UTF-8, ≤ 64 linie, znaki sterujące i nieznane klucze pomijane | brak podatności | lokalnie (testy, `proptest`) |
| Okno wyboru: ukryte nazwy i dowiązania symboliczne pomijane, ≤ 1000 wpisów, ≤ 100 opisów, odczyt `read_regular_file` 32 KiB, nazwy bez znaków sterujących | brak podatności | lokalnie (testy) |
| Wybrany plik przechodzi `validate_sav` w wątku gry przed wczytaniem (jak R29) | zgodne z zasadami | lokalnie |
| Zapis: nowy plik atomowo 0600, nic nie jest nadpisywane ani kasowane | zgodne z zasadami | lokalnie |
| Bez nowych zależności, sieci, procesów, `unsafe` | zgodne z zasadami | lokalnie (`cargo deny`, `cargo audit`) |
