//! `engine/battle/core.asm` — ruchy kopiujące (ETAP R14): Mirror Move (`MirrorMoveCopyMove`), Metronome
//! (`MetronomePickMove`), wspólne `ReloadMoveData` i `IncrementMovePP`. Po udanym skopiowaniu tura wraca do
//! `CheckIfPlayerNeedsToChargeUp` / `CheckIfEnemyNeedsToChargeUp` (punkt wznowienia `Resume::NeedsToChargeUp`).

use crate::engine::battle::animations::play_move_animation;
use crate::engine::battle::consts::{METRONOME, MIRROR_MOVE, STRUGGLE};
use crate::engine::battle::core::battle_random;
use crate::engine::battle::core::turn::{
    add_n_times_vblank, copy_to_string_buffer_vblank, enemy_turn, get_move_name_vblank, print_far,
};
use crate::exec::GameResult;
use crate::mem::Gb;
use crate::ram::{
    W_ANIMATION_TYPE, W_BATTLE_MON_PP, W_ENEMY_MON_PARTY_POS, W_ENEMY_MON_PP, W_ENEMY_MON1_PP,
    W_ENEMY_MOVE_NUM, W_ENEMY_SELECTED_MOVE, W_ENEMY_USED_MOVE, W_NAMED_OBJECT_INDEX, W_PARTY_MON1_PP,
    W_PLAYER_MON_NUMBER, W_PLAYER_MOVE_LIST_INDEX, W_PLAYER_MOVE_NUM, W_PLAYER_SELECTED_MOVE,
    W_PLAYER_USED_MOVE,
};

/// `wEnemyMoveListIndex`.
const W_ENEMY_MOVE_LIST_INDEX: u16 = 0xCCE2;
/// `PARTYMON_STRUCT_LENGTH`.
const PARTYMON_STRUCT_LENGTH: u16 = 44;

/// Mirror Move: ruch, którego cel użył ostatnio (`wEnemyUsedMove` / `wPlayerUsedMove`), staje się wybranym ruchem
/// i jego dane trafiają do `w…MoveNum`; `false` = „The MIRROR MOVE failed!” (cel nie użył jeszcze ruchu albo użył
/// Mirror Move).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `MirrorMoveCopyMove` (`.next`, `.mirrorMoveFailed`), `MirrorMoveFailedText`,
/// `ReloadMoveData`.
///
/// # Zgodność ze sprzętem
/// `w…UsedMove` zeruje się przy wypuszczeniu Pokémona i przy śnie / zamrożeniu — wtedy Mirror Move zawodzi; numer
/// ruchu trafia do `w…SelectedMove` także przy porażce (jak w oryginale).
///
/// # Errors
/// Soft reset w tekście.
pub(super) async fn mirror_move_copy_move(gb: &mut Gb) -> GameResult<bool> {
    let (used, selected, dest) = if enemy_turn(gb) {
        (W_PLAYER_USED_MOVE, W_ENEMY_SELECTED_MOVE, W_ENEMY_MOVE_NUM)
    } else {
        (W_ENEMY_USED_MOVE, W_PLAYER_SELECTED_MOVE, W_PLAYER_MOVE_NUM)
    };
    let id = gb.r8(used);
    gb.w8(selected, id);
    if id == MIRROR_MOVE || id == 0 {
        print_far(gb, &["_MirrorMoveFailedText"]).await?;
        return Ok(false);
    }
    reload_move_data(gb, id, dest).await;
    Ok(true)
}

/// Metronome: animacja METRONOME, potem losowy ruch 1…`STRUGGLE` − 1 z pominięciem METRONOME jako wybrany ruch
/// z danymi w `w…MoveNum`.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `MetronomePickMove` (`.pickMoveLoop`), `ReloadMoveData`.
///
/// # Zgodność ze sprzętem
/// Może wylosować Mirror Move (wtedy kopiuje ruch celu) — jak w oryginale.
pub(super) async fn metronome_pick_move(gb: &mut Gb) {
    gb.w8(W_ANIMATION_TYPE, 0);
    play_move_animation(gb, METRONOME).await;
    let (dest, selected) = if enemy_turn(gb) {
        (W_ENEMY_MOVE_NUM, W_ENEMY_SELECTED_MOVE)
    } else {
        (W_PLAYER_MOVE_NUM, W_PLAYER_SELECTED_MOVE)
    };
    let id = loop {
        let r = battle_random(gb);
        if r == 0 || r >= STRUGGLE || r == METRONOME {
            continue;
        }
        break r;
    };
    gb.w8(selected, id);
    reload_move_data(gb, id, dest).await;
}

/// Dane ruchu `id` (`Moves`) do `dest`, zwrot PP zużytego przez ruch kopiujący, nazwa ruchu do `wNameBuffer`
/// i `wStringBuffer`.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `ReloadMoveData`; `home/names.asm` → `GetMoveName`; `home/names2.asm` → `GetName`;
/// `home/copy.asm` → `FarCopyData`.
///
/// # Zgodność ze sprzętem
/// VBlank w `AddNTimes`, `GetName` i `CopyToStringBuffer` tylko w testach (wyrocznie `# pc`); w grze bez.
async fn reload_move_data(gb: &mut Gb, id: u8, dest: u16) {
    gb.w8(W_NAMED_OBJECT_INDEX, id);
    let data = gb
        .data
        .pokemon
        .moves
        .get(usize::from(id.wrapping_sub(1)))
        .copied()
        .unwrap_or_default();
    add_n_times_vblank(gb, Some(dest)).await;
    gb.wram.naming_screen_name_length = gb.data.pokemon.moves_bank; // wBuffer
    gb.copy_bytes_to(dest, &data);
    increment_move_pp(gb);
    get_move_name_vblank(gb, id, None).await;
    copy_to_string_buffer_vblank(gb).await;
}

/// `IncrementMovePP`: +1 PP bieżącego ruchu w walce i w drużynie, żeby ruch kopiujący nie zużył 2 PP.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `IncrementMovePP` (`.next`, `.updatePP`).
///
/// # Zgodność ze sprzętem
/// Zwiększa PP w drużynie także po Transform (`DecrementPP` wtedy go nie zmniejsza) i w `wEnemyMon1PP` w dzikiej
/// walce — jak w oryginale.
fn increment_move_pp(gb: &mut Gb) {
    let (battle, party, index, mon) = if enemy_turn(gb) {
        (
            W_ENEMY_MON_PP,
            W_ENEMY_MON1_PP,
            gb.r8(W_ENEMY_MOVE_LIST_INDEX),
            gb.r8(W_ENEMY_MON_PARTY_POS),
        )
    } else {
        (
            W_BATTLE_MON_PP,
            W_PARTY_MON1_PP,
            gb.r8(W_PLAYER_MOVE_LIST_INDEX),
            gb.r8(W_PLAYER_MON_NUMBER),
        )
    };
    let at = battle.wrapping_add(u16::from(index));
    gb.w8(at, gb.r8(at).wrapping_add(1));
    let at = party
        .wrapping_add(u16::from(index))
        .wrapping_add(u16::from(mon).wrapping_mul(PARTYMON_STRUCT_LENGTH));
    gb.w8(at, gb.r8(at).wrapping_add(1));
}
