//! `ItemUsePPUp`, `ItemUsePPRestore` (`engine/items/item_effects.asm`): PP UP, ETHER, MAX ETHER, ELIXER
//! i MAX ELIXER (ETAP R39).

use super::{item_use_failed, print_far};
use crate::engine::battle::core::turn::{
    copy_to_string_buffer_vblank, get_max_pp, get_move_name, move_selection_menu,
};
use crate::engine::menus::party_menu::USE_ITEM_PARTY_MENU;
use crate::exec::GameResult;
use crate::home::audio::Sfx;
use crate::mem::Gb;
use crate::ram::{
    W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, W_BATTLE_MON_PP, W_CUR_ITEM, W_MAX_PP, W_MON_DATA_LOCATION,
    W_MOVE_MENU_TYPE, W_NAMED_OBJECT_INDEX, W_PARTY_MENU_TYPE_OR_MESSAGE_ID, W_PARTY_MON1_MOVES,
    W_PLAYER_MON_NUMBER, W_PLAYER_MOVE_LIST_INDEX, W_USING_PP_UP,
};

/// `wPPRestoreItem` ($CD3D).
const W_PP_RESTORE_ITEM: u16 = 0xCD3D;
/// `wTileBehindCursor` ($CC27) — w Elixirze licznik ruchów z przywróconym PP.
const W_TILE_BEHIND_CURSOR: u16 = 0xCC27;
/// `wUpdateSpritesEnabled` ($CFCB).
const W_UPDATE_SPRITES_ENABLED: u16 = 0xCFCB;
/// `ETHER`.
const ETHER: u8 = 0x50;
/// `MAX_ETHER`.
const MAX_ETHER: u8 = 0x51;
/// `ELIXER`.
const ELIXER: u8 = 0x52;
/// `MON_PP - MON_MOVES`.
const PP_FROM_MOVES: u16 = 21;
/// `PARTYMON_STRUCT_LENGTH`.
const PARTYMON_STRUCT_LENGTH: u16 = 44;
/// `PP_MASK`.
const PP_MASK: u8 = 0x3F;
/// `PP_UP_MASK`.
const PP_UP_MASK: u8 = 0xC0;

/// PP UP (poza walką), ETHER i MAX ETHER: wybór Pokémona i ruchu; ELIXER i MAX ELIXER: wybór Pokémona, wszystkie
/// ruchy.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUsePPUp`, `ItemUsePPRestore` (`.chooseMon`, `.chooseMove`,
/// `.printWhichTechniqueMessage`, `.PPNotMaxedOut`, `.done`, `.afterRestoringPP`, `.skipUpdatingInBattleData`,
/// `.useEther`, `.restorePP`, `.storeNewAmount`, `.fullyRestorePP`, `.useElixir`, `.elixirLoop`, `.nextMove`,
/// `.noEffect`, `.itemNotUsed`), `RaisePPWhichTechniqueText`, `RestorePPWhichTechniqueText`, `PPMaxedOutText`,
/// `PPIncreasedText`, `PPRestoredText`, `RestoreBonusPP`, `GetSelectedMoveOffset`; `engine/battle/core.asm` →
/// `MoveSelectionMenu` (`wMoveMenuType` = 2).
///
/// # Zgodność ze sprzętem
/// Jak w asm: MAX ETHER i MAX ELIXER porównują PP z maksimum razem z bitami PP Up, więc na ruchu po PP UP z pełnym
/// PP nie dają „It won't have any effect.” (przedmiot znika); po nieudanym użyciu `wWhichPokemon` zostaje
/// numerem wybranego Pokémona.
///
/// # Uproszczenia
/// Paleta Super Game Boya (`RunDefaultPaletteCommand`) pominięta.
///
/// # Errors
/// Soft reset w menu i tekstach.
pub(super) async fn item_use_pp_restore(gb: &mut Gb) -> GameResult {
    let saved_which = gb.wram.which_pokemon;
    let item = gb.r8(W_CUR_ITEM);
    gb.w8(W_PP_RESTORE_ITEM, item);
    'choose_mon: loop {
        gb.w8(W_UPDATE_SPRITES_ENABLED, 0);
        gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, USE_ITEM_PARTY_MENU);
        if !crate::home::pokemon::display_party_menu(gb).await? {
            item_not_used(gb);
            return Ok(());
        }
        loop {
            // .chooseMove
            let restore = gb.r8(W_PP_RESTORE_ITEM);
            if restore >= ELIXER {
                return use_elixir(gb, saved_which).await;
            }
            gb.w8(W_MOVE_MENU_TYPE, 2);
            let label = if restore < ETHER {
                "_RaisePPWhichTechniqueText"
            } else {
                "_RestorePPWhichTechniqueText"
            };
            print_far(gb, label).await?;
            gb.w8(W_PLAYER_MOVE_LIST_INDEX, 0);
            let chosen = move_selection_menu(gb).await?;
            gb.w8(W_PLAYER_MOVE_LIST_INDEX, 0);
            if !chosen {
                continue 'choose_mon;
            }
            let at = selected_move(gb);
            let id = gb.r8(at);
            gb.w8(W_NAMED_OBJECT_INDEX, id);
            get_move_name(gb, id);
            copy_to_string_buffer_vblank(gb).await;
            if restore >= ETHER {
                // .useEther
                if restore_pp(gb).await {
                    return after_restoring_pp(gb, saved_which).await;
                }
                return no_effect(gb).await;
            }
            // PP UP
            let pp_at = at.wrapping_add(PP_FROM_MOVES);
            let pp = gb.r8(pp_at);
            if pp >= 3 << 6 {
                print_far(gb, "_PPMaxedOutText").await?;
                continue;
            }
            gb.w8(pp_at, pp.wrapping_add(1 << 6));
            gb.w8(W_USING_PP_UP, 1);
            crate::engine::events::heal_party::restore_bonus_pp(gb);
            print_far(gb, "_PPIncreasedText").await?;
            done(gb, saved_which);
            return Ok(());
        }
    }
}

