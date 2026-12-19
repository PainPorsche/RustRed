//! `engine/overworld/ledges.asm`: `HandleLedges` — skok z półki.

use crate::engine::overworld::player_state::get_tile_and_coords_in_front_of_player;
use crate::home::copy2::copy_video_data_double;
use crate::home::map_objects::start_simulating_joypad_states;
use crate::home::oam::write_oam_block;
use crate::hw::{BIT_LEDGE_OR_FISHING, PAD_BUTTONS, PAD_CTRL_PAD, sprite1};
use crate::mem::Gb;

/// Kafelek sprite'a z cieniem skoku (`vChars1 tile $7f` = kafelek sprite'a $FF).
const SHADOW_TILE: u8 = 0xFF;

/// Rozpoczyna skok, gdy gracz stoi przed półką i trzyma właściwy kierunek.
///
/// # Źródło asm
/// `engine/overworld/ledges.asm` → `HandleLedges` (tylko tileset `OVERWORLD` = 0; tabela `LedgeTiles`: kierunek
/// sprite'a, kafelek pod graczem (8, 9), kafelek przed graczem, przycisk), `StartSimulatingJoypadStates`,
/// dwa symulowane stany przycisku, `LoadHoppingShadowOAM`.
///
/// # Zgodność ze sprzętem
/// `LoadHoppingShadowOAM` → `CopyVideoDataDouble` czeka na VBlank: początek skoku trwa **jedną klatkę więcej**
/// niż zwykły krok (potwierdzone golden trace'em Route 1). Cień: blok OAM 9 (wpisy 36–39) w (Y $54, X $48).
///
/// # Uproszczenia
/// Dźwięk `SFX_LEDGE` pominięty (dźwięk poza zakresem).
pub async fn handle_ledges(gb: &mut Gb) {
    // ETAP R44: przy wielu NPC (Viridian Gym) VBlank bywa na początku `HandleLedges` (tylko z wyroczni testów).
    if gb.vblank_labels.is_some() {
        crate::home::update_sprites::work_vblank_at(gb, "HandleLedges", false).await;
    }
    if gb.wram.movement_flags & (1 << BIT_LEDGE_OR_FISHING) != 0 || gb.wram.cur_map_tileset != 0 {
        return;
    }
    get_tile_and_coords_in_front_of_player(gb);
    let b = gb.wram.spr1(sprite1::FACING_DIRECTION);
    let c = gb.wram.tile(8, 9).unwrap_or(0);
    let d = gb.wram.tile_in_front_of_player;
    let Some(e) = gb
        .data
        .overworld
        .ledge_tiles
        .iter()
        .find(|row| row[0] == b && row[1] == c && row[2] == d)
        .map(|row| row[3])
    else {
        return;
    };
    if gb.hram.joy_held & e == 0 {
        return;
    }
    gb.wram.joy_ignore = PAD_BUTTONS | PAD_CTRL_PAD;
    gb.wram.movement_flags |= 1 << BIT_LEDGE_OR_FISHING;
    start_simulating_joypad_states(gb);
    gb.wram.simulated_joypad_states[0] = e;
    gb.wram.simulated_joypad_states[1] = e;
    gb.wram.simulated_joypad_states_index = 2;
    load_hopping_shadow_oam(gb).await;
}

/// Grafika i wpisy OAM cienia pod skaczącym graczem.
///
/// # Źródło asm
/// `engine/overworld/ledges.asm` → `LoadHoppingShadowOAM` (`CopyVideoDataDouble` 1 kafelka, `WriteOAMBlock`
/// z `a = 9`, `b = $54`, `c = $48`, `LedgeHoppingShadowOAMBlock`).
///
/// # Zgodność ze sprzętem
/// Jedna klatka (kopia w VBlank), potem zapis OAM — w tej samej kolejności co w asm.
///
/// # Uproszczenia
/// Brak.
async fn load_hopping_shadow_oam(gb: &mut Gb) {
    let shadow = gb.data.overworld.ledge_shadow;
    copy_video_data_double(gb, u16::from(SHADOW_TILE), shadow).await;
    let tiles = gb.data.overworld.ledge_shadow_oam.clone();
    write_oam_block(gb, 9, 0x54, 0x48, &tiles);
}
