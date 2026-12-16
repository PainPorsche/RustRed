//! `engine/events/set_blackout_map.asm`: mapa powrotu po porażce (ETAP R37).

use crate::mem::Gb;
use crate::ram::W_LAST_BLACKOUT_MAP;

/// Zapamiętuje `wLastMap` jako miejsce powrotu po porażce, Teleporcie i Digu (domy w Safari Zone się nie liczą).
///
/// # Źródło asm
/// `engine/events/set_blackout_map.asm` → `SetLastBlackoutMap` (`.loop`, `.notresthouse`),
/// `data/maps/rest_house_maps.asm`.
///
/// # Uproszczenia
/// Brak.
pub fn set_last_blackout_map(gb: &mut Gb) {
    let map = gb.wram.cur_map;
    if !gb.data.overworld.safari_zone_rest_houses.contains(&map) {
        let last = gb.wram.last_map;
        gb.w8(W_LAST_BLACKOUT_MAP, last);
    }
}
