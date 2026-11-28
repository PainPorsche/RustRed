//! Obiekty map (`object_event`, `object_const_def`) i obiekty przełączane (`toggleable_objects_for`,
//! `toggle_object_state`) — dane `LoadMapHeader` i `IsObjectHidden` (ETAP R6).

use rustred_core::data::{ObjectEvent, ToggleableObject};

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::text::{keyword, split_args, strip_comment};

/// Najwięcej obiektów na mapie (`wMapSpriteData` mieści 16).
const MAX_OBJECTS: usize = 16;
/// Najwięcej obiektów przełączanych (pokered: ok. 230; `wToggleableObjectFlags` mieści 256).
const MAX_TOGGLEABLE: usize = 256;

/// Flaga trenera w bajcie tekstu (`TRAINER` = `1 << BIT_TRAINER`).
const TRAINER: u8 = 1 << 6;
/// Flaga przedmiotu (`ITEM` = `1 << BIT_ITEM`).
const ITEM: u8 = 1 << 7;

/// Bajt z wyrażenia (wartość spoza 0–255 to błąd z nazwą makra).
fn byte(consts: &Constants, expression: &str, what: &str) -> AsmResult<u8> {
    u8::try_from(consts.eval(expression)?)
        .map_err(|_| AsmError::from(ErrorKind::Invalid(format!("{what}: {expression}"))))
}

/// Stałe tekstów mapy (`TEXT_*`) ze skryptu: `def_text_pointers` (= `const_def 1`), `const_def` i `dw_const` we
/// wszystkich tabelach wskaźników (także drugich, np. `ViridianMart_TextPointers2`).
///
/// # Errors
/// Błąd wyrażenia w `const_def`.
pub fn text_constants(script: &str, consts: &Constants) -> AsmResult<Constants> {
    let mut local = consts.clone();
    for line in script.lines() {
        let (word, _) = keyword(strip_comment(line));
        match word {
            "def_text_pointers" => local.read("\tconst_def 1\n")?,
            "const_def" | "dw_const" => local.read(line)?,
            _ => {}
        }
    }
    Ok(local)
}

/// `object_event x, y, SPRITE, ruch1, ruch2, TEXT[, trener/przedmiot…]` jak makro z `macros/scripts/maps.asm`
/// (Y i X + 4, `TRAINER`/`ITEM` w bajcie tekstu). `consts` musi znać stałe `TEXT_*` mapy ([`text_constants`]).
///
/// # Errors
/// Za mało argumentów, wartości spoza bajtu, nieznana stała, ponad 16 obiektów.
pub fn read_object_events(text: &str, consts: &Constants) -> AsmResult<Vec<ObjectEvent>> {
    let mut objects = Vec::new();
    for line in text.lines() {
        let (word, args) = keyword(strip_comment(line));
        if word != "object_event" {
            continue;
        }
        let args = split_args(args);
        let [x, y, sprite, movement1, movement2, text_const, rest @ ..] = args.as_slice() else {
            return Err(ErrorKind::Invalid("object_event: za mało argumentów".into()).into());
        };
        let text_id = byte(consts, text_const, "object_event")?;
        let (flag, extra) = match rest {
            [class, number, ..] => (
                TRAINER,
                [
                    byte(consts, class, "object_event")?,
                    byte(consts, number, "object_event")?,
                ],
            ),
            [item] => (ITEM, [byte(consts, item, "object_event")?, 0]),
            [] => (0, [0, 0]),
        };
        if objects.len() >= MAX_OBJECTS {
            return Err(ErrorKind::Invalid("za dużo object_event".into()).into());
        }
        objects.push(ObjectEvent {
            sprite: byte(consts, sprite, "object_event")?,
            y: byte(consts, y, "object_event")?.wrapping_add(4),
            x: byte(consts, x, "object_event")?.wrapping_add(4),
            movement1: byte(consts, movement1, "object_event")?,
            movement2: byte(consts, movement2, "object_event")?,
            text: text_id | flag,
            extra,
        });
    }
    Ok(objects)
}

/// Nazwy stałych obiektów (`const_export` po `object_const_def`) w kolejności — numer obiektu = indeks + 1.
#[must_use]
pub fn read_object_consts(text: &str) -> Vec<String> {
    let mut inside = false;
    let mut names = Vec::new();
    for line in text.lines() {
        let (word, args) = keyword(strip_comment(line));
        match word {
            "object_const_def" => inside = true,
            "const" | "const_export" if inside => {
                if let Some(name) = split_args(args).first() {
                    names.push((*name).to_owned());
                }
            }
            _ => {}
        }
    }
    names
}

