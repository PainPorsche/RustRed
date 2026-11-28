//! `engine/gfx/sprite_oam.asm`: `PrepareOAMData` — bufor `wShadowOAM` z danych sprite'ów.

use crate::home::clear_sprites::{HIDDEN_Y, hide_sprites};
use crate::hw::{BIT_END_OF_OAM_DATA, BIT_LEDGE_OR_FISHING, BIT_SPRITE_UNDER_GRASS, sprite1, sprite2};
use crate::mem::Gb;

/// Koniec bufora `wShadowOAM` (`LOW(wShadowOAMEnd)`).
const OAM_END: u8 = 0xA0;
/// Wpis 36 (`LOW(wShadowOAMSprite36)`): od niego leżą cień skoku i wędka — nie są czyszczone podczas skoku.
const OAM_SPRITE36: u8 = 0x90;

/// Liczy `wShadowOAM` ze stanu sprite'ów i zwraca flagę C po powrocie (dla `Random_` w VBlank).
///
/// # Źródło asm
/// `engine/gfx/sprite_oam.asm` → `PrepareOAMData` (`.updateEnabled`, `.spriteLoop`, `.usefacing`, `.tileLoop`,
/// `.clear`), `GetSpriteScreenXY`; `home/clear_sprites.asm` → `HideSprites`.
///
/// # Zgodność ze sprzętem
/// - `wUpdateSpritesEnabled`: 1 → bufor liczony, C = 0 (pętla `.clear` kończy się `cp l` przy równości);
///   0 → zapis $FF (od następnej klatki sprite'y wyłączone — cecha oryginału) i `HideSprites`, C = 0;
///   inne → nic, C = 1 (`cp -1` z `a < $FF`).
/// - Każdy sprite z `PICTUREID` ≠ 0: `IMAGEINDEX` $FF = poza ekranem (tylko `GetSpriteScreenXY`); ≥ $A0 = sprite
///   nieruchomy (druga połowa `SpriteFacingAndAnimationTable`); numer grafiki = górna połowa `IMAGEINDEX` × 12
///   kafelków (grafika $B ma 4 kafelki: `$A × 12 + 4`). Atrybuty z bitem `UNDER_GRASS` dostają priorytet trawy.
///   Bajty Y/X: `+16`/`+8` jak w OAM. Bity `UNDER_GRASS`/`FACING_END` zostają w atrybutach (sprzęt je ignoruje).
/// - Reszta bufora: Y = 160; podczas skoku (`BIT_LEDGE_OR_FISHING`) wpisy 36–39 (cień) zostają.
///
/// # Uproszczenia
/// Gdyby sprite'ów było tyle, że bufor przekroczy koniec (w oryginale pętla `.clear` pisałaby dalej po WRAM
/// aż do zawinięcia młodszego bajtu adresu), zapis jest obcinany do bufora.
pub fn prepare_oam_data(gb: &mut Gb) -> bool {
    let a = gb.wram.update_sprites_enabled.wrapping_sub(1); // dec a
    if a != 0 {
        if a != 0xFF {
            return true; // cp -1 / ret nz, a < $FF
        }
        gb.wram.update_sprites_enabled = a; // ld [wUpdateSpritesEnabled], a ($FF)
        hide_sprites(gb);
        return false;
    }
    let mut oam_offset: u8 = 0;
    for n in 0..16_u8 {
        let e = n << 4;
        if gb.wram.spr1(e | sprite1::PICTURE_ID) == 0 {
            continue;
        }
        let image = gb.wram.spr1(e | sprite1::IMAGE_INDEX);
        if image == 0xFF {
            get_sprite_screen_xy(gb, e);
            continue;
        }
        let entry = if image >= 0xA0 {
            (image & 0xF) + 0x10
        } else {
            image & 0xF
        };
        let priority = gb.wram.spr2(e | sprite2::GRASS_PRIORITY) & 0x80;
        let Some(facing) = gb.data.overworld.sprite_facing.get(usize::from(entry)).copied() else {
            continue;
        };
        let (screen_y, screen_x) = get_sprite_screen_xy(gb, e);
        let graphics = (image >> 4) & 0xF;
        let base = if graphics == 0xB {
            0xA * 12 + 4
        } else {
            graphics.wrapping_mul(12)
        };
        for (tile, [dy, dx, attr]) in facing.tiles.into_iter().zip(facing.oam) {
            let mut attributes = attr;
            if attr & (1 << BIT_SPRITE_UNDER_GRASS) != 0 {
                attributes = priority | attr;
            }
            let bytes = [
                screen_y.wrapping_add(0x10).wrapping_add(dy),
                screen_x.wrapping_add(8).wrapping_add(dx),
                base.wrapping_add(tile),
                attributes,
            ];
            let at = usize::from(oam_offset);
            if let Some(slot) = gb.wram.shadow_oam.get_mut(at..at + 4) {
                slot.copy_from_slice(&bytes);
            }
            oam_offset = oam_offset.wrapping_add(4);
            if attributes & (1 << BIT_END_OF_OAM_DATA) != 0 {
                break;
            }
        }
    }
    let end = if gb.wram.movement_flags & (1 << BIT_LEDGE_OR_FISHING) != 0 {
        OAM_SPRITE36
    } else {
        OAM_END
    };
    let mut at = oam_offset;
    while at < end {
        if let Some(y) = gb.wram.shadow_oam.get_mut(usize::from(at)) {
            *y = HIDDEN_Y;
        }
        at = at.wrapping_add(4);
    }
    false
}

