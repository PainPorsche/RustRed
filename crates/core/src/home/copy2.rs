//! `home/copy2.asm`: `CopyVideoData`, `CopyVideoDataDouble` — kopia grafiki do VRAM w VBlank (8 kafelków na klatkę).

use crate::data::Tile;
use crate::home::vblank::delay_frame;
use crate::mem::Gb;

/// Kopiuje jeden kafelek 1bpp do kafelka VRAM `tile` (indeks od $8000) w najbliższym VBlank (jedna klatka).
///
/// # Źródło asm
/// `home/copy2.asm` → `CopyVideoDataDouble` (ustawia `hVBlankCopyDouble*`, `call DelayFrame`; kopię robi
/// `VBlankCopyDouble` w przerwaniu). Każde 8 kafelków to jedna klatka; tu zawsze jeden kafelek → 1 klatka.
///
/// # Zgodność ze sprzętem
/// Trwa dokładnie jedną klatkę, grafika pojawia się w VRAM w tym VBlank — jak w oryginale; na czas kopii
/// `hAutoBGTransferEnabled` = 0 (zapisane i przywrócone).
///
/// # Uproszczenia
/// Źródłem w oryginale jest ROM (bank, adres); tu gotowy kafelek z danych pokered (`Tile` z indeksami 0–3, oba
/// bity 1bpp już powielone).
pub async fn copy_video_data_double(gb: &mut Gb, tile: u16, graphics: Tile) {
    let saved = gb.hram.auto_bg_transfer_enabled; // `push af` / `xor a` — bez transferu tła na czas kopii
    gb.hram.auto_bg_transfer_enabled = 0;
    gb.vram.pending_copy.push((tile, graphics));
    delay_frame(gb).await;
    gb.hram.auto_bg_transfer_enabled = saved;
}

/// Kopiuje kafelki 2bpp do VRAM od kafelka `first` (indeks od $8000, np. [`crate::mem::V_CHARS2`] + $60) w kolejnych
/// VBlank, po 8 na klatkę.
///
/// # Źródło asm
/// `home/copy2.asm` → `CopyVideoData` (`.keepgoing`: 8 kafelków i `DelayFrame`; `.done`: reszta i `DelayFrame`).
///
/// # Zgodność ze sprzętem
/// Pętla `.keepgoing` kopiuje po 8 kafelków na klatkę, a `.done` resztę — także pustą — w kolejnej klatce:
/// `c` kafelków to `⌊c / 8⌋ + 1` klatek (12 kafelków = 2 klatki, 32 = 5, 128 = 17).
///
/// # Uproszczenia
/// Źródło w oryginale to ROM; tu gotowe kafelki z danych pokered. `hAutoBGTransferEnabled` wyłączony na czas kopii
/// i przywrócony (jak `push af`/`pop af` w asm); `hROMBankTemp` nie jest w modelu.
pub async fn copy_video_data(gb: &mut Gb, first: u16, tiles: &[Tile]) {
    let saved = gb.hram.auto_bg_transfer_enabled; // `push af` / `xor a` — bez transferu tła na czas kopii
    gb.hram.auto_bg_transfer_enabled = 0;
    let mut index = first;
    let mut rest = tiles;
    loop {
        // `.keepgoing` dla 8 i więcej kafelków, potem `.done` z resztą (0–7) i ostatnim `DelayFrame`.
        let (chunk, tail) = rest.split_at(rest.len().min(8));
        for tile in chunk {
            gb.vram.pending_copy.push((index, *tile));
            index = index.wrapping_add(1);
        }
        delay_frame(gb).await;
        if chunk.len() < 8 {
            break;
        }
        rest = tail;
    }
    gb.hram.auto_bg_transfer_enabled = saved;
}

/// Kopiuje `wTileMap` do mapy tła od `b × $100` (np. `vBGMap1`) w trzech częściach po 6 wierszy — 3 klatki.
///
/// # Źródło asm
/// `home/copy2.asm` → `CopyScreenTileBufferToVRAM` (`.setup`: `hVBlankCopyBGSource/Dest/NumRows`; kopię robi
/// `VBlankCopyBgMap` w przerwaniu).
///
/// # Uproszczenia
/// Brak.
pub async fn copy_screen_tile_buffer_to_vram(gb: &mut Gb, b: u8) {
    for third in 0..3_u16 {
        let row = third * 6;
        gb.hram.vblank_copy_bg_source = crate::home::text::W_TILE_MAP + row * 20;
        gb.hram.vblank_copy_bg_dest = (u16::from(b) << 8) + row * 32;
        gb.hram.vblank_copy_bg_num_rows = 6;
        delay_frame(gb).await;
    }
}

/// Wypełnia `wTileMap` spacjami i czeka 3 klatki.
///
/// # Źródło asm
/// `home/copy2.asm` → `ClearScreen` (`jp Delay3`).
pub async fn clear_screen(gb: &mut Gb) {
    // ETAP R43: VBlank w `.loop` (po animacji wymiany) — w testach z wyroczni `# pc` (HL = następny kafelek), w grze
    // bez przerwania.
    let split = crate::home::update_sprites::oracle(gb).and_then(|(label, hl, _)| {
        (label == "ClearScreen.loop")
            .then(|| usize::from(hl.wrapping_sub(crate::home::text::W_TILE_MAP)))
            .filter(|n| *n <= gb.wram.tile_map.len())
    });
    if let Some(written) = split {
        if let Some(done) = gb.wram.tile_map.get_mut(..written) {
            done.fill(crate::hw::ch::SPACE);
        }
        crate::home::update_sprites::take_vblank_before_next_call(gb);
        crate::home::vblank::vblank_interrupt(gb).await;
    }
    gb.wram.tile_map.fill(crate::hw::ch::SPACE);
    crate::home::palettes::delay3(gb).await;
}

