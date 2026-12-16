//! `engine/overworld/healing_machine.asm`: maszyna lecząca w Centrum Pokémon (ETAP R37).

use crate::home::audio::{Sfx, fade_out_music, play_sound};
use crate::home::copy2::copy_video_data;
use crate::home::delay::delay_frames;
use crate::home::update_sprites::{oracle, update_sprites_split};
use crate::home::vblank::vblank_interrupt;
use crate::mem::Gb;
use crate::scripts::reds_house_1f::MUSIC_PKMN_HEALED_FRAMES;

/// Kafelek `vChars0` ekranu maszyny.
const HEAL_MACHINE_TILE: u16 = 0x7C;
/// Pierwszy wpis OAM maszyny (`wShadowOAMSprite33`).
const FIRST_SPRITE: usize = 33;
/// Paleta sprite'ów maszyny (`rOBP1`).
const HEAL_MACHINE_OBP1: u8 = 0xE0;
/// Wartość `xor` migania maszyny.
const FLASH: u8 = 0x28;

/// Animacja leczenia: muzyka cichnie, Poké Balle drużyny pojawiają się w maszynie co 30 klatek, maszyna miga przy
/// melodii leczenia.
///
/// # Źródło asm
/// `engine/overworld/healing_machine.asm` → `AnimateHealingMachine` (`.waitLoop`, `.partyLoop`, `.next`,
/// `.waitLoop2`), `FlashSprite8Times`, `CopyHealingMachineOAM`.
///
/// # Zgodność ze sprzętem
/// Kopiowane są 3 kafelki zamiast 2 (błąd oryginału). Sprite'y maszyny zajmują wpisy OAM 33–39;
/// `wUpdateSpritesEnabled = $FF` zatrzymuje `PrepareOAMData`. Pusta drużyna (`wPartyCount` = 0) w oryginale dałaby 256
/// obrotów pętli — port rysuje najwyżej 6 kul, czas jest ten sam.
///
/// # Uproszczenia
/// Muzyka nie gra: czas wyciszania i melodii z pomiarów ([`fade_out_music`], [`MUSIC_PKMN_HEALED_FRAMES`]), w testach
/// z wyroczni `# pc`.
pub async fn animate_healing_machine(gb: &mut Gb) {
    let data = gb.data.clone();
    copy_video_data(gb, HEAL_MACHINE_TILE, &data.overworld.heal_machine_tiles).await;
    let saved_update = gb.wram.update_sprites_enabled;
    gb.wram.update_sprites_enabled = 0xFF;
    let saved_obp1 = gb.io.obp1;
    gb.io.obp1 = HEAL_MACHINE_OBP1;
    copy_healing_machine_oam(gb, 0);
    fade_out_music(gb, 4, "AnimateHealingMachine.waitLoop").await;
    let mut left = gb.wram.party_count;
    let mut ball = 0_usize;
    loop {
        ball = ball.saturating_add(1);
        copy_healing_machine_oam(gb, ball);
        play_sound(gb, Sfx::HealingMachine);
        delay_frames(gb, 30).await;
        left = left.wrapping_sub(1);
        if left == 0 {
            break;
        }
    }
    let end = gb.frame.saturating_add(MUSIC_PKMN_HEALED_FRAMES);
    for _ in 0..8 {
        gb.io.obp1 ^= FLASH;
        delay_frames(gb, 10).await;
    }
    if gb.vblank_labels.is_some() {
        while oracle(gb).is_some_and(|(label, ..)| label == "AnimateHealingMachine.waitLoop2") {
            vblank_interrupt(gb).await;
        }
    } else {
        while gb.frame < end {
            vblank_interrupt(gb).await;
        }
    }
    delay_frames(gb, 32).await;
    gb.io.obp1 = saved_obp1;
    gb.wram.update_sprites_enabled = saved_update;
    update_sprites_split(gb).await;
}

/// Wpis `entry` z `PokeCenterOAMData` do kolejnego miejsca `wShadowOAM` (wpisy poza tabelą nic nie rysują).
fn copy_healing_machine_oam(gb: &mut Gb, entry: usize) {
    let Some(bytes) = gb.data.overworld.heal_machine_oam.get(entry).copied() else {
        return;
    };
    let at = (FIRST_SPRITE + entry) * 4;
    if let Some(slot) = gb.wram.shadow_oam.get_mut(at..at + 4) {
        slot.copy_from_slice(&bytes);
    }
}
