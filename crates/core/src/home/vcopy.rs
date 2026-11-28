//! `home/vcopy.asm`: `RedrawRowOrColumn` — przerysowanie w VBlank wiersza albo kolumny odsłoniętej krokiem.

use crate::hw::REDRAW_COL;
use crate::mem::{Gb, V_BG_MAP0};

/// Zapis kafelka do `vBGMap0` pod adresem GB; adresy spoza $9800–$9BFF (inna mapa tła) są pomijane.
fn write_bg(gb: &mut Gb, address: u16, tile: u8) {
    if let Some(slot) = address
        .checked_sub(V_BG_MAP0)
        .and_then(|i| gb.vram.bg_map0.get_mut(usize::from(i)))
    {
        *slot = tile;
    }
}

/// Kopiuje `wRedrawRowOrColumnSrcTiles` do `vBGMap0`, jeśli `hRedrawRowOrColumnMode` tego żąda.
///
/// # Źródło asm
/// `home/vcopy.asm` → `RedrawRowOrColumn` (`.redrawColumn`, `.redrawRow`, `.DrawHalf`).
///
/// # Zgodność ze sprzętem
/// Arytmetyka adresów jak w asm: kolumna — 18 par kafelków co 32 bajty z zawinięciem do $9800–$9BFF; wiersz —
/// dwie połowy po 10 par, zawinięcie w obrębie 32 kolumn, a dolna połowa to `e + 32` bez przeniesienia do `d`
/// (8-bitowe `add e`, cecha oryginału). Tryb zerowany na początku.
///
/// # Uproszczenia
/// Zapis poza `vBGMap0` (np. `inc de` z $9BFF) w oryginale trafia do `vBGMap1`, której model nie ma — pomijany.
pub fn redraw_row_or_column(gb: &mut Gb) {
    let mode = gb.hram.redraw_row_or_column_mode;
    if mode == 0 {
        return;
    }
    gb.hram.redraw_row_or_column_mode = 0;
    let src = gb.wram.redraw_row_or_column_src_tiles;
    let mut de = gb.hram.redraw_row_or_column_dest;
    if mode == REDRAW_COL {
        for pair in src.as_chunks::<2>().0.iter().take(18) {
            write_bg(gb, de, pair[0]);
            de = de.wrapping_add(1); // inc de
            write_bg(gb, de, pair[1]);
            // ld a, TILEMAP_WIDTH - 1 / add e / jr nc / inc d
            let [e, d] = de.to_le_bytes();
            let (e, carry) = e.overflowing_add(31);
            let d = d.wrapping_add(u8::from(carry));
            // and HIGH(TILEMAP_AREA - 1) / or HIGH(vBGMap0)
            de = u16::from_le_bytes([e, (d & 0x03) | 0x98]);
        }
        gb.hram.redraw_row_or_column_mode = 0;
        return;
    }
    let draw_half = |gb: &mut Gb, mut de: u16, tiles: &[u8]| {
        for pair in tiles.as_chunks::<2>().0 {
            write_bg(gb, de, pair[0]);
            de = de.wrapping_add(1);
            write_bg(gb, de, pair[1]);
            let [e, d] = de.to_le_bytes();
            let e = (e & 0b1110_0000) | (e.wrapping_add(1) & 0b1_1111);
            de = u16::from_le_bytes([e, d]);
        }
    };
    draw_half(gb, de, src.get(..20).unwrap_or(&[]));
    // pop de / ld a, TILEMAP_WIDTH / add e / ld e, a — bez przeniesienia do d
    let [e, d] = de.to_le_bytes();
    de = u16::from_le_bytes([e.wrapping_add(32), d]);
    draw_half(gb, de, src.get(20..).unwrap_or(&[]));
}

/// Zapis kafelka do mapy tła pod adresem GB: `vBGMap0` ($9800–$9BFF) albo `vBGMap1` ($9C00–$9FFF).
fn write_bg_map(gb: &mut Gb, address: u16, tile: u8) {
    let slot = match address {
        0x9800..=0x9BFF => gb.vram.bg_map0.get_mut(usize::from(address - 0x9800)),
        0x9C00..=0x9FFF => gb.vram.bg_map1.get_mut(usize::from(address - 0x9C00)),
        _ => None,
    };
    if let Some(slot) = slot {
        *slot = tile;
    }
}

/// Kopiuje `rows` wierszy po 20 kafelków z `wTileMap` (od adresu `source`) do mapy tła od `dest` (wiersze co 32).
///
/// # Źródło asm
/// `home/vcopy.asm` → `TransferBgRows`.
fn transfer_bg_rows(gb: &mut Gb, source: u16, dest: u16, rows: u8) {
    for row in 0..u16::from(rows) {
        for col in 0..20_u16 {
            let tile = crate::home::text::peek(gb, source.wrapping_add(row * 20 + col));
            write_bg_map(gb, dest.wrapping_add(row * 32 + col), tile);
        }
    }
}

