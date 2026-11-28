//! Grafiki PNG z pokered → kafelki 8×8 z indeksami kolorów 0–3 (tak, jak `rgbgfx` robi z nich `.2bpp`).

use std::io::Cursor;

use rustred_core::data::Tile;

use crate::error::{AsmResult, ErrorKind};

/// Największy przyjmowany bok obrazka w pikselach.
const MAX_SIDE: u32 = 1024;
/// Limit pamięci dekodera PNG (bajty po rozpakowaniu).
const DECODE_LIMIT: usize = 4 * 1024 * 1024;

/// Obrazek jako indeksy kolorów 0–3 (0 = biały, 3 = czarny).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexedImage {
    /// Szerokość w pikselach.
    pub width: usize,
    /// Wysokość w pikselach.
    pub height: usize,
    /// Indeksy kolorów, wiersz po wierszu.
    pub pixels: Vec<u8>,
}

impl IndexedImage {
    /// Szerokość w kafelkach.
    #[must_use]
    pub fn width_tiles(&self) -> usize {
        self.width / 8
    }

    /// Wysokość w kafelkach.
    #[must_use]
    pub fn height_tiles(&self) -> usize {
        self.height / 8
    }

    /// Kafelki kolumnami (`rgbgfx --columns`): z góry na dół, potem w prawo.
    #[must_use]
    pub fn tiles_columns(&self) -> Vec<Tile> {
        let rows = self.tiles();
        let (w, h) = (self.width_tiles(), self.height_tiles());
        (0..w)
            .flat_map(|x| (0..h).map(move |y| (x, y)))
            .filter_map(|(x, y)| rows.get(y.saturating_mul(w).saturating_add(x)).copied())
            .collect()
    }

    /// Dzieli obrazek na kafelki 8×8 od lewej do prawej, z góry na dół (kolejność VRAM).
    #[must_use]
    pub fn tiles(&self) -> Vec<Tile> {
        let mut result = Vec::new();
        for ty in 0..self.height / 8 {
            for tx in 0..self.width / 8 {
                let mut tile = [0_u8; 64];
                for (i, slot) in tile.iter_mut().enumerate() {
                    let x = tx.saturating_mul(8).saturating_add(i.checked_rem(8).unwrap_or(0));
                    let y = ty.saturating_mul(8).saturating_add(i.checked_div(8).unwrap_or(0));
                    *slot = self
                        .pixels
                        .get(y.saturating_mul(self.width).saturating_add(x))
                        .copied()
                        .unwrap_or(0);
                }
                result.push(tile);
            }
        }
        result
    }
}

/// Dekoduje PNG w odcieniach szarości (pokered: 2-bitowa skala szarości) do indeksów 0–3.
///
/// Indeks = `3 − round(jasność / 85)`: biały 0, jasnoszary 1, ciemnoszary 2, czarny 3 — jak `rgbgfx` dla
/// obrazków w skali szarości. Obrazki kolorowe są zamieniane na jasność kanału R (w pokered ich nie ma).
///
/// # Errors
/// [`ErrorKind::Invalid`] dla uszkodzonego PNG, boku większego niż 1024 px albo wymiarów niepodzielnych przez 8.
pub fn decode_png(bytes: &[u8]) -> AsmResult<IndexedImage> {
    let invalid =
        |what: &str| -> crate::error::AsmError { ErrorKind::Invalid(format!("PNG: {what}")).into() };
    let mut decoder = png::Decoder::new_with_limits(Cursor::new(bytes), png::Limits { bytes: DECODE_LIMIT });
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| invalid(&e.to_string()))?;
    let (width, height) = {
        let info = reader.info();
        (info.width, info.height)
    };
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE || width % 8 != 0 || height % 8 != 0
    {
        return Err(invalid(&format!("wymiary {width}×{height}")));
    }
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| invalid("za duży obraz"))?;
    if size > DECODE_LIMIT {
        return Err(invalid("za duży obraz"));
    }
    let mut buffer = vec![0_u8; size];
    let frame = reader
        .next_frame(&mut buffer)
        .map_err(|e| invalid(&e.to_string()))?;
    let channels = match frame.color_type {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        png::ColorType::Indexed => return Err(invalid("paleta nie została rozwinięta")),
    };
    let (width, height) = (
        usize::try_from(width).unwrap_or(0),
        usize::try_from(height).unwrap_or(0),
    );
    let mut pixels = Vec::with_capacity(width.saturating_mul(height));
    for y in 0..height {
        let row = buffer
            .get(y.saturating_mul(frame.line_size)..)
            .ok_or_else(|| invalid("ucięte dane"))?;
        for x in 0..width {
            let value = *row
                .get(x.saturating_mul(channels))
                .ok_or_else(|| invalid("ucięte dane"))?;
            // round(v / 85) dla v = 0, 85, 170, 255 daje 0–3; wartości pośrednie do najbliższego odcienia.
            let level = (u16::from(value) + 42) / 85;
            pixels.push(3_u8.saturating_sub(u8::try_from(level.min(3)).unwrap_or(3)));
        }
    }
    Ok(IndexedImage {
        width,
        height,
        pixels,
    })
}

/// `tools/gfx --remove-duplicates [--preserve …]`: usuwa kafelki, które już wystąpiły wcześniej, poza kafelkami na
/// pozycjach `preserve` (pozycje w wyniku; po każdym usunięciu dalsze pozycje przesuwają się o 1 — jak
/// `shift_preserved` w `tools/gfx.c`).
#[must_use]
pub fn remove_duplicates(tiles: &[Tile], preserve: &[usize]) -> Vec<Tile> {
    let mut preserve = preserve.to_vec();
    let mut out: Vec<Tile> = Vec::new();
    for tile in tiles {
        let position = out.len();
        if out.contains(tile) && !preserve.contains(&position) {
            for p in &mut preserve {
                if *p >= position {
                    *p = p.saturating_sub(1);
                }
            }
            continue;
        }
        out.push(*tile);
    }
    out
}

