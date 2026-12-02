//! `engine/events/poison.asm` — trucizna poza walką (ETAP R12).

use crate::engine::battle::effects::print_far;
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound};
use crate::home::delay::delay_frames;
use crate::home::text_script::display_text_id;
use crate::home::window::enable_auto_text_box_drawing;
use crate::hw::{BIT_BATTLE_OVER_OR_BLACKOUT, BIT_SCRIPTED_MOVEMENT_STATE};
use crate::mem::Gb;
use crate::ram::{W_DAY_CARE_IN_USE, W_DAY_CARE_MON_EXP, W_OUT_OF_BATTLE_BLACKOUT, W_POKEDEX_NUM};

/// `TEXT_MON_FAINTED` (`hTextID`).
pub const TEXT_MON_FAINTED: u8 = 0xD0;
/// `TEXT_BLACKED_OUT` (`hTextID`).
pub const TEXT_BLACKED_OUT: u8 = 0xD1;
/// `PARTYMON_STRUCT_LENGTH`.
const PARTYMON_STRUCT_LENGTH: usize = 44;
/// `NAME_LENGTH`.
const NAME_LENGTH: usize = 11;
/// `PSN`.
const PSN: u8 = 3;

/// Co 4 kroki zatrute Pokémony drużyny tracą 1 HP (mignięcie palety i `SFX_POISONED`); omdlały — „… fainted!”,
/// cała drużyna omdlała — „… blacked out!” i `wOutOfBattleBlackout = $FF` (dalej `HandleBlackOut`).
///
/// # Źródło asm
/// `engine/events/poison.asm` → `ApplyOutOfBattlePoisonDamage` (`.applyDamageLoop`, `.noBorrow`, `.nextMon`,
/// `.nextMon2`, `.applyDamageLoopDone`, `.countPoisonedLoop`, `.skipPoisonEffectAndSound`, `.noBlackOut`, `.done`);
/// `engine/overworld/daycare_exp.asm` → `IncrementDayCareMonExp`; `engine/gfx/screen_effects.asm` →
/// `ChangeBGPalColor0_4Frames`; `home/pokemon.asm` → `GetPartyMonName`; `engine/battle/core.asm` →
/// `AnyPartyAlive`.
///
/// # Zgodność ze sprzętem
/// Gdy HP spada z $x00 (pożyczka z górnego bajtu), omdlenie nie jest sprawdzane — nie może wtedy nastąpić.
///
/// # Uproszczenia
/// `SFX_POISONED` tylko jako czas (`home::audio`).
///
/// # Errors
/// Soft reset w tekstach.
pub async fn apply_out_of_battle_poison_damage(gb: &mut Gb) -> GameResult {
    let blackout = poison_damage(gb).await?;
    gb.w8(W_OUT_OF_BATTLE_BLACKOUT, if blackout { 0xFF } else { 0 });
    Ok(())
}

/// Treść [`apply_out_of_battle_poison_damage`]; `true` = porażka.
async fn poison_damage(gb: &mut Gb) -> GameResult<bool> {
    if gb.wram.status_flags5 & (1 << BIT_SCRIPTED_MOVEMENT_STATE) != 0 || gb.wram.party_count == 0 {
        return Ok(false);
    }
    increment_day_care_mon_exp(gb);
    if gb.wram.step_counter & 3 != 0 {
        return Ok(false);
    }
    let mut which = 0_u8;
    loop {
        let base = usize::from(which) * PARTYMON_STRUCT_LENGTH;
        let status = gb.wram.party_mons.get(base + 4).copied().unwrap_or(0);
        let hp = u16::from_be_bytes([
            gb.wram.party_mons.get(base + 1).copied().unwrap_or(0),
            gb.wram.party_mons.get(base + 2).copied().unwrap_or(0),
        ]);
        if status & (1 << PSN) != 0 && hp != 0 {
            let borrow = hp.to_be_bytes()[1] == 0;
            let new = hp.wrapping_sub(1);
            set_party_byte(gb, base + 1, new.to_be_bytes()[0]);
            set_party_byte(gb, base + 2, new.to_be_bytes()[1]);
            if !borrow && new == 0 {
                set_party_byte(gb, base + 4, 0);
                let species = gb
                    .wram
                    .party_species
                    .get(usize::from(which))
                    .copied()
                    .unwrap_or(0);
                gb.w8(W_POKEDEX_NUM, species);
                gb.wram.which_pokemon = which;
                get_party_mon_name(gb, which);
                gb.wram.joy_ignore = 0;
                enable_auto_text_box_drawing(gb);
                gb.hram.text_id = TEXT_MON_FAINTED;
                display_text_id(gb).await?;
            }
        }
        let next = gb
            .wram
            .party_species
            .get(usize::from(which) + 1)
            .copied()
            .unwrap_or(0xFF);
        if next == 0xFF {
            break;
        }
        which = which.wrapping_add(1);
        gb.wram.which_pokemon = which;
    }
    let poisoned = (0..usize::from(gb.wram.party_count)).fold(0, |acc, i| {
        acc | gb
            .wram
            .party_mons
            .get(i * PARTYMON_STRUCT_LENGTH + 4)
            .copied()
            .unwrap_or(0)
            & (1 << PSN)
    });
    if poisoned != 0 {
        change_bg_pal_color0_4_frames(gb, 2).await;
        play_sound(gb, Sfx::Poisoned);
    }
    if crate::engine::battle::core::any_party_alive(gb) {
        return Ok(false);
    }
    enable_auto_text_box_drawing(gb);
    gb.hram.text_id = TEXT_BLACKED_OUT;
    display_text_id(gb).await?;
    gb.wram.status_flags4 |= 1 << BIT_BATTLE_OVER_OR_BLACKOUT;
    Ok(true)
}

