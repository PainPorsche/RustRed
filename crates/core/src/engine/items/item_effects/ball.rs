//! `engine/items/item_effects.asm`: Poké Balle (`ItemUseBall`, `SendNewMonToBox`, `ThrowBallAtTrainerMon`; ETAP R21).

use super::item_use_failed;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::clear_sprites::clear_sprites;
use crate::home::copy2::load_screen_tiles_from_buffer1;
use crate::home::delay::delay_frames;
use crate::home::text::print_text;
use crate::hw::{EVENT_MET_BILL, POKEMON_TOWER_6F, RESTLESS_SOUL, TOSS_ANIM};
use crate::mem::Gb;
use crate::ram::{
    H_DIVIDEND, H_DIVISOR, H_MULTIPLICAND, H_MULTIPLIER, H_PRODUCT, H_QUOTIENT, H_WHOSE_TURN, W_ANIMATION_ID,
    W_ANIMATION_TYPE, W_BATTLE_TYPE, W_BOX_COUNT, W_BOX_MON_NICKS, W_BOX_MON_OT, W_BOX_MONS,
    W_CAPTURED_MON_SPECIES, W_CUR_ITEM, W_DAMAGE_MULTIPLIERS, W_ENEMY_BATTLE_STATUS3, W_ENEMY_MON,
    W_ENEMY_MON_ACTUAL_CATCH_RATE, W_ENEMY_MON_BOX_LEVEL, W_ENEMY_MON_DVS, W_ENEMY_MON_HP, W_ENEMY_MON_LEVEL,
    W_ENEMY_MON_MAX_HP, W_ENEMY_MON_PP, W_ENEMY_MON_SPECIES, W_ENEMY_MON_SPECIES2, W_ENEMY_MON_STATUS,
    W_IS_IN_BATTLE, W_MON_DATA_LOCATION, W_NUM_BAG_ITEMS, W_NUM_SAFARI_BALLS, W_PLAYER_ID,
    W_POKE_BALL_ANIM_DATA, W_POKE_BALL_CAPTURE_CALC_TEMP, W_TRANSFORMED_ENEMY_MON_ORIGINAL_DVS,
};

/// `MASTER_BALL`.
pub const MASTER_BALL: u8 = 0x01;
/// `ULTRA_BALL`.
pub const ULTRA_BALL: u8 = 0x02;
/// `GREAT_BALL`.
pub const GREAT_BALL: u8 = 0x03;
/// `POKE_BALL`.
pub const POKE_BALL: u8 = 0x04;
/// `BATTLE_TYPE_OLD_MAN`.
const BATTLE_TYPE_OLD_MAN: u8 = 1;
/// `BATTLE_TYPE_SAFARI`.
const BATTLE_TYPE_SAFARI: u8 = 2;
/// `PARTY_LENGTH`.
const PARTY_LENGTH: u8 = 6;
/// `MONS_PER_BOX`.
const MONS_PER_BOX: u8 = 20;
/// `TRANSFORMED` (bit `wEnemyBattleStatus3`).
const TRANSFORMED: u8 = 3;
/// `DITTO`.
const DITTO: u8 = 0x4C;
/// `FRZ` | `SLP_MASK`: zamrożenie i sen (większa premia za status).
const FRZ_OR_SLP: u8 = 1 << 5 | 0x07;
/// `wGrassRate` (pokaz starca: tu trafia imię gracza — część błędu `MissingNo.`).
const W_GRASS_RATE: u16 = 0xD887;
/// `wPlayerName`.
const W_PLAYER_NAME: u16 = 0xD158;
/// `NAME_LENGTH`.
const NAME_LENGTH: u16 = 11;
/// `BOXMON_STRUCT_LENGTH`.
const BOXMON_STRUCT_LENGTH: u16 = 33;
/// `wEnemyMonDVs - wEnemyMon`: bajty `box_struct` kopiowane wprost z `wEnemyMon`.
const ENEMY_MON_TO_DVS: u16 = 12;

