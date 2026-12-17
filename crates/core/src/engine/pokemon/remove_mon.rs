//! `engine/pokemon/remove_mon.asm`: usunięcie Pokémona z drużyny albo z pudełka PC (ETAP R38).

use crate::home::move_mon::copy_data_until;
use crate::mem::Gb;
use crate::ram::{
    W_BOX_COUNT, W_BOX_MON_NICKS, W_BOX_MON_OT, W_BOX_MONS, W_PARTY_COUNT, W_PARTY_MON_NICKS, W_PARTY_MON_OT,
    W_PARTY_MONS, W_REMOVE_MON_FROM_BOX,
};

/// `NAME_LENGTH`.
const NAME_LENGTH: u16 = 11;
/// `PARTYMON_STRUCT_LENGTH`.
const PARTYMON_STRUCT_LENGTH: u16 = 44;
/// `BOXMON_STRUCT_LENGTH`.
const BOXMON_STRUCT_LENGTH: u16 = 33;
/// `wPartyMonNicksEnd`.
const W_PARTY_MON_NICKS_END: u16 = W_PARTY_MON_NICKS + 6 * NAME_LENGTH;
/// `wBoxMonNicksEnd`.
const W_BOX_MON_NICKS_END: u16 = W_BOX_MON_NICKS + 20 * NAME_LENGTH;

