//! `engine/battle/end_of_battle.asm`: `EndOfBattle` (ETAP R9a).

use crate::home::audio::wait_for_sound_to_finish;
use crate::home::palettes::gb_pal_white_out;
use crate::hw::BIT_WILD_ENCOUNTER_COOLDOWN;
use crate::mem::Gb;
use crate::ram::{
    W_BATTLE_RESULT, W_BATTLE_STATUS_DATA, W_BATTLE_STATUS_DATA_END, W_BATTLE_TYPE, W_CHANNEL_SOUND_IDS,
    W_CUR_OPPONENT, W_ESCAPED_FROM_BATTLE, W_FORCE_PLAYER_TO_CHOOSE_MON, W_IS_IN_BATTLE,
    W_LIST_SCROLL_OFFSET, W_LOW_HEALTH_ALARM, W_MOVE_MISSED, W_NUM_RUN_ATTEMPTS,
    W_PARTY_AND_BILLS_PC_SAVED_MENU_ITEM, W_PLAYER_MONEY, W_TOTAL_PAY_DAY_MONEY,
};

/// Kończy walkę: zeruje zmienne walki, włącza blokadę spotkań i wybiela ekran.
///
/// # Źródło asm
/// `engine/battle/end_of_battle.asm` → `EndOfBattle` (`.notLinkBattle`, `.resetVariables`).
///
/// # Uproszczenia
/// Walka przez kabel. Pieniądze z Pay Day (`AddBCDPredef`, `PickUpPayDayMoneyText`) — ETAP R12; ewolucja
/// (`EvolutionAfterBattle`) — ETAP R16.
///
/// # Errors
/// Soft reset w tekście Pay Day i w ewolucji.
pub async fn end_of_battle(gb: &mut Gb) -> crate::exec::GameResult {
    if gb.r8(W_BATTLE_RESULT) == 0 {
        if (0..3).any(|i| gb.r8(W_TOTAL_PAY_DAY_MONEY + i) != 0) {
            crate::engine::math::bcd::add_bcd(gb, W_PLAYER_MONEY + 2, W_TOTAL_PAY_DAY_MONEY + 2, 3);
            crate::engine::battle::effects::print_far(gb, &["_PickUpPayDayMoneyText"]).await?;
        }
        gb.w8(crate::ram::W_FORCE_EVOLUTION, 0);
        crate::engine::pokemon::evos_moves::evolution_after_battle(gb).await?;
    }
    gb.w8(W_LOW_HEALTH_ALARM, 0);
    gb.w8(W_CHANNEL_SOUND_IDS + 4, 0);
    // Wyzerowany kanał 5 kończy efekt (np. `SFX_PRESS_AB` po ostatnim tekście): `WaitForSoundToFinish` niżej nie czeka.
    gb.sound_end = gb.sound_end.min(gb.frame);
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
    for i in 0..4 {
        // ETAP R16: po ewolucji VBlank bywa w zerowaniu (wyrocznia `# pc`, HL = następny bajt; w grze bez).
        let at = W_PARTY_AND_BILLS_PC_SAVED_MENU_ITEM + i;
        crate::home::update_sprites::work_vblank_at_hl(gb, "EndOfBattle.resetVariables", at, false).await;
        gb.w8(at, 0);
    }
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
    Ok(())
}