/// Zapis bajtu struktury drużyny (`wPartyMons`) — poza tablicą bez zmian.
fn set_party_byte(gb: &mut Gb, index: usize, value: u8) {
    if let Some(slot) = gb.wram.party_mons.get_mut(index) {
        *slot = value;
    }
}

/// `GetPartyMonName`: przezwisko Pokémona `which` z `wPartyMonNicks` do `wNameBuffer` (`NAME_LENGTH` bajtów).
fn get_party_mon_name(gb: &mut Gb, which: u8) {
    let start = usize::from(which) * NAME_LENGTH;
    let bytes: Vec<u8> = (start..start + NAME_LENGTH)
        .map(|i| gb.wram.party_mon_nicks.get(i).copied().unwrap_or(0))
        .collect();
    gb.copy_bytes_to(crate::ram::W_NAME_BUFFER, &bytes);
}

/// `IncrementDayCareMonExp`: +1 do doświadczenia Pokémona w żłobku (3 bajty), najstarszy bajt najwyżej $50.
fn increment_day_care_mon_exp(gb: &mut Gb) {
    if gb.r8(W_DAY_CARE_IN_USE) == 0 {
        return;
    }
    for at in [W_DAY_CARE_MON_EXP + 2, W_DAY_CARE_MON_EXP + 1] {
        let value = gb.r8(at).wrapping_add(1);
        gb.w8(at, value);
        if value != 0 {
            return;
        }
    }
    let value = gb.r8(W_DAY_CARE_MON_EXP).wrapping_add(1);
    gb.w8(W_DAY_CARE_MON_EXP, value.min(0x50));
}

/// `ChangeBGPalColor0_4Frames`: kolor 0 tła (`rBGP` | `b`) na 4 klatki, potem z powrotem biały.
///
/// # Źródło asm
/// `engine/gfx/screen_effects.asm` → `ChangeBGPalColor0_4Frames`.
async fn change_bg_pal_color0_4_frames(gb: &mut Gb, b: u8) {
    gb.io.bgp |= b;
    delay_frames(gb, 4).await;
    gb.io.bgp &= 0b1111_1100;
}

/// Tekst `TEXT_MON_FAINTED` / `TEXT_BLACKED_OUT` z `DisplayTextID`; `None` dla innych numerów.
///
/// # Źródło asm
/// `home/text_script.asm` → `DisplayPokemonFaintedText` (`AfterDisplayingTextID`), `DisplayPlayerBlackedOutText`
/// (`res BIT_ALWAYS_ON_BIKE`, `HoldTextDisplayOpen`).
///
/// # Errors
/// Soft reset w tekście.
pub async fn display_predef_text(gb: &mut Gb, text_id: u8) -> Option<GameResult> {
    match text_id {
        TEXT_MON_FAINTED => Some(
            async {
                print_far(gb, &["_PokemonFaintedText"]).await?;
                crate::home::text_script::after_displaying_text_id(gb).await
            }
            .await,
        ),
        TEXT_BLACKED_OUT => Some(
            async {
                print_far(gb, &["_PlayerBlackedOutText"]).await?;
                gb.wram.status_flags6 &= !(1 << crate::engine::battle::consts::BIT_ALWAYS_ON_BIKE);
                crate::home::text_script::hold_text_display_open(gb).await
            }
            .await,
        ),
        _ => None,
    }
}
