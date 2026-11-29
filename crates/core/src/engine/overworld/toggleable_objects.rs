//! `engine/overworld/toggleable_objects.asm`: obiekty map, które skrypty pokazują albo ukrywają (ETAP R6).

use crate::hw::FIRST_ROUTE_MAP;
use crate::mem::Gb;

/// Najwięcej obiektów przełączanych na mapie (`wToggleableObjectList`: `16 * 2 + 1`).
const MAX_PER_MAP: usize = 16;

/// Bit `index` w tablicy flag (`FlagAction`: bajt `index / 8`, bit `index % 8`).
fn flag(flags: &[u8], index: u8) -> bool {
    flags
        .get(usize::from(index >> 3))
        .is_some_and(|b| b & (1 << (index & 7)) != 0)
}

/// Ustawia bit `index` w tablicy flag.
fn set_flag(flags: &mut [u8], index: u8) {
    if let Some(b) = flags.get_mut(usize::from(index >> 3)) {
        *b |= 1 << (index & 7);
    }
}

/// Zaznacza miasto jako odwiedzone i buduje `wToggleableObjectList` bieżącej mapy.
///
/// # Źródło asm
/// `engine/overworld/toggleable_objects.asm` → `MarkTownVisitedAndLoadToggleableObjects`
/// (`.writeToggleableObjectsListLoop`).
///
/// # Zgodność ze sprzętem
/// Indeks globalny = liczba wpisów `ToggleableObjectStates` przed listą mapy (w asm z dzielenia różnicy wskaźników
/// przez 3); lista kończy się na pierwszym wpisie innej mapy i `$FF`.
///
/// # Uproszczenia
/// Brak.
pub fn mark_town_visited_and_load_toggleable_objects(gb: &mut Gb) {
    let map = gb.wram.cur_map;
    if map < FIRST_ROUTE_MAP {
        set_flag(&mut gb.wram.town_visited_flag, map);
    }
    let data = gb.data.clone();
    let all = &data.sprites.toggleable;
    let start = all.iter().position(|t| t.map == map).unwrap_or(all.len());
    let mut at = 0;
    for (global, entry) in all
        .iter()
        .enumerate()
        .skip(start)
        .take_while(|(_, t)| t.map == map)
        .take(MAX_PER_MAP)
    {
        let list = &mut gb.wram.toggleable_object_list;
        if let Some(pair) = list.get_mut(at..at + 2) {
            pair.copy_from_slice(&[entry.object, u8::try_from(global).unwrap_or(0xFF)]);
        }
        at += 2;
    }
    if let Some(end) = gb.wram.toggleable_object_list.get_mut(at) {
        *end = 0xFF;
    }
}

/// Flagi obiektów przełączanych na start gry: `OFF` → ukryty.
///
/// # Źródło asm
/// `engine/overworld/toggleable_objects.asm` → `InitializeToggleableObjectsFlags`.
///
/// # Uproszczenia
/// Brak (wołane z narzędzia nowej gry hosta do czasu intro, R7).
pub fn initialize_toggleable_objects_flags(gb: &mut Gb) {
    gb.wram.toggleable_object_flags = [0; 32];
    let data = gb.data.clone();
    for (counter, entry) in data.sprites.toggleable.iter().enumerate() {
        if entry.off {
            set_flag(
                &mut gb.wram.toggleable_object_flags,
                u8::try_from(counter).unwrap_or(0xFF),
            );
        }
    }
}

/// Czy bieżący sprite (`hCurrentSpriteOffset`) jest ukrytym obiektem przełączanym; wynik w `hIsToggleableObjectOff`.
///
/// # Źródło asm
/// `engine/overworld/toggleable_objects.asm` → `IsObjectHidden`.
///
/// # Uproszczenia
/// Brak.
pub fn is_object_hidden(gb: &mut Gb) -> bool {
    let number = gb.hram.current_sprite_offset >> 4;
    let mut hidden = false;
    for pair in gb.wram.toggleable_object_list.chunks(2) {
        let [sprite, index] = *pair else { break };
        if sprite == 0xFF {
            break;
        }
        if sprite == number {
            hidden = flag(&gb.wram.toggleable_object_flags, index);
            break;
        }
    }
    gb.hram.is_toggleable_object_off = u8::from(hidden);
    hidden
}

