//! `engine/items/item_effects.asm`: użycie przedmiotu (`UseItem_`, `ItemUseMedicine`; ETAP R20; Poké Balle — ETAP R21;
//! poza walką, witaminy, Rare Candy, Softboiled i wyrzucanie — ETAP R23; TM/HM i kamienie ewolucyjne — ETAP R36;
//! Itemfinder — ETAP R37; Escape Rope, Repel, X…, Poké Doll, Poké Flute, PP Up, Ether, Elixir, Coin Case — ETAP R39;
//! rower, Surf i wędki — ETAP R42).

pub mod ball;
mod bicycle;
mod escape_rope;
mod flute;
mod machine;
mod pp;
pub(crate) mod rod;
mod stone;
pub mod surfboard;
mod vitamin;

use crate::engine::menus::party_menu::USE_ITEM_PARTY_MENU;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::audio::Sfx;
use crate::home::text::print_text;
use crate::mem::Gb;
use crate::ram::{
    H_UI_LAYOUT_FLAGS, W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, W_BATTLE_MON_HP, W_BATTLE_MON_STATS,
    W_BATTLE_MON_STATUS, W_CHANNEL_SOUND_IDS, W_CUR_ITEM, W_CUR_SPECIES, W_HP_BAR_MAX_HP, W_HP_BAR_NEW_HP,
    W_HP_BAR_OLD_HP, W_HP_BAR_TYPE, W_IS_IN_BATTLE, W_LOW_HEALTH_ALARM, W_PARTY_FOUGHT_CURRENT_ENEMY_FLAGS,
    W_PARTY_GAIN_EXP_FLAGS, W_PARTY_MENU_TYPE_OR_MESSAGE_ID, W_PARTY_MONS, W_PLAYER_BATTLE_STATUS3,
    W_PLAYER_MON_NUMBER, W_PSEUDO_ITEM_ID, W_USED_ITEM_ON_WHICH_POKEMON,
};

/// `HM01` — od tego numeru przedmioty to HM i TM.
pub const HM01: u8 = 0xC4;
/// `TM01` (pierwszy numer TM, za pięcioma HM).
pub const TM01: u8 = 0xC9;
/// `MOON_STONE`.
const MOON_STONE: u8 = 0x0A;
/// `FIRE_STONE` (dalej `THUNDER_STONE`, `WATER_STONE`).
const FIRE_STONE: u8 = 0x20;
/// `WATER_STONE`.
const WATER_STONE: u8 = 0x22;
/// `LEAF_STONE`.
const LEAF_STONE: u8 = 0x2F;
/// `BICYCLE`.
const BICYCLE: u8 = 0x06;
/// `SURFBOARD` (używany przez ruch pola SURF).
const SURFBOARD: u8 = 0x07;
/// `ITEMFINDER`.
const ITEMFINDER: u8 = 0x47;
/// `OLD_ROD` (dalej `GOOD_ROD`, `SUPER_ROD`).
const OLD_ROD: u8 = 0x4C;
/// `SUPER_ROD`.
const SUPER_ROD: u8 = 0x4E;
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
/// `POKEDEX`.
const POKEDEX: u8 = 0x09;
/// `ESCAPE_ROPE`.
const ESCAPE_ROPE: u8 = 0x1D;
/// `REPEL`.
const REPEL: u8 = 0x1E;
/// `X_ACCURACY`.
const X_ACCURACY: u8 = 0x2E;
/// `CARD_KEY`.
const CARD_KEY: u8 = 0x30;
/// `POKE_DOLL`.
const POKE_DOLL: u8 = 0x33;
/// `GUARD_SPEC`.
const GUARD_SPEC: u8 = 0x37;
/// `SUPER_REPEL`.
const SUPER_REPEL: u8 = 0x38;
/// `MAX_REPEL`.
const MAX_REPEL: u8 = 0x39;
/// `DIRE_HIT`.
const DIRE_HIT: u8 = 0x3A;
/// `COIN_CASE`.
const COIN_CASE: u8 = 0x45;
/// `POKE_FLUTE`.
const POKE_FLUTE: u8 = 0x49;
/// `PP_UP` (dalej `ETHER`, `MAX_ETHER`, `ELIXER`, `MAX_ELIXER`).
const PP_UP: u8 = 0x4F;
/// `MAX_ELIXER`.
const MAX_ELIXER: u8 = 0x53;
/// `TOWN_MAP`.
const TOWN_MAP: u8 = 0x05;
/// `X_ATTACK` (pierwszy przedmiot `ItemUseXStat`).
const X_ATTACK: u8 = 0x41;
/// `X_SPECIAL` (ostatni przedmiot `ItemUseXStat`).
const X_SPECIAL: u8 = 0x44;
/// `OAKS_PARCEL`.
const OAKS_PARCEL: u8 = 0x46;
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
pub(super) const PARTYMON_STRUCT_LENGTH: u16 = 44;
/// `MON_STATUS` (przesunięcie w strukturze Pokémona).
const MON_STATUS: u16 = 4;
/// `MON_MAXHP`.
const MON_MAXHP: u16 = 34;
/// `MON_STATS` (od `MON_MAXHP`, 5 statystyk).
const MON_STATS: u16 = 34;
/// `BIT_PARTY_MENU_HP_BAR` w `hUILayoutFlags`.
pub const BIT_PARTY_MENU_HP_BAR: u8 = 0;
/// `USING_X_ACCURACY` w `wPlayerBattleStatus2`.
const USING_X_ACCURACY: u8 = 0;
/// `PROTECTED_BY_MIST` w `wPlayerBattleStatus2`.
const PROTECTED_BY_MIST: u8 = 1;
/// `GETTING_PUMPED` (Focus Energy) w `wPlayerBattleStatus2`.
const GETTING_PUMPED: u8 = 2;
/// `BADLY_POISONED` w `wPlayerBattleStatus3`.
const BADLY_POISONED: u8 = 0;
/// `wUpdateSpritesEnabled` ($CFCB).
const W_UPDATE_SPRITES_ENABLED: u16 = 0xCFCB;

