//! `home/trainers.asm`: teksty końca walki z trenerem (ETAP R24; widzenie trenerów i rozmowa — ETAP R25).

use crate::exec::GameResult;
use crate::home::text::{Src, print_text};
use crate::mem::Gb;
use crate::ram::{
    W_BATTLE_RESULT, W_END_BATTLE_LOSE_TEXT_POINTER, W_END_BATTLE_TEXT_ROM_BANK,
    W_END_BATTLE_WIN_TEXT_POINTER,
};

/// `wStatusFlags3`, bit `BIT_TALKED_TO_TRAINER`.
pub const BIT_TALKED_TO_TRAINER: u8 = 6;
/// `wStatusFlags3`, bit `BIT_PRINT_END_BATTLE_TEXT`.
pub const BIT_PRINT_END_BATTLE_TEXT: u8 = 7;

/// Zapamiętuje teksty po zwycięstwie i po porażce (`hl`, `de`) do `wEndBattleWinTextPointer` /
/// `wEndBattleLoseTextPointer` (bajt starszy pierwszy).
///
/// # Źródło asm
/// `home/trainers.asm` → `SaveEndBattleTextPointers`.
///
/// # Uproszczenia
/// Zamiast adresów w ROM-ie port zapisuje numery tekstów (`text_far`) etykiet `win` i `lose`, a bank = 0.
pub fn save_end_battle_text_pointers(gb: &mut Gb, win: &str, lose: &str) {
    gb.w8(W_END_BATTLE_TEXT_ROM_BANK, 0);
    for (at, label) in [
        (W_END_BATTLE_WIN_TEXT_POINTER, win),
        (W_END_BATTLE_LOSE_TEXT_POINTER, lose),
    ] {
        let index = gb.data.text.index(label).unwrap_or(0);
        gb.w16be(at, index);
    }
}

/// Numer tekstu po walce: po zwycięstwie (`wBattleResult` = 0) albo po porażce.
///
/// # Źródło asm
/// `home/trainers.asm` → `GetSavedEndBattleTextPointer`.
#[must_use]
pub fn get_saved_end_battle_text_pointer(gb: &Gb) -> u16 {
    if gb.r8(W_BATTLE_RESULT) == 0 {
        gb.r16be(W_END_BATTLE_WIN_TEXT_POINTER)
    } else {
        gb.r16be(W_END_BATTLE_LOSE_TEXT_POINTER)
    }
}

/// Tekst trenera po walce („NAZWA: …”), gdy ustawiony jest `BIT_PRINT_END_BATTLE_TEXT` (bit kasowany).
///
/// # Źródło asm
/// `home/trainers.asm` → `PrintEndBattleText`, `TrainerEndBattleText` (`_TrainerNameText`, tekst
/// z [`get_saved_end_battle_text_pointer`]); `SaveTrainerName`, `SetEnemyTrainerToStayAndFaceAnyDirection`,
/// `WaitForSoundToFinish`.
///
/// # Errors
/// Soft reset w tekście.
pub async fn print_end_battle_text(gb: &mut Gb) -> GameResult {
    let flags = gb.wram.status_flags3;
    gb.wram.status_flags3 &= !(1 << BIT_PRINT_END_BATTLE_TEXT);
    if flags & (1 << BIT_PRINT_END_BATTLE_TEXT) == 0 {
        return Ok(());
    }
    crate::engine::battle::save_trainer_name::save_trainer_name(gb);
    let name = gb.data.text.index("_TrainerNameText").unwrap_or(0).to_le_bytes();
    let text = get_saved_end_battle_text_pointer(gb).to_le_bytes();
    let bytes = vec![
        0x17,
        name[0],
        name[1],
        0x00,
        0x17,
        text[0],
        text[1],
        0x00,
        crate::hw::ch::TERMINATOR,
    ];
    print_text(gb, Src::Bytes(std::rc::Rc::from(bytes), 0)).await?;
    crate::engine::overworld::auto_movement::set_enemy_trainer_to_stay_and_face_any_direction(gb);
    crate::home::audio::wait_for_sound_to_finish(gb).await;
    Ok(())
}