/// Kopiuje jedną trzecinę `wTileMap` do mapy tła `hAutoBGTransferDest` w każdym VBlank (teksty, menu).
///
/// # Źródło asm
/// `home/vcopy.asm` → `AutoBgMapTransfer` (`.transferTopThird`, `.transferMiddleThird`, `.transferBottomThird`).
///
/// # Zgodność ze sprzętem
/// Kolejność trzecin 0 → 1 → 2 → 0 w `hAutoBGTransferPortion`; tylko przy `hAutoBGTransferEnabled`.
///
/// # Uproszczenia
/// Brak.
pub fn auto_bg_map_transfer(gb: &mut Gb) {
    if gb.hram.auto_bg_transfer_enabled == 0 {
        return;
    }
    let (row, next) = match gb.hram.auto_bg_transfer_portion {
        0 => (0, 1),
        1 => (6, 2),
        _ => (12, 0),
    };
    gb.hram.auto_bg_transfer_portion = next;
    let dest = gb.hram.auto_bg_transfer_dest.wrapping_add(row * 32);
    transfer_bg_rows(gb, crate::home::text::coord(0, 0).wrapping_add(row * 20), dest, 6);
}

/// Jednorazowa kopia wierszy `wTileMap` do mapy tła zleconą przez `CopyScreenTileBufferToVRAM`.
///
/// # Źródło asm
/// `home/vcopy.asm` → `VBlankCopyBgMap` (młodszy bajt `hVBlankCopyBGSource` = 0 → nic; po kopii zerowany).
///
/// # Uproszczenia
/// Brak.
pub fn vblank_copy_bg_map(gb: &mut Gb) {
    if gb.hram.vblank_copy_bg_source.trailing_zeros() >= 8 {
        return;
    }
    let (source, dest, rows) = (
        gb.hram.vblank_copy_bg_source,
        gb.hram.vblank_copy_bg_dest,
        gb.hram.vblank_copy_bg_num_rows,
    );
    gb.hram.vblank_copy_bg_source &= 0xFF00;
    transfer_bg_rows(gb, source, dest, rows);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hw::REDRAW_ROW;
    use crate::mem::tests::test_gb;

    #[test]
    fn wiersz_zawija_sie_w_32_kolumnach() {
        let mut gb = test_gb();
        for (i, t) in gb.wram.redraw_row_or_column_src_tiles.iter_mut().enumerate() {
            *t = u8::try_from(i).unwrap() + 1;
        }
        gb.hram.redraw_row_or_column_mode = REDRAW_ROW;
        gb.hram.redraw_row_or_column_dest = 0x9800 + 30; // kolumna 30
        redraw_row_or_column(&mut gb);
        assert_eq!(gb.hram.redraw_row_or_column_mode, 0);
        assert_eq!(gb.vram.bg_map0[30], 1);
        assert_eq!(gb.vram.bg_map0[31], 2);
        assert_eq!(gb.vram.bg_map0[0], 3); // zawinięcie do kolumny 0 tego samego wiersza
        assert_eq!(gb.vram.bg_map0[32 + 30], 21); // dolna połowa
        assert_eq!(gb.vram.bg_map0[32 + 17], 40);
    }

    #[test]
    fn kolumna_zawija_sie_na_dole_mapy() {
        let mut gb = test_gb();
        gb.wram.redraw_row_or_column_src_tiles.fill(7);
        gb.hram.redraw_row_or_column_mode = REDRAW_COL;
        gb.hram.redraw_row_or_column_dest = 0x9800 + 31 * 32 + 4; // ostatni wiersz
        redraw_row_or_column(&mut gb);
        assert_eq!(gb.vram.bg_map0[31 * 32 + 4], 7);
        assert_eq!(gb.vram.bg_map0[4], 7); // następny wiersz to wiersz 0
        assert_eq!(gb.vram.bg_map0[16 * 32 + 5], 7);
        assert_eq!(gb.vram.bg_map0[17 * 32 + 4], 0); // 18 wierszy: 31, 0…16
    }

    #[test]
    fn tryb_zero_nic_nie_robi() {
        let mut gb = test_gb();
        gb.wram.redraw_row_or_column_src_tiles.fill(9);
        redraw_row_or_column(&mut gb);
        assert!(gb.vram.bg_map0.iter().all(|t| *t == 0));
    }
}
