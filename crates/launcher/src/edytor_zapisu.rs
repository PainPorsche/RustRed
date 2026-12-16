//! Edytor save'ów #19 (ETAP R31): model danych pliku `.sav` (SRAM 32 KiB) — imiona, pieniądze, pozycja i drużyna.
//!
//! Obraz SRAM pochodzi z pliku albo z migawki działającej gry ([`rustred_core::tools::editor_snapshot`]) i jest
//! **niezaufany**: każdy odczyt idzie przez `get()`, liczby są przycinane do zakresów, imiona dekodowane tylko przez
//! `charmap` gry (bez znaków sterujących, CWE-150). Zmiany liczą statystyki jak `CalcStat`, PP z danych ruchów,
//! leczenie jak `HealParty` + `RestoreBonusPP`; po każdej zmianie suma kontrolna jest liczona od nowa
//! (`CalcCheckSum`). Przed wczytaniem do gry [`Zapis::sprawdz_do_gry`] sprawdza sumę, gatunki, ruchy, poziomy
//! i pozycję na mapie (`docs/DECYZJE-MENU.md`, E2).

use rustred_core::data::{BaseStats, GameData};
use rustred_core::engine::battle::experience::calc_stat_with_exp;
use rustred_core::engine::menus::save::{
    NAME_LENGTH, S_GAME_DATA, S_MAIN_DATA, S_MAIN_DATA_CHECK_SUM, S_PARTY_DATA, SRAM_SIZE, W_MAIN_DATA_END,
    W_MAIN_DATA_START, W_PARTY_DATA_START, W_PLAYER_NAME, game_data_check_sum, sram_index, validate_sav,
};
use rustred_core::engine::pokemon::add_mon::{experience_for_level, write_moves_from_learnset};

/// Najwięcej znaków imienia gracza i rywala (E8: licznik 7 znaków, `PLAYER_NAME_LENGTH` − 1).
pub const DLUGOSC_IMIENIA: usize = 7;
/// Najwięcej pieniędzy (3 bajty BCD, E8).
pub const MAX_PIENIEDZY: u32 = 999_999;
/// `PARTY_LENGTH`.
pub const DLUGOSC_DRUZYNY: usize = 6;
/// `MAX_LEVEL`.
pub const MAX_POZIOM: u8 = 100;
/// `NUM_MOVES`.
pub const LICZBA_RUCHOW: usize = 4;

/// `PARTYMON_STRUCT_LENGTH`.
const MON: u16 = 44;
/// `wPartyCount`.
const W_PARTY_COUNT: u16 = W_PARTY_DATA_START;
/// `wPartySpecies`.
const W_PARTY_SPECIES: u16 = 0xD164;
/// `wPartyMon1`.
const W_PARTY_MON1: u16 = 0xD16B;
/// `wPartyMonOT`.
const W_PARTY_MON_OT: u16 = 0xD273;
/// `wPartyMonNicks`.
const W_PARTY_MON_NICKS: u16 = 0xD2B5;
/// `wPlayerMoney` (3 bajty BCD).
const W_PLAYER_MONEY: u16 = 0xD347;
/// `wRivalName`.
const W_RIVAL_NAME: u16 = 0xD34A;
/// `wObtainedBadges`.
const W_OBTAINED_BADGES: u16 = 0xD356;
/// `wPlayerID`.
const W_PLAYER_ID: u16 = 0xD359;
/// `wCurMap`.
const W_CUR_MAP: u16 = 0xD35E;
/// `wYCoord`.
const W_Y_COORD: u16 = 0xD361;
/// `wXCoord`.
const W_X_COORD: u16 = 0xD362;
/// Przesunięcia w strukturze Pokémona (`constants/pokemon_data_constants.asm`).
const MON_HP: u16 = 1;
/// `MON_BOX_LEVEL`.
const MON_BOX_LEVEL: u16 = 3;
/// `MON_STATUS`.
const MON_STATUS: u16 = 4;
/// `MON_TYPE1`.
const MON_TYPE1: u16 = 5;
/// `MON_CATCH_RATE`.
const MON_CATCH_RATE: u16 = 7;
/// `MON_MOVES`.
const MON_MOVES: u16 = 8;
/// `MON_OTID`.
const MON_OTID: u16 = 12;
/// `MON_EXP`.
const MON_EXP: u16 = 14;
/// `MON_HP_EXP` (5 słów EXP statystyk).
const MON_HP_EXP: u16 = 17;
/// `MON_DVS`.
const MON_DVS: u16 = 27;
/// `MON_PP`.
const MON_PP: u16 = 29;
/// `MON_LEVEL`.
const MON_LEVEL: u16 = 33;
/// `MON_STATS` (5 słów: HP max, atak, obrona, szybkość, specjalna).
const MON_STATS: u16 = 34;
/// `PP_UP_MASK`.
const PP_UP_MASK: u8 = 0b1100_0000;
/// `ATKDEFDV_TRAINER` i `SPDSPCDV_TRAINER` — DV nowego Pokémona z edytora (stałe zamiast losowych).
const DV_NOWEGO: [u8; 2] = [0x98, 0x88];
/// Znak końca napisu (`@`).
const KONIEC: u8 = 0x50;
/// Najwięcej znaków przezwiska (`NAME_LENGTH` − 1).
const DLUGOSC_PRZEZWISKA: usize = 10;

/// Gatunek na liście wyboru (E7: kolejność według numeru Pokédexu).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gatunek {
    /// Numer wewnętrzny (`wPartySpecies`).
    pub indeks: u8,
    /// Numer Pokédexu.
    pub dex: u8,
    /// Nazwa z `MonsterNames`.
    pub nazwa: String,
}

/// Ruch na liście wyboru.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ruch {
    /// Numer ruchu (1 = POUND).
    pub numer: u8,
    /// Nazwa z `MoveNames`.
    pub nazwa: String,
    /// PP z `Moves`.
    pub pp: u8,
}

/// Mapa do walidacji pozycji i do opisu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mapa {
    /// Numer mapy (`wCurMap`).
    pub id: u8,
    /// Etykieta, np. `PalletTown`.
    pub etykieta: String,
    /// Szerokość w blokach.
    pub szer: u8,
    /// Wysokość w blokach.
    pub wys: u8,
}

