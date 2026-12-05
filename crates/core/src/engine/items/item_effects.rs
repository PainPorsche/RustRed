//! `engine/items/item_effects.asm`: użycie przedmiotu (`UseItem_`, `ItemUseMedicine`; ETAP R20).

use crate::engine::menus::party_menu::USE_ITEM_PARTY_MENU;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound_wait_for_current};
use crate::home::text::print_text;
use crate::mem::Gb;
use crate::ram::{
    H_UI_LAYOUT_FLAGS, W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, W_BATTLE_MON_HP, W_BATTLE_MON_STATS,
    W_BATTLE_MON_STATUS, W_CHANNEL_SOUND_IDS, W_CUR_ITEM, W_CUR_SPECIES, W_HP_BAR_MAX_HP, W_HP_BAR_NEW_HP,
    W_HP_BAR_OLD_HP, W_HP_BAR_TYPE, W_IS_IN_BATTLE, W_LOW_HEALTH_ALARM, W_NUM_BAG_ITEMS,
    W_PARTY_FOUGHT_CURRENT_ENEMY_FLAGS, W_PARTY_GAIN_EXP_FLAGS, W_PARTY_MENU_TYPE_OR_MESSAGE_ID,
    W_PARTY_MONS, W_PLAYER_BATTLE_STATUS3, W_PLAYER_MON_NUMBER, W_PSEUDO_ITEM_ID,
    W_USED_ITEM_ON_WHICH_POKEMON,
};

/// `HM01` — od tego numeru przedmioty to HM i TM.
pub const HM01: u8 = 0xC4;
/// `POKE_BALL` i niższe numery (`MASTER_BALL`…) to Poké Balle.
const POKE_BALL: u8 = 0x04;
/// `SAFARI_BALL`.
const SAFARI_BALL: u8 = 0x08;
/// `ANTIDOTE`.
const ANTIDOTE: u8 = 0x0B;
/// `BURN_HEAL`.
const BURN_HEAL: u8 = 0x0C;
/// `ICE_HEAL`.
const ICE_HEAL: u8 = 0x0D;
/// `AWAKENING`.
const AWAKENING: u8 = 0x0E;
/// `PARLYZ_HEAL`.
const PARLYZ_HEAL: u8 = 0x0F;
/// `FULL_RESTORE`.
const FULL_RESTORE: u8 = 0x10;
/// `HYPER_POTION`.
const HYPER_POTION: u8 = 0x12;
/// `SUPER_POTION`.
const SUPER_POTION: u8 = 0x13;
/// `POTION`.
const POTION: u8 = 0x14;
/// `HP_UP` (pierwsza witamina).
const HP_UP: u8 = 0x23;
/// `RARE_CANDY` (ostatnia pozycja `ItemUseVitamin`).
const RARE_CANDY: u8 = 0x28;
/// `FULL_HEAL`.
const FULL_HEAL: u8 = 0x34;
/// `REVIVE`.
const REVIVE: u8 = 0x35;
/// `MAX_REVIVE`.
const MAX_REVIVE: u8 = 0x36;
/// `FRESH_WATER`.
const FRESH_WATER: u8 = 0x3C;
/// `SODA_POP`.
const SODA_POP: u8 = 0x3D;
/// `LEMONADE`.
const LEMONADE: u8 = 0x3E;

/// `ANTIDOTE_MSG` (pierwszy komunikat użycia przedmiotu w menu drużyny).
const ANTIDOTE_MSG: u8 = 0xF0;
/// `POTION_MSG`.
const POTION_MSG: u8 = 0xF5;
/// `FULL_HEAL_MSG`.
const FULL_HEAL_MSG: u8 = 0xF6;
/// `REVIVE_MSG`.
const REVIVE_MSG: u8 = 0xF7;

/// `PARTYMON_STRUCT_LENGTH`.
const PARTYMON_STRUCT_LENGTH: u16 = 44;
/// `MON_STATUS` (przesunięcie w strukturze Pokémona).
const MON_STATUS: u16 = 4;
/// `MON_MAXHP`.
const MON_MAXHP: u16 = 34;
/// `MON_STATS` (od `MON_MAXHP`, 5 statystyk).
const MON_STATS: u16 = 34;
/// `BIT_PARTY_MENU_HP_BAR` w `hUILayoutFlags`.
pub const BIT_PARTY_MENU_HP_BAR: u8 = 0;
/// `BADLY_POISONED` w `wPlayerBattleStatus3`.
const BADLY_POISONED: u8 = 0;
/// `wUpdateSpritesEnabled` ($CFCB).
const W_UPDATE_SPRITES_ENABLED: u16 = 0xCFCB;

