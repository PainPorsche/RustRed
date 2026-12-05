//! `engine/gfx/hp_bar.asm` i `home/pokemon.asm`: długość i rysowanie paska HP (ETAP R9a).

use crate::home::text::poke;
use crate::mem::Gb;
use crate::ram::W_HP_BAR_TYPE;

/// Liczba pikseli paska HP (48 = pełny) dla HP `bc` przy maksimum `de`, najmniej 1.
///
/// # Źródło asm
/// `engine/gfx/hp_bar.asm` → `GetHPBarLength` (`bc × 48 / de`; przy `de` > 255 obie wartości dzielone przez 4,
/// wynik — młodszy bajt ilorazu).
///
/// # Uproszczenia
/// Zmienne robocze `hMultiplicand`, `hDivisor` nie są zapisywane.
#[must_use]
pub fn get_hp_bar_length(bc: u16, de: u16) -> u8 {
    let mut product = u32::from(bc) * 48;
    let mut divisor = de;
    if de > 0xFF {
        divisor = de >> 2;
        product = (product & 0xFFFF) >> 2;
    }
    let divisor = u32::from(divisor & 0xFF);
    let e = product.checked_div(divisor).unwrap_or(0) & 0xFF;
    if e == 0 { 1 } else { u8::try_from(e).unwrap_or(1) }
}

/// Rysuje pasek HP: „HP:”, `d` kafelków paska wypełnionych do `e` pikseli (przy `e` = 0 i `c` ≠ 0 — 1 piksel)
/// i prawy koniec zależny od `wHPBarType`.
///
/// # Źródło asm
/// `home/pokemon.asm` → `DrawHPBar` (`.draw`, `.ok`, `.fill`, `.partial`).
///
/// # Uproszczenia
/// Brak.
pub fn draw_hp_bar(gb: &mut Gb, hl: u16, d: u8, e: u8, c: u8) {
    let Some((at, e)) = draw_hp_bar_base(gb, hl, d, e, c) else {
        return;
    };
    fill_hp_bar(gb, at, e);
}

/// [`draw_hp_bar`] z możliwym VBlank w pętli `.fill` / `.partial` przed kafelkiem pod HL (wyrocznia `# pc`, ETAP R9b1,
/// `.partial` — ETAP R11; w grze bez VBlank).
pub async fn draw_hp_bar_split(gb: &mut Gb, hl: u16, d: u8, e: u8, c: u8) {
    let Some((mut at, mut e)) = draw_hp_bar_base(gb, hl, d, e, c) else {
        return;
    };
    loop {
        crate::home::update_sprites::work_vblank_at_hl(gb, "DrawHPBar", at, false).await;
        if e < 8 {
            poke(gb, at, 0x63_u8.wrapping_add(e));
            return;
        }
        e -= 8;
        poke(gb, at, 0x6B);
        at = at.wrapping_add(1);
        if e == 0 {
            return;
        }
    }
}

/// Wypełnienie paska od `at` do `e` pikseli (`.fill`, `.partial`).
fn fill_hp_bar(gb: &mut Gb, mut at: u16, mut e: u8) {
    loop {
        if e < 8 {
            poke(gb, at, 0x63_u8.wrapping_add(e));
            return;
        }
        e -= 8;
        poke(gb, at, 0x6B);
        at = at.wrapping_add(1);
        if e == 0 {
            return;
        }
    }
}

/// „HP:”, puste kafelki i prawy koniec; `None`, gdy nic nie trzeba wypełniać, inaczej (pierwszy kafelek, piksele).
fn draw_hp_bar_base(gb: &mut Gb, hl: u16, d: u8, e: u8, c: u8) -> Option<(u16, u8)> {
    poke(gb, hl, 0x71); // „HP:”
    poke(gb, hl.wrapping_add(1), 0x62);
    let start = hl.wrapping_add(2);
    let mut at = start;
    for _ in 0..d {
        poke(gb, at, 0x63);
        at = at.wrapping_add(1);
    }
    let right = if gb.r8(W_HP_BAR_TYPE) == 1 { 0x6D } else { 0x6C };
    poke(gb, at, right);
    if e == 0 {
        return (c != 0).then_some((start, 1));
    }
    Some((start, e))
}

