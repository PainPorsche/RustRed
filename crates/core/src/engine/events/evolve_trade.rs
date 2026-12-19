//! `engine/events/evolve_trade.asm`: ewolucja po wymianie z NPC (ETAP R43).

use crate::exec::GameResult;
use crate::mem::Gb;
use crate::ram::{W_FORCE_EVOLUTION, W_IN_GAME_TRADE_RECEIVE_MON_NAME, W_LINK_STATE};

/// `LINK_STATE_TRADING`.
const LINK_STATE_TRADING: u8 = 0x32;

/// Ewolucja otrzymanego Pokémona, gdy jego nazwa zaczyna się na „G” albo „SP” (ślad wymian GRAVELERA i HAUNTERA
/// z japońskiej wersji Blue — w Red żadna wymiana tego nie spełnia).
///
/// # Źródło asm
/// `engine/events/evolve_trade.asm` → `InGameTrade_CheckForTradeEvo` (`.nameMatched`: `wWhichPokemon` = ostatni,
/// `wForceEvolution = TRUE`, `LINK_STATE_TRADING`, `TryEvolvingMon`, `PlayDefaultMusic`).
///
/// # Errors
/// Soft reset w tekstach ewolucji.
pub async fn in_game_trade_check_for_trade_evo(gb: &mut Gb) -> GameResult {
    let first = gb.r8(W_IN_GAME_TRADE_RECEIVE_MON_NAME);
    let second = gb.r8(W_IN_GAME_TRADE_RECEIVE_MON_NAME + 1);
    let letter = |c: &str| gb.data.text.encode(c).and_then(|b| b.first().copied());
    let matched = Some(first) == letter("G") || (Some(first) == letter("S") && Some(second) == letter("P"));
    if !matched {
        return Ok(());
    }
    gb.wram.which_pokemon = gb.wram.party_count.wrapping_sub(1);
    gb.w8(W_FORCE_EVOLUTION, 1);
    gb.w8(W_LINK_STATE, LINK_STATE_TRADING);
    Box::pin(crate::engine::pokemon::evos_moves::try_evolving_mon(gb)).await?;
    gb.w8(W_LINK_STATE, 0);
    crate::home::audio::play_default_music(gb).await;
    Ok(())
}