/// Dane pokered potrzebne edytorowi (bez typów silnika — przechodzi między wątkami).
#[derive(Debug, Clone, Default)]
pub struct Katalog {
    /// Gatunki według numeru Pokédexu (bez `MissingNo`).
    pub gatunki: Vec<Gatunek>,
    /// Ruchy według numeru.
    pub ruchy: Vec<Ruch>,
    /// `BaseStats` (indeks = numer Pokédexu − 1).
    bazy: Vec<BaseStats>,
    /// `PokedexOrder` (indeks = numer wewnętrzny − 1).
    dex_order: Vec<u8>,
    /// Ruchy z poziomami (indeks = numer wewnętrzny − 1).
    nauka: Vec<Vec<(u8, u8)>>,
    /// `GrowthRateTable`.
    wzrost: Vec<[i32; 5]>,
    /// `charmap` bez znaków sterujących: napis → bajt (kodowanie najdłuższym dopasowaniem).
    znaki: Vec<(String, u8)>,
    /// Napis dla każdego bajtu (dekodowanie; pierwszy pojedynczy znak, inaczej pierwszy napis).
    dekoder: Vec<Option<String>>,
    /// Mapy pokered.
    pub mapy: Vec<Mapa>,
    /// Liczba map (`validate_sav`).
    pub liczba_map: usize,
}

impl Katalog {
    /// Wyciąga z danych gry listy gatunków (według Pokédexu), ruchów, map i `charmap`.
    #[must_use]
    pub fn z_danych(dane: &GameData) -> Self {
        let pk = &dane.pokemon;
        let mut gatunki: Vec<Gatunek> = pk
            .dex_order
            .iter()
            .enumerate()
            .filter(|&(_, &dex)| dex != 0)
            .filter_map(|(i, &dex)| {
                Some(Gatunek {
                    indeks: u8::try_from(i + 1).ok()?,
                    dex,
                    nazwa: czysty(pk.names.get(i)?),
                })
            })
            .collect();
        gatunki.sort_by_key(|g| g.dex);
        let ruchy = dane
            .battle
            .move_names
            .iter()
            .zip(&pk.moves)
            .enumerate()
            .filter_map(|(i, (nazwa, dane_ruchu))| {
                Some(Ruch {
                    numer: u8::try_from(i + 1).ok()?,
                    nazwa: czysty(nazwa),
                    pp: dane_ruchu[5],
                })
            })
            .collect();
        let znaki: Vec<(String, u8)> = dane
            .text
            .charmap
            .iter()
            .filter(|(s, _)| !s.is_empty() && !s.chars().any(char::is_control))
            .cloned()
            .collect();
        let mut dekoder: Vec<Option<String>> = vec![None; 256];
        for (napis, bajt) in &znaki {
            if let Some(slot) = dekoder.get_mut(usize::from(*bajt)) {
                let pojedynczy = napis.chars().count() == 1;
                let zastap = match slot {
                    None => true,
                    Some(stary) => pojedynczy && stary.chars().count() > 1,
                };
                if zastap {
                    *slot = Some(napis.clone());
                }
            }
        }
        Self {
            gatunki,
            ruchy,
            bazy: pk.base_stats.clone(),
            dex_order: pk.dex_order.clone(),
            nauka: pk.learnsets.clone(),
            wzrost: pk.growth_rates.clone(),
            znaki,
            dekoder,
            mapy: dane
                .maps
                .iter()
                .map(|m| Mapa {
                    id: m.id,
                    etykieta: czysty(&m.label),
                    szer: m.width,
                    wys: m.height,
                })
                .collect(),
            liczba_map: dane.maps.len(),
        }
    }

    /// Gatunek o numerze wewnętrznym `indeks` (bez `MissingNo`).
    #[must_use]
    pub fn gatunek(&self, indeks: u8) -> Option<&Gatunek> {
        self.gatunki.iter().find(|g| g.indeks == indeks)
    }

    /// Ruch o numerze `numer`.
    #[must_use]
    pub fn ruch(&self, numer: u8) -> Option<&Ruch> {
        usize::from(numer).checked_sub(1).and_then(|i| self.ruchy.get(i))
    }

    /// Mapa o numerze `id`.
    #[must_use]
    pub fn mapa(&self, id: u8) -> Option<&Mapa> {
        self.mapy.iter().find(|m| m.id == id)
    }

    /// Nagłówek gatunku jak `GetMonHeader` (`wMonHeader`, 28 bajtów).
    fn naglowek(&self, indeks: u8) -> Option<[u8; 28]> {
        let dex = *self.dex_order.get(usize::from(indeks).checked_sub(1)?)?;
        let baza = self.bazy.get(usize::from(dex).checked_sub(1)?)?;
        let mut h = [0_u8; 28];
        h[0] = indeks;
        h[1..6].copy_from_slice(&baza.stats);
        h[6..8].copy_from_slice(&baza.types);
        h[8] = baza.catch_rate;
        h[9] = baza.base_exp;
        h[10] = baza.sprite_dim;
        h[15..19].copy_from_slice(&baza.moves);
        h[19] = baza.growth_rate;
        Some(h)
    }

    /// Koduje napis według `charmap` (najdłuższe dopasowanie); `None`, gdy znaku nie ma w grze (E8).
    #[must_use]
    pub fn koduj(&self, tekst: &str) -> Option<Vec<u8>> {
        let mut wynik = Vec::new();
        let mut reszta = tekst;
        while !reszta.is_empty() {
            let (dlugosc, bajt) = self
                .znaki
                .iter()
                .filter(|(s, _)| reszta.starts_with(s.as_str()))
                .map(|(s, b)| (s.len(), *b))
                .max_by_key(|&(l, _)| l)?;
            // `@` i bajty poleceń tekstu nie mogą być w imieniu (koniec napisu wcześniej niż w polu).
            if bajt == KONIEC || bajt < 0x60 {
                return None;
            }
            wynik.push(bajt);
            reszta = reszta.get(dlugosc..)?;
        }
        Some(wynik)
    }

    /// Dekoduje imię do `@` (najwyżej `NAME_LENGTH` bajtów); bajty spoza `charmap` → „?”.
    #[must_use]
    pub fn dekoduj(&self, bajty: &[u8]) -> String {
        bajty
            .iter()
            .take(usize::from(NAME_LENGTH))
            .take_while(|&&b| b != KONIEC)
            .map(|&b| {
                self.dekoder
                    .get(usize::from(b))
                    .and_then(Clone::clone)
                    .unwrap_or_else(|| "?".to_owned())
            })
            .collect()
    }
}

