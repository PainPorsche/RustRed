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
/// Gałąź SGB (`PrepareSuperNintendoVRAMTransfer`, `CopyGfxToSuperNintendoVRAM`) — nie odtwarzana; opcja #25 BEST
/// (R34) koloruje obraz po stronie hosta ([`set_pal_overworld`]).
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

/// Numer palety SGB (`PAL_*`) dla bieżącej mapy, jak wybiera ją `SetPal_Overworld` (opcja #25 BEST, ETAP R34).
///
/// # Źródło asm
/// `engine/gfx/palettes.asm` → `SetPal_Overworld`: tileset `CEMETERY` → `PAL_GRAYMON`, `CAVERN` → `PAL_CAVE`;
/// mapy od `FIRST_INDOOR_MAP`: Cerulean Cave i `BRUNOS_ROOM` → `PAL_CAVE`, `LORELEIS_ROOM` → 1 (`xor a` + `inc a`),
/// pozostałe budynki i lochy — paleta `wLastMap`; miasto (`< NUM_CITY_MAPS`) → numer mapy + 1, inaczej `PAL_ROUTE`.
///
/// # Zgodność ze sprzętem
/// Port odtwarza DMG (`wOnSGB = 0`): gra nie wysyła pakietów `PAL_SET`, a funkcja niczego nie zapisuje — tylko
/// wylicza numer, którego SGB użyłby dla całego ekranu (`BlkPacket_WholeScreen`).
///
/// # Uproszczenia
/// Jak w PyRed (`sgb.py`): jedna paleta mapy na cały ekran także w walce i menu; pakiety innych ekranów (walka,
/// Pokédex, ekran tytułowy) nie są odtwarzane.
#[must_use]
pub fn set_pal_overworld(gb: &Gb) -> u8 {
    let s = &gb.data.sgb;
    let w = &gb.wram;
    let tileset = w.cur_map_tileset;
    if tileset == s.cemetery {
        return s.pal_graymon;
    }
    if tileset == s.cavern {
        return s.pal_cave;
    }
    let mut map = w.cur_map;
    if map >= s.first_indoor_map {
        if (s.cerulean_cave_2f..=s.cerulean_cave_1f).contains(&map) || map == s.brunos_room {
            return s.pal_cave;
        }
        if map == s.loreleis_room {
            return 1;
        }
        // .normalDungeonOrBuilding
        map = w.last_map;
    }
    if map < s.num_city_maps {
        map.wrapping_add(1)
    } else {
        s.pal_route
    }
}

/// Kolory RGB (8 bitów na kanał) palety SGB bieżącej mapy dla odcieni DMG 0–3; `None`, gdy danych SGB brak.
///
/// Kanał 5-bitowy `c` → `round(c · 255 / 31)` (jak PyRed `sgb.py`).
#[must_use]
pub fn sgb_colors(gb: &Gb) -> Option<[[u8; 3]; 4]> {
    let palette = gb.data.sgb.palettes.get(usize::from(set_pal_overworld(gb)))?;
    let convert = |c: u8| u8::try_from((u16::from(c.min(31)) * 255 + 15) / 31).unwrap_or(u8::MAX);
    Some(palette.map(|rgb| rgb.map(convert)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::SgbData;
    use crate::mem::tests::{test_data, test_gb};
    use std::rc::Rc;

    fn gb() -> Gb {
        let mut data = test_data();
        data.sgb = SgbData {
            palettes: (0..36_u8)
                .map(|i| [[31, 31, 31], [i, 0, 0], [0, 0, 0], [0, 0, 0]])
                .collect(),
            pal_route: 0,
            pal_graymon: 0x19,
            pal_cave: 0x23,
            cemetery: 15,
            cavern: 17,
            num_city_maps: 11,
            first_indoor_map: 0x25,
            cerulean_cave_2f: 0xE2,
            cerulean_cave_1f: 0xE4,
            loreleis_room: 0xF5,
            brunos_room: 0xF6,
        };
        let mut gb = test_gb();
        gb.data = Rc::new(data);
        gb
    }

    #[test]
    fn paleta_jak_set_pal_overworld() {
        let mut gb = gb();
        gb.wram.cur_map = 0; // Pallet Town
        assert_eq!(set_pal_overworld(&gb), 1);
        gb.wram.cur_map = 0x0C; // Route 1
        assert_eq!(set_pal_overworld(&gb), 0);
        gb.wram.cur_map = 0x28; // laboratorium Oaka — paleta wLastMap
        gb.wram.last_map = 1; // Viridian City
        assert_eq!(set_pal_overworld(&gb), 2);
        gb.wram.last_map = 0x0D; // trasa
        assert_eq!(set_pal_overworld(&gb), 0);
        gb.wram.cur_map = 0xE3; // Cerulean Cave
        assert_eq!(set_pal_overworld(&gb), 0x23);
        gb.wram.cur_map = 0xF6;
        assert_eq!(set_pal_overworld(&gb), 0x23);
        gb.wram.cur_map = 0xF5;
        assert_eq!(set_pal_overworld(&gb), 1);
        gb.wram.cur_map_tileset = 15;
        assert_eq!(set_pal_overworld(&gb), 0x19);
        gb.wram.cur_map_tileset = 17;
        assert_eq!(set_pal_overworld(&gb), 0x23);
    }

    #[test]
    fn kolory_8_bitow() {
        let mut gb = gb();
        gb.wram.cur_map = 0;
        let kolory = sgb_colors(&gb).unwrap();
        assert_eq!(kolory[0], [255, 255, 255]);
        assert_eq!(kolory[1][0], 8); // 1 · 255 / 31 = 8,2
        gb.data = Rc::new(test_data());
        assert_eq!(sgb_colors(&gb), None);
    }
}
