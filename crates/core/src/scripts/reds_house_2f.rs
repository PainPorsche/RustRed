//! `scripts/RedsHouse2F.asm`: skrypt pokoju Reda (ETAP R7b).

use crate::home::window::enable_auto_text_box_drawing;
use crate::hw::PLAYER_DIR_UP;
use crate::mem::Gb;

/// `wRedsHouse2FCurScript`: `SCRIPT_REDSHOUSE2F_DEFAULT` (0) → `SCRIPT_REDSHOUSE2F_NOOP` (1).
const SCRIPT_REDSHOUSE2F_NOOP: u8 = 1;

/// Skrypt pokoju Reda: przy pierwszym wejściu (nowa gra) gracz patrzy w górę.
///
/// # Źródło asm
/// `scripts/RedsHouse2F.asm` → `RedsHouse2F_Script` (`EnableAutoTextBoxDrawing`, `CallFunctionInTable` po
/// `wRedsHouse2FCurScript`), `RedsHouse2FDefaultScript` (`hJoyHeld = 0`, `wPlayerMovingDirection = PLAYER_DIR_UP`,
/// `wRedsHouse2FCurScript = SCRIPT_REDSHOUSE2F_NOOP`), `RedsHouse2FNoopScript`.
///
/// # Uproszczenia
/// Brak.
pub fn reds_house_2f_script(gb: &mut Gb) {
    enable_auto_text_box_drawing(gb);
    if gb.read_symbol("wRedsHouse2FCurScript") == Some(0) {
        gb.hram.joy_held = 0;
        gb.wram.player_moving_direction = PLAYER_DIR_UP;
        gb.write_symbol("wRedsHouse2FCurScript", SCRIPT_REDSHOUSE2F_NOOP);
    }
}
