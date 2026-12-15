//! Kolejka „Następne kroki gry” (ETAP R32): tabela [`STORY_STEPS`] sprawdzona z danymi pokered — numery flag
//! `EVENT_*` (`constants/event_constants.asm`), obiektów `TOGGLE_*` (`constants/toggle_constants.asm`), przedmiotów
//! (`constants/item_constants.asm`) i gatunków (`constants/pokemon_constants.asm`), mapy i pola docelowe, zmienne
//! skryptów map z modelu RAM. Walkthrough (ETAP R33): [`WALKTHROUGH`] z kluczami kolejki, flagami i mapami.

use rustred_core::data::MapData;
use rustred_core::mem::Gb;
use rustred_core::story::{STORY_STEPS, StepDef, StepTarget, StoryStep};
use rustred_core::walkthrough::{DoneDef, WALKTHROUGH, WalkChapter, WalkDone, WalkStep};

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};

/// Najwięcej kroków w kolejce.
pub const MAX_STEPS: usize = 128;
/// Najwięcej nazw jednego rodzaju (flagi, obiekty, przedmioty, skrypty) w jednym kroku.
pub const MAX_NAMES: usize = 32;
/// Najdłuższa nazwa z pokered w tabeli.
pub const MAX_NAME_LEN: usize = 64;
/// Liczba flag zdarzeń (`wEventFlags`: 320 bajtów).
pub const NUM_EVENT_FLAGS: i32 = 320 * 8;
/// Liczba obiektów przełączanych (`wToggleableObjectFlags`: 32 bajty).
pub const NUM_TOGGLE_FLAGS: i32 = 32 * 8;

/// Kolejka kroków z tabeli [`STORY_STEPS`] po sprawdzeniu ze stałymi `consts` i mapami `maps`.
///
/// # Errors
/// [`ErrorKind::UnknownSymbol`] (nazwa, której nie ma w pokered albo w modelu RAM) i [`ErrorKind::Invalid`]
/// (wartość poza zakresem, pole poza mapą, warp, którego nie ma, zbyt długa tabela).
pub fn resolve_story(consts: &Constants, maps: &[MapData]) -> AsmResult<Vec<StoryStep>> {
    resolve_steps(STORY_STEPS, &|name| consts.get(name), maps)
}

/// Sprawdza kroki `defs`: `lookup` podaje wartość stałej pokered po nazwie.
///
/// # Errors
/// Jak [`resolve_story`].
pub fn resolve_steps(
    defs: &[StepDef],
    lookup: &dyn Fn(&str) -> Option<i32>,
    maps: &[MapData],
) -> AsmResult<Vec<StoryStep>> {
    if defs.len() > MAX_STEPS {
        return Err(invalid(format!(
            "za dużo kroków: {} (najwięcej {MAX_STEPS})",
            defs.len()
        )));
    }
    defs.iter()
        .map(|def| {
            resolve_step(def, lookup, maps).map_err(|e| invalid(format!("krok {}: {}", def.key, e.kind)))
        })
        .collect()
}

/// Jeden krok.
fn resolve_step(
    def: &StepDef,
    lookup: &dyn Fn(&str) -> Option<i32>,
    maps: &[MapData],
) -> AsmResult<StoryStep> {
    check_target(&def.target, maps)?;
    let scripts = names(def.scripts.iter().map(|&(label, _)| label))?
        .into_iter()
        .zip(def.scripts.iter())
        .map(|(label, &(_, value))| {
            Gb::address_of(label)
                .map(|_| (label, value))
                .ok_or_else(|| AsmError::new(ErrorKind::UnknownSymbol(label.to_owned())))
        })
        .collect::<AsmResult<Vec<_>>>()?;
    let starters = match def.starters {
        Some((player, rival)) => Some((value(lookup, player, 1, 255)?, value(lookup, rival, 1, 255)?)),
        None => None,
    };
    Ok(StoryStep {
        key: def.key,
        works: def.works,
        target: def.target,
        events: values(lookup, def.events, NUM_EVENT_FLAGS)?,
        events_off: values(lookup, def.events_off, NUM_EVENT_FLAGS)?,
        hide: bytes(lookup, def.hide, NUM_TOGGLE_FLAGS)?,
        show: bytes(lookup, def.show, NUM_TOGGLE_FLAGS)?,
        scripts,
        badge: match def.badge {
            Some(bit) if bit < 8 => Some(bit),
            Some(bit) => return Err(invalid(format!("odznaka {bit} poza zakresem 0–7"))),
            None => None,
        },
        give: bytes(lookup, def.give, 256)?,
        take: bytes(lookup, def.take, 256)?,
        starters,
    })
}

