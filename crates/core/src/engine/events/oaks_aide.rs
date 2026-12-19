//! `engine/events/oaks_aide.asm`: pomocnicy profesora Oaka w bramach (ETAP R44).

use crate::engine::text_asm::print_label;
use crate::exec::GameResult;
use crate::home::count_set_bits::count_set_bits;
use crate::home::give::give_item;
use crate::home::yes_no::yes_no_choice;
use crate::mem::Gb;
use crate::ram::{
    H_OAKS_AIDE_NUM_MONS_OWNED, H_OAKS_AIDE_REQUIREMENT, H_OAKS_AIDE_RESULT, H_OAKS_AIDE_REWARD_ITEM,
    W_NAME_BUFFER, W_NAMED_OBJECT_INDEX, W_OAKS_AIDE_REWARD_ITEM_NAME,
};

/// `OAKS_AIDE_BAG_FULL`.
pub const OAKS_AIDE_BAG_FULL: u8 = 0x00;
/// `OAKS_AIDE_GOT_ITEM`.
pub const OAKS_AIDE_GOT_ITEM: u8 = 0x01;
/// `OAKS_AIDE_NOT_ENOUGH_MONS`.
pub const OAKS_AIDE_NOT_ENOUGH_MONS: u8 = 0x80;
/// `OAKS_AIDE_REFUSED`.
pub const OAKS_AIDE_REFUSED: u8 = 0xFF;
/// `ITEM_NAME_LENGTH`.
const ITEM_NAME_LENGTH: u16 = 13;
/// `wPokedexOwned` ($D2F7, 19 bajtów).
const W_POKEDEX_OWNED: u16 = 0xD2F7;

/// Rozmowa z pomocnikiem: „If you caught N kinds…”, YES/NO, liczba złapanych gatunków i nagroda; wynik
/// w `hOaksAideResult`.
///
/// # Źródło asm
/// `engine/events/oaks_aide.asm` → `OaksAideScript` (`YesNoChoice`, `CountSetBits` na `wPokedexOwned`,
/// `hOaksAideNumMonsOwned`, `.giveItem` przy liczbie ≥ wymaganej, `GiveItem`, `.bagFull`, `.notEnoughOwnedMons`,
/// `.choseNo`).
///
/// # Uproszczenia
/// Brak.
///
/// # Errors
/// Soft reset w tekstach i menu.
pub async fn oaks_aide_script(gb: &mut Gb) -> GameResult {
    print_label(gb, "OaksAideHiText").await?;
    let result = if yes_no_choice(gb).await? {
        print_label(gb, "OaksAideComeBackText").await?;
        OAKS_AIDE_REFUSED
    } else {
        let owned = count_set_bits(gb, W_POKEDEX_OWNED, 19);
        gb.w8(H_OAKS_AIDE_NUM_MONS_OWNED, owned);
        if gb.r8(H_OAKS_AIDE_REQUIREMENT) > owned {
            print_label(gb, "OaksAideUhOhText").await?;
            OAKS_AIDE_NOT_ENOUGH_MONS
        } else {
            print_label(gb, "OaksAideHereYouGoText").await?;
            let item = gb.r8(H_OAKS_AIDE_REWARD_ITEM);
            if give_item(gb, item, 1).await {
                print_label(gb, "OaksAideGotItemText").await?;
                OAKS_AIDE_GOT_ITEM
            } else {
                print_label(gb, "OaksAideNoRoomText").await?;
                OAKS_AIDE_BAG_FULL
            }
        }
    };
    gb.w8(H_OAKS_AIDE_RESULT, result);
    Ok(())
}

/// Tekst pomocnika w bramie (`text_asm`): po nagrodzie od razu objaśnienie przedmiotu, inaczej wymagana liczba,
/// nagroda z nazwą w `wOaksAideRewardItemName`, [`oaks_aide_script`] i — gdy przedmiot trafił do plecaka — flaga
/// `event` i objaśnienie `explanation` (`text_far`).
///
/// # Źródło asm
/// `scripts/Route2Gate.asm` → `Route2GateOaksAideText` (HM05, 10), `scripts/Route11Gate2F.asm` →
/// `Route11Gate2FOaksAideText` (ITEMFINDER, 30), `scripts/Route15Gate2F.asm` → `Route15Gate2FOaksAideText`
/// (EXP. ALL, 50): `CheckEvent`, `hOaksAideRequirement`, `hOaksAideRewardItem`, `wNamedObjectIndex`, `GetItemName`,
/// `CopyData` (`ITEM_NAME_LENGTH`), `predef OaksAideScript`, `hOaksAideResult`, `SetEvent`, `.got_item`.
///
/// # Errors
/// Soft reset w tekstach i menu.
pub async fn gate_oaks_aide_text(
    gb: &mut Gb,
    event: u16,
    requirement: u8,
    item: u8,
    explanation: &str,
) -> GameResult {
    if !gb.wram.event(event) {
        gb.w8(H_OAKS_AIDE_REQUIREMENT, requirement);
        gb.w8(H_OAKS_AIDE_REWARD_ITEM, item);
        gb.w8(W_NAMED_OBJECT_INDEX, item);
        crate::home::names::get_item_name(gb);
        for i in 0..ITEM_NAME_LENGTH {
            let byte = gb.r8(W_NAME_BUFFER.wrapping_add(i));
            gb.w8(W_OAKS_AIDE_REWARD_ITEM_NAME.wrapping_add(i), byte);
        }
        Box::pin(oaks_aide_script(gb)).await?;
        if gb.r8(H_OAKS_AIDE_RESULT) != OAKS_AIDE_GOT_ITEM {
            return Ok(());
        }
        gb.wram.set_event(event, true);
    }
    crate::engine::text_asm::print_far(gb, explanation).await?;
    Ok(())
}
