//! `home/update_sprites.asm`: `UpdateSprites`.

use crate::engine::overworld::sprite_collisions::update_sprites_;
use crate::mem::Gb;

/// Aktualizuje sprite'y, jeśli są włączone (`wUpdateSpritesEnabled == 1`).
///
/// # Źródło asm
/// `home/update_sprites.asm` → `UpdateSprites` (`dec a` / `ret nz` / `homecall _UpdateSprites`).
///
/// # Zgodność ze sprzętem
/// Bez klatek; wywołuje [`update_sprites_`].
///
/// # Uproszczenia
/// Brak.
pub fn update_sprites(gb: &mut Gb) {
    if gb.wram.update_sprites_enabled == 1 {
        update_sprites_(gb);
    }
}
