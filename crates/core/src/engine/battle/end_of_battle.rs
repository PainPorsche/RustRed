//! `engine/battle/end_of_battle.asm`: `EndOfBattle` (ETAP R9a).

use crate::home::audio::wait_for_sound_to_finish;
use crate::home::palettes::gb_pal_white_out;
use crate::hw::BIT_WILD_ENCOUNTER_COOLDOWN;
use crate::mem::Gb;
use crate::ram::{
    W_BATTLE_RESULT, W_BATTLE_STATUS_DATA, W_BATTLE_STATUS_DATA_END, W_BATTLE_TYPE, W_CHANNEL_SOUND_IDS,
    W_CUR_OPPONENT, W_ESCAPED_FROM_BATTLE, W_FORCE_PLAYER_TO_CHOOSE_MON, W_IS_IN_BATTLE,
    W_LIST_SCROLL_OFFSET, W_LOW_HEALTH_ALARM, W_MOVE_MISSED, W_NUM_RUN_ATTEMPTS,
    W_PARTY_AND_BILLS_PC_SAVED_MENU_ITEM,
};

/// Kończy walkę: zeruje zmienne walki, włącza blokadę spotkań i wybiela ekran.
///
/// # Źródło asm
/// `engine/battle/end_of_battle.asm` → `EndOfBattle` (`.notLinkBattle`, `.resetVariables`).
///
/// # Uproszczenia
/// Walka przez kabel, pieniądze z Pay Day i ewolucja po wygranej (`wBattleResult` = 0) — ETAP R9b (zapis
/// w konsoli).
pub async fn end_of_battle(gb: &mut Gb) {
    if gb.r8(W_BATTLE_RESULT) == 0 {
        gb.port.log("[R9b] Pay Day i ewolucja po walce — kolejny etap");
    }
    gb.w8(W_LOW_HEALTH_ALARM, 0);
    gb.w8(W_CHANNEL_SOUND_IDS + 4, 0);
    for address in [
        W_IS_IN_BATTLE,
        W_BATTLE_TYPE,
        W_MOVE_MISSED,
        W_CUR_OPPONENT,
        W_FORCE_PLAYER_TO_CHOOSE_MON,
        W_NUM_RUN_ATTEMPTS,
        W_ESCAPED_FROM_BATTLE,
    ] {
        gb.w8(address, 0);
    }
    gb.fill_mem(W_PARTY_AND_BILLS_PC_SAVED_MENU_ITEM, 4, 0);
    gb.w8(W_LIST_SCROLL_OFFSET, 0);
    gb.fill_mem(
        W_BATTLE_STATUS_DATA,
        W_BATTLE_STATUS_DATA_END - W_BATTLE_STATUS_DATA,
        0,
    );
    gb.wram.status_flags2 |= 1 << BIT_WILD_ENCOUNTER_COOLDOWN;
    wait_for_sound_to_finish(gb).await;
    gb_pal_white_out(gb);
    gb.wram.destination_warp_id = 0xFF;
}
