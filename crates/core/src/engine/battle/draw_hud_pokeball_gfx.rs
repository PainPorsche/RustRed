//! `engine/battle/draw_hud_pokeball_gfx.asm`: Poké Balle drużyny i ramki HUD (ETAP R9a).

use crate::home::copy2::copy_video_data;
use crate::home::text::{coord, poke};
use crate::mem::Gb;
use crate::ram::{
    W_BUFFER, W_ENEMY_MONS, W_ENEMY_PARTY_COUNT, W_HUD_GRAPHICS_TILES, W_HUD_POKEBALL_GFX_OFFSET_X,
    W_IS_IN_BATTLE,
};

/// `wShadowOAM`.
const SHADOW_OAM: u16 = 0xC300;
/// `wShadowOAMSprite06`.
const SHADOW_OAM_SPRITE06: u16 = 0xC318;
/// `wPartyMons`.
const PARTY_MONS: u16 = 0xD16B;
/// `wPartyCount`.
const PARTY_COUNT: u16 = 0xD163;
/// `wBaseCoordX`.
const BASE_COORD_X: u16 = 0xD081;
/// `wBaseCoordY`.
const BASE_COORD_Y: u16 = 0xD082;

/// Kafelki Poké Balli i Poké Balle drużyny gracza (oraz przeciwnika w walce z trenerem).
///
/// # Źródło asm
/// `engine/battle/draw_hud_pokeball_gfx.asm` → `DrawAllPokeballs`.
pub async fn draw_all_pokeballs(gb: &mut Gb) {
    load_party_pokeball_gfx(gb).await;
    setup_own_party_pokeballs(gb);
    if gb.r8(W_IS_IN_BATTLE) != 1 {
        setup_enemy_party_pokeballs(gb);
    }
}

/// Kafelki Poké Balli i Poké Balle drużyny przeciwnika (przed następnym Pokémonem trenera; ETAP R24).
///
/// # Źródło asm
/// `engine/battle/draw_hud_pokeball_gfx.asm` → `DrawEnemyPokeballs`.
pub async fn draw_enemy_pokeballs(gb: &mut Gb) {
    load_party_pokeball_gfx(gb).await;
    setup_enemy_party_pokeballs(gb);
}

/// `LoadPartyPokeballGfx`: 4 kafelki Poké Balli do `vSprites` $31 (`CopyVideoData`, 1 klatka).
pub async fn load_party_pokeball_gfx(gb: &mut Gb) {
    let tiles = gb.data.battle.pokeball_tiles.clone();
    copy_video_data(gb, 0x31, &tiles).await;
}

/// `SetupOwnPartyPokeballs`: ramka HUD gracza i 6 Poké Balli od X = $60, Y = $60 w `wShadowOAM`.
fn setup_own_party_pokeballs(gb: &mut Gb) {
    place_player_hud_tiles(gb);
    setup_pokeballs(gb, PARTY_MONS, PARTY_COUNT);
    gb.w8(BASE_COORD_X, 0x60);
    gb.w8(BASE_COORD_Y, 0x60);
    gb.w8(W_HUD_POKEBALL_GFX_OFFSET_X, 8);
    write_pokeball_oam_data(gb, SHADOW_OAM);
}

/// `SetupEnemyPartyPokeballs`: ramka HUD przeciwnika i jego Poké Balle od X = $48, Y = $20, w lewo.
fn setup_enemy_party_pokeballs(gb: &mut Gb) {
    place_enemy_hud_tiles(gb);
    setup_pokeballs(gb, W_ENEMY_MONS, W_ENEMY_PARTY_COUNT);
    gb.w8(BASE_COORD_X, 0x48);
    gb.w8(BASE_COORD_Y, 0x20);
    gb.w8(W_HUD_POKEBALL_GFX_OFFSET_X, 0xF8);
    write_pokeball_oam_data(gb, SHADOW_OAM_SPRITE06);
}

/// `SetupPokeballs` + `PickPokeball`: w `wBuffer` 6 kafelków — $34 pusty slot, $31 zdrowy, $32 ze statusem,
/// $33 omdlały.
fn setup_pokeballs(gb: &mut Gb, mons: u16, count: u16) {
    gb.fill_mem(W_BUFFER, 6, 0x34);
    let n = gb.r8(count);
    let mut hl = mons;
    // `dec a` / `jr nz` — przy liczbie 0 pętla przechodzi 256 razy.
    let count = if n == 0 { 256 } else { u16::from(n) };
    for i in 0..count {
        let hp = gb.r8(hl.wrapping_add(1)) | gb.r8(hl.wrapping_add(2));
        let status = gb.r8(hl.wrapping_add(4));
        let tile = if hp == 0 {
            0x33
        } else if status != 0 {
            0x32
        } else {
            0x31
        };
        gb.w8(W_BUFFER.wrapping_add(i), tile);
        hl = hl.wrapping_add(44);
    }
}

