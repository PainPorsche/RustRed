//! `engine/events/pick_up_item.asm`: przedmiot leżący na mapie (ETAP R37).

use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::engine::overworld::toggleable_objects::toggle_object;
use crate::exec::GameResult;
use crate::home::give::give_item;
use crate::home::text::print_text;
use crate::home::window::enable_auto_text_box_drawing;
use crate::mem::Gb;
use crate::ram::H_TOGGLEABLE_OBJECT_INDEX;

/// Podnosi przedmiot z obiektu `hSpriteIndex`: do plecaka, obiekt znika z mapy („found X!”); pełny plecak — „No more
/// room for items!” i przedmiot zostaje.
///
/// # Źródło asm
/// `engine/events/pick_up_item.asm` → `PickUpItem` (`.toggleableObjectsListLoop`, `.isToggleable`, `.BagFull`,
/// `.print`), `FoundItemText` (`sound_get_item_1`), `NoMoreRoomForItemText`; `home/overworld_text.asm` →
/// `PickUpItemText`.
///
/// # Zgodność ze sprzętem
/// Obiekt spoza `wToggleableObjectList` nic nie robi; numer przedmiotu z `wMapSpriteExtraData`.
///
/// # Uproszczenia
/// Brak.
///
/// # Errors
/// Soft reset w tekście.
pub async fn pick_up_item(gb: &mut Gb) -> GameResult {
    enable_auto_text_box_drawing(gb);
    let sprite = gb.hram.text_id; // hSpriteIndex — ten sam bajt
    let index = gb
        .wram
        .toggleable_object_list
        .chunks(2)
        .take_while(|pair| pair.first() != Some(&0xFF))
        .find_map(|pair| match *pair {
            [object, index] if object == sprite => Some(index),
            _ => None,
        });
    let Some(index) = index else {
        return Ok(());
    };
    gb.w8(H_TOGGLEABLE_OBJECT_INDEX, index);
    let at = usize::from(sprite.wrapping_sub(1)) * 2;
    let item = gb.wram.map_sprite_extra_data.get(at).copied().unwrap_or(0);
    let parts: &[&str] = if give_item(gb, item, 1).await {
        gb.wram.toggleable_object_index = index;
        toggle_object(gb, false).await;
        gb.wram.do_not_wait_for_button_press_after_displaying_text = 1;
        &["_FoundItemText", "$0B"]
    } else {
        &["_NoMoreRoomForItemText"]
    };
    let src = far_text(gb, parts);
    print_text(gb, src).await
}