/// Wynik wzoru łapania: złapany albo animacja z liczbą potrząśnięć (`wPokeBallAnimData`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rzut {
    /// Pokémon złapany (`.captured`, animacja `$43`).
    Zlapany,
    /// Pokémon się wyrwał: `$10` unik (duch), `$20` pudło, `$61`–`$63` jedno do trzech potrząśnięć.
    Wyrwal(u8),
}

/// Rzut Poké Ballem w walce: wzór łapania Gen 1, animacja rzutu i potrząsania, komunikat, a po złapaniu Pokédex,
/// przezwisko i drużyna albo PC; zabiera Poké Ball z torby.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUseBall` (`.canUseBall`, `.safariZone`, `.notOldManBattle`, `.loop`,
/// `.checkForAilments`, `.skipAilmentValueSubtraction`, `.failedToCapture`, `.setAnimData`,
/// `.skipShakeCalculations`, `.notTransformed`, `.skipShowingPokedexData`, `.sendToBox`, `.oldManCaughtMon`,
/// `.printMessage`, `.done`), `ItemUseBallText00`–`08`, `ItemUseText00`, `ItemUseNotTime`,
/// `BoxFullCannotThrowBall`; `engine/battle/core.asm` → `IsGhostBattle`, `LoadEnemyMonData`.
///
/// # Zgodność ze sprzętem
/// Odtworzony błąd oryginału: Pokémon po Transform zostaje złapany jako DITTO (`wEnemyMonSpecies2`).
///
/// # Uproszczenia
/// Palety Super Game Boya (`RunDefaultPaletteCommand`) pominięte; pokaz starca i Safari Zone — tylko w kodzie, bez
/// golden trace'u (etap R26).
///
/// # Errors
/// Soft reset w tekstach, Pokédexie i ekranie przezwiska.
pub async fn item_use_ball(gb: &mut Gb) -> GameResult {
    let in_battle = gb.r8(W_IS_IN_BATTLE);
    if in_battle == 0 {
        return item_use_failed(gb, "_ItemUseNotTimeText").await;
    }
    if in_battle != 1 {
        return throw_ball_at_trainer_mon(gb).await;
    }
    let battle_type = gb.r8(W_BATTLE_TYPE);
    if battle_type != BATTLE_TYPE_OLD_MAN
        && gb.wram.party_count == PARTY_LENGTH
        && gb.r8(W_BOX_COUNT) == MONS_PER_BOX
    {
        return item_use_failed(gb, "_BoxFullCannotThrowBallText").await;
    }
    gb.w8(W_CAPTURED_MON_SPECIES, 0);
    if battle_type == BATTLE_TYPE_SAFARI {
        gb.w8(W_NUM_SAFARI_BALLS, gb.r8(W_NUM_SAFARI_BALLS).wrapping_sub(1));
    }
    gb.w8(W_POKE_BALL_ANIM_DATA, 0x43);
    load_screen_tiles_from_buffer1(gb);
    let text = far_text(gb, &["_ItemUseText001", "$05", "_ItemUseText002"]);
    print_text(gb, text).await?;
    let result = if crate::engine::battle::core::is_ghost_battle(gb) {
        Rzut::Wyrwal(0x10)
    } else if battle_type == BATTLE_TYPE_OLD_MAN {
        gb.copy_mem(W_PLAYER_NAME, W_GRASS_RATE, NAME_LENGTH);
        Rzut::Zlapany
    } else {
        let map = gb.wram.cur_map;
        let species = gb.r8(W_ENEMY_MON_SPECIES2);
        if map == POKEMON_TOWER_6F && species == RESTLESS_SOUL {
            Rzut::Wyrwal(0x10)
        } else {
            // Flaga C przed pierwszym `Random`: z `cp POKEMON_TOWER_6F` (albo `cp RESTLESS_SOUL` na 6. piętrze).
            let carry = if map == POKEMON_TOWER_6F {
                species < RESTLESS_SOUL
            } else {
                map < POKEMON_TOWER_6F
            };
            capture_calculation(gb, carry)
        }
    };
    if let Rzut::Wyrwal(data) = result {
        gb.w8(W_POKE_BALL_ANIM_DATA, data);
    }
    delay_frames(gb, 20).await;
    gb.w8(W_ANIMATION_ID, TOSS_ANIM);
    gb.w8(H_WHOSE_TURN, 0);
    gb.w8(W_ANIMATION_TYPE, 0);
    gb.w8(W_DAMAGE_MULTIPLIERS, 0);
    let which = gb.wram.which_pokemon;
    let item = gb.r8(W_CUR_ITEM);
    crate::engine::battle::animations::move_animation(gb).await;
    gb.w8(W_CUR_ITEM, item);
    gb.wram.which_pokemon = which;
    let label = match gb.r8(W_POKE_BALL_ANIM_DATA) {
        0x10 => Some("_ItemUseBallText00"),
        0x20 => Some("_ItemUseBallText01"),
        0x61 => Some("_ItemUseBallText02"),
        0x62 => Some("_ItemUseBallText03"),
        0x63 => Some("_ItemUseBallText04"),
        _ => None,
    };
    if let Some(label) = label {
        let text = far_text(gb, &[label]);
        print_text(gb, text).await?;
        clear_sprites(gb);
    } else {
        captured(gb).await?;
    }
    // .done
    if gb.r8(W_BATTLE_TYPE) != 0 {
        return Ok(());
    }
    gb.wram.item_quantity = 1;
    crate::engine::items::inventory::remove_item_from_inventory(gb, W_NUM_BAG_ITEMS);
    Ok(())
}