/// Napis z danych bez znaków sterujących (CWE-150).
fn czysty(tekst: &str) -> String {
    tekst
        .chars()
        .map(|c| if c.is_control() { '?' } else { c })
        .collect()
}

/// Pokémon z drużyny do wyświetlenia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pokemon {
    /// Numer wewnętrzny gatunku.
    pub gatunek: u8,
    /// Przezwisko (`wPartyMonNicks`).
    pub przezwisko: String,
    /// Poziom.
    pub poziom: u8,
    /// Bieżące HP.
    pub hp: u16,
    /// Największe HP.
    pub hp_max: u16,
    /// Ruchy (0 = brak).
    pub ruchy: [u8; LICZBA_RUCHOW],
}

/// Błąd zmiany w edytorze (wartości spoza zakresu nie trafiają do pliku).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BladEdycji {
    /// Imię puste, za długie albo ze znakiem spoza `charmap` gry.
    Imie,
    /// Pieniądze poza 0–999999.
    Pieniadze,
    /// Gatunek spoza listy.
    Gatunek,
    /// Poziom poza 1–100.
    Poziom,
    /// Ruch spoza listy albo żaden ruch.
    Ruch,
    /// Drużyna pełna albo slot poza drużyną.
    Slot,
}

impl std::fmt::Display for BladEdycji {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Imie => "imię: 1–7 znaków z alfabetu gry",
            Self::Pieniadze => "pieniądze: 0–999999",
            Self::Gatunek => "nieznany gatunek",
            Self::Poziom => "poziom: 1–100",
            Self::Ruch => "nieznany ruch",
            Self::Slot => "drużyna pełna albo pusty slot",
        })
    }
}

/// Obraz SRAM (32 KiB) z dostępem do pól zapisu po adresach WRAM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Zapis {
    /// Bajty SRAM.
    sram: Vec<u8>,
}

/// Indeks bajtu SRAM dla zmiennej WRAM zapisywanej w `.sav` (imię gracza, drużyna, dane główne).
fn indeks_sram(adres: u16) -> Option<usize> {
    let s = if (W_PLAYER_NAME..W_PARTY_DATA_START).contains(&adres) {
        S_GAME_DATA + (adres - W_PLAYER_NAME)
    } else if (W_PARTY_DATA_START..W_MAIN_DATA_START).contains(&adres) {
        S_PARTY_DATA + (adres - W_PARTY_DATA_START)
    } else if (W_MAIN_DATA_START..W_MAIN_DATA_END).contains(&adres) {
        S_MAIN_DATA + (adres - W_MAIN_DATA_START)
    } else {
        return None;
    };
    Some(sram_index(s))
}

impl Zapis {
    /// Obraz z bajtów pliku albo migawki.
    ///
    /// # Errors
    /// Rozmiar inny niż 32 KiB.
    pub fn z_bajtow(sram: Vec<u8>) -> Result<Self, String> {
        if sram.len() == SRAM_SIZE {
            Ok(Self { sram })
        } else {
            Err(format!("plik ma {} B zamiast {SRAM_SIZE} B", sram.len()))
        }
    }

    /// Bajty do zapisu (suma kontrolna już policzona po ostatniej zmianie).
    #[must_use]
    pub fn bajty(&self) -> &[u8] {
        &self.sram
    }

    /// Bajt zmiennej WRAM z zapisu (0 poza obszarem).
    fn b(&self, adres: u16) -> u8 {
        indeks_sram(adres)
            .and_then(|i| self.sram.get(i))
            .copied()
            .unwrap_or(0)
    }

    /// Ustawia bajt zmiennej WRAM w zapisie.
    fn ustaw(&mut self, adres: u16, wartosc: u8) {
        if let Some(slot) = indeks_sram(adres).and_then(|i| self.sram.get_mut(i)) {
            *slot = wartosc;
        }
    }

    /// Słowo big-endian.
    fn w(&self, adres: u16) -> u16 {
        u16::from_be_bytes([self.b(adres), self.b(adres.wrapping_add(1))])
    }

    /// Zapisuje słowo big-endian.
    fn ustaw_w(&mut self, adres: u16, wartosc: u16) {
        let [hi, lo] = wartosc.to_be_bytes();
        self.ustaw(adres, hi);
        self.ustaw(adres.wrapping_add(1), lo);
    }

    /// Bajty imienia (`NAME_LENGTH`) spod adresu WRAM.
    fn imie_z(&self, adres: u16) -> Vec<u8> {
        (0..NAME_LENGTH).map(|i| self.b(adres + i)).collect()
    }

    /// Wpisuje imię (bajty + `@`, reszta pola `@`).
    fn wpisz_imie(&mut self, adres: u16, bajty: &[u8]) {
        for i in 0..NAME_LENGTH {
            let bajt = bajty.get(usize::from(i)).copied().unwrap_or(KONIEC);
            self.ustaw(adres + i, bajt);
        }
    }

    /// Czy w SRAM jest zapis (imię gracza zakończone `@`, `CheckForPlayerNameInSRAM`).
    #[must_use]
    pub fn jest_zapis(&self) -> bool {
        self.imie_z(W_PLAYER_NAME).contains(&KONIEC)
    }

    /// Czy suma kontrolna się zgadza (`CalcCheckSum`).
    #[must_use]
    pub fn suma_ok(&self) -> bool {
        game_data_check_sum(&self.sram) == self.sram.get(sram_index(S_MAIN_DATA_CHECK_SUM)).copied()
    }

    /// Liczy sumę kontrolną od nowa (po każdej zmianie).
    fn popraw_sume(&mut self) {
        if let Some(suma) = game_data_check_sum(&self.sram)
            && let Some(slot) = self.sram.get_mut(sram_index(S_MAIN_DATA_CHECK_SUM))
        {
            *slot = suma;
        }
    }

    /// Imię gracza.
    #[must_use]
    pub fn imie(&self, k: &Katalog) -> String {
        k.dekoduj(&self.imie_z(W_PLAYER_NAME))
    }

    /// Imię rywala.
    #[must_use]
    pub fn rywal(&self, k: &Katalog) -> String {
        k.dekoduj(&self.imie_z(W_RIVAL_NAME))
    }

