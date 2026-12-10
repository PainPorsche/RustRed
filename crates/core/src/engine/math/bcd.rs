//! `engine/math/bcd.asm`: dodawanie, odejmowanie i dzielenie liczb BCD (ETAP R12: pieniądze z Pay Day; ETAP R27:
//! sklep).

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

/// `sbc` + `daa`: różnica dwóch bajtów BCD z pożyczką; zwraca (wynik, pożyczka).
#[must_use]
pub fn sub_bcd_byte(a: u8, b: u8, borrow: bool) -> (u8, bool) {
    let c = u8::from(borrow);
    let half = u16::from(a & 0x0F) < u16::from(b & 0x0F) + u16::from(c);
    let out_borrow = u16::from(a) < u16::from(b) + u16::from(c);
    let mut raw = a.wrapping_sub(b).wrapping_sub(c);
    if half {
        raw = raw.wrapping_sub(0x06);
    }
    if out_borrow {
        raw = raw.wrapping_sub(0x60);
    }
    (raw, out_borrow)
}

/// Odejmuje liczbę BCD o długości `c` bajtów kończącą się pod `hl` od liczby kończącej się pod `de` (wynik w `de`);
/// przy wyniku ujemnym wpisuje 00…00 i zwraca `true` (carry).
///
/// # Źródło asm
/// `engine/math/bcd.asm` → `SubBCDPredef`, `SubBCD` (`.sub`, `.fill`, `scf`, `.done`).
pub fn sub_bcd(gb: &mut Gb, de: u16, hl: u16, c: u8) -> bool {
    let mut borrow = false;
    for i in 0..u16::from(c) {
        let (d, h) = (de.wrapping_sub(i), hl.wrapping_sub(i));
        let (value, out) = sub_bcd_byte(gb.r8(d), gb.r8(h), borrow);
        gb.w8(d, value);
        borrow = out;
    }
    if borrow {
        let start = de.wrapping_sub(u16::from(c)).wrapping_add(1);
        for i in 0..u16::from(c) {
            gb.w8(start.wrapping_add(i), 0);
        }
    }
    borrow
}

/// `hMoney` (3 bajty BCD — dzielna, po dzieleniu reszta).
pub const H_MONEY: u16 = 0xFF9F;
/// `hDivideBCDDivisor` = `hDivideBCDQuotient` (3 bajty BCD).
pub const H_DIVIDE_BCD_DIVISOR: u16 = 0xFFA2;
/// `hDivideBCDBuffer` (3 bajty BCD).
pub const H_DIVIDE_BCD_BUFFER: u16 = 0xFFA5;

/// Dzieli `hMoney` przez `hDivideBCDDivisor` (BCD, 3 bajty): iloraz w `hDivideBCDQuotient`, reszta w `hMoney`,
/// w `hDivideBCDBuffer` iloraz przesunięty o liczbę cyfr dzielnika bez jednej (jak cyfry w długim dzieleniu).
///
/// # Źródło asm
/// `engine/math/bcd.asm` → `DivideBCDPredef3`, `DivideBCD` (`.mulBy10Loop`, `.next`, `.next2`,
/// `.divResultBy10loop`), `DivideBCD_divDivisorBy10`, `DivideBCD_getNextDigit`.
///
/// # Zgodność ze sprzętem
/// Stan HRAM po dzieleniu jak w oryginale (iloraz, bufor, reszta).
///
/// # Uproszczenia
/// Kroki pośrednie (mnożenie dzielnika przez 10, `SubBCD`) liczone od razu; dzielnik 0 (w asm pętla bez końca)
/// zostawia dzielną bez zmian i iloraz 0.
pub fn divide_bcd(gb: &mut Gb) {
    let read = |gb: &Gb, at: u16| [gb.r8(at), gb.r8(at + 1), gb.r8(at + 2)];
    let money = bcd_to_number(read(gb, H_MONEY));
    let divisor = bcd_to_number(read(gb, H_DIVIDE_BCD_DIVISOR));
    let (quotient, remainder) = money
        .checked_div(divisor)
        .map_or((0, money), |q| (q, money % divisor));
    let digits = divisor.max(1).ilog10();
    let buffer = quotient.saturating_mul(10_u32.pow(digits)) % 1_000_000;
    for (i, ((q, b), r)) in (0_u16..).zip(
        number_to_bcd(quotient)
            .into_iter()
            .zip(number_to_bcd(buffer))
            .zip(number_to_bcd(remainder)),
    ) {
        gb.w8(H_DIVIDE_BCD_DIVISOR + i, q);
        gb.w8(H_DIVIDE_BCD_BUFFER + i, b);
        gb.w8(H_MONEY + i, r);
    }
}

/// Liczba z 3 bajtów BCD (cyfry spoza 0–9 liczone jak w arytmetyce: nibble × waga).
#[must_use]
pub fn bcd_to_number(bcd: [u8; 3]) -> u32 {
    bcd.iter().fold(0, |acc, b| {
        acc * 100 + u32::from(b >> 4) * 10 + u32::from(b & 0x0F)
    })
}

/// 3 bajty BCD z liczby (do 999999).
#[must_use]
pub fn number_to_bcd(mut value: u32) -> [u8; 3] {
    let mut out = [0_u8; 3];
    for byte in out.iter_mut().rev() {
        let low = value % 10;
        let high = (value / 10) % 10;
        value /= 100;
        *byte = u8::try_from(high << 4 | low).unwrap_or(0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{add_bcd_byte, bcd_to_number, number_to_bcd, sub_bcd_byte};

    #[test]
    fn polowa_pieniedzy_w_bcd() {
        assert_eq!(bcd_to_number([0x00, 0x31, 0x75]), 3175);
        assert_eq!(number_to_bcd(3175 / 2), [0x00, 0x15, 0x87]);
        assert_eq!(number_to_bcd(999_999), [0x99, 0x99, 0x99]);
        assert_eq!(number_to_bcd(0), [0, 0, 0]);
    }

    #[test]
    fn das_po_sbc() {
        assert_eq!(sub_bcd_byte(0x10, 0x01, false), (0x09, false));
        assert_eq!(sub_bcd_byte(0x00, 0x01, false), (0x99, true));
        assert_eq!(sub_bcd_byte(0x45, 0x45, true), (0x99, true));
        assert_eq!(sub_bcd_byte(0x30, 0x02, true), (0x27, false));
    }

    #[test]
    fn daa_po_adc() {
        assert_eq!(add_bcd_byte(0x09, 0x01, false), (0x10, false));
        assert_eq!(add_bcd_byte(0x99, 0x01, false), (0x00, true));
        assert_eq!(add_bcd_byte(0x45, 0x55, true), (0x01, true));
        assert_eq!(add_bcd_byte(0x18, 0x18, false), (0x36, false));
    }
}
