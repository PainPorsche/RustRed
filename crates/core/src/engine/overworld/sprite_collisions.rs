//! `engine/overworld/sprite_collisions.asm`: pętla `_UpdateSprites` i `DetectCollisionBetweenSprites`.

use crate::engine::overworld::movement::update_player_sprite;
use crate::engine::overworld::npc_movement::update_non_player_sprite;
use crate::hw::{sprite1, sprite2};
use crate::mem::Gb;

/// Przechodzi po 16 sprite'ach i aktualizuje te, które mają grafikę (`SPRITESTATEDATA2_IMAGEBASEOFFSET` ≠ 0).
///
/// # Źródło asm
/// `engine/overworld/sprite_collisions.asm` → `_UpdateSprites` (`hCurrentSpriteOffset = $10 × n`; 1 = gracz →
/// `UpdatePlayerSprite`, inne → `UpdateNonPlayerSprite`).
///
/// # Zgodność ze sprzętem
/// Kolejność sprite'ów i `hCurrentSpriteOffset` jak w asm.
///
/// # Uproszczenia
/// Jak w [`update_non_player_sprite`] (ruch skryptowy — R8).
pub fn update_sprites_(gb: &mut Gb) {
    for n in 0..16_u8 {
        update_sprite(gb, n);
    }
}

/// Jeden obrót pętli `_UpdateSprites` dla sprite'a `n` (0 = gracz).
pub fn update_sprite(gb: &mut Gb, n: u8) {
    let offset = n << 4;
    let base = gb.wram.spr2(offset | sprite2::IMAGE_BASE_OFFSET);
    gb.hram.current_sprite_offset = offset;
    match base {
        0 => {}
        1 => update_player_sprite(gb),
        _ => update_non_player_sprite(gb, base),
    }
}

/// Wartości z delty ruchu: (`b`, `c`) = (0, 0) dla 0, ($FF, 9) dla −1, (0, 7) dla innych.
///
/// # Źródło asm
/// `engine/overworld/sprite_collisions.asm` → `SetSpriteCollisionValues`.
fn set_sprite_collision_values(a: u8) -> (u8, u8) {
    match a {
        0 => (0, 0),
        0xFF => (0xFF, 9),
        _ => (0, 7),
    }
}

/// Wyrównana pozycja (`(piksele + przesunięcie + b) & $F0 | c`) używana w porównaniach odległości.
fn adjusted(pixels: u8, add: u8, b: u8, c: u8) -> u8 {
    (pixels.wrapping_add(add).wrapping_add(b) & 0xF0) | c
}

/// `sub [hl]` + wartość bezwzględna: (odległość, flaga C z odejmowania).
fn distance(a: u8, b: u8) -> (u8, bool) {
    let (diff, carry) = a.overflowing_sub(b);
    (if carry { diff.wrapping_neg() } else { diff }, carry)
}

/// `push af / rl c / pop af / ccf / rl c`: dopisuje do `c` dwa bity z flagi C (C, potem !C).
fn rotate_carry(c: u8, carry: bool) -> u8 {
    let c = (c << 1) | u8::from(carry);
    (c << 1) | u8::from(!carry)
}

