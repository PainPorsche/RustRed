//! `engine/battle/save_trainer_name.asm`: nazwa trenera do tekstu po walce (ETAP R24).

use crate::mem::Gb;
use crate::ram::{W_NAME_BUFFER, W_TRAINER_CLASS, W_TRAINER_NAME};

/// Kopiuje nazwę trenera do `wNameBuffer` (do `@` włącznie): krótka nazwa klasy albo `wTrainerName`.
///
/// # Źródło asm
/// `engine/battle/save_trainer_name.asm` → `SaveTrainerName` (`TrainerNamePointers` z
/// `data/trainers/name_pointers.asm`, `.CopyCharacter`).
pub fn save_trainer_name(gb: &mut Gb) {
    let class = gb.r8(W_TRAINER_CLASS);
    let entry = gb
        .data
        .battle
        .trainers
        .defeat_names
        .get(usize::from(class.wrapping_sub(1)))
        .cloned()
        .flatten();
    let bytes: Vec<u8> = if let Some(name) = entry {
        let mut bytes = gb.data.text.encode(&name).unwrap_or_default();
        bytes.push(crate::hw::ch::TERMINATOR);
        bytes
    } else {
        let mut bytes = Vec::new();
        for i in 0..256_u16 {
            let b = gb.r8(W_TRAINER_NAME.wrapping_add(i));
            bytes.push(b);
            if b == crate::hw::ch::TERMINATOR {
                break;
            }
        }
        bytes
    };
    gb.copy_bytes_to(W_NAME_BUFFER, &bytes);
}
