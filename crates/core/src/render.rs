//! Obraz LCD 160×144: tło z `vBGMap0` przesunięte o `rSCX`/`rSCY` i sprite'y z OAM.
//!
//! Na Game Boyu LCD rysuje klatkę linia po linii z VRAM, OAM i rejestrów, a gra zmienia je w VBlank. Port liczy
//! obraz na początku VBlank ([`crate::home::vblank::vblank`]) — ze stanu, z którego LCD właśnie narysował klatkę.

use crate::mem::{Gb, SCREEN_HEIGHT, SCREEN_WIDTH};

/// Szerokość ekranu w pikselach.
pub const SCREEN_WIDTH_PX: usize = SCREEN_WIDTH * 8;
/// Wysokość ekranu w pikselach.
pub const SCREEN_HEIGHT_PX: usize = SCREEN_HEIGHT * 8;

/// Najwięcej sprite'ów w jednej linii (DMG).
const SPRITES_PER_LINE: usize = 10;

/// Klatka obrazu: odcienie DMG 0–3 (0 = najjaśniejszy), wiersz po wierszu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// 160 × 144 odcieni.
    pub pixels: Vec<u8>,
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            pixels: vec![0; SCREEN_WIDTH_PX * SCREEN_HEIGHT_PX],
        }
    }
}

impl Frame {
    /// Odcień piksela (`x`, `y`); `None` poza ekranem.
    #[must_use]
    pub fn shade(&self, x: usize, y: usize) -> Option<u8> {
        if x >= SCREEN_WIDTH_PX {
            return None;
        }
        self.pixels.get(y * SCREEN_WIDTH_PX + x).copied()
    }
}

/// Indeks koloru (0–3) piksela kafelka tła `id` w punkcie (`px`, `py`).
fn bg_color(gb: &Gb, id: u8, px: usize, py: usize) -> u8 {
    gb.vram
        .bg_tile(id, gb.io.lcdc)
        .and_then(|t| t.get(py * 8 + px).copied())
        .unwrap_or(0)
        & 3
}

/// `rSCX` w linii `y`: wartość z początku klatki zmieniona zapisami rastrowymi z linii ≤ `y`.
fn scx_at_line(gb: &Gb, y: usize) -> usize {
    let mut scx = gb.io.scx_line0;
    for &(line, value) in &gb.io.raster_scx {
        if usize::from(line) <= y {
            scx = value;
        }
    }
    usize::from(scx)
}

