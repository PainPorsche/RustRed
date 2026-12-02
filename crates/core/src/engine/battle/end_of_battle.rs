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

/// `wForceEvolution`.
const W_FORCE_EVOLUTION: u16 = 0xCCD4;
/// `wEvolutionOccurred`.
const W_EVOLUTION_OCCURRED: u16 = 0xD121;
/// `wPartyCount` (gatunki od następnego bajtu, koniec `$FF`).
const W_PARTY_COUNT: u16 = 0xD163;
/// `wCanEvolveFlags`.
const W_CAN_EVOLVE_FLAGS: u16 = 0xCCD3;

/// Pętla po drużynie: `wWhichPokemon`, `wEvoOldSpecies` i flaga `wCanEvolveFlags` każdego Pokémona.
///
/// # Źródło asm
/// `engine/pokemon/evos_moves.asm` → `EvolutionAfterBattle` (`Evolution_PartyMonLoop`, `.done`).
///
/// # Uproszczenia
/// Sama ewolucja (`.evoEntryLoop`, `EvolveMon`) — ETAP R16 (zapis w konsoli).
fn evolution_after_battle(gb: &mut Gb) {
    gb.w8(W_EVOLUTION_OCCURRED, 0);
    let mut which: u8 = 0;
    loop {
        let species = gb.r8(W_PARTY_COUNT + 1 + u16::from(which));
        if species == 0xFF || which > 6 {
            break;
        }
        gb.wram.naming_screen_name_length = species; // wEvoOldSpecies
        if gb.r8(W_CAN_EVOLVE_FLAGS) & (1 << which) != 0 {
            gb.port.log("[R16] ewolucja po walce — kolejny etap");
        }
        which += 1;
    }
    gb.wram.which_pokemon = which;
}

/// Kończy walkę: zeruje zmienne walki, włącza blokadę spotkań i wybiela ekran.
///
/// # Źródło asm
/// `engine/battle/end_of_battle.asm` → `EndOfBattle` (`.notLinkBattle`, `.resetVariables`).
///
/// # Uproszczenia
/// Walka przez kabel; sama ewolucja — R16 (zapis w konsoli). Pętla `EvolutionAfterBattle` po drużynie działa jak
/// w oryginale (ETAP R9b1); pieniądze z Pay Day (`AddBCDPredef`, `PickUpPayDayMoneyText`) — ETAP R12.
///
/// # Errors
/// Soft reset w tekście Pay Day.
pub async fn end_of_battle(gb: &mut Gb) -> crate::exec::GameResult {
    if gb.r8(W_BATTLE_RESULT) == 0 {
        if (0..3).any(|i| gb.r8(W_TOTAL_PAY_DAY_MONEY + i) != 0) {
            crate::engine::math::bcd::add_bcd(gb, W_PLAYER_MONEY + 2, W_TOTAL_PAY_DAY_MONEY + 2, 3);
            crate::engine::battle::effects::print_far(gb, &["_PickUpPayDayMoneyText"]).await?;
        }
        gb.w8(W_FORCE_EVOLUTION, 0);
        evolution_after_battle(gb);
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
    Ok(())
}
