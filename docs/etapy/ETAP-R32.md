# ETAP R32 — kolejka „Następne kroki gry” (#11 + #17 + #20)

Data: 2026-12-15. Decyzja: D96 (bez podziału; lista 61 kroków zatwierdzona przez właściciela przed wbudowaniem).

## Commity

| Hash | Tytuł |
|---|---|
| `63b0e42` | ETAP R32: kolejka „Następne kroki gry” (#11, #17, #20) — 61 kroków od intro do Hall of Fame, teleport ze stanem po wcześniejszych krokach, Następna interakcja |
| (ten commit) | ETAP R32 — dokumentacja |

## Co zrobiono

- **Tabela kroków** `core/story.rs` (`STORY_STEPS`, 61): intro Tytuł, Menu, Oak, Imię, Rywal, Pokój Reda; Pallet Town
  i laboratorium (Oak w trawie, starter, rywal), Route 1, paczka, paczka dla Oaka, Pokédex; dalej kroki z walkthrough
  PyRed i flag `EVENT_*` do Hall of Fame (8 sal z odznakami, rywale, Mt. Moon, S.S. Anne, Pokémon Tower, Silph Co.,
  Liga). Każdy krok: miejsce (pole + kierunek, warp albo mapa jak w LOKACJACH) i „stan po” (flagi, `TOGGLE_*`,
  `w…CurScript`, odznaka, przedmioty, startery).
- **Sprawdzenie z pokered** `asm/story.rs` (`resolve_story` w `load_game_data` → `GameData::story`): numery flag,
  obiektów, przedmiotów i gatunków ze stałych, mapy, pola i warpy, zmienne skryptów z modelu RAM; limity, `Result`,
  `proptest`.
- **Krok w grze**: `story_step` ustawia „stan po” kroków przed nim i stawia gracza; w działającej grze przez
  `HostRequest::StoryStep` (gdy gracz stoi, potem `EnterMap` — postacie i skrypt mapy jak po warpie), bez mapy — nowa
  gra od kroku. Pusta drużyna po kroku „starter” dostaje CHARMANDER poz. 5 (DV `$98/$88`, jak edytor), rywal SQUIRTLE.
- **Etapy intro**: `start_at_intro_stage` — `Init` bez filmu intro, potem tytuł, menu główne albo przemowa Oaka od
  początku / od imienia gracza / od imienia rywala (`init`, `prepare_title_screen` i `oak_speech` podzielone na
  części w tej samej kolejności — golden bez zmian).
- **Launcher**: karta „NASTĘPNE KROKI GRY” między konsolą a LOKACJAMI (jak karta teleportów PyRed: 6 następnych,
  pierwszy aktywny, „Wykonane:” z 8 ostatnimi i „od nowa”), dopisek „jeszcze nie działa”; klik bez gry uruchamia grę.
  Etykietka „Następna interakcja” pod obrazem gry (pierwszy krok kolejki). Stan „Wykonane” w `kroki.txt`
  (`launcher/kroki.rs`), napisy PL/EN w `teksty.rs`, wymiary w `motyw.rs`.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `resolve_story` z prawdziwego pokered: 61 kroków, 26 działa, numery flag/obiektów/przedmiotów/starterów jak w asm | przechodzi | lokalnie |
| Resolver: zła nazwa, flaga poza zakresem, pole poza mapą, brak warpu, za długa tabela → błąd; `proptest` bez paniki | przechodzą | lokalnie |
| Każdy krok fabuły stawia gracza na mapie (pola `At` przejezdne) | przechodzi | lokalnie |
| „Stan po”: skrypty laboratorium, starter (gatunek, poziom, ruchy), paczka dodana i zabrana, odznaki, Hall of Fame | przechodzi | lokalnie |
| W działającej grze: prośba „Oak w trawie” → Pallet Town, krok w górę → `EVENT_OAK_APPEARED_IN_PALLET`; „rywal” → skrypt laboratorium idzie dalej | przechodzą | lokalnie |
| Etapy intro: tytuł (imiona debugowe), „NEW GAME” w menu, tekst Oaka przy imieniu gracza i rywala | przechodzą | lokalnie |
| `kroki.rs`: klik, „od nowa”, zapis/odczyt w `tempfile` (0600), duży plik / katalog / nie UTF-8, `proptest` | przechodzą | lokalnie |
| 72 golden trace'y i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `cargo test --workspace` (release) z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **373 testy, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| Zrzuty okna: jasny/ciemny × PL/EN (karta kolejki), z grą (pasek z „Następna interakcja”) | OK | lokalnie (`zrzuty/r32_*`, poza gitem) |
| Klikanie kolejki w prawdziwym oknie przez dłuższą grę | — | nie uruchomiono (logika w testach) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- Kroki „jeszcze nie działa” (35) ustawiają tylko flagę ukończenia i odznakę — bez przedmiotów kluczowych (S.S.
  Ticket, Poké Flute, HM-y), obiektów i skryptów map; uzupełnią je etapy, które przeniosą te skrypty.
- Klik wcześniejszego kroku nie zeruje flag późniejszych kroków (tylko ustawia stan po krokach przed nim).
- Teleport bez ściemniania (jak LOKACJE); etapy intro pomijają wcześniejsze ekrany (narzędzie hosta, jak PyRed).
- Znaki ⚑ ↺ ✓ z PyRed pominięte — nie ma ich w czcionce SF (jak ⚙ ⏸ ▶ w etapie W).
- Jedno miejsce na prośbę hosta: krok kliknięty w tej samej chwili co inny przycisk narzędzi może go zastąpić.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| `kroki.txt` niezaufany: zwykły plik ≤ 4 KiB, UTF-8, ≤ 64 linie, znaki sterujące i nieznane klucze pomijane | brak podatności | lokalnie (testy, `proptest`) |
| Zapis `kroki.txt` atomowy 0600 (`pliki::zapisz_atomowo`), testy tylko w `tempfile` | zgodne z zasadami | lokalnie |
| Dane kroków z pokered: limity i zakresy przed użyciem (flagi, obiekty przez `get_mut`) | brak podatności | lokalnie (`proptest`) |
| Numer kroku z okna: `get()` w grze, `u8::try_from` przy prośbie | brak podatności | lokalnie |
| Bez nowych zależności, sieci, procesów, `unsafe` | zgodne z zasadami | lokalnie (`cargo deny`, `cargo audit`) |
