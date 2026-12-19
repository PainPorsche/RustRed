//! `scripts/SeafoamIslands1F.asm`, `SeafoamIslandsB1F.asm`, `SeafoamIslandsB2F.asm`: głaz wepchnięty do dziury spada
//! piętro niżej, gracz wchodzący na dziurę spada przez warp lochu (ETAP R41).

use crate::mem::Gb;

/// Piętro Seafoam Islands z dziurami w podłodze.
struct Floor {
    /// Dziury (Y, X): `Seafoam1HolesCoords` / `Seafoam2HolesCoords` / `Seafoam3HolesCoords`.
    holes: [(u8, u8); 2],
    /// Zdarzenia `EVENT_SEAFOAM*_BOULDER1_DOWN_HOLE` i `…BOULDER2…`.
    events: [u16; 2],
    /// Obiekty `TOGGLE_*` głazów tego piętra (ukrywane).
    hide: [u8; 2],
    /// Obiekty `TOGGLE_*` głazów piętra niżej (pokazywane).
    show: [u8; 2],
    /// Mapa piętra niżej (`wDungeonWarpDestinationMap`).
    below: u8,
}

/// `SeafoamIslands1F`: dziury (17, 6) i (24, 6) → B1F.
const FLOOR_1F: Floor = Floor {
    holes: [(6, 17), (6, 24)],
    events: [0x50E, 0x50F],
    hide: [0xD7, 0xD8],
    show: [0xD9, 0xDA],
    below: 0x9F,
};
/// `SeafoamIslandsB1F`: dziury (18, 6) i (23, 6) → B2F.
const FLOOR_B1F: Floor = Floor {
    holes: [(6, 18), (6, 23)],
    events: [0x9C0, 0x9C1],
    hide: [0xD9, 0xDA],
    show: [0xDB, 0xDC],
    below: 0xA0,
};
/// `SeafoamIslandsB2F`: dziury (19, 6) i (22, 6) → B3F (głazy B3F nr 3 i 4).
const FLOOR_B2F: Floor = Floor {
    holes: [(6, 19), (6, 22)],
    events: [0x9C8, 0x9C9],
    hide: [0xDB, 0xDC],
    show: [0xDF, 0xE0],
    below: 0xA1,
};
/// `EVENT_IN_SEAFOAM_ISLANDS`.
const EVENT_IN_SEAFOAM_ISLANDS: u16 = 0x500;
/// `wObjectToHide` ($D079).
const W_OBJECT_TO_HIDE: u16 = 0xD079;
/// `wObjectToShow` ($D07A).
const W_OBJECT_TO_SHOW: u16 = 0xD07A;

/// Skrypt piętra Seafoam Islands z dziurami: po pchnięciu głazu (`BIT_PUSHED_BOULDER`) głaz na dziurze znika, a
/// piętro niżej pojawia się jego odpowiednik (zdarzenie `…_DOWN_HOLE`); inaczej sprawdzenie, czy gracz stoi na
/// dziurze (`IsPlayerOnDungeonWarp`).
///
/// # Źródło asm
/// `scripts/SeafoamIslands1F.asm` → `SeafoamIslands1F_Script` (`.boulder2FellDownHole`, `.hideAndShowBoulderObjects`,
/// `.noBoulderWasPushed`), tak samo `SeafoamIslandsB1F_Script`, `SeafoamIslandsB2F_Script`; `CheckBoulderCoords`.
///
/// # Zgodność ze sprzętem
/// 1F ustawia co obrót `EVENT_IN_SEAFOAM_ISLANDS`; głaz, który już wpadł, dalej blokuje swoje stare pole
/// (`CheckForBoulderCollisionWithSprites`).
///
/// # Uproszczenia
/// Skrypty prądów wody na B3F/B4F (`CheckForceBikeOrSurf` wymusza Surf od ETAPU R42) — etap R59.
pub async fn seafoam_islands_script(gb: &mut Gb, label: &str) {
    let floor = match label {
        "SeafoamIslands1F" => &FLOOR_1F,
        "SeafoamIslandsB1F" => &FLOOR_B1F,
        _ => &FLOOR_B2F,
    };
    crate::home::window::enable_auto_text_box_drawing(gb);
    if label == "SeafoamIslands1F" {
        gb.wram.set_event(EVENT_IN_SEAFOAM_ISLANDS, true);
    }
    let pushed = 1 << crate::engine::overworld::push_boulder::BIT_PUSHED_BOULDER;
    if gb.wram.misc_flags & pushed == 0 {
        gb.w8(
            crate::engine::overworld::hidden_events::W_DUNGEON_WARP_DESTINATION_MAP,
            floor.below,
        );
        crate::engine::overworld::hidden_events::is_player_on_dungeon_warp(gb, &floor.holes);
        return;
    }
    gb.wram.misc_flags &= !pushed;
    if !crate::home::map_objects::check_boulder_coords(gb, &floor.holes) {
        return;
    }
    let which = usize::from(gb.r8(crate::home::map_objects::W_COORD_INDEX) != 1);
    let (event, hide, show) = (
        floor.events.get(which).copied().unwrap_or(0),
        floor.hide.get(which).copied().unwrap_or(0),
        floor.show.get(which).copied().unwrap_or(0),
    );
    gb.wram.set_event(event, true);
    gb.w8(W_OBJECT_TO_HIDE, hide);
    gb.w8(W_OBJECT_TO_SHOW, show);
    gb.wram.toggleable_object_index = hide;
    crate::engine::overworld::toggleable_objects::toggle_object(gb, false).await;
    gb.wram.toggleable_object_index = show;
    crate::engine::overworld::toggleable_objects::toggle_object(gb, true).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pietra_maja_kolejne_obiekty_i_mapy() {
        assert_eq!(FLOOR_1F.show, FLOOR_B1F.hide);
        assert_eq!(FLOOR_B1F.show, FLOOR_B2F.hide);
        assert_eq!(
            (FLOOR_1F.below, FLOOR_B1F.below, FLOOR_B2F.below),
            (0x9F, 0xA0, 0xA1)
        );
    }
}
