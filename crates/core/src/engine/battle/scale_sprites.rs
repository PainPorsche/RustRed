//! `engine/battle/scale_sprites.asm`: `ScaleSpriteByTwo` (ETAP R9a).

use crate::data::{MonPic, Tile};

/// Strona obrazka w kafelkach (`PIC_WIDTH` = `PIC_HEIGHT` = 7).
const PIC_SIDE: usize = 7;

/// Obrazek z tyłu (4×4 kafelki) powiększony 2× do bufora 7×7 kafelków, kolumnami (jak po
/// `InterlaceMergeSpriteBuffers`): każdy piksel z lewego górnego fragmentu 28×28 staje się kwadratem 2×2.
///
/// # Źródło asm
/// `engine/battle/scale_sprites.asm` → `ScaleSpriteByTwo` (`ScaleLastSpriteColumnByTwo`,
/// `ScaleFirstThreeSpriteColumnsByTwo`, `ScalePixelsByTwo` z `DuplicateBitsTable`); prawe i dolne 4 piksele
/// wejścia są pomijane.
///
/// # Uproszczenia
/// Bufory SRAM (`sSpriteBuffer0–2`) nie są modelowane: wynik od razu jako kafelki.
#[must_use]
pub fn scale_sprite_by_two(pic: &MonPic) -> Vec<Tile> {
    let width = usize::from(pic.width) * 8;
    let pixel = |x: usize, y: usize| -> u8 {
        let (tx, ty) = (x / 8, y / 8);
        pic.tiles
            .get(ty * usize::from(pic.width) + tx)
            .and_then(|t| t.get((y % 8) * 8 + x % 8))
            .copied()
            .unwrap_or(0)
    };
    let mut out = vec![[0_u8; 64]; PIC_SIDE * PIC_SIDE];
    for column in 0..PIC_SIDE {
        for row in 0..PIC_SIDE {
            let Some(tile) = out.get_mut(column * PIC_SIDE + row) else {
                continue;
            };
            for (i, slot) in tile.iter_mut().enumerate() {
                let (x, y) = (column * 8 + i % 8, row * 8 + i / 8);
                *slot = if x / 2 < width { pixel(x / 2, y / 2) } else { 0 };
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn piksel_staje_sie_kwadratem_2x2() {
        let mut tiles = vec![[0_u8; 64]; 16];
        tiles[0][0] = 3; // lewy górny piksel
        tiles[15][63] = 2; // prawy dolny — poza fragmentem 28×28
        let pic = MonPic {
            species: 1,
            name: "X".into(),
            width: 4,
            height: 4,
            tiles,
        };
        let out = scale_sprite_by_two(&pic);
        assert_eq!(out.len(), 49);
        assert_eq!([out[0][0], out[0][1], out[0][8], out[0][9]], [3, 3, 3, 3]);
        assert_eq!(out[0][2], 0);
        assert!(out.iter().all(|t| !t.contains(&2)));
    }
}
