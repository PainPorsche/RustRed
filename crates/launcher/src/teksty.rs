//! Napisy interfejsu po polsku i po angielsku (teksty gry pochodzą z pokered i nie są tłumaczone).

/// Język interfejsu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Jezyk {
    /// Polski (domyślny).
    Pl,
    /// Angielski.
    En,
}

/// Wszystkie napisy okna.
#[derive(Debug)]
pub struct Teksty {
    /// Pozycja menu: uruchomienie gry (#1).
    pub odpal: &'static str,
    /// Opis pozycji „Odpal grę”.
    pub odpal_opis: &'static str,
    /// Pozycja menu: zatrzymanie gry (#5).
    pub zatrzymaj: &'static str,
    /// #2 Zapisz grę (ETAP R29).
    pub zapisz: &'static str,
    /// Opis #2.
    pub zapisz_opis: &'static str,
    /// #3 Wczytaj grę (ETAP R29).
    pub wczytaj: &'static str,
    /// Opis #3.
    pub wczytaj_opis: &'static str,
    /// Komunikat konsoli: #2/#3 bez działającej gry.
    pub zapis_bez_gry: &'static str,
    /// Konsola: ustawienia z pliku częściowo pominięte (po napisie liczba linii).
    pub ustawienia_pominiete: &'static str,
    /// Konsola: błąd odczytu albo zapisu pliku ustawień (po napisie opis błędu).
    pub ustawienia_blad: &'static str,
    /// Opis pozycji „Zatrzymaj grę”.
    pub zatrzymaj_opis: &'static str,
    /// Pauza (#6).
    pub pauza: &'static str,
    /// Wznowienie po pauzie (#6).
    pub graj_dalej: &'static str,
    /// #16 Dzika walka (spotkanie z losowym slotem bieżącej mapy).
    pub dzika_walka: &'static str,
    /// #18 Następny dziki (kolejne pole trawy bieżącej mapy).
    pub nastepny_dziki: &'static str,
    /// #17+ Następny przeciwnik (kolejny niepokonany trener bieżącej mapy, ETAP R25).
    pub nastepny_przeciwnik: &'static str,
    /// Etykietka otwierająca Ustawienia.
    pub ustawienia: &'static str,
    /// Tytuł okna Ustawień.
    pub ustawienia_tytul: &'static str,
    /// O projekcie.
    pub o_projekcie: &'static str,
    /// Zakończ.
    pub zakoncz: &'static str,
    /// Tytuł obszaru głównego (pierwsza część).
    pub tytul: &'static str,
    /// Tytuł obszaru głównego (druga część, w kolorze akcentu).
    pub tytul_akcent: &'static str,
    /// Podtytuł obszaru głównego.
    pub podtytul: &'static str,
    /// Nagłówek sekcji gry.
    pub gra: &'static str,
    /// Podpowiedź sterowania pod nagłówkiem gry.
    pub sterowanie: &'static str,
    /// Ekran przed uruchomieniem gry.
    pub gra_nie_dziala: &'static str,
    /// Licznik klatek.
    pub klatki: &'static str,
    /// Nagłówek konsoli (#23).
    pub konsola: &'static str,
    /// Czyszczenie konsoli.
    pub wyczysc: &'static str,
    /// Pusta konsola.
    pub pusta_konsola: &'static str,
    /// Nagłówek listy LOKACJI (#21).
    pub lokacje: &'static str,
    /// Podpowiedź pod nagłówkiem LOKACJI.
    pub lokacje_opis: &'static str,
    /// Podpowiedź wyszukiwarki.
    pub szukaj: &'static str,
    /// Liczba miejsc w grupie: formy dla 1, 2–4, 5+.
    pub miejsca: [&'static str; 3],
    /// Grupa map bez wejścia ze świata.
    pub inne: &'static str,
    /// Nic nie pasuje do wyszukiwania.
    pub brak_lokacji: &'static str,
    /// Znacznik bieżącej mapy.
    pub teraz: &'static str,
    /// Informacja, gdy gra nie działa.
    pub lokacje_po_starcie: &'static str,
    /// Karta stanu: brak gry.
    pub brak_stanu: &'static str,
    /// Wiersz „Status”.
    pub status: &'static str,
    /// Status: działa.
    pub dziala: &'static str,
    /// Status: zatrzymana.
    pub zatrzymana: &'static str,
    /// Status: wątek gry nie znalazł danych pokered.
    pub brak_danych: &'static str,
    /// Pole gry przy braku danych: co zrobić (dwie linie).
    pub brak_danych_opis: [&'static str; 2],
    /// Przycisk pobierania danych gry (D61).
    pub pobierz_dane: &'static str,
    /// Pobieranie w toku (przed liczbą MB).
    pub pobieranie: &'static str,
    /// Druga linia w trakcie pobierania.
    pub pobieranie_opis: &'static str,
    /// Pierwsza linia po błędzie pobierania.
    pub blad_pobierania: &'static str,
    /// Wiersz „Pozycja”.
    pub pozycja: &'static str,
    /// Wiersz `wLastMap`.
    pub last_map: &'static str,
    /// Wiersz „Mapy w pokered”.
    pub mapy: &'static str,
    /// Prędkość (#9).
    pub predkosc: &'static str,
    /// Powiększenie (#12).
    pub powiekszenie: &'static str,
    /// Opis trybu PAIN obok przełącznika (nazwy trybów są stałe we wszystkich językach).
    pub opis_pain: &'static str,
    /// Opis trybu PORSCHE obok przełącznika.
    pub opis_porsche: &'static str,
    /// Opis, gdy przyspieszacze ustawiono w Ustawieniach osobno (ani PAIN, ani PORSCHE).
    pub opis_wlasne: &'static str,
    /// #24 Szybki tekst.
    pub szybki_tekst: &'static str,
    /// #27 Szybkie walki.
    pub szybkie_walki: &'static str,
    /// #28 Przyspieszenie animacji ataków.
    pub animacje: &'static str,
    /// #29 A pomija przejście, animacje i pasek HP.
    pub a_pomija: &'static str,
    /// Przyspieszacz włączony.
    pub wl: &'static str,
    /// Przyspieszacz wyłączony.
    pub wyl: &'static str,
    /// Stopka okna Ustawień.
    pub skrot_ustawien: &'static str,
    /// Treść okna „O projekcie” (bez nazwy, wersji i autora).
    pub opis: &'static str,
    /// Przycisk zamykający okno „O projekcie”.
    pub ok: &'static str,
    /// Edytor save'ów #19 (ETAP R31).
    pub edytor: TekstyEdytora,
    /// Kolejka „Następne kroki gry” (ETAP R32).
    pub kroki: TekstyKrokow,
    /// Walkthrough #4 (ETAP R33).
    pub walkthrough: TekstyWalkthrough,
    /// Okno wyboru zapisu #3 (ETAP R33, D98).
    pub wybor_zapisu: TekstyWyboruZapisu,
    /// #25 Ustawienia: jakość obrazu PAIN / BEST (ETAP R34; PyRed `settings_window.py`).
    pub jakosc: &'static str,
    /// Nakładka debugowania F1 (#13, ETAP R34).
    pub nakladka: TekstyNakladki,
    /// Osobne okno gry #10 (ETAP R35).
    pub okno_gry: TekstyOknaGry,
}

/// Napisy osobnego okna gry (#10, ETAP R35).
#[derive(Debug)]
pub struct TekstyOknaGry {
    /// Etykietka pod ekranem gry (PyRed `osobne_okno`, `app.py:84`).
    pub otworz: &'static str,
    /// Etykietka powrotu w oknie gry i w miejscu ekranu w oknie głównym.
    pub powrot: &'static str,
    /// Miejsce ekranu w oknie głównym, gdy gra jest w osobnym oknie.
    pub gra_w_oknie: &'static str,
    /// Tytuł okna systemowego.
    pub tytul: &'static str,
}

/// Napisy nakładki debugowania F1 (#13, ETAP R34; jak PyRed `app.py` i `hud_lines` w `game.py`).
#[derive(Debug)]
pub struct TekstyNakladki {
    /// Pole wyboru pod ekranem gry.
    pub pole: &'static str,
    /// Legenda: zablokowane, warp, tabliczka, NPC, drzewo (Cut), ukryty obiekt — kolejność `DebugMark`.
    pub legenda: [&'static str; 6],
    /// HUD: mapa zewnętrzna / wewnętrzna.
    pub zewnetrzna: [&'static str; 2],
    /// HUD: „kafelek pod graczem”.
    pub pod_graczem: &'static str,
    /// HUD: dopisek, gdy gracz stoi na drzwiach.
    pub drzwi: &'static str,
    /// HUD: „przed graczem”.
    pub przed_graczem: &'static str,
    /// HUD: „kafelek”.
    pub kafelek: &'static str,
    /// HUD: pole przed graczem wolne / zablokowane.
    pub wolny: [&'static str; 2],
}

/// Napisy okna Walkthrough (#4, ETAP R33; treść jak `pyred/walkthrough.py`).
#[derive(Debug)]
pub struct TekstyWalkthrough {
    /// Pozycja menu panelu bocznego i tytuł okna systemowego.
    pub pozycja: &'static str,
    /// Opis pozycji menu.
    pub pozycja_opis: &'static str,
    /// Tytuł okna (pierwsza część).
    pub tytul: &'static str,
    /// Tytuł okna (druga część, w kolorze akcentu).
    pub tytul_akcent: &'static str,
    /// Podsumowanie: „N z M kroków” (`{}` — ukończone, `{}` — wszystkie).
    pub z_krokow: [&'static str; 2],
    /// Podsumowanie: następny krok (po napisie treść kroku).
    pub teraz: &'static str,
    /// Podsumowanie: wszystko ukończone.
    pub wszystko: &'static str,
    /// Podpowiedź pod podsumowaniem.
    pub opis: &'static str,
    /// Nagłówek sekcji siatki postępu.
    pub postep: &'static str,
    /// Link „od nowa” przy nagłówku postępu.
    pub od_nowa: &'static str,
    /// Legenda siatki: lewa strona.
    pub mniej: &'static str,
    /// Legenda siatki: prawa strona.
    pub wiecej: &'static str,
    /// Konsola: błąd pliku `walkthrough.txt` (po napisie opis).
    pub blad_pliku: &'static str,
    /// Nazwy rozdziałów (`rustred_core::walkthrough::WALKTHROUGH`).
    pub rozdzialy: [&'static str; LICZBA_ROZDZIALOW],
    /// Treść kroków w kolejności rozdziałów.
    pub kroki: [&'static str; LICZBA_KROKOW_WALKTHROUGH],
}

/// Liczba rozdziałów walkthrough (zgodność z tabelą sprawdza test).
pub const LICZBA_ROZDZIALOW: usize = 12;
/// Liczba kroków walkthrough (zgodność z tabelą sprawdza test).
pub const LICZBA_KROKOW_WALKTHROUGH: usize = 40;

/// Napisy okna wyboru zapisu (#3 Wczytaj grę, ETAP R33, D98).
#[derive(Debug)]
pub struct TekstyWyboruZapisu {
    /// Tytuł okna systemowego.
    pub okno: &'static str,
    /// Tytuł (pierwsza część).
    pub tytul: &'static str,
    /// Tytuł (druga część, w kolorze akcentu).
    pub tytul_akcent: &'static str,
    /// Podpowiedź pod tytułem.
    pub opis: &'static str,
    /// Przejście do katalogu danych programu.
    pub katalog_danych: &'static str,
    /// Przejście do katalogu nadrzędnego.
    pub w_gore: &'static str,
    /// Odświeżenie listy.
    pub odswiez: &'static str,
    /// Wczytanie wybranego pliku do gry.
    pub wczytaj: &'static str,
    /// Pusty katalog (bez zapisów i podkatalogów).
    pub pusto: &'static str,
    /// Błąd odczytu katalogu (po napisie opis).
    pub blad_katalogu: &'static str,
    /// Nie wybrano pliku.
    pub wybierz: &'static str,
    /// Wczytanie wymaga działającej gry.
    pub najpierw_gra: &'static str,
    /// Wysłano prośbę o wczytanie (po napisie nazwa pliku).
    pub wczytuje: &'static str,
    /// Najnowszy zapis (znacznik przy pliku).
    pub najnowszy: &'static str,
    /// Zapis poprawny.
    pub ok: &'static str,
    /// Plik bez zapisu albo uszkodzony.
    pub uszkodzony: &'static str,
    /// Odznaki (przed liczbą).
    pub odznaki: &'static str,
    /// Czas gry (przed godzinami).
    pub czas: &'static str,
    /// Czas modyfikacji: przed chwilą.
    pub przed_chwila: &'static str,
    /// Czas modyfikacji: minuty, godziny, dni temu (po liczbie).
    pub temu: [&'static str; 3],
}

/// Napisy kolejki „Następne kroki gry” (#11 + #17 + #20, ETAP R32; nazwy jak w PyRed `app.py` „TELEPORTY”).
#[derive(Debug)]
pub struct TekstyKrokow {
    /// Nagłówek sekcji.
    pub naglowek: &'static str,
    /// Podpowiedź pod nagłówkiem.
    pub opis: &'static str,
    /// Etykieta listy wykonanych kroków.
    pub wykonane: &'static str,
    /// Wyczyszczenie listy wykonanych.
    pub od_nowa: &'static str,
    /// Dopisek przy kroku, którego logiki gra jeszcze nie ma.
    pub nie_dziala: &'static str,
    /// #17 „Następna interakcja” (pierwszy krok kolejki).
    pub nastepna_interakcja: &'static str,
    /// Wszystkie kroki wykonane.
    pub koniec: &'static str,
    /// Konsola: błąd odczytu albo zapisu `kroki.txt` (po napisie opis).
    pub blad_pliku: &'static str,
    /// Nazwy kroków w kolejności `rustred_core::story::STORY_STEPS`.
    pub nazwy: [&'static str; LICZBA_KROKOW],
}

/// Liczba kroków kolejki (`rustred_core::story::STORY_STEPS`; zgodność sprawdza test).
pub const LICZBA_KROKOW: usize = 61;

/// Napisy edytora save'ów #19 (ETAP R31; nazwy jak w PyRed `save_editor.py`).
#[derive(Debug)]
pub struct TekstyEdytora {
    /// Etykietka pod obrazem gry i pierwsza część tytułu okna.
    pub podglad: &'static str,
    /// Tytuł okna (pierwsza część).
    pub tytul: &'static str,
    /// Tytuł okna (druga część, w kolorze akcentu).
    pub tytul_akcent: &'static str,
    /// E1: źródło „Gra na żywo”.
    pub na_zywo: &'static str,
    /// E1: źródło „Plik .sav…”.
    pub plik: &'static str,
    /// E2.
    pub wczytaj_do_gry: &'static str,
    /// E3.
    pub zapisz: &'static str,
    /// Podpowiedź pola ścieżki pliku.
    pub sciezka: &'static str,
    /// Otwarcie pliku z pola ścieżki.
    pub otworz: &'static str,
    /// E8: pole imienia gracza.
    pub gracz: &'static str,
    /// E8: pole imienia rywala.
    pub rywal: &'static str,
    /// E8: pole pieniędzy.
    pub pieniadze: &'static str,
    /// Pozycja gracza.
    pub pozycja: &'static str,
    /// Liczba odznak (po liczbie).
    pub odznaki: &'static str,
    /// Suma kontrolna poprawna.
    pub suma_ok: &'static str,
    /// Suma kontrolna niepoprawna.
    pub suma_zla: &'static str,
    /// W pliku nie ma zapisu (brak imienia).
    pub brak_zapisu: &'static str,
    /// Nagłówek drużyny.
    pub druzyna: &'static str,
    /// Nagłówek edycji.
    pub edycja: &'static str,
    /// Pusty slot drużyny.
    pub pusty_slot: &'static str,
    /// Skrót poziomu.
    pub poz: &'static str,
    /// Pole gatunku (E7, E9).
    pub gatunek: &'static str,
    /// Pole poziomu.
    pub poziom: &'static str,
    /// Pole ruchu (po napisie numer).
    pub ruch: &'static str,
    /// E4: zastosuj do zajętego slotu.
    pub zastosuj: &'static str,
    /// E4: dodaj do pustego slotu.
    pub dodaj: &'static str,
    /// E5.
    pub ulecz: &'static str,
    /// E6.
    pub usun: &'static str,
    /// Opis przy źródle „Gra na żywo”.
    pub opis_na_zywo: &'static str,
    /// Opis przy źródle „Plik .sav…”.
    pub opis_plik: &'static str,
    /// Podpowiedź wyszukiwarki list (E9).
    pub szukaj: &'static str,
    /// Dane pokered się wczytują.
    pub ladowanie: &'static str,
    /// Błąd danych pokered (po napisie opis).
    pub blad_danych: &'static str,
    /// Akcja wymaga działającej gry.
    pub najpierw_gra: &'static str,
    /// Czekanie na migawkę z gry.
    pub czekam: &'static str,
    /// Wybór pliku.
    pub wybierz_plik: &'static str,
    /// „Wczytaj do gry” tylko ze źródła plikowego.
    pub tylko_plik: &'static str,
    /// Plik zapisany (po napisie ścieżka).
    pub zapisano: &'static str,
    /// Plik otwarty (po napisie ścieżka).
    pub otwarto: &'static str,
    /// Zapis wysłany do gry.
    pub wyslano: &'static str,
    /// Błąd (po napisie opis).
    pub blad: &'static str,
    /// E8: złe imię.
    pub blad_imie: &'static str,
    /// E8: złe pieniądze.
    pub blad_pieniadze: &'static str,
    /// Zły gatunek.
    pub blad_gatunek: &'static str,
    /// Zły poziom.
    pub blad_poziom: &'static str,
    /// Zły ruch.
    pub blad_ruch: &'static str,
    /// Drużyna pełna albo pusty slot.
    pub blad_slot: &'static str,
}

/// Napisy polskie.
const PL: Teksty = Teksty {
    odpal: "Odpal grę",
    odpal_opis: "Od ekranu copyright",
    zatrzymaj: "Zatrzymaj grę",
    zapisz: "Zapisz grę",
    zapisz_opis: "Nowy plik RustRed-NNNN.sav",
    wczytaj: "Wczytaj grę",
    wczytaj_opis: "Wybierz zapis z listy",
    zapis_bez_gry: "Zapis i wczytanie działają w uruchomionej grze — najpierw ▶ Odpal grę.",
    ustawienia_pominiete: "[USTAWIENIA] Pominięte linie pliku ustawień (wartości domyślne): ",
    ustawienia_blad: "[USTAWIENIA] Plik ustawień: ",
    zatrzymaj_opis: "Zakończ działającą grę",
    pauza: "Pauza",
    graj_dalej: "Graj dalej",
    dzika_walka: "Dzika walka",
    nastepny_dziki: "Następny dziki",
    nastepny_przeciwnik: "Następny przeciwnik",
    ustawienia: "Ustawienia",
    ustawienia_tytul: "Ustawienia",
    o_projekcie: "O projekcie",
    zakoncz: "Zakończ",
    tytul: "Rust",
    tytul_akcent: "Red",
    podtytul: "Pokémon Red przeniesiony z dekompilacji pret/pokered do Rusta — klatka w klatkę jak na Game Boyu, \
               59,7275 kl./s.",
    gra: "GRA",
    sterowanie: "Strzałki/WASD — ruch · Z/J — A · X/K — B · Enter — START · Backspace/Shift — SELECT · spacja — 4×",
    gra_nie_dziala: "Gra nie działa — kliknij „Odpal grę”",
    klatki: "klatki",
    konsola: "KONSOLA GRY",
    wyczysc: "Wyczyść",
    pusta_konsola: "Tu pojawi się wyjście gry: wczytanie danych, teleporty, błędy…",
    lokacje: "LOKACJE",
    lokacje_opis: "Kliknij miejsce, aby się tam przenieść",
    szukaj: "np. pokecenter, gym, 2F, Cerulean",
    miejsca: ["miejsce", "miejsca", "miejsc"],
    inne: "Inne (tylko windy / teleporty)",
    brak_lokacji: "Nic nie pasuje do wyszukiwania",
    teraz: "● teraz",
    lokacje_po_starcie: "Lista pojawi się po uruchomieniu gry.",
    brak_stanu: "Jeszcze nie grano",
    status: "Status",
    dziala: "Działa",
    zatrzymana: "Zatrzymana",
    brak_danych: "Brak danych",
    brak_danych_opis: [
        "Brak danych gry (pret/pokered).",
        "Kliknij „Pobierz dane gry” — jedno pobranie z github.com.",
    ],
    pobierz_dane: "Pobierz dane gry",
    pobieranie: "Pobieranie danych gry…",
    pobieranie_opis: "github.com/pret/pokered — każdy plik sprawdzany SHA-256",
    blad_pobierania: "Pobieranie nie powiodło się:",
    pozycja: "Pozycja",
    last_map: "wLastMap",
    mapy: "Mapy w pokered",
    predkosc: "Prędkość (trzymana spacja = 4×)",
    powiekszenie: "Powiększenie obrazu gry",
    opis_pain: "1:1 z Game Boyem, bez przyspieszeń",
    opis_porsche: "wszystkie przyspieszenia: tekst, walki, animacje 4×, A pomija",
    opis_wlasne: "przyspieszenia wybrane w Ustawieniach",
    szybki_tekst: "Szybki tekst",
    szybkie_walki: "Szybkie walki (tekst sam przechodzi dalej)",
    animacje: "Przyspieszenie animacji ataków",
    a_pomija: "A pomija przejście, animacje i pasek HP",
    jakosc: "Jakość obrazu (BEST = palety Super Game Boya)",
    nakladka: TekstyNakladki {
        pole: "Nakładka debugowania (F1)",
        legenda: [
            "zablokowane",
            "warp",
            "tabliczka",
            "NPC",
            "drzewo (Cut)",
            "ukryty obiekt",
        ],
        zewnetrzna: ["zewnętrzna", "wewnętrzna"],
        pod_graczem: "kafelek pod graczem",
        drzwi: "DRZWI",
        przed_graczem: "przed graczem",
        kafelek: "kafelek",
        wolny: ["wolny", "zablokowany"],
    },
    okno_gry: TekstyOknaGry {
        otworz: "Osobne okno",
        powrot: "Wróć do launchera",
        gra_w_oknie: "Gra działa w osobnym oknie",
        tytul: "RustRed — gra",
    },
    wl: "Wł.",
    wyl: "Wył.",
    skrot_ustawien: "Skrót: ⌘,  ·  Esc zamyka",
    opis: "Pokémon Red przenoszony z asemblera (pret/pokered) do Rusta.\n\n\
           Dane gry są czytane z dekompilacji pret/pokered — dziękujemy zespołowi pret.\n\
           Interfejs na wzór Strings Finder i MacPeach.",
    ok: "OK",
    edytor: TekstyEdytora {
        podglad: "Podgląd save'ów",
        tytul: "Podgląd",
        tytul_akcent: "save'ów",
        na_zywo: "Gra na żywo",
        plik: "Plik .sav…",
        wczytaj_do_gry: "Wczytaj do gry",
        zapisz: "Zapisz",
        sciezka: "Ścieżka pliku .sav",
        otworz: "Otwórz",
        gracz: "Gracz",
        rywal: "Rywal",
        pieniadze: "Pieniądze ¥",
        pozycja: "Pozycja",
        odznaki: "odznaki",
        suma_ok: "suma kontrolna OK",
        suma_zla: "suma kontrolna NIEPOPRAWNA",
        brak_zapisu: "brak zapisu w pliku",
        druzyna: "DRUŻYNA",
        edycja: "EDYCJA",
        pusty_slot: "— pusty slot —",
        poz: "poz.",
        gatunek: "Gatunek",
        poziom: "Poziom",
        ruch: "Ruch ",
        zastosuj: "Zastosuj",
        dodaj: "Dodaj do slotu",
        ulecz: "Ulecz",
        usun: "Usuń",
        opis_na_zywo: "Zmiany działają od razu w uruchomionej grze (gdy gracz stoi na mapie).",
        opis_plik: "Zmiany trafią do pliku po kliknięciu „Zapisz”.",
        szukaj: "Szukaj…",
        ladowanie: "Wczytuję dane pokered…",
        blad_danych: "Błąd danych pokered: ",
        najpierw_gra: "Najpierw uruchom grę (▶ Odpal grę).",
        czekam: "Czekam na grę — gracz musi stać na mapie…",
        wybierz_plik: "Wpisz ścieżkę pliku .sav (32 KiB) i kliknij „Otwórz”.",
        tylko_plik: "„Wczytaj do gry” przenosi zapis z pliku — wybierz „Plik .sav…”.",
        zapisano: "Zapisano: ",
        otwarto: "Otwarto: ",
        wyslano: "Wysłano do gry — wykona się, gdy gracz stoi na mapie.",
        blad: "Błąd: ",
        blad_imie: "imię: 1–7 znaków z alfabetu gry",
        blad_pieniadze: "pieniądze: 0–999999",
        blad_gatunek: "nieznany gatunek",
        blad_poziom: "poziom: 1–100",
        blad_ruch: "wybierz co najmniej jeden ruch z listy",
        blad_slot: "drużyna pełna albo pusty slot",
    },
    kroki: TekstyKrokow {
        naglowek: "NASTĘPNE KROKI GRY",
        opis: "Kliknij — teleport na miejsce kroku z flagami wcześniejszych; krok przechodzi do „Wykonane”, pojawia się następny",
        wykonane: "Wykonane:",
        od_nowa: "od nowa",
        nie_dziala: "jeszcze nie działa",
        nastepna_interakcja: "Następna interakcja",
        koniec: "Wszystkie kroki wykonane — „od nowa” zaczyna listę od początku.",
        blad_pliku: "[KROKI] Błąd pliku kroki.txt: ",
        nazwy: [
            "Tytuł",
            "Menu",
            "Oak",
            "Imię",
            "Rywal",
            "Pokój Reda",
            "Wyjdź z domu",
            "Oak zatrzymuje cię w trawie",
            "Wybierz startera",
            "Walka z rywalem w laboratorium",
            "Route 1 do Viridian City",
            "Paczka w Viridian Mart",
            "Paczka dla Oaka",
            "Pokédex",
            "Mapa od Daisy",
            "Rywal na Route 22",
            "Viridian Forest",
            "Pewter City",
            "Brock — Boulder Badge",
            "Mt. Moon",
            "Skamielina w Mt. Moon",
            "Cerulean City",
            "Rywal w Cerulean City",
            "Misty — Cascade Badge",
            "Nugget Bridge",
            "Bill — S.S. Ticket",
            "Złodziej Rocket w Cerulean",
            "Vermilion City",
            "S.S. Anne — HM01 Cut",
            "Lt. Surge — Thunder Badge",
            "Rock Tunnel",
            "Lavender Town",
            "Celadon City",
            "Erika — Rainbow Badge",
            "Rocket Hideout — Silph Scope",
            "Rywal w Pokémon Tower",
            "Duch Marowak",
            "Mr. Fuji",
            "Poké Flute",
            "Snorlax",
            "Fuchsia City",
            "Koga — Soul Badge",
            "Safari Zone — HM03 Surf",
            "Złote zęby — HM04 Strength",
            "Napój dla strażników Saffron",
            "Rywal w Silph Co.",
            "Giovanni w Silph Co.",
            "Sabrina — Marsh Badge",
            "Cinnabar Island",
            "Pokémon Mansion — Secret Key",
            "Blaine — Volcano Badge",
            "Giovanni — Earth Badge",
            "Rywal na Route 22 (drugi raz)",
            "Route 23 i Victory Road",
            "Indigo Plateau",
            "Lorelei",
            "Bruno",
            "Agatha",
            "Lance",
            "Mistrz — rywal",
            "Hall of Fame",
        ],
    },
    walkthrough: TekstyWalkthrough {
        pozycja: "Walkthrough",
        pozycja_opis: "40 kroków fabuły",
        tytul: "Walk",
        tytul_akcent: "through",
        z_krokow: ["z", "kroków"],
        teraz: "teraz: ",
        wszystko: "wszystko ukończone",
        opis: "Kroki zaliczają się same z flag gry i odwiedzonych map; kwadrat — odhacz ręcznie, „→ mapa” — teleport",
        postep: "POSTĘP",
        od_nowa: "od nowa",
        mniej: "Mniej",
        wiecej: "Więcej",
        blad_pliku: "[WALKTHROUGH] Błąd pliku walkthrough.txt: ",
        rozdzialy: [
            "Pallet Town",
            "Viridian City",
            "Viridian Forest i Pewter City",
            "Mt. Moon i Cerulean City",
            "Vermilion City",
            "Rock Tunnel i Lavender Town",
            "Celadon City",
            "Pokémon Tower",
            "Fuchsia City",
            "Saffron City",
            "Cinnabar Island",
            "Viridian Gym i Liga",
        ],
        kroki: [
            "Zejdź z pokoju i wyjdź z domu",
            "Idź na północ w trawę — Oak zabierze cię do laboratorium",
            "Wybierz startera w laboratorium Oaka",
            "Pierwsza walka z rywalem",
            "Route 1 na północ do Viridian City",
            "Odbierz paczkę dla Oaka w Viridian Mart",
            "Zanieś paczkę Oakowi",
            "Odbierz Pokédex",
            "Route 22: walka z rywalem (opcjonalnie)",
            "Route 2 do Viridian Forest",
            "Przejdź las do Pewter City",
            "Pokonaj Brocka — Boulder Badge",
            "Route 3 do Mt. Moon",
            "Wybierz skamielinę (Dome albo Helix)",
            "Dojdź do Cerulean City",
            "Pokonaj Misty — Cascade Badge",
            "Nugget Bridge i dom Billa — S.S. Ticket",
            "Underground Path do Vermilion City",
            "S.S. Anne: kapitan da HM01 Cut",
            "Pokonaj Lt. Surge'a — Thunder Badge",
            "Route 9 i Rock Tunnel",
            "Dojdź do Lavender Town",
            "Route 8 i podziemne przejście do Celadon City",
            "Pokonaj Erikę — Rainbow Badge",
            "Rocket Hideout pod Game Corner — Silph Scope",
            "Uratuj Mr. Fuji z Pokémon Tower",
            "Odbierz Poké Flute",
            "Obudź Snorlaxa (Route 12 albo 16)",
            "Dojdź do Fuchsia City",
            "Pokonaj Kogę — Soul Badge",
            "Safari Zone — HM03 Surf",
            "Złote zęby dla Wardena — HM04 Strength",
            "Silph Co.: pokonaj Giovanniego",
            "Pokonaj Sabrinę — Marsh Badge",
            "Surfuj do Cinnabar Island",
            "Pokonaj Blaine'a — Volcano Badge",
            "Pokonaj Giovanniego — Earth Badge",
            "Route 23 i Victory Road",
            "Elite Four: Lorelei, Bruno, Agatha, Lance",
            "Pokonaj mistrza — rywala",
        ],
    },
    wybor_zapisu: TekstyWyboruZapisu {
        okno: "Wczytaj grę",
        tytul: "Wczytaj",
        tytul_akcent: "zapis",
        opis: "Każdy zapis to nowy plik RustRed-NNNN.sav; start gry bierze najnowszy. Wybierz plik .sav i „Wczytaj do gry”",
        katalog_danych: "Katalog danych",
        w_gore: "W górę",
        odswiez: "Odśwież",
        wczytaj: "Wczytaj do gry",
        pusto: "Brak zapisów .sav i podkatalogów",
        blad_katalogu: "Nie można odczytać katalogu: ",
        wybierz: "Wybierz plik .sav z listy.",
        najpierw_gra: "Wczytanie działa w uruchomionej grze — najpierw ▶ Odpal grę.",
        wczytuje: "Wczytuję — gra wejdzie na mapę z zapisu, gdy gracz stoi na mapie: ",
        najnowszy: "najnowszy",
        ok: "zapis OK",
        uszkodzony: "brak zapisu albo uszkodzony",
        odznaki: "odznaki:",
        czas: "czas gry",
        przed_chwila: "przed chwilą",
        temu: ["min temu", "godz. temu", "dni temu"],
    },
};

/// Napisy angielskie.
const EN: Teksty = Teksty {
    odpal: "Run game",
    odpal_opis: "From the copyright screen",
    zatrzymaj: "Stop game",
    zapisz: "Save game",
    zapisz_opis: "New file RustRed-NNNN.sav",
    wczytaj: "Load game",
    wczytaj_opis: "Pick a save from the list",
    zapis_bez_gry: "Save and load work in a running game — click ▶ Run game first.",
    ustawienia_pominiete: "[SETTINGS] Skipped lines in the settings file (defaults used): ",
    ustawienia_blad: "[SETTINGS] Settings file: ",
    zatrzymaj_opis: "End the running game",
    pauza: "Pause",
    graj_dalej: "Continue",
    dzika_walka: "Wild battle",
    nastepny_dziki: "Next wild",
    nastepny_przeciwnik: "Next opponent",
    ustawienia: "Settings",
    ustawienia_tytul: "Settings",
    o_projekcie: "About",
    zakoncz: "Quit",
    tytul: "Rust",
    tytul_akcent: "Red",
    podtytul: "Pokémon Red ported from the pret/pokered disassembly to Rust — frame for frame like the Game Boy, \
               59.7275 fps.",
    gra: "GAME",
    sterowanie: "Arrows/WASD — move · Z/J — A · X/K — B · Enter — START · Backspace/Shift — SELECT · Space — 4×",
    gra_nie_dziala: "The game is not running — click “Run game”",
    klatki: "frames",
    konsola: "GAME CONSOLE",
    wyczysc: "Clear",
    pusta_konsola: "Game output shows up here: data loading, teleports, errors…",
    lokacje: "LOCATIONS",
    lokacje_opis: "Click a place to teleport there",
    szukaj: "e.g. pokecenter, gym, 2F, Cerulean",
    miejsca: ["place", "places", "places"],
    inne: "Other (elevators / teleports only)",
    brak_lokacji: "Nothing matches the search",
    teraz: "● now",
    lokacje_po_starcie: "The list appears once the game runs.",
    brak_stanu: "Not played yet",
    status: "Status",
    dziala: "Running",
    zatrzymana: "Stopped",
    brak_danych: "No game data",
    brak_danych_opis: [
        "No game data (pret/pokered).",
        "Click “Download game data” — a single download from github.com.",
    ],
    pobierz_dane: "Download game data",
    pobieranie: "Downloading game data…",
    pobieranie_opis: "github.com/pret/pokered — every file checked with SHA-256",
    blad_pobierania: "Download failed:",
    pozycja: "Position",
    last_map: "wLastMap",
    mapy: "Maps in pokered",
    predkosc: "Speed (hold Space = 4×)",
    powiekszenie: "Game screen zoom",
    opis_pain: "1:1 with the Game Boy, no speed-ups",
    opis_porsche: "all speed-ups: text, battles, 4× animations, A skips",
    opis_wlasne: "speed-ups chosen in Settings",
    szybki_tekst: "Instant text",
    szybkie_walki: "Quick battles (text advances by itself)",
    animacje: "Attack animation speed-up",
    a_pomija: "A skips transition, animations and HP bar",
    jakosc: "Image quality (BEST = Super Game Boy palettes)",
    nakladka: TekstyNakladki {
        pole: "Debug overlay (F1)",
        legenda: ["blocked", "warp", "sign", "NPC", "tree (Cut)", "hidden object"],
        zewnetrzna: ["outside", "inside"],
        pod_graczem: "tile under player",
        drzwi: "DOOR",
        przed_graczem: "in front of player",
        kafelek: "tile",
        wolny: ["free", "blocked"],
    },
    okno_gry: TekstyOknaGry {
        otworz: "Separate window",
        powrot: "Back to launcher",
        gra_w_oknie: "Game in separate window",
        tytul: "RustRed — game",
    },
    wl: "On",
    wyl: "Off",
    skrot_ustawien: "Shortcut: ⌘,  ·  Esc closes",
    opis: "Pokémon Red being ported from assembly (pret/pokered) to Rust.\n\n\
           Game data is read from the pret/pokered disassembly — thanks to the pret team.\n\
           Interface modelled on Strings Finder and MacPeach.",
    ok: "OK",
    edytor: TekstyEdytora {
        podglad: "Save viewer",
        tytul: "Save",
        tytul_akcent: "Viewer",
        na_zywo: "Live game",
        plik: ".sav file…",
        wczytaj_do_gry: "Load into game",
        zapisz: "Save",
        sciezka: "Path to the .sav file",
        otworz: "Open",
        gracz: "Player",
        rywal: "Rival",
        pieniadze: "Money ¥",
        pozycja: "Position",
        odznaki: "badges:",
        suma_ok: "checksum OK",
        suma_zla: "checksum INVALID",
        brak_zapisu: "no save in the file",
        druzyna: "PARTY",
        edycja: "EDIT",
        pusty_slot: "— empty slot —",
        poz: "Lv.",
        gatunek: "Species",
        poziom: "Level",
        ruch: "Move ",
        zastosuj: "Apply",
        dodaj: "Add to slot",
        ulecz: "Heal",
        usun: "Delete",
        opis_na_zywo: "Changes apply to the running game at once (while the player stands on the map).",
        opis_plik: "Changes go to the file when you click “Save”.",
        szukaj: "Search…",
        ladowanie: "Loading pokered data…",
        blad_danych: "pokered data error: ",
        najpierw_gra: "Start the game first (▶ Run game).",
        czekam: "Waiting for the game — the player must stand on the map…",
        wybierz_plik: "Type the path of a .sav file (32 KiB) and click “Open”.",
        tylko_plik: "“Load into game” loads a save from a file — choose “.sav file…”.",
        zapisano: "Saved: ",
        otwarto: "Opened: ",
        wyslano: "Sent to the game — it runs while the player stands on the map.",
        blad: "Error: ",
        blad_imie: "name: 1–7 characters of the game alphabet",
        blad_pieniadze: "money: 0–999999",
        blad_gatunek: "unknown species",
        blad_poziom: "level: 1–100",
        blad_ruch: "choose at least one move from the list",
        blad_slot: "party full or empty slot",
    },
    kroki: TekstyKrokow {
        naglowek: "NEXT GAME STEPS",
        opis: "Click — teleport to the step with the flags of earlier steps; it moves to “Done” and the next one appears",
        wykonane: "Done:",
        od_nowa: "reset",
        nie_dziala: "not working yet",
        nastepna_interakcja: "Next interaction",
        koniec: "All steps done — “reset” starts the list again.",
        blad_pliku: "[STEPS] kroki.txt file error: ",
        nazwy: [
            "Title",
            "Menu",
            "Oak",
            "Name",
            "Rival",
            "Red's room",
            "Leave the house",
            "Oak stops you in the grass",
            "Choose a starter",
            "Rival battle in the lab",
            "Route 1 to Viridian City",
            "Parcel at Viridian Mart",
            "Parcel for Oak",
            "Pokédex",
            "Town Map from Daisy",
            "Rival on Route 22",
            "Viridian Forest",
            "Pewter City",
            "Brock — Boulder Badge",
            "Mt. Moon",
            "Fossil in Mt. Moon",
            "Cerulean City",
            "Rival in Cerulean City",
            "Misty — Cascade Badge",
            "Nugget Bridge",
            "Bill — S.S. Ticket",
            "Rocket thief in Cerulean",
            "Vermilion City",
            "S.S. Anne — HM01 Cut",
            "Lt. Surge — Thunder Badge",
            "Rock Tunnel",
            "Lavender Town",
            "Celadon City",
            "Erika — Rainbow Badge",
            "Rocket Hideout — Silph Scope",
            "Rival in Pokémon Tower",
            "Marowak ghost",
            "Mr. Fuji",
            "Poké Flute",
            "Snorlax",
            "Fuchsia City",
            "Koga — Soul Badge",
            "Safari Zone — HM03 Surf",
            "Gold teeth — HM04 Strength",
            "Drink for the Saffron guards",
            "Rival in Silph Co.",
            "Giovanni in Silph Co.",
            "Sabrina — Marsh Badge",
            "Cinnabar Island",
            "Pokémon Mansion — Secret Key",
            "Blaine — Volcano Badge",
            "Giovanni — Earth Badge",
            "Rival on Route 22 (second)",
            "Route 23 and Victory Road",
            "Indigo Plateau",
            "Lorelei",
            "Bruno",
            "Agatha",
            "Lance",
            "Champion — rival",
            "Hall of Fame",
        ],
    },
    walkthrough: TekstyWalkthrough {
        pozycja: "Walkthrough",
        pozycja_opis: "40 story steps",
        tytul: "Walk",
        tytul_akcent: "through",
        z_krokow: ["of", "steps"],
        teraz: "now: ",
        wszystko: "all done",
        opis: "Steps complete themselves from game flags and visited maps; square — tick by hand, “→ map” — teleport",
        postep: "PROGRESS",
        od_nowa: "reset",
        mniej: "Less",
        wiecej: "More",
        blad_pliku: "[WALKTHROUGH] walkthrough.txt file error: ",
        rozdzialy: [
            "Pallet Town",
            "Viridian City",
            "Viridian Forest and Pewter City",
            "Mt. Moon and Cerulean City",
            "Vermilion City",
            "Rock Tunnel and Lavender Town",
            "Celadon City",
            "Pokémon Tower",
            "Fuchsia City",
            "Saffron City",
            "Cinnabar Island",
            "Viridian Gym and the League",
        ],
        kroki: [
            "Go downstairs and leave the house",
            "Head north into the grass — Oak takes you to his lab",
            "Choose a starter in Oak's lab",
            "First rival battle",
            "Route 1 north to Viridian City",
            "Pick up Oak's parcel at Viridian Mart",
            "Bring the parcel to Oak",
            "Get the Pokédex",
            "Route 22: rival battle (optional)",
            "Route 2 to Viridian Forest",
            "Cross the forest to Pewter City",
            "Beat Brock — Boulder Badge",
            "Route 3 to Mt. Moon",
            "Choose a fossil (Dome or Helix)",
            "Reach Cerulean City",
            "Beat Misty — Cascade Badge",
            "Nugget Bridge and Bill's house — S.S. Ticket",
            "Underground Path to Vermilion City",
            "S.S. Anne: the captain gives HM01 Cut",
            "Beat Lt. Surge — Thunder Badge",
            "Route 9 and Rock Tunnel",
            "Reach Lavender Town",
            "Route 8 and the underground path to Celadon City",
            "Beat Erika — Rainbow Badge",
            "Rocket Hideout under the Game Corner — Silph Scope",
            "Rescue Mr. Fuji from Pokémon Tower",
            "Get the Poké Flute",
            "Wake Snorlax (Route 12 or 16)",
            "Reach Fuchsia City",
            "Beat Koga — Soul Badge",
            "Safari Zone — HM03 Surf",
            "Gold teeth for the Warden — HM04 Strength",
            "Silph Co.: beat Giovanni",
            "Beat Sabrina — Marsh Badge",
            "Surf to Cinnabar Island",
            "Beat Blaine — Volcano Badge",
            "Beat Giovanni — Earth Badge",
            "Route 23 and Victory Road",
            "Elite Four: Lorelei, Bruno, Agatha, Lance",
            "Beat the Champion — your rival",
        ],
    },
    wybor_zapisu: TekstyWyboruZapisu {
        okno: "Load game",
        tytul: "Load",
        tytul_akcent: "save",
        opis: "Every save is a new RustRed-NNNN.sav file; the game starts from the newest. Pick a .sav file and “Load into game”",
        katalog_danych: "Data folder",
        w_gore: "Up",
        odswiez: "Refresh",
        wczytaj: "Load into game",
        pusto: "No .sav saves or subfolders",
        blad_katalogu: "Cannot read the folder: ",
        wybierz: "Pick a .sav file from the list.",
        najpierw_gra: "Loading works in a running game — ▶ Run game first.",
        wczytuje: "Loading — the game enters the saved map when the player stands on a map: ",
        najnowszy: "newest",
        ok: "save OK",
        uszkodzony: "no save or damaged",
        odznaki: "badges",
        czas: "play time",
        przed_chwila: "just now",
        temu: ["min ago", "h ago", "days ago"],
    },
};

impl Jezyk {
    /// Napisy w tym języku.
    #[must_use]
    pub const fn teksty(self) -> &'static Teksty {
        match self {
            Self::Pl => &PL,
            Self::En => &EN,
        }
    }

    /// „N miejsc” z poprawną formą liczebnika.
    #[must_use]
    pub fn miejsca(self, n: usize) -> String {
        let [jedno, kilka, wiele] = self.teksty().miejsca;
        let (ostatnia, dwie) = (n % 10, n % 100);
        let forma = if n == 1 {
            jedno
        } else if self == Self::Pl && (2..=4).contains(&ostatnia) && !(12..=14).contains(&dwie) {
            kilka
        } else if self == Self::Pl {
            wiele
        } else {
            kilka
        };
        format!("{n} {forma}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liczebniki_po_polsku_i_angielsku() {
        assert_eq!(Jezyk::Pl.miejsca(1), "1 miejsce");
        assert_eq!(Jezyk::Pl.miejsca(3), "3 miejsca");
        assert_eq!(Jezyk::Pl.miejsca(12), "12 miejsc");
        assert_eq!(Jezyk::Pl.miejsca(22), "22 miejsca");
        assert_eq!(Jezyk::En.miejsca(1), "1 place");
        assert_eq!(Jezyk::En.miejsca(5), "5 places");
    }

    #[test]
    fn tresc_dla_kazdego_kroku_i_rozdzialu_walkthrough() {
        use rustred_core::walkthrough::WALKTHROUGH;
        assert_eq!(LICZBA_ROZDZIALOW, WALKTHROUGH.len());
        assert_eq!(
            LICZBA_KROKOW_WALKTHROUGH,
            WALKTHROUGH.iter().map(|c| c.steps.len()).sum::<usize>()
        );
        for jezyk in [Jezyk::Pl, Jezyk::En] {
            let w = &jezyk.teksty().walkthrough;
            assert!(
                w.kroki
                    .iter()
                    .chain(w.rozdzialy.iter())
                    .all(|n| !n.is_empty() && !n.chars().any(char::is_control))
            );
        }
    }

    #[test]
    fn nazwa_dla_kazdego_kroku_kolejki() {
        assert_eq!(LICZBA_KROKOW, rustred_core::story::STORY_STEPS.len());
        for jezyk in [Jezyk::Pl, Jezyk::En] {
            assert!(
                jezyk
                    .teksty()
                    .kroki
                    .nazwy
                    .iter()
                    .all(|n| !n.is_empty() && !n.chars().any(char::is_control))
            );
        }
    }
}
