//! `home/trainers2.asm`: dane trenera do walki — nazwa, obrazek, podstawa nagrody (ETAP R24).

use crate::engine::battle::get_trainer_name::get_trainer_name_;
use crate::mem::Gb;
use crate::ram::{W_TRAINER_BASE_MONEY, W_TRAINER_CLASS, W_TRAINER_PIC_POINTER};

/// Nazwa trenera, wskaźnik obrazka i podstawa nagrody klasy `wTrainerClass`.
///
/// # Źródło asm
/// `home/trainers2.asm` → `GetTrainerInformation`, `GetTrainerName` (`TrainerPicAndMoneyPointers`: 2 bajty
/// wskaźnika do `wTrainerPicPointer`, 2 starsze bajty `bcd3` do `wTrainerBaseMoney`).
///
/// # Uproszczenia
/// `wTrainerPicPointer` zawiera numer klasy zamiast adresu obrazka w ROM-ie (port nie ma ROM-u; obrazek wybiera
/// [`crate::engine::battle::core::load_trainer_pic`]); walka przez kabel nie istnieje.
pub fn get_trainer_information(gb: &mut Gb) {
    get_trainer_name_(gb);
    let class = gb.r8(W_TRAINER_CLASS);
    gb.w8(W_TRAINER_PIC_POINTER, class);
    gb.w8(W_TRAINER_PIC_POINTER + 1, 0);
    let money = gb
        .data
        .battle
        .trainers
        .base_money
        .get(usize::from(class.wrapping_sub(1)))
        .copied()
        .unwrap_or_default();
    gb.w8(W_TRAINER_BASE_MONEY, money[0]);
    gb.w8(W_TRAINER_BASE_MONEY + 1, money[1]);
}