/// `WritePokeballOAMData`: 6 wpisów OAM (Y, X, kafelek, 0) co `wHUDPokeballGfxOffsetX` pikseli.
fn write_pokeball_oam_data(gb: &mut Gb, oam: u16) {
    let mut hl = oam;
    for i in 0..6 {
        let y = gb.r8(BASE_COORD_Y);
        let x = gb.r8(BASE_COORD_X);
        let tile = gb.r8(W_BUFFER.wrapping_add(i));
        for value in [y, x, tile, 0] {
            gb.w8(hl, value);
            hl = hl.wrapping_add(1);
        }
        let step = gb.r8(W_HUD_POKEBALL_GFX_OFFSET_X);
        gb.w8(BASE_COORD_X, x.wrapping_add(step));
    }
}

/// `PlacePlayerHUDTiles`: ramka HUD gracza od (18, 10) w lewo.
pub fn place_player_hud_tiles(gb: &mut Gb) {
    let tiles = gb.data.battle.player_hud_tiles;
    place_hud_tiles(gb, tiles, coord(18, 10), 0xFFFF);
}

/// `PlaceEnemyHUDTiles`: ramka HUD przeciwnika od (1, 2) w prawo.
pub fn place_enemy_hud_tiles(gb: &mut Gb) {
    let tiles = gb.data.battle.enemy_hud_tiles;
    place_hud_tiles(gb, tiles, coord(1, 2), 1);
}

/// [`place_enemy_hud_tiles`] z możliwym VBlank w pętli `PlaceHUDTiles.loop` po kafelku $76 (wyrocznia `# pc`
/// z HL = zapisany kafelek; w grze bez; ETAP R13).
pub async fn place_enemy_hud_tiles_split(gb: &mut Gb) {
    // ETAP R14: VBlank bywa w `callfar PlaceEnemyHUDTiles` (`Bankswitch`, HL = adres procedury $0E:6919; wyrocznia
    // `# pc`; w grze bez).
    crate::home::update_sprites::work_vblank_at_hl(gb, "Bankswitch", PLACE_ENEMY_HUD_TILES, false).await;
    let tiles = gb.data.battle.enemy_hud_tiles;
    let hl = coord(1, 2);
    for (i, tile) in (0..).zip(tiles) {
        gb.w8(W_HUD_GRAPHICS_TILES.wrapping_add(i), tile);
    }
    poke(gb, hl, 0x73);
    // ETAP R24: także zaraz po kafelku $73 (przed `add hl, bc`; HL = (1, 2)).
    crate::home::update_sprites::work_vblank_at_hl(gb, "PlaceHUDTiles", hl, false).await;
    let mut at = hl.wrapping_add(20);
    poke(gb, at, tiles[1]);
    for _ in 0..8 {
        at = at.wrapping_add(1);
        poke(gb, at, 0x76);
        crate::home::update_sprites::work_vblank_at_hl(gb, "PlaceHUDTiles.loop", at, false).await;
    }
    at = at.wrapping_add(1);
    poke(gb, at, tiles[2]);
}

/// Adres `PlaceEnemyHUDTiles` ($0E:6919, `pokered.sym`) — HL w `callfar` (wyrocznia `# pc`).
const PLACE_ENEMY_HUD_TILES: u16 = 0x6919;

/// `PlaceHUDTiles`: $73 nad rogiem, róg, 8 × $76 i trójkąt (`wHUDGraphicsTiles`).
fn place_hud_tiles(gb: &mut Gb, tiles: [u8; 3], hl: u16, de: u16) {
    for (i, tile) in (0..).zip(tiles) {
        gb.w8(W_HUD_GRAPHICS_TILES.wrapping_add(i), tile);
    }
    poke(gb, hl, 0x73);
    let mut at = hl.wrapping_add(20);
    poke(gb, at, tiles[1]);
    for _ in 0..8 {
        at = at.wrapping_add(de);
        poke(gb, at, 0x76);
    }
    at = at.wrapping_add(de);
    poke(gb, at, tiles[2]);
}