/// Pokazuje obiekt przełączany `wToggleableObjectIndex` (zeruje flagę „usunięty”) i odświeża sprite'y.
///
/// # Źródło asm
/// `engine/overworld/toggleable_objects.asm` → `ShowObject` (`ToggleableObjectFlagAction` `FLAG_RESET`,
/// `jp UpdateSprites`).
///
/// # Uproszczenia
/// Brak.
pub fn show_object(gb: &mut Gb) {
    let index = gb.wram.toggleable_object_index;
    if let Some(b) = gb.wram.toggleable_object_flags.get_mut(usize::from(index >> 3)) {
        *b &= !(1 << (index & 7));
    }
    crate::home::update_sprites::update_sprites(gb);
}

/// Ukrywa obiekt przełączany `wToggleableObjectIndex` (ustawia flagę „usunięty”) i odświeża sprite'y.
///
/// # Źródło asm
/// `engine/overworld/toggleable_objects.asm` → `HideObject` (`FLAG_SET`, `jp UpdateSprites`).
///
/// # Uproszczenia
/// Brak.
pub fn hide_object(gb: &mut Gb) {
    let index = gb.wram.toggleable_object_index;
    set_flag(&mut gb.wram.toggleable_object_flags, index);
    crate::home::update_sprites::update_sprites(gb);
}

/// [`show_object`] (`show` = `true`) albo [`hide_object`] z `UpdateSprites`, które VBlank może przerwać
/// ([`crate::home::update_sprites::update_sprites_split`]) — wersja dla skryptów map.
pub async fn toggle_object(gb: &mut Gb, show: bool) {
    let index = gb.wram.toggleable_object_index;
    if show {
        if let Some(b) = gb.wram.toggleable_object_flags.get_mut(usize::from(index >> 3)) {
            *b &= !(1 << (index & 7));
        }
    } else {
        set_flag(&mut gb.wram.toggleable_object_flags, index);
    }
    crate::home::update_sprites::update_sprites_split(gb).await;
}

/// Globalny numer obiektu przełączanego (`TOGGLE_*`) dla obiektu `object` (od 1) mapy `map` — pozycja w
/// `ToggleableObjectStates`.
#[must_use]
pub fn toggle_index(gb: &Gb, map: u8, object: u8) -> Option<u8> {
    gb.data
        .sprites
        .toggleable
        .iter()
        .position(|t| t.map == map && t.object == object)
        .and_then(|i| u8::try_from(i).ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::ToggleableObject;
    use crate::mem::tests::test_data;
    use std::rc::Rc;

    #[test]
    fn lista_i_flagi_obiektow_mapy() {
        let mut data = test_data();
        data.sprites.toggleable = vec![
            ToggleableObject {
                map: 0,
                object: 1,
                off: true,
            },
            ToggleableObject {
                map: 1,
                object: 2,
                off: false,
            },
            ToggleableObject {
                map: 1,
                object: 3,
                off: true,
            },
        ];
        let mut gb = crate::mem::Gb::after_init(
            Rc::new(crate::port::HostPort::new()),
            Rc::new(data),
            crate::mem::DivModel::default(),
        );
        initialize_toggleable_objects_flags(&mut gb);
        assert_eq!(gb.wram.toggleable_object_flags[0], 0b101);
        gb.wram.cur_map = 1;
        mark_town_visited_and_load_toggleable_objects(&mut gb);
        assert_eq!(&gb.wram.toggleable_object_list[..5], &[2, 1, 3, 2, 0xFF]);
        assert_eq!(gb.wram.town_visited_flag[0], 0b10);
        gb.hram.current_sprite_offset = 0x30;
        assert!(is_object_hidden(&mut gb));
        gb.hram.current_sprite_offset = 0x20;
        assert!(!is_object_hidden(&mut gb));
        assert_eq!(gb.hram.is_toggleable_object_off, 0);
    }
}
