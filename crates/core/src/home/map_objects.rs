//! `home/map_objects.asm`: `StartSimulatingJoypadStates`, `SetSpriteFacingDirection(AndDelay)`, `DecodeRLEList`,
//! `SetSpriteMovementBytesToFF` (ETAP R8a), `IsItemInBag` (ETAP R26), `ArePlayerCoordsInArray`, `CheckCoords`,
//! `CheckBoulderCoords` (ETAP R41).

use crate::hw::{BIT_SCRIPTED_MOVEMENT_STATE, sprite2};
use crate::mem::Gb;

/// `wCoordIndex` ($CD3D): numer (od 1) pasującego wpisu tablicy współrzędnych.
pub const W_COORD_INDEX: u16 = 0xCD3D;

/// Czy (`y`, `x`) jest w tablicy par (Y, X); `wCoordIndex` = numer wpisu (od 1) przy trafieniu, inaczej liczba
/// przejrzanych wpisów.
///
/// # Źródło asm
/// `home/map_objects.asm` → `CheckCoords` (`.loop`, `.compareXCoord`, `.notInArray`).
///
/// # Zgodność ze sprzętem
/// Licznik rośnie przy każdym wpisie, także przy niepasującym Y — jak w asm.
pub fn check_coords(gb: &mut Gb, y: u8, x: u8, coords: &[(u8, u8)]) -> bool {
    let mut index = 0_u8;
    for &(cy, cx) in coords {
        index = index.wrapping_add(1);
        gb.w8(W_COORD_INDEX, index);
        if cy == y && cx == x {
            return true;
        }
    }
    gb.w8(W_COORD_INDEX, index);
    false
}

/// [`check_coords`] dla pozycji gracza (`wYCoord`, `wXCoord`).
///
/// # Źródło asm
/// `home/map_objects.asm` → `ArePlayerCoordsInArray`.
pub fn are_player_coords_in_array(gb: &mut Gb, coords: &[(u8, u8)]) -> bool {
    let (y, x) = (gb.wram.y_coord, gb.wram.x_coord);
    check_coords(gb, y, x, coords)
}

/// [`check_coords`] dla pozycji głazu `hSpriteIndex` (`MAPY`/`MAPX` minus 4).
///
/// # Źródło asm
/// `home/map_objects.asm` → `CheckBoulderCoords`.
pub fn check_boulder_coords(gb: &mut Gb, coords: &[(u8, u8)]) -> bool {
    let offset = gb.hram.text_id.rotate_left(4);
    let y = gb.wram.spr2(offset | sprite2::MAP_Y).wrapping_sub(4);
    let x = gb.wram.spr2(offset | sprite2::MAP_X).wrapping_sub(4);
    check_coords(gb, y, x, coords)
}

/// Włącza symulowanie przycisków przez grę.
///
/// # Źródło asm
/// `home/map_objects.asm` → `StartSimulatingJoypadStates` (`wOverrideSimulatedJoypadStatesMask = 0`,
/// `wSpritePlayerStateData2MovementByte1 = 0`, `set BIT_SCRIPTED_MOVEMENT_STATE, [wStatusFlags5]`).
///
/// # Zgodność ze sprzętem
/// Bez klatek.
///
/// # Uproszczenia
/// Brak.
pub fn start_simulating_joypad_states(gb: &mut Gb) {
    gb.wram.override_simulated_joypad_states_mask = 0;
    gb.wram.set_spr2(sprite2::MOVEMENT_BYTE1, 0);
    gb.wram.status_flags5 |= 1 << BIT_SCRIPTED_MOVEMENT_STATE;
}

/// Kierunek sprite'a `sprite` (`hSpriteIndex`) = `facing` (`hSpriteFacingDirection`), potem 6 klatek.
///
/// # Źródło asm
/// `home/map_objects.asm` → `SetSpriteFacingDirectionAndDelay` (`SetSpriteFacingDirection`, `DelayFrames(6)`).
///
/// # Uproszczenia
/// Brak.
pub async fn set_sprite_facing_direction_and_delay(gb: &mut Gb, sprite: u8, facing: u8) {
    set_sprite_facing_direction(gb, sprite, facing);
    crate::home::delay::delay_frames(gb, 6).await;
}

