//! `engine/items/item_effects.asm`: kamienie ewolucyjne (`ItemUseEvoStone`; ETAP R36).

use super::{W_UPDATE_SPRITES_ENABLED, item_use_failed};
use crate::engine::menus::party_menu::EVO_STONE_PARTY_MENU;
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound, wait_for_sound_to_finish_oracle};
use crate::mem::Gb;
use crate::ram::{
    W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, W_CUR_ITEM, W_CUR_PARTY_SPECIES, W_EVO_STONE_ITEM_ID,
    W_EVOLUTION_OCCURRED, W_FORCE_EVOLUTION, W_IS_IN_BATTLE, W_PARTY_MENU_TYPE_OR_MESSAGE_ID,
};

/// Kamień ewolucyjny z torby: menu drużyny z ABLE / NOT ABLE, `SFX_HEAL_AILMENT` i ewolucja, której B nie
/// przerywa; bez ewolucji „It won't have any effect.” i kamień zostaje.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUseEvoStone` (`.noEffect`, `.canceledItemUse`);
/// `engine/pokemon/evos_moves.asm` → `TryEvolvingMon`.
///
/// # Zgodność ze sprzętem
/// `wCurPartySpecies` dostaje numer kamienia — to ten sam bajt co `wCurItem`, z którym ewolucja porównuje
/// przedmiot wpisu. Wybór Pokémona z NOT ABLE jest dozwolony (jak w asm: dźwięk gra, potem „no effect”).
///
/// # Uproszczenia
/// Dźwięk tylko jako czas.
///
/// # Errors
/// Soft reset w menu, tekstach i ewolucji.
pub(super) async fn item_use_evo_stone(gb: &mut Gb) -> GameResult {
    if gb.r8(W_IS_IN_BATTLE) != 0 {
        return item_use_failed(gb, "_ItemUseNotTimeText").await;
    }
    let saved_which = gb.wram.which_pokemon;
    let stone = gb.r8(W_CUR_ITEM);
    gb.w8(W_EVO_STONE_ITEM_ID, stone);
    gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, EVO_STONE_PARTY_MENU);
    gb.w8(W_UPDATE_SPRITES_ENABLED, 0xFF);
    if !crate::home::pokemon::display_party_menu(gb).await? {
        gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0); // .canceledItemUse
        return Ok(());
    }
    gb.w8(W_CUR_PARTY_SPECIES, stone);
    gb.w8(W_FORCE_EVOLUTION, 1);
    wait_for_sound_to_finish_oracle(gb).await;
    play_sound(gb, Sfx::HealAilment);
    wait_for_sound_to_finish_oracle(gb).await;
    crate::engine::pokemon::evos_moves::try_evolving_mon(gb).await?;
    if gb.r8(W_EVOLUTION_OCCURRED) == 0 {
        return item_use_failed(gb, "_ItemUseNoEffectText").await;
    }
    gb.wram.which_pokemon = saved_which;
    super::vitamin::remove_used_item(gb);
    Ok(())
}
