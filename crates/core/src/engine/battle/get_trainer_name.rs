//! `engine/battle/get_trainer_name.asm`: nazwa trenera do `wTrainerName` (ETAP R24).

use crate::mem::Gb;
use crate::ram::{W_NAME_BUFFER, W_TRAINER_CLASS, W_TRAINER_NAME};

/// `TRAINER_NAME_LENGTH`.
pub const TRAINER_NAME_LENGTH: u16 = 13;
/// Klasa `RIVAL1`.
pub const RIVAL1: u8 = 0x19;
/// Klasa `RIVAL2`.
pub const RIVAL2: u8 = 0x2A;
/// Klasa `RIVAL3`.
pub const RIVAL3: u8 = 0x2B;

/// Kopiuje nazwę trenera `wTrainerClass` do `wTrainerName`: imię rywala albo nazwę klasy z `TrainerNames`.
///
/// # Źródło asm
/// `engine/battle/get_trainer_name.asm` → `GetTrainerName_` (`wRivalName` dla `RIVAL1`–`RIVAL3`, inaczej `GetName`
/// z `TRAINER_NAME` do `wNameBuffer`; `CopyData` `TRAINER_NAME_LENGTH` bajtów).
///
/// # Uproszczenia
/// Walka przez kabel (`wLinkEnemyTrainerName`) nie istnieje; `GetName` bez zmiennych `wNameListIndex`,
/// `wNameListType`, `wPredefBank`.
pub fn get_trainer_name_(gb: &mut Gb) {
    let class = gb.r8(W_TRAINER_CLASS);
    let source = if matches!(class, RIVAL1 | RIVAL2 | RIVAL3) {
        Gb::address_of("wRivalName").unwrap_or(0xD34A)
    } else {
        let name = gb
            .data
            .battle
            .trainers
            .names
            .get(usize::from(class.wrapping_sub(1)))
            .and_then(|n| gb.data.text.encode(n))
            .unwrap_or_default();
        gb.copy_bytes_to(W_NAME_BUFFER, &name);
        gb.w8(
            W_NAME_BUFFER.wrapping_add(u16::try_from(name.len()).unwrap_or(0)),
            crate::hw::ch::TERMINATOR,
        );
        W_NAME_BUFFER
    };
    gb.copy_mem(source, W_TRAINER_NAME, TRAINER_NAME_LENGTH);
}