/// Sprawdza zderzenia bieżącego sprite'a (`hCurrentSpriteOffset`) z pozostałymi i zapisuje kierunki zderzeń.
///
/// # Źródło asm
/// `engine/overworld/sprite_collisions.asm` → `DetectCollisionBetweenSprites` (z `SetSpriteCollisionValues`
/// i `SpriteCollisionBitTable`).
///
/// # Zgodność ze sprzętem
/// Odtworzone krok po kroku z rejestrami: wyrównane Y/X (`+4`/`+0`, `± 7`), odległości z progami 7/9, bity
/// kierunku w `SPRITESTATEDATA1_COLLISIONDATA` (0–1 oś X, 2–3 oś Y), bity numeru sprite'a w `$0E/$0F`
/// (`bigdw 1 << n`). Pole `$0D` jest zerowane jak w oryginale.
///
/// # Uproszczenia
/// Brak.
// Nazwy jednoliterowe to rejestry z asm (`b`, `c`, `e`, `i`/`j` z komentarzy pokered) — ułatwiają porównanie.
#[allow(clippy::many_single_char_names, clippy::verbose_bit_mask)]
pub fn detect_collision_between_sprites(gb: &mut Gb) {
    let i = gb.hram.current_sprite_offset;
    let w = &mut gb.wram;
    if w.spr1(i | sprite1::PICTURE_ID) == 0 {
        return;
    }
    let (b, c) = set_sprite_collision_values(w.spr1(i | sprite1::Y_STEP_VECTOR));
    let temp_y = adjusted(w.spr1(i | sprite1::Y_PIXELS), 4, b, c);
    let (b, c) = set_sprite_collision_values(w.spr1(i | sprite1::X_STEP_VECTOR));
    let temp_x = adjusted(w.spr1(i | sprite1::X_PIXELS), 0, b, c);
    w.set_spr1(i | sprite1::UNKNOWN_0D, 0);
    w.set_spr1(i | sprite1::COLLISION_DATA, 0);
    w.set_spr1(i | sprite1::X_ADJUSTED, temp_x);
    w.set_spr1(i | sprite1::Y_ADJUSTED, temp_y);
    for j in 0..16_u8 {
        let e = j << 4;
        if e == i || w.spr1(e | sprite1::PICTURE_ID) == 0 || w.spr1(e | sprite1::IMAGE_INDEX) == 0xFF {
            continue;
        }
        // oś Y
        let (b, c) = set_sprite_collision_values(w.spr1(e | sprite1::Y_STEP_VECTOR));
        let j_y = adjusted(w.spr1(e | sprite1::Y_PIXELS), 4, b, c);
        let (dist_y, carry) = distance(j_y, w.spr1(i | sprite1::Y_ADJUSTED));
        let mut c = rotate_carry(c, carry);
        let b_y = if w.spr1(i | sprite1::Y_ADJUSTED) & 0xF == 0 {
            7
        } else {
            9
        };
        let (adj, below) = dist_y.overflowing_sub(b_y);
        if !below {
            let b_j = if w.spr1(e | sprite1::Y_STEP_VECTOR) == 0 {
                7
            } else {
                9
            };
            let (rest, under) = adj.overflowing_sub(b_j);
            if rest != 0 && !under {
                continue;
            }
        }
        // oś X (push bc / pop bc: c z osi Y zostaje)
        let (bx, cx) = set_sprite_collision_values(w.spr1(e | sprite1::X_STEP_VECTOR));
        let j_x = adjusted(w.spr1(e | sprite1::X_PIXELS), 0, bx, cx);
        let (dist_x, carry) = distance(j_x, w.spr1(i | sprite1::X_ADJUSTED));
        c = rotate_carry(c, carry);
        let b_x = if w.spr1(i | sprite1::X_ADJUSTED) & 0xF == 0 {
            7
        } else {
            9
        };
        let (adj, below) = dist_x.overflowing_sub(b_x);
        if !below {
            let b_j = if w.spr1(e | sprite1::X_STEP_VECTOR) == 0 {
                7
            } else {
                9
            };
            let (rest, under) = adj.overflowing_sub(b_j);
            if rest != 0 && !under {
                continue;
            }
        }
        // .collision: oś wybrana z porównania progów 7/9
        let mask = if b_y < b_x { 0b0011 } else { 0b1100 };
        let data = (c & mask) | w.spr1(i | sprite1::COLLISION_DATA);
        w.set_spr1(i | sprite1::COLLISION_DATA, data);
        let [hi, lo] = (1_u16 << j).to_be_bytes();
        let f0e = w.spr1(i | 0x0E) | hi;
        w.set_spr1(i | 0x0E, f0e);
        let f0f = w.spr1(i | 0x0F) | lo;
        w.set_spr1(i | 0x0F, f0f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::tests::test_gb;

    #[test]
    fn wartosci_z_delty() {
        assert_eq!(set_sprite_collision_values(0), (0, 0));
        assert_eq!(set_sprite_collision_values(0xFF), (0xFF, 9));
        assert_eq!(set_sprite_collision_values(1), (0, 7));
    }

    #[test]
    fn gracz_bez_npc_ma_wyrownane_pozycje_i_brak_zderzen() {
        let mut gb = test_gb();
        let w = &mut gb.wram;
        w.set_spr1(sprite1::PICTURE_ID, 1);
        w.set_spr1(sprite1::Y_PIXELS, 0x3C);
        w.set_spr1(sprite1::X_PIXELS, 0x40);
        w.set_spr1(sprite1::COLLISION_DATA, 0xFF);
        detect_collision_between_sprites(&mut gb);
        assert_eq!(gb.wram.spr1(sprite1::Y_ADJUSTED), 0x40);
        assert_eq!(gb.wram.spr1(sprite1::X_ADJUSTED), 0x40);
        assert_eq!(gb.wram.spr1(sprite1::COLLISION_DATA), 0);
    }

    #[test]
    fn npc_tuz_pod_graczem_to_zderzenie_w_osi_y() {
        let mut gb = test_gb();
        let w = &mut gb.wram;
        w.set_spr1(sprite1::PICTURE_ID, 1);
        w.set_spr1(sprite1::Y_PIXELS, 0x3C);
        w.set_spr1(sprite1::X_PIXELS, 0x40);
        w.set_spr1(sprite1::Y_STEP_VECTOR, 1); // gracz idzie w dół
        w.set_spr1(0x10 | sprite1::PICTURE_ID, 5);
        w.set_spr1(0x10 | sprite1::Y_PIXELS, 0x4C); // NPC pole niżej
        w.set_spr1(0x10 | sprite1::X_PIXELS, 0x40);
        detect_collision_between_sprites(&mut gb);
        let data = gb.wram.spr1(sprite1::COLLISION_DATA);
        assert_ne!(data & 0b1100, 0, "{data:08b}");
        assert_eq!(gb.wram.spr1(0x0F), 0b10); // sprite 1
    }
}