    /// Ustawia imię gracza (E8: 1–7 znaków z `charmap`).
    ///
    /// # Errors
    /// [`BladEdycji::Imie`].
    pub fn ustaw_imie(&mut self, k: &Katalog, tekst: &str) -> Result<(), BladEdycji> {
        let bajty = imie_do_pola(k, tekst)?;
        self.wpisz_imie(W_PLAYER_NAME, &bajty);
        self.popraw_sume();
        Ok(())
    }

    /// Ustawia imię rywala (E8).
    ///
    /// # Errors
    /// [`BladEdycji::Imie`].
    pub fn ustaw_rywala(&mut self, k: &Katalog, tekst: &str) -> Result<(), BladEdycji> {
        let bajty = imie_do_pola(k, tekst)?;
        self.wpisz_imie(W_RIVAL_NAME, &bajty);
        self.popraw_sume();
        Ok(())
    }

    /// Pieniądze z BCD (cyfra powyżej 9 liczona jako 9).
    #[must_use]
    pub fn pieniadze(&self) -> u32 {
        (0..3).fold(0, |suma, i| {
            let bajt = self.b(W_PLAYER_MONEY + i);
            suma * 100 + u32::from((bajt >> 4).min(9)) * 10 + u32::from((bajt & 0xF).min(9))
        })
    }

    /// Ustawia pieniądze (E8: 0–999999, BCD).
    ///
    /// # Errors
    /// [`BladEdycji::Pieniadze`].
    pub fn ustaw_pieniadze(&mut self, kwota: u32) -> Result<(), BladEdycji> {
        if kwota > MAX_PIENIEDZY {
            return Err(BladEdycji::Pieniadze);
        }
        let mut reszta = kwota;
        for i in (0..3).rev() {
            let para = reszta % 100;
            reszta /= 100;
            let bajt = u8::try_from(((para / 10) << 4) | (para % 10)).unwrap_or(0);
            self.ustaw(W_PLAYER_MONEY + i, bajt);
        }
        self.popraw_sume();
        Ok(())
    }

    /// Mapa i pozycja gracza: (`wCurMap`, `wXCoord`, `wYCoord`).
    #[must_use]
    pub fn pozycja(&self) -> (u8, u8, u8) {
        (self.b(W_CUR_MAP), self.b(W_X_COORD), self.b(W_Y_COORD))
    }

    /// Liczba odznak (`wObtainedBadges`).
    #[must_use]
    pub fn odznaki(&self) -> u32 {
        self.b(W_OBTAINED_BADGES).count_ones()
    }

    /// Liczba Pokémonów w drużynie (najwyżej 6, nawet gdy plik mówi więcej).
    #[must_use]
    pub fn liczba(&self) -> usize {
        usize::from(self.b(W_PARTY_COUNT)).min(DLUGOSC_DRUZYNY)
    }

    /// Adres struktury Pokémona w slocie `slot`.
    fn mon(slot: usize) -> u16 {
        W_PARTY_MON1 + MON * u16::try_from(slot).unwrap_or(0)
    }

    /// Adres imienia w tablicy imion (`wPartyMonOT`, `wPartyMonNicks`).
    fn imie_w_tablicy(tablica: u16, slot: usize) -> u16 {
        tablica + NAME_LENGTH * u16::try_from(slot).unwrap_or(0)
    }

    /// Drużyna do wyświetlenia.
    #[must_use]
    pub fn druzyna(&self, k: &Katalog) -> Vec<Pokemon> {
        (0..self.liczba())
            .map(|slot| {
                let m = Self::mon(slot);
                Pokemon {
                    gatunek: self.b(W_PARTY_SPECIES + u16::try_from(slot).unwrap_or(0)),
                    przezwisko: k.dekoduj(&self.imie_z(Self::imie_w_tablicy(W_PARTY_MON_NICKS, slot))),
                    poziom: self.b(m + MON_LEVEL),
                    hp: self.w(m + MON_HP),
                    hp_max: self.w(m + MON_STATS),
                    ruchy: [0, 1, 2, 3].map(|i| self.b(m + MON_MOVES + i)),
                }
            })
            .collect()
    }

