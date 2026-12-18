//! `engine/overworld/cut.asm`: CUT poza walką — ścięcie drzewa albo trawy przed graczem, liście w OAM, podmiana
//! bloku mapy (ETAP R41).

use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound};
use crate::hw::{BIT_NO_TEXT_DELAY, sprite1};
use crate::mem::{Gb, V_CHARS1};
use crate::ram::W_ACTION_RESULT_OR_TOOK_BATTLE_TURN;

/// `wCutTile` ($CD4D): kafelek ścinany (drzewo $3D albo trawa $52).
pub const W_CUT_TILE: u16 = 0xCD4D;
/// `wWhichAnimationOffsets` ($CD50): 0 = liście CUT, inaczej kurz spod głazu.
pub const W_WHICH_ANIMATION_OFFSETS: u16 = 0xCD50;
/// Kafelek trawy w tilesecie `OVERWORLD`.
const GRASS_TILE: u8 = 0x52;
/// Kafelek drzewa do ścięcia w tilesecie `OVERWORLD`.
const TREE_TILE: u8 = 0x3D;
/// Kafelek drzewa do ścięcia w tilesecie `GYM`.
const GYM_TREE_TILE: u8 = 0x50;
/// Numer tilesetu `GYM`.
const GYM: u8 = 7;
/// `SCREEN_HEIGHT_PX`.
const SCREEN_HEIGHT_PX: u8 = 144;
/// `OAM_PAL1`.
const OAM_PAL1: u8 = 0x10;
/// `OAM_XFLIP`.
const OAM_XFLIP: u8 = 0x20;
/// `OAM_YFLIP`.
const OAM_YFLIP: u8 = 0x40;
/// Pierwszy wpis OAM animacji (`wShadowOAMSprite36`): blok 9.
pub const ANIM_OAM_BLOCK: u8 = 9;
/// `CutAnimationOffsets`: (X, Y) względem gracza dla kierunku w dół, w górę, w lewo, w prawo.
const CUT_ANIMATION_OFFSETS: [(u8, u8); 4] = [(8, 36), (8, 4), (0xF8, 20), (24, 20)];
/// `BoulderDustAnimationOffsets`: (X, Y) dwa bloki przed graczem.
const BOULDER_DUST_ANIMATION_OFFSETS: [(u8, u8); 4] = [(8, 52), (8, 0xF4), (0xE8, 20), (40, 20)];

/// CUT z menu drużyny: drzewo albo trawa przed graczem — tekst „X hacked away with CUT!”, animacja liści, blok
/// mapy bez drzewa; inaczej „There isn't anything to CUT!”. `wActionResultOrTookBattleTurn` = 1, gdy ścięto.
///
/// # Źródło asm
/// `engine/overworld/cut.asm` → `UsedCut` (`.overworld`, `.nothingToCut`, `.canCut`), `UsedCutText`.
///
/// # Zgodność ze sprzętem
/// Kafelek przed graczem z `wTileInFrontOfPlayer` (zapisuje go `OverworldLoop` przy otwieraniu menu START).
///
/// # Uproszczenia
/// Paleta Super Game Boya (`RunDefaultPaletteCommand` w `RedrawMapView`) pominięta, dźwięk `SFX_CUT` tylko jako czas.
///
/// # Errors
/// Soft reset w tekstach.
pub async fn used_cut(gb: &mut Gb) -> GameResult {
    gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
    let tile = gb.wram.tile_in_front_of_player;
    let can_cut = match gb.wram.cur_map_tileset {
        0 => tile == TREE_TILE || tile == GRASS_TILE,
        GYM => tile == GYM_TREE_TILE,
        _ => false,
    };
    if !can_cut {
        return crate::engine::battle::effects::print_far(gb, &["_NothingToCutText"]).await;
    }
    gb.w8(W_CUT_TILE, tile);
    gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 1);
    let which = gb.wram.which_pokemon;
    crate::home::names::get_party_mon_name(gb, which);
    gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
    crate::home::palettes::gb_pal_white_out_with_delay3(gb).await;
    crate::home::clear_sprites::clear_sprites(gb);
    crate::engine::menus::start_sub_menus::restore_screen_tiles_and_reload_tile_patterns(gb).await;
    gb.hram.wy = SCREEN_HEIGHT_PX;
    crate::home::palettes::delay3(gb).await;
    crate::home::fade::load_gb_pal(gb);
    crate::home::overworld::load_current_map_view(gb);
    crate::home::copy2::save_screen_tiles_to_buffer2(gb);
    // `LoadCurrentMapView` i `SaveScreenTilesToBuffer2` po `Delay3` nie mieszczą się w klatce: VBlank w `CopyData`
    // (bufor 2 nie jest czytany w VBlank, więc moment w kopii nie ma znaczenia).
    crate::home::update_sprites::work_vblank_at(gb, "CopyData", true).await;
    crate::home::palettes::delay3(gb).await;
    gb.hram.wy = 0;
    crate::engine::battle::effects::print_far(gb, &["_UsedCutText"]).await?;
    crate::home::copy2::load_screen_tiles_from_buffer2(gb);
    gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
    gb.wram.update_sprites_enabled = 0xFF;
    init_cut_anim_oam(gb).await;
    replace_tree_tile_block(gb);
    redraw_map_view(gb).await;
    crate::engine::overworld::cut2::anim_cut(gb).await;
    gb.wram.update_sprites_enabled = 1;
    play_sound(gb, Sfx::Cut);
    gb.hram.wy = 0x90;
    crate::home::update_sprites::update_sprites(gb);
    redraw_map_view(gb).await;
    Ok(())
}