/// Adres ruchu `wCurrentMenuItem` Pokémona `wWhichPokemon` w drużynie (`GetSelectedMoveOffset`).
fn selected_move(gb: &Gb) -> u16 {
    W_PARTY_MON1_MOVES
        .wrapping_add(u16::from(gb.wram.which_pokemon) * PARTYMON_STRUCT_LENGTH)
        .wrapping_add(u16::from(gb.wram.current_menu_item))
}

/// `.restorePP`: ETHER dodaje 10 PP (najwyżej do maksimum), MAX ETHER — do maksimum; `false` = bez efektu.
async fn restore_pp(gb: &mut Gb) -> bool {
    gb.w8(W_MON_DATA_LOCATION, 0);
    let at = selected_move(gb);
    let pp_at = at.wrapping_add(PP_FROM_MOVES);
    let id = gb.r8(at);
    get_max_pp(gb, id, gb.r8(pp_at), false).await;
    let max = gb.r8(W_MAX_PP);
    let pp = gb.r8(pp_at);
    let new = if gb.r8(W_PP_RESTORE_ITEM) == MAX_ETHER {
        // .fullyRestorePP: porównanie razem z bitami PP Up (błąd oryginału).
        if pp == max {
            return false;
        }
        max
    } else {
        let current = pp & PP_MASK;
        if current == max {
            return false;
        }
        let added = current.wrapping_add(10);
        if added >= max { max } else { added }
    };
    // .storeNewAmount
    gb.w8(pp_at, (pp & PP_UP_MASK).wrapping_add(new));
    true
}

/// `.useElixir`: ELIXER → ETHER, MAX ELIXER → MAX ETHER dla każdego ruchu po kolei; licznik przywróconych w
/// `wTileBehindCursor`.
async fn use_elixir(gb: &mut Gb, saved_which: u8) -> GameResult {
    let restore = gb.r8(W_PP_RESTORE_ITEM).wrapping_sub(2);
    gb.w8(W_PP_RESTORE_ITEM, restore);
    gb.wram.current_menu_item = 0;
    gb.w8(W_TILE_BEHIND_CURSOR, 0);
    for _ in 0..4 {
        if gb.r8(selected_move(gb)) != 0 && restore_pp(gb).await {
            let count = gb.r8(W_TILE_BEHIND_CURSOR).wrapping_add(1);
            gb.w8(W_TILE_BEHIND_CURSOR, count);
        }
        gb.wram.current_menu_item = gb.wram.current_menu_item.wrapping_add(1);
    }
    if gb.r8(W_TILE_BEHIND_CURSOR) != 0 {
        return after_restoring_pp(gb, saved_which).await;
    }
    no_effect(gb).await
}

/// `.afterRestoringPP`: PP do `wBattleMonPP`, gdy to Pokémon w walce (`wPlayerMonNumber`), dźwięk i „PP was
/// restored.”.
async fn after_restoring_pp(gb: &mut Gb, saved_which: u8) -> GameResult {
    let which = gb.wram.which_pokemon;
    if gb.r8(W_PLAYER_MON_NUMBER) == which {
        let pp = W_PARTY_MON1_MOVES
            .wrapping_add(PP_FROM_MOVES)
            .wrapping_add(u16::from(which) * PARTYMON_STRUCT_LENGTH);
        gb.copy_mem(pp, W_BATTLE_MON_PP, 4);
    }
    crate::home::audio::play_sound(gb, Sfx::HealAilment);
    print_far(gb, "_PPRestoredText").await?;
    done(gb, saved_which);
    Ok(())
}

/// `.done`: `wWhichPokemon` ze stosu, biała paleta, zużycie przedmiotu.
fn done(gb: &mut Gb, saved_which: u8) {
    gb.wram.which_pokemon = saved_which;
    crate::home::palettes::gb_pal_white_out(gb);
    super::vitamin::remove_used_item(gb);
}

/// `.noEffect`: „It won't have any effect.”, dalej [`item_not_used`].
async fn no_effect(gb: &mut Gb) -> GameResult {
    item_use_failed(gb, "_ItemUseNoEffectText").await?;
    item_not_used(gb);
    Ok(())
}

/// `.itemNotUsed`: biała paleta, `wActionResultOrTookBattleTurn` = 0 (`wWhichPokemon` bez przywrócenia).
fn item_not_used(gb: &mut Gb) {
    crate::home::palettes::gb_pal_white_out(gb);
    gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
}
