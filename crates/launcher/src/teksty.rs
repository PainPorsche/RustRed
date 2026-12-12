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
}

/// Napisy polskie.
const PL: Teksty = Teksty {
    odpal: "Odpal grę",
    odpal_opis: "Od ekranu copyright",
    zatrzymaj: "Zatrzymaj grę",
    zapisz: "Zapisz grę",
    zapisz_opis: "SAVE do RustRed.sav",
    wczytaj: "Wczytaj grę",
    wczytaj_opis: "Z pliku RustRed.sav",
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
    wl: "Wł.",
    wyl: "Wył.",
    skrot_ustawien: "Skrót: ⌘,  ·  Esc zamyka",
    opis: "Pokémon Red przenoszony z asemblera (pret/pokered) do Rusta.\n\n\
           Dane gry są czytane z dekompilacji pret/pokered — dziękujemy zespołowi pret.\n\
           Interfejs na wzór Strings Finder i MacPeach.",
    ok: "OK",
};

/// Napisy angielskie.
const EN: Teksty = Teksty {
    odpal: "Run game",
    odpal_opis: "From the copyright screen",
    zatrzymaj: "Stop game",
    zapisz: "Save game",
    zapisz_opis: "SAVE to RustRed.sav",
    wczytaj: "Load game",
    wczytaj_opis: "From RustRed.sav",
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
    wl: "On",
    wyl: "Off",
    skrot_ustawien: "Shortcut: ⌘,  ·  Esc closes",
    opis: "Pokémon Red being ported from assembly (pret/pokered) to Rust.\n\n\
           Game data is read from the pret/pokered disassembly — thanks to the pret team.\n\
           Interface modelled on Strings Finder and MacPeach.",
    ok: "OK",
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
}