/// Używa przedmiotu `wCurItem`; `wActionResultOrTookBattleTurn` = 1 (sukces) albo 0 (nieudane).
///
/// # Źródło asm
/// `home/item.asm` → `UseItem`; `engine/items/item_effects.asm` → `UseItem_` (`ItemUsePtrTable`), `UnusableItem`,
/// `ItemUseVitamin` (w walce), `ItemUseNotTime`, `ItemUseFailed`.
///
/// # Uproszczenia
/// Obsłużone: mikstury, leki na statusy, Revive, napoje ([`item_use_medicine`]), witaminy i Rare Candy w walce
/// („This isn't the time…”) oraz przedmioty bez użycia (`UnusableItem`). Poké Balle — etap R21 (D84), pozostałe
/// przedmioty (X…, Poké Flute, Escape Rope, witaminy poza walką, PP, TM/HM, rower, wędki…) — kolejne etapy: zapis
/// w konsoli i użycie nieudane (powrót do torby).
///
/// # Errors
/// Soft reset w menu i tekstach.
pub async fn use_item_(gb: &mut Gb) -> GameResult {
    gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 1);
    let item = gb.r8(W_CUR_ITEM);
    match item {
        ANTIDOTE..=POTION | FULL_HEAL..=MAX_REVIVE | FRESH_WATER..=LEMONADE => item_use_medicine(gb).await,
        HP_UP..=RARE_CANDY if gb.r8(W_IS_IN_BATTLE) != 0 => item_use_failed(gb, "_ItemUseNotTimeText").await,
        // `UnusableItem`: odznaki 3–8, skamieliny, klucze, bilety, monety, samorodki, EXP ALL, SILPH SCOPE.
        0x17..=0x1C | 0x1F | 0x29..=0x2D | 0x31 | 0x32 | 0x3B | 0x3F | 0x40 | 0x46 | 0x48 | 0x49 => {
            item_use_failed(gb, "_ItemUseNotTimeText").await
        }
        1..=POKE_BALL | SAFARI_BALL => {
            gb.port.log("[R21] Poké Ball — kolejny etap");
            gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
            Ok(())
        }
        _ => {
            gb.port.log("[R26] użycie tego przedmiotu — kolejny etap");
            gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
            Ok(())
        }
    }
}

/// `ItemUseFailed`: `wActionResultOrTookBattleTurn` = 0 i tekst `label`.
async fn item_use_failed(gb: &mut Gb, label: &str) -> GameResult {
    gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
    let src = far_text(gb, &[label]);
    print_text(gb, src).await
}

