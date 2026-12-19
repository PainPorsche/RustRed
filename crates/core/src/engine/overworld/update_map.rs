//! `engine/overworld/update_map.asm`: podmiana bloku mapy w trakcie gry i przerysowanie widoku (ETAP R41 —
//! `RedrawMapView` po CUT; ETAP R43 — `ReplaceTileBlock`).

use crate::mem::Gb;
use crate::ram::{H_REDRAW_MAP_VIEW_ROW_OFFSET, W_NEW_TILE_BLOCK_ID};

/// Zapisuje blok `wNewTileBlockID` w `wOverworldMap` w (X = `c`, Y = `b`) bloków mapy; gdy adres leży w zakresie
/// pamięci widoku, przerysowuje widok.
///
/// # Źródło asm
/// `engine/overworld/update_map.asm` → `ReplaceTileBlock` (`GetPredefRegisters`, ramka 3 bloków, `CompareHLWithBC`
/// z `wCurrentTileBlockMapViewPointer` i z końcem widoku `+ 4 × (szerokość + 6) + 6`).
///
/// # Zgodność ze sprzętem
/// Jak w asm porównywane są adresy, nie prostokąt widoku: blok w tych samych wierszach pamięci, choć poza ekranem
/// w poziomie, też wywołuje `RedrawMapView` (9 klatek).
pub async fn replace_tile_block(gb: &mut Gb, b: u8, c: u8) {
    let stride = u16::from(gb.wram.cur_map_width).wrapping_add(6);
    let address = crate::mem::W_OVERWORLD_MAP
        .wrapping_add(stride.wrapping_mul(3))
        .wrapping_add(3)
        .wrapping_add(stride.wrapping_mul(u16::from(b)))
        .wrapping_add(u16::from(c));
    let block = gb.r8(W_NEW_TILE_BLOCK_ID);
    gb.w8(address, block);
    let view = gb.wram.current_tile_block_map_view_pointer;
    if address < view {
        return;
    }
    let end = stride.wrapping_mul(4).wrapping_add(6).wrapping_add(view);
    if end < address {
        return;
    }
    redraw_map_view(gb).await;
}

/// Przerysowuje cały widok mapy w `vBGMap0`: `LoadCurrentMapView`, potem 9 klatek po dwa wiersze kafelków przez
/// VBlank (`REDRAW_ROW`).
///
/// # Źródło asm
/// `engine/overworld/update_map.asm` → `RedrawMapView` (`.redrawRowLoop`, `.calcWRAMAddrLoop`,
/// `.calcVRAMAddrLoop`), `CopyToRedrawRowOrColumnSrcTiles`.
///
/// # Zgodność ze sprzętem
/// Jak w asm: w walce (`wIsInBattle` = $FF) nic; `wBuffer` dostaje adres `wMapViewVRAMPointer − 64` (nieużywany);
/// starszy bajt celu to `(H & 3) | $98` z adresu po dodaniu wierszy.
///
/// # Uproszczenia
/// Paleta Super Game Boya (`RunDefaultPaletteCommand`) pominięta.
pub async fn redraw_map_view(gb: &mut Gb) {
    if gb.wram.is_in_battle == 0xFF {
        return;
    }
    let auto_bg = gb.hram.auto_bg_transfer_enabled;
    let tile_animations = gb.hram.tile_animations;
    gb.hram.auto_bg_transfer_enabled = 0;
    gb.hram.tile_animations = 0;
    crate::home::overworld::load_current_map_view(gb);
    let hl = gb.wram.map_view_vram_pointer.wrapping_sub(2 * 32);
    let [low, high] = hl.to_le_bytes();
    gb.w8(crate::ram::W_BUFFER, low);
    gb.w8(crate::ram::W_BUFFER + 1, high);
    gb.w8(H_REDRAW_MAP_VIEW_ROW_OFFSET, 2);
    for _ in 0..9 {
        let offset = gb.r8(H_REDRAW_MAP_VIEW_ROW_OFFSET);
        let start = (usize::from(offset) - 2) * crate::mem::SCREEN_WIDTH;
        if let Some(src) = gb.wram.tile_map.get(start..start + 2 * crate::mem::SCREEN_WIDTH) {
            gb.wram.redraw_row_or_column_src_tiles.copy_from_slice(src);
        }
        let dest = hl.wrapping_add(32 * u16::from(offset));
        let [low, high] = dest.to_le_bytes();
        gb.hram.redraw_row_or_column_dest = u16::from_le_bytes([low, (high & 3) | 0x98]);
        gb.hram.redraw_row_or_column_mode = crate::hw::REDRAW_ROW;
        crate::home::vblank::delay_frame(gb).await;
        gb.w8(H_REDRAW_MAP_VIEW_ROW_OFFSET, offset.wrapping_add(2));
    }
    gb.hram.tile_animations = tile_animations;
    gb.hram.auto_bg_transfer_enabled = auto_bg;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec::{Step, Task};
    use crate::mem::tests::test_gb;

    #[test]
    fn blok_poza_widokiem_bez_przerysowania() {
        let mut gb = test_gb();
        gb.wram.cur_map_width = 15; // szerokość + 6 = 21 bloków w wierszu `wOverworldMap`
        gb.wram.current_tile_block_map_view_pointer = crate::mem::W_OVERWORLD_MAP + 21 * 10;
        gb.w8(W_NEW_TILE_BLOCK_ID, 0x2D);
        // (X 8, Y 3): ramka 3 bloki → adres wOverworldMap + 21 × 3 + 3 + 21 × 3 + 8 — przed widokiem.
        let at = crate::mem::W_OVERWORLD_MAP + 21 * 3 + 3 + 21 * 3 + 8;
        let mut task = Task::new(async {
            replace_tile_block(&mut gb, 3, 8).await;
            Ok(())
        });
        assert_ne!(task.step(), Step::Running);
        drop(task);
        assert_eq!(gb.r8(at), 0x2D);
        assert_eq!(gb.frame, 0);
    }

    #[test]
    fn blok_w_pamieci_widoku_przerysowuje_9_klatek() {
        let mut gb = test_gb();
        gb.wram.cur_map_width = 15;
        gb.wram.current_tile_block_map_view_pointer = crate::mem::W_OVERWORLD_MAP + 21 * 5;
        gb.w8(W_NEW_TILE_BLOCK_ID, 0x0E);
        let mut task = Task::new(async {
            replace_tile_block(&mut gb, 3, 8).await;
            Ok(())
        });
        let mut frames = 0;
        while task.step() == Step::Running {
            frames += 1;
        }
        drop(task);
        assert_eq!(frames, 9);
    }
}