/// Mapa, pole i warp celu muszą istnieć.
fn check_target(target: &StepTarget, maps: &[MapData]) -> AsmResult<()> {
    let find = |label: &str| {
        maps.iter()
            .find(|m| m.label == label)
            .ok_or_else(|| AsmError::new(ErrorKind::UnknownSymbol(label.to_owned())))
    };
    match *target {
        StepTarget::Intro(_) => Ok(()),
        StepTarget::At(label, x, y, _) => {
            let map = find(label)?;
            if u16::from(x) < u16::from(map.width).saturating_mul(2)
                && u16::from(y) < u16::from(map.height).saturating_mul(2)
            {
                Ok(())
            } else {
                Err(invalid(format!("pole ({x}, {y}) poza mapą {label}")))
            }
        }
        StepTarget::Warp(label, warp) => {
            if find(label)?.warps.get(warp).is_some() {
                Ok(())
            } else {
                Err(invalid(format!("mapa {label} nie ma warpu {warp}")))
            }
        }
        StepTarget::Map(label) => find(label).map(|_| ()),
    }
}

/// Nazwy po sprawdzeniu limitów (liczba, długość, znaki).
fn names<'a>(list: impl ExactSizeIterator<Item = &'a str>) -> AsmResult<Vec<&'a str>> {
    if list.len() > MAX_NAMES {
        return Err(invalid(format!(
            "za dużo nazw w kroku: {} (najwięcej {MAX_NAMES})",
            list.len()
        )));
    }
    list.map(|name| {
        if name.is_empty()
            || name.len() > MAX_NAME_LEN
            || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            Err(invalid(format!(
                "zła nazwa: {:?}",
                name.chars().take(MAX_NAME_LEN).collect::<String>()
            )))
        } else {
            Ok(name)
        }
    })
    .collect()
}

/// Wartość stałej `name` w zakresie `min..=max`.
fn value(lookup: &dyn Fn(&str) -> Option<i32>, name: &str, min: i32, max: i32) -> AsmResult<u8> {
    let found = names(std::iter::once(name))?
        .first()
        .and_then(|n| lookup(n))
        .ok_or_else(|| AsmError::new(ErrorKind::UnknownSymbol(name.to_owned())))?;
    if (min..=max).contains(&found) {
        u8::try_from(found).map_err(|_| invalid(format!("{name} = {found} poza zakresem")))
    } else {
        Err(invalid(format!("{name} = {found} poza zakresem {min}–{max}")))
    }
}

/// Numery stałych `list` mniejsze od `limit` (flagi zdarzeń).
fn values(lookup: &dyn Fn(&str) -> Option<i32>, list: &[&str], limit: i32) -> AsmResult<Vec<u16>> {
    names(list.iter().copied())?
        .into_iter()
        .map(|name| {
            let found =
                lookup(name).ok_or_else(|| AsmError::new(ErrorKind::UnknownSymbol(name.to_owned())))?;
            if (0..limit).contains(&found) {
                u16::try_from(found).map_err(|_| invalid(format!("{name} = {found} poza zakresem")))
            } else {
                Err(invalid(format!("{name} = {found} poza zakresem (limit {limit})")))
            }
        })
        .collect()
}

/// Jak [`values`], ale bajty (obiekty, przedmioty).
fn bytes(lookup: &dyn Fn(&str) -> Option<i32>, list: &[&str], limit: i32) -> AsmResult<Vec<u8>> {
    values(lookup, list, limit.min(256))?
        .into_iter()
        .map(|v| u8::try_from(v).map_err(|_| invalid(format!("{v} poza zakresem bajtu"))))
        .collect()
}

/// Walkthrough z tabeli [`WALKTHROUGH`] po sprawdzeniu ze stałymi `consts`, mapami `maps` i kolejką
/// [`STORY_STEPS`].
///
/// # Errors
/// Jak [`resolve_walkthrough_steps`].
pub fn resolve_walkthrough(consts: &Constants, maps: &[MapData]) -> AsmResult<Vec<WalkStep>> {
    resolve_walkthrough_steps(WALKTHROUGH, STORY_STEPS, &|name| consts.get(name), maps)
}

