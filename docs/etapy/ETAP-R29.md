# ETAP R29 — zapis i wczytanie gry (`.sav`)

Data: 2026-12-12. Decyzja: D93 (podział: R30 ustawienia launchera, R31 pełny launcher).

## Commity

| Hash | Tytuł |
|---|---|
| `3636a9a` | ETAP R29: zapis i wczytanie gry — SAVE, CONTINUE, prawdziwy .sav |
| (ten commit) | ETAP R29 — dokumentacja |

## Co zrobiono

- **SRAM** (`Gb::sram`, 32 KiB, układ `ram/sram.asm`): `SaveGameData` (`SaveMainData`, `SaveCurrentBoxData`,
  `SavePartyAndDexData`, `CalcCheckSum`) i `TryLoadSaveFile` (`LoadMainData` z drugą próbą sumy, `LoadCurrentBoxData`,
  `LoadPartyAndDexData`, „The file data is destroyed!” i 100 klatek) w `engine::menus::save`.
- **SAVE z menu START** (`StartMenu_SaveReset`, `SaveMenu`): ekran informacji (`PrintSaveScreenText`: PLAYER, BADGES,
  POKéDEX, TIME), „Would you like to SAVE the game?”, YES/NO w (0, 7), `CheckPreviousSaveFile` i „The older file will
  be erased to save. Okay?”, „Now saving...”, 120 klatek, „RED saved the game!”, `SFX_SAVE`, 30 klatek,
  `HoldTextDisplayOpen`.
- **Menu główne**: `CheckForPlayerNameInSRAM` → `TryLoadSaveFile`, CONTINUE / NEW GAME / OPTION,
  `DisplayContinueGameInfo`, `.inputLoop` (A/B), `.pressedA` (wybielenie, kierunek w dół, Hall of Fame → Pallet Town,
  `SpecialEnterMap`).
- **Soft reset** na tej samej pamięci (`home::init::soft_reset_loop`): SRAM zostaje, `Init` czyści całą WRAM i HRAM
  (w trybie DMG `WRAM0` = $C000–$DFFF — potwierdził trace `wczytaj`).
- **VBlank w pracy zapisu/wczytania** (D93): kopie i sumy bajt po bajcie; w testach wyrocznia `# pc` (DE i
  przesunięcie PC w `CopyData`, HL w `CalcCheckSum`), w grze `save::WorkClock` z kosztów instrukcji asm.
- **Paski połączeń map** liczone z danych mapy (w `.sav` z Game Boya `…ConnectionStripSrc` to adresy ROM-u).
- **Launcher**: pozycje menu #2 „Zapisz grę” (`HostRequest::SaveGame`) i #3 „Wczytaj grę” (`validate_sav` +
  `HostRequest::LoadGame`) z ikonami `zapis`/`folder`; plik `RustRed.sav` w katalogu danych — odczyt przy starcie
  (CONTINUE), zapis atomowy po każdym `SaveGameData` (`launcher/zapis.rs`).
- **Nagrywarka**: `start pelny` (cała WRAM i HRAM jako stan startowy) i kolumna `#sGameData` (SRAM z `boytacean`).

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `zapis` (1246 klatek): SAVE z menu START, YES; inny `wPlayerID`, drugi SAVE z „older file”, YES; SRAM w każdej klatce (także w połowie kopii) | zgodny klatka w klatkę | lokalnie |
| `wczytaj` (1777): zapis, soft reset, intro, tytuł, menu z CONTINUE, `TryLoadSaveFile`, ekran informacji, A, mapa, krok | zgodny | lokalnie |
| 70 dotychczasowych golden trace'ów i 3 testy `porsche_*` | zgodne bez zmian (CSV nietknięte) | lokalnie |
| `zapis_bez_wyroczni`, `wczytaj_bez_wyroczni`: w grze (zegar cykli) SRAM gotowy i `wSaveFileStatus` = 2 w tej samej klatce co w emulatorze, ten sam SRAM, mapa i pole na końcu | przechodzą | lokalnie |
| `przyciski_zapisz_i_wczytaj`: #2 oddaje SRAM z poprawną sumą (walidacja OK), #3 w innej grze wczytuje mapę, pole i imię | przechodzi | lokalnie |
| Testy jednostkowe: układ SRAM, suma kontrolna, `validate_sav` (+ `proptest`), zapis atomowy 0600 i odczyt z limitem (`tempfile`), `start pelny` w parserze | przechodzą | lokalnie |
| `cargo test --workspace` debug z `POKERED_DIR` | **329 testów, 0 nieudanych** | lokalnie |
| `cargo test --workspace` na czystym klonie pokered (`3c81434`, release) | 329, 0 nieudanych | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit` | bez uwag | lokalnie |
| Zrzuty okna (jasny/ciemny × PL/EN) z nowymi pozycjami #2 i #3 | zgodne ze stylem `DESIGN_SPEC` §9 | lokalnie (`zrzuty/`, poza gitem) |
| Zapis i wczytanie klikane w oknie launchera | — | nie uruchomiono (test `przyciski_zapisz_i_wczytaj` na porcie) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- VBlank w pracy zapisu i wczytania w grze z zegara cykli — przy innej fazie klatki (np. #2 z launchera) możliwa
  różnica o klatkę; `SFX_SAVE` poza walką 42 klatki (trace: 44 i 40, kanał 8 sprawdza też perkusję muzyki).
- Rejestry MBC nie są modelowane (dostęp zawsze do banku 1); pudełka 2–12 i Hall of Fame w SRAM nieużywane (R31).
- `#3 Wczytaj grę` to narzędzie hosta: wczytanie bez ekranu tytułowego, gdy gracz stoi na mapie.
- Bez trace'u: „The file data is destroyed!”, NO w pytaniach, B na ekranie CONTINUE, CONTINUE w Hall of Fame,
  `.sav` z prawdziwego Game Boya.
- Błędne założenie z R7a („WRAM1 nie jest czyszczony przez `Init`”) poprawione w rustdoc `home::init`.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Odczyt `.sav`: `read_regular_file` (zwykły plik, limit 32 KiB), rozmiar dokładnie 32 KiB; brak pliku albo zły rozmiar → pusty SRAM | brak podatności | lokalnie (testy `tempfile`) |
| `validate_sav` przed #3: imię, suma, mapa, drużyna, gatunki, poziomy, torba, pudełko; `get()` bez indeksowania; `proptest` 0–40 000 B bez paniki | brak podatności | lokalnie |
| Zapis: plik tymczasowy `create_new` 0600, `sync_all`, `rename`; katalog 0700; błąd usuwa plik tymczasowy | brak podatności | lokalnie (test uprawnień) |
| Dane z pliku tylko w pamięci gry; napisy rysowane kafelkami, do konsoli trafiają tylko komunikaty programu (bez ścieżek z nazwą użytkownika) | brak podatności | przegląd kodu |
| Testy piszą tylko do `tempfile`; test wątku gry czyta `RustRed.sav` z katalogu danych, ale nic nie zapisuje (zapis tylko po SAVE) | zgodne z zasadami | przegląd kodu |
| Zależności | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
