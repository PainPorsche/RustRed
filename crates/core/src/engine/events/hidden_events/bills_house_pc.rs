//! `engine/events/hidden_events/bills_house_pc.asm`: komputer w domu Billa (ETAP R44).

use crate::engine::events::display_pokedex::display_pokedex;
use crate::engine::text_asm::print_label;
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_default_music, play_sound, wait_for_sound_to_finish};
use crate::home::copy2::{
    load_screen_tiles_from_buffer2, save_screen_tiles_to_buffer1, save_screen_tiles_to_buffer2,
};
use crate::home::delay::delay_frames;
use crate::home::text::{Src, coord, place_string, text_box_border};
use crate::home::text_script::print_predef_text_id;
use crate::home::window::{enable_auto_text_box_drawing, handle_menu_input};
use crate::hw::{
    BIT_NO_TEXT_DELAY, EVENT_BILL_SAID_USE_CELL_SEPARATOR, EVENT_LEFT_BILLS_HOUSE_AFTER_HELPING,
    EVENT_USED_CELL_SEPARATOR_ON_BILL, PAD_A, PAD_B, SPRITE_FACING_UP, sprite1,
};
use crate::mem::Gb;
use crate::ram::W_MENU_ITEM_OFFSET;

/// Komputer Billa (gracz patrzy w górę): po pomocy lista EEVEE i ewolucji, po prośbie Billa Cell Separator,
/// inaczej „Teleporter is displayed…”.
///
/// # Źródło asm
/// `engine/events/hidden_events/bills_house_pc.asm` → `BillsHousePC` (`EVENT_LEFT_BILLS_HOUSE_AFTER_HELPING`,
/// `EVENT_USED_CELL_SEPARATOR_ON_BILL`, `EVENT_BILL_SAID_USE_CELL_SEPARATOR`; `.doCellSeparator`: `tx_pre
/// BillsHouseInitiatedText`, 32 klatki, `SFX_TINK`, 80, `SFX_SHRINK`, 48, `SFX_TINK`, 32, `SFX_GET_ITEM_1`, każdy
/// z `WaitForSoundToFinish`, `PlayDefaultMusic`, `SetEvent EVENT_USED_CELL_SEPARATOR_ON_BILL`;
/// `.displayBillsHousePokemonList`).
///
/// # Uproszczenia
/// Czasy `SFX_SHRINK` i `SFX_SWITCH` z sumy długości nut, `SFX_TINK` poza walką bez czekania (jak dotąd) —
/// gałąź Cell Separator bez nagrania.
///
/// # Errors
/// Soft reset w tekstach i menu.
pub async fn bills_house_pc(gb: &mut Gb) -> GameResult {
    enable_auto_text_box_drawing(gb);
    if gb.wram.spr1(sprite1::FACING_DIRECTION) != SPRITE_FACING_UP {
        return Ok(());
    }
    if gb.wram.event(EVENT_LEFT_BILLS_HOUSE_AFTER_HELPING) {
        gb.wram.do_not_wait_for_button_press_after_displaying_text = 1;
        return predef_text(gb, "BillsHousePokemonList").await;
    }
    if gb.wram.event(EVENT_USED_CELL_SEPARATOR_ON_BILL) || !gb.wram.event(EVENT_BILL_SAID_USE_CELL_SEPARATOR)
    {
        return predef_text(gb, "BillsHouseMonitorText").await;
    }
    gb.wram.do_not_wait_for_button_press_after_displaying_text = 1;
    predef_text(gb, "BillsHouseInitiatedText").await?;
    for (frames, sfx) in [
        (32, Sfx::Tink),
        (80, Sfx::Shrink),
        (48, Sfx::Tink),
        (32, Sfx::GetItem1),
    ] {
        delay_frames(gb, frames).await;
        play_sound(gb, sfx);
        wait_for_sound_to_finish(gb).await;
    }
    play_default_music(gb).await;
    gb.wram.set_event(EVENT_USED_CELL_SEPARATOR_ON_BILL, true);
    Ok(())
}

/// `tx_pre` / `tx_pre_jump` tekstu `label`.
async fn predef_text(gb: &mut Gb, label: &str) -> GameResult {
    let Some(id) = gb.data.text.predef_id(label) else {
        return Ok(());
    };
    print_predef_text_id(gb, id).await
}

/// Część `text_asm` tekstu `BillsHouseInitiatedText` (po „`<PLAYER>` initiated…” i `text_promptbutton`): koniec
/// muzyki, 16 klatek, `SFX_SWITCH` z czekaniem, 60 klatek.
///
/// # Źródło asm
/// `engine/events/hidden_events/bills_house_pc.asm` → `BillsHouseInitiatedText` (`SFX_STOP_ALL_MUSIC` przez
/// `wNewSoundID` i `PlaySound`, `jp TextScriptEnd`).
pub async fn bills_house_initiated_text(gb: &mut Gb) {
    gb.sound_end = gb.frame; // SFX_STOP_ALL_MUSIC bez wyciszania
    delay_frames(gb, 16).await;
    play_sound(gb, Sfx::Switch);
    wait_for_sound_to_finish(gb).await;
    delay_frames(gb, 60).await;
}

/// Lista Pokémonów Billa: EEVEE, FLAREON, JOLTEON, VAPOREON, CANCEL; A na Pokémonie pokazuje jego stronę
/// Pokédexu.
///
/// # Źródło asm
/// `engine/events/hidden_events/bills_house_pc.asm` → `BillsHousePokemonList` (`text_asm`,
/// `SaveScreenTilesToBuffer1`, `BillsHousePokemonListText1`, `.billsPokemonLoop`: `TextBoxBorder` 10 × 9,
/// `BillsMonListText`, `BillsHousePokemonListText2`, `SaveScreenTilesToBuffer2`, `HandleMenuInput`,
/// `wCurrentMenuItem + EEVEE`, `.displayPokedex`: `DisplayPokedex`, `LoadScreenTilesFromBuffer2`; `.cancel`).
///
/// # Errors
/// Soft reset w tekstach, menu i na stronie Pokédexu.
pub async fn bills_house_pokemon_list(gb: &mut Gb) -> GameResult {
    save_screen_tiles_to_buffer1(gb);
    print_label(gb, "BillsHousePokemonListText1").await?;
    gb.w8(W_MENU_ITEM_OFFSET, 0);
    gb.wram.current_menu_item = 0;
    gb.wram.last_menu_item = 0;
    gb.wram.menu_watched_keys = PAD_A | PAD_B;
    gb.wram.max_menu_item = 4;
    gb.wram.top_menu_item_y = 2;
    gb.wram.top_menu_item_x = 1;
    let eevee = crate::home::pokemon::species_by_name(gb, "EEVEE");
    loop {
        gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
        text_box_border(gb, coord(0, 0), 10, 9);
        if let Some(text) = gb.data.text.index("BillsMonListText") {
            place_string(gb, Src::Text(text, 0), coord(2, 2)).await?;
        }
        print_label(gb, "BillsHousePokemonListText2").await?;
        save_screen_tiles_to_buffer2(gb);
        let keys = handle_menu_input(gb).await?;
        // EEVEE, FLAREON, JOLTEON i VAPOREON mają kolejne numery wewnętrzne; CANCEL (pozycja 4) kończy.
        if keys & PAD_B != 0 || gb.wram.current_menu_item >= 4 {
            break;
        }
        let species = gb.wram.current_menu_item.wrapping_add(eevee);
        display_pokedex(gb, species).await?;
        load_screen_tiles_from_buffer2(gb);
    }
    gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
    load_screen_tiles_from_buffer2(gb);
    Ok(())
}
