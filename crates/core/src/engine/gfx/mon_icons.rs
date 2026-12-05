//! `engine/gfx/mon_icons.asm`: ikony drużyny — grafika i animacja (ETAP R7b: ekran wpisywania imienia).

use crate::home::copy2::copy_video_data;
use crate::home::vblank::delay_frame;
use crate::hw::{ICON_BALL, ICON_HELIX, ICONOFFSET, PARTY_LENGTH};

/// `OAM_XFLIP`: odbicie sprite'a w poziomie.
const OAM_XFLIP: u8 = 1 << 5;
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
/// `engine/gfx/mon_icons.asm` → `AnimatePartyMon_ForceSpeed1` (`wCurrentMenuItem = 0`, prędkość 1, dalej
/// `GetAnimationSpeed`).
///
/// # Zgodność ze sprzętem
/// Wywołujący zapisuje i przywraca `wCurrentMenuItem`; w VBlank tej klatki jest ono równe 0.
///
/// # Uproszczenia
/// Brak.
pub async fn animate_party_mon_force_speed1(gb: &mut Gb) {
    gb.wram.current_menu_item = 0;
    get_animation_speed(gb, 1).await;
}

/// Animacja ikony Pokémona `wCurrentMenuItem` w menu drużyny z prędkością zależną od koloru jego paska HP
/// (`wPartyMenuHPBarColors`) i jedna klatka.
///
/// # Źródło asm
/// `engine/gfx/mon_icons.asm` → `AnimatePartyMon`, `GetAnimationSpeed`.
///
/// # Uproszczenia
/// Brak.
pub async fn animate_party_mon(gb: &mut Gb) {
    let at = crate::ram::W_PARTY_MENU_HP_BAR_COLORS.wrapping_add(u16::from(gb.wram.current_menu_item));
    let color = gb.r8(at);
    get_animation_speed(gb, color).await;
}