/// `ToggleableObjectStates`: `toggleable_objects_for MAPA` i `toggle_object_state OBIEKT, ON/OFF` w kolejności
/// globalnych indeksów. `object_number(mapa, obiekt)` zamienia nazwy stałych na numery.
///
/// # Errors
/// Wpis przed `toggleable_objects_for`, nieznana mapa albo obiekt, ponad 256 wpisów.
pub fn read_toggleable_objects(
    text: &str,
    consts: &Constants,
    object_number: impl Fn(u8, &str) -> Option<u8>,
) -> AsmResult<Vec<ToggleableObject>> {
    let mut map: Option<u8> = None;
    let mut list = Vec::new();
    for line in text.lines() {
        let (word, args) = keyword(strip_comment(line));
        let args = split_args(args);
        match word {
            "toggleable_objects_for" => {
                let name = args.first().copied().unwrap_or_default();
                map = Some(byte(consts, name, "toggleable_objects_for")?);
            }
            "toggle_object_state" => {
                let id = map.ok_or_else(|| {
                    AsmError::from(ErrorKind::Invalid(
                        "toggle_object_state przed toggleable_objects_for".into(),
                    ))
                })?;
                let (Some(object), Some(state)) = (args.first(), args.get(1)) else {
                    return Err(
                        ErrorKind::Invalid("toggle_object_state: oczekiwano 2 argumentów".into()).into(),
                    );
                };
                // Nazwa stałej obiektu albo liczba (np. `$02` w kilku wpisach pokered).
                let number = match object_number(id, object) {
                    Some(n) => n,
                    None => byte(consts, object, "toggle_object_state")
                        .map_err(|_| AsmError::from(ErrorKind::Missing((*object).to_owned())))?,
                };
                if list.len() >= MAX_TOGGLEABLE {
                    return Err(ErrorKind::Invalid("za dużo toggle_object_state".into()).into());
                }
                list.push(ToggleableObject {
                    map: id,
                    object: number,
                    off: *state == "OFF",
                });
            }
            _ => {}
        }
    }
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn consts() -> Constants {
        let mut c = Constants::new();
        c.read(
            "DEF SPRITE_OAK EQU 3\nDEF SPRITE_GIRL EQU 5\nDEF STAY EQU $FF\nDEF WALK EQU $FE\nDEF NONE EQU $FF\n\
             DEF ANY_DIR EQU 0\nDEF OPP_BUG_CATCHER EQU 202\nDEF POTION EQU $14\nDEF PALLET_TOWN EQU 0\n",
        )
        .unwrap();
        c
    }

    #[test]
    fn object_event_jak_makro() {
        let script = "Map_TextPointers:\n\tdef_text_pointers\n\tdw_const OakText, TEXT_OAK\n\
                      Map_TextPointers2:\n\tconst_def 2\n\tdw_const GirlText, TEXT_GIRL\n";
        let local = text_constants(script, &consts()).unwrap();
        let text = "\tobject_event  8,  5, SPRITE_OAK, STAY, NONE, TEXT_OAK\n\
                    \tobject_event  3,  8, SPRITE_GIRL, WALK, ANY_DIR, TEXT_GIRL, OPP_BUG_CATCHER, 1\n\
                    \tobject_event  1,  2, SPRITE_GIRL, STAY, NONE, TEXT_GIRL, POTION\n";
        let objects = read_object_events(text, &local).unwrap();
        assert_eq!(
            objects[0],
            ObjectEvent {
                sprite: 3,
                y: 9,
                x: 12,
                movement1: 0xFF,
                movement2: 0xFF,
                text: 1,
                extra: [0, 0]
            }
        );
        assert_eq!(objects[1].text, 2 | TRAINER);
        assert_eq!(objects[1].extra, [202, 1]);
        assert_eq!(objects[2].text, 2 | ITEM);
        assert_eq!(objects[2].extra, [0x14, 0]);
        assert!(read_object_events("\tobject_event 1, 2, SPRITE_OAK, STAY, NONE, TEXT_X\n", &local).is_err());
    }

    #[test]
    fn stale_obiektow_i_przelaczane() {
        let names = read_object_consts(
            "\tobject_const_def\n\tconst_export PALLETTOWN_OAK\n\tconst_export PALLETTOWN_GIRL\n",
        );
        assert_eq!(names, vec!["PALLETTOWN_OAK", "PALLETTOWN_GIRL"]);
        let text = "\ttoggleable_objects_for PALLET_TOWN\n\ttoggle_object_state PALLETTOWN_GIRL, OFF\n";
        let list = read_toggleable_objects(text, &consts(), |_, name| {
            names
                .iter()
                .position(|n| n == name)
                .and_then(|p| u8::try_from(p + 1).ok())
        })
        .unwrap();
        assert_eq!(
            list,
            vec![ToggleableObject {
                map: 0,
                object: 2,
                off: true
            }]
        );
        assert!(read_toggleable_objects("\ttoggle_object_state X, ON\n", &consts(), |_, _| Some(1)).is_err());
    }

    proptest! {
        #[test]
        fn parsery_obiektow_nie_panikuja(text in "[a-z_ ,0-9A-Z\\n\\t]{0,300}") {
            let _ = read_object_events(&text, &consts());
            let _ = text_constants(&text, &consts());
            let _ = read_object_consts(&text);
            let _ = read_toggleable_objects(&text, &consts(), |_, _| Some(1));
        }
    }
}
