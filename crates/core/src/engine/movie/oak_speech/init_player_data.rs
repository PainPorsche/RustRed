//! `engine/movie/oak_speech/init_player_data.asm`: `InitPlayerData2` (ETAP R7b).

use crate::engine::overworld::toggleable_objects::initialize_toggleable_objects_flags;
use crate::home::random::random;
use crate::mem::Gb;

/// Dane nowego gracza: losowy numer, puste listy drużyny, pudełka, plecaka i PC, 3000 zł, bez odznak i żetonów,
/// wyzerowane postępy gry i flagi obiektów przełączanych.
///
/// # Źródło asm
/// `engine/movie/oak_speech/init_player_data.asm` → `InitPlayerData2` (`Random` → `wPlayerID` = `hRandomSub`,
/// `Random` → `wPlayerID + 1` = `hRandomAdd`, `wUnusedPlayerDataByte = $FF`, `InitializeEmptyList` × 4,
/// `START_MONEY` = $3000 w BCD, `wMonDataLocation = 0`, `wObtainedBadges`, `wPlayerCoins`, `FillMemory`
/// `wGameProgressFlags`, `jp InitializeToggleableObjectsFlags`).
///
/// # Uproszczenia
/// Flaga C przed `Random` (zależna od kodu `Predef`) przyjęta jako 0 — w testach zgodności wynik i tak pochodzi
/// z golden trace'u (D46).
pub fn init_player_data2(gb: &mut Gb) {
    random(gb, false);
    gb.wram.player_id[0] = gb.hram.random_sub;
    random(gb, false);
    gb.wram.player_id[1] = gb.hram.random_add;
    gb.wram.unused_player_data_byte = 0xFF;
    // `InitializeEmptyList`: licznik 0 i $FF zaraz za nim.
    gb.wram.party_count = 0;
    gb.wram.party_species[0] = 0xFF;
    gb.wram.box_count = 0;
    gb.wram.box_species[0] = 0xFF;
    gb.wram.num_bag_items = 0;
    gb.wram.bag_items[0] = 0xFF;
    gb.wram.num_box_items = 0;
    gb.wram.box_items[0] = 0xFF;
    gb.wram.player_money = [0x00, 0x30, 0x00]; // START_MONEY = $3000 (BCD)
    gb.wram.mon_data_location = 0;
    gb.wram.obtained_badges = [0; 2];
    gb.wram.player_coins = [0; 2];
    gb.wram.game_progress_flags.fill(0);
    initialize_toggleable_objects_flags(gb);
}
