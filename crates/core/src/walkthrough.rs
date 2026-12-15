//! Walkthrough (ETAP R33, #4 z `docs/DECYZJE-MENU.md`): 40 kroków fabuły w 12 rozdziałach jak w PyRed
//! (`pyred/walkthrough.py`). Narzędzie hosta, nie z ROM-u.
//!
//! Kroki nie mają własnych miejsc ani „stanu po”: każdy wskazuje krok kolejki [`crate::story::STORY_STEPS`]
//! (ten sam teleport co kolejka „Następne kroki gry”, D96) i warunek ukończenia — flaga `EVENT_*` albo mapa, na
//! której gracz był. `rustred_asm::story::resolve_walkthrough` sprawdza nazwy z danymi pokered i daje
//! [`WalkStep`] w [`crate::data::GameData::walkthrough`]; stan gry do warunków to [`GameProgress`] (z portu hosta,
//! [`crate::port::HostPort::progress`]).

/// Warunek ukończenia kroku w postaci nazw z pokered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoneDef {
    /// Gracz był na mapie o tej etykiecie (`MapHeaderPointers`).
    Map(&'static str),
    /// Ustawiona jest któraś z flag `EVENT_*` (np. skamielina Dome albo Helix).
    Events(&'static [&'static str]),
}

/// Krok walkthrough: klucz kroku kolejki ([`crate::story::StepDef::key`]) i warunek ukończenia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalkDef {
    /// Klucz kroku kolejki — teleport i zapis ręcznych odhaczeń.
    pub key: &'static str,
    /// Warunek ukończenia.
    pub done: DoneDef,
}

/// Rozdział walkthrough (nazwy wyświetlane są w `teksty.rs` launchera).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalkChapter {
    /// Kroki rozdziału.
    pub steps: &'static [WalkDef],
}

/// Skrót: krok ukończony po wejściu na mapę.
const fn map(key: &'static str, label: &'static str) -> WalkDef {
    WalkDef {
        key,
        done: DoneDef::Map(label),
    }
}

/// Skrót: krok ukończony po ustawieniu którejś z flag.
const fn ev(key: &'static str, events: &'static [&'static str]) -> WalkDef {
    WalkDef {
        key,
        done: DoneDef::Events(events),
    }
}

/// Rozdziały i kroki jak w PyRed (`CHAPTERS`, 40 kroków). Różnice: skamielina — Dome albo Helix; Snorlax — Route 12
/// albo Route 16 (PyRed czytał tylko jedną flagę).
pub const WALKTHROUGH: &[WalkChapter] = &[
    // Pallet Town
    WalkChapter {
        steps: &[
            map("wyjdz_z_domu", "PalletTown"),
            ev("oak_w_trawie", &["EVENT_FOLLOWED_OAK_INTO_LAB"]),
            ev("starter", &["EVENT_GOT_STARTER"]),
            ev("rywal_w_laboratorium", &["EVENT_BATTLED_RIVAL_IN_OAKS_LAB"]),
        ],
    },
    // Viridian City
    WalkChapter {
        steps: &[
            map("route1", "ViridianCity"),
            ev("paczka", &["EVENT_GOT_OAKS_PARCEL"]),
            ev("paczka_dla_oaka", &["EVENT_OAK_GOT_PARCEL"]),
            ev("pokedex", &["EVENT_GOT_POKEDEX"]),
            ev("route22_rywal", &["EVENT_BEAT_ROUTE22_RIVAL_1ST_BATTLE"]),
        ],
    },
    // Viridian Forest i Pewter City
    WalkChapter {
        steps: &[
            map("las", "ViridianForest"),
            map("pewter", "PewterCity"),
            ev("brock", &["EVENT_BEAT_BROCK"]),
        ],
    },
    // Mt. Moon i Cerulean City
    WalkChapter {
        steps: &[
            map("mt_moon", "MtMoon1F"),
            ev("skamielina", &["EVENT_GOT_DOME_FOSSIL", "EVENT_GOT_HELIX_FOSSIL"]),
            map("cerulean", "CeruleanCity"),
            ev("misty", &["EVENT_BEAT_MISTY"]),
            ev("bill", &["EVENT_GOT_SS_TICKET"]),
        ],
    },
    // Vermilion City
    WalkChapter {
        steps: &[
            map("vermilion", "VermilionCity"),
            ev("ss_anne", &["EVENT_GOT_HM01"]),
            ev("surge", &["EVENT_BEAT_LT_SURGE"]),
        ],
    },
    // Rock Tunnel i Lavender Town
    WalkChapter {
        steps: &[
            map("rock_tunnel", "RockTunnel1F"),
            map("lavender", "LavenderTown"),
        ],
    },
    // Celadon City
    WalkChapter {
        steps: &[
            map("celadon", "CeladonCity"),
            ev("erika", &["EVENT_BEAT_ERIKA"]),
            ev("rocket_hideout", &["EVENT_BEAT_ROCKET_HIDEOUT_GIOVANNI"]),
        ],
    },
    // Pokémon Tower
    WalkChapter {
        steps: &[
            ev("fuji", &["EVENT_RESCUED_MR_FUJI"]),
            ev("flet", &["EVENT_GOT_POKE_FLUTE"]),
            ev(
                "snorlax",
                &["EVENT_FIGHT_ROUTE12_SNORLAX", "EVENT_FIGHT_ROUTE16_SNORLAX"],
            ),
        ],
    },
    // Fuchsia City
    WalkChapter {
        steps: &[
            map("fuchsia", "FuchsiaCity"),
            ev("koga", &["EVENT_BEAT_KOGA"]),
            ev("safari", &["EVENT_GOT_HM03"]),
            ev("zeby", &["EVENT_GOT_HM04"]),
        ],
    },
    // Saffron City
    WalkChapter {
        steps: &[
            ev("silph_giovanni", &["EVENT_BEAT_SILPH_CO_GIOVANNI"]),
            ev("sabrina", &["EVENT_BEAT_SABRINA"]),
        ],
    },
    // Cinnabar Island
    WalkChapter {
        steps: &[
            map("cinnabar", "CinnabarIsland"),
            ev("blaine", &["EVENT_BEAT_BLAINE"]),
        ],
    },
    // Viridian Gym i Liga
    WalkChapter {
        steps: &[
            ev("giovanni", &["EVENT_BEAT_VIRIDIAN_GYM_GIOVANNI"]),
            map("victory_road", "VictoryRoad1F"),
            map("lorelei", "ChampionsRoom"),
            ev("mistrz", &["EVENT_BEAT_CHAMPION_RIVAL"]),
        ],
    },
];

/// Warunek ukończenia po sprawdzeniu z danymi pokered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WalkDone {
    /// Gracz był na mapie.
    Map {
        /// Etykieta mapy (lista odwiedzonych map w launcherze).
        label: &'static str,
        /// Bit `wTownVisitedFlag` dla miast (numer mapy < `FIRST_ROUTE_MAP`, `MarkTownVisitedAndLoadToggleableObjects`);
        /// zapis z innej sesji też zalicza krok.
        town_bit: Option<u8>,
    },
    /// Numery flag `EVENT_*` — wystarczy jedna.
    Events(Vec<u16>),
}

