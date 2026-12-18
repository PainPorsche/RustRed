//! `engine/menus/draw_badges.asm`: twarze liderów i odznaki na karcie trenera (ETAP R40).

use crate::home::text::coord;
use crate::mem::Gb;
use crate::ram::{
    W_BADGE_NAME_TILE, W_BADGE_NUMBER_TILE, W_BADGE_OR_FACE_TILES, W_OBTAINED_BADGES,
    W_TEMP_OBTAINED_BADGES_BOOLEANS,
};

/// `NUM_BADGES`.
const NUM_BADGES: u16 = 8;
/// `.FaceBadgeTiles`: pierwszy kafelek twarzy każdego lidera (odznaka = twarz + 4).
const FACE_BADGE_TILES: [u8; 8] = [0x20, 0x28, 0x30, 0x38, 0x40, 0x48, 0x50, 0x58];
/// Kafelek cyfry „1” odznaki (`vChars1` $58).
const FIRST_BADGE_NUMBER_TILE: u8 = 0xD8;
/// Pierwszy kafelek imienia lidera (`vChars2` $60, `BlankLeaderNames`).
const FIRST_NAME_TILE: u8 = 0x60;

/// Dwa rzędy po 4 liderów od (2, 11) i (2, 14): numer odznaki, imię (2 kafelki — w wersji angielskiej puste,
/// pominięte przy zdobytej odznace), a pod nimi twarz lidera albo zdobyta odznaka 2 × 2.
///
/// # Źródło asm
/// `engine/menus/draw_badges.asm` → `DrawBadges` (`.FaceBadgeTiles` do `wBadgeOrFaceTiles`, `FillMemory`
/// `wTempObtainedBadgesBooleans`, `.CheckBadge`/`.NextBadge`, `wBadgeNumberTile` = $D8, `wBadgeNameTile` = $60,
/// `.DrawBadgeRow`, `.DrawBadge`, `.SkipName`, `.PlaceBadge`, `.PlaceTiles`, przesunięcie tablicy `CopyData`).
///
/// # Zgodność ze sprzętem
/// Przesunięcie tablicy kopiuje `NUM_BADGES` bajtów od `wBadgeOrFaceTiles + 1`, więc czyta też bajt zapasowy
/// za tablicą (`ds NUM_BADGES + 1`) — zostaje w pamięci jak w asm.
pub fn draw_badges(gb: &mut Gb) {
    gb.copy_bytes_to(W_BADGE_OR_FACE_TILES, &FACE_BADGE_TILES);
    gb.copy_bytes_to(W_TEMP_OBTAINED_BADGES_BOOLEANS, &[0; 8]);
    let mut badges = gb.r8(W_OBTAINED_BADGES);
    for i in 0..NUM_BADGES {
        if badges & 1 != 0 {
            let tile = gb.r8(W_BADGE_OR_FACE_TILES + i).wrapping_add(4);
            gb.w8(W_BADGE_OR_FACE_TILES + i, tile);
            gb.w8(W_TEMP_OBTAINED_BADGES_BOOLEANS + i, 1);
        }
        badges >>= 1;
    }
    gb.w8(W_BADGE_NUMBER_TILE, FIRST_BADGE_NUMBER_TILE);
    gb.w8(W_BADGE_NAME_TILE, FIRST_NAME_TILE);
    draw_badge_row(gb, coord(2, 11), W_TEMP_OBTAINED_BADGES_BOOLEANS);
    draw_badge_row(gb, coord(2, 14), W_TEMP_OBTAINED_BADGES_BOOLEANS + 4);
}

/// Rząd 4 liderów od `hl`; `de` = flagi zdobycia ich odznak.
///
/// # Źródło asm
/// `engine/menus/draw_badges.asm` → `DrawBadges.DrawBadgeRow`, `.DrawBadge`.
fn draw_badge_row(gb: &mut Gb, hl: u16, de: u16) {
    for i in 0..4 {
        let mut at = hl.wrapping_add(4 * i);
        let number = gb.r8(W_BADGE_NUMBER_TILE);
        gb.w8(at, number);
        at = at.wrapping_add(1);
        gb.w8(W_BADGE_NUMBER_TILE, number.wrapping_add(1));
        let owned = gb.r8(de.wrapping_add(i)) != 0;
        let mut name = gb.r8(W_BADGE_NAME_TILE);
        if owned {
            name = name.wrapping_add(2);
            at = at.wrapping_add(1);
        } else {
            (at, name) = place_tiles(gb, at, name);
        }
        gb.w8(W_BADGE_NAME_TILE, name);
        at = at.wrapping_add(19);
        let face = gb.r8(W_BADGE_OR_FACE_TILES);
        let (next, face) = place_tiles(gb, at, face);
        place_tiles(gb, next.wrapping_add(19), face);
        gb.copy_mem(W_BADGE_OR_FACE_TILES + 1, W_BADGE_OR_FACE_TILES, NUM_BADGES);
    }
}

/// Dwa kolejne kafelki `a`, `a + 1` od `hl`; zwraca adres drugiego i `a + 2`.
///
/// # Źródło asm
/// `engine/menus/draw_badges.asm` → `DrawBadges.PlaceTiles`.
fn place_tiles(gb: &mut Gb, hl: u16, a: u8) -> (u16, u8) {
    gb.w8(hl, a);
    let hl = hl.wrapping_add(1);
    gb.w8(hl, a.wrapping_add(1));
    (hl, a.wrapping_add(2))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::tests::test_gb;

    /// Kafelki ekranu w wierszu `y`, kolumny 2–17.
    fn row(gb: &Gb, y: u8) -> Vec<u8> {
        (2..18).map(|x| gb.r8(coord(x, y))).collect()
    }

    #[test]
    fn twarze_bez_odznak_i_odznaki_zdobyte() {
        let mut gb = test_gb();
        gb.w8(W_OBTAINED_BADGES, 0b1000_0101);
        draw_badges(&mut gb);
        // Odznaka 1 zdobyta: numer, bez imienia (kafelek bez zmian = 0), odznaka $24; lider 2 z imieniem $62/$63.
        assert_eq!(
            row(&gb, 11),
            [
                0xD8, 0, 0, 0, 0xD9, 0x62, 0x63, 0, 0xDA, 0, 0, 0, 0xDB, 0x66, 0x67, 0
            ]
        );
        assert_eq!(
            row(&gb, 12),
            [
                0, 0x24, 0x25, 0, 0, 0x28, 0x29, 0, 0, 0x34, 0x35, 0, 0, 0x38, 0x39, 0
            ]
        );
        assert_eq!(
            row(&gb, 13),
            [
                0, 0x26, 0x27, 0, 0, 0x2A, 0x2B, 0, 0, 0x36, 0x37, 0, 0, 0x3A, 0x3B, 0
            ]
        );
        assert_eq!(gb.r8(coord(3, 15)), 0x40);
        assert_eq!(gb.r8(coord(15, 15)), 0x5C);
        assert_eq!(gb.r8(coord(14, 14)), 0xDF);
        assert_eq!(gb.r8(W_BADGE_NUMBER_TILE), 0xE0);
        assert_eq!(gb.r8(W_BADGE_NAME_TILE), 0x70);
    }
}