/// Złapanie: dane Pokémona od nowa (`LoadEnemyMonData` z zachowanym HP i statusem), „All right! X was caught!”,
/// wpis do Pokédexu ze stroną przy nowym gatunku, potem drużyna albo PC.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUseBall` (od `ld hl, wEnemyMonHP` po `.done`), `ItemUseBallText05`
/// (`sound_caught_mon`), `ItemUseBallText06` (`sound_dex_page_added`), `ItemUseBallText07`, `ItemUseBallText08`;
/// `home/pokemon.asm` → `IndexToPokedex`; `engine/menus/pokedex.asm` → `ShowPokedexData`.
///
/// # Errors
/// Soft reset w tekstach, Pokédexie i ekranie przezwiska.
async fn captured(gb: &mut Gb) -> GameResult {
    let hp = gb.r16be(W_ENEMY_MON_HP);
    let status = gb.r8(W_ENEMY_MON_STATUS);
    let status3 = gb.r8(W_ENEMY_BATTLE_STATUS3);
    if status3 & (1 << TRANSFORMED) != 0 {
        gb.w8(W_ENEMY_MON_SPECIES2, DITTO);
    } else {
        gb.w8(W_ENEMY_BATTLE_STATUS3, status3 | 1 << TRANSFORMED);
        gb.w8(W_TRANSFORMED_ENEMY_MON_ORIGINAL_DVS, gb.r8(W_ENEMY_MON_DVS));
        gb.w8(
            W_TRANSFORMED_ENEMY_MON_ORIGINAL_DVS + 1,
            gb.r8(W_ENEMY_MON_DVS + 1),
        );
    }
    let party_species = gb.wram.cur_party_species;
    gb.wram.cur_party_species = gb.r8(W_ENEMY_MON_SPECIES2);
    gb.wram.cur_enemy_level = gb.r8(W_ENEMY_MON_LEVEL);
    crate::engine::battle::core::load_enemy_mon_data(gb).await;
    gb.wram.cur_party_species = party_species;
    gb.w8(W_ENEMY_MON_STATUS, status);
    gb.w16be(W_ENEMY_MON_HP, hp);
    let species = gb.r8(W_ENEMY_MON_SPECIES);
    gb.w8(W_CAPTURED_MON_SPECIES, species);
    gb.wram.cur_party_species = species;
    gb.wram.pokedex_num = species;
    let caught = far_text(gb, &["_ItemUseBallText05", "$12", "$06"]);
    print_text(gb, caught).await?;
    if gb.r8(W_BATTLE_TYPE) == BATTLE_TYPE_OLD_MAN {
        clear_sprites(gb);
        return Ok(());
    }
    let dex = crate::home::pokemon::index_to_pokedex(gb, species);
    gb.wram.pokedex_num = dex;
    let mut owned = false;
    if let Some(bit) = dex.checked_sub(1)
        && let Some(byte) = gb.wram.pokedex_owned.get_mut(usize::from(bit / 8))
    {
        let mask = 1 << (bit % 8);
        owned = *byte & mask != 0;
        *byte |= mask;
    }
    if !owned {
        let text = far_text(gb, &["_ItemUseBallText06", "$13", "$06"]);
        print_text(gb, text).await?;
        clear_sprites(gb);
        gb.wram.pokedex_num = gb.r8(W_ENEMY_MON_SPECIES);
        crate::engine::menus::pokedex::show_pokedex_data(gb).await?;
    }
    if gb.wram.party_count == PARTY_LENGTH {
        clear_sprites(gb);
        send_new_mon_to_box(gb).await?;
        let label = if gb.wram.event(EVENT_MET_BILL) {
            "_ItemUseBallText07"
        } else {
            "_ItemUseBallText08"
        };
        let text = far_text(gb, &[label]);
        print_text(gb, text).await?;
    } else {
        gb.w8(W_MON_DATA_LOCATION, 0);
        clear_sprites(gb);
        crate::engine::pokemon::add_mon::add_party_mon(gb).await?;
    }
    Ok(())
}

