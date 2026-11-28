//! `engine/overworld/clear_variables.asm`: `ClearVariablesOnEnterMap`.

use crate::home::tilemap::fill_memory;
use crate::mem::Gb;

/// `wWhichTrade` — początek obszaru zerowanego do `wStandingOnWarpPadOrHole`.
const W_WHICH_TRADE: u16 = 0xCD3D;
/// `wStandingOnWarpPadOrHole`.
const W_STANDING_ON_WARP_PAD_OR_HOLE: u16 = 0xCD5B;

/// Zerowanie zmiennych przy wejściu na mapę.
///
/// # Źródło asm
/// `engine/overworld/clear_variables.asm` → `ClearVariablesOnEnterMap` (`hWY = rWY = SCREEN_HEIGHT_PX`,
/// `hAutoBGTransferEnabled = 0`, `wStepCounter`, `wLoneAttackNo`, `hJoyPressed/Released/Held`,
/// `wActionResultOrTookBattleTurn`, `wUnusedMapVariable`, `wCardKeyDoorY/X` = 0, `FillMemory` od `wWhichTrade` do
/// `wStandingOnWarpPadOrHole`).
///
/// # Uproszczenia
/// Zmienne spoza modelu pamięci (walki, karty, wymiany) zeruje [`fill_memory`] tylko, gdy są w modelu.
pub fn clear_variables_on_enter_map(gb: &mut Gb) {
    gb.hram.wy = 144;
    gb.io.wy = 144;
    gb.hram.auto_bg_transfer_enabled = 0;
    gb.wram.step_counter = 0;
    gb.write_symbol("wLoneAttackNo", 0);
    gb.hram.joy_pressed = 0;
    gb.hram.joy_released = 0;
    gb.hram.joy_held = 0;
    gb.write_symbol("wActionResultOrTookBattleTurn", 0);
    gb.write_symbol("wUnusedMapVariable", 0);
    gb.write_symbol("wCardKeyDoorY", 0);
    gb.write_symbol("wCardKeyDoorX", 0);
    fill_memory(
        gb,
        W_WHICH_TRADE,
        W_STANDING_ON_WARP_PAD_OR_HOLE - W_WHICH_TRADE,
        0,
    );
}