/// Pozycja sprite'a na ekranie i pozycja wyrównana do siatki 16 pikseli.
///
/// # Źródło asm
/// `engine/gfx/sprite_oam.asm` → `GetSpriteScreenXY` (`hSpriteScreenY/X`; `YADJUSTED = (Y + 4) & $F0`,
/// `XADJUSTED = X & $F0`).
///
/// # Zgodność ze sprzętem
/// Zwraca (`hSpriteScreenY`, `hSpriteScreenX`) — zmienne tymczasowe HRAM tylko w obrębie `PrepareOAMData`.
fn get_sprite_screen_xy(gb: &mut Gb, offset: u8) -> (u8, u8) {
    let y = gb.wram.spr1(offset | sprite1::Y_PIXELS);
    let x = gb.wram.spr1(offset | sprite1::X_PIXELS);
    gb.wram
        .set_spr1(offset | sprite1::Y_ADJUSTED, y.wrapping_add(4) & 0xF0);
    gb.wram.set_spr1(offset | sprite1::X_ADJUSTED, x & 0xF0);
    (y, x)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{FacingEntry, GameData};
    use crate::hw::{OAM_PRIO, OAM_XFLIP};
    use crate::mem::tests::{test_data, test_gb};
    use std::rc::Rc;

    /// Dane z prawdziwymi wpisami `.StandingDown`/`.NormalOAM` i `.StandingLeft`/`.FlippedOAM`.
    fn data_with_facing() -> GameData {
        let normal = [[0, 0, 0], [0, 8, 0], [8, 0, 2], [8, 8, 3]];
        let flipped = [[0, 8, 0x20], [0, 0, 0x20], [8, 8, 0x22], [8, 0, 0x23]];
        let mut data = test_data();
        data.overworld.sprite_facing = (0..32)
            .map(|i| match i {
                12 => FacingEntry {
                    tiles: [8, 9, 10, 11],
                    oam: flipped,
                },
                _ => FacingEntry {
                    tiles: [0, 1, 2, 3],
                    oam: normal,
                },
            })
            .collect();
        data
    }

    #[test]
    fn flaga_c_i_stan_wupdatespritesenabled() {
        let mut gb = test_gb();
        gb.wram.update_sprites_enabled = 1;
        assert!(!prepare_oam_data(&mut gb));
        assert_eq!(gb.wram.update_sprites_enabled, 1);

        gb.wram.update_sprites_enabled = 0;
        assert!(!prepare_oam_data(&mut gb));
        assert_eq!(gb.wram.update_sprites_enabled, 0xFF);
        assert!(gb.wram.shadow_oam.chunks(4).all(|e| e[0] == HIDDEN_Y));
        // Następna klatka: $FF → dec → $FE, cp -1 → C = 1.
        assert!(prepare_oam_data(&mut gb));
        assert_eq!(gb.wram.update_sprites_enabled, 0xFF);
    }

    #[test]
    fn gracz_w_trawie_patrzacy_w_prawo() {
        let mut gb = test_gb();
        gb.data = Rc::new(data_with_facing());
        gb.wram.update_sprites_enabled = 1;
        gb.wram.set_spr1(sprite1::PICTURE_ID, 1);
        gb.wram.set_spr1(sprite1::IMAGE_INDEX, 0x0C); // w prawo, klatka 0
        gb.wram.set_spr1(sprite1::Y_PIXELS, 0x3C);
        gb.wram.set_spr1(sprite1::X_PIXELS, 0x40);
        gb.wram.set_spr2(sprite2::GRASS_PRIORITY, OAM_PRIO);
        assert!(!prepare_oam_data(&mut gb));
        let oam = &gb.wram.shadow_oam;
        assert_eq!(&oam[0..4], &[0x4C, 0x50, 8, OAM_XFLIP]);
        assert_eq!(&oam[8..12], &[0x54, 0x50, 10, OAM_PRIO | 0x22]);
        assert_eq!(oam[16], HIDDEN_Y);
        assert_eq!(gb.wram.spr1(sprite1::Y_ADJUSTED), 0x40);
    }
}