/// Wzór łapania Gen 1: `Rand1` z zakresu kuli, premia za status, `W` z HP i `BallFactor`, `Rand2`; przy nieudanym
/// rzucie liczba potrząśnięć z `CatchRate × 100 / BallFactor2`. Rejestry mnożenia i dzielenia (`hProduct`,
/// `hQuotient`…) ustawiane jak w asm.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUseBall` (`.loop` … `.setAnimData`); `home/math.asm` → `Multiply`,
/// `Divide`.
///
/// # Zgodność ze sprzętem
/// `HP / 4` liczone na młodszym bajcie (`srl b` / `rr a`), `Z` + `Status2` dodawane modulo 256, Safari Ball jak
/// Ultra Ball — jak w oryginale.
pub fn capture_calculation(gb: &mut Gb, carry: bool) -> Rzut {
    let item = gb.r8(W_CUR_ITEM);
    let mut carry = carry;
    let rand1 = loop {
        let candidate = crate::home::random::random(gb, carry);
        carry = true;
        if item == MASTER_BALL {
            return Rzut::Zlapany;
        }
        if item == POKE_BALL {
            break candidate;
        }
        if candidate > 200 {
            continue;
        }
        if item == GREAT_BALL || candidate <= 150 {
            break candidate;
        }
    };
    let status = gb.r8(W_ENEMY_MON_STATUS);
    let mut reduced = rand1;
    if status != 0 {
        let penalty = if status & FRZ_OR_SLP != 0 { 25 } else { 12 };
        let Some(rest) = reduced.checked_sub(penalty) else {
            return Rzut::Zlapany;
        };
        reduced = rest;
    }
    // W = MaxHP × 255 / BallFactor / max(HP / 4, 1)
    let max_hp = u32::from(gb.r16be(W_ENEMY_MON_MAX_HP));
    multiply(gb, max_hp, 255);
    let factor = if item == GREAT_BALL { 8 } else { 12 };
    divide(gb, factor);
    let hp = gb.r16be(W_ENEMY_MON_HP);
    let quarter = u8::try_from((hp >> 2) & 0xFF).unwrap_or(0).max(1);
    let w_value = divide(gb, quarter);
    let w_high = w_value >> 8 & 0xFF != 0;
    if w_high {
        gb.w8(H_QUOTIENT + 3, 255);
    }
    let x_value = gb.r8(H_QUOTIENT + 3);
    let catch_rate = gb.r8(W_ENEMY_MON_ACTUAL_CATCH_RATE);
    let failed = if catch_rate < reduced {
        true
    } else if w_high {
        false
    } else {
        // `and a` przed `call Random` zeruje C.
        crate::home::random::random(gb, false) > x_value
    };
    if !failed {
        return Rzut::Zlapany;
    }
    // .failedToCapture
    gb.w8(W_POKE_BALL_CAPTURE_CALC_TEMP, x_value);
    multiply(gb, u32::from(catch_rate), 100);
    let factor2 = match item {
        POKE_BALL => 255,
        GREAT_BALL => 200,
        _ => 150,
    };
    let y_value = divide(gb, factor2);
    if y_value >> 8 & 0xFF != 0 {
        return Rzut::Wyrwal(0x63);
    }
    multiply(gb, y_value, x_value);
    divide(gb, 255);
    let mut z_value = gb.r8(H_QUOTIENT + 3);
    if status != 0 {
        z_value = z_value.wrapping_add(if status & FRZ_OR_SLP != 0 { 10 } else { 5 });
        gb.w8(H_QUOTIENT + 3, z_value);
    }
    Rzut::Wyrwal(match z_value {
        0..10 => 0x20,
        10..30 => 0x61,
        30..70 => 0x62,
        _ => 0x63,
    })
}