/// Kopiuje `wTileMap` do `wTileMapBackup` (ten sam bajt co początek `wSurroundingTiles`).
///
/// # Źródło asm
/// `home/tilemap.asm` → `SaveScreenTilesToBuffer1`.
pub fn save_screen_tiles_to_buffer1(gb: &mut Gb) {
    let tiles = gb.wram.tile_map;
    if let Some(backup) = gb.wram.surrounding_tiles.get_mut(..tiles.len()) {
        backup.copy_from_slice(&tiles);
    }
}

/// [`save_screen_tiles_to_buffer1`] z możliwym VBlank w środku `CopyData` (wyrocznia `# pc` ze źródłem HL w `wTileMap`;
/// w grze bez; ETAP R25 — `LearnMove` po awansie).
pub async fn save_screen_tiles_to_buffer1_split(gb: &mut Gb) {
    let tiles = gb.wram.tile_map;
    crate::home::update_sprites::copy_data_split_from(
        gb,
        Some(crate::home::text::W_TILE_MAP),
        W_TILE_MAP_BACKUP,
        &tiles,
    )
    .await;
}

/// Przywraca `wTileMap` z `wTileMapBackup` i włącza `hAutoBGTransferEnabled`.
///
/// # Źródło asm
/// `home/tilemap.asm` → `LoadScreenTilesFromBuffer1` (`xor a` / `ldh [hAutoBGTransferEnabled], a`, kopia,
/// `ld a, 1` / `ldh [hAutoBGTransferEnabled], a`).
pub fn load_screen_tiles_from_buffer1(gb: &mut Gb) {
    let len = gb.wram.tile_map.len();
    if let Some(backup) = gb.wram.surrounding_tiles.get(..len) {
        gb.wram.tile_map.copy_from_slice(backup);
    }
    gb.hram.auto_bg_transfer_enabled = 1;
}

/// `wTileMapBackup` ($C508), źródło kopii w [`load_screen_tiles_from_buffer1_split`].
const W_TILE_MAP_BACKUP: u16 = 0xC508;

/// [`load_screen_tiles_from_buffer1`] z możliwym VBlank w środku `CopyData` (wyrocznia `# pc` ze źródłem HL
/// w `wTileMapBackup`; w grze bez; ETAP R13).
pub async fn load_screen_tiles_from_buffer1_split(gb: &mut Gb) {
    gb.hram.auto_bg_transfer_enabled = 0;
    let len = gb.wram.tile_map.len();
    let backup: Vec<u8> = gb
        .wram
        .surrounding_tiles
        .get(..len)
        .map_or_else(Vec::new, <[u8]>::to_vec);
    crate::home::update_sprites::copy_data_split_from(
        gb,
        Some(W_TILE_MAP_BACKUP),
        crate::home::text::W_TILE_MAP,
        &backup,
    )
    .await;
    gb.hram.auto_bg_transfer_enabled = 1;
}

/// Kopiuje `wTileMap` do `wTileMapBackup2`.
///
/// # Źródło asm
/// `home/tilemap.asm` → `SaveScreenTilesToBuffer2`.
pub fn save_screen_tiles_to_buffer2(gb: &mut Gb) {
    gb.wram.tile_map_backup2 = gb.wram.tile_map;
}

/// Przywraca `wTileMap` z `wTileMapBackup2` i włącza `hAutoBGTransferEnabled`.
///
/// # Źródło asm
/// `home/tilemap.asm` → `LoadScreenTilesFromBuffer2`, `LoadScreenTilesFromBuffer2DisableBGTransfer`.
pub fn load_screen_tiles_from_buffer2(gb: &mut Gb) {
    gb.hram.auto_bg_transfer_enabled = 0;
    gb.wram.tile_map = gb.wram.tile_map_backup2;
    gb.hram.auto_bg_transfer_enabled = 1;
}

/// `wTileMapBackup2` ($CD81).
const W_TILE_MAP_BACKUP2: u16 = 0xCD81;

/// [`load_screen_tiles_from_buffer2`] z możliwym VBlank w środku `CopyData` (wyrocznia `# pc` ze źródłem HL
/// w `wTileMapBackup2`; w grze bez; ETAP R38); bez `enable` transfer tła zostaje wyłączony
/// (`LoadScreenTilesFromBuffer2DisableBGTransfer`).
pub async fn load_screen_tiles_from_buffer2_split(gb: &mut Gb, enable: bool) {
    gb.hram.auto_bg_transfer_enabled = 0;
    let backup = gb.wram.tile_map_backup2;
    crate::home::update_sprites::copy_data_split_from(
        gb,
        Some(W_TILE_MAP_BACKUP2),
        crate::home::text::W_TILE_MAP,
        &backup,
    )
    .await;
    if enable {
        gb.hram.auto_bg_transfer_enabled = 1;
    }
}

/// Kopiuje kafelki 1bpp (oba bity) do VRAM od kafelka `first` (np. `vFont` = [`crate::mem::V_CHARS1`]), po 8 na
/// klatkę.
///
/// # Źródło asm
/// `home/copy2.asm` → `CopyVideoDataDouble` (`.keepgoing`/`.done` jak w `CopyVideoData`).
///
/// # Zgodność ze sprzętem
/// `⌊c / 8⌋ + 1` klatek (128 kafelków czcionki = 17 klatek), jak [`copy_video_data`].
pub async fn copy_video_data_double_tiles(gb: &mut Gb, first: u16, tiles: &[Tile]) {
    copy_video_data(gb, first, tiles).await;
}
