//! `home/random.asm`: `Random`.

use crate::engine::math::random::random_;
use crate::mem::Gb;

/// Zwraca losowy bajt (`hRandomAdd` po `Random_`).
///
/// # Źródło asm
/// `home/random.asm` → `Random` (`push hl/de/bc`, `farcall Random_`, `ldh a, [hRandomAdd]`).
///
/// # Zgodność ze sprzętem
/// `farcall` i `Bankswitch` nie zmieniają flag przed skokiem do `Random_`, więc `carry_in` to flaga C z kodu
/// wywołującego `Random`. Do walk służy osobne `BattleRandom` (port w etapie walki).
///
/// # Uproszczenia
/// Jak w [`random_`]. W testach zgodności wynik zastępuje kolejna para z golden trace'u
/// ([`crate::mem::RandomScript`], D11) — każde wywołanie (VBlank, NPC) bierze następną.
pub fn random(gb: &mut Gb, carry_in: bool) -> u8 {
    random_with_carry(gb, carry_in).0
}

/// Jak [`random`], ale zwraca też flagę C po `Random_` (dla dwóch wywołań pod rząd, np. DV w `AddPartyMon`).
///
/// # Źródło asm
/// `home/random.asm` → `Random` (`ldh a, [hRandomAdd]` nie zmienia flag).
pub fn random_with_carry(gb: &mut Gb, carry_in: bool) -> (u8, bool) {
    let carry = random_(gb, carry_in);
    if let Some(script) = gb.random_script.as_mut()
        && let Some(&(add, sub)) = script.values.get(script.next)
    {
        script.next += 1;
        gb.hram.random_add = add;
        gb.hram.random_sub = sub;
    }
    (gb.hram.random_add, carry)
}
