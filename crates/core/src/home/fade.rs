//! `home/fade.asm`: `LoadGBPal` i stopniowe ściemnianie/rozjaśnianie (np. przy drzwiach).

use crate::home::delay::delay_frames;
use crate::mem::Gb;

/// Przesunięcie `FadePal4` od `FadePal1` w bajtach (każda paleta to 3 bajty: `rBGP`, `rOBP0`, `rOBP1`).
const FADE_PAL4: usize = 3 * 3;

/// Ustawia `rBGP`, `rOBP0`, `rOBP1` z trzech bajtów tabeli `FadePal*` zaczynających się pod `offset`.
///
/// Zwraca `false` (i nic nie zmienia), gdy `offset` wychodzi poza tabelę.
fn set_from_table(gb: &mut Gb, offset: usize) -> bool {
    let table = gb.data.fade_palettes;
    let (Some(bgp), Some(obp0), Some(obp1)) = (
        table.byte(offset),
        offset.checked_add(1).and_then(|o| table.byte(o)),
        offset.checked_add(2).and_then(|o| table.byte(o)),
    ) else {
        return false;
    };
    gb.io.bgp = bgp;
    gb.io.obp0 = obp0;
    gb.io.obp1 = obp1;
    true
}

/// Ładuje palety mapy: `FadePal4` cofnięte o `wMapPalOffset` bajtów (ciemne jaskinie bez Flash).
///
/// # Źródło asm
/// `home/fade.asm` → `LoadGBPal` (`ld hl, FadePal4` / `sub b` z pożyczką do `h` / trzy `ld a, [hli]`).
///
/// # Zgodność ze sprzętem
/// W grze `wMapPalOffset` to 0 (`FadePal4`) albo 6 (`FadePal2`, ciemna mapa).
///
/// # Uproszczenia
/// Przesunięcie większe niż 9 w oryginale czyta bajty kodu leżące przed `FadePal1` — tego nie da się odtworzyć
/// bez ROM-u, więc palety zostają wtedy bez zmian (gra nigdy nie ustawia takiej wartości).
pub fn load_gb_pal(gb: &mut Gb) {
    if let Some(offset) = FADE_PAL4.checked_sub(usize::from(gb.wram.map_pal_offset)) {
        set_from_table(gb, offset);
    }
}

/// Wspólna pętla rozjaśniania/ściemniania: `steps` palet od `start`, co krok `step` bajtów, po 8 klatek.
///
/// # Źródło asm
/// `home/fade.asm` → `GBFadeIncCommon` (kierunek w przód, `[hli]`) i `GBFadeDecCommon` (wstecz, `[hld]`, czyta
/// najpierw `rOBP1`, potem `rOBP0`, `rBGP` — efekt ten sam: kolejne całe palety).
async fn fade_common(gb: &mut Gb, start: usize, steps: u8, forward: bool) {
    let mut offset = start;
    for _ in 0..steps {
        set_from_table(gb, offset);
        delay_frames(gb, 8).await; // ld c, 8 / call DelayFrames
        offset = if forward {
            offset.saturating_add(3)
        } else {
            offset.saturating_sub(3)
        };
    }
}

/// Rozjaśnia z czerni: `FadePal1` → `FadePal4`, po 8 klatek (razem 32).
///
/// # Źródło asm
/// `home/fade.asm` → `GBFadeInFromBlack` (`ld hl, FadePal1` / `ld b, 4` / `GBFadeIncCommon`).
///
/// # Uproszczenia
/// Brak.
pub async fn gb_fade_in_from_black(gb: &mut Gb) {
    fade_common(gb, 0, 4, true).await;
}

/// Wybiela: `FadePal6` → `FadePal8`, po 8 klatek (razem 24).
///
/// # Źródło asm
/// `home/fade.asm` → `GBFadeOutToWhite` (`ld hl, FadePal6` / `ld b, 3` / `GBFadeIncCommon`).
///
/// # Uproszczenia
/// Brak.
pub async fn gb_fade_out_to_white(gb: &mut Gb) {
    fade_common(gb, 5 * 3, 3, true).await;
}