/// Grafika i OAM animacji CUT: dwa kafelki drzewa z `Overworld_GFX` albo cztery liście z `MoveAnimationTiles1`
/// w `vChars1` od $7C, blok OAM 9 (`wShadowOAMSprite36`–39) przed graczem; trawa — liście odbite na zmianę.
///
/// # Źródło asm
/// `engine/overworld/cut.asm` → `InitCutAnimOAM` (`.grass`, `.loop`), `LoadCutGrassAnimationTilePattern`.
async fn init_cut_anim_oam(gb: &mut Gb) {
    gb.w8(W_WHICH_ANIMATION_OFFSETS, 0);
    gb.io.obp1 = 0b1110_0100;
    let first = V_CHARS1 + 0x7C;
    if gb.r8(W_CUT_TILE) != GRASS_TILE {
        let overworld = gb
            .data
            .tilesets
            .first()
            .map_or_else(Vec::new, |t| t.tiles.clone());
        let top = overworld.get(0x2D..0x2F).unwrap_or_default().to_vec();
        let bottom = overworld.get(0x3D..0x3F).unwrap_or_default().to_vec();
        crate::home::copy2::copy_video_data(gb, first, &top).await;
        crate::home::copy2::copy_video_data(gb, first + 2, &bottom).await;
        write_cut_or_boulder_dust_animation_oam_block(gb);
        return;
    }
    let leaf = gb.data.battle.anims.tiles1.get(6).copied().unwrap_or([0; 64]);
    for i in 0..4 {
        crate::home::copy2::copy_video_data(gb, first + i, &[leaf]).await;
    }
    write_cut_or_boulder_dust_animation_oam_block(gb);
    let mut attributes = OAM_XFLIP | OAM_PAL1;
    for sprite in 0..4_usize {
        if let Some(slot) = gb.wram.shadow_oam.get_mut((36 + sprite) * 4 + 3) {
            *slot = attributes;
        }
        attributes ^= OAM_YFLIP | OAM_XFLIP;
    }
}

/// Blok OAM 9 z kafelkami $FC–$FF (paleta 1) w miejscu z `GetCutOrBoulderDustAnimationOffsets`.
///
/// # Źródło asm
/// `engine/overworld/cut.asm` → `WriteCutOrBoulderDustAnimationOAMBlock` (`.OAMBlock`).
pub fn write_cut_or_boulder_dust_animation_oam_block(gb: &mut Gb) {
    let (y, x) = get_cut_or_boulder_dust_animation_offsets(gb);
    let tiles = [
        [0xFC, OAM_PAL1],
        [0xFD, OAM_PAL1],
        [0xFE, OAM_PAL1],
        [0xFF, OAM_PAL1],
    ];
    crate::home::oam::write_oam_block(gb, ANIM_OAM_BLOCK, y, x, &tiles);
}

/// Pozycja (Y, X) animacji: pozycja gracza na ekranie + przesunięcie z `CutAnimationOffsets` albo
/// `BoulderDustAnimationOffsets` (`wWhichAnimationOffsets`) dla kierunku gracza.
///
/// # Źródło asm
/// `engine/overworld/cut.asm` → `GetCutOrBoulderDustAnimationOffsets`, `CutAnimationOffsets`,
/// `BoulderDustAnimationOffsets`.
fn get_cut_or_boulder_dust_animation_offsets(gb: &Gb) -> (u8, u8) {
    let y = gb.wram.spr1(sprite1::Y_PIXELS);
    let x = gb.wram.spr1(sprite1::X_PIXELS);
    let index = usize::from(gb.wram.spr1(sprite1::FACING_DIRECTION) >> 2);
    let table = if gb.r8(W_WHICH_ANIMATION_OFFSETS) == 0 {
        &CUT_ANIMATION_OFFSETS
    } else {
        &BOULDER_DUST_ANIMATION_OFFSETS
    };
    let (dx, dy) = table.get(index & 3).copied().unwrap_or((0, 0));
    (y.wrapping_add(dy), x.wrapping_add(dx))
}

