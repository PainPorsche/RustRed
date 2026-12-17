//! `home/move_mon.asm`: `CopyDataUntil` (ETAP R38). `CalcStats`/`CalcStat` są w [`crate::engine::pokemon`].

use crate::home::update_sprites::{oracle, work_vblank};
use crate::mem::Gb;

/// Kopiuje bajty `[hl, bc)` pod `de` (rosnąco, więc przesunięcie w dół może się nakładać).
///
/// # Źródło asm
/// `home/move_mon.asm` → `CopyDataUntil`.
///
/// # Zgodność ze sprzętem
/// `VBlank` może wypaść przed dowolnym bajtem — w testach z wyroczni `# pc` (DE i przesunięcie PC: `+2` = bajt już
/// zapisany, przed `inc de`), w grze bez (całe przesunięcie pudełka to najwyżej pół klatki).
///
/// # Uproszczenia
/// Przy `hl` za `bc` (uszkodzona lista) nic nie kopiuje — asm nadpisałby całą pamięć.
pub async fn copy_data_until(gb: &mut Gb, hl: u16, de: u16, bc: u16) {
    for i in 0..=bc.saturating_sub(hl) {
        let target = de.wrapping_add(i);
        let hit = oracle(gb).is_some_and(|(label, source, regs)| {
            let next = regs.map(|(_, at, offset)| at.wrapping_add(u16::from(offset == 2)));
            // HL odróżnia kopię tego obszaru od innych o tym samym celu.
            label == "CopyDataUntil"
                && next == Some(target)
                && source.wrapping_sub(target) <= hl.wrapping_sub(de) + 1
        });
        if hit {
            work_vblank(gb, false).await;
        }
        if hl.wrapping_add(i) >= bc {
            break;
        }
        let byte = gb.r8(hl.wrapping_add(i));
        gb.w8(target, byte);
    }
}