/// Lek na wybranego w menu drużyny Pokémona: status (`ANTIDOTE`…`PARLYZ_HEAL`, `FULL_HEAL`), HP (mikstury,
/// `FULL_RESTORE`, napoje) albo ożywienie (`REVIVE`, `MAX_REVIVE`), z paskiem HP w menu drużyny i komunikatem.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUseMedicine` (`.emptyParty`, `.notUsingSoftboiled`,
/// `.getPartyMonDataAddress`, `.checkItemType`, `.cureStatusAilment`, `.checkMonStatus`, `.healHP`,
/// `.updateInBattleFaintedData`, `.compareCurrentHPToMaxHP`, `.notFullHP`, `.notUsingSoftboiled2`,
/// `.addHealAmount`, `.setCurrentHPToHalfMaxHP`, `.setCurrentHPToMaxHp`, `.doneHealingPartyHP`,
/// `.updateInBattleData`, `.calculateHPBarCoords`, `.healingItemNoEffect`, `.doneHealing`,
/// `.playStatusAilmentCuringSound`, `.showHealingItemMessage`, `.canceledItemUse`, `.done`), `RemoveUsedItem`,
/// `ItemUseNoEffect`; `engine/battle/core.asm` → `DoubleOrHalveSelectedStats` (nic nie robi — żadna statystyka
/// nie jest wybrana).
///
/// # Zgodność ze sprzętem
/// Jak w asm: lek na status Pokémona w walce kopiuje statystyki z drużyny do `wBattleMonStats` (znikają odznaki
/// i kary za status), a `FULL_RESTORE` przy pełnym HP leczy jako `FULL_HEAL`.
///
/// # Uproszczenia
/// Pusta drużyna (`.emptyParty`), Softboiled (`wPseudoItemID` ≠ 0) i witaminy z Rare Candy (`.useVitamin`, poza walką) — kolejne etapy (zapis
/// w konsoli). Paleta Super Game Boya (`RunDefaultPaletteCommand`) pominięta; po użyciu poza walką
/// `ReloadMapData`.
///
/// # Errors
/// Soft reset w menu i tekstach.
pub async fn item_use_medicine(gb: &mut Gb) -> GameResult {
    if gb.r8(W_PSEUDO_ITEM_ID) != 0 {
        gb.port.log("[R22] Softboiled poza walką — kolejny etap");
        gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
        return Ok(());
    }
    if gb.wram.party_count == 0 {
        // `.emptyParty` („You don't have any #MON!”) — bez drużyny gra nie dochodzi do torby w walce.
        gb.port.log("[R26] lek bez drużyny — kolejny etap");
        gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
        return Ok(());
    }
    let saved_which = gb.wram.which_pokemon;
    let item = gb.r8(W_CUR_ITEM);
    gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, USE_ITEM_PARTY_MENU);
    gb.w8(W_UPDATE_SPRITES_ENABLED, 0xFF);
    if !crate::home::pokemon::display_party_menu(gb).await? {
        // .canceledItemUse
        gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
        done(gb);
        return Ok(());
    }
    let which = gb.wram.which_pokemon;
    let mon = W_PARTY_MONS.wrapping_add(u16::from(which) * PARTYMON_STRUCT_LENGTH);
    gb.w8(W_USED_ITEM_ON_WHICH_POKEMON, which);
    let species = gb.wram.cur_party_species;
    gb.w8(W_CUR_SPECIES, species);
    gb.w8(W_CUR_ITEM, item);
    gb.wram.which_pokemon = saved_which;
    let healed = match item {
        REVIVE.. | FULL_RESTORE..=POTION => heal_hp(gb, mon, which, item),
        HP_UP..=RARE_CANDY => {
            gb.port
                .log("[R22] witaminy i Rare Candy poza walką — kolejny etap");
            gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
            done(gb);
            return Ok(());
        }
        _ => cure_status_ailment(gb, mon, which, item),
    };
    let Some(hp_bar) = healed else {
        // .healingItemNoEffect
        item_use_failed(gb, "_ItemUseNoEffectText").await?;
        done(gb);
        return Ok(());
    };
    // .doneHealing
    gb.wram.item_quantity = 1;
    crate::engine::items::inventory::remove_item_from_inventory(gb, W_NUM_BAG_ITEMS);
    let item = gb.r8(W_CUR_ITEM);
    if item < FULL_RESTORE || item == FULL_HEAL {
        play_sound_wait_for_current(gb, Sfx::HealAilment).await;
    } else {
        play_sound_wait_for_current(gb, Sfx::HealHp).await;
        gb.w8(
            H_UI_LAYOUT_FLAGS,
            gb.r8(H_UI_LAYOUT_FLAGS) | 1 << BIT_PARTY_MENU_HP_BAR,
        );
        gb.w8(W_HP_BAR_TYPE, 2);
        crate::engine::gfx::hp_bar::update_hp_bar2(gb, hp_bar).await;
        gb.w8(
            H_UI_LAYOUT_FLAGS,
            gb.r8(H_UI_LAYOUT_FLAGS) & !(1 << BIT_PARTY_MENU_HP_BAR),
        );
        let message = if item == REVIVE || item == MAX_REVIVE {
            REVIVE_MSG
        } else {
            POTION_MSG
        };
        gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, message);
    }
    // .showHealingItemMessage
    gb.hram.auto_bg_transfer_enabled = 0;
    crate::home::copy2::clear_screen(gb).await;
    gb.w8(W_UPDATE_SPRITES_ENABLED, 0xFF);
    crate::engine::menus::party_menu::redraw_party_menu_(gb).await?;
    gb.hram.auto_bg_transfer_enabled = 1;
    crate::home::delay::delay_frames(gb, 50).await;
    crate::home::text::wait_for_text_scroll_button_press(gb).await?;
    done(gb);
    Ok(())
}

/// `ItemUseMedicine.done`: biała paleta; poza walką `ReloadMapData`.
fn done(gb: &mut Gb) {
    crate::home::palettes::gb_pal_white_out(gb);
    if gb.r8(W_IS_IN_BATTLE) == 0 {
        crate::home::reload_tiles::reload_map_data(gb);
    }
}

