//! `engine/pokemon/learn_move.asm`: nauka ruchu z zapomnieniem starego (ETAP R16).

use crate::engine::battle::core::turn::format_moves_string;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound_wait_for_current};
use crate::home::copy2::load_screen_tiles_from_buffer1;
use crate::home::names::get_party_mon_name;
use crate::home::text::{
    Src, coord, place_string, print_text, print_text_bc, text_box_border, text_command_processor,
};
use crate::home::window::handle_menu_input;
use crate::home::yes_no::display_two_option_menu;
use crate::hw::{BIT_DOUBLE_SPACED_MENU, BIT_SINGLE_SPACED_LINES, PAD_A, PAD_B};
use crate::mem::Gb;
use crate::ram::{
    W_BATTLE_MON_MOVES, W_BATTLE_MON_PP, W_BUFFER, W_IS_IN_BATTLE, W_LEARN_MOVE_MON_NAME, W_MOVE_NUM,
    W_MOVES, W_MOVES_STRING, W_NAME_BUFFER, W_NAMED_OBJECT_INDEX, W_NUM_MOVES_MINUS_ONE, W_PARTY_MON1_MOVES,
    W_PLAYER_MON_NUMBER, W_WHICH_POKEMON,
};

/// `PARTYMON_STRUCT_LENGTH`.
const PARTYMON: u16 = 44;
/// `MON_PP - MON_MOVES`.
const PP_OFFSET: u16 = 29 - 8;
/// `NAME_LENGTH`.
const NAME_LENGTH: u16 = 11;
/// `TWO_OPTION_MENU` (`wTextBoxID`).
const TWO_OPTION_MENU: u8 = 0x14;

/// Tekst `text_far` + `text_end` w ramce dialogu.
async fn print_far(gb: &mut Gb, parts: &[&str]) -> GameResult {
    let src = far_text(gb, parts);
    print_text(gb, src).await
}

/// Menu YES/NO z `LearnMove` (`TWO_OPTION_MENU` w (14, 7), bez zapisu ekranu jak `YesNoChoice`); `true` = NO.
async fn yes_no(gb: &mut Gb) -> GameResult<bool> {
    gb.wram.text_box_id = TWO_OPTION_MENU;
    display_two_option_menu(gb, coord(14, 7), 8, 15).await
}

/// Uczy Pokémona `wWhichPokemon` ruchu `wMoveNum` (nazwa w `wStringBuffer`): wolny slot albo pytanie o zapomnienie
/// ruchu; `true` (`b = 1`), gdy ruch został nauczony.
///
/// # Źródło asm
/// `engine/pokemon/learn_move.asm` → `LearnMove`, `DontAbandonLearning` (`.findEmptyMoveSlotLoop`, `.next`: PP
/// z `Moves` przez `FarCopyData` do `wBuffer`, w walce kopia ruchów i PP do `wBattleMonMoves`/`wBattleMonPP`),
/// `AbandonLearning`, `PrintLearnedMove`, `OneTwoAndText` (`text_asm`: `SFX_SWAP` przez `PlaySoundWaitForCurrent`,
/// dalej `PoofText`, `ForgotAndText`), `LearnedMove1Text` (`sound_get_item_1` + `text_promptbutton`).
///
/// # Zgodność ze sprzętem
/// `FarCopyData` danych ruchu pisze do `wBuffer` — ten sam bajt co `wEvoOldSpecies`…`wEvoCancelled` (unia; nauka
/// ruchu po ewolucji nadpisuje je jak w oryginale).
///
/// # Uproszczenia
/// Dźwięki tylko jako czas ([`crate::home::audio`]).
///
/// # Errors
/// Soft reset w tekstach i menu.
pub async fn learn_move(gb: &mut Gb) -> GameResult<bool> {
    // ETAP R25: kopia bywa przerwana przez VBlank (wyrocznia `# pc` `CopyData`; w grze bez).
    crate::home::copy2::save_screen_tiles_to_buffer1_split(gb).await;
    let which = gb.r8(W_WHICH_POKEMON);
    get_party_mon_name(gb, which);
    gb.copy_mem(W_NAME_BUFFER, W_LEARN_MOVE_MON_NAME, NAME_LENGTH);
    let moves = W_PARTY_MON1_MOVES + u16::from(which) * PARTYMON;
    loop {
        // DontAbandonLearning
        let empty = (0..4).map(|i| moves + i).find(|&at| gb.r8(at) == 0);
        let slot = if let Some(slot) = empty {
            slot
        } else if let Some(slot) = trying_to_learn(gb, moves).await? {
            let old = gb.r8(slot);
            gb.w8(W_NAMED_OBJECT_INDEX, old);
            crate::engine::battle::core::turn::get_move_name(gb, old);
            one_two_and_text(gb).await?;
            slot
        } else {
            // AbandonLearning
            print_far(gb, &["_AbandonLearningText"]).await?;
            if yes_no(gb).await? {
                continue;
            }
            print_far(gb, &["_DidNotLearnText"]).await?;
            return Ok(false);
        };
        let id = gb.r8(W_MOVE_NUM);
        gb.w8(slot, id);
        let data = gb
            .data
            .pokemon
            .moves
            .get(usize::from(id.wrapping_sub(1)))
            .copied()
            .unwrap_or_default();
        gb.copy_bytes_to(W_BUFFER, &data);
        let [.., max_pp] = data;
        gb.w8(slot + PP_OFFSET, max_pp);
        if gb.r8(W_IS_IN_BATTLE) != 0 && gb.r8(W_PLAYER_MON_NUMBER) == which {
            gb.copy_mem(moves, W_BATTLE_MON_MOVES, 4);
            gb.copy_mem(moves + PP_OFFSET, W_BATTLE_MON_PP, 4);
        }
        // PrintLearnedMove
        print_far(gb, &["_LearnedMove1Text", "$0B", "$06"]).await?;
        return Ok(true);
    }
}

