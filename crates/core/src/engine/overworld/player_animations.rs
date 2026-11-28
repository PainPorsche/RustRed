//! `engine/overworld/player_animations.asm`: `_HandleMidJump` — skok z półki.

use crate::exec::GameResult;
use crate::home::palettes::delay3;
use crate::home::update_sprites::update_sprites;
use crate::hw::{BIT_LEDGE_OR_FISHING, BIT_SCRIPTED_MOVEMENT_STATE, sprite1};
use crate::mem::Gb;

/// Jedna klatka skoku: Y sprite'a gracza z `PlayerJumpingYScreenCoords`; po 16 klatkach koniec skoku.
///
/// # Źródło asm
/// `engine/overworld/player_animations.asm` → `_HandleMidJump` (`home/overworld.asm:HandleMidJump` to `farjp`).
///
/// # Zgodność ze sprzętem
/// Indeks rośnie co wywołanie (raz na iterację `OverworldLoop`); przy 16 (`cp $10`): gdy krok się skończył —
/// `UpdateSprites`, `Delay3` (3 klatki), zerowanie `hJoyHeld/Pressed/Released`, indeksu, `BIT_LEDGE_OR_FISHING`,
/// `BIT_SCRIPTED_MOVEMENT_STATE` i `wJoyIgnore`.
///
/// # Uproszczenia
/// Brak.
///
/// # Errors
/// Nie zwraca błędu (typ wyniku dla spójności z procedurami, które czekają klatki).
pub async fn handle_mid_jump_(gb: &mut Gb) -> GameResult {
    let index = gb.wram.player_jumping_y_screen_coords_index;
    let next = index.wrapping_add(1);
    if next < 0x10 {
        gb.wram.player_jumping_y_screen_coords_index = next;
        let y = gb
            .data
            .overworld
            .player_jumping_y_screen_coords
            .get(usize::from(index))
            .copied()
            .unwrap_or(0x3C);
        gb.wram.set_spr1(sprite1::Y_PIXELS, y);
        return Ok(());
    }
    if gb.wram.walk_counter != 0 {
        return Ok(());
    }
    update_sprites(gb);
    delay3(gb).await;
    gb.hram.joy_held = 0;
    gb.hram.joy_pressed = 0;
    gb.hram.joy_released = 0;
    gb.wram.player_jumping_y_screen_coords_index = 0;
    gb.wram.movement_flags &= !(1 << BIT_LEDGE_OR_FISHING);
    gb.wram.status_flags5 &= !(1 << BIT_SCRIPTED_MOVEMENT_STATE);
    gb.wram.joy_ignore = 0;
    Ok(())
}

/// Czy gracz stoi na padzie teleportu (1) albo dziurze (2): zapis do `wStandingOnWarpPadOrHole`.
///
/// # Źródło asm
/// `engine/overworld/player_animations.asm` → `IsPlayerStandingOnWarpPadOrHole` (`WarpPadAndHoleData`).
pub fn is_player_standing_on_warp_pad_or_hole(gb: &mut Gb) {
    let tileset = gb.wram.cur_map_tileset;
    let tile = gb.wram.tile(8, 9).unwrap_or(0);
    let value = gb
        .data
        .overworld
        .warp_pad_hole
        .iter()
        .find(|[t, id, _]| *t == tileset && *id == tile)
        .map_or(0, |row| row[2]);
    gb.wram.standing_on_warp_pad_or_hole = value;
}
