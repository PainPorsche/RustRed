//! `engine/menus/display_text_id_init.asm`: przygotowanie okna tekstu i menu START.

use crate::home::copy2::copy_screen_tile_buffer_to_vram;
use crate::home::load_font::load_font_tile_patterns;
use crate::home::text::{coord, text_box_border, text_box_border_oracle};
use crate::hw::{
    BIT_FONT_LOADED, BIT_NO_AUTO_TEXT_BOX, BIT_NO_SPRITE_UPDATES, EVENT_GOT_POKEDEX, sprite1, sprite2,
};
use crate::mem::Gb;

/// Ramka (menu START albo dialog), kopia ekranu do `vBGMap1`, okno na ekran, czcionka, transfer tła.
///
/// # Źródło asm
/// `engine/menus/display_text_id_init.asm` → `DisplayTextIDInit` (`.notStartMenu`, `.drawTextBoxBorder`,
/// `.spriteFacingDirectionCopyLoop`, `.spriteStandStillLoop`, `CopyScreenTileBufferToVRAM`, `hWY = 0`,
/// `LoadFontTilePatterns`, `hAutoBGTransferEnabled = 1`).
///
/// # Zgodność ze sprzętem
/// 3 klatki kopii ekranu + 17 klatek czcionki (LCD włączony).
///
/// # Uproszczenia
/// Brak.
pub async fn display_text_id_init(gb: &mut Gb) {
    gb.wram.list_menu_id = 0;
    if gb.wram.auto_text_box_drawing_control & (1 << BIT_NO_AUTO_TEXT_BOX) == 0 {
        if gb.hram.text_id == 0 {
            let b = if gb.wram.event(EVENT_GOT_POKEDEX) {
                0x0E
            } else {
                0x0C
            };
            text_box_border(gb, coord(10, 0), b, 0x08);
        } else {
            // ETAP R12: po `CloseTextDisplay` (np. drugi tekst trucizny poza walką) VBlank wypada w ramce.
            text_box_border_oracle(gb, coord(0, 12), 0x04, 0x12).await;
        }
    }
    gb.wram.font_loaded |= 1 << BIT_FONT_LOADED;
    let skip = gb.wram.misc_flags & (1 << BIT_NO_SPRITE_UPDATES) != 0;
    gb.wram.misc_flags &= !(1 << BIT_NO_SPRITE_UPDATES);
    if !skip {
        // Po wciśnięciu A praca może przekroczyć klatkę — VBlank przed tym `UpdateSprites` (D57).
        crate::home::update_sprites::update_sprites_split(gb).await;
    }
    for slot in 1..16_u8 {
        let offset = slot << 4;
        let facing = gb.wram.spr1(offset | sprite1::FACING_DIRECTION);
        gb.wram.set_spr2(offset | sprite2::ORIG_FACING_DIRECTION, facing);
    }
    for slot in 0..16_u8 {
        let offset = (slot << 4) | sprite1::IMAGE_INDEX;
        let image = gb.wram.spr1(offset);
        if image != 0xFF {
            gb.wram.set_spr1(offset, image & 0xFC);
        }
    }
    copy_screen_tile_buffer_to_vram(gb, 0x9C).await; // HIGH(vBGMap1)
    gb.hram.wy = 0;
    load_font_tile_patterns(gb).await;
    gb.hram.auto_bg_transfer_enabled = 1;
}