/// Sprawdza rozdziały `chapters`: klucz każdego kroku musi być w kolejce `story`, flagi w zakresie
/// `wEventFlags`, mapy wśród `maps`; bit `wTownVisitedFlag` tylko dla map przed `FIRST_ROUTE_MAP` (`lookup`).
///
/// # Errors
/// [`ErrorKind::UnknownSymbol`] (klucz, flaga albo mapa, których nie ma) i [`ErrorKind::Invalid`] (za dużo
/// rozdziałów, kroków albo nazw, wartość poza zakresem).
pub fn resolve_walkthrough_steps(
    chapters: &[WalkChapter],
    story: &[StepDef],
    lookup: &dyn Fn(&str) -> Option<i32>,
    maps: &[MapData],
) -> AsmResult<Vec<WalkStep>> {
    let total: usize = chapters.iter().map(|c| c.steps.len()).sum();
    if chapters.len() > MAX_NAMES || total > MAX_STEPS {
        return Err(invalid(format!(
            "za duży walkthrough: {} rozdziałów, {total} kroków",
            chapters.len()
        )));
    }
    let first_route = lookup("FIRST_ROUTE_MAP").unwrap_or(0);
    let mut steps = Vec::with_capacity(total);
    for (chapter, c) in chapters.iter().enumerate() {
        for def in c.steps {
            let key = names(std::iter::once(def.key))?
                .first()
                .copied()
                .ok_or_else(|| invalid("pusty klucz".to_owned()))?;
            let story = story
                .iter()
                .position(|s| s.key == key)
                .ok_or_else(|| AsmError::new(ErrorKind::UnknownSymbol(key.to_owned())))?;
            let done = match def.done {
                DoneDef::Map(label) => {
                    let label = names(std::iter::once(label))?.first().copied().unwrap_or(label);
                    let map = maps
                        .iter()
                        .find(|m| m.label == label)
                        .ok_or_else(|| AsmError::new(ErrorKind::UnknownSymbol(label.to_owned())))?;
                    let town_bit = (i32::from(map.id) < first_route && map.id < 16).then_some(map.id);
                    WalkDone::Map { label, town_bit }
                }
                DoneDef::Events(list) if !list.is_empty() => {
                    WalkDone::Events(values(lookup, list, NUM_EVENT_FLAGS)?)
                }
                DoneDef::Events(_) => return Err(invalid(format!("krok {key} bez flag"))),
            };
            steps.push(WalkStep {
                chapter,
                story,
                key: def.key,
                done,
            });
        }
    }
    Ok(steps)
}

