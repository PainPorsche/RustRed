//! `engine/gfx/palettes.asm`: `LoadSGB`, `CheckSGB` — wykrycie Super Game Boya (ETAP R7a).

use crate::home::vblank::vblank_interrupt;
use crate::mem::Gb;

/// Przerwania `VBlank` w `CheckSGB` z wyłączonym odpytywaniem joypada (pakiet `MltReq2`, `Wait7000` × 10 i początek
/// `SendMltReq1Packet`) — z golden trace'u od włączenia konsoli (D48).
const CHECK_SGB_FRAMES_POLLING_OFF: u8 = 39;
/// Przerwania `VBlank` po zakończeniu ostatniego pakietu (`Wait7000` w `SendMltReq1Packet`).
const CHECK_SGB_FRAMES_POLLING_ON: u8 = 8;

/// Sprawdza, czy gra działa na SGB; na DMG zostawia `wOnSGB = 0` i wraca.
///
/// # Źródło asm
/// `engine/gfx/palettes.asm` → `LoadSGB` (`wOnSGB = 0`, `CheckSGB`, `ret nc`).
///
/// # Zgodność ze sprzętem
/// Port odtwarza DMG: `CheckSGB` zwraca „nie SGB”, więc obramowanie i palety SGB nie są wysyłane.
///
/// # Uproszczenia
/// Gałąź SGB (`PrepareSuperNintendoVRAMTransfer`, `CopyGfxToSuperNintendoVRAM`) — opcja #25 w R12.
pub async fn load_sgb(gb: &mut Gb) {
    gb.wram.on_sgb = 0;
    check_sgb(gb).await;
}

/// Wysyła pakiety `MLT_REQ` i czeka (`Wait7000`) — na DMG 47 klatek bez `DelayFrame`.
///
/// # Źródło asm
/// `engine/gfx/palettes.asm` → `CheckSGB`, `SendSGBPacket`, `SendMltReq1Packet`, `Wait7000` (63 000 cykli
/// pętli na wywołanie).
///
/// # Zgodność ze sprzętem
/// Pętle `Wait7000` nie czekają na VBlank, więc przerwania przychodzą w ich trakcie: najpierw 39 z
/// `hDisableJoypadPolling = 1` (VBlank nie czyta joypada), potem 8 po `xor a` na końcu `SendSGBPacket`.
///
/// # Uproszczenia
/// Port nie liczy cykli: liczby klatek pochodzą z golden trace'u; zapisy `rJOYP` nie są modelowane.
async fn check_sgb(gb: &mut Gb) {
    gb.hram.disable_joypad_polling = 1;
    for _ in 0..CHECK_SGB_FRAMES_POLLING_OFF {
        vblank_interrupt(gb).await;
    }
    gb.hram.disable_joypad_polling = 0;
    for _ in 0..CHECK_SGB_FRAMES_POLLING_ON {
        vblank_interrupt(gb).await;
    }
}