/// `Multiply`: `hMultiplicand` (3 bajty) × `hMultiplier` → `hProduct` (4 bajty, big endian).
fn multiply(gb: &mut Gb, multiplicand: u32, multiplier: u8) {
    let [_, m0, m1, m2] = multiplicand.to_be_bytes();
    gb.w8(H_MULTIPLICAND, m0);
    gb.w8(H_MULTIPLICAND + 1, m1);
    gb.w8(H_MULTIPLICAND + 2, m2);
    gb.w8(H_MULTIPLIER, multiplier);
    let product = (multiplicand & 0xFF_FFFF).wrapping_mul(u32::from(multiplier));
    for (i, byte) in (0..).zip(product.to_be_bytes()) {
        gb.w8(H_PRODUCT + i, byte);
    }
}

/// `Divide` z `b = 4`: `hDividend` (4 bajty) / `hDivisor` → `hQuotient` (4 bajty), reszta w `hRemainder`
/// (= `hDivisor`); zwraca iloraz.
fn divide(gb: &mut Gb, divisor: u8) -> u32 {
    let dividend = u32::from_be_bytes([
        gb.r8(H_DIVIDEND),
        gb.r8(H_DIVIDEND + 1),
        gb.r8(H_DIVIDEND + 2),
        gb.r8(H_DIVIDEND + 3),
    ]);
    gb.w8(H_DIVISOR, divisor);
    let (quotient, remainder) = if divisor == 0 {
        (0, 0)
    } else {
        (dividend / u32::from(divisor), dividend % u32::from(divisor))
    };
    for (i, byte) in (0..).zip(quotient.to_be_bytes()) {
        gb.w8(H_QUOTIENT + i, byte);
    }
    gb.w8(H_DIVISOR, u8::try_from(remainder).unwrap_or(0));
    quotient
}