/// Używa przedmiotu `wCurItem`; `wActionResultOrTookBattleTurn` = 1 (sukces), 0 (nieudane) albo 2 (bez menu
/// drużyny — X… poza walką).
///
/// # Źródło asm
/// `home/item.asm` → `UseItem`; `engine/items/item_effects.asm` → `UseItem_` (`ItemUsePtrTable`), `UnusableItem`,
/// `ItemUseVitamin`, `ItemUseXStat`, `ItemUseXAccuracy`, `ItemUseGuardSpec`, `ItemUseDireHit`, `ItemUsePokeDoll`,
/// `ItemUseRepel`, `ItemUseSuperRepel`, `ItemUseMaxRepel`, `ItemUseRepelCommon`, `ItemUseCoinCase`,
/// `ItemUseCardKey`, `ItemUsePokedex`, `ItemUseTownMap`, `ItemUseOaksParcel`, `ItemUseNotTime`, `ItemUseNotYoursToUse`,
/// `ItemUseFailed`.
///
/// # Zgodność ze sprzętem
/// CARD KEY z torby zawsze kończy się „This isn't the time…” (błąd oryginału: `ItemUseCardKey` porównuje pierwszy
/// bajt kodu `GetTileAndCoordsInFrontOfPlayer`, a nie kafelek); bramy otwiera skrypt mapy.
///
/// # Uproszczenia
/// Obsłużone: mikstury, leki na statusy, Revive, napoje, witaminy i Rare Candy ([`item_use_medicine`]; w walce
/// witaminy — „This isn't the time…”), X…, GUARD SPEC., DIRE HIT, `POKé DOLL`, Repel, Escape Rope, Poké Flute, PP UP,
/// Ether i Elixir, COIN CASE, paczka Oaka, Pokédex, przedmioty bez użycia (`UnusableItem`), Poké Balle
/// ([`ball::item_use_ball`]), TM/HM i kamienie ewolucyjne (ETAP R36), Itemfinder (ETAP R37), TOWN MAP (ETAP R40,
/// `ItemUseTownMap`), rower, Surf i wędki (ETAP R42); przynęta i kamień Safari — etap R57: zapis w konsoli i użycie
/// nieudane (powrót do torby).
///
/// # Errors
/// Soft reset w menu i tekstach.
pub async fn use_item_(gb: &mut Gb) -> GameResult {
    gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 1);
    let item = gb.r8(W_CUR_ITEM);
    let in_battle = gb.r8(W_IS_IN_BATTLE) != 0;
    match item {
        ANTIDOTE..=POTION | FULL_HEAL..=MAX_REVIVE | FRESH_WATER..=LEMONADE => item_use_medicine(gb).await,
        HP_UP..=RARE_CANDY if in_battle => item_use_failed(gb, "_ItemUseNotTimeText").await,
        HP_UP..=RARE_CANDY => item_use_medicine(gb).await,
        X_ATTACK..=X_SPECIAL if !in_battle => {
            item_use_failed(gb, "_ItemUseNotTimeText").await?;
            gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 2);
            Ok(())
        }
        X_ATTACK..=X_SPECIAL => item_use_x_stat(gb).await,
        X_ACCURACY | GUARD_SPEC | DIRE_HIT if !in_battle => item_use_failed(gb, "_ItemUseNotTimeText").await,
        X_ACCURACY | GUARD_SPEC | DIRE_HIT => {
            let bit = match item {
                X_ACCURACY => USING_X_ACCURACY,
                GUARD_SPEC => PROTECTED_BY_MIST,
                _ => GETTING_PUMPED,
            };
            let status2 = gb.r8(crate::ram::W_PLAYER_BATTLE_STATUS2) | 1 << bit;
            gb.w8(crate::ram::W_PLAYER_BATTLE_STATUS2, status2);
            print_item_use_text_and_remove_item(gb).await
        }
        POKE_DOLL if gb.r8(W_IS_IN_BATTLE) != 1 => item_use_failed(gb, "_ItemUseNotTimeText").await,
        POKE_DOLL => {
            gb.w8(crate::ram::W_ESCAPED_FROM_BATTLE, 1);
            print_item_use_text_and_remove_item(gb).await
        }
        REPEL | SUPER_REPEL | MAX_REPEL | PP_UP | COIN_CASE if in_battle => {
            item_use_failed(gb, "_ItemUseNotTimeText").await
        }
        REPEL | SUPER_REPEL | MAX_REPEL => {
            let steps = match item {
                REPEL => 100,
                SUPER_REPEL => 200,
                _ => 250,
            };
            gb.w8(crate::ram::W_REPEL_REMAINING_STEPS, steps);
            print_item_use_text_and_remove_item(gb).await
        }
        ESCAPE_ROPE => escape_rope::item_use_escape_rope(gb).await,
        POKE_FLUTE => flute::item_use_poke_flute(gb).await,
        PP_UP..=MAX_ELIXER => pp::item_use_pp_restore(gb).await,
        COIN_CASE => print_far(gb, "_CoinCaseNumCoinsText").await,
        CARD_KEY => {
            gb.w8(W_UNUSED_CARD_KEY_GATE_ID, 0);
            crate::engine::overworld::player_state::get_tile_and_coords_in_front_of_player(gb);
            item_use_failed(gb, "_ItemUseNotTimeText").await
        }
        POKEDEX => Box::pin(crate::engine::menus::pokedex::show_pokedex_menu(gb)).await,
        OAKS_PARCEL => item_use_failed(gb, "_ItemUseNotYoursToUseText").await,
        // `UnusableItem`: odznaki 3–8, skamieliny, klucze, bilety, monety, samorodki, EXP ALL, SILPH SCOPE.
        0x17..=0x1C | 0x1F | 0x29..=0x2D | 0x31 | 0x32 | 0x3B | 0x3F | 0x40 | 0x48 | 0x4A | 0x4B => {
            item_use_failed(gb, "_ItemUseNotTimeText").await
        }
        ITEMFINDER if in_battle => item_use_failed(gb, "_ItemUseNotTimeText").await,
        ITEMFINDER => item_use_itemfinder(gb).await,
        1..=POKE_BALL | SAFARI_BALL => ball::item_use_ball(gb).await,
        HM01.. => machine::item_use_tmhm(gb).await,
        MOON_STONE | FIRE_STONE..=WATER_STONE | LEAF_STONE => stone::item_use_evo_stone(gb).await,
        TOWN_MAP if in_battle => item_use_failed(gb, "_ItemUseNotTimeText").await,
        TOWN_MAP => Box::pin(crate::engine::items::town_map::display_town_map(gb)).await,
        BICYCLE => bicycle::item_use_bicycle(gb).await,
        SURFBOARD => surfboard::item_use_surfboard(gb).await,
        OLD_ROD..=SUPER_ROD => rod::item_use_rod(gb, item).await,
        _ => {
            gb.port.log("[R57] użycie tego przedmiotu — kolejny etap");
            gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
            Ok(())
        }
    }
}