/// Podmienia w `wOverworldMap` blok z drzewem przed graczem na blok bez drzewa (`CutTreeBlockSwaps`).
///
/// # Źródło asm
/// `engine/overworld/cut.asm` → `ReplaceTreeTileBlock` (`.down`, `.up`, `.left`, `.belowCenter`,
/// `.centerTileBlock`, `.aboveCenter`, `.leftOfCenter`, `.rightOfCenter`, `.loop`).
///
/// # Zgodność ze sprzętem
/// Adres liczony od `wCurrentTileBlockMapViewPointer` + szerokość + 6 (wiersz bloków z ramką), jak w asm; blok spoza
/// tabeli zostaje bez zmian.
fn replace_tree_tile_block(gb: &mut Gb) {
    use crate::hw::{SPRITE_FACING_DOWN, SPRITE_FACING_LEFT, SPRITE_FACING_UP};
    let bc = u16::from(gb.wram.cur_map_width).wrapping_add(6);
    let base = gb.wram.current_tile_block_map_view_pointer.wrapping_add(bc);
    let (y_block, x_block) = (gb.wram.y_block_coord, gb.wram.x_block_coord);
    let (rows, column) = match gb.wram.spr1(sprite1::FACING_DIRECTION) {
        SPRITE_FACING_DOWN => (1 + u16::from(y_block != 0), 2),
        SPRITE_FACING_UP => (u16::from(y_block != 0), 2),
        SPRITE_FACING_LEFT => (1, 1 + u16::from(x_block != 0)),
        _ => (1, 2 + u16::from(x_block != 0)),
    };
    let address = base.wrapping_add(bc.wrapping_mul(rows)).wrapping_add(column);
    let block = gb.r8(address);
    let swap = gb
        .data
        .overworld
        .cut_tree_block_swaps
        .iter()
        .find(|[tree, _]| *tree == block)
        .map(|[_, cut]| *cut);
    if let Some(cut) = swap {
        gb.w8(address, cut);
    }
}

/// `hRedrawMapViewRowOffset` ($FFBE).
const H_REDRAW_MAP_VIEW_ROW_OFFSET: u16 = 0xFFBE;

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
    use crate::mem::tests::test_gb;

    #[test]
    fn przesuniecia_animacji_dla_kierunkow() {
        let mut gb = test_gb();
        gb.wram.set_spr1(sprite1::Y_PIXELS, 0x3C);
        gb.wram.set_spr1(sprite1::X_PIXELS, 0x40);
        gb.wram.set_spr1(sprite1::FACING_DIRECTION, 0x08); // w lewo
        assert_eq!(
            get_cut_or_boulder_dust_animation_offsets(&gb),
            (0x3C + 20, 0x40 - 8)
        );
        gb.w8(W_WHICH_ANIMATION_OFFSETS, 1);
        gb.wram.set_spr1(sprite1::FACING_DIRECTION, 0x04); // w górę
        assert_eq!(
            get_cut_or_boulder_dust_animation_offsets(&gb),
            (0x3C - 12, 0x40 + 8)
        );
    }

    #[test]
    fn podmiana_bloku_drzewa_przed_graczem() {
        let mut data = crate::mem::tests::test_data();
        data.overworld.cut_tree_block_swaps = vec![[0x32, 0x6D], [0x3D, 0x36]];
        let mut gb = Gb::after_init(
            std::rc::Rc::default(),
            std::rc::Rc::new(data),
            crate::mem::DivModel::default(),
        );
        gb.wram.cur_map_width = 10;
        gb.wram.current_tile_block_map_view_pointer = 0xC6E8;
        gb.wram.y_block_coord = 1;
        gb.wram.x_block_coord = 0;
        gb.wram.set_spr1(sprite1::FACING_DIRECTION, 0x00); // w dół, dolna połowa bloku → blok niżej
        let address = 0xC6E8 + 16 + 2 * 16 + 2;
        gb.w8(address, 0x32);
        replace_tree_tile_block(&mut gb);
        assert_eq!(gb.r8(address), 0x6D);
        gb.wram.set_spr1(sprite1::FACING_DIRECTION, 0x0C); // w prawo, lewa połowa → blok środkowy
        let address = 0xC6E8 + 16 + 16 + 2;
        gb.w8(address, 0x3D);
        replace_tree_tile_block(&mut gb);
        assert_eq!(gb.r8(address), 0x36);
        gb.w8(address, 0x99); // blok spoza tabeli
        replace_tree_tile_block(&mut gb);
        assert_eq!(gb.r8(address), 0x99);
    }
}