/// Kolor paska HP dla długości `e`: 0 = zielony (≥ 27), 1 = żółty (≥ 10), 2 = czerwony.
///
/// # Źródło asm
/// `home/palettes.asm` → `GetHealthBarColor`.
#[must_use]
pub const fn get_health_bar_color(e: u8) -> u8 {
    if e >= 27 {
        0
    } else if e >= 10 {
        1
    } else {
        2
    }
}

/// Czyta 16-bitową wartość little-endian (`wHPBar*`).
fn read_le(gb: &Gb, address: u16) -> u16 {
    u16::from_le_bytes([gb.r8(address), gb.r8(address.wrapping_add(1))])
}

/// Zapisuje 16-bitową wartość little-endian.
fn write_le(gb: &mut Gb, address: u16, value: u16) {
    let [lo, hi] = value.to_le_bytes();
    gb.w8(address, lo);
    gb.w8(address.wrapping_add(1), hi);
}

/// Animacja paska HP od `wHPBarOldHP` do `wHPBarNewHP` (po 1 HP; liczba HP gracza co klatkę, pasek po 2 klatki na
/// piksel), na końcu `Delay3`.
///
/// # Źródło asm
/// `engine/gfx/hp_bar.asm` → `UpdateHPBar2` (`.animateHPBarLoop`, `.HPIncrease`, `.animateHPBarDone`,
/// `.monFainted`), `UpdateHPBar_AnimateHPBar`, `UpdateHPBar_PrintHPNumber`, `UpdateHPBar_CalcOldNewHPBarPixels`,
/// `UpdateHPBar_CalcHPDifference`.
///
/// # Zgodność ze sprzętem
/// Rejestr `c` przekazywany do `DrawHPBar` jest odtworzony (młodszy bajt HP albo 3 po `PrintNumber`), bo decyduje
/// o jednym pikselu paska przy zerowej długości.
///
/// W menu drużyny (`BIT_PARTY_MENU_HP_BAR` w `hUILayoutFlags`, ETAP R20) liczba HP stoi na prawo od paska.
pub async fn update_hp_bar2(gb: &mut Gb, hl: u16) {
    use crate::ram::{
        W_HP_BAR_DELTA, W_HP_BAR_HP_DIFFERENCE, W_HP_BAR_MAX_HP, W_HP_BAR_NEW_HP, W_HP_BAR_OLD_HP,
    };
    let old = read_le(gb, W_HP_BAR_OLD_HP);
    let target = read_le(gb, W_HP_BAR_NEW_HP);
    let diff = old.abs_diff(target);
    gb.w8(W_HP_BAR_HP_DIFFERENCE, diff.to_be_bytes()[0]);
    gb.w8(W_HP_BAR_HP_DIFFERENCE + 1, diff.to_be_bytes()[1]);
    if old == target {
        return;
    }
    // PORSCHE (D82): znacznik dla przyspieszaczy hosta — pamięci gry nie zmienia.
    let poprzedni = gb.port.zacznij_odcinek(crate::port::Odcinek::PasekHp);
    let delta: u8 = if target < old { 0xFF } else { 1 };
    gb.w8(W_HP_BAR_DELTA, delta);
    // Długości paska: (nowe, stare) i rejestr `c` (młodszy bajt nowego HP).
    let pixels = |gb: &Gb| {
        let max = read_le(gb, W_HP_BAR_MAX_HP);
        let old = read_le(gb, W_HP_BAR_OLD_HP);
        let new = read_le(gb, W_HP_BAR_NEW_HP);
        (
            get_hp_bar_length(new, max),
            get_hp_bar_length(old, max),
            new.to_le_bytes()[0],
        )
    };
    loop {
        let current = read_le(gb, W_HP_BAR_OLD_HP);
        if current == target {
            break;
        }
        let next = if current > target {
            current - 1
        } else {
            current + 1
        };
        write_le(gb, W_HP_BAR_NEW_HP, next);
        // ETAP R12: VBlank bywa w `GetHPBarLength` (`Multiply` / `Divide`; wyrocznia `# pc`; w grze bez).
        for label in ["Multiply", "_Multiply", "Divide", "_Divide"] {
            crate::home::update_sprites::work_vblank_at(gb, label, false).await;
        }
        let (new_px, old_px, mut c) = pixels(gb);
        let count = if current > target {
            old_px.wrapping_sub(new_px)
        } else {
            new_px.wrapping_sub(old_px)
        };
        if print_hp_number(gb, hl).await {
            c = 3;
        }
        if count != 0 {
            animate_hp_bar(gb, hl, count, old_px, c, delta).await;
        }
        write_le(gb, W_HP_BAR_OLD_HP, next);
    }
    write_le(gb, W_HP_BAR_OLD_HP, target);
    write_le(gb, W_HP_BAR_NEW_HP, target);
    let (e, mut c) = if target == 0 {
        (0, current_low(gb))
    } else {
        let (new_px, _, c) = pixels(gb);
        (new_px, c)
    };
    if print_hp_number(gb, hl).await {
        c = 3;
    }
    animate_hp_bar(gb, hl, 1, e, c, delta).await;
    crate::home::palettes::delay3(gb).await;
    gb.port.zakoncz_odcinek(poprzedni);
}