pub use rod::W_ROD_RESPONSE;

/// `wUnusedCardKeyGateID` ($D71F).
const W_UNUSED_CARD_KEY_GATE_ID: u16 = 0xD71F;

/// Tekst „<PLAYER> used X!”, dźwięk `SFX_HEAL_AILMENT`, czekanie na A/B i zużycie przedmiotu (przedmioty używane
/// bez menu drużyny).
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `PrintItemUseTextAndRemoveItem`, `ItemUseText00`, `RemoveUsedItem`.
///
/// # Errors
/// Soft reset w tekście.
pub(super) async fn print_item_use_text_and_remove_item(gb: &mut Gb) -> GameResult {
    let text = far_text(gb, &["_ItemUseText001", "$05", "_ItemUseText002"]);
    print_text(gb, text).await?;
    crate::home::audio::play_sound(gb, Sfx::HealAilment);
    crate::home::text::wait_for_text_scroll_button_press(gb).await?;
    vitamin::remove_used_item(gb);
    Ok(())
}

/// X ATTACK, X DEFEND, X SPEED i X SPECIAL w walce: tekst użycia, potem efekt ruchu podnoszącego statystykę
/// (`ATTACK_UP1_EFFECT` …) z animacją `XSTATITEM_ANIM`.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUseXStat.inBattle`; `engine/battle/effects.asm` →
/// `StatModifierUpEffect`.
///
/// # Errors
/// Soft reset w tekstach.
async fn item_use_x_stat(gb: &mut Gb) -> GameResult {
    use crate::ram::{W_PLAYER_MOVE_EFFECT, W_PLAYER_MOVE_NUM};
    let saved_num = gb.r8(W_PLAYER_MOVE_NUM);
    let saved_effect = gb.r8(W_PLAYER_MOVE_EFFECT);
    let effect = gb
        .r8(W_CUR_ITEM)
        .wrapping_sub(X_ATTACK)
        .wrapping_add(crate::engine::battle::consts::ATTACK_UP1_EFFECT);
    gb.w8(W_PLAYER_MOVE_EFFECT, effect);
    print_item_use_text_and_remove_item(gb).await?;
    gb.w8(W_PLAYER_MOVE_NUM, crate::engine::battle::consts::XSTATITEM_ANIM);
    crate::home::copy2::load_screen_tiles_from_buffer1(gb);
    crate::home::palettes::delay3(gb).await;
    gb.w8(crate::ram::H_WHOSE_TURN, 0);
    crate::engine::battle::effects::stat_modifier_up_effect(gb).await?;
    gb.w8(W_PLAYER_MOVE_EFFECT, saved_effect);
    gb.w8(W_PLAYER_MOVE_NUM, saved_num);
    Ok(())
}

