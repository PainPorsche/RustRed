//! `engine/menus/pc.asm`: menu komputera w Centrum Pokémon (ETAP R38).

use crate::engine::menus::oaks_pc::open_oaks_pc;
use crate::engine::menus::players_pc::player_pc;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::engine::pokemon::bills_pc::{bills_pc_, display_pc_main_menu};
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound, wait_for_sound_to_finish_oracle};
use crate::home::copy2::{load_screen_tiles_from_buffer2_split, save_screen_tiles_to_buffer2};
use crate::home::palettes::delay3;
use crate::home::text::print_text;
use crate::home::update_sprites::update_sprites_split;
use crate::home::window::handle_menu_input;
use crate::hw::{BIT_NO_MENU_BUTTON_SOUND, BIT_USING_GENERIC_PC, EVENT_MET_BILL, PAD_B};
use crate::mem::Gb;

/// Komputer w Centrum Pokémon: „`<PLAYER>` turned on the PC.”, potem menu PC do LOG OFF albo B.
///
/// # Źródło asm
/// `engine/menus/pc.asm` → `ActivatePC`, `PCMainMenu` (`.next`, `.next2`, `.playersPC`), `OaksPC`, `PKMNLeague`,
/// `BillsPC`, `ReloadMainMenu`, `LogOff`.
///
/// # Zgodność ze sprzętem
/// Liczba pozycji (`wMaxMenuItem`) zależy od Pokédexu i Hall of Fame — ostatnia to zawsze LOG OFF. Po powrocie
/// z każdego PC ekran mapy jest rysowany od nowa (`ReloadMapData`).
///
/// # Uproszczenia
/// PC ligi (`PKMNLeaguePC`) — etap Hall of Fame (R63): komunikat w konsoli i powrót do menu. Dźwięki tylko jako czas.
///
/// # Errors
/// Soft reset w menu i tekstach.
pub async fn activate_pc(gb: &mut Gb) -> GameResult {
    save_screen_tiles_to_buffer2(gb);
    play_sound(gb, Sfx::TurnOnPc);
    print(gb, "_TurnedOnPC1Text").await?;
    wait_for_sound_to_finish_oracle(gb).await;
    gb.wram.misc_flags |= 1 << BIT_USING_GENERIC_PC;
    load_screen_tiles_from_buffer2_split(gb, true).await;
    delay3(gb).await;
    loop {
        // PCMainMenu
        display_pc_main_menu(gb).await?;
        gb.wram.misc_flags |= 1 << BIT_NO_MENU_BUTTON_SOUND;
        let keys = handle_menu_input(gb).await?;
        let item = gb.wram.current_menu_item;
        if keys & PAD_B != 0 || item >= gb.wram.max_menu_item {
            break;
        }
        if item == 1 {
            gb.wram.misc_flags &= !(1 << BIT_NO_MENU_BUTTON_SOUND);
            gb.wram.misc_flags |= 1 << BIT_USING_GENERIC_PC;
        }
        play_sound(gb, Sfx::EnterPc);
        wait_for_sound_to_finish_oracle(gb).await;
        match item {
            0 => {
                let text = if gb.wram.event(EVENT_MET_BILL) {
                    "_AccessedBillsPCText"
                } else {
                    "_AccessedSomeonesPCText"
                };
                print(gb, text).await?;
                bills_pc_(gb).await?;
            }
            1 => {
                print(gb, "_AccessedMyPCText").await?;
                player_pc(gb).await?;
            }
            2 => open_oaks_pc(gb).await?,
            _ => gb.port.log("[PC] PKMN LEAGUE — kolejny etap (R63)"),
        }
        // ReloadMainMenu
        gb.wram.do_not_wait_for_button_press_after_displaying_text = 0;
        crate::home::reload_tiles::reload_map_data(gb);
        update_sprites_split(gb).await;
    }
    // LogOff
    play_sound(gb, Sfx::TurnOffPc);
    wait_for_sound_to_finish_oracle(gb).await;
    gb.wram.misc_flags &= !(1 << BIT_USING_GENERIC_PC | 1 << BIT_NO_MENU_BUTTON_SOUND);
    Ok(())
}

/// Tekst `text_far` + `text_end` w ramce dialogu.
async fn print(gb: &mut Gb, label: &str) -> GameResult {
    let src = far_text(gb, &[label]);
    print_text(gb, src).await
}
