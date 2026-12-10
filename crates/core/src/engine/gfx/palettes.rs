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
/// Gałąź SGB (`PrepareSuperNintendoVRAMTransfer`, `CopyGfxToSuperNintendoVRAM`) — opcja #25 w R28.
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

/// `ATTR_BLK_DATA` pakietu `BlkPacket_PartyMenu`: (sterowanie, palety wewnątrz / na brzegu / na zewnątrz, x1, y1,
/// x2, y2), jak w `data/sgb/sgb_packets.asm`.
const PARTY_MENU_BLK_DATA: [(u8, [u8; 3], [u8; 4]); 7] = [
    (0b110, [0, 0, 1], [1, 0, 2, 12]),
    (0b010, [0, 0, 0], [5, 1, 11, 1]),
    (0b010, [0, 0, 0], [5, 3, 11, 3]),
    (0b010, [0, 0, 0], [5, 5, 11, 5]),
    (0b010, [0, 0, 0], [5, 7, 11, 7]),
    (0b010, [0, 0, 0], [5, 9, 11, 9]),
    (0b010, [0, 0, 0], [5, 11, 11, 11]),
];

/// Kopiuje pakiet `ATTR_BLK` menu drużyny ($30 bajtów) do `wPartyMenuBlkPacket` — także na Game Boyu bez Super Game
/// Boya (kopia jest bezwarunkowa).
///
/// # Źródło asm
/// `engine/gfx/palettes.asm` → `InitPartyMenuBlkPacket`; `data/sgb/sgb_packets.asm` → `BlkPacket_PartyMenu`
/// (`ATTR_BLK 7`: bajt `$04 << 3 | 3`, liczba bloków; `ATTR_BLK_DATA`: sterowanie, palety `p0 | p1 << 2 | p2 << 4`,
/// współrzędne; `ds 4`).
pub fn init_party_menu_blk_packet(gb: &mut Gb) {
    let mut bytes = vec![(0x04 << 3) | 3, 7];
    for (control, [p0, p1, p2], corners) in PARTY_MENU_BLK_DATA {
        bytes.push(control);
        bytes.push(p0 | p1 << 2 | p2 << 4);
        bytes.extend_from_slice(&corners);
    }
    bytes.resize(0x30, 0);
    for (i, byte) in (0..).zip(bytes) {
        gb.w8(crate::ram::W_PARTY_MENU_BLK_PACKET.wrapping_add(i), byte);
    }
}