/// `tools/gfx --trim-whitespace`: obcina końcowe puste kafelki (oprócz pierwszego).
#[must_use]
pub fn trim_whitespace(tiles: &[Tile]) -> Vec<Tile> {
    let mut end = tiles.len();
    while end > 1
        && tiles
            .get(end.saturating_sub(1))
            .is_some_and(|t| t.iter().all(|c| *c == 0))
    {
        end = end.saturating_sub(1);
    }
    tiles.get(..end).unwrap_or(&[]).to_vec()
}

/// `tools/gfx --trim-whitespace [--preserve …]`: obcina końcowe puste kafelki, ale nie pierwszy i nie te na
/// pozycjach `preserve` (`trim_whitespace` w `tools/gfx.c` zatrzymuje się na pierwszym zachowanym).
#[must_use]
pub fn trim_whitespace_preserving(tiles: &[Tile], preserve: &[usize]) -> Vec<Tile> {
    let mut end = tiles.len();
    while end > 1
        && !preserve.contains(&end.saturating_sub(1))
        && tiles
            .get(end.saturating_sub(1))
            .is_some_and(|t| t.iter().all(|c| *c == 0))
    {
        end = end.saturating_sub(1);
    }
    tiles.get(..end).unwrap_or(&[]).to_vec()
}

/// Kafelki jako bajty 2bpp (jak `rgbgfx`): dla każdego wiersza bit niski, potem wysoki; bit 7 = lewy piksel.
#[must_use]
pub fn tiles_to_2bpp(tiles: &[Tile]) -> Vec<u8> {
    let mut out = Vec::with_capacity(tiles.len().saturating_mul(16));
    for tile in tiles {
        for row in tile.as_chunks::<8>().0 {
            for plane in 0..2 {
                out.push(row.iter().enumerate().fold(0_u8, |acc, (i, c)| {
                    acc | (((c >> plane) & 1) << 7_usize.saturating_sub(i))
                }));
            }
        }
    }
    out
}

/// Bajty 2bpp jako kafelki (odwrotność [`tiles_to_2bpp`]); niepełny ostatni kafelek jest pomijany.
#[must_use]
pub fn tiles_from_2bpp(bytes: &[u8]) -> Vec<Tile> {
    bytes
        .as_chunks::<16>()
        .0
        .iter()
        .map(|chunk| {
            let mut tile = [0_u8; 64];
            for (row, pair) in chunk.as_chunks::<2>().0.iter().enumerate() {
                for x in 0..8 {
                    let bit = |b: u8| (b >> 7_usize.saturating_sub(x)) & 1;
                    if let Some(slot) = tile.get_mut(row.saturating_mul(8).saturating_add(x)) {
                        *slot = bit(pair[0]) | (bit(pair[1]) << 1);
                    }
                }
            }
            tile
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn dwa_bpp_tam_i_z_powrotem(bytes in proptest::collection::vec(any::<u8>(), 0..64)) {
            let tiles = tiles_from_2bpp(&bytes);
            let whole = bytes.len() / 16 * 16;
            prop_assert_eq!(tiles_to_2bpp(&tiles), bytes[..whole].to_vec());
        }
    }

    /// Koduje mały PNG w skali szarości 8-bit (do testów).
    fn encode_gray(width: u32, height: u32, data: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut out, width, height);
            encoder.set_color(png::ColorType::Grayscale);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(data).unwrap();
        }
        out
    }

    #[test]
    fn odcienie_na_indeksy() {
        let mut data = vec![255_u8; 64];
        data[1] = 170;
        data[2] = 85;
        data[3] = 0;
        let image = decode_png(&encode_gray(8, 8, &data)).unwrap();
        assert_eq!(&image.pixels[..4], &[0, 1, 2, 3]);
        assert_eq!(image.tiles().len(), 1);
    }

    #[test]
    fn zle_wymiary_i_smieci_to_blad() {
        assert!(decode_png(&encode_gray(7, 8, &[0; 56])).is_err());
        assert!(decode_png(b"nie png").is_err());
    }

    #[test]
    fn powtorzenia_z_zachowanymi_pozycjami() {
        let (a, b) = ([1_u8; 64], [2_u8; 64]);
        // a b a a: drugie `a` (pozycja 2) zachowane, trzecie (pozycja 3 → po przesunięciu nie) usunięte.
        assert_eq!(remove_duplicates(&[a, b, a, a], &[2]), vec![a, b, a]);
        assert_eq!(remove_duplicates(&[a, a, b], &[]), vec![a, b]);
        assert_eq!(trim_whitespace(&[a, [0; 64], [0; 64]]), vec![a]);
        assert_eq!(trim_whitespace(&[[0; 64]]), vec![[0; 64]]);
    }

    proptest! {
        #[test]
        fn przeksztalcenia_kafelkow_nie_panikuja(
            ids in proptest::collection::vec(0_u8..4, 0..64),
            preserve in proptest::collection::vec(0_usize..80, 0..4),
        ) {
            let tiles: Vec<Tile> = ids.iter().map(|i| [*i; 64]).collect();
            let unique = remove_duplicates(&tiles, &preserve);
            prop_assert!(unique.len() <= tiles.len());
            prop_assert!(unique.iter().all(|t| tiles.contains(t)));
            let trimmed = trim_whitespace(&tiles);
            prop_assert!(trimmed.len() <= tiles.len());
        }

        #[test]
        fn dowolne_bajty_nie_powoduja_paniki(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
            let _ = decode_png(&bytes);
        }
    }
}