    /// E4 „Zastosuj” (slot zajęty) albo „Dodaj do slotu” (`slot` = liczba Pokémonów): gatunek, poziom i ruchy.
    /// Pusta lista ruchów → ruchy jak w `_AddPartyMon` (`WriteMonMoves`). Statystyki jak `CalcStat`, PP z `Moves`,
    /// doświadczenie z `CalcExperience`. Ten sam gatunek zachowuje DV i EXP statystyk, a HP rośnie o przyrost
    /// największego HP; inny gatunek dostaje DV trenera, pełne HP i nazwę gatunku jako przezwisko.
    ///
    /// # Errors
    /// [`BladEdycji`] — zapis bez zmian.
    pub fn ustaw_pokemona(
        &mut self,
        k: &Katalog,
        slot: usize,
        gatunek: u8,
        poziom: u8,
        ruchy: [u8; LICZBA_RUCHOW],
    ) -> Result<(), BladEdycji> {
        let liczba = self.liczba();
        if slot > liczba || slot >= DLUGOSC_DRUZYNY {
            return Err(BladEdycji::Slot);
        }
        let nazwa = k.gatunek(gatunek).ok_or(BladEdycji::Gatunek)?.nazwa.clone();
        let naglowek = k.naglowek(gatunek).ok_or(BladEdycji::Gatunek)?;
        if !(1..=MAX_POZIOM).contains(&poziom) {
            return Err(BladEdycji::Poziom);
        }
        if ruchy.iter().any(|&r| r != 0 && k.ruch(r).is_none()) {
            return Err(BladEdycji::Ruch);
        }
        let m = Self::mon(slot);
        let ten_sam = slot < liczba && self.b(m) == gatunek;
        let (dv, exp_stat, stare_hp, stare_max) = if ten_sam {
            (
                [self.b(m + MON_DVS), self.b(m + MON_DVS + 1)],
                [0, 1, 2, 3, 4].map(|i| self.w(m + MON_HP_EXP + 2 * i)),
                self.w(m + MON_HP),
                self.w(m + MON_STATS),
            )
        } else {
            (DV_NOWEGO, [0; 5], 0, 0)
        };
        let mut lista = [0_u8; LICZBA_RUCHOW];
        let mut wybrane = ruchy.iter().copied().filter(|&r| r != 0).peekable();
        if wybrane.peek().is_none() {
            lista.copy_from_slice(&naglowek[15..19]);
            let nauka = k
                .nauka
                .get(usize::from(gatunek).saturating_sub(1))
                .map_or(&[][..], Vec::as_slice);
            write_moves_from_learnset(nauka, &mut lista, poziom);
        } else {
            let mut n = 0;
            for r in wybrane {
                if !lista.contains(&r)
                    && let Some(slot_ruchu) = lista.get_mut(n)
                {
                    *slot_ruchu = r;
                    n += 1;
                }
            }
        }
        if lista.iter().all(|&r| r == 0) {
            return Err(BladEdycji::Ruch);
        }
        let s = u16::try_from(slot).unwrap_or(0);
        self.ustaw(W_PARTY_SPECIES + s, gatunek);
        if slot == liczba {
            self.ustaw(W_PARTY_COUNT, u8::try_from(liczba + 1).unwrap_or(0));
            self.ustaw(W_PARTY_SPECIES + s + 1, 0xFF);
        }
        self.ustaw(m, gatunek);
        self.ustaw(m + MON_BOX_LEVEL, 0);
        if !ten_sam {
            self.ustaw(m + MON_STATUS, 0);
        }
        self.ustaw(m + MON_TYPE1, naglowek[6]);
        self.ustaw(m + MON_TYPE1 + 1, naglowek[7]);
        self.ustaw(m + MON_CATCH_RATE, naglowek[8]);
        for (i, &r) in (0..).zip(&lista) {
            self.ustaw(m + MON_MOVES + i, r);
            self.ustaw(m + MON_PP + i, k.ruch(r).map_or(0, |x| x.pp));
        }
        self.ustaw(m + MON_OTID, self.b(W_PLAYER_ID));
        self.ustaw(m + MON_OTID + 1, self.b(W_PLAYER_ID + 1));
        let exp = experience_for_level(&k.wzrost, naglowek[19], poziom).to_be_bytes();
        for (i, &bajt) in (0..).zip(&exp[1..4]) {
            self.ustaw(m + MON_EXP + i, bajt);
        }
        for (i, &e) in (0..).zip(&exp_stat) {
            self.ustaw_w(m + MON_HP_EXP + 2 * i, e);
        }
        self.ustaw(m + MON_DVS, dv[0]);
        self.ustaw(m + MON_DVS + 1, dv[1]);
        self.ustaw(m + MON_LEVEL, poziom);
        for (stat, e) in (1..=5_u8).zip(exp_stat) {
            let wartosc = calc_stat_with_exp(&naglowek, dv, e, stat, poziom);
            self.ustaw_w(m + MON_STATS + 2 * u16::from(stat - 1), wartosc);
        }
        let max = self.w(m + MON_STATS);
        let hp = if ten_sam {
            stare_hp.saturating_add(max.saturating_sub(stare_max)).min(max)
        } else {
            max
        };
        self.ustaw_w(m + MON_HP, hp);
        if !ten_sam {
            let ot = self.imie_z(W_PLAYER_NAME);
            self.wpisz_imie(Self::imie_w_tablicy(W_PARTY_MON_OT, slot), &ot);
            let mut przezwisko = k.koduj(&nazwa).unwrap_or_default();
            przezwisko.truncate(DLUGOSC_PRZEZWISKA);
            self.wpisz_imie(Self::imie_w_tablicy(W_PARTY_MON_NICKS, slot), &przezwisko);
        }
        self.popraw_sume();
        Ok(())
    }

    /// E5 „Ulecz”: drużyna jak `HealParty` — status 0, PP z `Moves` z premią PP Up (`RestoreBonusPP`), HP = max.
    pub fn ulecz(&mut self, k: &Katalog) {
        for slot in 0..self.liczba() {
            let m = Self::mon(slot);
            self.ustaw(m + MON_STATUS, 0);
            for i in 0..4 {
                let ruch = self.b(m + MON_MOVES + i);
                let Some(baza) = k.ruch(ruch).map(|r| r.pp) else {
                    continue;
                };
                let pp = self.b(m + MON_PP + i);
                let ulepszenia = pp >> 6;
                let premia = (baza / 5).min(7) * ulepszenia;
                let nowe = baza.saturating_add(premia) & !PP_UP_MASK;
                self.ustaw(m + MON_PP + i, (pp & PP_UP_MASK) | nowe);
            }
            let max = self.w(m + MON_STATS);
            self.ustaw_w(m + MON_HP, max);
        }
        self.popraw_sume();
    }

    /// E6 „Usuń”: Pokémon ze slotu, dalsze przesunięte w górę (jak `RemovePokemon`).
    ///
    /// # Errors
    /// [`BladEdycji::Slot`] — pusty slot.
    pub fn usun(&mut self, slot: usize) -> Result<(), BladEdycji> {
        let liczba = self.liczba();
        if slot >= liczba {
            return Err(BladEdycji::Slot);
        }
        for i in slot..liczba - 1 {
            let (z, na) = (u16::try_from(i + 1).unwrap_or(0), u16::try_from(i).unwrap_or(0));
            self.ustaw(W_PARTY_SPECIES + na, self.b(W_PARTY_SPECIES + z));
            for j in 0..MON {
                self.ustaw(W_PARTY_MON1 + MON * na + j, self.b(W_PARTY_MON1 + MON * z + j));
            }
            for tablica in [W_PARTY_MON_OT, W_PARTY_MON_NICKS] {
                for j in 0..NAME_LENGTH {
                    let bajt = self.b(tablica + NAME_LENGTH * z + j);
                    self.ustaw(tablica + NAME_LENGTH * na + j, bajt);
                }
            }
        }
        let nowa = u16::try_from(liczba - 1).unwrap_or(0);
        self.ustaw(W_PARTY_COUNT, u8::try_from(nowa).unwrap_or(0));
        self.ustaw(W_PARTY_SPECIES + nowa, 0xFF);
        self.popraw_sume();
        Ok(())
    }

