//! `engine/math/bcd.asm`: dodawanie liczb BCD (ETAP R12: pieniądze z Pay Day).

use crate::mem::Gb;

/// `adc` + `daa`: suma dwóch bajtów BCD z przeniesieniem; zwraca (wynik, przeniesienie).
#[must_use]
pub fn add_bcd_byte(a: u8, b: u8, carry: bool) -> (u8, bool) {
    let c = u16::from(carry);
    let sum = u16::from(a) + u16::from(b) + c;
    let half = u16::from(a & 0x0F) + u16::from(b & 0x0F) + c > 0x0F;
    let mut out_carry = sum > 0xFF;
    let raw = sum.to_le_bytes()[0];
    let mut correction = 0_u8;
    if half || raw & 0x0F > 9 {
        correction |= 0x06;
    }
    if out_carry || raw > 0x99 {
        correction |= 0x60;
        out_carry = true;
    }
    (raw.wrapping_add(correction), out_carry)
}

/// Dodaje liczbę BCD o długości `c` bajtów kończącą się pod `hl` do liczby kończącej się pod `de` (wynik w `de`);
/// przy przepełnieniu wpisuje 99…99.
///
/// # Źródło asm
/// `engine/math/bcd.asm` → `AddBCDPredef`, `AddBCD` (`.add`, `.fill`, `.done`).
pub fn add_bcd(gb: &mut Gb, de: u16, hl: u16, c: u8) {
    let mut carry = false;
    for i in 0..u16::from(c) {
        let (d, h) = (de.wrapping_sub(i), hl.wrapping_sub(i));
        let (value, out) = add_bcd_byte(gb.r8(d), gb.r8(h), carry);
        gb.w8(d, value);
        carry = out;
    }
    if carry {
        let start = de.wrapping_sub(u16::from(c)).wrapping_add(1);
        for i in 0..u16::from(c) {
            gb.w8(start.wrapping_add(i), 0x99);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::add_bcd_byte;

    #[test]
    fn daa_po_adc() {
        assert_eq!(add_bcd_byte(0x09, 0x01, false), (0x10, false));
        assert_eq!(add_bcd_byte(0x99, 0x01, false), (0x00, true));
        assert_eq!(add_bcd_byte(0x45, 0x55, true), (0x01, true));
        assert_eq!(add_bcd_byte(0x18, 0x18, false), (0x36, false));
    }
}
