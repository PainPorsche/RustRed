//! `engine/events/hidden_events/gym_statues.asm`: posąg przy wejściu do sali (ETAP R43).

use crate::exec::GameResult;
use crate::home::text_script::print_predef_text_id;
use crate::home::window::enable_auto_text_box_drawing;
use crate::hw::{SPRITE_FACING_UP, sprite1};
use crate::mem::Gb;
use crate::ram::W_BEAT_GYM_FLAGS;

/// Posąg sali (gracz patrzy w górę): z odznaką tej sali `GymStatueText2`, bez niej `GymStatueText1`.
///
/// # Źródło asm
/// `engine/events/hidden_events/gym_statues.asm` → `GymStatues` (`MapBadgeFlags` z `data/maps/badge_maps.asm`,
/// `wBeatGymFlags`, `jp PrintPredefTextID`).
///
/// # Zgodność ze sprzętem
/// Poza salą z tabeli (i przy innym kierunku) procedura wraca po `EnableAutoTextBoxDrawing` bez tekstu.
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn gym_statues(gb: &mut Gb) -> GameResult {
    enable_auto_text_box_drawing(gb);
    if gb.wram.spr1(sprite1::FACING_DIRECTION) != SPRITE_FACING_UP {
        return Ok(());
    }
    let map = gb.wram.cur_map;
    let Some(mask) = gb
        .data
        .map_events
        .map_badge_flags
        .iter()
        .find(|[m, _]| *m == map)
        .map(|[_, mask]| *mask)
    else {
        return Ok(());
    };
    let label = if gb.r8(W_BEAT_GYM_FLAGS) & mask == mask {
        "GymStatueText2"
    } else {
        "GymStatueText1"
    };
    match gb.data.text.predef_id(label) {
        Some(id) => print_predef_text_id(gb, id).await,
        None => Ok(()),
    }
}
