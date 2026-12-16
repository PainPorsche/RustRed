//! `scripts/MtMoonPokecenter.asm`: sprzedawca MAGIKARPA (ETAP R37).

use crate::engine::events::give_pokemon::give_pokemon;
use crate::engine::math::bcd::{H_MONEY, sub_bcd};
use crate::engine::menus::text_box::{MONEY_BOX, display_text_box_id};
use crate::exec::GameResult;
use crate::home::compare::string_cmp;
use crate::home::yes_no::yes_no_choice;
use crate::hw::EVENT_BOUGHT_MAGIKARP;
use crate::mem::Gb;
use crate::ram::{W_PLAYER_MONEY, W_PRICE_TEMP};

/// `MAGIKARP`.
const MAGIKARP: u8 = 0x85;
/// Cena: 500 ¥ (BCD).
const PRICE: [u8; 3] = [0x00, 0x05, 0x00];

/// „I've got a deal just for you!”: MAGIKARP na poziomie 5 za 500 ¥, raz w grze.
///
/// # Źródło asm
/// `scripts/MtMoonPokecenter.asm` → `MtMoonPokecenterMagikarpSalesmanText` (`.enoughMoney`, `.choseNo`,
/// `.alreadyBoughtMagikarp`, `.printText`, `.done`).
///
/// # Uproszczenia
/// Brak.
///
/// # Errors
/// Soft reset w menu, tekstach i ekranie przezwiska.
pub async fn magikarp_salesman_text(gb: &mut Gb) -> GameResult {
    if gb.wram.event(EVENT_BOUGHT_MAGIKARP) {
        return print(gb, "NoRefunds").await;
    }
    print(gb, "IGotADeal").await?;
    money_box(gb).await?;
    yes_no_choice(gb).await?;
    if gb.wram.current_menu_item != 0 {
        return print(gb, "No").await;
    }
    gb.copy_bytes_to(H_MONEY, &PRICE);
    if string_cmp(gb, W_PLAYER_MONEY, H_MONEY, 3) {
        return print(gb, "NoMoney").await;
    }
    if !give_pokemon(gb, MAGIKARP, 5).await? {
        return Ok(());
    }
    gb.copy_bytes_to(W_PRICE_TEMP, &PRICE);
    sub_bcd(gb, W_PLAYER_MONEY + 2, W_PRICE_TEMP + 2, 3);
    money_box(gb).await?;
    gb.wram.set_event(EVENT_BOUGHT_MAGIKARP, true);
    Ok(())
}

/// Ramka z pieniędzmi gracza.
async fn money_box(gb: &mut Gb) -> GameResult {
    gb.wram.text_box_id = MONEY_BOX;
    display_text_box_id(gb).await
}

/// `PrintText` tekstu `_MtMoonPokecenterMagikarpSalesman…Text`.
async fn print(gb: &mut Gb, name: &str) -> GameResult {
    let label = format!("_MtMoonPokecenterMagikarpSalesman{name}Text");
    crate::engine::text_asm::print_far(gb, &label).await?;
    Ok(())
}
