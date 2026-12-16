# ETAP R35 — osobne okno gry (#10)

Data: 2026-12-16. Decyzja: D100 (bez podziału).

## Commity

| Hash | Tytuł |
|---|---|
| `c419b60` | ETAP R35: osobne okno gry (#10) — ta sama działająca gra w drugim oknie tego samego procesu (viewport egui), klawiatura, F1 i BEST z okna z ekranem, powrót jednym kliknięciem albo zamknięciem okna |
| (ten commit) | ETAP R35 — dokumentacja |

## Co zrobiono

- **„Osobne okno”** pod ekranem gry (PyRed `app.py:873`, przed „Ustawienia”): ekran tej samej działającej gry przenosi
  się do drugiego okna systemowego tego samego procesu. PyRed (`app.py:1368`) zatrzymywał grę i uruchamiał drugi
  proces ze `stan.json`; tu wątek gry działa bez przerwy, nic się nie wczytuje.
- **Okno gry** (`okno_gry.rs`, `show_viewport_immediate`): obraz z tej samej tekstury (PAIN / BEST), powiększenie
  z Ustawień (zmiana od razu zmienia rozmiar okna), nakładka F1, etykietka „Wróć do launchera”.
- **Klawiatura** z okna, w którym jest ekran: przyciski, spacja 4×, F1, `⌘,`. Okno bez fokusu puszcza klawisze.
- **Okno główne**: w miejscu ekranu „Gra działa w osobnym oknie” i etykietka powrotu; reszta (pauza, LOKACJE, konsola,
  legenda i HUD) działa dalej.
- **Powrót**: etykietka w dowolnym z okien albo zamknięcie okna gry; okno główne wychodzi na wierzch. „Zatrzymaj grę”
  zamyka okno gry.
- **Odświeżanie**: wątek gry prosi o odświeżenie okna z ekranem — inaczej po zminimalizowaniu launchera `eframe`
  ograniczałby okno gry do 10 odświeżeń na sekundę.
- Ikona dwóch okien (`Ikona::OsobneOkno`): znaku „⧉” nie ma w `SFNS.ttf` ani `SFNSMono.ttf`.
- Zrzuty: `RUSTRED_OKNO=gra`, `RUSTRED_OSOBNE=1`.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| Klawisze: trzymane, wciśnięte raz, puszczone, spacja, Shift; okno bez fokusu puszcza wszystko | przechodzi | lokalnie (testy `okno_gry`, wejście egui bez okna) |
| Stan okna: otwarcie tylko z działającą grą i danymi, powrót, cel odświeżania | przechodzi | lokalnie |
| Ekran i etykietka mieszczą się w oknie przy 1×–4×, pełne punkty | przechodzi | lokalnie |
| Prawdziwe okno (jednorazowy licznik, usunięty z kodu; macOS, ekran 120 Hz): gra 60 kl./s bez przerwy przy otwarciu i powrocie; okno gry 59–60 nowych klatek/s | zgodne | lokalnie (jednorazowo) |
| Jak wyżej, launcher zminimalizowany | 54–58 nowych klatek/s (gra 60) | lokalnie (jednorazowo) |
| Jak wyżej: okno gry dostaje fokus; powiększenie 3× → 2× zmienia je z 524×506 na 364×362; powrót przywraca zminimalizowany launcher i fokus | zgodne | lokalnie (jednorazowo) |
| 71 golden trace'ów (wcześniejsze raporty podawały 72; w repozytorium jest 71 par `.wej`/`.csv`) i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `cargo test --workspace` (release) z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **416 testów, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| Zrzuty: główne z grą w prawdziwym osobnym oknie, okno gry (F1 + BEST) — jasny/ciemny × PL/EN; do tego 1× i etykietka „Osobne okno” | OK | lokalnie (`zrzuty/r35_*`, poza gitem) |
| Naciskanie klawiszy i klikanie w prawdziwym oknie gry, zamknięcie czerwonym przyciskiem | — | nie uruchomiono |
| Ekran 60 Hz, Linux, Windows | — | nie uruchomiono |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- Etykietka widoczna tylko przy działającej grze (PyRed: zawsze, uruchamiała grę). Esc nie zamyka okna gry.
- Na zrzutach okno gry jest osadzone w oknie głównym (integracja glow nie fotografuje okna „immediate”), więc ma ramkę
  i tytuł egui zamiast systemowych.
- Przy dwóch oknach każde czeka na odświeżenie ekranu (vsync); na ekranie 60 Hz okno gry może pokazywać mniej klatek.
  Czasu gry to nie zmienia.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Bez nowych wejść, plików, zależności, sieci, procesów i `unsafe` | brak podatności | lokalnie (`cargo deny`, `cargo audit`, różnica kodu) |
| Klawisze przy przełączaniu okien: okno bez fokusu zeruje stan, wątek gry nie zostaje z wciśniętym przyciskiem | brak błędu | lokalnie (test) |
