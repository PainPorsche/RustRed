//! `engine/battle/init_battle_variables.asm`: `InitBattleVariables` (ETAP R9a).

use crate::home::vblank::delay_frame;
use crate::hw::{BATTLE_TYPE_SAFARI, SAFARI_ZONE_CENTER_REST_HOUSE, SAFARI_ZONE_EAST};
use crate::mem::Gb;
use crate::ram::{
    W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, W_BATTLE_MON_SPECIES, W_BATTLE_RESULT, W_BATTLE_TYPE,
    W_CRITICAL_HIT_OR_OHKO, W_ESCAPED_FROM_BATTLE, W_LIST_SCROLL_OFFSET, W_LOW_HEALTH_ALARM,
    W_MAP_PAL_OFFSET, W_MISC_BATTLE_DATA, W_MISC_BATTLE_DATA_END, W_PARTY_AND_BILLS_PC_SAVED_MENU_ITEM,
    W_PARTY_GAIN_EXP_FLAGS, W_PLAYER_HP_BAR_COLOR, W_PLAYER_MON_NUMBER, W_SAVED_TILE_ANIMATIONS,
    W_TEST_BATTLE_PLAYER_SELECTED_MOVE,
};

/// Zeruje zmienne walki, zapamiętuje animację kafelków mapy i włącza muzykę walki.
///
/// # Źródło asm
/// `engine/battle/init_battle_variables.asm` → `InitBattleVariables` (`wMiscBattleData` … `wMiscBattleDataEnd`,
/// `wTestBattlePlayerSelectedMove = POUND`, Safari Zone → `BATTLE_TYPE_SAFARI`); `audio/play_battle_music.asm` →
/// `PlayBattleMusic` (`SFX_STOP_ALL_MUSIC`, `DelayFrame`, `PlayMusic`).
///
/// # Uproszczenia
/// Muzyka nie gra — zostaje `DelayFrame` i zerowanie `wLowHealthAlarm`.
pub async fn init_battle_variables(gb: &mut Gb) {
    let tile_animations = gb.hram.tile_animations;
    gb.w8(W_SAVED_TILE_ANIMATIONS, tile_animations);
    gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
    gb.w8(W_BATTLE_RESULT, 0);
    gb.fill_mem(W_PARTY_AND_BILLS_PC_SAVED_MENU_ITEM, 4, 0);
    gb.w8(W_LIST_SCROLL_OFFSET, 0);
    gb.w8(W_CRITICAL_HIT_OR_OHKO, 0);
    gb.w8(W_BATTLE_MON_SPECIES, 0);
    gb.w8(W_PARTY_GAIN_EXP_FLAGS, 0);
    gb.w8(W_PLAYER_MON_NUMBER, 0);
    gb.w8(W_ESCAPED_FROM_BATTLE, 0);
    gb.w8(W_MAP_PAL_OFFSET, 0);
    gb.fill_mem(W_PLAYER_HP_BAR_COLOR, 2, 0);
    gb.fill_mem(W_MISC_BATTLE_DATA, W_MISC_BATTLE_DATA_END - W_MISC_BATTLE_DATA, 0);
    gb.w8(W_TEST_BATTLE_PLAYER_SELECTED_MOVE, 1); // POUND
    let map = gb.wram.cur_map;
    if (SAFARI_ZONE_EAST..SAFARI_ZONE_CENTER_REST_HOUSE).contains(&map) {
        gb.w8(W_BATTLE_TYPE, BATTLE_TYPE_SAFARI);
    }
    // PlayBattleMusic
    gb.w8(W_LOW_HEALTH_ALARM, 0);
    delay_frame(gb).await;
}
