# RustRed — specyfikacja wyglądu launchera

Stan na 2026-11-27 (ETAP W0). Ten plik jest **jedynym** źródłem wartości wyglądu dla `crates/launcher`. Funkcje
przycisków określa [DECYZJE-MENU.md](DECYZJE-MENU.md) — ten dokument ich nie zmienia. Zrzuty wzorców:
[design/](design/README.md).

**Obecny wygląd `crates/launcher/src/okno.rs` (domyślne style egui) NIE jest wzorcem** — §11 wylicza różnice.

## 0. Źródła i skróty ścieżek

Kolejność ważności (gdy źródła się różnią, wygrywa wyższe; różnice w §12):

| Skrót | Źródło | Wersja |
|---|---|---|
| **SF** | PainPorsche/strings_finder: `strings_finder_gui.py` | Strings Finder v1.0.3 |
| **MP** | PainPorsche/MacPeach: `MacPeach/<plik>.swift` | MacPeach v1.0.1 |
| **PY** | PyRed [Hardware]: `pyred/launcher/<plik>.py` | PyRed HEAD `50f323e` |
| **AI** | `docs/design/koncept_ai_*.png` | pierwszy koncept, tylko pomocniczo |

Jednostki: SF i PY podają piksele tkintera (czcionki ujemne = piksele), MP — punkty SwiftUI. Na macOS oba
odpowiadają **punktom logicznym egui** (1 pt = 1 px logiczny), więc liczby przenosi się 1:1.

## 1. Zasada nadrzędna

Prompt właściciela, §5 „Jakość kodu i architektura” (wiadomość właściciela z 2026-11-27T04:24:10Z):

```
- **GUI:** zaproponuj (np. `eframe/egui` z teksturą 160×144 skalowaną „nearest”). Wygląd jak w starym launcherze
  i w Strings Finder/MacPeach: akcent `#ed458c`, panel boczny z falami, karty, PL/EN, tryb ciemny.
  Pętla gry **nie zależy** od okien dialogowych (stary edytor save’ów zawieszał całą aplikację przez
  `ttk.Combobox` z globalnym „grab” — w Ruście żadnych modalnych blokad).
