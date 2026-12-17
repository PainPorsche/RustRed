//! `ItemUseEscapeRope` (`engine/items/item_effects.asm`): ucieczka z lochu do ostatniego Centrum Pokémon
//! (ETAP R39).

use super::item_use_failed;
use crate::exec::GameResult;
use crate::mem::Gb;
use crate::ram::{
    W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, W_ESCAPED_FROM_BATTLE, W_IS_IN_BATTLE, W_NUM_SAFARI_BALLS,
    W_PSEUDO_ITEM_ID,
};

/// `AGATHAS_ROOM`.
const AGATHAS_ROOM: u8 = 0xF7;
/// `EscapeRopeTilesets`: `FOREST`, `CEMETERY`, `CAVERN`, `FACILITY`, `INTERIOR`.
const ESCAPE_ROPE_TILESETS: [u8; 5] = [3, 15, 17, 22, 16];
/// `wSafariZoneGateCurScript` ($D61F).
const W_SAFARI_ZONE_GATE_CUR_SCRIPT: u16 = 0xD61F;
/// `EVENT_IN_SAFARI_ZONE`.
const EVENT_IN_SAFARI_ZONE: u16 = 0x24F;

/// Escape Rope (i DIG poza walką przez `wPseudoItemID`): w lesie, jaskini, na cmentarzu, w budynkach typu
/// `FACILITY`/`INTERIOR` ustawia warp ucieczki do `wLastBlackoutMap`; dalej pętla mapy
/// (`HandleFlyWarpOrDungeonWarp`) po zamknięciu menu START.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUseEscapeRope` (`.loop`, `.notUsable`), `EscapeRopeTilesets`,
/// `ItemUseReloadOverworldData`, `RemoveUsedItem`.
///
/// # Errors
/// Soft reset w tekście „This isn't the time…”.
pub(super) async fn item_use_escape_rope(gb: &mut Gb) -> GameResult {
    if gb.r8(W_IS_IN_BATTLE) != 0
        || gb.wram.cur_map == AGATHAS_ROOM
        || !ESCAPE_ROPE_TILESETS.contains(&gb.wram.cur_map_tileset)
    {
        return item_use_failed(gb, "_ItemUseNotTimeText").await;
    }
    gb.wram.status_flags6 |=
        (1 << crate::hw::BIT_FLY_WARP) | (1 << crate::engine::battle::consts::BIT_ESCAPE_WARP);
    gb.wram.status_flags4 &= !(1 << crate::hw::BIT_NO_BATTLES);
    gb.wram.set_event(EVENT_IN_SAFARI_ZONE, false);
    gb.w8(W_NUM_SAFARI_BALLS, 0);
    gb.w8(W_SAFARI_ZONE_GATE_CUR_SCRIPT, 0);
    gb.w8(W_ESCAPED_FROM_BATTLE, 1);
    gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 1);
    if gb.r8(W_PSEUDO_ITEM_ID) != 0 {
        return Ok(());
    }
    super::item_use_reload_overworld_data(gb).await;
    crate::home::delay::delay_frames(gb, 30).await;
    super::vitamin::remove_used_item(gb);
    Ok(())
}