/// Rysuje pełną klatkę LCD: tło, okno i sprite'y.
///
/// # Zgodność ze sprzętem
/// - Tło: mapa 32×32 kafelków (`vBGMap0` albo `vBGMap1` wg `B_LCDC_BG_MAP`) z zawinięciem, przesunięta
///   o `rSCX`/`rSCY`; kafelki wg `B_LCDC_BLOCKS`; odcień `(rBGP >> 2c) & 3`. Bez `LCDC_BG_ON` tło ma kolor 0.
/// - Okno (`LCDC_WIN_ON`, mapa wg `B_LCDC_WIN_MAP`) zasłania tło od wiersza `rWY` w dół i od kolumny `rWX − 7`
///   w prawo (`MovePicLeft` wsuwa nim obrazek z prawej); przy `rWX` ≥ 167 okna nie widać.
/// - Zapisy `rSCX` w trakcie klatki (efekt rastrowy ekranu tytułowego) działają od swojej linii.
/// - Sprite'y 8×8 z OAM (skopiowanego przez DMA, `LCDC_OBJ_ON`): pozycja `Y − 16`, `X − 8`, odbicia
///   `OAM_XFLIP`/`OAM_YFLIP`, paleta `rOBP0`/`rOBP1` (`OAM_PAL1`), kolor 0 przezroczysty, `OAM_PRIO` — sprite pod
///   kolorami 1–3 tła (trawa zasłania nogi). Najwyżej 10 sprite'ów w linii; przy nakładaniu wygrywa mniejsze X,
///   potem niższy indeks OAM (DMG).
///
/// # Uproszczenia
/// `rWX` < 7 (sprzętowe dziwactwa okna przy lewej krawędzi) traktowane jak 7; sprite'y tylko 8×8 (pokered nie używa 8×16); zmiany rejestrów w trakcie linii poza `rSCX`
/// nie są modelowane.
#[must_use]
pub fn render(gb: &Gb) -> Frame {
    use crate::hw::{LCDC_BG_9C00, LCDC_BG_ON, LCDC_OBJ_ON, LCDC_WIN_9C00, LCDC_WIN_ON};
    let mut frame = Frame::default();
    let (scy, bgp, lcdc) = (usize::from(gb.io.scy), gb.io.bgp, gb.io.lcdc);
    let bg_map = if lcdc & LCDC_BG_9C00 != 0 {
        &gb.vram.bg_map1
    } else {
        &gb.vram.bg_map0
    };
    let win_map = if lcdc & LCDC_WIN_9C00 != 0 {
        &gb.vram.bg_map1
    } else {
        &gb.vram.bg_map0
    };
    let mut bg_colors = vec![0_u8; SCREEN_WIDTH_PX * SCREEN_HEIGHT_PX];
    let win_x = usize::from(gb.io.wx.max(7)) - 7;
    for y in 0..SCREEN_HEIGHT_PX {
        let map_y = (y + scy) % 256;
        let scx = scx_at_line(gb, y);
        for x in 0..SCREEN_WIDTH_PX {
            let map_x = (x + scx) % 256;
            let window = lcdc & LCDC_WIN_ON != 0 && usize::from(gb.io.wy) <= y && win_x <= x;
            let (map, tx, ty) = if window {
                (win_map, x - win_x, y - usize::from(gb.io.wy))
            } else {
                (bg_map, map_x, map_y)
            };
            let id = map.get((ty / 8) * 32 + tx / 8).copied().unwrap_or(0);
            let color = if lcdc & LCDC_BG_ON == 0 {
                0
            } else {
                bg_color(gb, id, tx % 8, ty % 8)
            };
            let at = y * SCREEN_WIDTH_PX + x;
            if let (Some(c), Some(p)) = (bg_colors.get_mut(at), frame.pixels.get_mut(at)) {
                *c = color;
                *p = (bgp >> (color * 2)) & 3;
            }
        }
    }
    if lcdc & LCDC_OBJ_ON != 0 {
        draw_sprites(gb, &mut frame, &bg_colors);
    }
    frame
}

