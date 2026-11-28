# Wzorce graficzne launchera RustRed

Kopie zrzutów z wcześniejszych aplikacji właściciela (repozytoria PainPorsche/strings_finder i PainPorsche/MacPeach).
Specyfikacja wartości: [../DESIGN_SPEC.md](../DESIGN_SPEC.md).
Zrzuty Strings Finder i MacPeach są z ekranu Retina (2× piksele logiczne).

| Plik | Źródło | Rozmiar (px) |
|---|---|---|
| `strings_finder_pl.png` | strings_finder `assets/screenshot_pl.png` (v1.0.3) | 1960×1440 |
| `strings_finder_en.png` | strings_finder `assets/screenshot_en.png` (v1.0.3) | 1960×1440 |
| `strings_finder_ikona.png` | strings_finder `assets/ikona.png` | 512×512 |
| `macpeach_pl.png` *(poza repozytorium)* | MacPeach `assets/screenshot_pl.png` (v1.0.1) | 1600×1154 |
| `macpeach_en.png` *(poza repozytorium)* | MacPeach `assets/screenshot_en.png` (v1.0.1) | 1600×1154 |
| `koncept_ai_1.png` | pierwszy koncept graficzny | 1536×1024 |
| `koncept_ai_2.png` | koncept z drzewem warstw | 1536×1024 |
| `koncept_ai_3.png` | koncept z drzewem warstw (2) | 1536×1024 |

Zrzuty MacPeach są tylko w repozytorium MacPeach (`assets/`); opisy niżej zostają jako specyfikacja.

## strings_finder_pl.png — WZORZEC NR 1, tryb jasny, PL

- **Okno** bez paska tytułu (światła macOS nad panelem bocznym), logicznie 980×720 (= `minsize`).
- **Panel boczny** (300 px log.): nagłówek z pionowym gradientem różu i dwiema jaśniejszymi falami; logo — różowa
  flaga z ukośnym gradientem (`KSZTALT_LOGO`); „Strings Finder” duże, pogrubione, czarne; „v1.0.3” w różu.
  Pod nagłówkiem lekko jaśniejszy róż.
- **Karta informacji** (biała, zaokrąglona, cień): ikona dokumentu w różu, „flag.png” pogrubione, „~/Downloads”
  szare; cztery wiersze ikona + etykieta szara + wartość czarna z prawej (Rozmiar 7.8 KB, Typ pliku PNG,
  Znalezione łańcuchy 124, Wyświetlane 2).
- **Pozycje menu**: „Otwórz plik” AKTYWNA — różowy gradient poziomy, różowa poświata pod spodem, jaśniejszy
  kwadrat z ikoną folderu, biały tytuł i opis, biały chevron `›`. „Zapisz wyniki”, „Kopiuj wyniki” — tło panelu,
  różowa ikona, czarny tytuł, szary opis, szary chevron. Separator, na dole „ⓘ O programie”.
- **Obszar główny** (tło `#faf7fa`): w prawym górnym rogu segmentowy przełącznik PL|EN (aktywny PL — różowe
  zaokrąglone pole, biały tekst) i osobny biały kwadrat z księżycem; oba z cieniem.
