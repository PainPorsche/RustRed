//! Wędki (ETAP R42): `ItemUseOldRod`, `ItemUseGoodRod`, `ItemUseSuperRod`, `FishingInit`, `RodResponse`,
//! `ReadSuperRodData`.

use super::{item_use_failed, item_use_reload_overworld_data};
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound};
use crate::home::random::random;
use crate::home::text::print_text;
use crate::mem::Gb;
use crate::ram::{W_CUR_ENEMY_LEVEL, W_IS_IN_BATTLE, W_MOVE_MISSED};

/// `wRodResponse` ($CD3D): 0 = bez brania, 1 = branie, 2 = brak ryb na mapie.
pub const W_ROD_RESPONSE: u16 = 0xCD3D;
/// `OLD_ROD`.
const OLD_ROD: u8 = 0x4C;
/// `GOOD_ROD`.
const GOOD_ROD: u8 = 0x4D;
/// `MAGIKARP` (wewnętrzny numer gatunku).
const MAGIKARP: u8 = 0x85;

/// Wędka `item` z torby: `FishingInit` (poza walką, przed wodą, nie na wodzie — inaczej „This isn't the time…”),
/// wynik losowania i `FishingAnim`; przy braniu `wCurOpponent` i `wCurEnemyLevel` dla walki po zamknięciu menu.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUseOldRod` (MAGIKARP poz. 5, zawsze branie), `ItemUseGoodRod`
/// (`.RandomLoop`, `.SetBite`, `GoodRodMons`), `ItemUseSuperRod` (`ReadSuperRodData`), `RodResponse` (`.next`).
///
/// # Zgodność ze sprzętem
/// `RodResponse` zeruje `wWalkBikeSurfState` na czas `FishingAnim` i potem go przywraca. Gdy branie, ustawia też
/// `wMoveMissed` = 1.
///
/// # Errors
/// Soft reset w tekstach.
pub(super) async fn item_use_rod(gb: &mut Gb, item: u8) -> GameResult {
    if !fishing_init(gb).await? {
        return item_use_failed(gb, "_ItemUseNotTimeText").await;
    }
    let (response, level, species) = match item {
        OLD_ROD => (1, 5, MAGIKARP),
        GOOD_ROD => good_rod(gb),
        _ => read_super_rod_data(gb),
    };
    gb.w8(W_ROD_RESPONSE, response);
    if response == 1 {
        gb.w8(W_MOVE_MISSED, 1);
        gb.w8(W_CUR_ENEMY_LEVEL, level);
        gb.wram.cur_opponent = species;
    }
    let saved = gb.wram.walk_bike_surf_state;
    gb.wram.walk_bike_surf_state = 0;
    crate::engine::overworld::player_animations::fishing_anim(gb).await?;
    gb.wram.walk_bike_surf_state = saved;
    Ok(())
}

/// `ItemUseGoodRod.RandomLoop`: bit 0 losowania = brak brania, inaczej ryba nr (bity 1–2) < 2 z `GoodRodMons`.
fn good_rod(gb: &mut Gb) -> (u8, u8, u8) {
    loop {
        let a = random(gb, false);
        if a & 1 != 0 {
            return (0, 0, 0);
        }
        let index = (a >> 1) & 0b11;
        if index < 2 {
            let [level, species] = gb
                .data
                .travel
                .good_rod_mons
                .get(usize::from(index))
                .copied()
                .unwrap_or([0, 0]);
            return (1, level, species);
        }
    }
}

/// `ReadSuperRodData`: 2 = mapa bez ryb, 0 = brak brania (bit 0 losowania), 1 = ryba nr (bity 1–2) mniejszy niż
/// liczba ryb grupy mapy.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ReadSuperRodData` (`.ReadFishingGroup`, `.RandomLoop`), `data/wild/super_rod.asm`.
///
/// # Uproszczenia
/// Grupy bez ryb parser odrzuca (w asm pętla losowania nie miałaby końca).
fn read_super_rod_data(gb: &mut Gb) -> (u8, u8, u8) {
    let map = gb.wram.cur_map;
    let Some(group) = gb
        .data
        .travel
        .super_rod
        .iter()
        .find(|(m, _)| *m == map)
        .map(|(_, g)| g.clone())
    else {
        return (2, 0, 0);
    };
    if group.is_empty() {
        return (0, 0, 0);
    }
    loop {
        let a = random(gb, false);
        if a & 1 != 0 {
            return (0, 0, 0);
        }
        let index = usize::from((a >> 1) & 0b11);
        if let Some([level, species]) = group.get(index) {
            return (1, *level, *species);
        }
    }
}

/// `FishingInit`: `true` = można łowić (poza walką, przed wodą lub brzegiem, nie na wodzie): widok mapy, „<PLAYER>
/// used X!”, `SFX_HEAL_AILMENT` i 80 klatek.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `FishingInit` (`.notInBattle`, `.surfing`), `ItemUseText00`.
///
/// # Errors
/// Soft reset w tekście.
async fn fishing_init(gb: &mut Gb) -> GameResult<bool> {
    if gb.r8(W_IS_IN_BATTLE) != 0
        || !super::surfboard::is_next_tile_shore_or_water(gb)
        || gb.wram.walk_bike_surf_state == 2
    {
        return Ok(false);
    }
    item_use_reload_overworld_data(gb).await;
    let src = far_text(gb, &["_ItemUseText001", "$05", "_ItemUseText002"]);
    print_text(gb, src).await?;
    play_sound(gb, Sfx::HealAilment);
    crate::home::delay::delay_frames(gb, 80).await;
    Ok(true)
}