/// Sprite'y z OAM na gotowym tle.
fn draw_sprites(gb: &Gb, frame: &mut Frame, bg_colors: &[u8]) {
    let entries: Vec<[u8; 4]> = gb.vram.oam.as_chunks::<4>().0.to_vec();
    for y in 0..SCREEN_HEIGHT_PX {
        // Wybór sprite'ów linii: pierwsze 10 w kolejności OAM, które przecinają linię.
        let line: Vec<(usize, [u8; 4])> = entries
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, [sy, ..])| {
                let top = i32::from(*sy) - 16;
                let row = i32::try_from(y).unwrap_or(0);
                (top..top + 8).contains(&row)
            })
            .take(SPRITES_PER_LINE)
            .collect();
        for x in 0..SCREEN_WIDTH_PX {
            let column = i32::try_from(x).unwrap_or(0);
            let mut best: Option<(u8, usize, u8, u8)> = None; // (X, indeks OAM, kolor, atrybuty)
            for (index, [sy, sx, tile, attr]) in &line {
                let left = i32::from(*sx) - 8;
                if !(left..left + 8).contains(&column) {
                    continue;
                }
                let mut px = usize::try_from(column - left).unwrap_or(0);
                let mut py =
                    usize::try_from(i32::try_from(y).unwrap_or(0) - (i32::from(*sy) - 16)).unwrap_or(0);
                if attr & crate::hw::OAM_XFLIP != 0 {
                    px = 7 - px;
                }
                if attr & crate::hw::OAM_YFLIP != 0 {
                    py = 7 - py;
                }
                let color = gb
                    .vram
                    .obj_tile(*tile)
                    .and_then(|t| t.get(py * 8 + px).copied())
                    .unwrap_or(0)
                    & 3;
                if color == 0 {
                    continue;
                }
                let better = best.is_none_or(|(bx, bi, ..)| (*sx, *index) < (bx, bi));
                if better {
                    best = Some((*sx, *index, color, *attr));
                }
            }
            let Some((_, _, color, attr)) = best else {
                continue;
            };
            let at = y * SCREEN_WIDTH_PX + x;
            if attr & crate::hw::OAM_PRIO != 0 && bg_colors.get(at).copied().unwrap_or(0) != 0 {
                continue;
            }
            let palette = if attr & crate::hw::OAM_PAL1 != 0 {
                gb.io.obp1
            } else {
                gb.io.obp0
            };
            if let Some(p) = frame.pixels.get_mut(at) {
                *p = (palette >> (color * 2)) & 3;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::TilesetData;
    use crate::hw::{OAM_PRIO, OAM_XFLIP};
    use crate::mem::tests::{test_data, test_gb};
    use std::rc::Rc;

    fn gb_with_tile() -> Gb {
        let mut data = test_data();
        let mut tile = [0_u8; 64];
        tile[0] = 1;
        tile[1] = 2;
        tile[2] = 3;
        data.tilesets.push(TilesetData {
            name: "T".into(),
            tiles: vec![tile],
            blocks: Vec::new(),
            grass_tile: None,
            counter_tiles: Vec::new(),
            collision: Vec::new(),
            door_tiles: Vec::new(),
            warp_tiles: Vec::new(),
            animations: 0,
        });
        let mut gb = test_gb();
        gb.data = Rc::new(data);
        gb.io.lcdc = crate::hw::LCDC_DEFAULT;
        crate::home::overworld_maps::load_tileset_tile_pattern_data(&mut gb);
        gb
    }

    #[test]
    fn paleta_bgp_zamienia_indeksy_na_odcienie() {
        let mut gb = gb_with_tile();
        gb.io.bgp = 0b1110_0100; // 3210 — bez zmian
        let frame = render(&gb);
        assert_eq!(
            [
                frame.shade(0, 0),
                frame.shade(1, 0),
                frame.shade(2, 0),
                frame.shade(3, 0)
            ],
            [Some(1), Some(2), Some(3), Some(0)]
        );
        gb.io.bgp = 0xFF; // FadePal1 — wszystko czarne
        assert!(render(&gb).pixels.iter().all(|p| *p == 3));
        assert_eq!(frame.shade(160, 0), None);
    }

    #[test]
    fn przewiniecie_zawija_mape() {
        let mut gb = gb_with_tile();
        gb.io.bgp = 0b1110_0100;
        gb.vram.bg_map0.fill(1); // kafelek 1 = pusty (poza tilesetem testowym → kolor 0)
        gb.vram.bg_map0[0] = 0;
        gb.io.scx_line0 = 255; // piksel 0 tła na ekranie w x = 1
        let frame = render(&gb);
        assert_eq!(frame.shade(1, 0), Some(1));
        assert_eq!(frame.shade(0, 0), Some(0));
        // Zapis rastrowy od linii 8: tam piksel 0 tła wraca na x = 0.
        gb.vram.bg_map0[32] = 0;
        gb.io.raster_scx.push((8, 0));
        let frame = render(&gb);
        assert_eq!(frame.shade(0, 8), Some(1));
        assert_eq!(frame.shade(1, 0), Some(1));
    }

    #[test]
    fn sprite_odbicie_przezroczystosc_i_trawa() {
        let mut gb = gb_with_tile();
        gb.io.bgp = 0b1110_0100;
        gb.io.obp0 = 0b1110_0100;
        gb.vram.bg_map0.fill(1);
        let mut tile = [0_u8; 64];
        tile[0] = 3; // lewy górny piksel
        gb.vram.tiles[5] = tile;
        gb.vram.oam[0..4].copy_from_slice(&[16 + 10, 8 + 20, 5, OAM_XFLIP]);
        let frame = render(&gb);
        assert_eq!(frame.shade(27, 10), Some(3)); // odbity: piksel 0 → 7
        assert_eq!(frame.shade(20, 10), Some(0)); // przezroczysty
        // Priorytet: tło w kolorze ≠ 0 zasłania sprite.
        gb.vram.bg_map0.fill(0); // kafelek 0 ma kolory 1, 2, 3 w pierwszych pikselach
        gb.vram.oam[0..4].copy_from_slice(&[16, 8, 5, OAM_PRIO]);
        let frame = render(&gb);
        assert_eq!(frame.shade(0, 0), Some(1)); // kolor tła 1 wygrywa
        gb.vram.oam[0..4].copy_from_slice(&[16, 8 + 3, 5, OAM_PRIO]); // nad kolorem tła 0
        assert_eq!(render(&gb).shade(3, 0), Some(3));
    }
}
