# ETAP R18 — przyspieszacze PORSCHE

Data: 2026-12-05. Decyzja: D82.

## Commity

| Hash | Tytuł |
|---|---|
| `89291fb` | ETAP R18: przyspieszacze PORSCHE (szybkie walki, animacje 4×, A pomija) |
| `d802f59` | ETAP R18: A pomija pauzę po „X used Y!” przy chybionym ruchu (poprawka po raporcie) |
| (ten commit) | ETAP R18 — dokumentacja |

## Co zrobiono

- **Działanie z PyRed** (`settings_window.py`, `battle.py`, tylko odczyt): #27 Szybkie walki — tekst w walce od razu,
  sam przechodzi dalej po pauzie 14 klatek, przejście 2×, pasek HP 4×; #28 animacje 1×/2×/4× (domyślnie 4×);
  #29 A przerywa przejście, animację i pasek HP. Zapisane jako D82.
- **Przyspieszany jest czas, nie liczba klatek**: `VBlank` woła `Random` w każdej klatce, a silnik `Audio2` liczy
  nuty w VBlank — usunięcie klatek zmieniłoby losowość i dźwięk. Silnik oznacza odcinki (`port::Odcinek`):
  `BattleTransition`, `MoveAnimation` (z `WaitForSoundToFinish` i 30 klatkami przy wyłączonych animacjach),
  `UpdateHPBar2`, `WaitForTextScrollButtonPress` w walce. Host (`porsche::Przyspieszacz`) liczy w nich 2× / 4× / 64×
  (pominięcie A) klatek na klatkę rzeczywistą.
- **Przyciski**: A użyte do pominięcia nie trafia do gry (ukryte do puszczenia klawisza); „sam przechodzi dalej” to
  A naciskane przez przyspieszacz co drugą klatkę po pauzie. Gra widzi tylko wejścia możliwe na Game Boyu.
- **Zegar**: przeliczanie zaległości przy zmianie tempa, `FrameClock::give_back` dla klatek niepoliczonych po zmianie
  odcinka; tempo = prędkość z Ustawień (albo spacji) × mnożnik odcinka, najwyżej 64×.
- **Launcher**: Ustawienia — Szybkie walki (Wył./Wł.), Przyspieszenie animacji ataków (1×/2×/4×), A pomija (Wył./Wł.);
  przełącznik PAIN | PORSCHE ustawia wszystkie naraz, przy mieszanych ustawieniach żaden segment nie jest zaznaczony
  i opis brzmi „przyspieszenia wybrane w Ustawieniach”.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `cargo test --workspace` z `POKERED_DIR` | **250 testów, 0 nieudanych** | lokalnie |
| `cargo test --workspace` na czystym klonie pokered (`3c81434`) | 249 testów, 0 nieudanych (przed poprawką pauzy; po niej nie powtórzono) | lokalnie |
| 44 golden trace'y (PAIN, domyślne `Porsche::PAIN`) | zgodne bez zmian | lokalnie |
| `porsche_animacje_4x_ta_sama_pamiec_krotszy_czas` — `dziki_animacje_ekran` przez przyspieszacz (#28 4×, #29) | pamięć klatka w klatkę jak w emulatorze; 3275 klatek w czasie 2790 (646 klatek animacji × 1/4) | lokalnie |
| `porsche_a_pomija_animacje_i_pasek_bez_zmiany_pamieci` — `dziki_animacje` z A trzymanym w animacjach, przy pasku i w pauzie po pudle | pamięć jak w emulatorze; 497 klatek pominiętych (64×, w tym 30 pauzy po chybionym ruchu) | lokalnie |
| `porsche_szybkie_walki_same_przewijaja_tekst` — dzika walka bez przycisków | PAIN stoi na „Wild … appeared!”, PORSCHE dochodzi do menu FIGHT; przejście liczone 2× | lokalnie |
| Testy jednostkowe `porsche`, `port`, `clock` (9 nowych) | zgodne | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| Zrzuty okna Ustawień i głównego (jasny/ciemny, PL/EN) | układ jak karta Ustawień `DESIGN_SPEC.md` §P5, mieści się w 560×460 | lokalnie (`zrzuty/r18_*`, poza gitem) |
| Gra w oknie z przyspieszaczami (walka wzrokowo) | — | nie uruchomiono |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- PyRed skracał animację do 48/N klatek; port liczy wszystkie klatki szybciej (pamięć jak w PAIN). Przy 4× okno
  pokazuje co czwartą klatkę.
- „Szybki tekst” (#24) i litery w walce przy #27 nadal skracają klatki (`PrintLetterDelay`) — jak przed R18.
- Wirtualne A tylko w `WaitForTextScrollButtonPress` w walce; menu (YES/NO, nauka ruchu) czekają na gracza.
- Pauza po „X used Y!” (30 klatek przy chybionym ruchu) — odcinek `PauzaPoRuchu`, A pomija jak w PyRed (decyzja
  właściciela 2026-12-05, poprawka po raporcie).

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowy kod (`porsche.rs`, znaczniki w `port.rs`, zegar): bez `unsafe`, I/O, sieci; arytmetyka nasycana, `u8::try_from` z wartością domyślną | brak podatności | lokalnie (clippy) |
| Tempo ograniczone do 64× i nadrabianie do 4× tempa (256 klatek na obieg) — brak zawieszenia okna | brak podatności | lokalnie (testy zegara) |
| Zależności, sieć, I/O | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
