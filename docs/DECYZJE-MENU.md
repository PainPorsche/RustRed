# Decyzje o przyciskach launchera (ETAP R0b)

[Wersja PL](#wersja-pl) | [Wersja ENG](#wersja-eng)

## Wersja PL

Przegląd każdego przycisku i opcji launchera PyRed, które dotyczą rozgrywki albo testów (`pyred/launcher/app.py`,
`settings_window.py`, `save_editor.py`, `walkthrough_window.py`, HEAD `50f323e`). Decyzje podjął właściciel projektu
2026-11-27. „Zostaw” oznacza przeniesienie 1:1, „Usprawnij” — przeniesienie ze zmianą opisaną w ostatniej kolumnie.
Bez pytania zostają elementy czysto interfejsowe: tryb ciemny, język PL/EN, „O projekcie”, Zakończ, przycisk „⚙ Ustawienia”.

### Zasada nadrzędna: tryb PAIN / PORSCHE

Odpowiedź do #27 wprowadza jeden przełącznik trybu w Ustawieniach (nazwy wszędzie **PAIN** i **PORSCHE**, w tej kolejności; nigdy „OG”, „TURBO” ani „fast”. PAIN = najwierniej oryginałowi):

| Tryb | Co robi |
|---|---|
| **PORSCHE** (domyślny) | włącza wszystkie przyspieszacze: szybkie walki (#27), animacje ataków 4× (#28), A pomija przejście/animacje/pasek HP (#29), szybki tekst (#24) |
| **PAIN** | wszystkie przyspieszacze wyłączone — zachowanie 1:1 z Game Boyem |

Każdy przyspieszacz da się dalej przełączyć osobno w Ustawieniach; przełącznik trybu ustawia je wszystkie naraz.
Przełącznik pojawia się w ETAPIE R5 (decyzja właściciela 2026-11-27): na początku steruje szybkim tekstem, kolejne
przyspieszacze dochodzą w R9. Zatrzask klawiszy **nie** należy do PORSCHE (patrz niżej). Tekstów z ROM-u (np. `FAST` w OPTION gry) nie zmieniamy, bo pochodzą
z pokered.

### Tabela decyzji

| # | Przycisk / opcja | Gdzie w PyRed | Decyzja | Uzasadnienie | Co zmienić w Ruście |
|---|---|---|---|---|---|
| 1 | ▶ Odpal grę | `app.py:350`, `:863`, menu `:588` (⌘R) | Usprawnij | ten sam przycisk 3× | **jeden** przycisk w panelu bocznym; bez przycisku pod ekranem, bez pozycji w menu i bez skrótu |
| 2 | Zapisz grę | `app.py:351`; SAVE w grze `engine.py:251` | Usprawnij | JSON łamie wierność | zapis prawdziwego `.sav` (SRAM 32 KiB, `SaveMainData`, `CalcCheckSum`), także z SAVE w menu START; zapis atomowy, 0600; **od R33 (D98) każdy zapis to nowy plik `RustRed-NNNN.sav`** |
| 3 | Wczytaj grę | `app.py:352` | Usprawnij | ten sam format co #2 | wczytuje `.sav` (po walidacji sumy i zakresów) do działającej gry; CONTINUE w grze też czyta `.sav`; **od R33 (D98) okno wyboru pliku (najnowszy na górze), start gry z najnowszego zapisu** |
| 4 | Walkthrough | `app.py:353`, `walkthrough_window.py` | Zostaw | narzędzie poza grą | 40 kroków, 12 zwijanych rozdziałów, teleport przy kroku, ręczne odhaczanie, siatka „contributions”; okno niemodalne, postęp zapisywany atomowo |
| 5 | Zatrzymaj grę | `app.py:354`, menu `:590` (⌘.) | Usprawnij | dwa miejsca | jeden przycisk w panelu bocznym, bez menu i skrótu |
| 6 | ⏸ Pauza / ▶ Wznów | `app.py:865` | Usprawnij | „Wznów” kolidowało z #8 | napisy „⏸ Pauza” / „▶ Graj dalej” (EN Pause / Continue) |
| 7 | ⏭ Klatka | `app.py:868` | **Usuń** | decyzja właściciela | — (krokowanie klatek zostaje tylko w narzędziu `headless` i testach) |
| 8 | ↻ Wznów / „Uruchom ponownie” | `app.py:872`, menu `:589` | **Usuń** | dubluje #3, gubi stan | znika też zapis `stan.json` po każdym kroku (`overworld.py:595`) |
| 9 | Prędkość 1×/2×/4× | `app.py:870`, `settings_window.py:8` | Usprawnij | — | wybór prędkości ukryty w Ustawieniach (bez przycisku pod ekranem); **trzymana spacja = 4×**, po puszczeniu wraca ustawiona prędkość |
| 10 | ⧉ Osobne okno | `app.py:873`, `:1368–1388` | Usprawnij | drugi proces gubi stan | ta sama działająca gra przenoszona do osobnego okna w tym samym procesie; powrót jednym kliknięciem; bez procesów potomnych |
| 11 | Pomiń do (etapy intro) | `app.py:1237–1255` | Usprawnij | właściciel chce kolejkę kroków całej gry | patrz „Kolejka kroków gry” niżej |
| 12 | Powiększenie 1–4× | `app.py:885` | Usprawnij | — | domyślnie **3×**; zmiana tylko w Ustawieniach (bez licznika pod ekranem) |
| 13 | Nakładka debugowania (F1) | `app.py:886`, `overworld.py:687` | Zostaw | tylko rysowanie | wszystkie warstwy + HUD, F1 |
| 14 | + Charmander / Squirtle / Bulbasaur | `app.py:892` | **Usuń** | duplikat edytora, psuje fabułę | dodawanie Pokemonów tylko w edytorze (#19) |
| 15 | ♥ Ulecz | `app.py:894` | **Usuń** | duplikat edytora | leczenie tylko w edytorze (E5) |
| 16 | ⚔ Dzika walka | `app.py:895`, `overworld.py:597` | Usprawnij | pierwszy slot / Route 1 to nie oryginał | wymuszona walka przez `TryDoWildEncounter` z losowaniem slotu (`WildMonEncounterSlotChances`) bieżącej mapy; na mapie bez dzikich — komunikat w konsoli |
| 17 | ⚑ Następna interakcja | `app.py:901`, `engine.py:201` | Usprawnij | ten sam mechanizm co #11 | „idź do następnego kroku” = pierwszy krok z kolejki; **nowy przycisk obok: „Następny przeciwnik”** — teleport przed każdego kolejnego niepokonanego trenera **w bieżącej lokacji**; gdy na mapie nie ma już przeciwników, nie teleportuje poza nią (komunikat) |
| 18 | 🌿 Następny dziki | `app.py:904`, `story.py:63` | Usprawnij | właściciel chce teleport w obrębie mapy | teleport na kolejne pole trawy **bieżącej mapy**, w kółko po wszystkich trawach na niej |
| 19 | 🗂 Podgląd save'ów (edytor) | `app.py:906`, `save_editor.py` | Usprawnij | zawieszenie przez `ttk.Combobox` | okno niemodalne, listy z wyszukiwarką bez blokowania; gra w osobnym wątku |
| 20 | Kolejka TELEPORTY | `app.py:810–845` | Usprawnij | dubluje #11 | scalona z #11 w jedną kolejkę kroków gry |
| 21 | LOKACJE (221 miejsc + wyszukiwarka) | `app.py:1038–1140` | Zostaw | — | jak w PyRed, teleport w działającej grze |
| 22 | Menu Gra → miasta (Fly) | `app.py:593` | **Usuń** | duplikat #21 | miasta przez LOKACJE |
| 23 | Konsola gry + Wyczyść | `app.py:723`, `:1018` | Zostaw | — | te same komunikaty; technicznie kanał zdarzeń z silnika, limit linii, napisy z zapisów oczyszczone ze znaków sterujących |
| 24 | Ustawienia → Szybki tekst | `settings_window.py:9` | Zostaw | — | samodzielnie domyślnie jak w PyRed (wyłączony), ale **włączony przez tryb PORSCHE**, który jest domyślny |
| 25 | Ustawienia → Jakość PAIN / BEST (w PyRed „OG / BEST”) | `settings_window.py:15`, `sgb.py` | Zostaw | nazwa zmieniona przez właściciela 2026-11-27: OG → PAIN | PAIN (szarości DMG) domyślnie, BEST (palety SGB) jako opcja, zakres jak w PyRed |
| 26 | Ustawienia → Tempo GB / PŁYNNE 60 | `settings_window.py:16` | **Usuń** | łamie wierność taktowania | zawsze 59,7275 kl./s |
| 27 | Ustawienia → Szybkie walki | `settings_window.py:10` | Usprawnij | — | część trybu PORSCHE (domyślnie włączone); nowy przełącznik PAIN / PORSCHE |
| 28 | Ustawienia → Animacje ataków + 1×/2×/4× | `settings_window.py:11,17` | Usprawnij | wł./wył. dublowało OPTION w grze | wł./wył. tylko przez OPTION → BATTLE ANIMATION w grze (`wOptions`); w Ustawieniach samo przyspieszenie, domyślnie jak w PyRed (**4×**, część PORSCHE) |
| 29 | Ustawienia → A pomija przejście/animacje/pasek HP | `settings_window.py:12` | Usprawnij | — | część trybu PORSCHE (włączone w PORSCHE, wyłączone w PAIN) |
| 30 | Wersja Red / Blue | — (nowy, PyRed nie miał) | Dodaj | decyzja właściciela 2026-11-29 (D62) | wybór wersji gry z tych samych danych pokered (`_RED`/`_BLUE`); zmiana przed „Odpal grę” albo od następnego wczytania mapy; miejsce przełącznika (Ustawienia czy okno główne) do ustalenia; zadanie dodatkowe RB razem z R9 |
| — | Zatrzask klawiszy | `game_view.py:57,87` | Usprawnij | 3 odczyty mogą zamienić obrót w krok | joypad czytany raz na klatkę jak na GB; stuknięcie krótsze niż klatka liczy się jako **jedna** klatka (nie ginie, nie trwa 3); tak samo w PAIN i PORSCHE |

### Edytor save'ów (#19)

| # | Element | Gdzie w PyRed | Decyzja | Co zmienić w Ruście |
|---|---|---|---|---|
| E1 | Źródła: na żywo / zapis.json / .sav | `save_editor.py:103` | Usprawnij | dwa źródła: „Gra na żywo” i „Plik .sav…”; tylko zwykły plik, dokładnie 32 KiB, sprawdzona suma kontrolna |
| E2 | ⇩ Wczytaj do gry | `save_editor.py:349` | Usprawnij | walidacja sumy, gatunków, ruchów, poziomów i pozycji na mapie |
| E3 | 💾 Zapisz | `save_editor.py:331` | Usprawnij | `.sav` atomowo (plik tymczasowy + rename), 0600, `CalcCheckSum`; okno wyboru pliku nie blokuje gry |
| E4 | ✓ Zastosuj / + Dodaj do slotu | `save_editor.py:228,281` | Zostaw | jak w PyRed; statystyki jak `CalcStat`, PP z danych ruchów |
| E5 | ♥ Ulecz | `save_editor.py:230` | Zostaw | jedyne leczenie testowe |
| E6 | 🗑 Usuń | `save_editor.py:318` | Zostaw | jak w PyRed |
| E7 | ↕ Sortuj wg Pokédexu (drużyna) | `save_editor.py:305` | **Usuń** | zamiast tego **lista gatunków do wyboru posortowana według numeru Pokédexu** (jak w PyRed `save_editor.py:202`) |
| E8 | Pola Gracz / Rywal / Pieniądze | `save_editor.py:115–117,265` | Usprawnij | pole od razu odrzuca znaki spoza charmap gry, licznik 7 znaków; pieniądze 0–999999 (BCD) |
| E9 | Listy gatunku i ruchów | `save_editor.py:207,221` | Usprawnij (#19) | lista z wyszukiwarką, bez globalnego „grab” |

### Kolejka kroków gry (#11 + #17 + #20)

- Jedna kolejka „Następne kroki gry”: etapy intro (Tytuł, Menu, Oak, Imię, Rywal, Pokój Reda), a potem wszystkie kroki
  potrzebne do ukończenia gry, po kolei (np. paczka dla Oaka, …, obudzenie Snorlaxa, …, Hall of Fame).
- Kliknięty krok **od razu znika** (do „Wykonane”, z „od nowa”), a na jego miejscu pojawia się następny.
- Klik = teleport na miejsce kroku + ustawienie flag `EVENT_*` wszystkich poprzednich kroków (pełna lista od razu).
  Kroki, których logiki gra jeszcze nie ma (po Pokédexie od Oaka), są oznaczone „jeszcze nie działa”.
- Przycisk „Następna interakcja” (#17) uruchamia pierwszy krok kolejki; obok nowy przycisk „Następny przeciwnik”.

### Lista kroków (zatwierdzona 2026-12-15, ETAP R32, D96)

- 61 kroków: intro 1–6, potem fabuła do Hall of Fame (`rustred_core::story::STORY_STEPS`, nazwy w
  `launcher/teksty.rs`); w działającej grze krok wykonuje się bez utraty drużyny i torby.

## Wersja ENG

Review of every PyRed launcher button and option related to gameplay or testing. Decisions made by the project owner
on 2026-11-27. The tables above (Polish) are the source of truth; summary:

- **PAIN / PORSCHE mode switch** (always named PAIN and PORSCHE, in this order; never “OG”, “TURBO” or “fast”). PAIN = most faithful to the original. PORSCHE is the default and enables all speed-ups
  (quick battles, 4× attack animations, A skips transitions/animations/HP bar, instant text). PAIN disables them all
  (1:1 with the Game Boy). Each speed-up can still be toggled individually.
- **Kept:** Walkthrough, debug overlay (F1), LOCATIONS list, game console, PAIN/BEST quality (PyRed's “OG/BEST”), save editor Apply/Add,
  Heal and Delete.
- **Improved:** single “Run game” and “Stop game” buttons in the sidebar only; Save/Load use real 32 KiB `.sav` files;
  Pause labels no longer clash with Resume; speed selection hidden in Settings and holding Space = 4×; the separate
  window shows the same running game in the same process; zoom defaults to 3× and is set in Settings; forced wild
  battle uses `TryDoWildEncounter` slot odds; “Next interaction” plus a new “Next opponent” button (trainers on the
  current map only); “Next wild” cycles through grass on the current map; non-modal save editor with searchable
  lists (species sorted by Pokédex number); key latch replaced by “a tap shorter than one frame counts as one frame”.
- **One “next game steps” queue** replaces “Skip to” and the teleport queue: intro stages and every step needed to
  finish the game, in order; a clicked step disappears and the next one appears; clicking teleports and sets the
  `EVENT_*` flags of earlier steps; steps the engine cannot run yet are labelled.
- **Added (D62):** Red / Blue version choice from the same pokered data (additional task RB, together with R9);
  where the switch goes (Settings or main window) is still to be decided.
- **Removed:** Frame step, Resume from `stan.json` (and the per-step `stan.json` write), starter buttons, Heal under
  the screen, Fly city list in the Game menu, GB/SMOOTH 60 tempo (always 59.7275 fps), party sort button.
