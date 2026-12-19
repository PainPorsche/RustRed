# Changelog

[Wersja PL](#wersja-pl) | [Wersja ENG](#wersja-eng)

## Wersja PL

### [Unreleased]

### [0.38.0] - 2026-12-19

#### Dodano
- ETAP R44: pomocnicy profesora Oaka w bramach na Route 2, 11 i 15 (HM05, ITEMFINDER, EXP. ALL po złapaniu 10, 30
  i 50 gatunków; „Uh-oh!” przy zbyt małej liczbie), strona Pokédexu z tabliczek w Fuchsia City i z listy w komputerze
  Billa, strzałki obracające gracza w sali w Viridian City (wirowanie i animacja strzałek), lornetki w bramach
  (lornetka na Route 15 pokazuje ARTICUNO w okienku z krzykiem), komputer Billa (Cell Separator, lista EEVEE
  i ewolucji), skamieliny w muzeum, zeszyt i tablica w szkole w Viridian City, tablica o kablu i notes w domu na dachu
  Celadon Mansion. Opis: [docs/etapy/ETAP-R44.md](docs/etapy/ETAP-R44.md).

### [0.37.0] - 2026-12-19

#### Dodano
- ETAP R43: wymiany z NPC (np. ABRA za MR.MIME na Route 2) z pełną animacją wymiany — Pokémon w Poké Ballu wchodzi
  w kabel, przechodzi między Game Boyami i wraca; ukryte teksty z własną logiką (posągi sal z odznaką i bez, ławki
  w Centrach, czasopisma, plakat w laboratorium Oaka, mapa regionu na ścianie domu, posągi na Indigo Plateau), winda
  w Celadon Mart (lista pięter, drżenie windy, wyjście na wybrane piętro), przełącznik w Pokémon Mansion 1F
  otwierający i zamykający bramy (podmiana bloków mapy w trakcie gry). Opis:
  [docs/etapy/ETAP-R43.md](docs/etapy/ETAP-R43.md).

#### Zmieniono
- Plan: pomocnicy Oaka, ekran nowych danych Pokédexu, kafelki obracające i część ukrytych zdarzeń to osobny krok R44;
  dalsze kroki mają numery o jeden wyższe (R45–R67).

#### Naprawiono
- Pokémon dodany do drużyny ma zerowe punkty doświadczenia statystyk także wtedy, gdy wcześniej w tym miejscu drużyny
  był inny Pokémon.

### [0.36.0] - 2026-12-19

#### Dodano
- ETAP R42: rower z torby (wsiadanie i zsiadanie, jazda dwa razy szybciej, „No cycling allowed here.” w budynkach,
  wymuszony rower na Cycling Road), SURF z menu drużyny (wejście na wodę z brzegu, pływanie, zejście krokiem na ląd,
  „No SURFing on X here!”), FLY z menu drużyny (mapa lotu z odwiedzonymi miastami, odlot ptaka i lądowanie)
  i wędki OLD / GOOD / SUPER ROD (animacja wędkowania, „Not even a nibble!”, „Oh! It's a bite!” i walka z rybą).
  Opis: [docs/etapy/ETAP-R42.md](docs/etapy/ETAP-R42.md).

### [0.35.0] - 2026-12-19

#### Dodano
- ETAP R41: ruchy pola z menu drużyny — CUT (drzewo albo trawa przed graczem, liście i nowy blok mapy), STRENGTH
  (tekst z krzykiem, pchanie głazów z kurzem), FLASH (rozjaśnia ciemną jaskinię), DIG (ucieczka z lochu) i TELEPORT
  (z mapy zewnętrznej do ostatniego Centrum Pokémon); bez odznaki „No! A new BADGE is required.”. Dziury w podłodze
  Seafoam Islands: wepchnięty głaz spada piętro niżej, gracz spada przez dziurę z animacją. Opis:
  [docs/etapy/ETAP-R41.md](docs/etapy/ETAP-R41.md).

### [0.34.0] - 2026-12-18

#### Dodano
- ETAP R40: karta trenera w menu START — zdjęcie gracza, imię, pieniądze, czas gry, twarze liderów i zdobyte odznaki;
  przedmiot TOWN MAP z torby — mapa regionu z graczem i migającym kursorem przesuwanym po miejscach (góra / dół,
  z nazwą miejsca), w walce „This isn't the time…”. Opis: [docs/etapy/ETAP-R40.md](docs/etapy/ETAP-R40.md).

### [0.33.0] - 2026-12-18

#### Dodano
- ETAP R39: pozostałe przedmioty — ESCAPE ROPE (gracz obraca się, odlatuje i ląduje przed ostatnim Centrum Pokémon),
  REPEL / SUPER REPEL / MAX REPEL z komunikatem „REPEL's effect wore off.”, X ATTACK / DEFEND / SPEED / SPECIAL,
  X ACCURACY, GUARD SPEC. i DIRE HIT w walce, POKé DOLL (ucieczka z dzikiej walki), POKé FLUTE (budzi śpiące Pokémony
  z melodią; obok Snorlaxa na Route 12 i 16 — gotowe zdarzenie), PP UP, ETHER, MAX ETHER, ELIXER i MAX ELIXER z menu
  ruchów, COIN CASE, EXP. ALL w walce, „You don't have any #MON!” przy leku bez drużyny. Opis:
  [docs/etapy/ETAP-R39.md](docs/etapy/ETAP-R39.md).

#### Zmieniono
- Plan: karta trenera i TOWN MAP z torby to osobny krok R40; dalsze kroki mają numery o jeden wyższe (R41–R66).

### [0.32.0] - 2026-12-17

#### Dodano
- ETAP R38: komputery PC — PC Billa (odkładanie, pobieranie i wypuszczanie Pokémonów, 12 pudełek, zmiana pudełka
  z zapisem gry, STATS z pudełka), PC gracza na przedmioty (w Centrum i w pokoju Reda), PC Oaka z oceną Pokédexu,
  statystyki MEW, kasowanie zapisu z ekranu tytułowego (UP+SELECT+B). Opis:
  [docs/etapy/ETAP-R38.md](docs/etapy/ETAP-R38.md).

#### Bezpieczeństwo
- Plik `.sav` z ponad 20 Pokémonami w pudełku, ponad 50 przedmiotami w PC albo złym numerem pudełka jest odrzucany.

### [0.31.0] - 2026-12-17

#### Dodano
- ETAP R37: Centra Pokémon — siostra leczy drużynę (maszyna z Poké Ballami, melodia jako czas) i zapamiętuje miejsce
  powrotu po porażce, recepcja klubu kablowego odpowiada jak bez kabla, sprzedawca MAGIKARPA i śpiewający JIGGLYPUFF;
  podnoszenie przedmiotów z mapy, ukryte przedmioty i monety, Itemfinder. Opis:
  [docs/etapy/ETAP-R37.md](docs/etapy/ETAP-R37.md).

### [0.30.0] - 2026-12-16

#### Dodano
- ETAP R36: TM i HM z torby — „Booted up a TM!”, menu drużyny z ABLE / NOT ABLE, nauka ruchu (TM znika, HM zostaje);
  kamienie ewolucyjne; nazwy i ceny TM w torbie i w sklepach. Opis:
  [docs/etapy/ETAP-R36.md](docs/etapy/ETAP-R36.md).

### [0.29.0] - 2026-12-16

#### Dodano
- ETAP R35: „Osobne okno” pod ekranem gry — ta sama działająca gra przenosi się do osobnego okna systemowego (ten sam
  proces, bez przerywania gry). Klawiatura, spacja 4×, F1, jakość PAIN / BEST i powiększenie działają tam tak samo;
  powrót etykietką „Wróć do launchera” (w oknie gry albo w miejscu ekranu) lub zamknięciem okna. Opis:
  [docs/etapy/ETAP-R35.md](docs/etapy/ETAP-R35.md).

### [0.28.0] - 2026-12-16

#### Dodano
- ETAP R34: nakładka debugowania (F1 albo pole „Nakładka debugowania (F1)” pod ekranem gry) jak w PyRed — na obrazie
  gry zaznaczone pola zablokowane, drzewa do ścięcia, warpy, tabliczki, postacie i ukryte obiekty, pod ekranem
  legenda i HUD (mapa, pozycja, `wLastMap`, tileset, kafelek pod graczem i przed nim, flagi ruchu, liczniki
  animacji, `hJoyHeld`). Nakładka tylko rysuje — pamięć gry się nie zmienia. Opis:
  [docs/etapy/ETAP-R34.md](docs/etapy/ETAP-R34.md).
- Ustawienia → „Jakość obrazu” PAIN / BEST: PAIN (domyślnie) to szarości Game Boya, BEST koloruje obraz paletą
  Super Game Boya bieżącej mapy (jak `SetPal_Overworld` w pokered i opcja „BEST” w PyRed).

#### Poprawiono
- LOKACJE mają 221 pozycji jak w PyRed: mapa `UndergroundPathRoute7Copy` dostaje swój numer z `MapHeaderPointers`
  (`$4E`) zamiast numeru `UndergroundPathRoute7`.
- Zapis gry przy ponad 1000 plikach w katalogu danych nie nadpisuje istniejącego zapisu: numer liczony jest ze
  wszystkich nazw, a nowy plik powstaje tylko pod wolną nazwą (przegląd v0.27.0).

### [0.27.0] - 2026-12-15

#### Dodano
- ETAP R33: Walkthrough (pozycja w panelu bocznym, okno niemodalne) — 40 kroków fabuły w 12 zwijanych rozdziałach
  jak w PyRed. Krok zalicza się sam, gdy gra ustawi jego flagę zdarzenia albo gracz wejdzie na mapę (miasta także
  z zapisu — `wTownVisitedFlag`); kwadrat przy kroku odhacza go ręcznie, „→ mapa” przenosi na miejsce kroku tym samym
  mechanizmem co kolejka „Następne kroki gry”. Pasek postępu i siatka „contributions” (kolor rozdziału, obrys
  następnego kroku); „od nowa” czyści postęp. Stan w `walkthrough.txt` w katalogu danych (zapis atomowy 0600). Opis:
  [docs/etapy/ETAP-R33.md](docs/etapy/ETAP-R33.md).

#### Zmieniono
- Zapisy (D98): każdy zapis (SAVE w grze, „Zapisz grę”, „Zapisz” edytora w grze na żywo) tworzy nowy plik
  `RustRed-NNNN.sav` — żaden zapis nie nadpisuje poprzedniego; gra startuje z najnowszego. „Wczytaj grę” otwiera okno
  wyboru zapisu: lista plików `.sav` od najnowszego (odznaki, czas gry, stan pliku, kiedy zapisano), podkatalogi,
  „W górę”, „Katalog danych”. Stary `RustRed.sav` jest czytany jako najstarszy zapis.

### [0.26.0] - 2026-12-15

#### Dodano
- ETAP R32: kolejka „Następne kroki gry” (karta między konsolą a LOKACJAMI) — 61 kroków: etapy intro (Tytuł, Menu,
  Oak, Imię, Rywal, Pokój Reda), potem fabuła do Hall of Fame. Klik przenosi na miejsce kroku i ustawia stan po
  wszystkich wcześniejszych krokach (flagi zdarzeń, postacie, skrypty map, odznaki, paczka, starter przy pustej
  drużynie); w działającej grze drużyna i torba zostają. Kliknięty krok od razu przechodzi do „Wykonane” („od nowa”
  czyści listę, stan w `kroki.txt` w katalogu danych). Kroki, których logiki gra jeszcze nie ma, są oznaczone
  „jeszcze nie działa”. Przycisk „Następna interakcja” pod obrazem gry wykonuje pierwszy krok kolejki. Opis:
  [docs/etapy/ETAP-R32.md](docs/etapy/ETAP-R32.md).

### [0.25.0] - 2026-12-15

#### Dodano
- ETAP R31: „Podgląd save'ów” (edytor zapisów, okno niemodalne — gra działa dalej). Dwa źródła: „Gra na żywo”
  (zmiany od razu w uruchomionej grze, gdy gracz stoi na mapie) i „Plik .sav…” (tylko zwykły plik 32 KiB, suma
  kontrolna pokazana). Imię gracza i rywala (do 7 znaków alfabetu gry), pieniądze (0–999999), sześć slotów drużyny;
  „Zastosuj” / „Dodaj do slotu” (gatunek z listy według Pokédexu, poziom, ruchy — listy z wyszukiwarką; statystyki
  jak `CalcStat`, PP z danych ruchów), „Ulecz”, „Usuń”. „Zapisz” zapisuje plik atomowo (0600) z nową sumą kontrolną
  albo — w grze na żywo — zapisuje grę jak „Zapisz grę”; „Wczytaj do gry” sprawdza sumę, gatunki, ruchy, poziomy
  i pozycję na mapie. Opis: [docs/etapy/ETAP-R31.md](docs/etapy/ETAP-R31.md).

### [0.24.0] - 2026-12-12

#### Dodano
- ETAP R30: launcher pamięta ustawienia między uruchomieniami — motyw (jasny/ciemny), język (PL/EN), prędkość
  (1×/2×/4×), powiększenie, tryb PAIN/PORSCHE oraz Szybki tekst, Szybkie walki, przyspieszenie animacji i „A pomija”.
  Plik `ustawienia.txt` (`klucz=wartość`) w katalogu danych użytkownika, zapisywany atomowo (0600) po każdej zmianie;
  uszkodzone albo zmienione wpisy są pomijane (wartości domyślne, komunikat w konsoli). Opis:
  [docs/etapy/ETAP-R30.md](docs/etapy/ETAP-R30.md).

#### Poprawiono
- `RustRed.sav` wczytywany przy starcie jest sprawdzany jak przy „Wczytaj grę”: pola poza zakresem → gra bez
  CONTINUE i komunikat (zła suma kontrolna nadal daje „The file data is destroyed!”, jak na Game Boyu).

### [0.23.0] - 2026-12-12

#### Dodano
- ETAP R29: zapis i wczytanie gry. SAVE z menu START: ekran z imieniem, odznakami, Pokédexem i czasem gry, „Would
  you like to SAVE the game?”, „Now saving...”, „RED saved the game!”, a przy pliku innej gry „The older file will be
  erased to save. Okay?”. Zapis to prawdziwy plik `.sav` (SRAM Game Boya, 32 KiB, układ jak w kartridżu)
  `RustRed.sav` w katalogu danych użytkownika — zapis atomowy, uprawnienia 0600. Po włączeniu konsoli menu główne
  pokazuje CONTINUE z ekranem informacji o zapisie; uszkodzony plik daje „The file data is destroyed!”. Przyciski
  launchera „Zapisz grę” i „Wczytaj grę” (plik sprawdzany: rozmiar, suma kontrolna, zakresy pól). Soft reset
  (A+B+START+SELECT) zachowuje zapis. Klatka w klatkę: dwa nowe golden trace'y (zapis, CONTINUE po soft resecie).
  Opis: [docs/etapy/ETAP-R29.md](docs/etapy/ETAP-R29.md).

#### Poprawiono
- Po wczytaniu zapisu paski połączeń map liczone z danych mapy (w `.sav` z Game Boya są tam adresy ROM-u).

### [0.22.0] - 2026-12-12

#### Dodano
- ETAP R28: AREA w Pokédexie. W menu bocznym Pokédexu AREA pokazuje mapę regionu (Kanto) z gniazdami gatunku
  — miejscami z danych dzikich Pokémonów (trawa i woda), migającymi co 25 klatek — oraz graczem nad bieżącą mapą
  i napisem „<NAZWA>'s NEST”; gatunek bez gniazd dostaje ramkę „AREA UNKNOWN”. A albo B wraca do listy Pokédexu.
  Klatka w klatkę: dwa nowe golden trace'y. Opis: [docs/etapy/ETAP-R28.md](docs/etapy/ETAP-R28.md).

### [0.21.0] - 2026-12-10

#### Dodano
- ETAP R27: sklep i Pokédex z menu START. Sprzedawca w Viridian Mart (po dostarczeniu paczki) otwiera sklep: ramka
  pieniędzy, BUY / SELL / QUIT, lista z cenami, wybór ilości z łączną ceną, YES/NO, „Here you are!”, „You don't
  have enough money.”, „You can't carry any more items.”; sprzedaż za pół ceny, przedmiotów kluczowych i HM nie da się
  sprzedać. `POKéDEX` z menu START: lista gatunków z SEEN/OWN i Poké Ballem przy złapanych, przewijanie (góra/dół,
  lewo/prawo o 7), menu boczne DATA (strona danych), CRY, QUIT; AREA (mapa gniazd) w R28. Oak ocenia Pokédex („#DEX
  completion is: …”). Klatka w klatkę: trzy nowe golden trace'y. Opis: [docs/etapy/ETAP-R27.md](docs/etapy/ETAP-R27.md).

### [0.20.0] - 2026-12-10

#### Dodano
- ETAP R26: paczka, Pokédex, mama — fabuła po walce z rywalem. W Viridian City śpiący starzec zawraca gracza („You
  can't go through here!”), dopóki ten nie ma Pokédexu. W Viridian Mart sprzedawca zatrzymuje gracza przy wejściu,
  prowadzi do lady i daje paczkę dla Oaka. Oak odbiera paczkę, wbiega rywal („Gramps!”), obaj dostają Pokédex
  (znikają ze stołu; w menu START pojawia się POKéDEX — jego ekran w R27), rywal odchodzi, starzec w Viridian się budzi, a rywal czeka
  na Route 22. Mama w domu Reda leczy drużynę (ściemnienie, melodia, „looking great!”). Klatka w klatkę: trzy nowe
  golden trace'y. Opis: [docs/etapy/ETAP-R26.md](docs/etapy/ETAP-R26.md).

#### Poprawiono
- Viridian Mart nie miał tekstów (tabela wskaźników z `dw` zamiast `dw_const`); druga tabela tekstów mapy
  (`<Mapa>_TextPointers2`) działa jak w oryginale.

### [0.19.0] - 2026-12-09

#### Dodano
- ETAP R25: trenerzy na mapie — trener, który zobaczy gracza, pokazuje wykrzyknik, podchodzi, mówi swój tekst
  i zaczyna walkę; można też zagadać do niego (A). Po walce trener mówi tekst końca walki, zostaje zapamiętany jako
  pokonany i przy kolejnej rozmowie odpowiada tekstem „po walce”, bez walki. Działa na 25 mapach, których skrypt to
  same walki z trenerami (Viridian Forest, Route 3, 4, 6, Mt. Moon 1F i inne). W launcherze nowy przycisk
  **„Następny przeciwnik”**: gracz staje przed kolejnym niepokonanym trenerem bieżącej lokacji, a gdy takich nie ma —
  komunikat, bez teleportu poza mapę. Klatka w klatkę: dwa nowe golden trace'y. Opis:
  [docs/etapy/ETAP-R25.md](docs/etapy/ETAP-R25.md).

#### Poprawiono
- Losowość w grze: pętla losowania obrażeń mogła się zawiesić, bo kolejne losowania w tej samej klatce czytały ten sam
  licznik `rDIV` (D89).
- Narzędzie deweloperskie `rustred-golden`: `serde` 1.0.230 (wersja 1.0.229 wycofana z crates.io).

### [0.18.0] - 2026-12-08

#### Dodano
- ETAP R24: walka z trenerem i rywal w laboratorium — po wyzwaniu rywal walczy jak w oryginale: przejście, obrazek
  trenera, „GARY wants to fight!”, „sent out SQUIRTLE!”, AI trenera (wybór ruchu i przedmioty klas), brak ucieczki
  („No! There's no running from a trainer battle!”), Poké Ball odbity („The trainer blocked the BALL!”). Trener
  z kilkoma Pokémonami wypuszcza kolejnego, a przy stylu walki SHIFT gra pyta „Will RED change #MON?”. Po zwycięstwie
  „RED defeated GARY!”, tekst rywala i nagroda; po porażce z rywalem gra toczy się dalej bez „blacked out”, drużyna
  jest leczona, a rywal żegna się i wychodzi z laboratorium. Klatka w klatkę: trzy nowe golden trace'y. Opis:
  [docs/etapy/ETAP-R24.md](docs/etapy/ETAP-R24.md).

#### Zmieniono
- Plan (D88): dawny krok R24 podzielony — R24 walka z trenerem i rywal, R25 trenerzy na mapie i „Następny
  przeciwnik”; dalsze kroki o jeden numer wyżej (R26–R28).

### [0.17.0] - 2026-12-08

#### Dodano
- ETAP R23: torba z menu START — `ITEM` otwiera listę przedmiotów jak w walce, a po wyborze podmenu USE / TOSS:
  mikstury i leki działają poza walką (pasek HP w menu drużyny, „X recovered by N!”), TOSS pyta o ilość (×01…,
  góra/dół z zawijaniem) i „Is it OK to toss X?” (YES wyrzuca, „Threw away X.”), przedmioty kluczowe są „too
  important to toss”. Witaminy podnoszą statystykę („X's HEALTH rose.”), Rare Candy daje poziom z ramką statystyk,
  nauką ruchu i ewolucją, a SOFTBOILED z menu POKéMON leczy innego Pokémona kosztem 1/5 HP użytkownika. Klatka
  w klatkę: trzy nowe golden trace'y. Opis: [docs/etapy/ETAP-R23.md](docs/etapy/ETAP-R23.md).

#### Poprawiono
- Torba w walce: POKé FLUTE nie jest już traktowany jak przedmiot bez użycia, a LIFT KEY i EXP.ALL są; OAK's PARCEL
  pokazuje „This isn't yours to use!”.

### [0.16.0] - 2026-12-06

#### Dodano
- ETAP R22: ekran statusu i menu drużyny z menu START — STATS (w walce i z menu START) pokazuje dwie strony jak
  w oryginale: imię, poziom, pasek HP, status, numer Pokédexu, typy, OT i numer ID, statystyki, odbity obrazek
  z krzykiem, a na drugiej stronie ruchy z PP, doświadczenie i punkty do następnego poziomu; w walce obrazek
  przeciwnika rysuje się od nowa. `POKéMON` z menu START otwiera menu drużyny z podmenu (ruchy pola, STATS, SWITCH,
  CANCEL): SWITCH zamienia kolejność Pokémonów („Move #MON where?”, B anuluje), ruch pola bez odznaki pokazuje „No!
  A new BADGE is required.”. Klatka w klatkę: dwa nowe golden trace'y. Opis:
  [docs/etapy/ETAP-R22.md](docs/etapy/ETAP-R22.md).

#### Zmieniono
- Plan (D86): dawny krok R22 podzielony — R22 ekran statusu i menu drużyny, R23 torba z menu START (leki, witaminy,
  Rare Candy); dalsze kroki o jeden numer wyżej (R24–R27).

### [0.15.0] - 2026-12-06

#### Dodano
- ETAP R21: Poké Ball i łapanie — POKé, GREAT, ULTRA i MASTER BALL w dzikiej walce liczą złapanie wzorem Gen 1
  (losowanie z zakresu kuli, premia za status, HP, catch rate, potrząśnięcia) i pokazują rzut z dymem, znikaniem
  obrazka i potrząsaniem (dźwięki rzutu i „tink”, miganie ULTRA i MASTER BALL); komunikaty „Darn! The #MON broke
  free!”, „Aww! It appeared to be caught!”, „Shoot! It was so close too!” i inne. Po złapaniu „All right! X was
  caught!”, strona Pokédexu przy nowym gatunku, pytanie o przezwisko i ekran wpisywania, Pokémon trafia do drużyny
  albo — przy pełnej — do PC („X was transferred to someone's PC!”), a walka się kończy. Klatka w klatkę: trzy nowe
  golden trace'y. Opis: [docs/etapy/ETAP-R21.md](docs/etapy/ETAP-R21.md).

### [0.14.0] - 2026-12-05

#### Dodano
- ETAP R20: torba w walce — `ITEM` otwiera listę przedmiotów (ilości „×NN”, przedmioty kluczowe bez ilości,
  przewijanie ze strzałką ▼, CANCEL, zamiana i łączenie pozycji klawiszem SELECT), a leki działają jak w oryginale:
  mikstury, napoje i FULL RESTORE z paskiem HP rosnącym w menu drużyny („Use item on which #MON?”, „X recovered by
  N!”), leki na statusy („was cured of poison!” i inne), REVIVE i MAX REVIVE dla omdlałych, „It won't have any
  effect.”; użycie zabiera turę i rusza się przeciwnik. Klatka w klatkę: dwa nowe golden trace'y. Opis:
  [docs/etapy/ETAP-R20.md](docs/etapy/ETAP-R20.md).

#### Zmieniono
- Plan (D84): dawny krok „torba i łapanie” podzielony — R20 torba i leki, R21 Poké Ball i łapanie; ekran statusu
  i menu START to R22, dalsze kroki o jeden numer wyżej (R23–R26).

### [0.13.0] - 2026-12-05

#### Dodano
- ETAP R19: drużyna w walce — `PkMn` otwiera menu drużyny (ikony z animacją zależną od paska HP, paski HP, poziomy,
  „FNT”), podmenu SWITCH / STATS / CANCEL, zmiana Pokémona („X enough! / OK! / good! Come back!”, zmniejszanie
  obrazka, „Go! Y!”) z turą przeciwnika; po omdleniu „Use next #MON?” — YES otwiera „Bring out which #MON?”
  (omdlały: „There's no will to fight!”), NO próbuje ucieczki. Doświadczenie dzielone między Pokémony, które walczyły.
  Klatka w klatkę: trzy nowe golden trace'y. Opis: [docs/etapy/ETAP-R19.md](docs/etapy/ETAP-R19.md).

#### Zmieniono
- Plan (D83): dawny krok „PKMN, ITEM, łapanie” podzielony — R19 drużyna w walce, R20 torba i łapanie, R21 ekran
  statusu i menu drużyny z menu START; dalsze kroki o dwa numery wyżej (R22–R25).

### [0.12.0] - 2026-12-05

#### Dodano
- ETAP R18: przyspieszacze trybu PORSCHE w walce, każdy osobno w Ustawieniach — **Szybkie walki** (tekst w walce bez
  opóźnienia i sam przechodzi dalej po krótkiej pauzie, przejście do walki 2×, pasek HP 4×), **przyspieszenie
  animacji ataków** 1×/2×/4× (domyślnie 4×; wł./wył. animacji w OPTION gry) i **A pomija** przejście do walki,
  animację, ruch paska HP i pauzę po „X used Y!” przy chybionym ruchu. Przyspieszany jest tylko czas — gra liczy te same klatki, więc losowość i pamięć gry są
  jak w trybie PAIN (D82). Przełącznik PAIN | PORSCHE ustawia wszystkie naraz. Opis:
  [docs/etapy/ETAP-R18.md](docs/etapy/ETAP-R18.md).

### [0.11.0] - 2026-12-04

#### Dodano
- ETAP R17: animacje ataków przy włączonych animacjach (OPTION „BATTLE SCENE ON”) — wszystkie efekty specjalne
  oryginału (błyski i palety ekranu, potrząsanie, krople wody, przesuwanie, zsuwanie i drganie obrazka, kule energii,
  spadające liście, falujący ekran i inne) oraz dźwięki ruchów, których czas liczy nowy silnik efektów dźwiękowych
  z danych pokered (także krzyki w walce). Klatka w klatkę: pięć nowych golden trace'ów. Opis:
  [docs/etapy/ETAP-R17.md](docs/etapy/ETAP-R17.md).

#### Zmieniono
- Plan (D81): przyspieszacze PORSCHE w walce to osobny krok R18, dalsze kroki o jeden numer wyżej (R19–R23).

### [0.10.0] - 2026-12-03

#### Dodano
- ETAP R16: nauka ruchu i ewolucja — po awansie nowy ruch z listy gatunku („learned …!”), przy czterech ruchach
  „trying to learn…”, wybór ruchu do zapomnienia („1, 2 and… Poof!”, „forgot …!”) albo rezygnacja („Abandon
  learning…?”, „did not learn…!”); ewolucja po walce („What? … is evolving!”, animacja przemiany, „evolved into …!”,
  nowa nazwa, statystyki, typy i Pokédex), przerwanie przyciskiem B („stopped evolving!”). Klatka w klatkę: trzy nowe
  golden trace'y. Opis: [docs/etapy/ETAP-R16.md](docs/etapy/ETAP-R16.md).

#### Poprawiono
- Awans poziomu w walce trwał o kilka klatek krócej niż na Game Boyu (dźwięk awansu, statystyki ze stopniem 7,
  obliczenia przerwane VBlankiem).

### [0.9.0] - 2026-12-03

#### Dodano
- ETAP R15: Transform i Substitute — Substitute (zastępca za ¼ maksymalnego HP, „It created a SUBSTITUTE!”, „has
  a SUBSTITUTE!”, „Too weak to make a SUBSTITUTE!”, obrażenia w zastępcę „took damage for…”, „SUBSTITUTE broke!”,
  mały sprite zastępcy zamiast obrazka, chowanie i pokazywanie zastępcy przy ruchach i Minimize), Transform (kopia
  gatunku, typów, ruchów z PP 5, statystyk i modyfikatorów celu, obrazek gatunku przeciwnika, „transformed into …!”).
  Klatka w klatkę: dwa nowe golden trace'y. Opis: [docs/etapy/ETAP-R15.md](docs/etapy/ETAP-R15.md).

### [0.8.0] - 2026-12-02

#### Dodano
- ETAP R14: ruchy kopiujące i nieposłuszeństwo — Mirror Move (kopia ostatniego ruchu celu, „The MIRROR MOVE
  failed!”), Metronome (losowy ruch bez Metronome i Struggle), MIMIC (menu ruchów przeciwnika „WHICH TECHNIQUE?”,
  „learned …!”), nieposłuszeństwo Pokémona z innym OT ponad limit odznak („ignored orders!”, „won't obey!” z raną
  w siebie, „turned away!”, „is loafing around.”, „began to nap!”, inny ruch z „instead,”). Klatka w klatkę: dwa nowe
  golden trace'y. Opis: [docs/etapy/ETAP-R14.md](docs/etapy/ETAP-R14.md).

#### Zmieniono
- Plan (D78): Transform i Substitute przeniesione do R15, dalsze kroki o jeden numer wyżej (R16–R22).

### [0.7.0] - 2026-12-02

#### Dodano
- ETAP R13: ruchy wieloturowe — Wrap i inne ruchy wiążące (2–5 ataków, przeciwnik „can't move!”, te same obrażenia
  w kolejnych turach), Thrash i Petal Dance (2–3 tury bez menu, potem dezorientacja), Bide (2–3 tury, „unleashed
  energy!”, podwójne zebrane obrażenia, chybienie przy zerze), Rage (szał do końca walki, „RAGE is building!” i wzrost
  ataku po trafieniu), ruchy dwuturowe (Fly i Dig z nietykalnością, Solar Beam, Skull Bash, Sky Attack, Razor Wind
  z tekstami ładowania, druga tura bez menu), ataki wielokrotne (Double Kick, Twineedle z trucizną, Fury Attack i inne
  2–5 trafień, „Hit the enemy X times!”). Klatka w klatkę: trzy nowe golden trace'y. Opis:
  [docs/etapy/ETAP-R13.md](docs/etapy/ETAP-R13.md).

#### Poprawiono
- Koniec ruchu przeciwnika nie zeruje już `wActionResultOrTookBattleTurn` (jak `ExecuteEnemyMoveDone` w oryginale).
- Zależność pośrednia `pin-project-lite` 0.2.19 zamiast wycofanej z crates.io 0.2.18 (`cargo audit`: yanked).

### [0.6.0] - 2026-12-02

#### Dodano
- ETAP R12: efekty ruchów jednoturowych — Haze, Reflect i Light Screen, Mist, Focus Energy, Recover i Rest (sen na
  2 tury), wysysanie HP (Absorb, Mega Drain, Dream Eater), odrzut (Take Down, Double-Edge, Struggle), Pay Day
  (monety i „picked up ¥” po wygranej), Conversion, Splash, Disable, Hyper Beam z ładowaniem, wzdrygnięcie, Minimize,
  ruchy OHKO, Jump Kick z „kept going and crashed!”, Explosion i Selfdestruct, Teleport/Roar/Whirlwind w dzikiej
  walce; zamiana ruchów klawiszem SELECT w menu ruchów.
- Trucizna poza walką: co 4 kroki zatruty Pokémon traci 1 HP (mignięcie ekranu), może zemdleć na mapie, a cała
  drużyna omdlała kończy się „blacked out!” i powrotem do domu — jak w oryginale.
- Długości dźwięków trafienia (zwykłe, super skuteczne, mało skuteczne) zmierzone w emulatorze. Klatka w klatkę:
  siedem nowych golden trace'ów. Opis: [docs/etapy/ETAP-R12.md](docs/etapy/ETAP-R12.md).

#### Zmieniono
- Substitute przeniesiony do kroku R14 razem z Transform; dawny R13 podzielony na R13 (ruchy wieloturowe) i R14
  (ruchy kopiujące, Substitute, nieposłuszeństwo), dalsze kroki R15–R21 (D75, D76).

### [0.5.0] - 2026-12-01

#### Dodano
- ETAP R11: statusy w walce — sen (z licznikiem tur, „fast asleep”, przebudzenie), zamrożenie, paraliż (pełny
  paraliż 25%, szybkość / 4), oparzenie i trucizna (1/16 HP po ruchu, Toxic z rosnącym licznikiem, atak / 2 przy
  oparzeniu), dezorientacja (2–5 tur, rana w siebie), Leech Seed, wzdrygnięcie, ładowanie po Hyper Beam i blokada
  ruchu; ruchy i efekty uboczne nakładające statusy (SPORE, THUNDER WAVE, TOXIC, CONFUSE RAY, LEECH SEED, efekty
  uboczne oparzenia, zamrożenia, paraliżu, trucizny i dezorientacji, rozmrażanie ogniem); omdlenie od statusu.
  Klatka w klatkę z emulatorem: trzy nowe golden trace'y (7741, 5137 i 5385 klatek). Opis:
  [docs/etapy/ETAP-R11.md](docs/etapy/ETAP-R11.md).

#### Poprawiono
- Nazwy typów od FIRE w ramce TYPE menu ruchów (parser `TypeNames` nie rozwijał `REPT`).
- `GetCurrentMove` zapisuje `wNameListIndex` jak w oryginale; animacja `STATUS_AFFECTED_ANIM` ma właściwy numer.

#### Zmieniono
- Plan: dawny krok R12 podzielony na R12 (efekty jednoturowe i trucizna poza walką) i R13 (ruchy wieloturowe
  i kopiujące); dalsze kroki R14–R20 (D74).

### [0.4.2] - 2026-12-01

Wydanie bezpieczeństwa łańcucha dostaw; gra działa tak samo jak w v0.4.0.

#### Bezpieczeństwo
- Wydania zawierają SBOM (CycloneDX) programów `rustred` i `rustred-headless`, objęty sumami i atestacją pochodzenia.
- `main` przyjmuje tylko commity z zielonym CI (wymagane kontrole w rulesecie); zmiany przechodzą CI na gałęzi
  `zmiany/…` przed przesunięciem `main`.
- Cotygodniowy audyt zależności (`cargo-deny`, `cargo-audit`) także bez nowych commitów.
- Model zagrożeń uzupełniony o tabelę STRIDE.

### [0.4.1] - 2026-12-01

Wydanie porządkujące sposób wydawania; gra działa tak samo jak w v0.4.0.

#### Zmieniono
- Nowa procedura wydań ([docs/WYDANIE.md](docs/WYDANIE.md), D71): rekomendacja wydania po każdym etapie, jedna zgoda
  na całe wydanie, zamrożony zakres od commita wersji do publikacji, pilnowanie CI po każdym pushu.
- Workflow wydań: budowanie paczek bez prawa zapisu do repozytorium, publikacja paczek, `SHA256SUMS` i atestacji
  w osobnym jobie; ręczna próba na sucho (budowanie, testy, archiwa i sumy bez publikacji) przed każdym wydaniem.
- CI: limity czasu dla wszystkich jobów (zawieszony job kończy się błędem zamiast czekać godzinami).
- Numeracja kroków planu wyłącznie R1, R2, … R(n), bez liter i podnumerów.

### [0.4.0] - 2026-12-01

#### Dodano
- ETAP R10: przegrana walka — omdlenie Pokémona gracza (obrazek zsuwa się, krzyk, „fainted!”), „is out of useable
  POKéMON! … blacked out!”, ściemnienie, połowa pieniędzy, leczenie drużyny i powrót do Pallet Town albo ostatniego
  Pokémon Center; alarm niskiego HP; klatka w klatkę z emulatorem (golden trace 3577 klatek). Opis:
  [docs/etapy/ETAP-R10.md](docs/etapy/ETAP-R10.md).
- ETAP R9a: dzikie walki — spotkanie w trawie (częstość i sloty z pokered), przejście z błyskami, wsunięcie
  sylwetek, „Wild X appeared!”, wypuszczenie Pokémona z animacją Poké Balla, HUD z paskami HP, menu walki
  FIGHT/PkMn/ITEM/RUN, ucieczka „Got away safely!” i powrót na mapę — klatka w klatkę z emulatorem (golden trace 1503
  klatek). Drużyna, torba i łapanie — kolejne kroki (R15).
- W launcherze przyciski **Dzika walka** (#16: walka z losowym Pokémonem bieżącej mapy) i **Następny dziki** (#18:
  kolejne pole trawy na mapie). Opis: [docs/etapy/ETAP-R9a.md](docs/etapy/ETAP-R9a.md).
- ETAP R9m: czasy pojawiania się obrazków i krzyków w walce dla wszystkich 151 gatunków zmierzone w emulatorze —
  każdy dziki Pokémon pojawia się i krzyczy tak długo jak na Game Boyu.
- ETAP R9b1: FIGHT działa — wybór ruchu (ramka TYPE/PP), ruch dzikiego Pokémona, kolejność, obrażenia Gen 1 z
  trafieniem krytycznym, celnością i typami, „X used Y!”, animowany pasek HP, efekty zmiany statystyk (np. TAIL WHIP),
  mrugnięcie i potrząsanie ekranem przy wyłączonych animacjach, omdlenie przeciwnika, doświadczenie z awansem
  i powrót na mapę — klatka w klatkę z emulatorem (golden trace 2977 klatek). Statusy, pozostałe efekty ruchów, nauka
  ruchu i ewolucja — kolejne kroki (R11–R13). Opis: [docs/etapy/ETAP-R9b1.md](docs/etapy/ETAP-R9b1.md).

#### Zmieniono
- CI i budowanie paczki macOS na runnerze Intel (`macos-15-intel`) — pula arm64 GitHuba (`macos-latest`) nie
  przydzielała maszyn; paczka macOS nadal uniwersalna (x86_64 + arm64).

#### Bezpieczeństwo
- `sha2` 0.11.2 (wersja wycofana z crates.io) zastąpione przez 0.11.3 — sprawdzanie sum SHA-256 przy „Pobierz dane
  gry”.

### [0.3.0] - 2026-11-29

#### Dodano
- Przycisk **„Pobierz dane gry”** (gdy brakuje danych): jedno pobranie archiwum pret/pokered z github.com przez HTTPS,
  sprawdzenie SHA-256 każdego pliku i zapis w katalogu danych (`~/Library/Application Support/RustRed` na macOS,
  `%APPDATA%\RustRed` na Windows, `~/.local/share/RustRed` na Linuksie); po pobraniu gra startuje sama.

#### Zmieniono
- Gra działa na samym klonie pret/pokered — budowanie pokered (`make red`, `pokered.sym`) nie jest już potrzebne;
  wcześniej bez niego brakowało części tekstów (np. „Do you want to give a nickname…”).
- Dane gry są szukane najpierw w katalogu danych; skrypty `scripts/pobierz-pokered.*` domyślnie zapisują tam.

#### Bezpieczeństwo
- Sieć tylko na wyraźne kliknięcie, jeden adres bez przekierowań; archiwum traktowane jako niezaufane (lista SHA-256,
  blokada `..`, ścieżek bezwzględnych i dowiązań, limity rozmiaru, instalacja po sprawdzeniu całości). Opis: D61,
  SECURITY.md, model zagrożeń.

### [0.2.1] - 2026-11-29

#### Poprawiono
- Bez danych pret/pokered (np. program rozpakowany w Pobranych) okno pokazywało status „Działa” i „kliknij »Odpal
  grę«”, a błąd był tylko w konsoli pod obrazem; teraz status „Brak danych” i w polu gry informacja, jak pobrać dane
  (`scripts/pobierz-pokered.sh`) albo ustawić `POKERED_DIR`.
- Nieaktualny komunikat o etapie R7a w konsoli gry.

### [0.2.0] - 2026-11-29

#### Dodano
- ETAP R8b: wybór startera w laboratorium — strona Pokédexu (obrazek, krzyk, wzrost, waga, opis), menu YES/NO,
  przezwisko na ekranie wpisywania z ikoną Pokémona, CHARMANDER w drużynie ze statystykami, doświadczeniem i ruchami
  jak w oryginale; rywal bierze swojego startera, wyzywa gracza i podchodzi (walka w R10). Golden trace'y 10920
  i 10428 klatek od włączenia konsoli zgodne z emulatorem. Opis: [docs/etapy/ETAP-R8b.md](docs/etapy/ETAP-R8b.md).
- ETAP R8a: Oak zatrzymuje gracza na trawie na północy Pallet Town („Hey! Wait!”, dymek „!”), podchodzi i prowadzi go
  do laboratorium; w laboratorium rywal i mowa Oaka o wyborze Pokémona — klatka w klatkę z emulatorem (golden trace
  8682 klatek od włączenia konsoli). Opis: [docs/etapy/ETAP-R8a.md](docs/etapy/ETAP-R8a.md).
- Animacja wody i kwiatów na mapach.
- ETAP R7b: po NEW GAME przemowa profesora Oaka 1:1 z asm — Oak, Nidorino wsuwany z prawej, Red, rywal, krzyk Nidoriny,
  wybór imion z listy (RED/ASH/JACK, BLUE/GARY/JOHN) albo ekran wpisywania imienia (alfabet, SELECT, B, ED, START),
  zmniejszenie Reda i wejście do pokoju Reda; golden trace'y od włączenia konsoli (4482 i 4948 klatek, z całym VRAM)
  zgodne z emulatorem. Opis: [docs/etapy/ETAP-R7b.md](docs/etapy/ETAP-R7b.md).
- `rustred-headless intro --skrypt X.wej`: obraz po N klatkach z przyciskami ze skryptu golden trace'u.

#### Poprawiono
- Grafika tilesetu w VRAM jak w ROM-ie ($600 bajtów, przycinanie z `Makefile`), pełne `ClearVariablesOnEnterMap`,
  `CopyVideoDataDouble` wyłącza transfer tła na czas kopii.

### [0.1.1] - 2026-11-28

#### Poprawiono
- Program znajduje dane pret/pokered także obok pliku programu i w katalogach nad nim (wcześniej tylko w bieżącym
  katalogu — uruchomiony z Findera albo z wydania nie widział danych); komunikat w konsoli mówi, gdzie szukał.

#### Dodano
- Ikona aplikacji (okno, Dock): konsola z panelu bocznego na zaokrąglonym kwadracie; opcjonalne lokalne logo
  `assets-lokalne/logo.png` (poza repozytorium) w panelu, w „O projekcie” i jako ikona.
- Paczki wydania zawierają katalog `scripts/` ze skryptem pobierającym dane gry.

### [0.1.0] - 2026-11-28

#### Bezpieczeństwo
- Przegląd przed publikacją: zapis PNG w `rustred-headless` atomowo z uprawnieniami 0600, wyjątek `cargo audit` zgodny
  z `deny.toml`, obrazy w repozytorium bez metadanych (EXIF/ICC/C2PA), historia od nowa (jeden commit).

#### Dodano
- Skrypt `scripts/pobierz-pokered.sh` (i `.ps1` dla Windows): pobiera pret/pokered na przypiętym commicie `3c81434`;
  launcher wskazuje go, gdy brakuje danych gry. Zrzuty okna w `assets/`.
- ETAP R7a: gra od włączenia konsoli 1:1 z asm — ekran copyright, logo Game Freak ze spadającą gwiazdą, walka Nidorino
  z Gengarem, ekran tytułowy (odbicie logo, wjazd wersji, kolejne Pokémony, krzyk) i menu główne (NEW GAME / OPTION);
  „Odpal grę” startuje od ekranu copyright, soft reset wraca do tytułu. Golden trace'y od włączenia konsoli (1496
  i 1810 klatek, z całym VRAM i OAM) zgodne z emulatorem. Opis: [docs/etapy/ETAP-R7a.md](docs/etapy/ETAP-R7a.md).
- ETAP R6: NPC 1:1 z asm — wczytanie z `object_event`, losowe kroki i obroty, limit oddalenia z błędami oryginału,
  obiekty przełączane (Oak ukryty na starcie), rozmowa z obrotem NPC do gracza; golden trace rozmowy z mamą
  (1615 klatek) i NPC we wszystkich dotychczasowych trace'ach zgodne z emulatorem. Opis:
  [docs/etapy/ETAP-R6.md](docs/etapy/ETAP-R6.md).
- ETAP R5: silnik tekstu 1:1 z asm (ramki, `PlaceString`, `TextCommandProcessor`, `PrintLetterDelay` z TEXT SPEED,
  migające ▼), tabliczki, regały i ukryte teksty, menu START (`HandleMenuInput`) i ekran OPTION; golden trace'y menu
  START (419 klatek), tekst w pokoju Reda (613) i tabliczka w Pallet Town (688) zgodne z emulatorem.
- ETAP R5: przełącznik **PAIN | PORSCHE** (domyślnie PORSCHE) w oknie głównym pod opisem, #24 Szybki tekst w Ustawieniach; komunikaty silnika
  w konsoli. Opis: [docs/etapy/ETAP-R5.md](docs/etapy/ETAP-R5.md).
- ETAP W: wygląd launchera jak PyRed [Hardware] / Strings Finder — panel boczny 300 px z falami, logo konsoli i kartą
  stanu gry (mapa, pozycja, `wLastMap`), karty z cieniem, akcent `#ed458c`, tryb jasny (domyślny) i ciemny, PL/EN
  w prawym górnym rogu, fonty systemowe SF Pro / SF Mono, osobne okna Ustawień i „O projekcie”. Opis:
  [docs/etapy/ETAP-W.md](docs/etapy/ETAP-W.md).
- Tryb zrzutów okna (funkcja Cargo `zrzuty`, tylko dev) do porównań ze wzorcami w `docs/design/`.
- ETAP W0: specyfikacja wyglądu launchera ([docs/DESIGN_SPEC.md](docs/DESIGN_SPEC.md)) — paleta, wymiary,
  typografia i kontrolki 1:1 ze Strings Finder v1.0.3 i MacPeach v1.0.1; wzorce graficzne w
  [docs/design/](docs/design/README.md); plan przebudowy wyglądu (etap W) w [docs/PLAN.md](docs/PLAN.md).
- ETAP R4: warpy i przejścia między mapami 1:1 z asm — schody, drzwi z krokiem wyjścia (`PlayerStepOutFromDoor`),
  wyjścia `LAST_MAP`, ściemnienie, pół sekundy bez wejścia po warpie, połączenia map (`CheckMapConnections`),
  `EnterMap`, `LoadMapData`, `LoadMapHeader`, `LoadTilesetHeader`; golden trace'y dom Reda (834 klatki) i Pallet Town ↔
  Route 1 (412 klatek) zgodne z emulatorem.
- ETAP R4: LOKACJE w launcherze — 220 miejsc z grafu warpów, wyszukiwarka, teleport. Opis:
  [docs/etapy/ETAP-R4.md](docs/etapy/ETAP-R4.md).
- ETAP R3: chodzenie po mapie 1:1 z asm — `OverworldLoop` (dwie klatki na iterację, obrót o 180° w miejscu, chodzenie
  w miejscu przy ścianie), `JoypadOverworld` z symulowanymi przyciskami, `CollisionCheckOnLand`, `CheckTilePassable`,
  pary kafelków, `HandleLedges` i skok (`_HandleMidJump`), `AdvancePlayerSprite` z przewijaniem i przerysowaniem wiersza
  lub kolumny w VBlank, `UpdatePlayerSprite` (animacja, trawa zasłaniająca nogi), `DetectCollisionBetweenSprites`,
  pełny `PrepareOAMData`, OAM DMA, paski sąsiednich map w `LoadTileBlockMap`.
- ETAP R3: obraz LCD — tło z przewinięciem i sprite'y (odbicia, palety, priorytet trawy, 10 sprite'ów na linię).
- ETAP R3: launcher `rustred` (okno `eframe`/`egui`) — gra w osobnym wątku w tempie 59,7275 kl./s, sterowanie z klawiatury,
  Odpal grę, Zatrzymaj grę, Pauza / Graj dalej, Ustawienia (prędkość, powiększenie 3×, tryb ciemny, PL/EN), konsola,
  O projekcie; trzymana spacja = 4×. Start w pokoju Reda.
- ETAP R3: golden trace'y — narzędzie deweloperskie `rustred-golden` (emulator `boytacean`, ROM sprawdzany SHA-1 z
  `roms.sha1`) i testy porównujące port z emulatorem w każdej klatce: Pallet Town (626 klatek) i Route 1 (494 klatki).
- Opis etapu: [docs/etapy/ETAP-R3.md](docs/etapy/ETAP-R3.md).
- ETAP R2: silnik bez okna — zegar 59,7275 kl./s bez dryfu, model `DelayFrame` (`async`/`.await`), joypad 1:1
  (`ReadJoypad`, `Joypad`, `TrySoftReset`, `JoypadLowSensitivity`), pamięć gry z adresami z `pokered.sym`, palety
  i fade’y (`GBPalNormal`, `LoadGBPal`, `GBFadeOutToBlack` i in.), `Random`, `TrackPlayTime`, widok mapy
  (`LoadTileBlockMap`, `LoadCurrentMapView`) i render tła.
- ETAP R2: wczytywanie danych z pokered — stałe, palety, 223 mapy, 24 tilesety (ok. 40 ms).
- `rustred-headless render` (mapa do PNG) i `rustred-headless pomiar`.
- Opis etapu i pomiary Python vs Rust: [docs/etapy/ETAP-R2.md](docs/etapy/ETAP-R2.md); mapa procedur:
  [docs/asm-do-rust.md](docs/asm-do-rust.md).
- ETAP R1: szkielet repozytorium — workspace Cargo (`rustred-asm`, `rustred-core`, `rustred-launcher`, `rustred-headless`),
  Rust 1.100.0 przypięty w `rust-toolchain.toml`, `Cargo.lock`.
- Dokumentacja: plan przeniesienia z pomiarami PyRed ([docs/PLAN.md](docs/PLAN.md)), decyzje projektowe
  ([docs/DECYZJE.md](docs/DECYZJE.md)), decyzje o przyciskach launchera, w tym tryby PAIN / PORSCHE
  ([docs/DECYZJE-MENU.md](docs/DECYZJE-MENU.md)), opis etapu ([docs/etapy/ETAP-R1.md](docs/etapy/ETAP-R1.md)).
- CI (przygotowane): rustfmt, clippy, testy na Linuksie, macOS i Windows, rustdoc, cargo-deny, cargo-audit, gitleaks,
  CodeQL, OpenSSF Scorecard, Dependabot; workflow wydań z `SHA256SUMS` i atestacją pochodzenia.

#### Zmieniono
- Nazewnictwo: opcja #25 to „Jakość PAIN / BEST” (dawniej OG / BEST); w kodzie i dokumentach nie ma już „turbo” ani „fast”
  jako nazw trybu lub przyspieszaczy. Plan: przełącznik PAIN/PORSCHE w ETAPIE R5, każdy brakujący element launchera
  przypisany do kroku ([docs/PLAN.md](docs/PLAN.md)).
- ETAP R3, względem PyRed: krok trwa 17 klatek (klatka „lag” jak na GB; przy skoku z półki 16), początek skoku trwa
  klatkę dłużej (kopia grafiki cienia w VBlank), sprite'y są o klatkę za stanem gry (OAM DMA), na brzegu mapy widać
  sąsiednią mapę; stuknięcie krótsze niż klatka liczy się raz (PyRed: 3 odczyty).
- `rustred-headless render` rysuje też gracza; `pomiar` mierzy `OverworldLoop` i pełny obraz.
- Względem PyRed zachowanie jak w asm: `TrySoftReset` czeka klatkę (licznik nie wraca do 16),
  `CountDownIgnoreInputBitReset` czyści też `BIT_UNKNOWN_5_1/5_2` i `hJoyHeld/Pressed`, fade’y ustawiają `rOBP1`,
  `DelayFrames(0)` = 256 klatek, losowość z `Random_` zamiast generatora Pythona.

#### Naprawiono
- Długość paska sąsiedniej mapy z ujemnym przesunięciem (makro `connection`: `_len − _src`; np. Route 1 → Viridian City).

#### Bezpieczeństwo
- ETAP R3: parsery tabel (`db`, `coll_tiles`, `SpriteFacingAndAnimationTable`, `connection`) z limitami, arytmetyką
  `checked_*` i testami `proptest`; parsery skryptów wejść i trace'ów bez paniki (limity linii, klatek, kolumn).
- Launcher bez sieci, schowka, otwierania linków i zapisu plików; konsola czyści znaki sterujące (CWE-150).
- `deny.toml`: graf zależności tylko dla platform wydań; wyjątek licencji tylko dla fontów egui; wyjątek advisory
  `chrono` (brak opiekuna) tylko dla narzędzia deweloperskiego. Workflow wydań pakuje jawną listę binarek.
- Model zagrożeń ([docs/bezpieczenstwo/model-zagrozen.md](docs/bezpieczenstwo/model-zagrozen.md)) i `SECURITY.md`.
- `#![forbid(unsafe_code)]` w każdym crate; clippy zabrania `unwrap`, `expect`, `panic` i `print` poza testami,
  w parserach także indeksowania bez sprawdzenia i arytmetyki bez kontroli przepełnień.
- `deny.toml`: tylko crates.io, licencje zgodne z MIT, znane podatności i crate'y niewspierane jako błąd,
  zakaz zależności sieciowych.
- Parser wyrażeń RGBDS bez `eval` (arytmetyka z kontrolą przepełnień, limity długości i głębokości) — zamyka
  znalezisko PY-1 z PyRed (zawieszenie na `9**9**9`).
- Odczyt plików: tylko zwykłe pliki, limit rozmiaru na typ, ścieżki nie wychodzą poza katalog pokered (symlinki, `..`) —
  zamyka PY-2 (zawieszenie na FIFO); testy regresji w `crates/asm/tests/bezpieczenstwo.rs`.
- `.gitignore` chroni przed dodaniem danych Nintendo (pokered, ROM-y, `.sav`, `.sym`), zrzutów ekranu i plików
  z lokalnymi ścieżkami.

## Wersja ENG

### [Unreleased]

### [0.38.0] - 2026-12-19

#### Added
- Stage R44: Professor Oak's aides in the Route 2, 11 and 15 gates (HM05, ITEMFINDER, EXP. ALL after catching 10, 30
  and 50 species; “Uh-oh!” when you have too few), the Pokédex page from the signs in Fuchsia City and from the list in
  Bill's PC, spinning arrow tiles in the Viridian City gym (spinning and the arrow animation), the binoculars in the
  gates (the Route 15 binoculars show ARTICUNO in a pop-up window with its cry), Bill's PC (Cell Separator, the list of
  EEVEE and its evolutions), the museum fossils, the notebook and blackboard in the Viridian City school, and the link
  cable blackboard and TM notebook in the Celadon Mansion roof house. Details (Polish):
  [docs/etapy/ETAP-R44.md](docs/etapy/ETAP-R44.md).

### [0.37.0] - 2026-12-19

#### Added
- Stage R43: in-game trades with NPCs (e.g. ABRA for MR.MIME on Route 2) with the full trade animation — the Pokémon
  in its Poké Ball enters the link cable, travels between the Game Boys and comes back; hidden texts with their own
  logic (gym statues with and without the badge, benches in Pokémon Centers, magazines, the poster in Oak's lab, the
  town map on a house wall, the Indigo Plateau statues), the Celadon Mart elevator (floor list, elevator shake, leaving
  on the chosen floor), the switch in Pokémon Mansion 1F that opens and closes the gates (map blocks replaced during
  the game). Description (Polish): [docs/etapy/ETAP-R43.md](docs/etapy/ETAP-R43.md).

#### Changed
- Plan: Oak's aides, the new Pokédex data screen, spinner tiles and some hidden events are a separate step R44; the
  following steps are numbered one higher (R45–R67).

#### Fixed
- A Pokémon added to the party has zero stat experience even when another Pokémon used to be in that party slot.

### [0.36.0] - 2026-12-19

#### Added
- Stage R42: the bicycle from the bag (getting on and off, riding twice as fast, “No cycling allowed here.” indoors,
  forced cycling on Cycling Road), SURF from the party menu (getting on the water from the shore, surfing, getting off
  by stepping onto land, “No SURFing on X here!”), FLY from the party menu (fly map with visited towns, the bird
  taking off and landing) and the OLD / GOOD / SUPER ROD (fishing animation, “Not even a nibble!”, “Oh! It's a bite!”
  and a battle with the fish). Details (Polish): [docs/etapy/ETAP-R42.md](docs/etapy/ETAP-R42.md).

### [0.35.0] - 2026-12-19

#### Added
- Stage R41: field moves from the party menu — CUT (a tree or grass in front of the player, leaves and a new map
  block), STRENGTH (text with the cry, pushing boulders with dust), FLASH (lights up a dark cave), DIG (escape from
  a dungeon) and TELEPORT (from an outdoor map to the last Pokémon Center); without the badge “No! A new BADGE is
  required.”. Holes in the Seafoam Islands floor: a pushed boulder falls one floor down, the player falls through
  a hole with an animation. Details (Polish): [docs/etapy/ETAP-R41.md](docs/etapy/ETAP-R41.md).

### [0.34.0] - 2026-12-18

#### Added
- Stage R40: the trainer card in the START menu — player photo, name, money, play time, gym leader faces and earned
  badges; the TOWN MAP item from the bag — region map with the player and a blinking cursor moved over the places
  (up / down, with the place name), “This isn't the time…” in battle. Details (Polish):
  [docs/etapy/ETAP-R40.md](docs/etapy/ETAP-R40.md).

### [0.33.0] - 2026-12-18

#### Added
- Stage R39: the remaining items — ESCAPE ROPE (the player spins, flies off and lands in front of the last Pokémon
  Center), REPEL / SUPER REPEL / MAX REPEL with “REPEL's effect wore off.”, X ATTACK / DEFEND / SPEED / SPECIAL,
  X ACCURACY, GUARD SPEC. and DIRE HIT in battle, POKé DOLL (escape from a wild battle), POKé FLUTE (wakes sleeping
  Pokémon with its tune; next to Snorlax on Route 12 and 16 it sets the event), PP UP, ETHER, MAX ETHER, ELIXER and
  MAX ELIXER with the move menu, COIN CASE, EXP. ALL in battle, “You don't have any #MON!” for medicine without
  a party. Details (Polish): [docs/etapy/ETAP-R39.md](docs/etapy/ETAP-R39.md).

#### Changed
- Plan: the trainer card and TOWN MAP from the bag are a separate step R40; later steps move up by one (R41–R66).

### [0.32.0] - 2026-12-17

#### Added
- Stage R38: PCs — Bill's PC (depositing, withdrawing and releasing Pokémon, 12 boxes, changing the box with a game save,
  STATS from a box), the player's PC for items (in Pokémon Centers and in Red's room), Oak's PC with the Pokédex rating,
  MEW's stats, and clearing the save from the title screen (UP+SELECT+B). Details (Polish):
  [docs/etapy/ETAP-R38.md](docs/etapy/ETAP-R38.md).

#### Security
- A `.sav` file with more than 20 Pokémon in a box, more than 50 items in the PC or an invalid box number is rejected.

### [0.31.0] - 2026-12-17

#### Added
- Stage R37: Pokémon Centers — the nurse heals the party (machine with Poké Balls, the jingle as timing only) and sets
  the place you return to after losing, the Cable Club receptionist answers as with no cable plugged in, the MAGIKARP
  salesman and the singing JIGGLYPUFF; picking up items from the map, hidden items and coins, the Itemfinder. Details
  (Polish): [docs/etapy/ETAP-R37.md](docs/etapy/ETAP-R37.md).

### [0.30.0] - 2026-12-16

#### Added
- Stage R36: TMs and HMs from the bag — “Booted up a TM!”, the party menu with ABLE / NOT ABLE, teaching the move (a TM
  is used up, an HM stays); evolution stones; TM names and prices in the bag and in marts. Details (Polish):
  [docs/etapy/ETAP-R36.md](docs/etapy/ETAP-R36.md).

### [0.29.0] - 2026-12-16

#### Added
- Stage R35: “Separate window” under the game screen — the same running game moves to its own system window (same
  process, without interrupting the game). Keyboard, Space 4×, F1, PAIN / BEST quality and zoom work there the same
  way; return with “Back to launcher” (in the game window or in place of the screen) or by closing the window. Details
  (Polish): [docs/etapy/ETAP-R35.md](docs/etapy/ETAP-R35.md).

### [0.28.0] - 2026-12-16

#### Added
- Stage R34: debug overlay (F1 or the “Debug overlay (F1)” checkbox under the game screen) as in PyRed — the game
  image marks blocked tiles, cuttable trees, warps, signs, characters and hidden objects; under the screen a legend
  and a HUD (map, position, `wLastMap`, tileset, tile under and in front of the player, movement flags, animation
  counters, `hJoyHeld`). The overlay only draws — game memory does not change. Details (Polish):
  [docs/etapy/ETAP-R34.md](docs/etapy/ETAP-R34.md).
- Settings → “Image quality” PAIN / BEST: PAIN (default) is Game Boy grey, BEST colours the image with the current
  map's Super Game Boy palette (as `SetPal_Overworld` in pokered and the “BEST” option in PyRed).

#### Fixed
- LOCATIONS has 221 entries as in PyRed: the `UndergroundPathRoute7Copy` map gets its own number from
  `MapHeaderPointers` (`$4E`) instead of `UndergroundPathRoute7`'s.
- Saving with more than 1000 files in the data folder no longer overwrites an existing save: the number is computed
  from all names and the new file is only created under a free name (v0.27.0 review).

### [0.27.0] - 2026-12-15

#### Added
- Stage R33: Walkthrough (sidebar item, non-modal window) — 40 story steps in 12 collapsible chapters as in PyRed. A
  step completes itself when the game sets its event flag or the player enters its map (towns also from a save —
  `wTownVisitedFlag`); the square next to a step ticks it by hand, “→ map” teleports to the step with the same
  mechanism as the “Next game steps” queue. Progress bar and “contributions” grid (chapter colour, next step outlined);
  “reset” clears the progress. State in `walkthrough.txt` in the data folder (atomic write, 0600). Details (Polish):
  [docs/etapy/ETAP-R33.md](docs/etapy/ETAP-R33.md).

#### Changed
- Saves (D98): every save (in-game SAVE, “Save game”, the save viewer's “Save” in live mode) creates a new
  `RustRed-NNNN.sav` file — no save overwrites an earlier one; the game starts from the newest. “Load game” opens a
  save picker: `.sav` files newest first (badges, play time, file state, when saved), subfolders, “Up”, “Data folder”.
  The old `RustRed.sav` is read as the oldest save.

### [0.26.0] - 2026-12-15

#### Added
- Stage R32: the “Next game steps” queue (a card between the console and LOCATIONS) — 61 steps: intro stages (Title,
  Menu, Oak, Name, Rival, Red's room), then the story up to the Hall of Fame. A click moves you to the step and sets
  the state after all earlier steps (event flags, characters, map scripts, badges, the parcel, a starter when the
  party is empty); in a running game the party and bag stay. A clicked step moves to “Done” at once (“reset” clears
  the list, stored in `kroki.txt` in the data folder). Steps the game cannot run yet are labelled “not working yet”.
  The “Next interaction” button under the game screen runs the first step of the queue. Details (Polish):
  [docs/etapy/ETAP-R32.md](docs/etapy/ETAP-R32.md).

### [0.25.0] - 2026-12-15

#### Added
- Stage R31: “Save viewer” (save editor in a non-modal window — the game keeps running). Two sources: “Live game”
  (changes apply to the running game at once, while the player stands on the map) and “.sav file…” (regular 32 KiB
  file only, checksum shown). Player and rival names (up to 7 characters of the game alphabet), money (0–999999), six
  party slots; “Apply” / “Add to slot” (species from a list sorted by Pokédex number, level, moves — searchable
  lists; stats as in `CalcStat`, PP from move data), “Heal”, “Delete”. “Save” writes the file atomically (0600) with
  a fresh checksum or — for the live game — saves the game like “Save game”; “Load into game” validates the checksum,
  species, moves, levels and map position. Details (Polish): [docs/etapy/ETAP-R31.md](docs/etapy/ETAP-R31.md).

### [0.24.0] - 2026-12-12

#### Added
- Stage R30: the launcher remembers its settings between runs — theme (light/dark), language (PL/EN), speed
  (1×/2×/4×), zoom, PAIN/PORSCHE mode and Fast text, Fast battles, animation speed-up and “A skips”. The
  `ustawienia.txt` file (`key=value`) in the user data folder is written atomically (0600) after every change; damaged
  or edited entries are skipped (defaults, a console message). Details (Polish):
  [docs/etapy/ETAP-R30.md](docs/etapy/ETAP-R30.md).

#### Fixed
- `RustRed.sav` loaded at startup is validated like “Load game”: out-of-range fields → no CONTINUE and a message
  (a bad checksum still gives “The file data is destroyed!”, as on a Game Boy).

### [0.23.0] - 2026-12-12

#### Added
- Stage R29: saving and loading the game. SAVE in the START menu: the screen with the name, badges, Pokédex and play
  time, “Would you like to SAVE the game?”, “Now saving...”, “RED saved the game!”, and for another game's file “The
  older file will be erased to save. Okay?”. The save is a real `.sav` file (Game Boy SRAM, 32 KiB, cartridge layout)
  `RustRed.sav` in the user data folder — atomic write, 0600 permissions. After powering on, the main menu shows
  CONTINUE with the save info screen; a corrupted file gives “The file data is destroyed!”. Launcher buttons “Save
  game” and “Load game” (the file is checked: size, checksum, field ranges). A soft reset (A+B+START+SELECT) keeps the
  save. Frame for frame: two new golden traces (save, CONTINUE after a soft reset).
  Details (Polish): [docs/etapy/ETAP-R29.md](docs/etapy/ETAP-R29.md).

#### Fixed
- After loading a save, map connection strips are computed from map data (a Game Boy `.sav` holds ROM addresses there).

### [0.22.0] - 2026-12-12

#### Added
- Stage R28: AREA in the Pokédex. AREA in the Pokédex side menu shows the region map (Kanto) with the species'
  nests — places taken from the wild Pokémon data (grass and water), blinking every 25 frames — plus the player
  above the current map and the “<NAME>'s NEST” caption; a species without nests gets an “AREA UNKNOWN” box. A or B
  goes back to the Pokédex list. Frame by frame: two new golden traces. Details (Polish):
  [docs/etapy/ETAP-R28.md](docs/etapy/ETAP-R28.md).

### [0.21.0] - 2026-12-10

#### Added
- STAGE R27: shops and the Pokédex from the START menu. The Viridian Mart clerk (after the parcel is delivered) opens
  the shop: money box, BUY / SELL / QUIT, a price list, choosing the quantity with the total price, YES/NO, “Here you
  are!”, “You don't have enough money.”, “You can't carry any more items.”; selling for half price, key items and HMs
  can't be sold. `POKéDEX` in the START menu: the species list with SEEN/OWN and a Poké Ball next to caught ones,
  scrolling (up/down, left/right by 7), a side menu with DATA (the data page), CRY, QUIT; AREA (nest map) comes in
  R28. Oak rates your Pokédex (“#DEX completion is: …”). Frame for frame: three new golden traces. Details (Polish):
  [docs/etapy/ETAP-R27.md](docs/etapy/ETAP-R27.md).

### [0.20.0] - 2026-12-10

#### Added
- Stage R26: the parcel, the Pokédex, mom — the story after the rival battle. In Viridian City the sleepy old man
  turns you back (“You can't go through here!”) until you have the Pokédex. In Viridian Mart the clerk stops you at
  the door, walks you to the counter and hands you Oak's parcel. Oak takes the parcel, the rival runs in
  (“Gramps!”), both get a Pokédex (gone from the desk; POKéDEX shows up in the START menu — its screen comes in R27), the rival leaves, the old man in
  Viridian wakes up and the rival waits on Route 22. Mom in Red's house heals your team (fade, jingle, “looking
  great!”). Frame for frame: three new golden traces. Details (Polish):
  [docs/etapy/ETAP-R26.md](docs/etapy/ETAP-R26.md).

#### Fixed
- Viridian Mart had no texts (a pointer table with `dw` instead of `dw_const`); a map's second text table
  (`<Map>_TextPointers2`) works as in the original.

### [0.19.0] - 2026-12-09

#### Added
- STAGE R25: trainers on the map — a trainer who spots you shows an exclamation mark, walks up, says their line and
  starts the battle; you can also talk to them (A). After the battle the trainer says the end-of-battle line, is
  remembered as defeated and, when you talk to them again, answers with the after-battle text without a battle. Works
  on the 25 maps whose script is only trainer battles (Viridian Forest, Route 3, 4, 6, Mt. Moon 1F and more). New
  launcher button **“Next opponent”**: puts you in front of the next undefeated trainer in the current location, and
  when there is none — a message, no teleport off the map. Frame for frame: two new golden traces. Details (Polish):
  [docs/etapy/ETAP-R25.md](docs/etapy/ETAP-R25.md).

#### Fixed
- In-game randomness: the damage roll loop could hang because consecutive rolls in the same frame read the same
  `rDIV` counter (D89).
- Developer tool `rustred-golden`: `serde` 1.0.230 (1.0.229 was yanked from crates.io).

### [0.18.0] - 2026-12-08

#### Added
- STAGE R24: trainer battles and the rival in the lab — after the challenge the rival fights as in the original:
  transition, trainer picture, “GARY wants to fight!”, “sent out SQUIRTLE!”, trainer AI (move choice and class
  items), no running (“No! There's no running from a trainer battle!”), a blocked Poké Ball (“The trainer blocked the
  BALL!”). A trainer with several Pokémon sends out the next one, and with the SHIFT battle style the game asks “Will
  RED change #MON?”. After a win: “RED defeated GARY!”, the rival's text and prize money; after losing to the rival
  the game goes on without “blacked out”, the party is healed and the rival says goodbye and leaves the lab.
  Frame-for-frame: three new golden traces. Details (Polish): [docs/etapy/ETAP-R24.md](docs/etapy/ETAP-R24.md).

#### Changed
- Plan (D88): the former step R24 is split — R24 trainer battles and the rival, R25 trainers on the map and “Next
  opponent”; later steps move up by one (R26–R28).

### [0.17.0] - 2026-12-08

#### Added
- STAGE R23: the bag from the START menu — `ITEM` opens the item list as in battle, and choosing an item shows the
  USE / TOSS submenu: potions and medicine work outside battle (HP bar in the party menu, “X recovered by N!”), TOSS
  asks for a quantity (×01…, up/down with wrap-around) and “Is it OK to toss X?” (YES throws it away, “Threw away
  X.”), key items are “too important to toss”. Vitamins raise a stat (“X's HEALTH rose.”), Rare Candy gives a level
  with the stats box, move learning and evolution, and SOFTBOILED from the POKéMON menu heals another Pokémon at the
  cost of 1/5 of the user's HP. Frame-exact: three new golden traces. Details:
  [docs/etapy/ETAP-R23.md](docs/etapy/ETAP-R23.md).

#### Fixed
- Bag in battle: POKé FLUTE is no longer treated as an unusable item, while LIFT KEY and EXP.ALL are; OAK's PARCEL
  shows “This isn't yours to use!”.

### [0.16.0] - 2026-12-06

#### Added
- STAGE R22: status screen and the party menu from the START menu — STATS (in battle and from the START menu) shows
  both pages as in the original: name, level, HP bar, status, Pokédex number, types, OT and ID number, stats, the
  flipped picture with its cry, and on the second page moves with PP, experience and points to the next level; in
  battle the enemy picture is redrawn afterwards. `POKéMON` in the START menu opens the party menu with a submenu
  (field moves, STATS, SWITCH, CANCEL): SWITCH reorders Pokémon (“Move #MON where?”, B cancels), a field move without
  the badge shows “No! A new BADGE is required.”. Frame-exact: two new golden traces. Details:
  [docs/etapy/ETAP-R22.md](docs/etapy/ETAP-R22.md).

#### Changed
- Plan (D86): the former step R22 is split — R22 status screen and party menu, R23 bag from the START menu
  (medicine, vitamins, Rare Candy); later steps move up by one (R24–R27).

### [0.15.0] - 2026-12-06

#### Added
- STAGE R21: Poké Ball and catching — POKé, GREAT, ULTRA and MASTER BALL in wild battles use the Gen 1 catch formula
  (a roll within the ball's range, status bonus, HP, catch rate, shakes) and show the toss with smoke, the picture
  disappearing and the ball shaking (toss and “tink” sounds, ULTRA and MASTER BALL flashing); messages “Darn! The
  #MON broke free!”, “Aww! It appeared to be caught!”, “Shoot! It was so close too!” and more. After a catch: “All
  right! X was caught!”, a Pokédex page for a new species, the nickname question and naming screen, the Pokémon joins
  the party or — when it is full — the PC (“X was transferred to someone's PC!”), and the battle ends.
  Frame-for-frame: three new golden traces. Details (Polish): [docs/etapy/ETAP-R21.md](docs/etapy/ETAP-R21.md).

### [0.14.0] - 2026-12-05

#### Added
- STAGE R20: the bag in battle — `ITEM` opens the item list (“×NN” quantities, key items without one, scrolling with
  the ▼ arrow, CANCEL, swapping and merging entries with SELECT), and medicine works as in the original: potions,
  drinks and FULL RESTORE with the HP bar filling up in the party menu (“Use item on which #MON?”, “X recovered by
  N!”), status cures (“was cured of poison!” and others), REVIVE and MAX REVIVE for fainted Pokémon, “It won't have
  any effect.”; using an item takes the turn and the enemy moves. Frame by frame: two new golden traces. Details:
  [docs/etapy/ETAP-R20.md](docs/etapy/ETAP-R20.md).

#### Changed
- Plan (D84): the former “bag and catching” step is split — R20 bag and medicine, R21 Poké Ball and catching; the
  status screen and the START menu become R22, later steps move one number up (R23–R26).

### [0.13.0] - 2026-12-05

#### Added
- STAGE R19: the party in battle — `PkMn` opens the party menu (icons animated by HP-bar colour, HP bars, levels,
  “FNT”), the SWITCH / STATS / CANCEL submenu, switching Pokémon (“X enough! / OK! / good! Come back!”, the shrinking
  picture, “Go! Y!”) followed by the enemy's turn; after fainting, “Use next #MON?” — YES opens “Bring out which
  #MON?” (a fainted one: “There's no will to fight!”), NO tries to run. Experience is shared between the Pokémon that
  fought. Frame by frame: three new golden traces. Details: [docs/etapy/ETAP-R19.md](docs/etapy/ETAP-R19.md).

#### Changed
- Plan (D83): the former “PKMN, ITEM, catching” step is split — R19 party in battle, R20 bag and catching, R21 status
  screen and the party menu from the START menu; later steps move two numbers up (R22–R25).

### [0.12.0] - 2026-12-05

#### Added
- Stage R18: PORSCHE battle speed-ups, each toggled separately in Settings — **Quick battles** (battle text without
  letter delay that advances by itself after a short pause, 2× battle transition, 4× HP bar), **attack animation
  speed-up** 1×/2×/4× (4× by default; animations on/off stays in the game's OPTION menu) and **A skips** the battle
  transition, the animation, the HP bar movement and the pause after “X used Y!” when a move misses. Only time is sped up — the game runs the same frames, so
  randomness and game memory are the same as in PAIN mode (D82). The PAIN | PORSCHE switch sets them all at once.
  Details (Polish): [docs/etapy/ETAP-R18.md](docs/etapy/ETAP-R18.md).

### [0.11.0] - 2026-12-04

#### Added
- Stage R17: attack animations with animations enabled (OPTION “BATTLE SCENE ON”) — all of the original's special
  effects (screen flashes and palettes, shaking, water droplets, sliding, slipping and shaking pictures, energy balls,
  falling leaves, wavy screen and more) and move sounds, timed by a new sound-effect engine driven by pokered data
  (also cries in battle). Frame-perfect: five new golden traces. Details (Polish):
  [docs/etapy/ETAP-R17.md](docs/etapy/ETAP-R17.md).

#### Changed
- Plan (D81): PORSCHE battle speed-ups are a separate step R18, later steps shifted by one (R19–R23).

### [0.10.0] - 2026-12-03

#### Added
- Stage R16: learning moves and evolution — after a level-up a new move from the species' list (“learned …!”), with
  four moves “trying to learn…”, picking a move to forget (“1, 2 and… Poof!”, “forgot …!”) or giving up (“Abandon
  learning…?”, “did not learn…!”); evolution after battle (“What? … is evolving!”, the transformation animation,
  “evolved into …!”, new name, stats, types and Pokédex), cancelling with B (“stopped evolving!”). Frame by frame: three
  new golden traces. Details (Polish): [docs/etapy/ETAP-R16.md](docs/etapy/ETAP-R16.md).

#### Fixed
- A level-up in battle took a few frames less than on a Game Boy (level-up sound, stats at stage 7, calculations
  interrupted by VBlank).

### [0.9.0] - 2026-12-03

#### Added
- Stage R15: Transform and Substitute — Substitute (a substitute for ¼ of max HP, “It created a SUBSTITUTE!”, “has
  a SUBSTITUTE!”, “Too weak to make a SUBSTITUTE!”, damage to the substitute “took damage for…”, “SUBSTITUTE
  broke!”, the small substitute sprite instead of the picture, hiding and re-showing the substitute around moves and
  Minimize), Transform (copies the target's species, types, moves with 5 PP, stats and stat modifiers, the opponent's
  species picture, “transformed into …!”). Frame by frame: two new golden traces. Details (Polish):
  [docs/etapy/ETAP-R15.md](docs/etapy/ETAP-R15.md).

### [0.8.0] - 2026-12-02

#### Added
- STAGE R14: copying moves and disobedience — Mirror Move (copies the target's last move, “The MIRROR MOVE
  failed!”), Metronome (random move except Metronome and Struggle), MIMIC (the opponent's move menu “WHICH
  TECHNIQUE?”, “learned …!”), disobedience of a Pokémon with another OT above the badge level cap (“ignored orders!”,
  “won't obey!” with self-damage, “turned away!”, “is loafing around.”, “began to nap!”, another move with
  “instead,”). Frame-perfect: two new golden traces. Details: [docs/etapy/ETAP-R14.md](docs/etapy/ETAP-R14.md).

#### Changed
- Plan (D78): Transform and Substitute moved to R15, later steps shifted by one (R16–R22).

### [0.7.0] - 2026-12-02

#### Added
- Stage R13: multi-turn moves — Wrap and other trapping moves (2–5 attacks, the opponent “can't move!”, the same
  damage on later turns), Thrash and Petal Dance (2–3 turns without the menu, then confusion), Bide (2–3 turns,
  “unleashed energy!”, double the stored damage, a miss at zero), Rage (rage until the end of the battle, “RAGE is
  building!” and an attack boost when hit), two-turn moves (Fly and Dig with invulnerability, Solar Beam, Skull Bash,
  Sky Attack, Razor Wind with charge texts, second turn without the menu), multi-hit attacks (Double Kick, Twineedle
  with poison, Fury Attack and other 2–5 hit moves, “Hit the enemy X times!”). Frame by frame: three new golden
  traces. Details (Polish): [docs/etapy/ETAP-R13.md](docs/etapy/ETAP-R13.md).

#### Fixed
- The end of the opponent's move no longer clears `wActionResultOrTookBattleTurn` (like `ExecuteEnemyMoveDone` in
  the original).
- Transitive dependency `pin-project-lite` 0.2.19 instead of 0.2.18, which was yanked from crates.io (`cargo audit`).

### [0.6.0] - 2026-12-02

#### Added
- STAGE R12: single-turn move effects — Haze, Reflect and Light Screen, Mist, Focus Energy, Recover and Rest (2 turns
  of sleep), HP draining (Absorb, Mega Drain, Dream Eater), recoil (Take Down, Double-Edge, Struggle), Pay Day (coins
  and “picked up ¥” after winning), Conversion, Splash, Disable, Hyper Beam with recharge, flinching, Minimize, OHKO
  moves, Jump Kick with “kept going and crashed!”, Explosion and Selfdestruct, Teleport/Roar/Whirlwind in wild battles;
  swapping moves with SELECT in the move menu.
- Poison outside battle: every 4 steps a poisoned Pokémon loses 1 HP (screen flash), can faint on the map, and a
  fully fainted party ends with “blacked out!” and returning home — as in the original.
- Hit sound lengths (normal, super effective, not very effective) measured in the emulator. Frame by frame: seven new
  golden traces. Details (Polish): [docs/etapy/ETAP-R12.md](docs/etapy/ETAP-R12.md).

#### Changed
- Substitute moved to step R14 together with Transform; former R13 split into R13 (multi-turn moves) and R14
  (copying moves, Substitute, disobedience), further steps R15–R21 (D75, D76).

### [0.5.0] - 2026-12-01

#### Added
- Stage R11: status conditions in battle — sleep (turn counter, “fast asleep”, waking up), freeze, paralysis (25%
  full paralysis, speed / 4), burn and poison (1/16 HP after a move, Toxic with a growing counter, attack / 2 when
  burned), confusion (2–5 turns, hurting itself), Leech Seed, flinching, recharging after Hyper Beam and disabled
  moves; moves and side effects that inflict them (SPORE, THUNDER WAVE, TOXIC, CONFUSE RAY, LEECH SEED, burn, freeze,
  paralysis, poison and confusion side effects, thawing with fire moves); fainting from a status. Frame-by-frame with
  an emulator: three new golden traces (7741, 5137 and 5385 frames). Details (Polish):
  [docs/etapy/ETAP-R11.md](docs/etapy/ETAP-R11.md).

#### Fixed
- Type names from FIRE onwards in the TYPE box of the move menu (the `TypeNames` parser did not expand `REPT`).
- `GetCurrentMove` writes `wNameListIndex` as in the original; `STATUS_AFFECTED_ANIM` has the right number.

#### Changed
- Plan: the former step R12 is split into R12 (single-turn move effects and poison outside battle) and R13
  (multi-turn and copying moves); later steps are R14–R20 (D74).

### [0.4.2] - 2026-12-01

A supply-chain security release; the game works exactly as in v0.4.0.

#### Security
- Releases include an SBOM (CycloneDX) for `rustred` and `rustred-headless`, covered by the checksums and the provenance
  attestation.
- `main` only accepts commits with green CI (required checks in the ruleset); changes pass CI on a `zmiany/…` branch
  before `main` is moved.
- A weekly dependency audit (`cargo-deny`, `cargo-audit`) also when there are no new commits.
- The threat model now has a STRIDE table.

### [0.4.1] - 2026-12-01

A release that tidies up how releases are made; the game works exactly as in v0.4.0.

#### Changed
- New release procedure ([docs/WYDANIE.md](docs/WYDANIE.md), D71, in Polish): a release recommendation after every
  stage, one approval for the whole release, a frozen scope from the version commit until publication, CI watched
  after every push.
- Release workflow: packages are built without write access to the repository; packages, `SHA256SUMS` and the
  attestation are published by a separate job; a manual dry run (build, tests, archives and checksums without
  publishing) before every release.
- CI: time limits for all jobs (a stuck job fails instead of waiting for hours).
- Plan steps are numbered only R1, R2, … R(n), without letters or sub-numbers.

### [0.4.0] - 2026-12-01

#### Added
- Stage R10: losing a battle — the player's Pokémon fainting (the picture slides down, cry, “fainted!”), “is out of
  useable POKéMON! … blacked out!”, fade to black, half the money, healing the party and returning to Pallet Town or
  the last Pokémon Center; the low-HP alarm; frame for frame with the emulator (3577-frame golden trace). Details:
  [docs/etapy/ETAP-R10.md](docs/etapy/ETAP-R10.md).
- Stage R9a: wild battles — grass encounters (rates and slots from pokered), flashing transition, sliding
  silhouettes, “Wild X appeared!”, sending out the Pokémon with the Poké Ball animation, HUD with HP bars, the
  FIGHT/PkMn/ITEM/RUN battle menu, “Got away safely!” and the return to the map — frame for frame with the emulator
  (1503-frame golden trace). Party, bag and catching come next (R15).
- Launcher buttons **Wild battle** (#16: battle a random Pokémon of the current map) and **Next wild** (#18: next
  grass tile on the map). Details: [docs/etapy/ETAP-R9a.md](docs/etapy/ETAP-R9a.md).
- Stage R9m: battle timings of pictures and cries for all 151 species measured in the emulator — every wild
  Pokémon appears and cries for as long as on the Game Boy.
- Stage R9b1: FIGHT works — move selection (TYPE/PP box), the wild Pokémon's move, turn order, Gen 1 damage with
  critical hits, accuracy and types, “X used Y!”, the animated HP bar, stat-changing effects (e.g. TAIL WHIP), blinking
  and screen shaking with animations off, the enemy fainting, experience with level-ups and the return to the map —
  frame for frame with the emulator (2977-frame golden trace). Status conditions, other move effects, learning moves
  and evolution come next (R11–R13). Details: [docs/etapy/ETAP-R9b1.md](docs/etapy/ETAP-R9b1.md).

#### Changed
- CI and the macOS package build run on an Intel runner (`macos-15-intel`) — GitHub's arm64 pool (`macos-latest`)
  was not assigning machines; the macOS package is still universal (x86_64 + arm64).

#### Security
- `sha2` 0.11.2 (a version yanked from crates.io) replaced with 0.11.3 — SHA-256 checks in “Download game data”.

### [0.3.0] - 2026-11-29

#### Added
- A **“Download game data”** button (when the data is missing): a single HTTPS download of the pret/pokered archive from
  github.com, a SHA-256 check of every file and storage in the data directory (`~/Library/Application Support/RustRed`
  on macOS, `%APPDATA%\RustRed` on Windows, `~/.local/share/RustRed` on Linux); after the download the game starts by
  itself.

#### Changed
- The game runs on a plain pret/pokered clone — building pokered (`make red`, `pokered.sym`) is no longer needed; before,
  some texts were missing without it (e.g. “Do you want to give a nickname…”).
- The game data is looked up in the data directory first; the `scripts/pobierz-pokered.*` scripts write there by default.

#### Security
- Network only on an explicit click, a single address with no redirects; the archive is treated as untrusted (SHA-256
  list, `..`, absolute paths and links blocked, size limits, installed only after the whole set is verified). See D61,
  SECURITY.md, the threat model.

### [0.2.1] - 2026-11-29

#### Fixed
- Without the pret/pokered data (e.g. the program unpacked in Downloads) the window showed the status “Running” and
  “click “Run game””, and the error was only in the console below the picture; now the status is “No game data” and
  the game area explains how to fetch the data (`scripts/pobierz-pokered.sh`) or set `POKERED_DIR`.
- An outdated message about stage R7a in the game console.

### [0.2.0] - 2026-11-29

#### Added
- Stage R8b: choosing a starter in the lab — the Pokédex page (picture, cry, height, weight, description), YES/NO
  menu, nickname on the naming screen with the Pokémon icon, CHARMANDER in the party with stats, experience and moves
  as in the original; the rival takes their starter, challenges the player and walks up (battle in R10). Golden traces
  of 10920 and 10428 frames from power-on match the emulator.
- Stage R8a: Oak stops the player in the grass north of Pallet Town (“Hey! Wait!”, “!” bubble), walks up and leads
  them to the lab; in the lab the rival and Oak's speech about choosing a Pokémon — frame for frame with the emulator
  (golden trace of 8682 frames from power-on).
- Water and flower animation on maps.
- Stage R7b: after NEW GAME, Professor Oak's speech 1:1 with the asm — Oak, Nidorino sliding in from the right, Red, the
  rival, Nidorina's cry, picking names from the list (RED/ASH/JACK, BLUE/GARY/JOHN) or the naming screen (alphabet,
  SELECT, B, ED, START), Red shrinking and entering Red's room; golden traces from power-on (4482 and 4948 frames, with
  all VRAM) match the emulator.
- `rustred-headless intro --skrypt X.wej`: the picture after N frames with buttons from a golden-trace script.

#### Fixed
- Tileset graphics in VRAM as in the ROM ($600 bytes, trimming from the `Makefile`), full `ClearVariablesOnEnterMap`,
  `CopyVideoDataDouble` disables the background transfer while copying.

### [0.1.1] - 2026-11-28

#### Fixed
- The program also finds the pret/pokered data next to the executable and in the directories above it (before, only
  in the current directory — started from Finder or from a release it did not see the data); the console says where
  it looked.

#### Added
- Application icon (window, Dock): the sidebar console on a rounded square; optional local logo
  `assets-lokalne/logo.png` (outside the repository) in the sidebar, in “About” and as the icon.
- Release packages include the `scripts/` directory with the game-data download script.

### [0.1.0] - 2026-11-28

#### Security
- Pre-publication review: `rustred-headless` writes PNG files atomically with 0600 permissions, `cargo audit` exception
  matching `deny.toml`, images in the repository without metadata (EXIF/ICC/C2PA), history started anew (one commit).

#### Added
- `scripts/pobierz-pokered.sh` (and `.ps1` for Windows): downloads pret/pokered at the pinned commit `3c81434`; the
  launcher points to it when the game data is missing. Window screenshots in `assets/`.
- Stage R7a: the game from power-on, ported 1:1 from asm — copyright screen, Game Freak logo with the shooting star,
  Nidorino vs Gengar fight, title screen (logo bounce, version slide-in, rotating Pokémon, cry) and the main menu
  (NEW GAME / OPTION); “Run game” starts at the copyright screen, soft reset returns to the title. Golden traces from
  power-on (1496 and 1810 frames, including all VRAM and OAM) match the emulator. Details (Polish):
  [docs/etapy/ETAP-R7a.md](docs/etapy/ETAP-R7a.md).
- Stage R6: NPCs ported 1:1 from asm — loading from `object_event`, random steps and turns, the original's buggy
  wander limit, toggleable objects (Oak hidden at the start), talking with the NPC turning to the player; a golden trace
  of talking to Mom (1615 frames) and NPCs in all earlier traces match the emulator. Details (Polish):
  [docs/etapy/ETAP-R6.md](docs/etapy/ETAP-R6.md).
- Stage R5: text engine ported 1:1 from asm (boxes, `PlaceString`, `TextCommandProcessor`, `PrintLetterDelay` with TEXT
  SPEED, blinking ▼), signs, bookshelves and hidden texts, the START menu (`HandleMenuInput`) and the OPTION screen;
  golden traces of the START menu (419 frames), text in Red's room (613) and a Pallet Town sign (688) match the emulator.
- Stage R5: **PAIN | PORSCHE** switch in the main window under the description (PORSCHE by default), #24 Instant text in Settings; engine messages in the
  console. Details (Polish): [docs/etapy/ETAP-R5.md](docs/etapy/ETAP-R5.md).
- Stage W: launcher styled like PyRed [Hardware] / Strings Finder — 300 px sidebar with waves, console logo and a
  game-state card (map, position, `wLastMap`), shadowed cards, `#ed458c` accent, light (default) and dark mode, PL/EN in
  the top-right corner, SF Pro / SF Mono system fonts, separate Settings and About windows. Details:
  [docs/etapy/ETAP-W.md](docs/etapy/ETAP-W.md).
- Window screenshot mode (Cargo feature `zrzuty`, development only) for comparison with `docs/design/`.
- Stage W0: launcher appearance specification ([docs/DESIGN_SPEC.md](docs/DESIGN_SPEC.md)) — palette, sizes,
  typography and controls 1:1 with Strings Finder v1.0.3 and MacPeach v1.0.1; reference screenshots in
  [docs/design/](docs/design/README.md); appearance rebuild plan (stage W) in [docs/PLAN.md](docs/PLAN.md).
- Stage R4: warps and map transitions ported 1:1 from asm — stairs, doors with the step-out (`PlayerStepOutFromDoor`),
  `LAST_MAP` exits, fade, half a second of ignored input after a warp, map connections (`CheckMapConnections`),
  `EnterMap`, `LoadMapData`, `LoadMapHeader`, `LoadTilesetHeader`; golden traces of Red's house (834 frames) and
  Pallet Town ↔ Route 1 (412 frames) match the emulator.
- Stage R4: LOCATIONS in the launcher — 220 places from the warp graph, search, teleport.
- Stage R3: walking around the map ported 1:1 from asm — `OverworldLoop` (two frames per iteration, 180° turn in place,
  walking in place against a wall), `JoypadOverworld` with simulated buttons, `CollisionCheckOnLand`, `CheckTilePassable`,
  tile pairs, `HandleLedges` and the jump (`_HandleMidJump`), `AdvancePlayerSprite` with scrolling and row/column redraw
  in VBlank, `UpdatePlayerSprite` (animation, grass covering the legs), `DetectCollisionBetweenSprites`, full
  `PrepareOAMData`, OAM DMA, neighbouring map strips in `LoadTileBlockMap`.
- Stage R3: LCD image — scrolled background and sprites (flips, palettes, grass priority, 10 sprites per line).
- Stage R3: the `rustred` launcher (`eframe`/`egui` window) — the game in its own thread at 59.7275 fps, keyboard
  controls, Run game, Stop game, Pause / Continue, Settings (speed, 3× zoom, dark mode, PL/EN), console, About; holding
  Space = 4×. Starts in Red's room.
- Stage R3: golden traces — the `rustred-golden` developer tool (`boytacean` emulator, ROM checked against the SHA-1 in
  `roms.sha1`) and tests comparing the port with the emulator in every frame: Pallet Town (626 frames) and Route 1
  (494 frames).
- Stage R2: windowless engine — drift-free 59.7275 fps clock, `DelayFrame` model (`async`/`.await`), 1:1 joypad
  (`ReadJoypad`, `Joypad`, `TrySoftReset`, `JoypadLowSensitivity`), game memory with `pokered.sym` addresses,
  palettes and fades, `Random`, `TrackPlayTime`, map view (`LoadTileBlockMap`, `LoadCurrentMapView`) and background
  rendering.
- Stage R2: loading pokered data — constants, palettes, 223 maps, 24 tilesets (about 40 ms).
- `rustred-headless render` (map to PNG) and `rustred-headless pomiar` (measurements).
- Stage R1: repository skeleton — Cargo workspace (`rustred-asm`, `rustred-core`, `rustred-launcher`, `rustred-headless`),
  Rust 1.100.0 pinned in `rust-toolchain.toml`, `Cargo.lock`.
- Documentation (Polish): porting plan with PyRed measurements, design decisions, launcher button decisions including
  the PAIN / PORSCHE modes, stage description.
- CI (prepared): rustfmt, clippy, tests on Linux, macOS and Windows, rustdoc, cargo-deny, cargo-audit, gitleaks, CodeQL,
  OpenSSF Scorecard, Dependabot; a release workflow with `SHA256SUMS` and a provenance attestation.

#### Changed
- Naming: option #25 is “Quality PAIN / BEST” (formerly OG / BEST); “turbo” and “fast” are no longer used as names of
  the mode or speed-ups in code and docs. Plan: PAIN/PORSCHE switch in stage R5, every missing launcher element assigned
  to a step ([docs/PLAN.md](docs/PLAN.md)).
- Stage R3, compared with PyRed: a step takes 17 frames (a “lag” frame as on the GB; 16 when jumping a ledge), the start of
  a jump takes one frame longer (shadow graphics copied in VBlank), sprites are one frame behind the game state (OAM DMA),
  the neighbouring map is visible at the map edge; a tap shorter than a frame counts once (PyRed: 3 reads).
- `rustred-headless render` also draws the player; `pomiar` measures `OverworldLoop` and the full image.
- Compared with PyRed, behaviour now follows the asm: `TrySoftReset` waits a frame (the counter is not reset),
  `CountDownIgnoreInputBitReset` also clears `BIT_UNKNOWN_5_1/5_2` and `hJoyHeld/Pressed`, fades set `rOBP1`,
  `DelayFrames(0)` waits 256 frames, randomness comes from `Random_` instead of Python’s generator.

#### Fixed
- The length of a neighbouring map strip with a negative offset (`connection` macro: `_len − _src`; e.g. Route 1 →
  Viridian City).

#### Security
- Stage R3: table parsers (`db`, `coll_tiles`, `SpriteFacingAndAnimationTable`, `connection`) with limits, `checked_*`
  arithmetic and `proptest` tests; input-script and trace parsers never panic (line, frame and column limits).
- The launcher has no network, clipboard, link opening or file writes; the console strips control characters (CWE-150).
- `deny.toml`: dependency graph limited to release platforms; a license exception only for the egui fonts; an advisory
  exception for `chrono` (unmaintained) only for the developer tool. The release workflow packages an explicit binary list.
- Threat model and `SECURITY.md`.
- `#![forbid(unsafe_code)]` in every crate; clippy forbids `unwrap`, `expect`, `panic` and `print` outside tests, and
  in the parsers also unchecked indexing and arithmetic without overflow checks.
- `deny.toml`: crates.io only, MIT-compatible licenses, known vulnerabilities and unmaintained crates are errors,
  network dependencies are banned.
- RGBDS expression parser without `eval` (overflow-checked arithmetic, length and depth limits) — fixes PyRed
  finding PY-1 (hang on `9**9**9`).
- File reading: regular files only, a size limit per type, paths cannot leave the pokered directory (symlinks, `..`) —
  fixes PY-2 (hang on a FIFO); regression tests in `crates/asm/tests/bezpieczenstwo.rs`.
- `.gitignore` prevents adding Nintendo data (pokered, ROMs, `.sav`, `.sym`), screenshots and files with local paths.