/// Itemfinder: przywraca mapę pod menu i cztery razy gra dwa dźwięki, gdy w pobliżu jest nieodkryty ukryty przedmiot,
/// inaczej „Nope!”.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUseItemfinder` (`.loop`, `.printText`), `ItemUseReloadOverworldData`.
///
/// # Errors
/// Soft reset w tekście.
async fn item_use_itemfinder(gb: &mut Gb) -> GameResult {
    use crate::home::audio::{play_sound, wait_for_sound_to_finish_oracle};
    // Praca od wyboru USE do końca kopii widoku przekracza klatkę (trace `ukryty_przedmiot`).
    crate::home::update_sprites::work_vblank_at(gb, "DrawTileBlock", true).await;
    crate::home::overworld::load_current_map_view(gb);
    crate::home::update_sprites::update_sprites_split(gb).await;
    let label = if crate::engine::items::itemfinder::hidden_item_near(gb) {
        for _ in 0..4 {
            for sfx in [Sfx::HealingMachine, Sfx::Purchase] {
                wait_for_sound_to_finish_oracle(gb).await;
                play_sound(gb, sfx);
            }
        }
        "_ItemfinderFoundItemText"
    } else {
        "_ItemfinderFoundNothingText"
    };
    let src = far_text(gb, &[label]);
    print_text(gb, src).await
}

