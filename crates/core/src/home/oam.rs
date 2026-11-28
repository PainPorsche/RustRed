//! `home/oam.asm`: `WriteOAMBlock` — cztery wpisy OAM (blok 16×16) w `wShadowOAM`.

use crate::mem::Gb;

/// Zapisuje blok 2×2 sprite'ów od wpisu `4 × block`: pozycja (`y`, `x`) lewego górnego, kafelki i atrybuty z `tiles`.
///
/// # Źródło asm
/// `home/oam.asm` → `WriteOAMBlock` (`swap a` = ×16 bajtów, kolejno: lewy górny, prawy górny (+8 X),
/// lewy dolny (+8 Y), prawy dolny).
///
/// # Zgodność ze sprzętem
/// Współrzędne liczone 8-bitowo z przekręceniem jak `add`.
///
/// # Uproszczenia
/// Brak; wpisy poza buforem (blok > 9) są pomijane.
pub fn write_oam_block(gb: &mut Gb, block: u8, y: u8, x: u8, tiles: &[[u8; 2]]) {
    let base = usize::from(block.rotate_left(4));
    let positions = [
        (y, x),
        (y, x.wrapping_add(8)),
        (y.wrapping_add(8), x),
        (y.wrapping_add(8), x.wrapping_add(8)),
    ];
    for (i, ((py, px), [tile, attr])) in positions.into_iter().zip(tiles.iter().copied()).enumerate() {
        if let Some(entry) = gb.wram.shadow_oam.get_mut(base + i * 4..base + i * 4 + 4) {
            entry.copy_from_slice(&[py, px, tile, attr]);
        }
    }
}
