//! `engine/overworld/spinners.asm`: strzałki obracające gracza (Viridian Gym, Rocket Hideout; ETAP R44).

use crate::data::SpinnerSource;
use crate::home::copy2::copy_video_data;
use crate::hw::{FACILITY, GYM, sprite1};
use crate::mem::{Gb, V_CHARS2};

/// Obraca gracza o 90° i podmienia cztery kafelki strzałek tilesetu na następną klatkę animacji.
///
/// # Źródło asm
/// `engine/overworld/spinners.asm` → `LoadSpinnerArrowTiles` (`wSpritePlayerStateData1ImageIndex / 4` →
/// `SpinnerPlayerFacingDirections`; `FacilitySpinnerArrows` w tilesecie `FACILITY`, inaczej `GymSpinnerArrows`;
/// przy parzystym `wSimulatedJoypadStatesIndex` druga połowa tabeli — kafelki tilesetu, przy nieparzystym
/// `SpinnerArrowAnimTiles`; `.loop`: 4 × `CopyVideoData` po 1 kafelku).
///
/// # Zgodność ze sprzętem
/// Każdy `CopyVideoData` czeka na `VBlank` — 4 klatki.
///
/// # Uproszczenia
/// Indeks obrazka gracza ≥ 16 (poza tabelą — w asm dalsze bajty ROM-u) zostawia indeks bez zmian.
pub async fn load_spinner_arrow_tiles(gb: &mut Gb) {
    let image = gb.wram.spr1(sprite1::IMAGE_INDEX);
    if let Some(&next) = gb.data.map_events.spinner_facing.get(usize::from(image >> 2)) {
        gb.wram.set_spr1(sprite1::IMAGE_INDEX, next);
    }
    let tileset = if gb.wram.cur_map_tileset == FACILITY {
        FACILITY
    } else {
        GYM
    };
    let table = if tileset == FACILITY {
        &gb.data.map_events.facility_spinner_arrows
    } else {
        &gb.data.map_events.gym_spinner_arrows
    };
    let half = if gb.wram.simulated_joypad_states_index & 1 == 0 {
        4
    } else {
        0
    };
    let copies: Vec<_> = table
        .iter()
        .skip(half)
        .take(4)
        .map(|entry| {
            let tile = match entry.source {
                SpinnerSource::Anim(n) => gb.data.map_events.spinner_anim_tiles.get(usize::from(n)).copied(),
                SpinnerSource::Tileset(n) => gb
                    .data
                    .tileset(tileset)
                    .and_then(|t| t.tiles.get(usize::from(n)))
                    .copied(),
            };
            (V_CHARS2 + u16::from(entry.dest), tile.unwrap_or([0; 64]))
        })
        .collect();
    for (dest, tile) in copies {
        copy_video_data(gb, dest, &[tile]).await;
    }
}