/// Błąd danych.
fn invalid(message: String) -> AsmError {
    AsmError::new(ErrorKind::Invalid(message))
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Mapa 2×2 bloki z jednym warpem.
    fn mapa(label: &str) -> MapData {
        MapData {
            label: label.to_owned(),
            width: 2,
            height: 2,
            warps: vec![[1, 1, 0, 0]],
            ..MapData::default()
        }
    }

    /// Krok testowy z flagą `event` i celem `target`.
    fn krok(event: &'static str, target: StepTarget) -> StepDef {
        StepDef {
            key: "test",
            works: true,
            target,
            events: std::slice::from_ref(Box::leak(Box::new(event))),
            events_off: &[],
            hide: &[],
            show: &[],
            scripts: &[],
            badge: None,
            give: &[],
            take: &[],
            starters: None,
        }
    }

    #[test]
    fn flaga_poza_zakresem_i_nieznana_nazwa_to_blad() {
        let mapy = [mapa("A")];
        let cel = StepTarget::At("A", 3, 3, 0);
        let ok = resolve_steps(&[krok("EVENT_X", cel)], &|_| Some(7), &mapy).unwrap();
        assert_eq!(ok[0].events, vec![7]);
        assert!(resolve_steps(&[krok("EVENT_X", cel)], &|_| Some(NUM_EVENT_FLAGS), &mapy).is_err());
        assert!(resolve_steps(&[krok("EVENT_X", cel)], &|_| Some(-1), &mapy).is_err());
        assert!(resolve_steps(&[krok("EVENT_X", cel)], &|_| None, &mapy).is_err());
        assert!(resolve_steps(&[krok("EVENT X", cel)], &|_| Some(1), &mapy).is_err());
    }

    #[test]
    fn cel_musi_byc_na_mapie() {
        let mapy = [mapa("A")];
        let l = |_: &str| Some(1);
        assert!(resolve_steps(&[krok("E", StepTarget::At("A", 4, 0, 0))], &l, &mapy).is_err());
        assert!(resolve_steps(&[krok("E", StepTarget::At("B", 0, 0, 0))], &l, &mapy).is_err());
        assert!(resolve_steps(&[krok("E", StepTarget::Warp("A", 1))], &l, &mapy).is_err());
        assert!(resolve_steps(&[krok("E", StepTarget::Warp("A", 0))], &l, &mapy).is_ok());
        assert!(resolve_steps(&[krok("E", StepTarget::Map("A"))], &l, &mapy).is_ok());
    }

    #[test]
    fn za_dlugo_kolejka_to_blad() {
        let kroki = vec![STORY_STEPS[0]; MAX_STEPS + 1];
        assert!(resolve_steps(&kroki, &|_| Some(1), &[]).is_err());
    }

    #[test]
    fn walkthrough_sprawdza_klucze_flagi_i_mapy() {
        use rustred_core::walkthrough::WalkDef;
        let mut miasto = mapa("Miasto");
        miasto.id = 3;
        let mut droga = mapa("Droga");
        droga.id = 12;
        let mapy = [miasto, droga];
        let kolejka = [krok("E", StepTarget::Map("Miasto"))];
        let l = |n: &str| if n == "FIRST_ROUTE_MAP" { Some(12) } else { Some(5) };
        let rozdzial = |kroki: &'static [WalkDef]| [WalkChapter { steps: kroki }];
        let ok = resolve_walkthrough_steps(
            &rozdzial(&[
                WalkDef {
                    key: "test",
                    done: DoneDef::Map("Miasto"),
                },
                WalkDef {
                    key: "test",
                    done: DoneDef::Map("Droga"),
                },
                WalkDef {
                    key: "test",
                    done: DoneDef::Events(&["EVENT_A", "EVENT_B"]),
                },
            ]),
            &kolejka,
            &l,
            &mapy,
        )
        .unwrap();
        assert_eq!(
            ok[0].done,
            WalkDone::Map {
                label: "Miasto",
                town_bit: Some(3)
            }
        );
        assert_eq!(
            ok[1].done,
            WalkDone::Map {
                label: "Droga",
                town_bit: None
            }
        );
        assert_eq!(ok[2].done, WalkDone::Events(vec![5, 5]));
        assert_eq!(ok[2].story, 0);
        let zle =
            |kroki: &'static [WalkDef]| resolve_walkthrough_steps(&rozdzial(kroki), &kolejka, &l, &mapy);
        assert!(
            zle(&[WalkDef {
                key: "brak",
                done: DoneDef::Map("Miasto")
            }])
            .is_err()
        );
        assert!(
            zle(&[WalkDef {
                key: "test",
                done: DoneDef::Map("Brak")
            }])
            .is_err()
        );
        assert!(
            zle(&[WalkDef {
                key: "test",
                done: DoneDef::Events(&[])
            }])
            .is_err()
        );
        assert!(
            zle(&[WalkDef {
                key: "test",
                done: DoneDef::Events(&["ZLA NAZWA"])
            }])
            .is_err()
        );
        let poza = |_: &str| Some(NUM_EVENT_FLAGS);
        let jeden = rozdzial(&[WalkDef {
            key: "test",
            done: DoneDef::Events(&["EVENT_A"]),
        }]);
        assert!(resolve_walkthrough_steps(&jeden, &kolejka, &poza, &mapy).is_err());
        let duzo = vec![WalkChapter { steps: &[] }; MAX_NAMES + 1];
        assert!(resolve_walkthrough_steps(&duzo, &kolejka, &l, &mapy).is_err());
    }

    proptest! {
        /// Dowolne klucze, flagi i wartości walkthrough: wynik albo błąd, nigdy panika.
        #[test]
        fn walkthrough_dowolne_nazwy_bez_paniki(klucz in "[a-z_ ]{0,70}", flaga in "[A-Z_ ]{0,70}", wartosc in any::<i32>()) {
            use rustred_core::walkthrough::WalkDef;
            let klucz: &'static str = Box::leak(klucz.into_boxed_str());
            let flaga: &'static str = Box::leak(flaga.into_boxed_str());
            let flagi: &'static [&'static str] = Box::leak(Box::new([flaga]));
            let kroki: &'static [WalkDef] = Box::leak(Box::new([WalkDef { key: klucz, done: DoneDef::Events(flagi) }]));
            let wynik = resolve_walkthrough_steps(&[WalkChapter { steps: kroki }], &[krok("E", StepTarget::Map("A"))], &|_| Some(wartosc), &[mapa("A")]);
            if let Ok(kroki) = wynik {
                prop_assert_eq!(kroki[0].key, "test");
                prop_assert!(matches!(&kroki[0].done, WalkDone::Events(e) if e.iter().all(|&v| i32::from(v) < NUM_EVENT_FLAGS)));
            }
        }

        /// Dowolne nazwy i wartości stałych: wynik albo błąd, nigdy panika; wartości zawsze w zakresie.
        #[test]
        fn dowolne_nazwy_i_wartosci_bez_paniki(nazwa in "[A-Za-z0-9_ ]{0,80}", wartosc in any::<i32>(), x in any::<u8>()) {
            let mapy = [mapa("A")];
            let nazwa: &'static str = Box::leak(nazwa.into_boxed_str());
            let wynik = resolve_steps(&[krok(nazwa, StepTarget::At("A", x, 0, 0))], &|_| Some(wartosc), &mapy);
            if let Ok(kroki) = wynik {
                prop_assert!(kroki[0].events.iter().all(|&e| i32::from(e) < NUM_EVENT_FLAGS));
                prop_assert!(x < 4);
            }
        }
    }
}