/// Licznik animacji ikony: przy 0 — pierwsza klatka wszystkich ikon (kopia `wMonPartySpritesSavedOAM`), przy `c` —
/// druga klatka ikony `wCurrentMenuItem`, okres `2c`, potem `DelayFrame`.
///
/// # Źródło asm
/// `engine/gfx/mon_icons.asm` → `GetAnimationSpeed` (`PartyMonSpeeds` + `wOnSGB xor 1` = c, 2c = okres;
/// `.resetSprites`, `.animateSprite` z `+ICONOFFSET` do numerów kafelków, a dla `ICON_BALL`/`ICON_HELIX` +1 do Y;
/// `.incTimer`).
async fn get_animation_speed(gb: &mut Gb, index: u8) {
    let speed = gb
        .data
        .oak_speech
        .party_mon_speeds
        .get(usize::from(index))
        .copied()
        .unwrap_or(0);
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
        // `.animateSprite` dla ikony `wCurrentMenuItem`: 4 wpisy OAM od wpisu 4 × `wCurrentMenuItem`.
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

/// Wczytuje grafiki ikon drużyny do `vSprites` od razu, przy wyłączonym LCD.
///
/// # Źródło asm
/// `engine/gfx/mon_icons.asm` → `LoadMonPartySpriteGfxWithLCDDisabled` (`DisableLCD`, 28 × `FarCopyData2` z
/// `MonPartySpritePointers`, `EnableLCD`).
///
/// # Zgodność ze sprzętem
/// Przy wyłączonym LCD nie ma przerwań VBlank — praca nie zajmuje klatek gry (jak [`crate::home::lcd`]).
///
/// # Uproszczenia
/// Czas czekania `DisableLCD` na linię 145 nie jest modelowany.
pub fn load_mon_party_sprite_gfx_with_lcd_disabled(gb: &mut Gb) {
    crate::home::lcd::disable_lcd(gb);
    let copies = gb.data.oak_speech.party_icon_copies.clone();
    for (dest, tiles) in &copies {
        gb.vram.write_tiles(*dest, tiles);
    }
    crate::home::lcd::enable_lcd(gb);
}

/// Wpisuje ikonę Pokémona `hPartyMonIndex` z drużyny do `wShadowOAM` (wpisy od 4 × indeks, Y = 16 × indeks + 16,
/// X = 16) i kopiuje OAM ikon do `wMonPartySpritesSavedOAM`.
///
/// # Źródło asm
/// `engine/gfx/mon_icons.asm` → `WriteMonPartySpriteOAMByPartyIndex`, `GetPartyMonSpriteID`,
/// `WriteMonPartySpriteOAM`.
///
/// # Uproszczenia
/// Brak.
pub fn write_mon_party_sprite_oam_by_party_index(gb: &mut Gb, index: u8) {
    let species = gb.r8(crate::ram::W_PARTY_SPECIES.wrapping_add(u16::from(index)));
    write_mon_party_sprite_oam(gb, species, index);
}

/// Wpisuje do `wShadowOAM` cztery wpisy ikony gatunku `wMonPartySpriteSpecies` w (16, 16) i kopiuje je do
/// `wMonPartySpritesSavedOAM`.
///
/// # Źródło asm
/// `engine/gfx/mon_icons.asm` → `WriteMonPartySpriteOAMBySpecies` (`hPartyMonIndex = 0`, `GetPartyMonSpriteID`:
/// `IndexToPokedex` do `wPokedexNum`, `MonPartyData`), `WriteMonPartySpriteOAM`; `engine/items/town_map.asm` →
/// `WriteSymmetricMonPartySpriteOAM` (2 kafelki, co drugi wpis z `OAM_XFLIP`) i `WriteAsymmetricMonPartySpriteOAM`
/// (`ICON_HELIX`: 4 kafelki).
pub fn write_mon_party_sprite_oam_by_species(gb: &mut Gb, species: u8) {
    write_mon_party_sprite_oam(gb, species, 0);
}

/// Wpisy OAM ikony gatunku `species` na pozycji `index` drużyny i kopia do `wMonPartySpritesSavedOAM`.
///
/// # Źródło asm
/// `engine/gfx/mon_icons.asm` → `GetPartyMonSpriteID`, `WriteMonPartySpriteOAM` (`l = index × 16`,
/// `b = l + $10`, `c = $10`).
fn write_mon_party_sprite_oam(gb: &mut Gb, species: u8, index: u8) {
    let dex = crate::home::pokemon::index_to_pokedex(gb, species);
    gb.wram.pokedex_num = dex;
    let icon = gb
        .data
        .pokemon
        .icons
        .get(usize::from(dex.wrapping_sub(1)))
        .copied()
        .unwrap_or(0);
    let mut tile = icon << 2; // wOAMBaseTile
    let helix = icon == ICON_HELIX;
    let mut attributes = 0;
    let mut i = usize::from(index) * 16;
    let y = index.wrapping_mul(16).wrapping_add(0x10);
    for row in 0..2_u8 {
        for column in 0..2_u8 {
            let entry = [y.wrapping_add(row * 8), 0x10 + column * 8, tile, attributes];
            if let Some(slot) = gb.wram.shadow_oam.get_mut(i..i + 4) {
                slot.copy_from_slice(&entry);
            }
            i += 4;
            if helix {
                tile = tile.wrapping_add(1);
            } else {
                attributes ^= OAM_XFLIP;
            }
        }
        if !helix {
            tile = tile.wrapping_add(2);
        }
    }
    gb.w8(crate::ram::W_OAM_BASE_TILE, tile);
    let len = 16 * usize::from(PARTY_LENGTH);
    let oam = gb.wram.shadow_oam;
    if let (Some(dst), Some(src)) = (gb.wram.npc_movement_directions.get_mut(..len), oam.get(..len)) {
        dst.copy_from_slice(src); // wMonPartySpritesSavedOAM
    }
}
