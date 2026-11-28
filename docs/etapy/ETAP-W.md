# ETAP W1–W7 — wygląd launchera jak PyRed [Hardware] / Strings Finder

Data: 2026-11-27. Decyzje właściciela P1–P8: [DESIGN_SPEC.md](../DESIGN_SPEC.md) §12 (OBOWIĄZUJĄCE).
Specyfikacja: [ETAP-W0.md](ETAP-W0.md).

## Commity

| Hash | Tytuł |
|---|---|
| `72ebb25` | ETAP W1–W7: wygląd launchera jak PyRed [Hardware] / Strings Finder |
| (ten commit) | ETAP W — dokumentacja |

## Co zrobiono

| Krok | Plik | Zawartość |
|---|---|---|
| W1 | `crates/launcher/src/motyw.rs` | paleta jasna/ciemna 1:1 (`PALETY`), `zmieszaj` z zaokrągleniem jak `round` Pythona (f64), wszystkie wymiary, role czcionek, SF Pro/SF Mono z systemu, styl elementów egui |
| W1 | `rysunek.rs` | cień 5-warstwowy, gradient poziomy przycięty do zaokrąglenia, nagłówek 300×202 z falami Béziera liczony w pikselach ekranu (ostry na Retinie), logo konsoli, 12 ikon |
| W1 | `zrzuty.rs` | tryb zrzutów (funkcja `zrzuty`, tylko dev), zapis do `zrzuty/` |
| W2 | `okno.rs` | panel boczny: nagłówek, logo, nazwa, wersja, karta stanu gry (mapa, etykieta, Status, Pozycja, `wLastMap`, Mapy w pokered), „Odpal grę” (aktywna, gradient), „Zatrzymaj grę”, separator, „O projekcie”, „Zakończ”, przewijanie |
| W3 | `okno.rs`, `main.rs` | okno bez paska tytułu (macOS), rozmiar jak PyRed, PL\|EN i księżyc/słońce w prawym górnym rogu, „Rust**Red**” + podtytuł |
| W4 | `kontrolki.rs` | Karta, Etykietka (z ikoną), PoleTekstowe, nagłówki sekcji, karta gry z ramką ekranu, karta LOKACJI z grupami jak PyRed |
| W5 | `okno.rs` | konsola: karta 200 px, nagłówek „KONSOLA GRY” + „Wyczyść”, monospace, wyróżnienia jak `tag_linii` |
| W6 | `okno.rs` | Ustawienia (osobne okno 560×460) i „O projekcie” (osobne okno jak komunikat macOS, `\n` × 7, PainPorsche) |
| — | `core/src/port.rs`, `home/vblank.rs`, `gra.rs` | `HostPort::map_status` — mapa i pozycja zapisywane z klatką, tylko do wyświetlenia (gra ich nie czyta) |

## W7 — porównanie zrzutów ze wzorcami

Zrzuty (2× Retina) w `zrzuty/` (poza gitem, bo zawierają grafikę gry): `w_jasny_pl`, `w_jasny_pl_gra`, `w_jasny_pl_dol`,
`w_ciemny_en`, `w_ciemny_en_gra`, `w_ustawienia_jasny`, `w_o_projekcie_jasny`, `w_o_projekcie_ciemny`.

| Element | Wzorzec (`docs/design/`) | RustRed | Wynik |
|---|---|---|---|
| Panel boczny: gradient, dwie fale, nazwa 30 bold, wersja w `akcent_mocny` | `strings_finder_pl/en.png` | to samo; logo konsoli zamiast flagi (P3) | zgodne |
| Karta informacji: ikona, tytuł, podtytuł, 4 wiersze ikona/etykieta/wartość, cień, w ciemnym jasny obrys | j.w. | to samo; status „Działa” w akcencie (PyRed) | zgodne |
| Aktywna pozycja: gradient poziomy, poświata, bąbel, biały tekst, chevron | j.w. | to samo | zgodne |
| Nieaktywna pozycja: bąbel `akcent_tlo` (w ciemnym widoczny), szary chevron | j.w. | to samo | zgodne |
| Pozycja dolna z ikoną `info` po separatorze | j.w. | + „Zakończ” (P6) | zgodne + celowa różnica |
| PL\|EN (aktywny różowy) i księżyc / słońce z cieniem | j.w. | to samo | zgodne |
| Tytuł dwukolorowy 30 bold, podtytuł szary zawijany | j.w. | „Rust**Red**” bez spacji (P7) | zgodne + celowa różnica |
| Nagłówki sekcji WERSALIKAMI w akcencie, link „Wyczyść” z prawej | „WYNIKI (2)” / „Wyczyść filtr” | „GRA”, „KONSOLA GRY”, „LOKACJE (n)” | zgodne |
| Karty białe, promień 16, cień 8/3 | karta parametrów i wyników | karta gry, konsoli, lokacji | zgodne |
| Etykietki (szybkie filtry): `akcent_tlo` / `akcent` | `flag{`, `ctf{` | Pauza, Ustawienia, 1×/2×/4× | zgodne |
| Pole tekstowe monospace z podpowiedzią, tło `tlo`, cień | „flag{” | „np. pokecenter, gym, 2F, Cerulean” | zgodne |
| Lista monospace z wyróżnieniem w akcencie | wyniki | konsola; LOKACJE jak PyRed (▸/›, „● teraz”, tło bieżącej) | zgodne |
| Kroje | SF Pro / SF Mono | SF Pro / SF Mono (systemowe) | zgodne |

Celowe różnice (decyzje właściciela): logo, „Zakończ”, tytuł bez spacji, układ obszaru głównego jak PyRed (gra, konsola,
lokacje zamiast parametrów i wyników), ikony zamiast znaków „⚙/⏸/▶”.

## Jak zweryfikowano

| Kontrola | Wynik |
|---|---|
| `cargo test --workspace` (z `POKERED_DIR`) | **137 testów, 0 nieudanych** (+5: paleta bajt w bajt, `zmieszaj` = Python, liczebniki, wiersze LOKACJI, tło panelu); 4 golden trace'y bez zmian |
| clippy `-D warnings` (z funkcją `zrzuty` i bez), rustdoc `-D warnings`, `cargo fmt --check`, `cargo deny check`, gitleaks | bez uwag |
| Start zwykłego buildu | okno działa (zamknięte po 5 s) |
| Zrzuty | 8 obrazów obejrzanych i porównanych (tabela wyżej) |

Nie sprawdzono: zrzutu **osobnych** okien Ustawień i „O projekcie” — integracja glow nie robi zrzutu okna „immediate”,
więc w trybie zrzutów są osadzone w oknie głównym (ta sama treść, inna ramka); kliknięć myszą (najechanie, przełączanie
motywu/języka, teleport z listy) — proszę o próbę; wyglądu na Windows/Linux (inne fonty).

## Bezpieczeństwo

Nowych znalezisk nie ma. Fonty systemowe czytane tylko jako zwykły plik z limitem 32 MiB, przy błędzie — wbudowane
fonty egui. Tryb zrzutów tylko za funkcją Cargo (nie w wydaniach), nazwa pliku z białej listy znaków, zapis wyłącznie
do `zrzuty/`. Bez sieci, schowka, linków i `unsafe`. Konsola nadal czyści znaki sterujące (CWE-150).