/// Ściemnia do czerni: `FadePal4` → `FadePal1`, po 8 klatek (razem 32) — np. przy wejściu w drzwi.
///
/// # Źródło asm
/// `home/fade.asm` → `GBFadeOutToBlack` (`ld hl, FadePal4 + 2` / `ld b, 4` / `GBFadeDecCommon`).
///
/// # Uproszczenia
/// Brak.
pub async fn gb_fade_out_to_black(gb: &mut Gb) {
    fade_common(gb, FADE_PAL4, 4, false).await;
}

/// Rozjaśnia z bieli: `FadePal7` → `FadePal5`, po 8 klatek (razem 24).
///
/// # Źródło asm
/// `home/fade.asm` → `GBFadeInFromWhite` (`ld hl, FadePal7 + 2` / `ld b, 3` / `GBFadeDecCommon`).
///
/// # Uproszczenia
/// Brak.
pub async fn gb_fade_in_from_white(gb: &mut Gb) {
    fade_common(gb, 6 * 3, 3, false).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec::{Step, Task};
    use crate::mem::tests::test_gb;

    /// Wartość `rBGP` dla `FadePalN` (1–8) z danych testowych.
    fn bgp_of(n: usize) -> u8 {
        crate::mem::tests::test_data().fade_palettes.0[(n - 1) * 3]
    }

    /// Uruchamia fade i zwraca `rBGP` w kolejnych przerwaniach VBlank (z rejestratora).
    fn bgp_per_frame(which: u8) -> Vec<u8> {
        let mut gb = test_gb();
        gb.start_trace(&["rBGP"]);
        {
            let mut task = Task::new(async {
                match which {
                    0 => gb_fade_out_to_black(&mut gb).await,
                    1 => gb_fade_in_from_black(&mut gb).await,
                    2 => gb_fade_out_to_white(&mut gb).await,
                    _ => gb_fade_in_from_white(&mut gb).await,
                }
                Ok(())
            });
            while task.step() == Step::Running {}
        }
        gb.trace.map_or_else(Vec::new, |t| {
            t.rows
                .into_iter()
                .filter_map(|row| row[0].and_then(|v| u8::try_from(v).ok()))
                .collect()
        })
    }

    /// Oczekiwany przebieg: każda paleta z listy przez 8 klatek.
    fn expected(pals: &[usize]) -> Vec<u8> {
        pals.iter()
            .flat_map(|&n| std::iter::repeat_n(bgp_of(n), 8))
            .collect()
    }

    #[test]
    fn sciemnianie_do_czerni_4_palety_po_8_klatek() {
        assert_eq!(bgp_per_frame(0), expected(&[4, 3, 2, 1]));
    }

    #[test]
    fn rozjasnianie_z_czerni() {
        assert_eq!(bgp_per_frame(1), expected(&[1, 2, 3, 4]));
    }

    #[test]
    fn wybielanie_i_rozjasnianie_z_bieli() {
        assert_eq!(bgp_per_frame(2), expected(&[6, 7, 8]));
        assert_eq!(bgp_per_frame(3), expected(&[7, 6, 5]));
    }

    #[test]
    fn po_sciemnieniu_wszystkie_palety_czarne() {
        let mut gb = test_gb();
        {
            let mut task = Task::new(async {
                gb_fade_out_to_black(&mut gb).await;
                Ok(())
            });
            while task.step() == Step::Running {}
        }
        assert_eq!((gb.io.bgp, gb.io.obp0, gb.io.obp1), (0xFF, 0xFF, 0xFF));
    }

    #[test]
    fn load_gb_pal_z_przesunieciem() {
        let mut gb = test_gb();
        load_gb_pal(&mut gb);
        assert_eq!(gb.io.bgp, bgp_of(4));
        gb.wram.map_pal_offset = 6;
        load_gb_pal(&mut gb);
        assert_eq!(gb.io.bgp, bgp_of(2));
        // Poza tabelą: bez zmian, bez paniki.
        gb.wram.map_pal_offset = 12;
        load_gb_pal(&mut gb);
        assert_eq!(gb.io.bgp, bgp_of(2));
    }
}