/// Wkłada złapanego Pokémona na początek bieżącego pudełka PC (reszta przesuwa się o jeden): gatunek, OT, przezwisko
/// (`AskName`) i `box_struct` z danych `wEnemyMon`.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `SendNewMonToBox` (`.shiftSpeciesLoop`, `.shiftMonOTLoop`, `.skipOTshift`,
/// `.shiftNickLoop`, `.skipNickShift`, `.shiftMonDataLoop`, `.skipMonDataShift`, `.statLoop`, `.movePPLoop`);
/// `engine/pokemon/experience.asm` → `CalcExperience`.
///
/// # Errors
/// Soft reset w ekranie przezwiska.
pub async fn send_new_mon_to_box(gb: &mut Gb) -> GameResult {
    let count = gb.r8(W_BOX_COUNT).wrapping_add(1);
    gb.w8(W_BOX_COUNT, count);
    let species = gb.wram.cur_party_species;
    gb.wram.cur_species = species;
    // .shiftSpeciesLoop: przesunięcie listy gatunków do terminatora $FF (najwyżej 21 bajtów).
    let mut carried = species;
    for i in 1..=u16::from(MONS_PER_BOX) + 1 {
        let old = gb.r8(W_BOX_COUNT + i);
        gb.w8(W_BOX_COUNT + i, carried);
        if carried == 0xFF {
            break;
        }
        carried = old;
    }
    crate::home::pokemon::get_mon_header(gb);
    // Najwyżej 19 wpisów: przesunięte nie wychodzą poza 20 miejsc pudełka (przy uszkodzonym `wBoxCount`).
    let shifted = u16::from(count.saturating_sub(1)).min(u16::from(MONS_PER_BOX - 1));
    shift_entries(gb, W_BOX_MON_OT, NAME_LENGTH, shifted);
    gb.copy_mem(W_PLAYER_NAME, W_BOX_MON_OT, NAME_LENGTH);
    shift_entries(gb, W_BOX_MON_NICKS, NAME_LENGTH, shifted);
    gb.wram.naming_screen_type = crate::hw::NAME_MON_SCREEN;
    crate::engine::menus::naming_screen::ask_name(gb, W_BOX_MON_NICKS).await?;
    shift_entries(gb, W_BOX_MONS, BOXMON_STRUCT_LENGTH, shifted);
    gb.w8(W_ENEMY_MON_BOX_LEVEL, gb.r8(W_ENEMY_MON_LEVEL));
    gb.copy_mem(W_ENEMY_MON, W_BOX_MONS, ENEMY_MON_TO_DVS);
    let mut de = W_BOX_MONS + ENEMY_MON_TO_DVS;
    for i in 0..2 {
        gb.w8(de, gb.r8(W_PLAYER_ID + i));
        de += 1;
    }
    let growth = gb.wram.mon_header.get(19).copied().unwrap_or(0);
    let level = gb.wram.cur_enemy_level;
    let exp = crate::engine::pokemon::add_mon::calc_experience(gb, growth, level);
    for byte in exp.to_be_bytes().into_iter().skip(1) {
        gb.w8(de, byte);
        de += 1;
    }
    for _ in 0..10 {
        gb.w8(de, 0);
        de += 1;
    }
    for i in 0..2 {
        gb.w8(de, gb.r8(W_ENEMY_MON_DVS + i));
        de += 1;
    }
    for i in 0..4 {
        gb.w8(de, gb.r8(W_ENEMY_MON_PP + i));
        de += 1;
    }
    Ok(())
}

/// Przesuwa `count` wpisów po `len` bajtów od `base` o jeden wpis dalej, od ostatniego (`CopyData` wstecz).
fn shift_entries(gb: &mut Gb, base: u16, len: u16, count: u16) {
    for i in (0..count).rev() {
        let from = base + i * len;
        gb.copy_mem(from, from + len, len);
    }
}

