//! `scripts/ViridianMart.asm`: Viridian Mart — sprzedawca zatrzymuje gracza i daje paczkę Oaka (ETAP R26).

use crate::exec::GameResult;
use crate::home::give::give_item;
use crate::home::map_objects::{decode_rle_list, start_simulating_joypad_states};
use crate::home::palettes::delay3;
use crate::home::text_script::{TEXT_POINTERS2, display_text_id};
use crate::home::window::enable_auto_text_box_drawing;
use crate::hw::{EVENT_GOT_OAKS_PARCEL, EVENT_OAK_GOT_PARCEL, PAD_LEFT, PAD_UP};
use crate::mem::Gb;
use crate::scripts::text_id;

/// `OAKS_PARCEL`.
pub const OAKS_PARCEL: u8 = 0x46;
/// `SCRIPT_VIRIDIANMART_OAKS_PARCEL`.
const SCRIPT_VIRIDIANMART_OAKS_PARCEL: u8 = 1;
/// `SCRIPT_VIRIDIANMART_NOOP`.
const SCRIPT_VIRIDIANMART_NOOP: u8 = 2;
/// `ViridianMartDefaultScript.PlayerMovement`: krok w lewo, dwa w górę (do lady).
const PLAYER_MOVEMENT_RLE: [(u8, u8); 2] = [(PAD_LEFT, 1), (PAD_UP, 2)];

/// Skrypt Viridian Mart: tabela tekstów zależna od dostarczenia paczki, potem krok `wViridianMartCurScript`.
///
/// # Źródło asm
/// `scripts/ViridianMart.asm` → `ViridianMart_Script`, `ViridianMartCheckParcelDeliveredScript`
/// (`EVENT_OAK_GOT_PARCEL` → `ViridianMart_TextPointers2`, w której sprzedawca ma sklep), `ViridianMartDefaultScript`
/// (`UpdateSprites`, „Hey! You came from PALLET TOWN?”, `DecodeRLEList` `.PlayerMovement`,
/// `StartSimulatingJoypadStates`), `ViridianMartOaksParcelScript` (po krokach `Delay3`, „His order came in…”
/// z `sound_get_key_item`, `GiveItem` `OAKS_PARCEL`, `EVENT_GOT_OAKS_PARCEL`), `ViridianMartNoopScript`.
///
/// # Uproszczenia
/// Brak (sklep sprzedawcy po paczce — `TX_SCRIPT_MART` w [`display_text_id`]).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn viridian_mart_script(gb: &mut Gb) -> GameResult {
    gb.wram.cur_map_text_ptr = if gb.wram.event(EVENT_OAK_GOT_PARCEL) {
        TEXT_POINTERS2
    } else {
        0
    };
    enable_auto_text_box_drawing(gb);
    match gb.read_symbol("wViridianMartCurScript").unwrap_or(0) {
        0 => {
            crate::home::update_sprites::update_sprites_split(gb).await;
            gb.hram.text_id = text_id(gb, "ViridianMartClerkYouCameFromPalletTownText");
            display_text_id(gb).await?;
            let end = Gb::address_of("wSimulatedJoypadStatesEnd").unwrap_or(0xCCD3);
            let count = decode_rle_list(gb, end, &PLAYER_MOVEMENT_RLE);
            gb.wram.simulated_joypad_states_index = count.wrapping_sub(1);
            start_simulating_joypad_states(gb);
            gb.write_symbol("wViridianMartCurScript", SCRIPT_VIRIDIANMART_OAKS_PARCEL);
        }
        SCRIPT_VIRIDIANMART_OAKS_PARCEL => {
            if gb.wram.simulated_joypad_states_index != 0 {
                return Ok(());
            }
            delay3(gb).await;
            gb.hram.text_id = text_id(gb, "ViridianMartClerkParcelQuestText");
            display_text_id(gb).await?;
            give_item(gb, OAKS_PARCEL, 1).await;
            gb.wram.set_event(EVENT_GOT_OAKS_PARCEL, true);
            gb.write_symbol("wViridianMartCurScript", SCRIPT_VIRIDIANMART_NOOP);
        }
        _ => {}
    }
    Ok(())
}