/// „1, 2 and…” (pauza), `SFX_SWAP`, „ Poof!” (pauza), „… forgot …! And…” — jeden `TextCommandProcessor`.
async fn one_two_and_text(gb: &mut Gb) -> GameResult {
    let src = far_text(gb, &["_OneTwoAndText", "$0A"]);
    let bc = print_text_bc(gb, src).await?;
    // `text_asm`: `PlaySoundWaitForCurrent`, `ld hl, PoofText`, `ret` → `NextTextCommand`.
    play_sound_wait_for_current(gb, Sfx::Swap).await;
    let src = far_text(gb, &["_PoofText", "$0A", "_ForgotAndText"]);
    text_command_processor(gb, src, bc).await?;
    Ok(())
}

/// Pyta o zapomnienie ruchu (YES/NO, lista ruchów); adres wybranego slotu albo `None` (NO, B — carry).
///
/// # Źródło asm
/// `engine/pokemon/learn_move.asm` → `TryingToLearn` (`.loop`, `.hm`, `.cancel`), `TryingToLearnText`,
/// `WhichMoveToForgetText`, `HMCantDeleteText`; `home/names.asm` → `IsMoveHM`.
async fn trying_to_learn(gb: &mut Gb, moves: u16) -> GameResult<Option<u16>> {
    print_far(gb, &["_TryingToLearnText"]).await?;
    if yes_no(gb).await? {
        return Ok(None);
    }
    gb.copy_mem(moves, W_MOVES, 4);
    format_moves_string(gb).await;
    loop {
        print_far(gb, &["_WhichMoveToForgetText"]).await?;
        text_box_border(gb, coord(4, 7), 4, 14);
        gb.hram.ui_layout_flags |= 1 << BIT_SINGLE_SPACED_LINES;
        place_string(gb, Src::Ram(W_MOVES_STRING), coord(6, 8)).await?;
        gb.hram.ui_layout_flags &= !(1 << BIT_SINGLE_SPACED_LINES);
        gb.wram.top_menu_item_y = 8;
        gb.wram.top_menu_item_x = 5;
        gb.wram.current_menu_item = 0;
        gb.wram.max_menu_item = gb.r8(W_NUM_MOVES_MINUS_ONE);
        gb.wram.menu_watched_keys = PAD_A | PAD_B;
        gb.wram.last_menu_item = 0;
        gb.hram.ui_layout_flags |= 1 << BIT_DOUBLE_SPACED_MENU;
        let keys = handle_menu_input(gb).await?;
        gb.hram.ui_layout_flags &= !(1 << BIT_DOUBLE_SPACED_MENU);
        load_screen_tiles_from_buffer1(gb);
        if keys & PAD_B != 0 {
            return Ok(None);
        }
        let slot = moves + u16::from(gb.wram.current_menu_item);
        let id = gb.r8(slot);
        if !gb.data.pokemon.hm_moves.contains(&id) {
            return Ok(Some(slot));
        }
        print_far(gb, &["_HMCantDeleteText"]).await?;
    }
}
