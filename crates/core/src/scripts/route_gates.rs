//! `scripts/Route2Gate.asm`, `scripts/Route11Gate2F.asm`, `scripts/Route12Gate2F.asm`, `scripts/Route15Gate2F.asm`:
//! bramy z pomocnikami Oaka i lornetkami (ETAP R44).

use crate::engine::events::oaks_aide::gate_oaks_aide_text;
use crate::engine::text_asm::print_far;
use crate::exec::GameResult;
use crate::hw::{
    EVENT_BEAT_ROUTE12_SNORLAX, EVENT_GOT_EXP_ALL, EVENT_GOT_HM05, EVENT_GOT_ITEMFINDER, SPRITE_FACING_UP,
    sprite1,
};
use crate::mem::Gb;

/// `HM_FLASH`.
const HM_FLASH: u8 = 0xC8;
/// `ITEMFINDER`.
const ITEMFINDER: u8 = 0x47;
/// `EXP_ALL`.
const EXP_ALL: u8 = 0x4B;

/// Kod `text_asm` tekstów bram; `None`, gdy tekst nie należy do bramy.
///
/// # Źródło asm
/// `Route2GateOaksAideText`, `Route11Gate2FOaksAideText`, `Route15Gate2FOaksAideText`
/// ([`gate_oaks_aide_text`]); `Route11Gate2FLeftBinocularsText` (patrząc w górę: SNORLAX przed i po
/// `EVENT_BEAT_ROUTE12_SNORLAX`), `Route11Gate2FRightBinocularsText`, `Route15Gate2FBinocularsText`
/// ([`gate_upstairs_script_print_if_facing_up`]).
///
/// # Errors
/// Soft reset w tekstach i menu.
pub async fn route_gate_text(gb: &mut Gb, name: &str) -> GameResult<Option<bool>> {
    match name {
        "Route2GateOaksAideText" => {
            gate_oaks_aide_text(
                gb,
                EVENT_GOT_HM05,
                10,
                HM_FLASH,
                "_Route2GateOaksAideFlashExplanationText",
            )
            .await?;
        }
        "Route11Gate2FOaksAideText" => {
            gate_oaks_aide_text(
                gb,
                EVENT_GOT_ITEMFINDER,
                30,
                ITEMFINDER,
                "_Route11Gate2FOaksAideItemfinderDescriptionText",
            )
            .await?;
        }
        "Route15Gate2FOaksAideText" => {
            gate_oaks_aide_text(
                gb,
                EVENT_GOT_EXP_ALL,
                50,
                EXP_ALL,
                "_Route15Gate2FOaksAideExpAllText",
            )
            .await?;
        }
        "Route11Gate2FLeftBinocularsText" => {
            let label = if gb.wram.event(EVENT_BEAT_ROUTE12_SNORLAX) {
                "_Route11Gate2FLeftBinocularsNoSnorlaxText"
            } else {
                "_Route11Gate2FLeftBinocularsSnorlaxText"
            };
            if gb.wram.spr1(sprite1::FACING_DIRECTION) == SPRITE_FACING_UP {
                print_far(gb, label).await?;
            } else {
                gate_upstairs_script_print_if_facing_up(gb, label).await?;
            }
        }
        "Route11Gate2FRightBinocularsText" => {
            gate_upstairs_script_print_if_facing_up(gb, "_Route11Gate2FRightBinocularsText").await?;
        }
        "Route15Gate2FBinocularsText" => {
            gate_upstairs_script_print_if_facing_up(gb, "_Route15Gate2FBinocularsText").await?;
        }
        _ => return Ok(None),
    }
    Ok(Some(true))
}

/// Tekst `label` (`text_far`) tylko, gdy gracz patrzy w górę; inaczej bez czekania na przycisk po tekście.
///
/// # Źródło asm
/// `scripts/Route12Gate2F.asm` → `GateUpstairsScript_PrintIfFacingUp` (`PrintText`, potem
/// `wDoNotWaitForButtonPressAfterDisplayingText` = 0 albo `TRUE`, `jp TextScriptEnd`).
///
/// # Errors
/// Soft reset w tekście.
pub async fn gate_upstairs_script_print_if_facing_up(gb: &mut Gb, label: &str) -> GameResult {
    let flag = if gb.wram.spr1(sprite1::FACING_DIRECTION) == SPRITE_FACING_UP {
        print_far(gb, label).await?;
        0
    } else {
        1
    };
    gb.wram.do_not_wait_for_button_press_after_displaying_text = flag;
    Ok(())
}