/// Poké Ball rzucony w Pokémona trenera: odbity rzut, „The trainer blocked the BALL!”, „Don't be a thief!”;
/// kula przepada.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ThrowBallAtTrainerMon`, `ThrowBallAtTrainerMonText1`,
/// `ThrowBallAtTrainerMonText2`, `RemoveUsedItem`.
///
/// # Uproszczenia
/// Bez golden trace'u — walki z trenerami to etap R23.
///
/// # Errors
/// Soft reset w tekstach.
async fn throw_ball_at_trainer_mon(gb: &mut Gb) -> GameResult {
    load_screen_tiles_from_buffer1(gb);
    crate::home::palettes::delay3(gb).await;
    gb.w8(W_ANIMATION_ID, TOSS_ANIM);
    crate::engine::battle::animations::move_animation(gb).await;
    for label in ["_ThrowBallAtTrainerMonText1", "_ThrowBallAtTrainerMonText2"] {
        let text = far_text(gb, &[label]);
        print_text(gb, text).await?;
    }
    gb.wram.item_quantity = 1;
    crate::engine::items::inventory::remove_item_from_inventory(gb, W_NUM_BAG_ITEMS);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::{DivModel, RandomScript, tests::test_data};
    use std::rc::Rc;

    /// Dziki Pokémon (HP i maks. HP, catch rate, status) i kolejne wyniki `Random`.
    fn gb(item: u8, hp: u16, catch_rate: u8, status: u8, randoms: &[u8]) -> Gb {
        let mut gb = Gb::after_init(Rc::default(), Rc::new(test_data()), DivModel::default());
        gb.w8(W_CUR_ITEM, item);
        gb.w16be(W_ENEMY_MON_MAX_HP, 20);
        gb.w16be(W_ENEMY_MON_HP, hp);
        gb.w8(W_ENEMY_MON_ACTUAL_CATCH_RATE, catch_rate);
        gb.w8(W_ENEMY_MON_STATUS, status);
        gb.random_script = Some(RandomScript {
            values: randoms.iter().map(|&r| (r, 0)).collect(),
            ..RandomScript::default()
        });
        gb
    }

    #[test]
    fn master_ball_zawsze_lapie() {
        let mut gb = gb(MASTER_BALL, 20, 3, 0, &[255]);
        assert_eq!(capture_calculation(&mut gb, false), Rzut::Zlapany);
    }

    #[test]
    fn poke_ball_pudlo_przy_niskim_z() {
        // Rand1 200 > catch rate 45; X = 20 × 255 / 12 / 5 = 85, Y = 45 × 100 / 255 = 17, Z = 85 × 17 / 255 = 5.
        let mut gb = gb(POKE_BALL, 20, 45, 0, &[200]);
        assert_eq!(capture_calculation(&mut gb, false), Rzut::Wyrwal(0x20));
        assert_eq!(gb.r8(H_QUOTIENT + 3), 5);
    }

    #[test]
    fn trucizna_dodaje_piec_do_z() {
        // Rand1 100 − 12 = 88 > 45; Z = 5 + 5 = 10 → jedno potrząśnięcie.
        let mut gb = gb(POKE_BALL, 20, 45, 1 << 3, &[100]);
        assert_eq!(capture_calculation(&mut gb, false), Rzut::Wyrwal(0x61));
    }

    #[test]
    fn sen_lapie_przy_rand1_ponizej_25() {
        let mut gb = gb(ULTRA_BALL, 20, 3, 2, &[20]);
        assert_eq!(capture_calculation(&mut gb, false), Rzut::Zlapany);
    }

    #[test]
    fn great_ball_losuje_ponownie_ponad_200() {
        // 250 odrzucone; Rand1 100 ≤ 255; X = 20 × 255 / 8 / 5 = 127, Rand2 127 ≤ X → złapany.
        let mut gb = gb(GREAT_BALL, 20, 255, 0, &[250, 100, 127]);
        assert_eq!(capture_calculation(&mut gb, false), Rzut::Zlapany);
        assert_eq!(gb.random_script.as_ref().map(|s| s.next), Some(3));
        let mut gb = self::gb(GREAT_BALL, 20, 255, 0, &[250, 100, 128]);
        assert!(matches!(capture_calculation(&mut gb, false), Rzut::Wyrwal(_)));
    }

    #[test]
    fn w_ponad_255_lapie_bez_rand2() {
        // HP 1: HP / 4 = 0 → 1, W = 425 > 255.
        let mut gb = gb(POKE_BALL, 1, 45, 0, &[10]);
        assert_eq!(capture_calculation(&mut gb, false), Rzut::Zlapany);
        assert_eq!(gb.random_script.as_ref().map(|s| s.next), Some(1));
        assert_eq!(gb.r8(H_QUOTIENT + 3), 255);
    }

    #[test]
    fn przesuniecie_wpisow_pudelka() {
        let mut gb = gb(POKE_BALL, 20, 45, 0, &[]);
        for (i, b) in [1, 2, 3, 4, 5, 6].into_iter().enumerate() {
            gb.w8(W_BOX_MON_OT + u16::try_from(i).unwrap_or(0), b);
        }
        shift_entries(&mut gb, W_BOX_MON_OT, 3, 2);
        let got: Vec<u8> = (0..9).map(|i| gb.r8(W_BOX_MON_OT + i)).collect();
        assert_eq!(got, [1, 2, 3, 1, 2, 3, 4, 5, 6]);
    }
}
