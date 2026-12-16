//! `engine/items/item_effects.asm`: użycie TM i HM (`ItemUseTMHM`; ETAP R36).

use super::{TM01, W_UPDATE_SPRITES_ENABLED, item_use_failed, print_far};
use crate::engine::items::tmhm::{can_learn_tm, check_if_move_is_known, tm_to_move};
use crate::engine::menus::party_menu::TMHM_PARTY_MENU;
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound, wait_for_sound_to_finish_oracle};
use crate::mem::Gb;
use crate::ram::{
    W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, W_CUR_ITEM, W_IS_IN_BATTLE, W_MOVE_NUM,
    W_PARTY_MENU_TYPE_OR_MESSAGE_ID, W_STRING_BUFFER, W_TEMP_MOVE_NAME_BUFFER, W_TEMP_TMHM,
};

/// `NUM_TMS + NUM_HMS`.
const NUM_TM_HM: u8 = 55;
/// `MOVE_NAME_LENGTH`.
const MOVE_NAME_LENGTH: u16 = 14;

/// TM albo HM z torby: „Booted up a TM!”, „It contained X! Teach X to a #MON?”, YES/NO, menu drużyny z ABLE / NOT
/// ABLE i nauka ruchu; TM znika po nauce, HM zostaje.
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `ItemUseTMHM` (`.skipAdding`, `.printBootedUpMachineText`, `.useMachine`,
/// `.chooseMon`, `.checkIfAbleToLearnMove`, `.checkIfAlreadyLearnedMove`), `BootedUpTMText`, `BootedUpHMText`,
/// `TeachMachineMoveText`, `MonCannotLearnMachineMoveText`, `RemoveUsedItem`; `engine/pokemon/learn_move.asm` →
/// `LearnMove`.
///
/// # Zgodność ze sprzętem
/// Jak w asm: NO daje `wActionResultOrTookBattleTurn` = 2 (menu drużyny nie było pokazane), a rezygnacja w menu
/// drużyny i nienauczony ruch zostawiają 1. Pokémon, który nie może się nauczyć ruchu albo już go zna, wraca do
/// wyboru. Nazwa ruchu czeka w `wTempMoveNameBuffer` (unia z `wLearnMoveMonName`).
///
/// # Uproszczenia
/// Paleta Super Game Boya (`RunDefaultPaletteCommand`) pominięta; `SFX_DENIED` tylko jako czas.
///
/// # Errors
/// Soft reset w menu i tekstach.
pub(super) async fn item_use_tmhm(gb: &mut Gb) -> GameResult {
    if gb.r8(W_IS_IN_BATTLE) != 0 {
        return item_use_failed(gb, "_ItemUseNotTimeText").await;
    }
    let item = gb.r8(W_CUR_ITEM);
    let hm = item < TM01;
    let index = item.wrapping_sub(TM01);
    let index = if hm { index.wrapping_add(NUM_TM_HM) } else { index };
    gb.w8(W_TEMP_TMHM, index.wrapping_add(1));
    tm_to_move(gb);
    let id = gb.r8(W_TEMP_TMHM);
    gb.w8(W_MOVE_NUM, id);
    crate::engine::battle::core::turn::get_move_name_vblank(gb, id, None).await;
    crate::engine::battle::core::turn::copy_to_string_buffer_vblank(gb).await;
    print_far(gb, if hm { "_BootedUpHMText" } else { "_BootedUpTMText" }).await?;
    print_far(gb, "_TeachMachineMoveText").await?;
    gb.wram.text_box_id = crate::hw::TWO_OPTION_MENU;
    let no = crate::home::yes_no::display_two_option_menu(gb, crate::home::text::coord(14, 7), 8, 15).await?;
    if no {
        gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 2);
        return Ok(());
    }
    // .useMachine
    let saved_which = gb.wram.which_pokemon;
    let saved_item = gb.r8(W_CUR_ITEM);
    loop {
        // .chooseMon: `DisplayPartyMenu` nadpisuje `wStringBuffer`.
        gb.copy_mem(W_STRING_BUFFER, W_TEMP_MOVE_NAME_BUFFER, MOVE_NAME_LENGTH);
        gb.w8(W_UPDATE_SPRITES_ENABLED, 0xFF);
        gb.w8(W_PARTY_MENU_TYPE_OR_MESSAGE_ID, TMHM_PARTY_MENU);
        let chosen = crate::home::pokemon::display_party_menu(gb).await?;
        gb.copy_mem(W_TEMP_MOVE_NAME_BUFFER, W_STRING_BUFFER, MOVE_NAME_LENGTH);
        if !chosen {
            crate::home::palettes::gb_pal_white_out_with_delay3(gb).await;
            crate::home::clear_sprites::clear_sprites(gb);
            crate::home::copy2::load_screen_tiles_from_buffer1(gb);
            return Ok(());
        }
        // .checkIfAbleToLearnMove
        let able = can_learn_tm(gb);
        let which = gb.wram.which_pokemon;
        crate::home::names::get_party_mon_name(gb, which);
        if !able {
            wait_for_sound_to_finish_oracle(gb).await;
            play_sound(gb, Sfx::Denied);
            print_far(gb, "_MonCannotLearnMachineMoveText").await?;
            continue;
        }
        if !check_if_move_is_known(gb).await? {
            break;
        }
    }
    let learned = crate::engine::pokemon::learn_move::learn_move(gb).await?;
    gb.w8(W_CUR_ITEM, saved_item);
    gb.wram.which_pokemon = saved_which;
    if learned && !hm {
        super::vitamin::remove_used_item(gb);
    }
    Ok(())
}