/// Krok walkthrough po sprawdzeniu z danymi pokered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkStep {
    /// Numer rozdziału (indeks [`WALKTHROUGH`]).
    pub chapter: usize,
    /// Numer kroku kolejki ([`crate::story::STORY_STEPS`], [`crate::data::GameData::story`]) — teleport.
    pub story: usize,
    /// Klucz kroku kolejki.
    pub key: &'static str,
    /// Warunek ukończenia.
    pub done: WalkDone,
}

/// Stan działającej gry do warunków walkthrough (oddawany hostowi z każdą klatką obrazu).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameProgress {
    /// `wEventFlags`.
    pub events: [u8; 320],
    /// `wTownVisitedFlag`.
    pub towns: [u8; 2],
}

impl GameProgress {
    /// Czy flaga zdarzenia `index` jest ustawiona.
    #[must_use]
    pub fn event(&self, index: u16) -> bool {
        self.events
            .get(usize::from(index / 8))
            .is_some_and(|b| b & (1 << (index % 8)) != 0)
    }

    /// Czy miasto o bicie `bit` jest odwiedzone.
    #[must_use]
    pub fn town(&self, bit: u8) -> bool {
        self.towns
            .get(usize::from(bit / 8))
            .is_some_and(|b| b & (1 << (bit % 8)) != 0)
    }
}

impl WalkStep {
    /// Czy warunek kroku jest spełniony: flagi z gry (`progress`, `None` — gra nie działa) albo mapa z listy
    /// odwiedzonych (`visited`) lub z `wTownVisitedFlag`. Ręczne odhaczenie sprawdza launcher osobno.
    #[must_use]
    pub fn condition_met(&self, progress: Option<&GameProgress>, visited: &dyn Fn(&str) -> bool) -> bool {
        match &self.done {
            WalkDone::Map { label, town_bit } => {
                visited(label) || town_bit.is_some_and(|bit| progress.is_some_and(|p| p.town(bit)))
            }
            WalkDone::Events(events) => progress.is_some_and(|p| events.iter().any(|&e| p.event(e))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::STORY_STEPS;

    #[test]
    fn czterdziesci_krokow_w_dwunastu_rozdzialach_z_kluczami_kolejki() {
        assert_eq!(WALKTHROUGH.len(), 12);
        let kroki: Vec<&WalkDef> = WALKTHROUGH.iter().flat_map(|c| c.steps).collect();
        assert_eq!(kroki.len(), 40);
        let mut poprzedni = 0;
        for krok in &kroki {
            let n = STORY_STEPS.iter().position(|s| s.key == krok.key);
            let n = n.unwrap_or_else(|| panic!("brak klucza {}", krok.key));
            // Kolejność fabuły jak w kolejce kroków.
            assert!(n > poprzedni || poprzedni == 0, "{}", krok.key);
            poprzedni = n;
        }
        let mut klucze: Vec<&str> = kroki.iter().map(|k| k.key).collect();
        klucze.sort_unstable();
        klucze.dedup();
        assert_eq!(klucze.len(), 40);
    }

    #[test]
    fn warunek_z_flag_miast_i_odwiedzonych_map() {
        let mut p = GameProgress {
            events: [0; 320],
            towns: [0; 2],
        };
        let mapa = WalkStep {
            chapter: 0,
            story: 0,
            key: "x",
            done: WalkDone::Map {
                label: "ViridianCity",
                town_bit: Some(1),
            },
        };
        let flaga = WalkStep {
            done: WalkDone::Events(vec![9, 2559]),
            ..mapa.clone()
        };
        let nic = |_: &str| false;
        assert!(!mapa.condition_met(Some(&p), &nic));
        assert!(mapa.condition_met(None, &|m| m == "ViridianCity"));
        p.towns[0] = 2;
        assert!(mapa.condition_met(Some(&p), &nic));
        assert!(!flaga.condition_met(Some(&p), &nic));
        assert!(!flaga.condition_met(None, &nic));
        p.events[319] = 0x80;
        assert!(flaga.condition_met(Some(&p), &nic));
    }
}