/// `.cureStatusAilment`: zdejmuje status, który lek leczy; `Some(_)` = wyleczony (adres paska bez znaczenia),
/// `None` = bez efektu.
fn cure_status_ailment(gb: &mut Gb, mon: u16, which: u8, item: u8) -> Option<u16> {
    let (message, mask) = match item {
        ANTIDOTE => (ANTIDOTE_MSG, 1 << 3),
        BURN_HEAL => (ANTIDOTE_MSG + 1, 1 << 4),
        ICE_HEAL => (ANTIDOTE_MSG + 2, 1 << 5),
        AWAKENING => (ANTIDOTE_MSG + 3, 0x07),
        PARLYZ_HEAL => (ANTIDOTE_MSG + 4, 1 << 6),
        _ => (FULL_HEAL_MSG, 0xFF),
    };
    let status_at = mon.wrapping_add(MON_STATUS);
    if gb.r8(status_at) & mask == 0 {
        return None;
    }
    gb.w8(status_at, 0);
    gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, message);
    if gb.r8(W_PLAYER_MON_NUMBER) == which {
        gb.w8(W_BATTLE_MON_STATUS, 0);
        let status3 = gb.r8(W_PLAYER_BATTLE_STATUS3) & !(1 << BADLY_POISONED);
        gb.w8(W_PLAYER_BATTLE_STATUS3, status3);
        gb.copy_mem(mon.wrapping_add(MON_STATS), W_BATTLE_MON_STATS, 10);
    }
    Some(status_at)
}

/// `.healHP`: leczy HP (albo ożywia); `Some(adres paska w menu drużyny)` albo `None` = bez efektu. `FULL_RESTORE`
/// przy pełnym HP i statusie przechodzi do [`cure_status_ailment`] jako `FULL_HEAL`.
fn heal_hp(gb: &mut Gb, mon: u16, which: u8, item: u8) -> Option<u16> {
    let hp_at = mon.wrapping_add(1);
    let hp = gb.r16be(hp_at);
    let [hi, lo] = hp.to_be_bytes();
    gb.w8(W_HP_BAR_OLD_HP + 1, hi);
    gb.w8(W_HP_BAR_OLD_HP, lo);
    let revive = item == REVIVE || item == MAX_REVIVE;
    if hp == 0 {
        if !revive {
            return None;
        }
        if gb.r8(W_IS_IN_BATTLE) != 0 {
            let used = gb.r8(W_USED_ITEM_ON_WHICH_POKEMON);
            let fought = gb.r8(W_PARTY_FOUGHT_CURRENT_ENEMY_FLAGS) & (1 << (used & 7)) != 0;
            if fought {
                let flags = gb.r8(W_PARTY_GAIN_EXP_FLAGS) | 1 << (used & 7);
                gb.w8(W_PARTY_GAIN_EXP_FLAGS, flags);
            }
        }
    } else if revive {
        return None;
    }
    let max_at = mon.wrapping_add(MON_MAXHP);
    let max = gb.r16be(max_at);
    if hp == max {
        let status_at = mon.wrapping_add(MON_STATUS);
        if item != FULL_RESTORE || gb.r8(status_at) == 0 {
            return None;
        }
        gb.w8(W_CUR_ITEM, FULL_HEAL);
        return cure_status_ailment(gb, mon, which, FULL_HEAL);
    }
    // .notFullHP
    gb.w8(W_LOW_HEALTH_ALARM, 0);
    gb.w8(W_CHANNEL_SOUND_IDS + 4, 0);
    let [max_hi, max_lo] = max.to_be_bytes();
    gb.w8(W_HP_BAR_MAX_HP + 1, max_hi);
    gb.w8(W_HP_BAR_MAX_HP, max_lo);
    let amount: u8 = match item {
        SODA_POP => 60,
        LEMONADE => 80,
        FRESH_WATER => 50,
        FULL_RESTORE..SUPER_POTION => 200,
        SUPER_POTION => 50,
        _ => 20,
    };
    // .addHealAmount: dodawanie do młodszego bajtu z przeniesieniem.
    let (new_lo, carry) = lo.overflowing_add(amount);
    let new_hi = hi.wrapping_add(u8::from(carry));
    let mut new = u16::from_be_bytes([new_hi, new_lo]);
    gb.w16be(hp_at, new);
    if item == REVIVE {
        new = max / 2;
    } else if new >= max || item < HYPER_POTION || item == MAX_REVIVE {
        new = max;
    }
    gb.w16be(hp_at, new);
    let [hi, lo] = new.to_be_bytes();
    gb.w8(W_HP_BAR_NEW_HP + 1, hi);
    gb.w8(W_HP_BAR_NEW_HP, lo);
    if item == FULL_RESTORE {
        gb.w8(mon.wrapping_add(MON_STATUS), 0);
    }
    // .updateInBattleData
    if gb.r8(W_PLAYER_MON_NUMBER) == which {
        gb.w16be(W_BATTLE_MON_HP, new);
        if item == FULL_RESTORE {
            gb.w8(W_BATTLE_MON_STATUS, 0);
        }
    }
    // .calculateHPBarCoords: hlcoord 4, 1 + 2 × numer
    Some(crate::home::text::coord(4, 1).wrapping_add(u16::from(which) * 40))
}