/// Widok mapy i sprite'y od nowa (pod menu torby).
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUseReloadOverworldData`.
pub(super) async fn item_use_reload_overworld_data(gb: &mut Gb) {
    crate::home::overworld::load_current_map_view_split(gb).await;
    crate::home::update_sprites::update_sprites_split(gb).await;
}

/// `ItemUseFailed`: `wActionResultOrTookBattleTurn` = 0 i tekst `label`.
pub(super) async fn item_use_failed(gb: &mut Gb, label: &str) -> GameResult {
    gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
    let src = far_text(gb, &[label]);
    print_text(gb, src).await
}

/// Lek na wybranego w menu drużyny Pokémona: status (`ANTIDOTE`…`PARLYZ_HEAL`, `FULL_HEAL`), HP (mikstury,
/// `FULL_RESTORE`, napoje, Softboiled), ożywienie (`REVIVE`, `MAX_REVIVE`) albo witamina i Rare Candy poza walką,
/// z paskiem HP w menu drużyny i komunikatem.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUseVitamin`, `ItemUseMedicine` (`.emptyParty`, `.notUsingSoftboiled`,
/// `.getPartyMonDataAddress`, `.checkItemType`, `.cureStatusAilment`, `.checkMonStatus`, `.healHP`,
/// `.updateInBattleFaintedData`, `.compareCurrentHPToMaxHP`, `.notFullHP`, `.notUsingSoftboiled2`,
/// `.addHealAmount`, `.setCurrentHPToHalfMaxHP`, `.setCurrentHPToMaxHp`, `.doneHealingPartyHP`,
/// `.updateInBattleData`, `.calculateHPBarCoords`, `.healingItemNoEffect`, `.doneHealing`, `.skipRemovingItem`,
/// `.playStatusAilmentCuringSound`, `.showHealingItemMessage`, `.canceledItemUse`, `.done`, `.useVitamin` —
/// moduł `vitamin`), `RemoveUsedItem`, `ItemUseNoEffect`; `engine/battle/core.asm` →
/// `DoubleOrHalveSelectedStats` (nic nie robi — żadna statystyka nie jest wybrana).
///
/// # Zgodność ze sprzętem
/// Jak w asm: lek na status Pokémona w walce kopiuje statystyki z drużyny do `wBattleMonStats` (znikają odznaki
/// i kary za status), a `FULL_RESTORE` przy pełnym HP leczy jako `FULL_HEAL`. Softboiled (`wPseudoItemID` ≠ 0,
/// `wCurItem` = `POTION`): menu drużyny przez `GoBackToPartyMenu`, wybór samego siebie pokazuje menu od nowa,
/// użytkownik traci 1/5 max HP (pasek maleje), cel zyskuje tyle samo; przedmiot nie znika, a `.done` kończy się
/// bez białej palety i `ReloadMapData`.
///
/// # Uproszczenia
/// Paleta Super Game Boya (`RunDefaultPaletteCommand`) pominięta; po użyciu poza walką `ReloadMapData`.
///
/// # Errors
/// Soft reset w menu i tekstach.
pub async fn item_use_medicine(gb: &mut Gb) -> GameResult {
    if gb.wram.party_count == 0 {
        // .emptyParty: tekst lokalny `.emptyPartyText` (text, line, prompt).
        gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
        let mut bytes = vec![0x00];
        bytes.extend(gb.data.text.encode("You don't have").unwrap_or_default());
        bytes.push(0x4F);
        bytes.extend(gb.data.text.encode("any #MON!").unwrap_or_default());
        bytes.extend([0x58, crate::hw::ch::TERMINATOR]);
        return print_text(gb, crate::home::text::Src::Bytes(std::rc::Rc::from(bytes), 0)).await;
    }
    let softboiled = gb.r8(W_PSEUDO_ITEM_ID) != 0;
    let (which, mon) = loop {
        let saved_which = gb.wram.which_pokemon;
        let item = gb.r8(W_CUR_ITEM);
        gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, USE_ITEM_PARTY_MENU);
        gb.w8(W_UPDATE_SPRITES_ENABLED, 0xFF);
        let chosen = if softboiled {
            crate::home::pokemon::go_back_to_party_menu(gb).await?
        } else {
            crate::home::pokemon::display_party_menu(gb).await?
        };
        if !chosen {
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
        if !(softboiled && saved_which == which) {
            break (which, mon);
        }
    };
    let item = gb.r8(W_CUR_ITEM);
    let healed = match item {
        REVIVE.. | FULL_RESTORE..=POTION => heal_hp(gb, mon, which, item).await,
        HP_UP..=RARE_CANDY => return vitamin::use_vitamin(gb, mon, which).await,
        _ => cure_status_ailment(gb, mon, which, item),
    };
    let Some(hp_bar) = healed else {
        // .healingItemNoEffect
        item_use_failed(gb, "_ItemUseNoEffectText").await?;
        done(gb);
        return Ok(());
    };
    // .doneHealing
    if !softboiled {
        vitamin::remove_used_item(gb);
    }
    let item = gb.r8(W_CUR_ITEM);
    if item < FULL_RESTORE || item == FULL_HEAL {
        play_heal_sound(gb, Sfx::HealAilment).await;
    } else {
        play_heal_sound(gb, Sfx::HealHp).await;
        animate_party_menu_hp_bar(gb, hp_bar).await;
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

/// `PlaySoundWaitForCurrent` dźwięku leczenia: w walce czas z silnika `Audio2`, poza walką w testach z wyroczni
/// `# pc` (`WaitForSoundToFinish.waitLoop`), w grze z tabeli długości.
///
/// # Zgodność ze sprzętem
/// ETAP R23: poza walką emulator nie czeka na `SFX_PRESS_AB` z wyboru Pokémona w menu drużyny — kanał 5 ma od razu
/// `SFX_HEAL_HP` (przy zamianie kolejności z menu START czekanie trwało 17 klatek, D86); przyczyna nieustalona, D87.
async fn play_heal_sound(gb: &mut Gb, sfx: Sfx) {
    if gb.r8(W_IS_IN_BATTLE) != 0 {
        crate::home::audio::play_sound_wait_for_current(gb, sfx).await;
    } else {
        crate::home::audio::wait_for_sound_to_finish_oracle(gb).await;
        crate::home::audio::play_sound(gb, sfx);
    }
}

/// Pasek HP w menu drużyny (`hl` = jego adres): `BIT_PARTY_MENU_HP_BAR` na czas `UpdateHPBar2` z `wHPBarType` = 2.
async fn animate_party_menu_hp_bar(gb: &mut Gb, hl: u16) {
    gb.w8(
        H_UI_LAYOUT_FLAGS,
        gb.r8(H_UI_LAYOUT_FLAGS) | 1 << BIT_PARTY_MENU_HP_BAR,
    );
    gb.w8(W_HP_BAR_TYPE, 2);
    crate::engine::gfx::hp_bar::update_hp_bar2(gb, hl).await;
    gb.w8(
        H_UI_LAYOUT_FLAGS,
        gb.r8(H_UI_LAYOUT_FLAGS) & !(1 << BIT_PARTY_MENU_HP_BAR),
    );
}

/// `ItemUseMedicine.done`: przy Softboiled nic; inaczej biała paleta i poza walką `ReloadMapData`.
fn done(gb: &mut Gb) {
    if gb.r8(W_PSEUDO_ITEM_ID) != 0 {
        return;
    }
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

/// `.notFullHP` przy Softboiled: użytkownik (`wWhichPokemon`) traci 1/5 max HP z animacją paska w menu drużyny;
/// zwraca leczoną ilość (młodszy bajt ilorazu). `wHPBarMaxHP` i `wHPBarOldHP` celu wracają ze stosu.
async fn softboiled_user_hp(gb: &mut Gb) -> u8 {
    use crate::ram::{H_DIVIDEND, H_DIVISOR, H_QUOTIENT};
    let saved: Vec<u8> = (0..4).map(|i| gb.r8(W_HP_BAR_MAX_HP + i)).collect();
    let user = gb.wram.which_pokemon;
    let mon = W_PARTY_MONS.wrapping_add(u16::from(user) * PARTYMON_STRUCT_LENGTH);
    let max = gb.r16be(mon.wrapping_add(MON_MAXHP));
    let [max_hi, max_lo] = max.to_be_bytes();
    gb.w8(W_HP_BAR_MAX_HP + 1, max_hi);
    gb.w8(H_DIVIDEND, max_hi);
    gb.w8(W_HP_BAR_MAX_HP, max_lo);
    gb.w8(H_DIVIDEND + 1, max_lo);
    gb.w8(H_DIVISOR, 5);
    let fifth = max / 5;
    let [q_hi, q_lo] = fifth.to_be_bytes();
    gb.copy_bytes_to(H_QUOTIENT, &[0, 0, q_hi, q_lo]);
    gb.w8(H_DIVISOR, u8::try_from(max % 5).unwrap_or(0)); // hRemainder (ten sam bajt co hDivisor)
    let hp_at = mon.wrapping_add(1);
    let hp = gb.r16be(hp_at);
    let [hp_hi, hp_lo] = hp.to_be_bytes();
    gb.w8(W_HP_BAR_OLD_HP, hp_lo);
    gb.w8(W_HP_BAR_OLD_HP + 1, hp_hi);
    let new = hp.wrapping_sub(fifth);
    gb.w16be(hp_at, new);
    let [new_hi, new_lo] = new.to_be_bytes();
    gb.w8(W_HP_BAR_NEW_HP, new_lo);
    gb.w8(W_HP_BAR_NEW_HP + 1, new_hi);
    let bar = crate::home::text::coord(4, 1).wrapping_add(u16::from(user) * 40);
    play_heal_sound(gb, Sfx::HealHp).await;
    animate_party_menu_hp_bar(gb, bar).await;
    gb.copy_bytes_to(W_HP_BAR_MAX_HP, &saved);
    q_lo
}

/// `.healHP`: leczy HP (albo ożywia); `Some(adres paska w menu drużyny)` albo `None` = bez efektu. `FULL_RESTORE`
/// przy pełnym HP i statusie przechodzi do [`cure_status_ailment`] jako `FULL_HEAL`.
async fn heal_hp(gb: &mut Gb, mon: u16, which: u8, item: u8) -> Option<u16> {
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
    let amount: u8 = if gb.r8(W_PSEUDO_ITEM_ID) != 0 {
        softboiled_user_hp(gb).await
    } else {
        match item {
            SODA_POP => 60,
            LEMONADE => 80,
            FRESH_WATER => 50,
            FULL_RESTORE..SUPER_POTION => 200,
            SUPER_POTION => 50,
            _ => 20,
        }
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

/// Wyrzuca `wItemQuantity` sztuk przedmiotu `wCurItem` (indeks `wWhichPokemon`) z listy `list` po pytaniu YES/NO;
/// `true` = wyrzucony (w asm wyzerowany carry).
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `TossItem_` (`.tooImportantToToss`), `IsItOKToTossItemText`,
/// `ThrewAwayItemText`, `TooImportantToTossText`; `engine/menus/text_box.asm` → `DisplayTwoOptionMenu`
/// (`TWO_OPTION_MENU` w (14, 7)).
///
/// # Zgodność ze sprzętem
/// Jak w asm: nazwa w „Threw away X.” pochodzi z `wNameBuffer` po drugim `GetItemName` — przy wyrzuceniu ostatniej
/// sztuki `wCurItem` się nie zmienia, więc nazwa jest ta sama.
///
/// # Errors
/// Soft reset w tekstach i menu.
pub async fn toss_item_(gb: &mut Gb, list: u16) -> GameResult<bool> {
    let item = gb.r8(W_CUR_ITEM);
    let hm = crate::home::item::is_item_hm(item);
    if !hm {
        crate::home::item::is_key_item(gb);
    }
    if hm || gb.r8(crate::ram::W_IS_KEY_ITEM) != 0 {
        print_far(gb, "_TooImportantToTossText").await?;
        return Ok(false);
    }
    copy_item_name_to_string_buffer(gb, item).await;
    print_far(gb, "_IsItOKToTossItemText").await?;
    gb.wram.text_box_id = crate::hw::TWO_OPTION_MENU;
    let no = crate::home::yes_no::display_two_option_menu(gb, crate::home::text::coord(14, 7), 8, 15).await?;
    if no {
        return Ok(false);
    }
    crate::engine::items::inventory::remove_item_from_inventory(gb, list);
    let item = gb.r8(W_CUR_ITEM);
    copy_item_name_to_string_buffer(gb, item).await;
    print_far(gb, "_ThrewAwayItemText").await?;
    Ok(true)
}

/// `ld [wNamedObjectIndex], a`, `GetItemName`, `CopyToStringBuffer`.
async fn copy_item_name_to_string_buffer(gb: &mut Gb, item: u8) {
    gb.w8(crate::ram::W_NAMED_OBJECT_INDEX, item);
    crate::home::names::get_item_name(gb);
    crate::engine::battle::core::turn::copy_to_string_buffer_vblank(gb).await;
}

/// Tekst `text_far` + `text_end` w ramce dialogu.
pub(super) async fn print_far(gb: &mut Gb, label: &str) -> GameResult {
    let src = far_text(gb, &[label]);
    print_text(gb, src).await
}
