//! `engine/battle/scroll_draw_trainer_pic.asm`: obrazek trenera wjeżdża po walce z prawej (ETAP R24).

use crate::home::delay::delay_frames;
use crate::home::text::{coord, poke};
use crate::mem::Gb;
use crate::ram::W_ENEMY_MON_SPECIES2;

/// Wczytuje obrazek trenera i wsuwa go kolumnami od prawej krawędzi ekranu (6 kroków co 4 klatki).
///
/// # Źródło asm
/// `engine/battle/scroll_draw_trainer_pic.asm` → `_ScrollTrainerPicAfterBattle` (`SET_PAL_BATTLE`,
/// `_LoadTrainerPic`, `.scrollLoop`, `.drawTrainerPicLoop`), `DrawTrainerPicColumn`.
///
/// # Uproszczenia
/// Paleta SGB (`RunPaletteCommand`) — bez zmian na DMG.
pub async fn scroll_trainer_pic_after_battle(gb: &mut Gb) {
    gb.w8(W_ENEMY_MON_SPECIES2, 0);
    crate::home::palettes::run_palette_command(gb);
    crate::engine::battle::core::load_trainer_pic(gb).await;
    let mut hl = coord(19, 0);
    for c in 1..7_u8 {
        let mut d = 0_u8;
        let mut column = hl;
        for _ in 0..c {
            draw_trainer_pic_column(gb, column, d);
            column = column.wrapping_add(1);
            d = d.wrapping_add(7);
        }
        delay_frames(gb, 4).await;
        hl = hl.wrapping_sub(1);
    }
}

/// `DrawTrainerPicColumn`: 7 kafelków `d`, `d + 1`, … w dół od `hl`.
fn draw_trainer_pic_column(gb: &mut Gb, hl: u16, d: u8) {
    for row in 0..7_u16 {
        poke(
            gb,
            hl.wrapping_add(row * 20),
            d.wrapping_add(u8::try_from(row).unwrap_or(0)),
        );
    }
}
