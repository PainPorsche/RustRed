//! `engine/overworld/cut2.asm`: animacja CUT — rozchodzące się połówki drzewa albo wirujące liście (ETAP R41).

use crate::engine::battle::animations::{
    W_COORD_ADJUSTMENT_AMOUNT, adjust_oam_block_x_pos2, adjust_oam_block_y_pos2,
};
use crate::home::vblank::delay_frame;
use crate::mem::Gb;

/// Pierwszy wpis OAM animacji (`wShadowOAMSprite36`).
const SPRITE: usize = 36;

/// Animacja CUT: drzewo — 8 klatek, górna połowa (sprite'y 36–37) w prawo, dolna (38–39) w lewo, z miganiem `rOBP1`;
/// trawa — dwa razy po 16 klatek liści rozchodzących się na boki z zamianą par i opadaniem o 2 piksele.
///
/// # Źródło asm
/// `engine/overworld/cut2.asm` → `AnimCut` (`.cutTreeLoop`, `.grass`, `.cutGrassLoop`),
/// `AnimCutGrass_UpdateOAMEntries`, `AnimCutGrass_SwapOAMEntries`.
pub async fn anim_cut(gb: &mut Gb) {
    if gb.r8(crate::engine::overworld::cut::W_CUT_TILE) != 0x52 {
        for _ in 0..8 {
            gb.w8(W_COORD_ADJUSTMENT_AMOUNT, 1);
            adjust_oam_block_x_pos2(gb, SPRITE, 2);
            gb.w8(W_COORD_ADJUSTMENT_AMOUNT, 0xFF);
            adjust_oam_block_x_pos2(gb, SPRITE + 2, 2);
            gb.io.obp1 ^= 0x64;
            delay_frame(gb).await;
        }
        return;
    }
    for _ in 0..2 {
        anim_cut_grass_update_oam_entries(gb).await;
        anim_cut_grass_swap_oam_entries(gb);
        anim_cut_grass_update_oam_entries(gb).await;
        anim_cut_grass_swap_oam_entries(gb);
        gb.w8(W_COORD_ADJUSTMENT_AMOUNT, 2);
        adjust_oam_block_y_pos2(gb, SPRITE, 4);
    }
}

/// 8 klatek: X liści 36–39 o +1, +2, −2, −1 i miganie `rOBP1`.
///
/// # Źródło asm
/// `engine/overworld/cut2.asm` → `AnimCutGrass_UpdateOAMEntries`.
async fn anim_cut_grass_update_oam_entries(gb: &mut Gb) {
    for _ in 0..8 {
        for (sprite, amount) in [
            (SPRITE, 1_u8),
            (SPRITE + 1, 2),
            (SPRITE + 2, 0xFE),
            (SPRITE + 3, 0xFF),
        ] {
            gb.w8(W_COORD_ADJUSTMENT_AMOUNT, amount);
            adjust_oam_block_x_pos2(gb, sprite, 1);
        }
        gb.io.obp1 ^= 0x64;
        delay_frame(gb).await;
    }
}

/// Zamienia pary wpisów OAM 36–37 i 38–39 (przez `wBuffer`).
///
/// # Źródło asm
/// `engine/overworld/cut2.asm` → `AnimCutGrass_SwapOAMEntries` (trzy `CopyData` po 8 bajtów).
fn anim_cut_grass_swap_oam_entries(gb: &mut Gb) {
    let oam = |sprite: usize| 0xC300_u16 + u16::try_from(sprite * 4).unwrap_or(0);
    gb.copy_mem(oam(SPRITE), crate::ram::W_BUFFER, 8);
    gb.copy_mem(oam(SPRITE + 2), oam(SPRITE), 8);
    gb.copy_mem(crate::ram::W_BUFFER, oam(SPRITE + 2), 8);
}