    /// E2: sprawdzenie przed wczytaniem do gry — `validate_sav` (rozmiar, imię, suma, mapa, drużyna, torba,
    /// pudełko), a dodatkowo gatunki z Pokédexu (bez `MissingNo`), ruchy z listy (co najmniej jeden), HP ≤ max
    /// i pozycja gracza w granicach mapy.
    ///
    /// # Errors
    /// Opis pierwszego problemu.
    pub fn sprawdz_do_gry(&self, k: &Katalog) -> Result<(), String> {
        validate_sav(&self.sram, k.liczba_map).map_err(|e| e.to_string())?;
        for slot in 0..self.liczba() {
            let m = Self::mon(slot);
            let numer = slot + 1;
            if k.gatunek(self.b(m)).is_none()
                || self.b(m) != self.b(W_PARTY_SPECIES + u16::try_from(slot).unwrap_or(0))
            {
                return Err(format!("Pokémon {numer}: nieznany gatunek"));
            }
            let ruchy = [0, 1, 2, 3].map(|i| self.b(m + MON_MOVES + i));
            if ruchy.iter().any(|&r| r != 0 && k.ruch(r).is_none()) || ruchy.iter().all(|&r| r == 0) {
                return Err(format!("Pokémon {numer}: zły ruch"));
            }
            if self.w(m + MON_HP) > self.w(m + MON_STATS) {
                return Err(format!("Pokémon {numer}: HP większe niż największe"));
            }
        }
        let (id, x, y) = self.pozycja();
        let mapa = k.mapa(id).ok_or_else(|| format!("nieznana mapa {id}"))?;
        if u16::from(x) >= 2 * u16::from(mapa.szer) || u16::from(y) >= 2 * u16::from(mapa.wys) {
            return Err(format!("pozycja ({x}, {y}) poza mapą {}", mapa.etykieta));
        }
        Ok(())
    }
}

/// Imię z pola edytora → bajty (1–7 znaków `charmap`, E8).
fn imie_do_pola(k: &Katalog, tekst: &str) -> Result<Vec<u8>, BladEdycji> {
    let bajty = k.koduj(tekst).ok_or(BladEdycji::Imie)?;
    if bajty.is_empty() || bajty.len() > DLUGOSC_IMIENIA {
        return Err(BladEdycji::Imie);
    }
    Ok(bajty)
}

/// Czy tekst pola imienia jest dopuszczalny w trakcie pisania (E8: pole od razu odrzuca znaki spoza `charmap`
/// i 8. znak); pusty tekst wolno mieć tylko w trakcie edycji.
#[must_use]
pub fn imie_dozwolone(k: &Katalog, tekst: &str) -> bool {
    k.koduj(tekst).is_some_and(|b| b.len() <= DLUGOSC_IMIENIA)
}

