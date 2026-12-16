//! Ukryte przedmioty i monety oraz maszyna lecząca Centrum Pokémon (ETAP R37).

use rustred_core::data::Tile;

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::text::{keyword, split_args, strip_comment};

/// `MAX_HIDDEN_ITEMS` (`flag_array` w `wObtainedHiddenItemsFlags`).
pub const MAX_HIDDEN_ITEMS: usize = 112;
/// `MAX_HIDDEN_COINS` (`flag_array` w `wObtainedHiddenCoinsFlags`).
pub const MAX_HIDDEN_COINS: usize = 16;
/// Wpisy `PokeCenterOAMData`: ekran maszyny i 6 Poké Balli.
pub const HEAL_MACHINE_SPRITES: usize = 7;
/// Kafelki `gfx/overworld/heal_machine.png`.
const HEAL_MACHINE_TILES: usize = 2;

/// Tabela `HiddenItemCoords` albo `HiddenCoinCoords`: (mapa, Y, X) z wierszy `makro MAPA, x, y`; numer wpisu = numer
/// flagi.
///
/// # Źródło asm
/// `data/events/hidden_item_coords.asm` (makro `hidden_item`), `data/events/hidden_coins.asm` (`hidden_coin`).
///
/// # Errors
/// Zła liczba argumentów, nieznana mapa, wartość poza bajtem, pusta tabela albo więcej wpisów niż `limit`.
pub fn read_hidden_coords(
    text: &str,
    makro: &str,
    limit: usize,
    consts: &Constants,
    file: &str,
) -> AsmResult<Vec<[u8; 3]>> {
    let invalid = |what: String| AsmError::from(ErrorKind::Invalid(what)).in_file(file);
    let mut out = Vec::new();
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        if word != makro {
            continue;
        }
        let args = split_args(args);
        let &[map, x, y] = args.as_slice() else {
            return Err(invalid(format!("{makro}: oczekiwano 3 argumentów")));
        };
        let byte = |e: &str| -> AsmResult<u8> {
            let value = consts.eval(e).map_err(|e| e.in_file(file))?;
            u8::try_from(value).map_err(|_| invalid(format!("{makro} {e} poza bajtem")))
        };
        if out.len() >= limit {
            return Err(invalid(format!("{makro}: więcej niż {limit} wpisów")));
        }
        out.push([byte(map)?, byte(y)?, byte(x)?]);
    }
    if out.is_empty() {
        return Err(invalid(format!("{makro}: brak wpisów")));
    }
    Ok(out)
}

/// Trzy kafelki, które `AnimateHealingMachine` kopiuje do VRAM: dwa z grafiki i trzeci z bajtów `PokeCenterOAMData`
/// tuż za nią („3 ; should be 2” w asm).
///
/// # Źródło asm
/// `engine/overworld/healing_machine.asm` → `PokeCenterFlashingMonitorAndHealBall`, `PokeCenterOAMData`.
///
/// # Errors
/// Inna liczba kafelków grafiki albo wpisów OAM.
pub fn heal_machine_tiles(graphics: Vec<Tile>, oam: &[[u8; 4]], file: &str) -> AsmResult<Vec<Tile>> {
    if graphics.len() != HEAL_MACHINE_TILES || oam.len() != HEAL_MACHINE_SPRITES {
        return Err(
            AsmError::from(ErrorKind::Invalid("grafika albo OAM maszyny leczącej".into())).in_file(file),
        );
    }
    let mut tiles = graphics;
    let after: Vec<u8> = oam.iter().flatten().copied().take(16).collect();
    tiles.extend(crate::image::tiles_from_2bpp(&after));
    Ok(tiles)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Stałe z jedną mapą.
    fn stale() -> Constants {
        let mut consts = Constants::new();
        consts.read("DEF MAPA EQU $33\n").unwrap();
        consts
    }

    #[test]
    fn wspolrzedne_w_kolejnosci_mapa_y_x() {
        let text = "MACRO hidden_item\n\tdb \\1, \\3, \\2\nENDM\nX:\n\thidden_item MAPA, 1, 18\n\thidden_item MAPA, 16, 42 ; inaccessible\n\tdb -1 ; end\n";
        let coords = read_hidden_coords(text, "hidden_item", 2, &stale(), "t").unwrap();
        assert_eq!(coords, [[0x33, 18, 1], [0x33, 42, 16]]);
        assert!(read_hidden_coords(text, "hidden_item", 1, &stale(), "t").is_err());
        assert!(read_hidden_coords(text, "hidden_coin", 2, &stale(), "t").is_err());
        for zly in [
            "\thidden_item MAPA, 1\n",
            "\thidden_item MAPA, 1, 256\n",
            "\thidden_item INNA, 1, 2\n",
        ] {
            assert!(
                read_hidden_coords(zly, "hidden_item", 2, &stale(), "t").is_err(),
                "{zly}"
            );
        }
    }

    #[test]
    fn trzeci_kafelek_z_bajtow_oam() {
        let oam = [[0x80, 0, 0, 0]; HEAL_MACHINE_SPRITES];
        let tiles = heal_machine_tiles(vec![[0; 64]; 2], &oam, "t").unwrap();
        assert_eq!(tiles.len(), 3);
        assert_eq!(
            (tiles[2][0], tiles[2][1], tiles[2][8], tiles[2][16]),
            (1, 0, 0, 1)
        );
        assert!(heal_machine_tiles(vec![[0; 64]; 3], &oam, "t").is_err());
        assert!(heal_machine_tiles(vec![[0; 64]; 2], &oam[1..], "t").is_err());
    }

    proptest! {
        #[test]
        fn wspolrzedne_bez_paniki(text in "(\\thidden_item [A-Z0-9$, -]{0,16}\n|.{0,20}\n){0,20}") {
            let _ = read_hidden_coords(&text, "hidden_item", MAX_HIDDEN_ITEMS, &stale(), "t");
        }
    }
}