- Tytuł „Wyszukiwanie **Łańcuchów**” (drugie słowo w akcencie), szary podtytuł zawijany.
- **Karta „Parametry wyszukiwania”**: różowe kółko z lupą, tytuł pogrubiony + szary opis, w prawym górnym rogu
  różowe kółko z ✓ (plik wczytany). Kolumny: Licznik `− 4 +` (różowe tło, różowe znaki), pole tekstowe
  monospace „flag{” (tło jaśniejsze od karty, cień), pole wyboru ✓ „Pokaż (hex)”. „Szybkie filtry” — etykietki
  monospace, aktywna `flag{` pełny róż z białym tekstem, reszta jasnoróżowe z różowym tekstem. Pod nimi polecenie
  terminalowe monospace w kolorze akcentu.
- Nagłówek sekcji „WYNIKI (2)” różowy, wersaliki; z prawej „2 z 124” (róż) i „Wyczyść filtr” (szary).
- **Karta wyników** rozciągnięta do dołu: monospace, przesunięcie szare, trafienia różowe na jasnoróżowym tle.

## strings_finder_en.png — WZORZEC NR 1, tryb ciemny, EN

Ten sam układ. Panel boczny ciemnoszary z ledwo widocznymi falami; logo i wersja różowe (jaśniejszy róż
`#f766ab`/`#ff73b8`); karta informacji ciemna z delikatnym jasnym obrysem; aktywna pozycja jaśniejszy różowy
gradient; nieaktywne pozycje mają widoczny ciemnoróżowy kwadrat pod ikoną (`akcent_tlo` `#572e3d`). Przycisk
motywu pokazuje **słońce**. Aktywny EN. Pole filtra ciemniejsze od karty. Etykietki ciemnoróżowe z różowym tekstem.

## strings_finder_ikona.png

Kwadrat z dużym zaokrągleniem, pionowy gradient bardzo jasnego różu; różowa flaga (dwa wielokąty
`KSZTALT_LOGO`) z gradientem i miękką różową poświatą. Ikona aplikacji, nie element UI.

## macpeach_pl.png — WZORZEC NR 2, tryb jasny, PL

- Panel boczny 300 px log.: fale w nagłówku, logo „V” z gradientem i cieniem, „MacPeach” 30 bold, „v1.0.1”
  w różu. Karta urządzenia (MacBook Pro…, wiersze macOS/Procesor/Pamięć/Wolne miejsce, **pasek postępu**
  z różowym gradientem). Pozycja aktywna „Aplikacje” — gradient, biały tekst; pozostałe z różowymi ikonami;
  na dole „⚙ Ustawienia ⌘,”.
- Obszar główny: PL|EN i księżyc w prawym górnym rogu; „Instalacja **aplikacji**”; karty z kółkiem-ikoną;
  **odznaka** „✓ 7.0.16” (zielona kapsułka); przyciski „miękkie” (jasnoróżowe tło, różowy tekst z ikoną);
  segmentowy przełącznik z licznikami „Aplikacje 44 | Narzędzia CLI 36”; pole wyszukiwania z lupą; nagłówki
  sekcji „PRZEGLĄDARKI” różowe wersalikami z „Zaznacz wszystko” z prawej; wiersze listy (pole wyboru, kółko-ikona,
  tytuł, opis, identyfikator monospace, odznaka „✓ Zainstalowano”/„✓ Zainstalowano ręcznie”).

## macpeach_en.png — WZORZEC NR 2, tryb ciemny, EN

Aktywna pozycja „Add-ons”; karty z **wskaźnikiem kroków** (kółko ✓, linia, kółko „2”), przyciski akcentowe
(gradient) i ciemnoróżowe „secondary”, przycisk „Uninstall” w stylu quiet (wyszarzony = wyłączony), tekst
informacyjny z ikoną ⓘ. Przycisk motywu — słońce.

## koncept_ai_1.png — pierwszy koncept (pomocniczo, NIE wzorzec)

Grafika AI „MacUtil”: panel boczny z falami i gwiazdkami, logo „W”, nazwa dwukolorowa „Mac**Util**”, karta
urządzenia, pozycja aktywna jasnoróżowa z różowym tekstem (inaczej niż w wersjach finalnych — tam gradient i biały
tekst), trzy karty z przyciskami „Open … ›”, karta z paskami postępu, baner „Stay up to date”. Brak PL|EN.

## koncept_ai_2.png — koncept z drzewem warstw (pomocniczo)

Ten sam koncept z drzewem warstw po lewej (Window → Top Bar → Sidebar → Logo Section / Device Info Card / Menu;
Main Content → Header / Top Cards / System Overview Card / Update Banner). Przydatne jako lista nazw elementów.

## koncept_ai_3.png — koncept z arkuszem elementów (pomocniczo)

Koncept + arkusz: przyciski „Primary / Secondary / Tertiary / Ghost”, rząd ikon, paski postępu, światła okna.
Różnice wobec wersji finalnych opisuje `DESIGN_SPEC.md` §12.