/// Rejestr `c` po pętli zakończonej na HP 0 (młodszy bajt starego HP = 0).
fn current_low(gb: &Gb) -> u8 {
    gb.r8(crate::ram::W_HP_BAR_OLD_HP)
}

/// `UpdateHPBar_AnimateHPBar`: `count` razy pasek o długości `e` i 2 klatki, `e += delta` (stop przy ≥ 49).
async fn animate_hp_bar(gb: &mut Gb, hl: u16, count: u8, e: u8, c: u8, delta: u8) {
    let mut e = e;
    let mut count = count;
    loop {
        // ETAP R12: VBlank bywa przed krokiem paska (`.barAnimationLoop`, HL = pasek; wyrocznia `# pc`; w grze bez).
        crate::home::update_sprites::work_vblank_at_hl(gb, "UpdateHPBar_AnimateHPBar", hl, false).await;
        draw_hp_bar(gb, hl, 6, e, c);
        crate::home::delay::delay_frames(gb, 2).await;
        let next = e.wrapping_add(delta);
        if next >= 0x31 {
            return;
        }
        e = next;
        count = count.wrapping_sub(1);
        if count == 0 {
            return;
        }
    }
}

/// `UpdateHPBar_PrintHPNumber`: w HUD-zie gracza liczba HP pod paskiem i 1 klatka; `true` = wydrukowano (`bc` =
/// 2, 3).
async fn print_hp_number(gb: &mut Gb, hl: u16) -> bool {
    if gb.r8(W_HP_BAR_TYPE) == 0 {
        return false;
    }
    let value = read_le(gb, crate::ram::W_HP_BAR_OLD_HP);
    // ETAP R20: `wHPBarTempHP` = stare HP big-endian (dla `PrintNumber`).
    gb.w16be(crate::ram::W_HP_BAR_TEMP_HP, value);
    let party_menu = gb.r8(crate::ram::H_UI_LAYOUT_FLAGS)
        & (1 << crate::engine::items::item_effects::BIT_PARTY_MENU_HP_BAR)
        != 0;
    let at = hl.wrapping_add(if party_menu { 9 } else { 0x15 });
    for i in 0..3 {
        // ETAP R13: VBlank bywa w czyszczeniu pola (`.next`, HL = następny bajt; wyrocznia `# pc`; w grze bez).
        crate::home::update_sprites::work_vblank_at_hl(
            gb,
            "UpdateHPBar_PrintHPNumber.next",
            at.wrapping_add(i),
            false,
        )
        .await;
        poke(gb, at.wrapping_add(i), 0x7F);
    }
    // ETAP R13: VBlank bywa też w środku `PrintNumber` (wyrocznia `# pc`; w grze bez).
    crate::home::print_num::print_number_oracle(gb, at, u32::from(value), 3, 0).await;
    crate::home::vblank::delay_frame(gb).await;
    true
}
