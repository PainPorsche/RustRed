//! `engine/gfx/mon_icons.asm`: ikony drużyny — grafika i animacja (ETAP R7b: ekran wpisywania imienia).

use crate::home::copy2::copy_video_data;
use crate::home::vblank::delay_frame;
use crate::hw::{ICON_BALL, ICON_HELIX, ICONOFFSET, PARTY_LENGTH};
use crate::mem::Gb;

/// Kopiuje grafiki ikon drużyny do `vSprites` w VBlank (28 kopii z `MonPartySpritePointers`).
///
/// # Źródło asm
/// `engine/gfx/mon_icons.asm` → `LoadMonPartySpriteGfx`, `LoadAnimSpriteGfx` (`CopyVideoData` dla każdego wpisu
/// `mon_icon_header`).
///
/// # Zgodność ze sprzętem
/// Każda kopia trwa co najmniej klatkę (`CopyVideoData` czeka na VBlank), razem 28 klatek.
///
/// # Uproszczenia
/// Brak.
pub async fn load_mon_party_sprite_gfx(gb: &mut Gb) {
    let copies = gb.data.oak_speech.party_icon_copies.clone();
    for (dest, tiles) in &copies {
        copy_video_data(gb, *dest, tiles).await;
    }
}

/// Animacja ikony drużyny z prędkością jak przy żółtym pasku HP (ekran wpisywania imienia) i jedna klatka.
///
/// # Źródło asm
/// `engine/gfx/mon_icons.asm` → `AnimatePartyMon_ForceSpeed1` (`wCurrentMenuItem = 0`, prędkość 1),
/// `GetAnimationSpeed` (`PartyMonSpeeds` + `wOnSGB xor 1` = c, 2c = okres): licznik `wAnimCounter` = 0 →
/// `.resetSprites` (kopia `wMonPartySpritesSavedOAM` do `wShadowOAM`), = c → `.animateSprite` (druga klatka ikony:
/// `+ICONOFFSET` do numerów kafelków, a dla `ICON_BALL`/`ICON_HELIX` +1 do Y), potem `.incTimer` i `DelayFrame`.
///
/// # Zgodność ze sprzętem
/// Wywołujący zapisuje i przywraca `wCurrentMenuItem`; w VBlank tej klatki jest ono równe 0.
///
/// # Uproszczenia
/// Brak.
pub async fn animate_party_mon_force_speed1(gb: &mut Gb) {
    gb.wram.current_menu_item = 0;
    let speed = gb.data.oak_speech.party_mon_speeds.get(1).copied().unwrap_or(0);
    let c = (gb.wram.on_sgb ^ 1).wrapping_add(speed);
    let b = c.wrapping_add(c);
    let mut counter = gb.wram.anim_counter;
    if counter == 0 {
        // `.resetSprites`: 4 bloki OAM na każdego z `PARTY_LENGTH` Pokémonów.
        let len = 16 * usize::from(PARTY_LENGTH);
        let saved = gb.wram.npc_movement_directions; // wMonPartySpritesSavedOAM — ta sama pamięć
        if let (Some(dst), Some(src)) = (gb.wram.shadow_oam.get_mut(..len), saved.get(..len)) {
            dst.copy_from_slice(src);
        }
    } else if counter == c {
        // `.animateSprite` dla ikony `wCurrentMenuItem` (= 0): 4 wpisy OAM od wpisu 0.
        let base = usize::from(gb.wram.current_menu_item) * 16;
        let tile = gb.wram.shadow_oam.get(base + 2).copied().unwrap_or(0);
        let (field, step) = if tile == ICON_BALL << 2 || tile == ICON_HELIX << 2 {
            (0, 1) // Y
        } else {
            (2, ICONOFFSET) // numer kafelka
        };
        for entry in 0..4 {
            if let Some(byte) = gb.wram.shadow_oam.get_mut(base + entry * 4 + field) {
                *byte = byte.wrapping_add(step);
            }
        }
    }
    // `.incTimer`
    counter = counter.wrapping_add(1);
    if counter == b {
        counter = 0;
    }
    gb.wram.anim_counter = counter;
    delay_frame(gb).await;
}
