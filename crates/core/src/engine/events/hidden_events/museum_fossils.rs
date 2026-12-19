//! `engine/events/hidden_events/museum_fossils.asm`: skamieliny w muzeum w Pewter City i obrazek Pokémona
//! w okienku (ETAP R44).

use crate::engine::battle::core::animate_sending_out_mon;
use crate::exec::GameResult;
use crate::home::copy2::{load_screen_tiles_from_buffer1, save_screen_tiles_to_buffer1};
use crate::home::palettes::delay3;
use crate::home::pics::load_mon_front_sprite;
use crate::home::pokemon::get_mon_header;
use crate::home::text::{coord, wait_for_text_scroll_button_press};
use crate::home::text_script::print_predef_text_id;
use crate::home::window::enable_auto_text_box_drawing;
use crate::hw::{FOSSIL_AERODACTYL, FOSSIL_KABUTOPS};
use crate::mem::{Gb, V_CHARS1};

/// `MON_SPRITE_POPUP` (`wTextBoxID`: ramka 6,4–14,13).
const MON_SPRITE_POPUP: u8 = 0x11;

/// Skamielina AERODACTYLA: obrazek w okienku, potem „AERODACTYL Fossil…”.
///
/// # Źródło asm
/// `engine/events/hidden_events/museum_fossils.asm` → `AerodactylFossil` (`FOSSIL_AERODACTYL`,
/// `DisplayMonFrontSpriteInBox`, `EnableAutoTextBoxDrawing`, `tx_pre AerodactylFossilText`).
///
/// # Errors
/// Soft reset w okienku i tekście.
pub async fn aerodactyl_fossil(gb: &mut Gb) -> GameResult {
    fossil(gb, FOSSIL_AERODACTYL, "AerodactylFossilText").await
}

/// Skamielina KABUTOPSA (jak [`aerodactyl_fossil`]).
///
/// # Źródło asm
/// `engine/events/hidden_events/museum_fossils.asm` → `KabutopsFossil`.
///
/// # Errors
/// Soft reset w okienku i tekście.
pub async fn kabutops_fossil(gb: &mut Gb) -> GameResult {
    fossil(gb, FOSSIL_KABUTOPS, "KabutopsFossilText").await
}

/// Wspólna część skamielin: gatunek specjalny `species`, okienko, tekst predef `text`.
async fn fossil(gb: &mut Gb, species: u8, text: &str) -> GameResult {
    gb.wram.cur_party_species = species;
    display_mon_front_sprite_in_box(gb).await?;
    enable_auto_text_box_drawing(gb);
    let Some(id) = gb.data.text.predef_id(text) else {
        return Ok(());
    };
    print_predef_text_id(gb, id).await
}

/// Obrazek z przodu gatunku `wCurPartySpecies` w okienku nad mapą; czeka na A albo B.
///
/// # Źródło asm
/// `engine/events/hidden_events/museum_fossils.asm` → `DisplayMonFrontSpriteInBox` (`hAutoBGTransferEnabled = 1`,
/// `Delay3`, `hWY = 0`, `SaveScreenTilesToBuffer1`, `MON_SPRITE_POPUP` przez `DisplayTextBoxID`, `UpdateSprites`,
/// `GetMonHeader`, `LoadMonFrontSprite` do `vChars1` + $31, `hStartTileID = $80`, `AnimateSendingOutMon` w (10, 11),
/// `WaitForTextScrollButtonPress`, `LoadScreenTilesFromBuffer1`, `Delay3`, `hWY = $90`).
///
/// # Zgodność ze sprzętem
/// Skamieliny to gatunki specjalne `GetMonHeader` (`FossilKabutopsPic`, `FossilAerodactylPic`).
///
/// # Errors
/// Soft reset w `WaitForTextScrollButtonPress`.
pub async fn display_mon_front_sprite_in_box(gb: &mut Gb) -> GameResult {
    gb.hram.auto_bg_transfer_enabled = 1;
    delay3(gb).await;
    gb.hram.wy = 0;
    save_screen_tiles_to_buffer1(gb);
    gb.wram.text_box_id = MON_SPRITE_POPUP;
    crate::engine::menus::text_box::display_text_box_id(gb).await?;
    crate::home::update_sprites::update_sprites(gb);
    gb.wram.cur_species = gb.wram.cur_party_species;
    get_mon_header(gb);
    load_mon_front_sprite(gb, V_CHARS1 + 0x31).await;
    gb.hram.start_tile_id = 0x80;
    animate_sending_out_mon(gb, coord(10, 11)).await;
    wait_for_text_scroll_button_press(gb).await?;
    load_screen_tiles_from_buffer1(gb);
    delay3(gb).await;
    gb.hram.wy = 0x90;
    Ok(())
}