/// `SPRITESTATEDATA1_FACINGDIRECTION` sprite'a `sprite` = `facing` (z `hSpriteIndex` i `hSpriteFacingDirection`).
///
/// # Źródło asm
/// `home/map_objects.asm` → `SetSpriteFacingDirection`, `GetPointerWithinSpriteStateData1`.
pub fn set_sprite_facing_direction(gb: &mut Gb, sprite: u8, facing: u8) {
    gb.write_symbol("hSpriteIndex", sprite);
    gb.write_symbol("hSpriteFacingDirection", facing);
    gb.wram.set_spr1(
        sprite.wrapping_shl(4) | crate::hw::sprite1::FACING_DIRECTION,
        facing,
    );
}

/// Gdy gracz (Y = `y`, X = `x`) stoi na polu strzałki z listy `arrows`, rozwija jej ruch do
/// `wSimulatedJoypadStatesEnd` i zwraca nowy `wSimulatedJoypadStatesIndex`; `$FF`, gdy pola nie ma na liście.
///
/// # Źródło asm
/// `home/map_objects.asm` → `DecodeArrowMovementRLE` (`.nextArrowMovementTileEntry1/2`, `DecodeRLEList`,
/// `dec a`, `wSimulatedJoypadStatesIndex`).
///
/// # Uproszczenia
/// Brak.
pub fn decode_arrow_movement_rle(gb: &mut Gb, y: u8, x: u8, arrows: &[crate::data::ArrowTile]) -> u8 {
    let Some(arrow) = arrows.iter().find(|a| a.y == y && a.x == x) else {
        return 0xFF;
    };
    let count = decode_rle_list(gb, W_SIMULATED_JOYPAD_STATES_END, &arrow.moves);
    let index = count.wrapping_sub(1);
    gb.wram.simulated_joypad_states_index = index;
    index
}

/// `wSimulatedJoypadStatesEnd` ($CCD3).
const W_SIMULATED_JOYPAD_STATES_END: u16 = 0xCCD3;

/// Rozwija listę RLE (pary wartość, liczba powtórzeń, koniec $FF) pod adres `hl`; zwraca liczbę bajtów z $FF.
///
/// # Źródło asm
/// `home/map_objects.asm` → `DecodeRLEList` (`wRLEByteCount`, `hRLEByteValue`, `FillMemory`, końcowe $FF).
///
/// # Zgodność ze sprzętem
/// `hRLEByteValue` to ten sam bajt co `hPreviousTileset` — zostaje w nim ostatnia wartość listy (ma znaczenie przy
/// następnym `LoadTilesetHeader`).
pub fn decode_rle_list(gb: &mut Gb, hl: u16, list: &[(u8, u8)]) -> u8 {
    gb.wram.rle_byte_count = 0;
    let mut at = hl;
    for &(value, count) in list {
        gb.hram.warp_destination_map = value; // hRLEByteValue = hPreviousTileset ($FF8B)
        gb.wram.rle_byte_count = gb.wram.rle_byte_count.wrapping_add(count);
        crate::home::tilemap::fill_memory(gb, at, u16::from(count), value);
        at = at.wrapping_add(u16::from(count));
    }
    gb.write_address(at, 0xFF);
    gb.wram.rle_byte_count.wrapping_add(1)
}

/// Bajty ruchu sprite'a `sprite`: 1 = `STAY` ($FF), 2 (`wMapSpriteData`) = `NONE` ($FF).
///
/// # Źródło asm
/// `home/map_objects.asm` → `SetSpriteMovementBytesToFF`, `GetSpriteMovementByte1Pointer`,
/// `GetSpriteMovementByte2Pointer`.
pub fn set_sprite_movement_bytes_to_ff(gb: &mut Gb, sprite: u8) {
    gb.wram
        .set_spr2(sprite.wrapping_shl(4) | sprite2::MOVEMENT_BYTE1, crate::hw::STAY);
    let index = usize::from(sprite.wrapping_sub(1)) * 2;
    if let Some(byte) = gb.wram.map_sprite_data.get_mut(index) {
        *byte = 0xFF; // NONE
    }
}

/// Czy przedmiot `item` jest w plecaku (`true` = flaga Z wyzerowana).
///
/// # Źródło asm
/// `home/map_objects.asm` → `IsItemInBag` (`predef GetQuantityOfItemInBag`, `and a`).
///
/// # Uproszczenia
/// Brak.
#[must_use]
pub fn is_item_in_bag(gb: &Gb, item: u8) -> bool {
    crate::engine::items::get_bag_item_quantity::get_quantity_of_item_in_bag(gb, item) != 0
}