/// Czy tekst pola pieniędzy jest dopuszczalny w trakcie pisania (same cyfry, najwyżej 999999).
#[must_use]
pub fn pieniadze_dozwolone(tekst: &str) -> bool {
    tekst.len() <= 6 && tekst.chars().all(|c| c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mały katalog: 2 gatunki (CHARMANDER $B0 = 4, BULBASAUR $99 = 1), 3 ruchy, mapa 10×9.
    fn katalog() -> Katalog {
        let mut dex_order = vec![0_u8; 190];
        dex_order[0xB0 - 1] = 4;
        dex_order[0x99 - 1] = 1;
        let baza = |dex, stats| BaseStats {
            dex,
            stats,
            types: [20, 20],
            catch_rate: 45,
            base_exp: 65,
            sprite_dim: 0x55,
            moves: [1, 2, 0, 0],
            growth_rate: 3,
            tmhm: [0; 7],
        };
        let mut tabela = vec![baza(0, [1; 5]); 151];
        tabela[0] = baza(1, [45, 49, 49, 45, 65]);
        tabela[3] = baza(4, [39, 52, 43, 65, 50]);
        let mut nauka = vec![Vec::new(); 190];
        nauka[0xB0 - 1] = vec![(9, 3)];
        let znaki: Vec<(String, u8)> = ('A'..='Z')
            .zip(0x80_u8..)
            .map(|(c, b)| (c.to_string(), b))
            .chain([
                (" ".to_owned(), 0x7F),
                ("@".to_owned(), 0x50),
                ("<PK>".to_owned(), 0xE1),
            ])
            .collect();
        let mut dekoder = vec![None; 256];
        for (s, b) in &znaki {
            dekoder[usize::from(*b)] = Some(s.clone());
        }
        Katalog {
            gatunki: vec![
                Gatunek {
                    indeks: 0x99,
                    dex: 1,
                    nazwa: "BULBASAUR".into(),
                },
                Gatunek {
                    indeks: 0xB0,
                    dex: 4,
                    nazwa: "CHARMANDER".into(),
                },
            ],
            ruchy: vec![
                Ruch {
                    numer: 1,
                    nazwa: "POUND".into(),
                    pp: 35,
                },
                Ruch {
                    numer: 2,
                    nazwa: "KARATE CHOP".into(),
                    pp: 25,
                },
                Ruch {
                    numer: 3,
                    nazwa: "DOUBLESLAP".into(),
                    pp: 10,
                },
            ],
            bazy: tabela,
            dex_order,
            nauka,
            // GROWTH_MEDIUM_SLOW (indeks 3): 6/5 n³ − 15 n² + 100 n − 140.
            wzrost: vec![
                [1, 1, 0, 0, 0],
                [3, 4, 0, 0, 0],
                [4, 5, 0, 0, 0],
                [6, 5, -15, 100, 140],
            ],
            znaki,
            dekoder,
            mapy: vec![Mapa {
                id: 0,
                etykieta: "PalletTown".into(),
                szer: 10,
                wys: 9,
            }],
            liczba_map: 1,
        }
    }

    /// Zapis z imieniem „RED”, rywalem „BLUE”, pustą drużyną i poprawną sumą.
    fn zapis(k: &Katalog) -> Zapis {
        let mut z = Zapis::z_bajtow(vec![0; SRAM_SIZE]).unwrap();
        z.ustaw_imie(k, "RED").unwrap();
        z.ustaw_rywala(k, "BLUE").unwrap();
        z.ustaw(W_PARTY_SPECIES, 0xFF);
        z.ustaw(W_PLAYER_ID, 0x12);
        z.ustaw(W_PLAYER_ID + 1, 0x34);
        z.ustaw(W_X_COORD, 5);
        z.ustaw(W_Y_COORD, 6);
        z.popraw_sume();
        z
    }

    #[test]
    fn imiona_i_pieniadze() {
        let k = katalog();
        let mut z = zapis(&k);
        assert!(z.jest_zapis() && z.suma_ok());
        assert_eq!((z.imie(&k).as_str(), z.rywal(&k).as_str()), ("RED", "BLUE"));
        assert_eq!(z.ustaw_imie(&k, "ASHKETCH"), Err(BladEdycji::Imie)); // 8 znaków
        assert_eq!(z.ustaw_imie(&k, ""), Err(BladEdycji::Imie));
        assert_eq!(z.ustaw_imie(&k, "AŻ"), Err(BladEdycji::Imie));
        assert_eq!(z.ustaw_imie(&k, "A@B"), Err(BladEdycji::Imie));
        assert_eq!(z.ustaw_imie(&k, "A\u{1b}[2J"), Err(BladEdycji::Imie));
        z.ustaw_imie(&k, "<PK>MAN").unwrap();
        assert_eq!(z.imie(&k), "<PK>MAN");
        z.ustaw_pieniadze(123_456).unwrap();
        assert_eq!(z.b(W_PLAYER_MONEY), 0x12);
        assert_eq!(z.b(W_PLAYER_MONEY + 2), 0x56);
        assert_eq!(z.pieniadze(), 123_456);
        assert_eq!(z.ustaw_pieniadze(1_000_000), Err(BladEdycji::Pieniadze));
        assert!(z.suma_ok());
        assert!(imie_dozwolone(&k, "") && imie_dozwolone(&k, "ABCDEFG"));
        assert!(!imie_dozwolone(&k, "ABCDEFGH") && !imie_dozwolone(&k, "a"));
        assert!(pieniadze_dozwolone("999999") && !pieniadze_dozwolone("1000000"));
        assert!(!pieniadze_dozwolone("-1") && !pieniadze_dozwolone("1e3"));
    }

    #[test]
    fn dodaj_zastosuj_ulecz_usun() {
        let k = katalog();
        let mut z = zapis(&k);
        // Dodaj CHARMANDERA poz. 10 bez ruchów: ruchy z nagłówka + lista poziomów (DOUBLESLAP od 9).
        z.ustaw_pokemona(&k, 0, 0xB0, 10, [0; 4]).unwrap();
        let d = z.druzyna(&k);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].przezwisko, "CHARMANDER");
        assert_eq!(d[0].ruchy, [1, 2, 3, 0]);
        // HP = ((39 + DV HP) × 2 × 10) / 100 + 10 + 10; DV HP z $98/$88 = 0b1000 → 8.
        let stary_max = (39 + 8) * 2 * 10 / 100 + 20;
        assert_eq!(d[0].hp_max, stary_max);
        assert_eq!(d[0].hp, d[0].hp_max);
        let m = Zapis::mon(0);
        assert_eq!([z.b(m + MON_PP), z.b(m + MON_PP + 2)], [35, 10]);
        assert_eq!([z.b(m + MON_OTID), z.b(m + MON_OTID + 1)], [0x12, 0x34]);
        assert_eq!(k.dekoduj(&z.imie_z(W_PARTY_MON_OT)), "RED");
        // Doświadczenie MEDIUM_SLOW dla poziomu 10: 6/5·1000 − 1500 + 1000 − 140 = 560.
        assert_eq!(z.b(m + MON_EXP + 2), 560_u32.to_be_bytes()[3]);
        assert!(z.suma_ok());
        // Ten sam gatunek, wyższy poziom, własne ruchy (duplikat pominięty): HP rośnie o przyrost max.
        z.ustaw_w(m + MON_HP, 5);
        z.ustaw_pokemona(&k, 0, 0xB0, 20, [3, 3, 1, 0]).unwrap();
        let d = z.druzyna(&k);
        assert_eq!(d[0].ruchy, [3, 1, 0, 0]);
        assert_eq!(d[0].hp, 5 + (d[0].hp_max - stary_max));
        // Ulecz: HP max, PP z premią PP Up (2 ulepszenia: 10 + 2 × 2).
        z.ustaw(m + MON_PP, 0b1000_0001);
        z.ustaw(m + MON_STATUS, 8);
        z.ulecz(&k);
        assert_eq!(z.b(m + MON_PP), 0b1000_0000 | 0b1110);
        assert_eq!(z.b(m + MON_STATUS), 0);
        assert_eq!(z.druzyna(&k)[0].hp, z.druzyna(&k)[0].hp_max);
        // Drugi Pokémon, potem usunięcie pierwszego — drugi przesunięty na slot 0.
        z.ustaw_pokemona(&k, 1, 0x99, 5, [0; 4]).unwrap();
        assert_eq!(z.ustaw_pokemona(&k, 3, 0x99, 5, [0; 4]), Err(BladEdycji::Slot));
        z.usun(0).unwrap();
        let d = z.druzyna(&k);
        assert_eq!(
            (d.len(), d[0].gatunek, d[0].przezwisko.as_str()),
            (1, 0x99, "BULBASAUR")
        );
        assert_eq!(z.b(W_PARTY_SPECIES + 1), 0xFF);
        assert_eq!(z.usun(1), Err(BladEdycji::Slot));
        assert!(z.suma_ok());
        assert_eq!(z.sprawdz_do_gry(&k), Ok(()));
    }

    #[test]
    fn zle_wartosci_nie_zmieniaja_zapisu() {
        let k = katalog();
        let mut z = zapis(&k);
        let przed = z.clone();
        assert_eq!(z.ustaw_pokemona(&k, 0, 0x01, 5, [0; 4]), Err(BladEdycji::Gatunek)); // MissingNo
        assert_eq!(z.ustaw_pokemona(&k, 0, 0xB0, 0, [0; 4]), Err(BladEdycji::Poziom));
        assert_eq!(
            z.ustaw_pokemona(&k, 0, 0xB0, 101, [0; 4]),
            Err(BladEdycji::Poziom)
        );
        assert_eq!(
            z.ustaw_pokemona(&k, 0, 0xB0, 5, [200, 0, 0, 0]),
            Err(BladEdycji::Ruch)
        );
        assert_eq!(z, przed);
        // Pełna drużyna.
        for slot in 0..6 {
            z.ustaw_pokemona(&k, slot, 0xB0, 5, [0; 4]).unwrap();
        }
        assert_eq!(z.ustaw_pokemona(&k, 6, 0xB0, 5, [0; 4]), Err(BladEdycji::Slot));
    }

    #[test]
    fn sprawdzenie_do_gry() {
        let k = katalog();
        let mut z = zapis(&k);
        z.ustaw_pokemona(&k, 0, 0xB0, 5, [0; 4]).unwrap();
        assert_eq!(z.sprawdz_do_gry(&k), Ok(()));
        let m = Zapis::mon(0);
        for (adres, wartosc, blad) in [
            (m + MON_MOVES, 200, "zły ruch"),
            (W_X_COORD, 20, "poza mapą"),
            (W_CUR_MAP, 5, "wCurMap"),
            (m + MON_LEVEL, 0, "level"),
        ] {
            let mut zly = z.clone();
            zly.ustaw(adres, wartosc);
            zly.popraw_sume();
            let opis = zly.sprawdz_do_gry(&k).unwrap_err();
            assert!(opis.contains(blad), "{opis}");
        }
        // Zła suma kontrolna (plik bez poprawienia sumy).
        let mut zla_suma = z.clone();
        zla_suma.ustaw(W_X_COORD, 1);
        assert!(!zla_suma.suma_ok());
        assert!(zla_suma.sprawdz_do_gry(&k).is_err());
        // MissingNo w drużynie.
        let mut missingno = z;
        missingno.ustaw(W_PARTY_SPECIES, 0x1F);
        missingno.ustaw(m, 0x1F);
        missingno.popraw_sume();
        assert!(missingno.sprawdz_do_gry(&k).unwrap_err().contains("gatunek"));
    }

    #[test]
    fn dekodowanie_bez_znakow_sterujacych() {
        let k = katalog();
        assert_eq!(k.dekoduj(&[0x80, 0x00, 0x1B, 0x81, KONIEC, 0x82]), "A??B");
        assert_eq!(k.dekoduj(&[0x80; 20]).len(), usize::from(NAME_LENGTH));
        assert_eq!(czysty("A\u{1b}B\n"), "A?B?");
        assert!(Zapis::z_bajtow(vec![0; 100]).is_err());
    }

    /// Katalog z prawdziwych danych pokered (`POKERED_DIR` albo `pokered/`; bez danych test nic nie sprawdza).
    #[test]
    fn katalog_z_pokered() {
        let katalog = std::env::var_os("POKERED_DIR").map(std::path::PathBuf::from);
        let Ok(dir) = rustred_asm::fs::PokeredDir::open(&rustred_asm::fs::find_pokered_dir(katalog)) else {
            return;
        };
        let Ok(dane) = rustred_asm::loader::load_game_data(&dir) else {
            return;
        };
        let k = Katalog::z_danych(&dane);
        assert_eq!(k.gatunki.len(), 151);
        assert!(k.gatunki.windows(2).all(|w| w[0].dex < w[1].dex));
        let charmander = k.gatunki.iter().find(|g| g.nazwa == "CHARMANDER").unwrap();
        assert_eq!((charmander.indeks, charmander.dex), (0xB0, 4));
        assert_eq!(k.ruchy.len(), 165);
        assert_eq!((k.ruchy[0].nazwa.as_str(), k.ruchy[0].pp), ("POUND", 35));
        assert_eq!(k.koduj("RED"), Some(vec![0x91, 0x84, 0x83]));
        assert_eq!(k.dekoduj(&[0x91, 0x84, 0x83, KONIEC]), "RED");
        assert!(k.koduj("Ż").is_none());
        // Starter z edytora: statystyki jak `CalcStat` (CHARMANDER poz. 5, DV $98/$88: (39 + 8) × 2 × 5 / 100 + 15 = 19).
        let mut z = Zapis::z_bajtow(vec![0; SRAM_SIZE]).unwrap();
        z.ustaw_imie(&k, "RED").unwrap();
        z.ustaw(W_PARTY_SPECIES, 0xFF);
        z.ustaw(W_CUR_MAP, 0);
        z.ustaw_pokemona(&k, 0, 0xB0, 5, [0; 4]).unwrap();
        let mon = &z.druzyna(&k)[0];
        assert_eq!((mon.hp_max, mon.ruchy), (19, [10, 45, 0, 0])); // SCRATCH, GROWL
        assert_eq!(z.sprawdz_do_gry(&k), Ok(()));
    }

    proptest::proptest! {
        /// Dowolny obraz SRAM: odczyt pól i operacje edytora bez paniki, drużyna najwyżej 6.
        #[test]
        fn dowolny_plik_bez_paniki(
            bajty in proptest::collection::vec(proptest::prelude::any::<u8>(), SRAM_SIZE..=SRAM_SIZE),
            slot in 0_usize..8,
            poziom in proptest::prelude::any::<u8>(),
            ruchy in proptest::prelude::any::<[u8; 4]>(),
        ) {
            let k = katalog();
            let mut z = Zapis::z_bajtow(bajty).unwrap();
            let _ = (z.imie(&k), z.rywal(&k), z.pieniadze(), z.pozycja(), z.odznaki(), z.suma_ok());
            proptest::prop_assert!(z.druzyna(&k).len() <= DLUGOSC_DRUZYNY);
            let _ = z.ustaw_pokemona(&k, slot, 0xB0, poziom, ruchy);
            z.ulecz(&k);
            let _ = z.usun(slot);
            let _ = z.sprawdz_do_gry(&k);
            proptest::prop_assert!(z.pieniadze() <= MAX_PIENIEDZY);
        }

        /// Dowolny tekst pola imienia: albo odrzucony, albo 1–7 bajtów bez `@` i bez poleceń tekstu.
        #[test]
        fn dowolne_imie(tekst in ".{0,12}") {
            let k = katalog();
            let mut z = zapis(&k);
            if z.ustaw_imie(&k, &tekst).is_ok() {
                let bajty = z.imie_z(W_PLAYER_NAME);
                let dlugosc = bajty.iter().position(|&b| b == KONIEC).unwrap_or(99);
                proptest::prop_assert!((1..=DLUGOSC_IMIENIA).contains(&dlugosc));
                proptest::prop_assert!(bajty[..dlugosc].iter().all(|&b| b >= 0x60));
            }
        }
    }
}
