//! `engine/battle/core.asm` — nieposłuszeństwo wymienionego Pokémona (ETAP R14): `CheckForDisobedience`.

use crate::engine::battle::consts::{
    BIT_CASCADEBADGE, BIT_EARTHBADGE, BIT_MARSHBADGE, BIT_RAINBOWBADGE, STRUGGLE,
};
use crate::engine::battle::core::battle_random;
use crate::engine::battle::core::status::handle_self_confusion_damage;
use crate::engine::battle::core::turn::{SLP_MASK, get_current_move, print_far};
use crate::exec::GameResult;
use crate::hw::LINK_STATE_BATTLING;
use crate::mem::Gb;
use crate::ram::{
    W_BATTLE_MON_LEVEL, W_BATTLE_MON_MOVES, W_BATTLE_MON_PP, W_BATTLE_MON_STATUS, W_MON_IS_DISOBEDIENT,
    W_OBTAINED_BADGES, W_PARTY_MON1_OTID, W_PLAYER_DISABLED_MOVE_NUMBER, W_PLAYER_ID, W_PLAYER_MON_NUMBER,
    W_PLAYER_SELECTED_MOVE,
};

/// `PP_MASK`.
const PP_MASK: u8 = 0x3F;
/// `PARTYMON_STRUCT_LENGTH`.
const PARTYMON_STRUCT_LENGTH: u16 = 44;

/// Czy Pokémon gracza wykona rozkaz (`true` = flaga Z wyczyszczona w asm). Pokémon z innym numerem trenera (OT) niż
/// gracz i poziomem ponad limit odznak (10 bez odznak, 30 z CASCADEBADGE, 50 z RAINBOWBADGE, 70 z MARSHBADGE,
/// bez limitu z EARTHBADGE) losowo: słucha, używa innego ruchu („instead,” — `wMonIsDisobedient` = 1), zasypia
/// („began to nap!”), rani się („won't obey!” i obrażenia jak przy dezorientacji) albo nic nie robi („is loafing
/// around.”, „won't obey!”, „turned away!”, „ignored orders!”).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `CheckForDisobedience` (`.checkIfMonIsTraded`, `.monIsTraded`, `.next`, `.noCarry`,
/// `.loop1`, `.loop2`, `.monNaps`, `.monDoesNothing`, `.printText`, `.useRandomMove`, `.chooseMove`, `.canUseMove`,
/// `.cannotUseMove`), `LoafingAroundText`, `BeganToNapText`, `WontObeyText`, `TurnedAwayText`,
/// `IgnoredOrdersText`; `HandleSelfConfusionDamage`.
///
/// # Zgodność ze sprzętem
/// Inny ruch losowany jest spośród `wMaxMenuItem` pozycji menu (`and 3`), z pominięciem wybranego i ruchów bez PP
/// (pełny bajt PP, z bitami PP Up); drzemka ustawia tylko `wBattleMonStatus` — jak w oryginale.
///
/// # Errors
/// Soft reset w tekstach.
pub(super) async fn check_for_disobedience(gb: &mut Gb) -> GameResult<bool> {
    gb.w8(W_MON_IS_DISOBEDIENT, 0);
    if gb.wram.link_state == LINK_STATE_BATTLING {
        return Ok(true);
    }
    let ot = W_PARTY_MON1_OTID
        .wrapping_add(u16::from(gb.r8(W_PLAYER_MON_NUMBER)).wrapping_mul(PARTYMON_STRUCT_LENGTH));
    if gb.r8(W_PLAYER_ID) == gb.r8(ot) && gb.r8(W_PLAYER_ID + 1) == gb.r8(ot.wrapping_add(1)) {
        return Ok(true);
    }
    let badges = gb.r8(W_OBTAINED_BADGES);
    let cap: u8 = if badges & (1 << BIT_EARTHBADGE) != 0 {
        101
    } else if badges & (1 << BIT_MARSHBADGE) != 0 {
        70
    } else if badges & (1 << BIT_RAINBOWBADGE) != 0 {
        50
    } else if badges & (1 << BIT_CASCADEBADGE) != 0 {
        30
    } else {
        10
    };
    let level = gb.r8(W_BATTLE_MON_LEVEL);
    let b = cap.saturating_add(level);
    let c = cap;
    if c >= level {
        return Ok(true);
    }
    let r = loop {
        let r = battle_random(gb).rotate_left(4);
        if r < b {
            break r;
        }
    };
    if r < c {
        return Ok(true);
    }
    let r = loop {
        let r = battle_random(gb);
        if r < b {
            break r;
        }
    };
    if r < c && use_random_move(gb).await {
        return Ok(true);
    }
    if r >= c {
        let over = level.wrapping_sub(c);
        let r = battle_random(gb).rotate_left(4);
        match r.checked_sub(over) {
            None => {
                // .monNaps
                let turns = loop {
                    let r = battle_random(gb);
                    let turns = r.wrapping_add(r).rotate_left(4) & SLP_MASK;
                    if turns != 0 {
                        break turns;
                    }
                };
                gb.w8(W_BATTLE_MON_STATUS, turns);
                print_far(gb, &["_BeganToNapText"]).await?;
                return Ok(false);
            }
            Some(rest) if rest < over => {
                print_far(gb, &["_WontObeyText"]).await?;
                handle_self_confusion_damage(gb, false).await?;
                return Ok(false);
            }
            Some(_) => {}
        }
    }
    // .monDoesNothing
    let text = match battle_random(gb) & 3 {
        0 => "_LoafingAroundText",
        1 => "_WontObeyText",
        2 => "_TurnedAwayText",
        _ => "_IgnoredOrdersText",
    };
    print_far(gb, &[text]).await?;
    Ok(false)
}

/// `.useRandomMove`: inny ruch z PP zamiast wybranego (`wMonIsDisobedient` = 1, `wPlayerSelectedMove`,
/// `GetCurrentMove`); `false` = przejście do `.monDoesNothing` (jeden ruch, ruch zablokowany, STRUGGLE albo PP
/// tylko w wybranym ruchu).
async fn use_random_move(gb: &mut Gb) -> bool {
    if gb.r8(W_BATTLE_MON_MOVES + 1) == 0
        || gb.r8(W_PLAYER_DISABLED_MOVE_NUMBER) != 0
        || gb.r8(W_PLAYER_SELECTED_MOVE) == STRUGGLE
    {
        return false;
    }
    let total = (0..4_u16).fold(0_u8, |sum, i| {
        sum.wrapping_add(gb.r8(W_BATTLE_MON_PP + i) & PP_MASK)
    });
    let selected = gb.wram.current_menu_item;
    let own = gb.r8(W_BATTLE_MON_PP.wrapping_add(u16::from(selected))) & PP_MASK;
    if total == own {
        return false;
    }
    gb.w8(W_MON_IS_DISOBEDIENT, 1);
    let count = gb.wram.max_menu_item;
    loop {
        let a = battle_random(gb) & 3;
        if a >= count || a == selected {
            continue;
        }
        gb.wram.current_menu_item = a;
        if gb.r8(W_BATTLE_MON_PP + u16::from(a)) == 0 {
            continue;
        }
        break;
    }
    let slot = u16::from(gb.wram.current_menu_item);
    let id = gb.r8(W_BATTLE_MON_MOVES + slot);
    gb.w8(W_PLAYER_SELECTED_MOVE, id);
    get_current_move(gb).await;
    true
}
