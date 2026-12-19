# RustRed

[Wersja PL](#wersja-pl) | [Wersja ENG](#wersja-eng)

## Wersja PL

Pokémon Red przeniesiony do Rusta z dekompilacji [pret/pokered](https://github.com/pret/pokered). Celem jest gra, która
zachowuje się **dokładnie jak na Game Boyu**: ta sama liczba klatek (59,7275 kl./s), te same zmienne pamięci, te same
błędy oryginału. Każda procedura w Ruście wskazuje plik i etykietę `.asm`, z której pochodzi, a dane gry (mapy, grafiki,
teksty, Pokemony) są czytane w czasie działania z lokalnej kopii pokered — nie ma ich w programie ani w repozytorium.

RustRed zastępuje projekt PyRed [Hardware] (Python), który służy tylko jako przykład; kod powstaje od zera.

![RustRed — okno w trybie jasnym (PL)](assets/zrzut_pl.png)

> **Stan: ETAP R44 — pozostałe wspólne zdarzenia map (po v0.37.0, niewydany).** „Odpal grę” włącza konsolę: ekran copyright, logo Game Freak, walka
> Nidorino z Gengarem, ekran tytułowy i menu główne, a po NEW GAME — przemowa profesora Oaka, imiona, pokój Reda, Oak
> prowadzący do laboratorium i wybór startera. Można chodzić po całym świecie (schody, drzwi, przejścia map, LOKACJE),
> czytać tabliczki, rozmawiać z NPC, otwierać menu START i OPTION, a w trawie walczyć z dzikimi Pokémonami: uciec albo
> atakować do zwycięstwa (obrażenia, doświadczenie, awans) — dokładnie jak na Game Boyu, co potwierdza porównanie
> z emulatorem klatka po klatce. Działają statusy (sen, trucizna, oparzenie, zamrożenie, paraliż, dezorientacja,
> Leech Seed — R11), efekty ruchów jednoturowych (Haze, Reflect, Rest, Absorb, Pay Day, Hyper Beam, OHKO i inne —
> R12) i trucizna poza walką, ruchy wieloturowe (Wrap, Thrash, Bide, Rage, Fly, Dig, ataki wielokrotne — R13),
> ruchy kopiujące (Mirror Move, Metronome, MIMIC) i nieposłuszeństwo (R14), Transform i Substitute z obrazkiem
> zastępcy (R15), nauka ruchu po awansie i ewolucja po walce (R16), animacje ataków przy BATTLE ANIMATION ON
> z efektami specjalnymi i czasem dźwięków liczonym z danych pokered (R17), a przegrana kończy się jak w oryginale
> (R10). W trybie PORSCHE walki przyspieszają (R18): tekst sam przechodzi dalej, animacje 4×, A pomija przejście,
> animacje i pasek HP — przyspieszany jest tylko czas, więc pamięć gry zostaje jak w PAIN. W walce działa menu
> drużyny: zmiana Pokémona i wybór następnego po omdleniu (R19), a torba z lekami (R20): mikstury z paskiem HP
> w menu drużyny, leki na statusy, REVIVE. Poké Balle łapią dzikie Pokémony wzorem Gen 1 z animacją rzutu
> i potrząsania (R21): „Gotcha”, strona Pokédexu przy nowym gatunku, przezwisko, drużyna albo PC. Ekran statusu
> (STATS) działa w walce i z menu START, a `POKéMON` z menu START zmienia kolejność drużyny (R22). Torba z menu START
> (R23): leki poza walką, wyrzucanie przedmiotów, witaminy, Rare Candy z ewolucją i SOFTBOILED. Rywal w laboratorium
> wyzywa do walki (R24): obrazek trenera, „X wants to fight!”, AI trenera, zmiana Pokémona przeciwnika z pytaniem
> „Will … change #MON?”, nagroda, a po porażce z rywalem gra toczy się dalej. Trenerzy na mapie (R25, np. Viridian
> Forest, Route 3): trener widzi gracza, wykrzyknik, podchodzi i wyzywa, można też zagadać (A), pokonany zostaje
> w pamięci i odpowiada tekstem „po walce”; przycisk „Następny przeciwnik” stawia gracza przed kolejnym
> niepokonanym trenerem w bieżącej lokacji. Fabuła idzie dalej (R26): śpiący starzec zawraca gracza w Viridian City,
> sprzedawca w Viridian Mart daje paczkę dla Oaka, Oak odbiera ją i daje Pokédex (rywal „Gramps!”), a mama leczy
> drużynę. Sklepy działają (R27): BUY / SELL / QUIT, lista z cenami, ilość z ceną, „You don't have enough money.”,
> sprzedaż za pół ceny, przedmiotów kluczowych nie da się sprzedać; `POKéDEX` z menu START pokazuje listę z SEEN/OWN,
> stronę danych (DATA), krzyk (CRY) i mapę regionu z migającymi gniazdami gatunku (AREA, R28), a Oak ocenia postępy
> Pokédexu. Grę można zapisać (R29): SAVE z menu START albo przycisk „Zapisz grę” zapisuje prawdziwy plik `.sav`
> (SRAM Game Boya, 32 KiB, w katalogu danych; od R33 każdy zapis to nowy plik `RustRed-NNNN.sav`), a po włączeniu
> konsoli CONTINUE w menu głównym (najnowszy zapis) albo „Wczytaj grę” (okno wyboru pliku) wraca do zapisanej gry. Launcher pamięta motyw, język, prędkość, powiększenie, tryb PAIN/PORSCHE
> i przyspieszacze (R30, `ustawienia.txt` w katalogu danych). „Podgląd save'ów” (R31) pokazuje i zmienia imiona,
> pieniądze i drużynę — w działającej grze albo w wybranym pliku `.sav` (sprawdzanym przed wczytaniem do gry).
> Kolejka „Następne kroki gry” (R32) przenosi do kolejnego kroku od intro do Hall of Fame ze stanem gry po
> wcześniejszych krokach; „Następna interakcja” wykonuje pierwszy z nich. Walkthrough (R33) pokazuje 40 kroków
> fabuły w 12 rozdziałach: kroki zaliczają się same z flag gry i odwiedzonych map, można je odhaczać ręcznie,
> „→ mapa” przenosi na miejsce kroku, a siatka postępu pokazuje całość. Nakładka debugowania F1 (R34) zaznacza na
> obrazie gry pola zablokowane, warpy, tabliczki, postacie i ukryte obiekty i pokazuje HUD, a Ustawienia → „Jakość
> obrazu” BEST koloruje grę paletą Super Game Boya mapy. „Osobne okno” (R35) przenosi działającą grę do własnego okna
> i z powrotem. TM i HM z torby uczą ruchów (menu drużyny z ABLE / NOT ABLE), działają kamienie ewolucyjne, a sklepy
> pokazują nazwy i ceny TM (R36). Siostry w Centrach Pokémon leczą drużynę, a przedmioty leżące na mapach i ukryte
> (z Itemfinderem) trafiają do plecaka (R37). Działają komputery: pudełka z Pokémonami, przedmioty w PC i ocena
> Pokédexu (R38). Działają pozostałe przedmioty: ESCAPE ROPE, REPEL, X… w walce, POKé DOLL, POKé FLUTE, PP UP, ETHER
> i ELIXER, COIN CASE, EXP. ALL (R39). Działa karta trenera w menu START (zdjęcie, imię, pieniądze, czas gry, odznaki
> i twarze liderów) i przedmiot TOWN MAP (mapa regionu z kursorem po miejscach, R40). Z menu drużyny działają ruchy
> pola: CUT (drzewa i trawa), STRENGTH (pchanie głazów), FLASH, DIG i TELEPORT, a w Seafoam Islands głazy i gracz
> spadają przez dziury w podłodze (R41). Działa rower z torby, SURF (pływanie i zejście na ląd), FLY z mapą lotu
> i animacją ptaka oraz wędki z braniem i walką z rybą (R42). Działają wymiany z NPC z animacją wymiany, ukryte
> teksty (posągi sal, ławki, plakaty, mapa na ścianie), winda w Celadon Mart i przełącznik bram w Pokémon Mansion (R43).
> Działają pomocnicy profesora Oaka w bramach (nagroda po liczbie złapanych gatunków), strona Pokédexu z tabliczek,
> strzałki obracające gracza w sali w Viridian, lornetka, komputer Billa, skamieliny w muzeum oraz zeszyt i tablica
> w szkole (R44).
> Plan: [docs/PLAN.md](docs/PLAN.md).

### Funkcje

Planowane (zakres = to, co miał PyRed po ETAPIE 5, decyzje w [docs/DECYZJE-MENU.md](docs/DECYZJE-MENU.md)):

- gra od ekranu copyright przez intro, chodzenie, warpy, NPC, tekst, menu START, dzikie walki i trenerów do fabuły w laboratorium Oaka,
- tryby **PAIN** (najwierniej oryginałowi, bez przyspieszeń) i **PORSCHE** (domyślny: szybkie walki, szybki tekst, animacje 4×,
  A pomija przejście, animacje, pasek HP i pauzę po pudle; każdy przyspieszacz osobno w Ustawieniach),
- launcher z grą na środku, konsolą, listą lokacji, kolejką kroków gry, nakładką debugowania i podglądem save'ów `.sav`,
- dowód zgodności: testy porównujące zmienne RAM klatka po klatce z emulatorem („golden trace”).

Działa teraz (szczegóły: [docs/etapy/ETAP-R3.md](docs/etapy/ETAP-R3.md)):

- **chodzenie po mapie** przeniesione 1:1 z asm (`OverworldLoop`, kolizje, obrót w miejscu, chodzenie w miejscu przy ścianie,
  trawa zasłaniająca nogi, skoki z półek, przewijanie ekranu, animacja gracza) — w golden trace'ach Pallet Town i Route 1
  każda z 64 kolumn RAM w każdej klatce jest taka sama jak w emulatorze, łącznie z klatką „lag” na początku kroku,
- **tekst i menu** (ETAP R5, [docs/etapy/ETAP-R5.md](docs/etapy/ETAP-R5.md)): tabliczki, regały i ukryte teksty litera po
  literze z TEXT SPEED i migającym ▼, menu START i ekran OPTION — zgodne z emulatorem w każdej klatce,
- **NPC** (ETAP R6, [docs/etapy/ETAP-R6.md](docs/etapy/ETAP-R6.md)): losowy ruch i obroty z limitem oddalenia jak w
  oryginale (z jego błędami), rozmowa z obrotem do gracza, obiekty ukrywane przez fabułę,
- **intro i ekran tytułowy** (ETAP R7a, [docs/etapy/ETAP-R7a.md](docs/etapy/ETAP-R7a.md)): od włączenia konsoli przez
  ekran copyright, logo Game Freak ze spadającą gwiazdą, walkę Nidorino z Gengarem (A/START przerywa) do ekranu
  tytułowego i menu głównego — zgodne z emulatorem w każdej klatce, łącznie z całą pamięcią obrazu,
- **przemowa Oaka i imiona** (ETAP R7b, [docs/etapy/ETAP-R7b.md](docs/etapy/ETAP-R7b.md)): Oak, Nidorino, Red i rywal,
  imiona z listy albo z ekranu wpisywania (alfabet, wielkie i małe litery, ED), zmniejszenie Reda i pokój Reda —
  klatka w klatkę z emulatorem,
- **launcher** w wyglądzie Strings Finder / PyRed [Hardware] (panel boczny z falami, karty, akcent `#ed458c`, tryb jasny
  i ciemny, PL/EN w prawym górnym rogu, fonty systemowe SF Pro): gra na środku, karta stanu gry (mapa, pozycja,
  `wLastMap`), Odpal grę / Zatrzymaj grę, Pauza, przełącznik PAIN | PORSCHE, Ustawienia (prędkość 1×/2×/4×, powiększenie,
  Szybki tekst, Szybkie walki, przyspieszenie animacji 1×/2×/4×, A pomija, jakość PAIN / BEST), nakładka
  debugowania F1, osobne okno gry, konsola, LOKACJE;
  trzymana spacja = 4×,
- wczytanie danych z pokered (stałe, palety, 223 mapy, 24 tilesety, tabele ruchu, grafika gracza) w ok. 40 ms.

Uruchomienie (dane gry z katalogu danych, `pokered/` w katalogu repozytorium albo ze zmiennej `POKERED_DIR`):

```
cargo run --release --bin rustred
```

Sterowanie: strzałki/WASD — ruch, Z/J — A, X/K — B, Enter — START, Backspace/Shift — SELECT, trzymana spacja — 4×.

Bez okna (zrzut ekranu do PNG i pomiary):

```
cargo run --release -p rustred-headless -- render --map PalletTown --x 5 --y 6 --out zrzuty/pallet.png --scale 2
cargo run --release -p rustred-headless -- pomiar
cargo run --release -p rustred-headless -- intro --klatki 1200 --out zrzuty/tytul.png --scale 2
cargo run --release -p rustred-headless -- intro --klatki 2600 --skrypt crates/core/tests/golden/przemowa.wej --out zrzuty/imiona.png
```

### Etapy rozwoju

Program powstaje etapami; po każdym jest raport w [docs/etapy/](docs/etapy/), a szczegółowy plan w
[docs/PLAN.md](docs/PLAN.md). Każdy etap gry przenosi procedury z asm 1:1 i kończy się testami „golden trace”
porównującymi pamięć z emulatorem klatka po klatce.

| Etap | Co robi | Stan |
|---|---|---|
| R0a | Rozpoznanie: przegląd PyRed i pokered, plan, model zagrożeń | ✅ 2026-11-27 |
| R0b | Decyzje o każdym przycisku launchera ([docs/DECYZJE-MENU.md](docs/DECYZJE-MENU.md)) | ✅ 2026-11-27 |
| R1 | Szkielet repozytorium i bezpieczeństwo: workspace, lints, `deny.toml`, CI, SECURITY.md, licencja | ✅ 2026-11-27 |
| R2 | Fundament sprzętowy: zegar 59,7275 kl./s, `DelayFrame`, joypad, palety, parsery pokered, render mapy | ✅ 2026-11-27 |
| R3 | Chodzenie klatka w klatkę: `OverworldLoop`, kolizje, półki, przewijanie; pierwszy launcher; golden trace | ✅ 2026-11-27 |
| R4 | Drzwi, schody i przejścia między mapami; LOKACJE z teleportem | ✅ 2026-11-27 |
| W | Wygląd launchera jak Strings Finder / MacPeach: panel z falami, karty, tryb jasny i ciemny, PL/EN | ✅ 2026-11-27 |
| R5 | Tekst litera po literze, tabliczki, menu START, ekran OPTION, przełącznik PAIN \| PORSCHE | ✅ 2026-11-28 |
| R6 | NPC: losowy ruch i obroty (z błędami oryginału), obiekty przełączane, rozmowa | ✅ 2026-11-28 |
| R7a | Włączenie konsoli: ekran copyright, logo Game Freak, walka Nidorino z Gengarem, ekran tytułowy, menu główne | ✅ 2026-11-28 (v0.1.0) |
| R7b | Przemowa Oaka, wybór i wpisywanie imion, wejście do pokoju Reda | ✅ 2026-11-28 |
| R8a | Oak zatrzymuje gracza i prowadzi do laboratorium: skrypty map, ruch skryptowy NPC, mowa w laboratorium | ✅ 2026-11-29 (v0.2.0) |
| R8b | Wybór startera: strona Pokédexu, YES/NO, przezwisko, drużyna, rywal wyzywa | ✅ 2026-11-29 (v0.2.0) |
| R9 | Dzikie walki: spotkanie w trawie, przejście, menu walki, ucieczka i tura do zwycięstwa (obrażenia Gen 1, krytyk, celność, typy, zmiany statystyk, doświadczenie); w launcherze Dzika walka i Następny dziki | ✅ 2026-12-01 (v0.4.0) |
| R10 | Omdlenie Pokémona gracza i porażka: „blacked out”, połowa pieniędzy, leczenie, powrót do Pokémon Center albo Pallet Town | ✅ 2026-12-01 (v0.4.0) |
| R11 | Statusy: sen, trucizna, paraliż, oparzenie, zamrożenie, dezorientacja, Leech Seed | ✅ 2026-12-01 (v0.5.0) |
| R12 | Efekty jednoturowe (Reflect, Haze, leczenie, Pay Day, OHKO i inne) i trucizna poza walką | ✅ 2026-12-02 (v0.6.0) |
| R13 | Ruchy wieloturowe (Wrap, Thrash, Bide, Rage, Fly, Dig, ataki wielokrotne) | ✅ 2026-12-02 (v0.7.0) |
| R14 | Ruchy kopiujące (Mirror Move, Metronome, MIMIC) i nieposłuszeństwo | ✅ 2026-12-02 (v0.8.0) |
| R15 | Transform i Substitute (obrazek Pokémona) | ✅ 2026-12-02 (v0.9.0) |
| R16 | Nauka ruchu przy awansie i ewolucja | ✅ 2026-12-03 (v0.10.0) |
| R17 | Animacje ataków 1:1: efekty specjalne (błyski, potrząsanie, przesuwanie obrazka, falujący ekran), dźwięki ruchów jako czas | ✅ 2026-12-04 (v0.11.0) |
| R18 | Przyspieszacze PORSCHE: szybkie walki, animacje 4×, A pomija przejście, animacje i pasek HP | ✅ 2026-12-05 (v0.12.0) |
| R19 | Drużyna w walce: menu drużyny (PkMn), zmiana Pokémona, wybór następnego po omdleniu | ✅ 2026-12-05 (v0.13.0) |
| R20 | Torba w walce: lista przedmiotów (przewijanie, SELECT), mikstury z paskiem HP w menu drużyny, leki na statusy, REVIVE | ✅ 2026-12-05 (v0.14.0) |
| R21 | Poké Ball i łapanie: wzór Gen 1, rzut i potrząsanie, przezwisko, wpis do Pokédexu, drużyna albo PC | ✅ 2026-12-06 (v0.15.0) |
| R22 | Ekran statusu (STATS) w walce i z menu START, menu drużyny z menu START (zamiana kolejności, ruchy pola) | ✅ 2026-12-06 (v0.16.0) |
| R23 | Torba z menu START: USE / TOSS, leki, witaminy, Rare Candy z ewolucją, Softboiled | ✅ 2026-12-07 (v0.17.0) |
| R24 | Walka z trenerem (drużyna, obrazek, AI, zmiana Pokémona, nagroda) i walka z rywalem w laboratorium | ✅ 2026-12-08 (v0.18.0) |
| R25 | Trenerzy na mapie (`CheckTrainerSight`, rozmowa z trenerem); w launcherze „Następny przeciwnik” | ✅ 2026-12-09 (v0.19.0) |
| R26 | Paczka z Viridian Mart, Pokédex od Oaka, starzec na drodze w Viridian City, leczenie u mamy | ✅ 2026-12-10 (v0.20.0) |
| R27 | Sklep (BUY / SELL / QUIT, ceny, pół ceny przy sprzedaży), Pokédex z menu START (lista, DATA, CRY), ocena Pokédexu u Oaka | ✅ 2026-12-10 (v0.21.0) |
| R28 | AREA w Pokédexie: mapa regionu z gniazdami gatunku (`LoadTownMap_Nest`) | ✅ 2026-12-11 (v0.22.0) |
| R29 | Prawdziwe pliki `.sav`: Zapisz, Wczytaj, CONTINUE (walidacja) | ✅ 2026-12-12 (v0.23.0) |
| R30 | Zapamiętywanie ustawień launchera; walidacja `RustRed.sav` przy starcie | ✅ 2026-12-12 (v0.24.0) |
| R31 | Edytor save'ów: Gra na żywo i plik `.sav`, imiona, pieniądze, drużyna (zastosuj, dodaj, ulecz, usuń) | ✅ 2026-12-13 (v0.25.0) |
| R32 | Kolejka „Następne kroki gry” (61 kroków od intro do Hall of Fame) i „Następna interakcja” | ✅ 2026-12-15 (v0.26.0) |
| R33 | Walkthrough (40 kroków, okno niemodalne); zapisy z numerem i okno wyboru zapisu (D98) | ✅ 2026-12-15 (v0.27.0) |
| R34 | Nakładka F1, jakość PAIN / BEST, LOKACJE 221, zapisy bez nadpisania | ✅ 2026-12-16 (v0.28.0) |
| R35 | Osobne okno z tą samą grą (#10) | ✅ 2026-12-16 (v0.29.0) |
| R36 | TM/HM i kamienie ewolucyjne, nazwy i ceny TM | ✅ 2026-12-16 (v0.30.0) |
| R37 | Centrum Pokémon, przedmioty na mapie i ukryte, Itemfinder | ✅ 2026-12-16 (v0.31.0) |
| R38 | Komputery PC: pudełka z Pokémonami, przedmioty, ocena Oaka; kasowanie zapisu | ✅ 2026-12-17 (v0.32.0) |
| R39 | Pozostałe przedmioty: Escape Rope, Repel, X…, Poké Doll, Poké Flute, PP Up i Ether, EXP. ALL | ✅ 2026-12-18 (v0.33.0) |
| R40 | Karta trenera z odznakami, przedmiot TOWN MAP | ✅ 2026-12-18 (v0.34.0) |
| R41 | Ruchy pola: Cut, Strength, Flash, Dig, Teleport; dziury w lochach | ✅ 2026-12-18 (v0.35.0) |
| R42 | Rower, Surf, Fly i wędki | ✅ 2026-12-19 (v0.36.0) |
| R43 | Wymiany z NPC z animacją, ukryte teksty, winda, przełącznik i podmiana bloków mapy | ✅ 2026-12-19 (v0.37.0) |
| R44 | Pomocnicy Oaka, strona Pokédexu z mapy, strzałki obracające, lornetka, PC Billa, skamieliny, szkoła | ✅ 2026-12-19 |
| RB | Wybór wersji Red / Blue (zadanie dodatkowe) | planowany |

### Instalacja

Pliki są w [Releases](https://github.com/PainPorsche/RustRed/releases) razem z `SHA256SUMS` i atestacją pochodzenia:

```
shasum -a 256 -c SHA256SUMS
gh attestation verify rustred-<wersja>-macos-universal.tar.gz --repo PainPorsche/RustRed
```

Dane gry (pret/pokered) nie są w paczce. Przy pierwszym uruchomieniu kliknij „Odpal grę”, a potem **„Pobierz dane gry”**:
program pobierze archiwum pret/pokered z github.com (przypięty commit `3c81434`), sprawdzi SHA-256 każdego pliku
i zapisze je w katalogu danych: macOS `~/Library/Application Support/RustRed/pokered`, Windows
`%APPDATA%\RustRed\pokered`, Linux `~/.local/share/RustRed/pokered`. To samo robi skrypt `scripts/pobierz-pokered.sh`
(Windows: `.ps1`) z paczki.

### Budowanie

Wymagany Rust 1.100.0 (przez [rustup](https://rustup.rs); wersję wybiera plik `rust-toolchain.toml`).

```
git clone https://github.com/PainPorsche/RustRed.git
cd RustRed
scripts/pobierz-pokered.sh pokered  # Windows: powershell -ExecutionPolicy Bypass -File scripts\pobierz-pokered.ps1 pokered
cargo build --release
POKERED_DIR=$PWD/pokered cargo test --workspace
```

Skrypt `scripts/pobierz-pokered.sh` klonuje [pret/pokered](https://github.com/pret/pokered) i ustawia commit
`3c814341c81307b3193a9ea890ff3a197b09b4e3`, z którym zgodny jest RustRed (sprawdza go po pobraniu); bez argumentu zapisuje
do katalogu danych (jak przycisk w programie). Wystarczy sam klon — budowanie pokered nie jest potrzebne do gry.

Katalog `pokered/` jest w `.gitignore`. Budowanie ROM-u w pokered (`make red`, wymaga [rgbds](https://rgbds.gbdev.io))
jest potrzebne tylko do nagrywania nowych golden trace'ów narzędziem deweloperskim `rustred-golden`; ROM nigdy nie trafia
do repozytorium (są w nim tylko skrypty wejść i CSV z liczbami, `crates/core/tests/golden/`):

```
cargo run --release -p rustred-golden -- nagraj --skrypt crates/core/tests/golden/route1.wej --out crates/core/tests/golden/route1.csv
```

Zrzut okna do porównania ze wzorcami wyglądu (tylko build deweloperski, plik w `zrzuty/`, poza gitem):
`RUSTRED_ZRZUT=jasny_pl cargo run -p rustred-launcher --features zrzuty` (opcje: `RUSTRED_MOTYW=ciemny`,
`RUSTRED_JEZYK=en`, `RUSTRED_OKNO=ustawienia|o_projekcie`, `RUSTRED_GRA=1`, `RUSTRED_PRZEWIN=1`).

Na Linuksie okno wymaga bibliotek systemowych X11/Wayland i OpenGL (zwykle są w środowisku graficznym).

### Połączenia sieciowe

Tylko jedno, na wyraźne kliknięcie: przycisk **„Pobierz dane gry”** (widoczny, gdy brakuje danych) pobiera przez HTTPS
archiwum `https://codeload.github.com/pret/pokered/tar.gz/3c814341c81307b3193a9ea890ff3a197b09b4e3` — bez przekierowań,
bez telemetrii, bez połączeń w tle (D61). Każdy plik jest sprawdzany SHA-256 z listą wbudowaną w program, zanim trafi na
dysk. Poza tym program nie łączy się z siecią; `deny.toml` (sprawdzany w CI) pozwala na `ureq`/`rustls` tylko w oknie
programu i zakazuje innych crate'ów sieciowych. Budowanie pobiera zależności z crates.io przez `cargo`: w programie są
`png` (dekoder/koder PNG), `eframe`/`egui` (okno; bez schowka, linków i własnego zapisu stanu egui) oraz `ureq`, `rustls`, `flate2`,
`tar`, `sha2` (pobieranie danych gry); do testów `proptest` i `tempfile`; narzędzie deweloperskie `rustred-golden` używa
emulatora `boytacean` (nie trafia do wydań). Każda zależność jest opisana w [docs/DECYZJE.md](docs/DECYZJE.md). Skrypt
`scripts/pobierz-pokered.sh` (uruchamiany ręcznie) robi `git clone` z github.com (pret/pokered).

### Cofanie zmian

Okno zapisuje tylko `ustawienia.txt` (po zmianie ustawień), `kroki.txt` i `walkthrough.txt` (postęp kolejki
i Walkthrough), nowy `RustRed-NNNN.sav` (po każdym SAVE) i plik `.sav`, który wskażesz
w „Podglądzie save'ów” (przycisk „Zapisz”), a `rustred-headless` zapisuje tylko plik PNG wskazany
w `--out`. Pobrane dane gry są w katalogu danych (`~/Library/Application Support/RustRed` na macOS,
`%APPDATA%\RustRed` na Windows, `~/.local/share/RustRed` na Linuksie) — usunięcie tego katalogu cofa wszystko. Trwałe
ustawienia i zapisy też są tylko tam. Program nie zmienia ustawień systemu, nie instaluje usług ani
rozszerzeń.

### Bezpieczeństwo i standardy

Pliki pokered, pliki `.sav`, plik ustawień i ścieżki wybrane w oknie są traktowane jako **niezaufane**.

| Zagrożenie | Zabezpieczenie |
|---|---|
| Złośliwe wyrażenie w zmodyfikowanym pokered zawiesza program (CWE-400; w PyRed `9**9**9` przez `eval`) | własny parser wyrażeń RGBDS bez `eval`, arytmetyka `checked_*`, limity długości i głębokości |
| Plik specjalny lub ogromny plik (CWE-400, 770; w PyRed FIFO zawieszało odczyt `.sav`) | tylko zwykłe pliki, limit rozmiaru na typ, `.sav` dokładnie 32 KiB |
| Ścieżka poza katalogiem pokered (CWE-22, 59) | `canonicalize` i sprawdzenie, że ścieżka nie wychodzi poza katalog |
| Uszkodzony `.sav` (CWE-20) | suma kontrolna `CalcCheckSum` i zakresy pól |
| Znaki sterujące z imion w konsoli (CWE-150) | czyszczenie przed wypisaniem |
| Ucięty zapis, złe uprawnienia (CWE-732) | zapis atomowy, `0600` |

Program nie używa `unsafe` (`#![forbid(unsafe_code)]` w każdym crate), nie uruchamia powłoki ani innych procesów.

**Standardy i praktyki:**

- **Rust API Guidelines / rustdoc**: każda funkcja, struktura i pole opisane (`missing_docs` i `missing_docs_in_private_items` jako błąd), `cargo doc` bez ostrzeżeń w CI.
- **OWASP Secure Coding Practices / CWE Top 25**: walidacja wejścia i ograniczenie zasobów (tabela wyżej); clippy zabrania `unwrap`, `expect` i `panic` poza testami.
- **OpenSSF Scorecard**: akcje przypięte do SHA, minimalne uprawnienia workflowów, Dependabot (cargo i GitHub Actions), gitleaks, CodeQL (Rust i workflowy).
- **NIST SSDF (SP 800-218) / SLSA**: `Cargo.lock` w repozytorium, Rust przypięty w `rust-toolchain.toml`, `cargo-deny` (licencje, advisories, tylko crates.io) i `cargo-audit` (także co tydzień); `main` przyjmuje tylko commity z zielonym CI; wydania budowane z taga w GitHub Actions z `SHA256SUMS`, atestacją pochodzenia i SBOM (CycloneDX).
- **Testy**: `cargo test` na Linuksie, macOS i Windows; testy `proptest` dla parserów, testy regresji bezpieczeństwa, od ETAPU R3 golden trace'y — porównanie z emulatorem klatka po klatce.

Model zagrożeń: [docs/bezpieczenstwo/model-zagrozen.md](docs/bezpieczenstwo/model-zagrozen.md). Zgłaszanie podatności:
[SECURITY.md](SECURITY.md). Nie zrobiono jeszcze: podpisanych commitów i tagów, notaryzacji Apple.

Pełną listę zmian zawiera [CHANGELOG.md](CHANGELOG.md).

### Podziękowania

- **[pret/pokered](https://github.com/pret/pokered)** — dekompilacja Pokémon Red/Blue przygotowana przez zespół
  i społeczność **pret**. Kod RustRed jest przepisywany na podstawie ich plików `.asm`, a dane gry są wczytywane
  z lokalnej kopii ich repozytorium. Pliki pokered **nie** są dołączone do tego repozytorium.
- Wygląd launchera pochodzi z projektów **Strings Finder** i **MacPeach** tego samego autora.

Pokémon © Nintendo, Creatures Inc., GAME FREAK inc. To niekomercyjny projekt edukacyjny, niezwiązany z tymi firmami.
Licencja MIT obejmuje wyłącznie kod tego repozytorium.

## Wersja ENG

Pokémon Red ported to Rust from the [pret/pokered](https://github.com/pret/pokered) disassembly. The goal is a game that
behaves **exactly like on a Game Boy**: the same number of frames (59.7275 fps), the same memory variables, the same bugs
of the original. Every Rust procedure names the `.asm` file and label it comes from, and the game data (maps, graphics,
text, Pokémon) is read at run time from a local pokered copy — it is not in the program or in the repository.

RustRed replaces the PyRed [Hardware] project (Python), which serves only as an example; the code is written from scratch.

![RustRed — window in dark mode (EN)](assets/zrzut_en.png)

> **Status: stage R44 — remaining shared map events (after v0.37.0, unreleased).** “Run game” powers on the console: copyright screen, Game Freak logo,
> Nidorino vs Gengar fight, title screen and main menu, and after NEW GAME — Professor Oak's speech, names, Red's room,
> Oak leading you to the lab and choosing a starter. You can walk around the whole world (stairs, doors, map
> transitions, LOCATIONS), read signs, talk to NPCs, open the START menu and OPTION, and fight wild Pokémon in the
> grass: run away or attack until you win (damage, experience, level-ups) — exactly like on a Game Boy, confirmed by a
> frame-by-frame comparison with an emulator. Status conditions work (sleep, poison, burn, freeze, paralysis,
> confusion, Leech Seed — R11), single-turn move effects (Haze, Reflect, Rest, Absorb, Pay Day, Hyper Beam, OHKO and
> more — R12) and poison outside battle, multi-turn moves (Wrap, Thrash, Bide, Rage, Fly, Dig, multi-hit attacks —
> R13), copying moves (Mirror Move, Metronome, MIMIC) and disobedience (R14), Transform and Substitute with the
> substitute picture (R15), learning moves after a level-up and evolution after battle (R16), attack animations with
> BATTLE ANIMATION ON, including special effects and sound timing computed from pokered data (R17), and losing ends as
> in the original (R10). In PORSCHE mode battles are faster (R18): text advances by itself, animations run 4×, A skips
> the transition, animations and the HP bar — only time is sped up, so game memory stays as in PAIN. The party menu
> works in battle: switching Pokémon and choosing the next one after fainting (R19), and so does the bag with
> medicine (R20): potions with the HP bar in the party menu, status cures, REVIVE. Poké Balls catch wild Pokémon with
> the Gen 1 formula and the toss and shake animation (R21): “Gotcha”, a Pokédex page for a new species, nickname,
> party or PC. The status screen (STATS) works in battle and from the START menu, and `POKéMON` in the START menu
> reorders the party (R22). The bag from the START menu (R23): medicine outside battle, tossing items, vitamins, Rare
> Candy with evolution and SOFTBOILED. The rival in the lab challenges you (R24): trainer picture, “X wants to
> fight!”, trainer AI, the opponent switching Pokémon with the “Will … change #MON?” question, prize money, and after
> losing to the rival the game goes on. Trainers on the map (R25, e.g. Viridian Forest, Route 3): a trainer spots you,
> an exclamation mark appears, they walk up and challenge you, or you can talk to them (A); a defeated trainer is
> remembered and answers with the after-battle text; the “Next opponent” button puts you in front of the next
> undefeated trainer in the current location. The story goes on (R26): the sleepy old man turns you back in Viridian
> City, the Viridian Mart clerk hands you Oak's parcel, Oak takes it and gives you the Pokédex (rival: “Gramps!”),
> and mom heals your team. Shops work (R27): BUY / SELL / QUIT, a price list, quantity with the total, “You don't have
> enough money.”, selling for half price, key items can't be sold; `POKéDEX` in the START menu shows the list with
> SEEN/OWN, the data page (DATA), the cry (CRY) and the region map with the species' blinking nests (AREA, R28), and
> Oak rates your Pokédex. The game can be saved (R29): SAVE in the START menu or the “Save game” button writes a real
> `.sav` file (Game Boy SRAM, 32 KiB, in the data folder; since R33 every save is a new `RustRed-NNNN.sav` file),
> and after powering on CONTINUE in the main menu (newest save) or “Load game” (file picker) brings the saved game back. The launcher remembers the theme, language, speed, zoom, PAIN/PORSCHE
> mode and accelerators (R30, `ustawienia.txt` in the data folder). The “Save viewer” (R31) shows and changes the
> names, money and party — in the running game or in a chosen `.sav` file (validated before loading it into the game).
> The “Next game steps” queue (R32) takes you to the next step from the intro to the Hall of Fame with the game state
> after the earlier steps; “Next interaction” runs the first of them. The Walkthrough (R33) shows 40 story steps in
> 12 chapters: steps complete themselves from game flags and visited maps, can be ticked by hand, “→ map” teleports
> to the step and a progress grid shows the whole game. The F1 debug overlay (R34) marks blocked tiles, warps, signs,
> characters and hidden objects on the game image and shows a HUD, and Settings → “Image quality” BEST colours the
> game with the map's Super Game Boy palette. “Separate window” (R35) moves the running game to its own window and back.
> TMs and HMs from the bag teach moves (party menu with ABLE / NOT ABLE), evolution stones work, and marts show TM names
> and prices (R36). Nurses in Pokémon Centers heal the party, and items lying on maps or hidden (with the Itemfinder) go
> into the bag (R37). PCs work: Pokémon boxes, item storage and the Pokédex rating (R38). The remaining items work:
> ESCAPE ROPE, REPEL, X… in battle, POKé DOLL, POKé FLUTE, PP UP, ETHER and ELIXER, COIN CASE, EXP. ALL (R39). The
> trainer card in the START menu (photo, name, money, play time, badges and gym leader faces) and the TOWN MAP item
> (region map with a cursor over the places) work (R40). Field moves from the party menu work: CUT (trees and grass),
> STRENGTH (pushing boulders), FLASH, DIG and TELEPORT, and in the Seafoam Islands boulders and the player fall through
> holes in the floor (R41). The bicycle from the bag, SURF (surfing and getting off onto land), FLY with the fly map
> and the bird animation, and fishing rods with a bite and a battle with the fish work (R42). In-game trades with the
> trade animation, hidden texts (gym statues, benches, posters, the town map on the wall), the Celadon Mart elevator and
> the gate switch in Pokémon Mansion work (R43). Professor Oak's aides in the gates (a reward for the number of species
> caught), the Pokédex page from signs, spinning arrow tiles in the Viridian gym, the binoculars, Bill's PC, the museum
> fossils and the notebook and blackboard in the school work (R44).
> Plan (Polish): [docs/PLAN.md](docs/PLAN.md).

### Features

Planned (scope = what PyRed had after its stage 5, decisions in [docs/DECYZJE-MENU.md](docs/DECYZJE-MENU.md)):

- the game from the copyright screen through the intro, walking, warps, NPCs, text, START menu, wild and trainer battles up to the story in Oak's lab,
- **PAIN** (most faithful to the original, no speed-ups) and **PORSCHE** (default: quick battles, instant text, 4× animations,
  A skips the transition, animations, HP bar and the pause after a miss; each speed-up can be toggled in Settings) modes,
- a launcher with the game in the middle, a console, a location list, a game-steps queue, a debug overlay and a `.sav` viewer,
- proof of accuracy: tests that compare RAM variables frame by frame with an emulator (“golden trace”).

Working now (details in Polish: [docs/etapy/ETAP-R3.md](docs/etapy/ETAP-R3.md)):

- **walking around the map** ported 1:1 from asm (`OverworldLoop`, collisions, turning in place, walking in place against
  a wall, grass covering the legs, ledge jumps, screen scrolling, player animation) — in the Pallet Town and Route 1 golden
  traces each of 64 RAM columns matches the emulator in every frame, including the “lag” frame at the start of a step,
- **text and menus** (stage R5): signs, bookshelves and hidden texts letter by letter with TEXT SPEED and a blinking ▼,
  the START menu and the OPTION screen — matching the emulator in every frame,
- **NPCs** (stage R6): random walking and turning with the original's wander limit (bugs included), talking with the
  NPC turning to the player, objects hidden by the story,
- **intro and title screen** (stage R7a): from power-on through the copyright screen, the Game Freak logo with the
  shooting star and the Nidorino vs Gengar fight (A/START skips) to the title screen and main menu — matching the
  emulator in every frame, including all video memory,
- **Oak's speech and names** (stage R7b): Oak, Nidorino, Red and the rival, names from the list or the naming screen
  (alphabet, upper and lower case, ED), Red shrinking and Red's room — frame for frame with the emulator,
- a **launcher** styled like Strings Finder / PyRed [Hardware] (sidebar with waves, cards, `#ed458c` accent, light and
  dark mode, PL/EN in the top-right corner, SF Pro system fonts): the game in the middle, a game-state card (map,
  position, `wLastMap`), Run game / Stop game, Pause, PAIN | PORSCHE switch, Settings (speed 1×/2×/4×, zoom, Instant text, Quick battles,
  attack animation speed-up 1×/2×/4×, A skips, PAIN / BEST quality), the F1 debug overlay, a
  separate game window, a console, LOCATIONS;
  holding Space = 4×,
- loading pokered data (constants, palettes, 223 maps, 24 tilesets, movement tables, player graphics) in about 40 ms.

Running (game data from the data directory, `pokered/` in the repository directory or the `POKERED_DIR` variable):

```
cargo run --release --bin rustred
```

Controls: arrows/WASD — move, Z/J — A, X/K — B, Enter — START, Backspace/Shift — SELECT, hold Space — 4×.

Without a window (screenshot to PNG and measurements):

```
cargo run --release -p rustred-headless -- render --map PalletTown --x 5 --y 6 --out zrzuty/pallet.png --scale 2
cargo run --release -p rustred-headless -- pomiar
cargo run --release -p rustred-headless -- intro --klatki 1200 --out zrzuty/tytul.png --scale 2
cargo run --release -p rustred-headless -- intro --klatki 2600 --skrypt crates/core/tests/golden/przemowa.wej --out zrzuty/imiona.png
```

### Development stages

The program is built in stages; each one has a report (in Polish) in [docs/etapy/](docs/etapy/), and the detailed plan
is in [docs/PLAN.md](docs/PLAN.md). Every game stage ports asm routines 1:1 and ends with “golden trace” tests that
compare memory with an emulator frame by frame.

| Stage | What it does | Status |
|---|---|---|
| R0a | Reconnaissance: review of PyRed and pokered, plan, threat model | ✅ 2026-11-27 |
| R0b | Decisions on every launcher button ([docs/DECYZJE-MENU.md](docs/DECYZJE-MENU.md)) | ✅ 2026-11-27 |
| R1 | Repository skeleton and security: workspace, lints, `deny.toml`, CI, SECURITY.md, license | ✅ 2026-11-27 |
| R2 | Hardware foundation: 59.7275 fps clock, `DelayFrame`, joypad, palettes, pokered parsers, map rendering | ✅ 2026-11-27 |
| R3 | Frame-accurate walking: `OverworldLoop`, collisions, ledges, scrolling; first launcher; golden traces | ✅ 2026-11-27 |
| R4 | Doors, stairs and map transitions; LOCATIONS with teleport | ✅ 2026-11-27 |
| W | Launcher look like Strings Finder / MacPeach: sidebar with waves, cards, light and dark mode, PL/EN | ✅ 2026-11-27 |
| R5 | Letter-by-letter text, signs, START menu, OPTION screen, PAIN \| PORSCHE switch | ✅ 2026-11-28 |
| R6 | NPCs: random walking and turning (original bugs included), toggleable objects, talking | ✅ 2026-11-28 |
| R7a | Power-on: copyright screen, Game Freak logo, Nidorino vs Gengar fight, title screen, main menu | ✅ 2026-11-28 (v0.1.0) |
| R7b | Oak's speech, choosing and typing names, entering Red's room | ✅ 2026-11-28 |
| R8a | Oak stops the player and leads them to the lab: map scripts, scripted NPC movement, speech in the lab | ✅ 2026-11-29 (v0.2.0) |
| R8b | Choosing a starter: Pokédex page, YES/NO, nickname, party, the rival's challenge | ✅ 2026-11-29 (v0.2.0) |
| R9 | Wild battles: grass encounter, transition, battle menu, running away and a turn to victory (Gen 1 damage, critical hits, accuracy, types, stat changes, experience); Wild battle and Next wild in the launcher | ✅ 2026-12-01 (v0.4.0) |
| R10 | The player's Pokémon fainting and losing: “blacked out”, half the money, healing, back to the Pokémon Center or Pallet Town | ✅ 2026-12-01 (v0.4.0) |
| R11 | Status conditions: sleep, poison, paralysis, burn, freeze, confusion, Leech Seed | ✅ 2026-12-01 (v0.5.0) |
| R12 | Single-turn move effects (Reflect, Haze, healing, Pay Day, OHKO and more) and poison outside battle | ✅ 2026-12-02 (v0.6.0) |
| R13 | Multi-turn moves (Wrap, Thrash, Bide, Rage, Fly, Dig, multi-hit attacks) | ✅ 2026-12-02 (v0.7.0) |
| R14 | Copying moves (Mirror Move, Metronome, MIMIC) and disobedience | ✅ 2026-12-02 (v0.8.0) |
| R15 | Transform and Substitute (Pokémon picture) | ✅ 2026-12-02 (v0.9.0) |
| R16 | Learning moves on level-up and evolution | ✅ 2026-12-03 (v0.10.0) |
| R17 | 1:1 attack animations: special effects (flashes, shaking, sliding pictures, wavy screen), move sounds as timing | ✅ 2026-12-04 (v0.11.0) |
| R18 | PORSCHE speed-ups: quick battles, 4× animations, A skips transitions, animations and the HP bar | ✅ 2026-12-05 (v0.12.0) |
| R19 | Party in battle: party menu (PkMn), switching Pokémon, choosing the next one after fainting | ✅ 2026-12-05 (v0.13.0) |
| R20 | Bag in battle: item list (scrolling, SELECT), potions with the HP bar in the party menu, status cures, REVIVE | ✅ 2026-12-05 (v0.14.0) |
| R21 | Poké Ball and catching: Gen 1 formula, toss and shakes, nickname, Pokédex entry, party or PC | ✅ 2026-12-06 (v0.15.0) |
| R22 | Status screen (STATS) in battle and from the START menu, the party menu from the START menu (reordering, field moves) | ✅ 2026-12-06 (v0.16.0) |
| R23 | Bag from the START menu: USE / TOSS, medicine, vitamins, Rare Candy with evolution, Softboiled | ✅ 2026-12-07 (v0.17.0) |
| R24 | Trainer battles (party, picture, AI, switching Pokémon, prize money) and the rival battle in the lab | ✅ 2026-12-08 (v0.18.0) |
| R25 | Trainers on the map (`CheckTrainerSight`, talking to trainers); “Next opponent” in the launcher | ✅ 2026-12-09 (v0.19.0) |
| R26 | The parcel from Viridian Mart, Oak's Pokédex, the old man blocking Viridian City, healing at mom's | ✅ 2026-12-10 (v0.20.0) |
| R27 | Shops (BUY / SELL / QUIT, prices, half price when selling), the Pokédex from the START menu (list, DATA, CRY), Oak's Pokédex rating | ✅ 2026-12-10 (v0.21.0) |
| R28 | AREA in the Pokédex: the region map with the species' nests (`LoadTownMap_Nest`) | ✅ 2026-12-11 (v0.22.0) |
| R29 | Real `.sav` files: Save, Load, CONTINUE (validated) | ✅ 2026-12-12 (v0.23.0) |
| R30 | Remembered launcher settings; `RustRed.sav` validated at startup | ✅ 2026-12-12 (v0.24.0) |
| R31 | Save editor: live game and `.sav` file, names, money, party (apply, add, heal, delete) | ✅ 2026-12-13 (v0.25.0) |
| R32 | “Next game steps” queue (61 steps from the intro to the Hall of Fame) and “Next interaction” | ✅ 2026-12-15 (v0.26.0) |
| R33 | Walkthrough (40 steps, non-modal window); numbered saves and save picker (D98) | ✅ 2026-12-15 (v0.27.0) |
| R34 | F1 overlay, PAIN / BEST quality, 221 LOCATIONS, saves without overwriting | ✅ 2026-12-16 (v0.28.0) |
| R35 | Separate window with the same game (#10) | ✅ 2026-12-16 (v0.29.0) |
| R36 | TMs/HMs and evolution stones, TM names and prices | ✅ 2026-12-16 (v0.30.0) |
| R37 | Pokémon Centers, items on the map and hidden ones, Itemfinder | ✅ 2026-12-16 (v0.31.0) |
| R38 | PCs: Pokémon boxes, item storage, Oak's rating; clearing the save | ✅ 2026-12-17 (v0.32.0) |
| R39 | The remaining items: Escape Rope, Repel, X…, Poké Doll, Poké Flute, PP Up and Ether, EXP. ALL | ✅ 2026-12-18 (v0.33.0) |
| R40 | Trainer card with badges, the TOWN MAP item | ✅ 2026-12-18 (v0.34.0) |
| R41 | Field moves: Cut, Strength, Flash, Dig, Teleport; holes in dungeons | ✅ 2026-12-18 (v0.35.0) |
| R42 | Bicycle, Surf, Fly and fishing rods | ✅ 2026-12-19 (v0.36.0) |
| R43 | In-game trades with the animation, hidden texts, elevator, switch and map block replacement | ✅ 2026-12-19 (v0.37.0) |
| R44 | Oak's aides, Pokédex page from the map, spinning arrow tiles, binoculars, Bill's PC, fossils, school | ✅ 2026-12-19 |
| RB | Choosing the Red / Blue version (additional task) | planned |

### Installation

The files are in [Releases](https://github.com/PainPorsche/RustRed/releases) together with `SHA256SUMS` and a build
provenance attestation:

```
shasum -a 256 -c SHA256SUMS
gh attestation verify rustred-<version>-macos-universal.tar.gz --repo PainPorsche/RustRed
```

The game data (pret/pokered) is not in the package. On the first run click “Run game”, then **“Download game data”**:
the program downloads the pret/pokered archive from github.com (pinned commit `3c81434`), checks every file's SHA-256 and
stores it in the data directory: macOS `~/Library/Application Support/RustRed/pokered`, Windows
`%APPDATA%\RustRed\pokered`, Linux `~/.local/share/RustRed/pokered`. The `scripts/pobierz-pokered.sh` script (Windows:
`.ps1`) from the package does the same.

### Building

Requires Rust 1.100.0 (via [rustup](https://rustup.rs); the version is selected by `rust-toolchain.toml`).

```
git clone https://github.com/PainPorsche/RustRed.git
cd RustRed
scripts/pobierz-pokered.sh pokered  # Windows: powershell -ExecutionPolicy Bypass -File scripts\pobierz-pokered.ps1 pokered
cargo build --release
POKERED_DIR=$PWD/pokered cargo test --workspace
```

The `scripts/pobierz-pokered.sh` script clones [pret/pokered](https://github.com/pret/pokered) and checks out commit
`3c814341c81307b3193a9ea890ff3a197b09b4e3`, which RustRed is built against (and verifies it after download); without an
argument it writes to the data directory (like the button in the program). The clone alone is enough — building pokered
is not needed to play.

The `pokered/` directory is in `.gitignore`. Building the ROM in pokered (`make red`, needs [rgbds](https://rgbds.gbdev.io))
is only needed to record new golden traces with the `rustred-golden` developer tool; the ROM never goes into the repository
(it only holds input scripts and CSV files with numbers, `crates/core/tests/golden/`):

```
cargo run --release -p rustred-golden -- nagraj --skrypt crates/core/tests/golden/route1.wej --out crates/core/tests/golden/route1.csv
```

Window screenshot for comparison with the design references (development build only, file in `zrzuty/`, outside git):
`RUSTRED_ZRZUT=light_pl cargo run -p rustred-launcher --features zrzuty` (options: `RUSTRED_MOTYW=ciemny`,
`RUSTRED_JEZYK=en`, `RUSTRED_OKNO=ustawienia|o_projekcie`, `RUSTRED_GRA=1`, `RUSTRED_PRZEWIN=1`).

On Linux the window needs the system X11/Wayland and OpenGL libraries (usually present in a desktop environment).

### Network connections

Only one, on an explicit click: the **“Download game data”** button (shown when the data is missing) downloads over
HTTPS the archive `https://codeload.github.com/pret/pokered/tar.gz/3c814341c81307b3193a9ea890ff3a197b09b4e3` — no
redirects, no telemetry, no background connections (D61). Every file is checked with SHA-256 against a list built into
the program before it reaches the disk. Otherwise the program does not connect to the network; `deny.toml` (checked in CI)
allows `ureq`/`rustls` only in the program window and bans other network crates. Building downloads dependencies from
crates.io through `cargo`: the program uses `png` (PNG decoder/encoder), `eframe`/`egui` (the window; without clipboard,
links or egui's own state saving) and `ureq`, `rustls`, `flate2`, `tar`, `sha2` (downloading the game data); the tests also use
`proptest` and `tempfile`; the `rustred-golden` developer tool uses the `boytacean` emulator (not shipped in releases).
Every dependency is justified in [docs/DECYZJE.md](docs/DECYZJE.md). The `scripts/pobierz-pokered.sh` script (run
manually) does `git clone` from github.com (pret/pokered).

### Undoing changes

The window writes only `ustawienia.txt` (when a setting changes), `kroki.txt` and `walkthrough.txt` (queue and
Walkthrough progress), a new `RustRed-NNNN.sav` (after every SAVE) and the `.sav` file you
choose in the “Save viewer” (“Save” button), and `rustred-headless` only writes the PNG file given to
`--out`. The downloaded game data lives in the data directory (`~/Library/Application Support/RustRed` on macOS,
`%APPDATA%\RustRed` on Windows, `~/.local/share/RustRed` on Linux) — removing that directory undoes everything.
Persistent settings and saves live there too. The program does not change system settings and
does not install services or extensions.

### Security and standards

pokered files, `.sav` files, the settings file and paths chosen in a dialog are treated as **untrusted**.

| Threat | Protection |
|---|---|
| A malicious expression in a modified pokered hangs the program (CWE-400; in PyRed `9**9**9` via `eval`) | a custom RGBDS expression parser without `eval`, `checked_*` arithmetic, length and depth limits |
| A special or huge file (CWE-400, 770; in PyRed a FIFO hung `.sav` loading) | regular files only, a size limit per type, `.sav` exactly 32 KiB |
| A path outside the pokered directory (CWE-22, 59) | `canonicalize` and a check that the path stays inside |
| A corrupted `.sav` (CWE-20) | `CalcCheckSum` checksum and field ranges |
| Control characters from names in the console (CWE-150) | sanitised before printing |
| A truncated save, wrong permissions (CWE-732) | atomic writes, `0600` |

The program uses no `unsafe` (`#![forbid(unsafe_code)]` in every crate) and runs no shell or other processes.

**Standards and practices:**

- **Rust API Guidelines / rustdoc**: every function, struct and field documented (`missing_docs` and `missing_docs_in_private_items` are errors), warning-free `cargo doc` in CI.
- **OWASP Secure Coding Practices / CWE Top 25**: input validation and resource limits (table above); clippy forbids `unwrap`, `expect` and `panic` outside tests.
- **OpenSSF Scorecard**: actions pinned to SHAs, minimal workflow permissions, Dependabot (cargo and GitHub Actions), gitleaks, CodeQL (Rust and workflows).
- **NIST SSDF (SP 800-218) / SLSA**: committed `Cargo.lock`, Rust pinned in `rust-toolchain.toml`, `cargo-deny` (licenses, advisories, crates.io only) and `cargo-audit` (also weekly); `main` only accepts commits with green CI; releases built from a tag in GitHub Actions with `SHA256SUMS`, a provenance attestation and an SBOM (CycloneDX).
- **Tests**: `cargo test` on Linux, macOS and Windows; `proptest` tests for the parsers, security regression tests, and from stage R3 golden traces — a frame-by-frame comparison with an emulator.

Threat model (Polish): [docs/bezpieczenstwo/model-zagrozen.md](docs/bezpieczenstwo/model-zagrozen.md). Reporting a
vulnerability: [SECURITY.md](SECURITY.md). Not done yet: signed commits and tags, Apple notarization.

The full list of changes is in [CHANGELOG.md](CHANGELOG.md).

### Acknowledgements

- **[pret/pokered](https://github.com/pret/pokered)** — the Pokémon Red/Blue disassembly by the **pret** team and
  community. RustRed is rewritten from their `.asm` files, and the game data is loaded from a local copy of their
  repository. pokered files are **not** included in this repository.
- The launcher look comes from **Strings Finder** and **MacPeach** by the same author.

Pokémon © Nintendo, Creatures Inc., GAME FREAK inc. This is a non-commercial educational project, not affiliated with
these companies. The MIT license covers only the code in this repository.