```

Ten sam prompt, §6 i §7 (2026-11-27T04:24:10Z):

```
Zanim zaczniesz, przeczytaj (klon w katalogu tymczasowym) README, SECURITY.md, CHANGELOG.md, `docs/`,
`.github/` i `tests/` z MacPeach i strings_finder i odwzoruj ich układ — nie wymyślaj własnego.
```
```
Bez pytania zostają (czysto interfejs): tryb ciemny, język PL/EN, „O projekcie”, Zakończ.
```

Pozostałe wypowiedzi o wyglądzie z transkryptu sesji `4d52f5af` (wszystkie przejrzane skryptem; innych nie ma):

- 2026-11-27T04:39:23Z: `jesli chodzi o styl obchodzenia sie z repozytoriami to przeanalizuj moje 2 poprzednie repozytoria https://github.com/PainPorsche/MacPeach oraz https://github.com/PainPorsche/strings_finder` (dotyczy repozytorium, nie UI).
- 2026-11-27T05:08:17Z (#12): `daj domyslnie 3x i ukryj opcje zmiany teog w ustawieniach`
- 2026-11-27T04:54:32Z (#1): `tylko w panelu bocznym jeden guzik, odpal gre`
- 2026-11-27T12:45:39Z: `NIE streszczaj opisu wyglądu aplikacji – to zrobimy osobno z pełnego transkryptu.`
- 2026-11-27 (ta sesja, **OBOWIĄZUJĄCE**): `launcher RustRed ma wyglądać DOKŁADNIE jak moje wcześniejsze aplikacje Strings Finder i MacPeach – tak, jak zakładała pierwotna specyfikacja. Obecny wygląd okna (domyślne style egui, szary panel 170 px, brak kart, fal, cieni i różowego akcentu) jest BŁĘDNY i NIE jest wzorcem – odchodzimy od niego w całości.`

Wcześniejszy zapis w `docs/PROGRESS.md` („Wzorce stylu … `okno.rs` — układ … domyślnie tryb ciemny”) jest
**nieaktualny** — zastępuje go powyższa wypowiedź.

## 2. Paleta jasna i ciemna

### 2.1. SF — `PALETY` (SF:224–263, dosłownie)

```python
PALETY = {
    "jasny": {
        "akcent": "#ed458c",
        "akcent_mocny": "#f55c9e",
        "akcent_miekki": "#fac7db",
        "akcent_tlo": "#fce3ed",
        "panel_gora": "#fce8f0",
        "panel_dol": "#faccde",
        "tlo": "#faf7fa",
        "karta": "#ffffff",
        "tekst": "#1a1a1f",
        "tekst_drugi": "#737380",
        "linia": "#e8e8ed",
        "krycie_fali_1": 0.35,
        "krycie_fali_2": 0.25,
        "krycie_obrysu": 0.60,
        "krycie_cienia": 0.05,
        "krycie_dolu_panelu": (0.55, 0.40),
        "krycie_najechania": 0.50,
    },
    "ciemny": {
        "akcent": "#f766ab",
        "akcent_mocny": "#ff73b8",
        "akcent_miekki": "#b8477a",
        "akcent_tlo": "#572e3d",
        "panel_gora": "#2e2b30",
        "panel_dol": "#363338",
        "tlo": "#262629",
        "karta": "#363338",
        "tekst": "#f2edf5",
        "tekst_drugi": "#9994a3",
        "linia": "#524f57",
        "krycie_fali_1": 0.07,
        "krycie_fali_2": 0.04,
        "krycie_obrysu": 0.09,
        "krycie_cienia": 0.30,
        "krycie_dolu_panelu": (1.0, 1.0),
        "krycie_najechania": 0.08,
    },
}
```

### 2.2. PY — klucz `konsola` (PY `widgets.py:25` i `:45`, dosłownie)

```python
        "konsola": "#f7f7fa",   # jasny  (widgets.py:25)
        "konsola": "#212024",   # ciemny (widgets.py:45)
```

Reszta `PALETY` w PY (`widgets.py:12–53`) jest identyczna z SF. Uwaga: PY definiuje `konsola`, ale go nie używa —
konsola ma tło `p["karta"]` (`app.py:1020`). Zob. §12 P4.

### 2.3. MP — `Palette` (MP `Theme.swift:25–67`) i zgodność z SF

Wartości Swift dosłownie; kolumna „= hex” to `round(x·255)` policzone w tej sesji (nie jest w źródle).

| SF (klucz) | MP (pole) | MP jasny | = hex | SF jasny | MP ciemny | = hex | SF ciemny |
|---|---|---|---|---|---|---|---|
| `akcent` | `accent` | `Color(red: 0.93, green: 0.27, blue: 0.55)` | `#ed458c` | `#ed458c` | `Color(red: 0.97, green: 0.40, blue: 0.67)` | `#f766ab` | `#f766ab` |
| `akcent_mocny` | `accentStrong` | `(0.96, 0.36, 0.62)` | `#f55c9e` | `#f55c9e` | `(1.00, 0.45, 0.72)` | `#ff73b8` | `#ff73b8` |
| `akcent_miekki` | `accentSoft` | `(0.98, 0.78, 0.86)` | `#fac7db` | `#fac7db` | `(0.72, 0.28, 0.48)` | `#b8477a` | `#b8477a` |
| `akcent_tlo` | `bubble` | `(0.99, 0.89, 0.93)` | `#fce3ed` | `#fce3ed` | `(0.34, 0.18, 0.24)` | `#572e3d` | `#572e3d` |
| `panel_gora` | `sidebarTop` | `(0.99, 0.91, 0.94)` | `#fce8f0` | `#fce8f0` | `(0.18, 0.17, 0.19)` | `#2e2b30` | `#2e2b30` |
| `panel_dol` | `sidebarBottom` | `(0.98, 0.80, 0.87)` | `#faccde` | `#faccde` | `(0.21, 0.20, 0.22)` | `#363338` | `#363338` |
| `tlo` | `canvas` | `(0.98, 0.97, 0.98)` | `#faf7fa` | `#faf7fa` | `(0.15, 0.15, 0.16)` | `#262629` | `#262629` |
| `karta` | `card` | `.white` | `#ffffff` | `#ffffff` | `(0.21, 0.20, 0.22)` | `#363338` | `#363338` |
| `tekst` | `text` | `(0.10, 0.10, 0.12)` | `#1a1a1f` | `#1a1a1f` | `(0.95, 0.93, 0.96)` | `#f2edf5` | `#f2edf5` |
| `tekst_drugi` | `textSecondary` | `(0.45, 0.45, 0.50)` | `#737380` | `#737380` | `(0.60, 0.58, 0.64)` | `#9994a3` | `#9994a3` |
| `linia` | `line` | `(0.91, 0.91, 0.93)` | `#e8e8ed` | `#e8e8ed` | `(0.32, 0.31, 0.34)` | `#524f57` | `#524f57` |
| `konsola` (PY) | `terminal` | `(0.97, 0.96, 0.97)` | `#f7f5f7` | PY `#f7f7fa` | `(0.12, 0.11, 0.13)` | `#1f1c21` | PY `#212024` |
| `krycie_obrysu` | `cardStroke` | `Color(white: 1, opacity: 0.60)` | — | `0.60` | `Color(white: 1, opacity: 0.09)` | — | `0.09` |
| `krycie_fali_1` | `wave1` | `Color(white: 1, opacity: 0.35)` | — | `0.35` | `opacity: 0.07` | — | `0.07` |
| `krycie_fali_2` | `wave2` | `Color(white: 1, opacity: 0.25)` | — | `0.25` | `opacity: 0.04` | — | `0.04` |
| `krycie_najechania` | `hover` | `Color(white: 1, opacity: 0.50)` | — | `0.50` | `opacity: 0.08` | — | `0.08` |
| `krycie_cienia` | `shadow` | `0.05` | — | `0.05` | `0.30` | — | `0.30` |
| — | `success` | `(0.20, 0.62, 0.40)` | `#339e66` | brak | `(0.36, 0.80, 0.55)` | `#5ccc8c` | brak |
| — | `danger` | `(0.86, 0.24, 0.27)` | `#db3d45` | brak | `(1.00, 0.42, 0.45)` | `#ff6b73` | brak |
| `krycie_dolu_panelu` | (`Sidebar.swift:272`) | `0.55` / `0.40` | — | `(0.55, 0.40)` | `1` / `1` | — | `(1.0, 1.0)` |

Wniosek: 11 kolorów i 6 krycia SF = MP **co do bajtu**. Różnią się tylko `konsola`/`terminal` (§12 P4);
`success`/`danger` są tylko w MP (używać tylko do odznak i przycisku „danger”, §7).

### 2.4. Kolory stałe i pochodne (nie są w paletach)

| Wartość | Gdzie | Źródło |
|---|---|---|
| `"#ffffff"` tekst/ikona na akcencie | aktywna pozycja menu, aktywny PL/EN, aktywna etykietka, ✓ w polu wyboru | SF:789–791, 598, 617, 653 |
| `"#000000"` kolor cienia | wszystkie `rysuj_cien` (poza aktywną pozycją: `akcent_mocny`) | SF:489, 563, 626, 645, 759 |
| `zmieszaj(a, b, u)` — liniowe mieszanie RGB z `round` | wszędzie | SF:275–277 |
| tło karty informacji `zmieszaj(kolor_tla(y + wysokosc / 2), p["karta"], 0.92)` | panel | SF:757 |
| obrys karty informacji `zmieszaj(kolor_karty, "#ffffff", p["krycie_obrysu"])` | panel | SF:761 |
| separator `zmieszaj(self.kolor_tla(y), p["tekst_drugi"], 0.18)` | panel | SF:748 |
| ikona motywu `zmieszaj(paleta["karta"], paleta["tekst"], 0.7)` | przycisk księżyca | SF:628 |
| ramka ekranu gry `zmieszaj(p["karta"], p["tekst"], 0.85)`, `padx=6, pady=6`; tło płótna `"#ffffff"` | karta gry | PY `app.py:853–855` |
| odznaka `color.opacity(0.13)`; ostrzeżenie `.orange` | MP Badge | MP `Components.swift:97,107` |

Obraz gry (`SZAROSCI = [255, 170, 85, 0]`, `okno.rs:31`) to ekran Game Boya, **nie** motyw — nie zmieniać.

## 3. Wymiary i geometria

### 3.1. Okno i układ

| Stała | Wartość | Źródło |
|---|---|---|
| szerokość panelu bocznego | `SZEROKOSC_PANELU = 300` | SF:83; PY `app.py:39`; MP `Sidebar.swift:275` `.frame(width: 300)` |
| wysokość nagłówka panelu | `WYSOKOSC_NAGLOWKA_PANELU = 202` | SF:84; PY `app.py:40` |
| margines na cień wokół kart | `MARGINES_CIENIA = 10` | SF:85; PY `widgets.py:10` |
| okno SF | `geometry("1120x780")`, `minsize(980, 720)` | SF:832–833 |
| okno MP | `.frame(minWidth: 1000, minHeight: 780)` | MP `ContentView.swift:159` |
| okno PY | `szer = min(1180, …screenwidth() - 60)`, `wys = min(900, …screenheight() - 90)`, `minsize(760, 520)` | PY `app.py:463–466` |
| okno bez paska tytułu (macOS) | `title("")` + `"-stylemask" … "fullsizecontentview"` | SF:835–841; MP `ContentView.swift:158` `.ignoresSafeArea(.container, edges: .top)` |
| wcięcia obszaru głównego | `padx=36 - m, pady=(26 - m, 36 - m)` (m = 10) | SF:1003; PY `app.py:689` |
| MP: pasek górny | `.padding(.horizontal, 36) .padding(.top, 20) .padding(.bottom, 6)`, `HStack(spacing: 12)` | MP `ContentView.swift:95,104–106` |
| MP: treść | `.padding(.horizontal, 36) .padding(.top, 8) .padding(.bottom, 110)`, `.frame(maxWidth: 1100)` | MP `ContentView.swift:127–130` |
| odstęp przed kartą / sekcją | `pady=(22 - m, 0)` | SF:1020, 1024; PY `app.py:707,719,732,748` |
| podtytuł pod tytułem | `pady=(6, 0)`; drugie słowo tytułu `padx=(2, 0)` | SF:1013, 1016 |
| odstępy w nagłówku MP | `VStack(alignment: .leading, spacing: 6)`; sekcje `spacing: 22` | MP `Components.swift:202`; `InstallView.swift:167` |

### 3.2. Karta

| Stała | Wartość | Źródło |
|---|---|---|
| promień / wcięcie treści | `promien=16, odstep=16` (konsola/wyniki `odstep=6`, teleporty `12`, lokacje `10`) | SF:463, 1035; PY `app.py:726,738,756` |
| cień karty | `rysuj_cien(…, self.promien, p["tlo"], "#000000", p["krycie_cienia"], 8, 3)` — rozmycie 8, przesunięcie 3 | SF:489–490 |
| algorytm cienia | `warstwy = 5`; `rozszerzenie = rozmycie * 0.7 * (warstwy - numer) / warstwy`; `kolor = zmieszaj(tlo, cien, krycie * numer / warstwy)`; prostokąt przesunięty o `przesuniecie` w dół, promień `+ rozszerzenie` | SF:306–312 |
| MP karta | `cornerRadius: 16`, `strokeBorder(p.cardStroke, lineWidth: 1)`, `.shadow(color: .black.opacity(p.shadow), radius: 8, y: 4)` | MP `Components.swift:18–26` |
| zaokrąglenie wielokątem | `punkty_prostokata(…, kroki=10)` — 10 odcinków na ćwierć łuku | SF:280–288 |
| wysokości kart PY | konsola `wysokosc=200`, lokacje `wysokosc=440` | PY `app.py:726,756` |
| wiersz listy MP | `.padding(.horizontal, 14) .padding(.vertical, 10)`, `minHeight: 58`, `cornerRadius: 12`, cień `p.shadow * 0.6, radius: 4, y: 2` | MP `InstallView.swift:119–130` |

### 3.3. Kontrolki (szczegóły w §7)

| Element | Wymiary | Źródło |
|---|---|---|
| Licznik | `118, 34`; promień `9`; strefa przycisku `36`; znaki `−`/`+` na x `18` i `szerokosc - 18` | SF:502–509 |
| PoleTekstowe | wysokość płótna `40`; prostokąt `1, 1 … szerokosc - 1, 33`, promień `11`; cień `4, 2`; pole od x `14`, y `17`; szerokość `szerokosc - 28` | SF:536, 544, 563–567 |
| PoleWyboru | `22×22`; prostokąt `1,1,21,21` promień `6`; obrys `grubosc=1.5`; ✓ rozmiar `14`; etykieta `padx=8` | SF:581–600 |
| Etykietka | szerokość `measure(tekst) + 24`, wysokość `26`, promień `8`; odstęp `padx=(6, 0)` | SF:607–610, 1074 |
| PrzyciskMotywu | `38 × 32` (+ `2 * m`); promień `9`; cień `krycie_cienia * 1.2, 4, 2`; ikona `18` w `(m + 19, m + 16)` | SF:624–630 |
| PrzelacznikJezyka | `SZEROKOSC_POLA = 40`; szerokość `40 * 2 + 6`; wys. `32`; promień `9`; aktywne pole `x0 … x0 + 40, m + 3 … m + 29`, promień `7` | SF:636–653 |
| MP SegmentedPill | `height: 32`, `minSegmentWidth: 40`, `spacing: 2`, `.padding(3)`, segment `cornerRadius: 7`, `.padding(.horizontal, 12)`, obudowa `.card(radius: 9)` | MP `Components.swift:273–308` |
| MP ToolbarIconButton | `.frame(width: 38, height: 32)`, `.card(radius: 9)` | MP `Components.swift:325–326` |
| MP przycisk | `.padding(.horizontal, compact ? 12 : 16)`, `.padding(.vertical, compact ? 6 : 9)`, promień `compact ? 8 : 10` | MP `Components.swift:136–158` |
| MP odznaka | `HStack(spacing: 4)`, `.padding(.horizontal, 7) .padding(.vertical, 3)`, `Capsule` | MP `Components.swift:100–107` |
| MP pole wyszukiwania | `HStack(spacing: 8)`, `.padding(.horizontal, 12)`, `.frame(height: 34)`, `.card(radius: 10)`, obrys fokusu `1.5` | MP `Components.swift:343–364` |
| MP CheckBox | `22×22`, `cornerRadius: 6`, obrys `1.5` | MP `Components.swift:67–78` |
| MP IconBubble | `size: 40`, ikona `size * 0.42`; zaokrąglony wariant `size * 0.28` | MP `Components.swift:38–52` |
| MP StepIndicator | kółko `22×22`, linia `height: 2`, `minWidth: 16` | MP `Components.swift:392–403` |
| MP pasek postępu | `.frame(height: 4)`, `.padding(.leading, 28)`, minimum `max(4, …)` | MP `Sidebar.swift:105–109` |
| pasek przewijania | `arrowsize=9`, `relief="flat"`, `borderwidth=0` | SF:993 |
| bąbel nagłówka karty | kółko `40×40` (`create_oval(0, 0, 40, 40…)`), lupa `17` w `(20, 20)`; opisy `padx=7`, `pady=(2, 0)`; znacznik pliku `22×22`, ✓ `13` | SF:1044–1052, 1238–1239 |
| siatka ustawień | wiersz kontrolek `pady=(16, 0)`; etykiety kolumn `padx=17`; kontrolki `pady=(6, 0)`, `padx=(20, 0)`; szybkie filtry `pady=(10, 0)`; polecenie `pady=(14, 0)` | SF:1056–1078 |
| przepływ (zawijanie) PY | `odstep=6, wysokosc_wiersza=34` (wiersz skali `12`/`48`; wykonane `30`; legenda `4`/`22`) | PY `widgets.py:496`; `app.py:742,882,1003` |

### 3.4. Panel boczny (rysowanie w §5)

| Element | Wartość | Źródło |
|---|---|---|
| logo SF | `rysuj_logo(self, srodek - 48, 28, 96, 84, …)` | SF:732 |
| logo PY | `rysuj_logo(self, srodek - 36, 26, 72, 92, …)` (albo obraz w `(srodek, 72)`) | PY `app.py:338–342` |
| logo MP | `LogoMark(width: 84)`, `.padding(.top, 46)`, wysokość `width * 0.875` | MP `Sidebar.swift:29,241–242` |
| nazwa / wersja (y środka) | SF `140` / `174`; PY `144` / `176` | SF:733–734; PY `app.py:343–344` |
| początek treści pod nagłówkiem | `y = WYSOKOSC_NAGLOWKA_PANELU + 18`; po karcie `+ 18` | SF:736–737 |
| boki | `x0, x1 = 16, SZEROKOSC_PANELU - 16` | SF:753, 782 |
| karta informacji | `wysokosc = 16 + 36 + len(wiersze) * 32 + 12` (4 wiersze → 192); promień `16`; cień `8, 4` | SF:756–760 |
| ikona karty | `"dokument"` w `(x0 + 30, y + 34)`, rozmiar `26` (PY: `"mapa"`, `24`) | SF:763; PY `app.py:391` |
| tytuł / podtytuł karty | `(x0 + 58, y + 25)` / `(x0 + 58, y + 44)`, `anchor="w"`; szerokość `x1 - 16 - (x0 + 58)` ze skracaniem „…” w środku | SF:764–770, 443–449 |
| wiersze karty | `srodek_y = y + 16 + 36 + 14 + numer * 32 + 8`; ikona `(x0 + 25)` rozmiar `14`; etykieta `x0 + 44`; wartość `x1 - 16`, `anchor="e"` | SF:773–777 |
| pozycja menu | wysokość `56`, odstęp `6`, promień `14` | SF:744, 782, 788 |
| bąbel ikony pozycji | `x0 + 12, y + 10 … x0 + 48, y + 46` (36×36), promień `10` | SF:800 |
| ikona pozycji | `(x0 + 30, y + 28)`, rozmiar `16` (PY `15`) | SF:801; PY `app.py:428` |
| tytuł / opis pozycji | `(x0 + 60, y + 20)` / `(x0 + 60, y + 38)` | SF:802–803 |
| chevron | `"strzalka"` w `(x1 - 18, y + 28)`, rozmiar `11` | SF:804 |
| cień aktywnej | `rysuj_cien(…, 14, kolor_spoczynku, p["akcent_mocny"], 0.30, 8, 4)` | SF:787 |
| przerwa przed separatorem | `y += 12`; linia `16 … SZEROKOSC_PANELU - 16` | SF:746–748 |
| pozycja dolna | `y + 18`; wysokość `36`, promień `12`; ikona `"info"` `(16 + 30, y + 18)` rozmiar `17`; tekst `16 + 60` | SF:749, 814–816 |
| MP pozycja menu | `HStack(spacing: 12)`, bąbel `36×36` `cornerRadius: 10`, `.padding(.horizontal, 12) .padding(.vertical, 9)`, `cornerRadius: 14`, cień `accentStrong.opacity(0.35), radius: 8, y: 4` | MP `Sidebar.swift:152–192` |
| MP karta urządzenia | `VStack(… spacing: 11)`, `HStack(spacing: 12)`, ikona `30×30`, wiersz `HStack(spacing: 10)`, ikona wiersza `width: 18`, `.padding(16)`, `cornerRadius: 16`, tło `p.card.opacity(0.92)` | MP `Sidebar.swift:70–116` |
| MP układ panelu | nagłówek `VStack(spacing: 6)`, wersja `.padding(.bottom, 20)`; dół `VStack(spacing: 16)`, pozycje `VStack(spacing: 4)`, `.padding(.horizontal, 16) .padding(.top, 16)`; Ustawienia `.padding(.bottom, 14)` | MP `Sidebar.swift:240–269` |
| MP Ustawienia | ikona `width: 36`, `.padding(.horizontal, 12) .padding(.vertical, 8)`, `cornerRadius: 12` | MP `Sidebar.swift:212–223` |

### 3.5. Fale i gradienty

```python
fala_1 = profil_krzywej((0, 60), (szerokosc * 0.35, 10), (szerokosc * 0.65, 150), (szerokosc, 110), szerokosc)
fala_2 = profil_krzywej((0, 150), (szerokosc * 0.4, 110), (szerokosc * 0.6, 250), (szerokosc, 200), szerokosc)
```
(SF:683–684; te same punkty kontrolne w MP `Sidebar.swift:43–52`). Krzywa Béziera 3. stopnia, `600` kroków
(SF:326); obszar **nad** krzywą rozjaśniany bielą:

```python
                pokrycie_1 = min(max(fala_1[x] - y, 0), 1)
                pokrycie_2 = min(max(fala_2[x] - y, 0), 1)
                biel = 1 - (1 - p["krycie_fali_1"] * pokrycie_1) * (1 - p["krycie_fali_2"] * pokrycie_2)
                piksele.append("#%02x%02x%02x" % tuple(round(c + (255 - c) * biel) for c in baza))
```
(SF:690–693; `baza` = pionowy gradient `panel_gora → panel_dol` po `y / (WYSOKOSC_NAGLOWKA_PANELU - 1)`, SF:673–674).

Pod nagłówkiem (SF:700–710): od `zmieszaj(panel_gora, panel_dol, krycie_dolu_panelu[0])` do
`zmieszaj(panel_gora, panel_gora, krycie_dolu_panelu[1])` (= `panel_gora`) liniowo do dołu panelu.

Gradient poziomy aktywnej pozycji: `akcent_mocny → akcent` od lewej do prawej, z przycięciem do zaokrąglenia
(SF:296–303, 788). MP: `LinearGradient(colors: [p.accentStrong, p.accent], startPoint: .topLeading, endPoint:
.bottomTrailing)` (MP `Sidebar.swift:189`) — ukośnie (§12 R3).

## 4. Typografia

Kroje (SF:858–859; identycznie PY `app.py:509–510`):

```python
        rodzina = ".AppleSystemUIFont" if NA_MACU else self.wybierz_czcionke(["Segoe UI", "Helvetica"])
        stala_szerokosc = self.wybierz_czcionke(["SF Mono", "Menlo", "Consolas", "DejaVu Sans Mono", "Courier"])
```
`wybierz_czcionke`: pierwszy dostępny kandydat, inaczej ostatni (SF:913–915). MP: `.system(size:weight:)` (SF Pro)
i `design: .monospaced` (SF Mono).

Rozmiary SF (SF:860–875, dosłownie; ujemne = piksele):

```python
        self.czcionki = {
            "logo": (rodzina, -30, "bold"),
            "wersja": (rodzina, -13),
            "tytul": (rodzina, -30, "bold"),
            "podtytul": (rodzina, -15),
            "naglowek_karty": (rodzina, -15, "bold"),
            "pozycja": (rodzina, -14, "bold"),
            "pozycja_zwykla": (rodzina, -14),
            "tekst": (rodzina, -13),
            "tekst_pogrubiony": (rodzina, -13, "bold"),
            "opis": (rodzina, -12),
            "maly": (rodzina, -11),
            "licznik": (rodzina, -17, "bold"),
            "kod": (stala_szerokosc, -12),
            "kod_maly": (stala_szerokosc, -11),
        }
```

| Rola | SF (czcionka, kolor) | MP | Źródło MP |
|---|---|---|---|
| nazwa programu | `logo` 30 bold, `tekst` | `size: 30, weight: .bold`, `p.text` | `Sidebar.swift:244` |
| wersja | `wersja` 13, `akcent_mocny` | `size: 13, weight: .medium`, `p.accentStrong` | `Sidebar.swift:247` |
| tytuł (2 słowa) | `tytul` 30 bold; 1. słowo `tekst`, 2. `akcent`, odstęp 2 px (SF:1012–1013) | `Text(plain + " ")` + `Text(accent)`, `size: 30, weight: .bold` | `Components.swift:203–204` |
| podtytuł | `podtytul` 15, `tekst_drugi`, zawijany | `size: 15`, `p.textSecondary` | `Components.swift:206–207` |
| nagłówek sekcji | `tekst_pogrubiony` 13 bold, `akcent`, WERSALIKI w tekście („WYNIKI”) (SF:1025) | `title.uppercased()`, `size: 13, weight: .bold`, `p.accent`, `.padding(.horizontal, 4)` | `Components.swift:222–228` |
| nagłówek karty | `naglowek_karty` 15 bold / `pozycja` 14 bold | `size: 14, weight: .semibold` (wiersze), `15 semibold` (karta urządzenia) | `InstallView.swift:14`; `Sidebar.swift:78` |
| tytuł pozycji menu | `pozycja` 14 bold | `size: 14, weight: .semibold` | `Sidebar.swift:163` |
| opis pozycji menu | `maly` 11 | `size: 11` | `Sidebar.swift:166` |
| etykieta/wartość wiersza karty | `tekst` 13 (`tekst_drugi` / `tekst`) | `13` / `13, .medium` | `Sidebar.swift:127,132` |
| opis, link „Wyczyść” | `opis` 12, `tekst_drugi`, najechanie `akcent` (SF:1027–1031) | `LinkButtonStyle` `size: 12, weight: .medium` | `Components.swift:187–188` |
| licznik `− +` | `licznik` 17 bold, `akcent`; wartość `tekst_pogrubiony` | — | SF:508–511 |
| PL/EN | `tekst_pogrubiony` 13 bold | `size: 13, weight: .semibold` | `Components.swift:286` |
| monospace | `kod` 12 (wyniki, konsola, pole), `kod_maly` 11 (etykietki, polecenie) | `size: 11/12, design: .monospaced` | `InstallView.swift:112` |
| przyciski MP | — | `size: compact ? 12 : 13, weight: .semibold` | `Components.swift:133` |
| odznaka MP | — | tekst `10.5 semibold`, ikona `9 bold` | `Components.swift:101–102` |
| pusty stan | tytuł `pozycja_zwykla` 14, opis `opis` 12, oba `tekst_drugi` (SF:1125–1126) | tytuł `14 semibold` `p.text`, opis `12` | `Components.swift:423–426` |

## 5. Panel boczny

Kolejność rysowania (SF `PanelBoczny.rysuj`, SF:721–749):

1. **Nagłówek** 300×202: obraz z gradientem i dwiema falami (§3.5), liczony raz na motyw i trzymany w pamięci
   (`obrazy_naglowka`, SF:676–698). Poniżej linie tła `kolor_tla(y)` do dołu panelu.
2. **Logo**: dwa wielokąty `KSZTALT_LOGO` (SF:265–268, dosłownie):
   ```python
   KSZTALT_LOGO = (
       ((0.13, 0.05), (0.30, 0.05), (0.20, 0.95), (0.03, 0.95)),
       ((0.35, 0.05), (0.95, 0.05), (0.82, 0.29), (0.90, 0.53), (0.30, 0.53)),
   )
   ```
   Wypełnienie: najpierw kolor środkowy `zmieszaj(od, do, 0.5)`, potem `pasy = 40` pasów ukośnych (`x + y`) od
   `akcent_miekki` do `akcent_mocny` (lewy górny → prawy dolny) (SF:354–370). MP: `LogoShape` (litera „V”,
   `Sidebar.swift:4–20`), gradient `accentSoft → accentStrong` `.topLeading → .bottomTrailing`, cień
   `accentStrong.opacity(0.35), radius: 12, y: 6` (`Sidebar.swift:28–30`). PY: rysowana konsola przenośna
   (`widgets.py:144–173`, obudowa z gradientem pionowym 40 pasów, ekran, dwie linie, krzyżak, dwa przyciski)
   albo `assets/ikona.png`. Logo RustRed — §12 P3.
3. **Nazwa** `NAZWA_PROGRAMU` (font `logo`, `tekst`) i **wersja** `v…` (font `wersja`, `akcent_mocny`), wyśrodkowane.
4. **Karta informacji** (SF:751–778): tło `kolor_tla · 0.92 karta`, obrys biały z `krycie_obrysu`, cień czarny
   `krycie_cienia, 8, 4`; ikona 26 `akcent_mocny`; tytuł `naglowek_karty`/`tekst`; podtytuł `opis`/`tekst_drugi`
   (PY: `kod_maly`, bo to etykieta mapy); 4 wiersze ikona 14 `tekst_drugi` + etykieta `tekst`/`tekst_drugi` +
   wartość `tekst`/`tekst` z prawej. PY wyróżnia status gry: ikona i wartość `akcent`, gdy gra działa
   (`app.py:400–404`). MP dodaje pasek postępu (`Sidebar.swift:100–110`).
5. **Pozycje menu** (SF:780–808): bąbel 36×36 r=10, ikona, tytuł, opis, chevron. Aktywna = gradient
   `akcent_mocny→akcent`, różowy cień, bąbel `zmieszaj(akcent_mocny, #fff, 0.25)`, ikona/tytuł `#ffffff`,
   opis `zmieszaj(akcent, #fff, 0.85)`, chevron `zmieszaj(akcent, #fff, 0.9)`. Nieaktywna = tło panelu, bąbel
   `akcent_tlo`, ikona `akcent_mocny`, tytuł `tekst`, opis `tekst_drugi`, chevron `zmieszaj(tlo, tekst_drugi,
   0.6)`; najechanie `zmieszaj(tlo, #fff, krycie_najechania)` i kursor ręki. **Aktywna jest zawsze pierwsza
   pozycja** (`aktywna=numer == 0`, SF:743; PY `app.py:356`) — to główna akcja, nie zaznaczona zakładka.
   W MP aktywna = wybrana zakładka (`isActive: selectedTab == tab`, `Sidebar.swift:258`).
6. **Separator**: linia 1 px `zmieszaj(kolor_tla, tekst_drugi, 0.18)` (MP: `Divider().opacity(0.2 ciemny / 0.4 jasny)`).
7. **Pozycja dolna** (SF:810–825): „ⓘ O programie” — bez bąbla, ikona `info` 17 `tekst_drugi`, tekst
   `pozycja_zwykla`/`tekst`, wysokość 36 r=12, najechanie jak wyżej. MP: „⚙ Ustawienia” + `⌘,` (font 12,
   `textSecondary.opacity(0.8)`), ikona na najechanie `accentStrong` (`Sidebar.swift:201–230`), przyklejone do dołu.
8. PY: panel przewijany, gdy okno jest niższe niż treść (`app.py:364`).

## 6. Obszar główny

- Tło `tlo` (MP `canvas`). Wcięcia §3.1.
- **Pasek górny** wyrównany do prawej: `PrzelacznikJezyka` (PL|EN), potem `PrzyciskMotywu` (SF:1005–1008; MP
  `ContentView.swift:95–103` — `SegmentedPill` + `ToolbarIconButton`, `spacing: 12`). Ikona: **księżyc** w trybie
  jasnym, **słońce** w ciemnym (SF:629; MP `:99`). MP podpowiedź `Tryb ciemny`/`Tryb jasny`.
- **Tytuł** dwuwyrazowy (drugie słowo w akcencie) i **podtytuł** zawijany do szerokości (SF:1010–1017).
- **Karty** (§3.2): białe (`karta`), promień 16, cień czarny `krycie_cienia` rozmycie 8 przesunięcie 3 (SF);
  MP dodaje obrys `cardStroke` 1 px i cień `radius 8, y 4`.
- **Nagłówek karty** (SF:1042–1053): kółko 40 `akcent_tlo` z ikoną 17 `akcent_mocny`, tytuł `pozycja` + opis
  `opis`/`tekst_drugi`, z prawej znacznik stanu (kółko 22 `akcent` z białym ✓ — gdy jest plik, SF:1238–1239).
- **Nagłówek sekcji** poza kartą: tekst `tekst_pogrubiony`/`akcent` WERSALIKAMI z licznikiem w nawiasie
  („WYNIKI (2)”), z prawej licznik `opis`/`akcent` i link `opis`/`tekst_drugi` (SF:1023–1033).
- **Wiersze listy** (wyniki): `kod` 12, `padx=12, pady=8`, `spacing1=2, spacing3=2`; przesunięcie `tekst_drugi`;
  trafienie `akcent` na `akcent_tlo`; zaznaczenie `akcent_miekki` (SF:1082–1099). MP: wiersz-karta §3.2.
- **Pusty stan** (SF:1115–1126): ikona `szuflada` 34 w kolorze `linia`, nad środkiem (−30); tytuł (+10) i opis
  (+32). MP: ikona 30 `accentSoft`, `padding(.vertical, 28)` (`Components.swift:411–434`).
- **Komunikat chwilowy** w miejscu licznika sekcji przez `2000` ms (SF:1268–1277).
- PY: cały obszar główny przewijany pionowo co 1 px (kółko i gładzik), bo gra + konsola + lokacje się nie mieszczą
  (`app.py:664–681`).

## 7. Kontrolki

| Kontrolka | Wygląd i stany | Źródło |
|---|---|---|
| **Licznik** `− n +` | tło `akcent_tlo` r=9; `−`/`+` font `licznik` w `akcent`; wartość `tekst_pogrubiony`/`tekst`; klik w strefę 36 px z lewej/prawej; kółko myszy ±1; kursor ręki nad strefami. PY: przyrostek („3×”) i „break” kółka | SF:499–530; PY `widgets.py:305–338` |
| **PoleTekstowe** | tło `tlo` (ciemniejsze/jaśniejsze od karty), r=11, cień `krycie_cienia` 4/2; tekst `kod`; kursor `akcent`; zaznaczenie `akcent_miekki`; **podpowiedź** `tekst_drugi`, znika przy wpisaniu; **fokus = obrys `akcent`**; Esc czyści | SF:533–573 |
| MP SearchField | lupa 13 (`accent` przy fokusie z tekstem), tekst 13, przycisk ✕ gdy niepuste, obrys fokusu `accent.opacity(0.5)` | MP `Components.swift:336–368` |
| **PoleWyboru** | wł.: pełny `akcent` r=6 + biały ✓ 14; wył.: `karta` + obrys `linia` 1.5; etykieta `tekst`; klik na całość | SF:576–600 |
| MP CheckBox | wył.: obrys `textSecondary.opacity(0.45)`; animacja sprężyny 0.22 | MP `Components.swift:61–82` |
| **Etykietka** / szybkie filtry | spoczynek `akcent_tlo` + tekst `akcent`; **najechanie `akcent_miekki`** (PY); aktywna `akcent` + `#ffffff`; font `kod_maly` (PY także `tekst`/`tekst_pogrubiony`) | SF:603–617; PY `widgets.py:458–490` |
| **Przycisk akcentowy** (primary) | gradient `accentStrong → accent` od lewej, biały tekst, cień `accent.opacity(0.28), radius 6, y 3`; najechanie jasność +0.04; wciśnięty skala 0.97; wyłączony krycie 0.45 | MP `Components.swift:113–162` |
| **Przycisk „miękki”** (secondary) | tło `bubble` 0.85 (najechanie 1.0), tekst `accent` | MP `Components.swift:150,163–164` |
| quiet / danger | quiet: `line` 0.35/0.55, tekst `textSecondary`→`text`; danger: `danger` 0.10/0.16, tekst `danger` | MP `Components.swift:151–168` |
| **Odznaka** („✓ Zainstalowano”) | kapsuła koloru tonu z kryciem 0.13, tekst w kolorze tonu; tony: accent, success, neutral (`textSecondary`), warning (`.orange`) | MP `Components.swift:84–111`; `InstallView.swift:142` |
| **PL/EN** | karta r=9 + cień; aktywny segment `akcent` r=7, tekst `#ffffff`; nieaktywny tekst `tekst_drugi` | SF:634–659; MP `:264–311` |
| **Przycisk motywu** | karta 38×32 r=9 + cień; ikona `ksiezyc`/`slonce` 18; MP najechanie ikony `accent` | SF:620–631; MP `:313–334` |
| **Pasek postępu** | tor `line.opacity(0.8)` kapsuła 4 px; wypełnienie gradient `accentStrong → accent` | MP `Sidebar.swift:100–110` |
| **Wskaźnik kroków** | kółko ✓ `accent` / następny `bubble` z numerem `accent` / reszta `line 0.7`; łącznik `accent`/`line` | MP `Components.swift:370–409` |
| **Pasek przewijania** | tylko suwak (bez strzałek): kolor `linia`, aktywny `akcent_miekki`, tor = tło karty; ukrywany, gdy wszystko widać | SF:984–995, 1105–1113 |

## 8. Interakcje

- **Najechanie**: pozycje menu i pozycja dolna rozjaśniają tło (`krycie_najechania`), kursor ręki; linki
  zmieniają kolor na `akcent`; etykietki → `akcent_miekki` (PY); MP animacja `easeOut 0.15 s`.
- **Fokus**: pole tekstowe — obrys `akcent`; gdy pole ma fokus, klawisze nie trafiają do gry (już jest:
  `okno.rs:84`).
- **Aktywna pozycja**: pierwsza pozycja panelu (§5 p. 5).
- **Przełączanie motywu i języka bez restartu**: SF przebudowuje cały interfejs (`zbuduj_interfejs`, SF:958–982),
  ustawia też wygląd okna (`darkaqua`/`aqua`). Skrót motywu `Cmd+D` (SF:881). Inne skróty SF: `Cmd+O`, `Cmd+S`,
  `Cmd+Shift+C` (SF:878–880) — w RustRed nie ma odpowiedników (DECYZJE-MENU #1, #5: bez skrótów).
- **Zmiana rozmiaru okna**: panel boczny stałe 300 px, rysowany od nowa przy zmianie wysokości (SF:712–715);
  obszar główny rozciąga się; karta wyników rośnie (`rozciagliwa=True`); podtytuł się zawija. PY: przewijanie
  obszaru głównego i panelu.
- Gra działa w osobnym wątku — żadne okno ani kontrolka nie może jej blokować (§1).

## 9. Ikony

Wszystkie rysowane wektorowo (`rysuj_ikone`, grubość linii `max(1.4, rozmiar / 10)`, końce zaokrąglone, SF:373–377).

| Ikona | Źródło | Użycie w SF/PY | Użycie w RustRed |
|---|---|---|---|
| `folder` | SF:379, PY:212 | Otwórz plik / Wczytaj grę | Wczytaj grę (R29) |
| `zapis` | SF:385, PY:218 | Zapisz wyniki / Zapisz grę | Zapisz grę (R29) |
| `kopiuj` | SF:390 | Kopiuj wyniki | — |
| `info` | SF:395, PY:191 | O programie | O projekcie |
| `lupa` | SF:400 | nagłówek karty parametrów | wyszukiwarka LOKACJI |
| `dokument` | SF:404 | karta informacji | — |
| `dysk` | SF:410 | wiersz Rozmiar | — |
| `lista` | SF:413, PY:223 | wiersz łańcuchów / Walkthrough, „Mapy w pokered” | Walkthrough (R33), wiersz Mapy |
| `lejek` | SF:417 | wiersz Wyświetlane | — |
| `szuflada` | SF:421 | pusty stan | pusta konsola / brak lokacji |
| `zaznaczenie` | SF:426, PY:235 | ✓ | ✓ |
| `strzalka` | SF:428, PY:237 | chevron `›` | chevron |
| `ksiezyc`, `slonce` | SF:430, 434; PY:239, 243 | przycisk motywu | przycisk motywu |
| `graj` | PY `widgets.py:181` | Odpal grę, wiersz Status | Odpal grę, Status |
| `stop` | PY:184 | Zatrzymaj grę | Zatrzymaj grę |
| `powtorz` | PY:186 | (Wznów — usunięte w R0b) | — |
| `mapa` | PY:196 | karta informacji, wiersz wLastMap | karta informacji, wLastMap |
| `pinezka` | PY:202 | wiersz Pozycja | Pozycja |
| `terminal` | PY:207 | (nieużywana w `app.py`) | nagłówek konsoli — propozycja |
| `kontroler` | PY:227 | (nieużywana w `app.py`) | karta gry — propozycja |

Brakuje ikony „⚙” (Ustawienia): w MP to SF Symbol `gearshape` (`Sidebar.swift:209`), w PY tekst „⚙ Ustawienia”
(`app.py:874`). Trzeba ją dorysować w stylu `rysuj_ikone` (§12 P6).

## 10. Mapowanie na RustRed

Według PY `app.py` (ten sam styl przeniesiony na launcher gry) i `DECYZJE-MENU.md` (funkcje bez zmian).

| Element wzorca | Element RustRed | Uwagi |
|---|---|---|
| Panel boczny 300 px z falami, logo, nazwa „RustRed”, wersja `v0.x` | panel boczny | wersja z `CARGO_PKG_VERSION`; logo §12 P3 |
| Karta informacji (plik) | **stan gry** jak PY `app.py:366–405`: tytuł = nazwa mapy, podtytuł = etykieta mapy (`kod_maly`); wiersze Status (`graj`), Pozycja (`pinezka`), wLastMap (`mapa`), Mapy w pokered (`lista`) | wymaga odczytu mapy/pozycji z wątku gry (dziś `gra::Wspolne` ich nie udostępnia) — tylko odczyt, bez zmiany logiki |
| Pozycje menu | #1 „Odpal grę” (aktywna, `graj`), #2 „Zapisz grę” (`zapis`), #3 „Wczytaj grę” (`folder`) — od R29, #4 „Walkthrough” (`lista`) — od R33, #5 „Zatrzymaj grę” (`stop`) | okno Walkthrough 620×760 (PyRed), okno wyboru zapisu (R33, D98) |
| Pozycja dolna | „O projekcie” (`info`) + „Ustawienia” (MP) + „Zakończ” | §12 P6 |
| PL/EN + księżyc w prawym górnym rogu | przełącznik języka i motywu | z Ustawień znikają radio „Język” i pole „Tryb ciemny” (zostają w pasku) |
| Tytuł + podtytuł | PY: „Testowanie **Gry**” / „Testing” — tekst do ustalenia | §12 P7 |
| Karta „Parametry” | **karta gry**: nagłówek sekcji „GRA” + podpowiedź sterowania (`opis`), w karcie ekran 160×144 × powiększenie (domyślnie 3×) w ramce `zmieszaj(karta, tekst, 0.85)` 6 px, pod nim etykietki: „⏸ Pauza / ▶ Graj dalej” (#6), licznik klatek (`kod_maly`) | PY `app.py:849–913`; usunięte w R0b przyciski (Klatka, Wznów, startery, Ulecz, prędkość pod ekranem) nie wracają |
| Karta wyników + nagłówek „WYNIKI (n)” + „Wyczyść filtr” | **konsola**: nagłówek „KONSOLA GRY” + link „Wyczyść”, karta `odstep=6`, wysokość 200, tekst `kod`, linie wyróżnione `akcent`/`tekst_drugi` | PY `app.py:718–728, 1018–1032`; tło §12 P4 |
| Szybkie filtry / pole filtra | **LOKACJE** (#21): nagłówek „LOKACJE (n)” + opis, karta `odstep=10` wys. 440, `PoleTekstowe` z podpowiedzią, lista z grupami | PY `app.py:747–758, 1038–1140`; dziś w panelu bocznym — przenieść do obszaru głównego |
| Ustawienia (okno) | prędkość (#9), powiększenie (#12) jako `Licznik` z przyrostkiem „×” lub etykietki; karta jak PY `settings_window.py:45` (`Karta(…, odstep=14)`, okno 560×460) | §12 P5 |
| O programie (`messagebox`) | „O projekcie”: nazwa, wersja, opis | §12 P5 |
| Pusty stan | „Gra nie działa — kliknij ▶ Odpal grę” w miejscu ekranu; pusta konsola (`pusta_konsola`, PY `app.py:126`) | |

## 11. Różnice: obecny RustRed → wzorzec

| Gdzie | Teraz | Wzorzec |
|---|---|---|
| `main.rs:27–28` | `with_inner_size([700.0, 640.0])`, `with_min_inner_size([520.0, 480.0])`, zwykły pasek tytułu | PY 1180×900 (ograniczone ekranem), min 760×520; macOS bez paska tytułu (`with_fullsize_content_view`) — §12 R1 |
| `okno.rs:60, 68` | `set_theme(egui::Theme::Dark)`, `ciemny: true` | SF/PY domyślnie jasny, MP systemowy — §12 P1 |
| `okno.rs:339–342` | `Panel::left` `exact_size(170.0)`, domyślne tło egui | 300 px, gradient, fale, logo, karta, pozycje 56 px |
| `okno.rs:147–148` | `ui.heading("RustRed")` | nazwa 30 bold + wersja w `akcent_mocny` pod logo |
| `okno.rs:150–167` | `ui.button` dla Odpal/Zatrzymaj/Ustawienia/O projekcie/Zakończ, `ui.separator()` | pozycje menu z bąblem, opisem i chevronem; separator w kolorze pochodnym; pozycje dolne |
| `okno.rs:169, 173–212` | LOKACJE w panelu bocznym, `TextEdit` i `selectable_label` egui | karta w obszarze głównym, `PoleTekstowe`, wiersze w stylu SF |
| `okno.rs:343–346` | konsola w `Panel::bottom` 140 px, zmienna wysokość, `ui.strong("Konsola gry")`, `small_button` | karta pod grą, 200 px, nagłówek WERSALIKAMI w akcencie, link „Wyczyść” |
| `okno.rs:244–278` | ekran na środku bez karty; zaślepka `Color32::from_gray(24)` + tekst `from_gray(200)` 14 px; `ui.button` pauzy; `ui.small` sterowania | karta gry z ramką, etykietki, podpowiedź `opis`, pusty stan w kolorach palety |
| `okno.rs:281–317` | `egui::Window` z `radio_value` (prędkość, powiększenie, język) i `checkbox` (tryb ciemny) | język i motyw w prawym górnym rogu; Ustawienia jako karta z kontrolkami §7 |
| `okno.rs:320–331` | `egui::Window` „O projekcie” | §12 P5 |
| brak | tytuł/podtytuł, nagłówki sekcji, karty, cienie, gradienty, fale, kolory palety, ikony | §3–§9 |
| `teksty.rs` | brak opisów pozycji menu (`*_opis`), tytułu, podtytułu, nagłówka „GRA”, podpowiedzi pustych stanów; „Konsola gry” małymi literami | dopisać napisy PL/EN jak PY `app.py:48–247` (tylko dla istniejących funkcji) |
| `crates/launcher/Cargo.toml:19` | `default_fonts` (Ubuntu-Light + Hack) | SF Pro / SF Mono — §12 P2 |
| cały moduł | literały kolorów i wymiarów w kodzie UI | jeden moduł `motyw.rs` z paletą 1:1 z §2 |

## 12. Sprzeczności i pytania do właściciela

### Odpowiedzi właściciela (2026-11-27, OBOWIĄZUJĄCE — zastępują propozycje niżej)

Dosłownie: `p1 domyslny motyw jasny p2 takie jakie jest w macpeach i strings finder p3 tak jak stara wersja rustred
'…/PyRed [Hardware]'. wzoruj sie na niej ale z sensem to zrob. p4 tez jak w starej. chce zeby ten wyglad byl bardzo
podobny do tego jak wygladalo pyRed [hardware]. ale tylko wyglad nei funckje typu guziki co i jak bo to juz zrobiles
inaczej w poprzednich krokach. p5 zrob wyglad tak jak w pyred [hardware] koniecnzie \n*7 i na dole PainPorsche p6 zrob
jak uwazasz p7 nazwij RustRed i podtytul wymysl p8 wykonaj zrzuty tak zrob je i porownaj wazne zebys wzorowal sie na
stylu z moich poprzednich projektow.`

| Pytanie | Decyzja | Jak zrobiono (etap W, commit `72ebb25`) |
|---|---|---|
| **Nadrzędna** | wygląd bardzo podobny do PyRed [Hardware]; funkcje przycisków jak w R0b | obszar główny jak PyRed `utworz_panel_glowny`: GRA → KONSOLA GRY → LOKACJE w jednej przewijanej kolumnie; karta stanu gry jak `rysuj_karte_informacji`; okno `min(1180, ekran − 60) × min(900, ekran − 90)` |
| P1 | jasny | `Okno::ciemny = false`; księżyc/słońce przełącza bez restartu |
| P2 | jak w MacPeach i Strings Finder | systemowy SF Pro (`SFNS.ttf`, osie `opsz` 17/28, `wght` 400/700) i SF Mono, czytane w czasie działania (licencja Apple nie pozwala ich dołączać); Windows: Segoe UI/Consolas; Linux: fonty egui / DejaVu Sans Mono |
| P3 | jak PyRed, „z sensem” | wektorowa konsola przenośna z `widgets.py:144–173`. PyRed pokazywał `assets/ikona.png` — sylwetkę Charizarda obrysowaną ze zdjęcia (postać Nintendo, nie może trafić do repo); konsola to logo właściciela z tego samego pliku |
| P4 | jak w starej | tło konsoli = `karta` (tak rysuje PyRed, `app.py:1020`); nieużywanego klucza `konsola` nie ma w `motyw.rs` |
| P5 | jak PyRed, `\n` × 7 i „PainPorsche” | Ustawienia: osobne okno 560×460, tytuł 30 bold, karta z etykietkami „N×”, stopka „Skrót: ⌘, · Esc zamyka”; „O projekcie”: osobne okno jak komunikat macOS — logo, pogrubiony wyśrodkowany tekst `RustRed v…\n\n{opis}` + `\n` × 7 + `PainPorsche`, przycisk OK |
| P6 | według uznania | na dole panelu „O projekcie” i „Zakończ” (styl SF); „Ustawienia” jako etykietka pod ekranem gry (jak PyRed) + `⌘,`; bez `⌘D` |
| P7 | „RustRed” + podtytuł | tytuł „Rust**Red**” (druga część w akcencie, bez spacji); podtytuł „Pokémon Red przeniesiony z dekompilacji pret/pokered do Rusta — klatka w klatkę jak na Game Boyu, 59,7275 kl./s.” |
| P8 | zrzuty i porównanie | funkcja Cargo `zrzuty` (tylko dev): `ViewportCommand::Screenshot` → `zrzuty/<nazwa>.png`; porównanie w `docs/etapy/ETAP-W.md` |

Przy wdrożeniu: znaków „⚙”, „⏸”, „▶” z napisów PyRed nie ma w SF Pro (rysowały się jako inny glif) — zamiast nich
ikony wektorowe `Zebatka`, `Pauza`, `Graj` w etykietkach; dorysowana ikona `Wyjscie` dla „Zakończ”.


### Rozstrzygnięte regułą „wyższe źródło wygrywa” (do wglądu)

- **R1. Rozmiar okna.** SF 1120×780 / min 980×720 nie mieści gry 3× (480×432) z konsolą i lokacjami; SF jest
  wzorcem wyglądu, ale PY jest jedynym źródłem dla launchera gry. Przyjmuję PY: `min(1180, ekran − 60) × min(900,
  ekran − 90)`, min 760×520, obszar główny przewijany.
- **R2. Ikona pozycji menu**: SF 16, PY 15 → **16** (SF). Logo/położenie nazwy: SF 140/174 (pod logo SF) →
  zależne od P3.
- **R3. Gradient aktywnej pozycji**: SF poziomy (lewo→prawo), MP ukośny → **poziomy** (SF).
- **R4. Cień**: SF 5 warstw schodkowo (rozmycie 8, przesunięcie 3 dla kart, 4 w panelu), MP rozmycie Gaussa
  `radius 8, y 4` + obrys 1 px → **SF** (karty bez obrysu; obrys tylko karta informacji w panelu). W egui da się to
  odtworzyć dokładnie (5 zaokrąglonych prostokątów), więc nie używam `egui::Shadow`.
- **R5. Pozycja dolna**: SF „O programie” bez bąbla → styl SF dla każdej pozycji dolnej (patrz P6).
- **R6. Koncept AI** (aktywna pozycja jasnoróżowa z różowym tekstem, nazwa dwukolorowa, brak PL/EN) — wersje
  finalne go zastępują; nie stosować.
- **R7. Wariant MP przycisków, odznak, pasków postępu, wskaźnika kroków** — w SF ich nie ma, więc obowiązuje MP
  (przyda się w Ustawieniach, edytorze save'ów, Walkthrough).

### Pytania

- **P1. Domyślny motyw.** SF: jasny (`self.ciemny = tk.BooleanVar(value=False)`, SF:855); PY: jasny, chyba że
  zapisany w ustawieniach (`app.py:482`); MP: systemowy (`?? .system`, `Theme.swift:96`); RustRed teraz: ciemny.
  Propozycja: **systemowy** (egui umie śledzić motyw systemu), przełącznik w rogu nadpisuje do końca sesji.
- **P2. Kroje pisma.** Wzorzec to SF Pro (`.AppleSystemUIFont`) i SF Mono/Menlo. egui ma tylko wbudowane
  Ubuntu-Light i Hack, bez pogrubień. Opcje: (a) wbudować otwarte kroje Inter (Regular/SemiBold/Bold) + JetBrains
  Mono — licencja OFL-1.1, wyjątek w `deny.toml`, ok. 1 MB binarki, wygląd bardzo bliski SF, ten sam na
  macOS/Linux/Windows; (b) na macOS czytać systemowy SF z `/System/Library/Fonts` w czasie działania — wierne na
  Macu, ale plik zmienny (variable font) bez gwarancji pogrubień w egui, inne kroje na innych systemach, licencja
  Apple zabrania dołączania; (c) zostać przy fontach egui (niewierne). Propozycja: **(a)**.
- **P3. Logo RustRed.** SF: flaga (`KSZTALT_LOGO`); MP: „V”; PY: rysowana konsola przenośna (`widgets.py:144`)
  lub `assets/ikona.png`. Propozycja: **konsola z PY** rysowana wektorowo (to logo poprzednika tej aplikacji).
- **P4. Tło konsoli.** Prompt każe wziąć `konsola` z PY (`#f7f7fa` / `#212024`), ale MP (wyższy w kolejności) ma
  `terminal` `#f7f5f7` / `#1f1c21`, a PY i tak rysuje konsolę na `karta` (`app.py:1020`). Który kolor?
  Propozycja: **PY `konsola`** (Twoje wyraźne polecenie, a klucz powstał dla tej aplikacji).
- **P5. Okna Ustawień i „O projekcie”.** PY: osobne okno systemowe 560×460 i `messagebox`; egui: (a) osobne okno
  systemowe (wieloviewport eframe), (b) karta-nakładka wewnątrz okna (bez blokowania gry, łatwo zrobić 1:1 ze
  stylem). Propozycja: **(b)**.
- **P6. Pozycje na dole panelu.** SF: „O programie”; MP: „Ustawienia ⌘,”; PY: „O projekcie” na dole,
  „⚙ Ustawienia” jako etykietka pod grą; RustRed ma też „Zakończ”. Propozycja: na dole **Ustawienia** (z `⌘,`)
  i **O projekcie**; „Zakończ” jako trzecia pozycja dolna (bez skrótu, bo DECYZJE-MENU nie dodaje skrótów).
  Czy `⌘,` (Ustawienia) i `⌘D` (motyw, jak SF) mogą zostać dodane?
- **P7. Tytuł i podtytuł obszaru głównego.** PY: „Testowanie **Gry**” / „Testing …” i podtytuł o Fly (nieaktualny —
  miasta usunięte w R0b). Podaj tekst albo zgódź się na propozycję: „Pokémon **Red**” / „Port 1:1 z pret/pokered —
  59,7275 kl./s, jak na Game Boyu.” (EN: „Pokémon **Red**” / „A 1:1 port of pret/pokered — 59.7275 fps, just like
  the Game Boy.”).
- **P8. Zrzuty okna do porównań.** (a) wbudowany tryb deweloperski (funkcja `zrzuty` tylko w buildach dev,
  `ViewportCommand::Screenshot` → PNG w `zrzuty/`, który jest w `.gitignore`) — bez nowych zależności i bez uprawnień
  systemowych; (b) `screencapture -l <okno>` — wymaga zgody „Nagrywanie ekranu” dla Terminala (zmiana ustawień
  systemu); (c) `egui_kittest` z rendererem wgpu — duże nowe zależności deweloperskie. Propozycja: **(a)**.

### Czego nie da się zrobić 1:1 w egui (bez pytania, do wiadomości)

- Natywny pasek menu macOS (SF: Plik/Widok/Pomoc) — egui go nie ma; RustRed i tak nie ma menu (R0b).
- Krój SF Pro — patrz P2.
- `fullsizecontentview`: eframe ma `with_fullsize_content_view(true)` + `with_titlebar_shown(false)` tylko na macOS;
  na Linuksie/Windowsie zostaje systemowy pasek tytułu.
- Animacje SwiftUI (sprężyna, `numericText`) — w egui tylko proste przejścia `animate_bool`; MP to wzorzec nr 2, więc
  pomijalne.

## 13. Bezpieczeństwo przy przebudowie wyglądu (`cybersec.md`)

Wygląd nie może osłabić modelu zagrożeń (`docs/bezpieczenstwo/model-zagrozen.md`):

- **Bez sieci**: żadnych fontów ani ikon pobieranych w czasie działania lub budowania (np. Google Fonts); fonty
  (P2 a) jako pliki w repo z licencją OFL w `deny.toml` i `LICENSE`-ach obok plików.
- **Bez nowych uprawnień i zapisu plików**: tryb zrzutów (P8 a) tylko za funkcją Cargo wyłączoną w wydaniach,
  zapis wyłącznie do `zrzuty/` (w `.gitignore`); żadnego `screencapture` bez zgody (TCC).
- **Bez `unsafe`, schowka i otwierania linków** (D30) — także przy nowych kontrolkach.
- **CWE-150**: konsola i lista lokacji dalej czyszczą znaki sterujące; nowa karta stanu gry pokazuje tylko etykiety
  z białej listy map pokered.
- **Zrzuty ekranu gry** (grafika Nintendo) nigdy w repo — porównania w `zrzuty/`; w `docs/design/` tylko zrzuty
  aplikacji właściciela.
- Gdy ustawienia (motyw, język) zaczną być zapisywane: zapis atomowy, `0600`, walidacja przy odczycie.
- Prywatność: w dokumentach tylko ścieżki względne; transkrypt podawany przez identyfikator sesji.