/// Usuwa Pokémona `wWhichPokemon` z drużyny (`wRemoveMonFromBox` = 0) albo z bieżącego pudełka: gatunki, OT,
/// struktury i przezwiska dalszych przesuwają się o jedno miejsce.
///
/// # Źródło asm
/// `home/move_mon.asm` → `RemovePokemon`; `engine/pokemon/remove_mon.asm` → `_RemovePokemon` (`.shiftMonSpeciesLoop`,
/// `.notRemovingLastMon`, `.shiftOTs`, `.shiftMonNicks`).
///
/// # Zgodność ze sprzętem
/// Jak w asm przesuwany jest cały obszar (także puste miejsca), a przy usuwaniu z ostatniego miejsca (6. albo 20.)
/// tylko pierwszy bajt OT staje się `$FF` — reszta danych zostaje.
///
/// # Uproszczenia
/// Pętla gatunków ograniczona do długości listy (w asm szuka `$FF` bez końca — przy uszkodzonej liście).
pub async fn remove_pokemon(gb: &mut Gb) {
    let from_box = gb.r8(W_REMOVE_MON_FROM_BOX) != 0;
    let (count, ots, mons, nicks, end, len, capacity) = if from_box {
        let end = W_BOX_MON_NICKS_END;
        (
            W_BOX_COUNT,
            W_BOX_MON_OT,
            W_BOX_MONS,
            W_BOX_MON_NICKS,
            end,
            BOXMON_STRUCT_LENGTH,
            20_u16,
        )
    } else {
        let end = W_PARTY_MON_NICKS_END;
        (
            W_PARTY_COUNT,
            W_PARTY_MON_OT,
            W_PARTY_MONS,
            W_PARTY_MON_NICKS,
            end,
            PARTYMON_STRUCT_LENGTH,
            6,
        )
    };
    let left = gb.r8(count).wrapping_sub(1);
    gb.w8(count, left);
    let which = u16::from(gb.wram.which_pokemon);
    for i in which..=capacity {
        let next = gb.r8(count + 2 + i);
        gb.w8(count + 1 + i, next);
        if next == 0xFF {
            break;
        }
    }
    let ot = ots + which * NAME_LENGTH;
    if which + 1 == capacity {
        gb.w8(ot, 0xFF);
        return;
    }
    copy_data_until(gb, ot + NAME_LENGTH, ot, nicks).await;
    let mon = mons + which * len;
    copy_data_until(gb, mon + len, mon, ots).await;
    let nick = nicks + which * NAME_LENGTH;
    copy_data_until(gb, nick + NAME_LENGTH, nick, end).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::{DivModel, tests::test_data};
    use std::future::Future as _;
    use std::pin::pin;
    use std::rc::Rc;
    use std::task::{Context, Poll, Waker};

    /// Drużyna albo pudełko z `n` Pokémonami: gatunek, OT, struktura i przezwisko `i` wypełnione liczbą `i + 1`.
    fn gb(from_box: bool, n: u8) -> Gb {
        let mut gb = Gb::after_init(Rc::default(), Rc::new(test_data()), DivModel::default());
        let (count, ots, mons, nicks, len) = if from_box {
            (
                W_BOX_COUNT,
                W_BOX_MON_OT,
                W_BOX_MONS,
                W_BOX_MON_NICKS,
                BOXMON_STRUCT_LENGTH,
            )
        } else {
            (
                W_PARTY_COUNT,
                W_PARTY_MON_OT,
                W_PARTY_MONS,
                W_PARTY_MON_NICKS,
                PARTYMON_STRUCT_LENGTH,
            )
        };
        gb.w8(count, n);
        for i in 0..n {
            let (at, value) = (u16::from(i), i + 1);
            gb.w8(count + 1 + at, value);
            gb.fill_mem(ots + at * NAME_LENGTH, NAME_LENGTH, value);
            gb.fill_mem(mons + at * len, len, value);
            gb.fill_mem(nicks + at * NAME_LENGTH, NAME_LENGTH, value);
        }
        gb.w8(count + 1 + u16::from(n), 0xFF);
        gb.w8(W_REMOVE_MON_FROM_BOX, u8::from(from_box));
        gb
    }

    /// Usuwa Pokémona `which` (bez klatek — poza trace'em `VBlank` nie przerywa).
    fn remove(gb: &mut Gb, which: u8) {
        gb.wram.which_pokemon = which;
        let mut future = pin!(remove_pokemon(gb));
        let mut context = Context::from_waker(Waker::noop());
        assert_eq!(future.as_mut().poll(&mut context), Poll::Ready(()));
    }

    #[test]
    fn srodkowy_z_pelnego_pudelka() {
        let mut gb = gb(true, 20);
        remove(&mut gb, 3);
        assert_eq!(gb.r8(W_BOX_COUNT), 19);
        for i in 0..19_u16 {
            let want = u8::try_from(if i < 3 { i + 1 } else { i + 2 }).unwrap();
            assert_eq!(gb.r8(W_BOX_COUNT + 1 + i), want, "gatunek {i}");
            for at in [
                W_BOX_MON_OT + i * NAME_LENGTH,
                W_BOX_MONS + i * BOXMON_STRUCT_LENGTH + 32,
                W_BOX_MON_NICKS + i * NAME_LENGTH + 10,
            ] {
                assert_eq!(gb.r8(at), want, "${at:04X}");
            }
        }
        assert_eq!(gb.r8(W_BOX_COUNT + 20), 0xFF);
    }

    #[test]
    fn ostatnie_miejsce_zostawia_dane() {
        for (from_box, n, count, ots, nicks) in [
            (true, 20_u8, W_BOX_COUNT, W_BOX_MON_OT, W_BOX_MON_NICKS),
            (false, 6, W_PARTY_COUNT, W_PARTY_MON_OT, W_PARTY_MON_NICKS),
        ] {
            let mut gb = gb(from_box, n);
            remove(&mut gb, n - 1);
            let last = u16::from(n - 1);
            assert_eq!(gb.r8(count), n - 1);
            assert_eq!(gb.r8(count + 1 + last), 0xFF);
            assert_eq!(gb.r8(ots + last * NAME_LENGTH), 0xFF);
            assert_eq!(gb.r8(ots + last * NAME_LENGTH + 1), n);
            assert_eq!(gb.r8(nicks + last * NAME_LENGTH), n);
        }
    }

    /// Uszkodzona lista (bez `$FF`, numer poza listą) nie zapętla się i nie panikuje.
    #[test]
    fn uszkodzona_lista() {
        let mut gb = gb(true, 20);
        gb.w8(W_BOX_COUNT + 21, 1);
        for which in [0, 19, 20, 200, 255] {
            remove(&mut gb, which);
        }
    }
}
