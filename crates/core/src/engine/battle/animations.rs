//! `engine/battle/animations.asm`: `CopyTileIDsFromList`, `CopyTileIDs` (ETAP R7a: Gengar w intro), silnik animacji
//! walki (`MoveAnimation`, `PlayAnimation`, `DrawFrameBlock`) i `CopyDownscaledMonTiles` (ETAP R9a); obrazek
//! Pokémona przy Substitute, Minimize i Transform (ETAP R15).

use crate::mem::Gb;

/// Wpisuje do `wTileMap` od adresu `hl` prostokąt `rows` × `columns` numerów kafelków z listy `tiles`, każdy
/// powiększony o `base` (`hBaseTileID`), i włącza `hAutoBGTransferEnabled`.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `CopyTileIDsFromList` (`hBaseTileID = c`, `GetTileIDList`), `CopyTileIDs`
/// (`.rowLoop`, `.columnLoop`, `ld a, $1` / `ldh [hAutoBGTransferEnabled], a`); wymiary z `TileIDListPointerTable`
/// (`data/tilemaps.asm`).
///
/// # Uproszczenia
/// Lista i wymiary przychodzą gotowe (w oryginale numer `TILEMAP_*` w rejestrze `b`); kafelki poza `wTileMap`
/// są pomijane.
pub fn copy_tile_ids_from_list(gb: &mut Gb, hl: u16, base: u8, tiles: &[u8], rows: u8, columns: u8) {
    *gb.hram.down_arrow_blink_count1() = base; // hBaseTileID ($FF8B)
    let mut source = tiles.iter();
    for row in 0..u16::from(rows) {
        for column in 0..u16::from(columns) {
            let tile = source.next().copied().unwrap_or(0).wrapping_add(base);
            write_tile(gb, hl.wrapping_add(row * 20).wrapping_add(column), tile);
        }
    }
    gb.hram.auto_bg_transfer_enabled = 1;
}

/// Zapis bajtu `wTileMap` pod adresem GB (poza buforem — bez zmian).
pub fn write_tile(gb: &mut Gb, address: u16, tile: u8) {
    let index = address.wrapping_sub(crate::home::text::W_TILE_MAP);
    if let Some(slot) = gb.wram.tile_map.get_mut(usize::from(index)) {
        *slot = tile;
    }
}

use crate::home::audio::{Sfx, play_sound, wait_for_sound_to_finish};
use crate::home::clear_sprites::clear_sprites;
use crate::home::copy2::copy_video_data;
use crate::home::delay::delay_frames;
use crate::home::palettes::delay3;
use crate::home::palettes::run_palette_command;
use crate::home::pokemon::{get_mon_header, load_front_sprite_by_mon_index};
use crate::home::text::{clear_screen_area, coord};
use crate::home::tilemap::fill_memory;
use crate::home::vblank::delay_frame;
use crate::hw::{BIT_BATTLE_ANIMATION, FIRST_SE_ID, GROWL, POOF_ANIM, TOSS_ANIM};
use crate::ram::{
    H_MUTATE_WX, H_MUTATE_WY, H_WHOSE_TURN, W_ANIM_PALETTE, W_ANIM_SOUND_ID, W_ANIMATION_ID,
    W_ANIMATION_TYPE, W_FB_MODE, W_FB_TILE_COUNTER, W_FREQUENCY_MODIFIER, W_NUM_FB_TILES, W_SUB_ANIM_COUNTER,
    W_SUB_ANIM_FRAME_DELAY, W_SUB_ANIM_SUB_ENTRY_ADDR, W_SUB_ANIM_TRANSFORM, W_TEMP_TILESET_NUM_TILES,
    W_TEMPO_MODIFIER, W_UNUSED_MOVE_ANIM_BYTE, W_WHICH_BATTLE_ANIM_TILESET,
};
use crate::ram::{W_BATTLE_MON_SPECIES, W_ENEMY_MON_SPECIES, W_SLIDE_MON_DELAY, W_TEMP_PIC};

/// `HAS_SUBSTITUTE_UP` (`w…BattleStatus2`).
const HAS_SUBSTITUTE_UP: u8 = 4;

/// `wShadowOAM`.
const SHADOW_OAM: u16 = 0xC300;
/// `wBaseCoordX`.
const BASE_COORD_X: u16 = 0xD081;
/// `wBaseCoordY`.
const BASE_COORD_Y: u16 = 0xD082;
/// `SUBANIMTYPE_HVFLIP`.
const SUBANIMTYPE_HVFLIP: u8 = 1;
/// `SUBANIMTYPE_HFLIP`.
const SUBANIMTYPE_HFLIP: u8 = 2;
/// `SUBANIMTYPE_COORDFLIP`.
const SUBANIMTYPE_COORDFLIP: u8 = 3;
/// `SUBANIMTYPE_REVERSE`.
const SUBANIMTYPE_REVERSE: u8 = 4;
/// `SUBANIMTYPE_ENEMY`.
const SUBANIMTYPE_ENEMY: u8 = 5;
/// `OAM_XFLIP`.
const OAM_XFLIP: u8 = 1 << 5;
/// `OAM_YFLIP`.
const OAM_YFLIP: u8 = 1 << 6;

/// Odtwarza animację `a` (ruch albo animacja specjalna, np. `POOF_ANIM`).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `PlayMoveAnimation` (`wAnimationID`, `Delay3`, `predef MoveAnimation`).
///
/// # Errors
/// Brak (wynik jak w procedurach bez przycisków).
pub async fn play_move_animation(gb: &mut Gb, a: u8) {
    gb.w8(W_ANIMATION_ID, a);
    delay3(gb).await;
    move_animation(gb).await;
}

/// Animacja `wAnimationID`: paleta, `PlayAnimation` (albo 30 klatek przy wyłączonych animacjach) i animacja trafienia.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `MoveAnimation` (`.moveAnimation`, `.animationsDisabled`,
/// `.animationFinished`), `SetAnimationPalette` (DMG: `wAnimPalette = $E4`, `rOBP0 = $E4`, `rOBP1 = $6C`),
/// `ShareMoveAnimations`.
///
/// # Uproszczenia
/// Rzut Poké Ballem (`TossBallAnimation`) — ETAP R18; animacja trafienia (`PlayApplyingAttackAnimation`) i Super
/// Game Boy — ETAP R12/R17 (zapis w konsoli).
pub async fn move_animation(gb: &mut Gb) {
    wait_for_sound_to_finish(gb).await;
    // SetAnimationPalette (DMG)
    gb.w8(W_ANIM_PALETTE, 0xE4);
    gb.io.obp0 = 0xE4;
    gb.io.obp1 = 0x6C;
    let id = gb.r8(W_ANIMATION_ID);
    if id != 0 {
        if id == TOSS_ANIM {
            gb.port.log("[R18] rzut Poké Ballem — kolejny etap");
        } else {
            if gb.wram.options & (1 << BIT_BATTLE_ANIMATION) != 0 {
                delay_frames(gb, 30).await;
            } else {
                share_move_animations(gb);
                play_animation(gb).await;
            }
            play_applying_attack_animation(gb).await;
        }
    }
    wait_for_sound_to_finish(gb).await;
    gb.w8(W_SUB_ANIM_SUB_ENTRY_ADDR, 0);
    gb.w8(W_UNUSED_MOVE_ANIM_BYTE, 0);
    gb.w8(W_SUB_ANIM_TRANSFORM, 0);
    gb.w8(W_ANIM_SOUND_ID, 0xFF);
}

/// Animacja trafienia według `wAnimationType`: potrząsanie ekranem (pion, poziom szybko/wolno) albo mrugnięcie
/// obrazka przeciwnika, z dźwiękiem trafienia.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `PlayApplyingAttackAnimation`, `AnimationTypePointerTable`,
/// `ShakeScreenVertically` … `ShakeScreenHorizontallySlow2`, `AnimationShakeScreenHorizontallySlow`,
/// `PlayApplyingAttackSound`, `AnimationBlinkEnemyMon`, `CallWithTurnFlipped`, `AnimationBlinkMon`;
/// `engine/gfx/screen_effects.asm` → `PredefShakeScreenVertically`, `PredefShakeScreenHorizontally`.
///
/// # Uproszczenia
/// Dźwięk tylko jako czas (`home::audio`); modyfikatory częstotliwości i tempa zapisywane, bez skutku.
async fn play_applying_attack_animation(gb: &mut Gb) {
    match gb.r8(W_ANIMATION_TYPE) {
        1 => {
            play_applying_attack_sound(gb).await;
            shake_screen_vertically(gb, 8).await;
        }
        2 => {
            play_applying_attack_sound(gb).await;
            shake_screen_horizontally(gb, 8).await;
        }
        3 => shake_screen_horizontally_slow(gb, 6, 2).await,
        4 => {
            play_applying_attack_sound(gb).await;
            let turn = gb.r8(H_WHOSE_TURN);
            gb.w8(H_WHOSE_TURN, turn ^ 1);
            for _ in 0..6 {
                animation_hide_mon_pic(gb);
                delay_frames(gb, 5).await;
                animation_show_mon_pic(gb).await;
                delay_frames(gb, 5).await;
            }
            gb.w8(H_WHOSE_TURN, turn);
        }
        5 => {
            play_applying_attack_sound(gb).await;
            shake_screen_horizontally(gb, 2).await;
        }
        6 => shake_screen_horizontally_slow(gb, 3, 2).await,
        _ => {}
    }
}

/// `PlayApplyingAttackSound`: po końcu poprzedniego dźwięku `SFX_DAMAGE`, `SFX_SUPER_EFFECTIVE` albo
/// `SFX_NOT_VERY_EFFECTIVE` według `wDamageMultipliers` (bez dźwięku przy 0).
async fn play_applying_attack_sound(gb: &mut Gb) {
    wait_for_sound_to_finish(gb).await;
    let m = gb.r8(crate::ram::W_DAMAGE_MULTIPLIERS) & 0x7F;
    if m == 0 {
        return;
    }
    let (freq, tempo, sfx) = match m.cmp(&10) {
        std::cmp::Ordering::Equal => (0x20, 0x30, Sfx::Damage),
        std::cmp::Ordering::Greater => (0xE0, 0xFF, Sfx::SuperEffective),
        std::cmp::Ordering::Less => (0x50, 0x01, Sfx::NotVeryEffective),
    };
    gb.w8(W_FREQUENCY_MODIFIER, freq);
    gb.w8(W_TEMPO_MODIFIER, tempo);
    play_sound(gb, sfx);
}

/// `PredefShakeScreenVertically`: `rWY` = `hMutateWY` ^ `b` dwa razy po 3 klatki, `b` razy (bez kopiowania `hWY`
/// w VBlank).
async fn shake_screen_vertically(gb: &mut Gb, b: u8) {
    gb.wram.disable_vblank_wy_update = 1;
    let mut b = b;
    let mut a = 0_u8;
    loop {
        gb.w8(H_MUTATE_WY, a);
        for _ in 0..2 {
            let value = gb.r8(H_MUTATE_WY) ^ b;
            gb.w8(H_MUTATE_WY, value);
            gb.io.wy = value;
            delay_frames(gb, 3).await;
        }
        b -= 1;
        a = b;
        if b == 0 {
            break;
        }
    }
    gb.wram.disable_vblank_wy_update = 0;
}

/// `PredefShakeScreenHorizontally`: `rWX` = 7 + (`hMutateWX` ^ `b`, ujemne → 0) po 4 klatki, z 1 klatką między,
/// `b` razy; na końcu `rWX` = 7.
pub(crate) async fn shake_screen_horizontally(gb: &mut Gb, b: u8) {
    let mutate = |gb: &mut Gb, b: u8| {
        let value = gb.r8(H_MUTATE_WX) ^ b;
        gb.w8(H_MUTATE_WX, value);
        let base = if value & 0x80 != 0 { 0 } else { value };
        gb.io.wx = base.wrapping_add(7);
    };
    let mut b = b;
    let mut a = 0_u8;
    loop {
        gb.w8(H_MUTATE_WX, a);
        mutate(gb, b);
        delay_frames(gb, 4).await;
        delay_frames(gb, 1).await;
        mutate(gb, b);
        delay_frames(gb, 4).await;
        b -= 1;
        a = b;
        if b == 0 {
            break;
        }
    }
    gb.io.wx = 7;
}

/// `AnimationShakeScreenHorizontallySlow`: `rWX` w górę o `b` (po 2 klatki) i z powrotem, `c` razy.
async fn shake_screen_horizontally_slow(gb: &mut Gb, b: u8, c: u8) {
    for _ in 0..c {
        for _ in 0..b {
            gb.io.wx = gb.io.wx.wrapping_add(1);
            delay_frames(gb, 2).await;
        }
        for _ in 0..b {
            gb.io.wx = gb.io.wx.wrapping_sub(1);
            delay_frames(gb, 2).await;
        }
    }
}

/// `AnimationHideMonPic`: czyści obrazek 7×7 strony `hWhoseTurn` (przeciwnik — (12, 0), gracz — (1, 5)).
fn animation_hide_mon_pic(gb: &mut Gb) {
    let at = if gb.r8(H_WHOSE_TURN) != 0 {
        coord(12, 0)
    } else {
        coord(1, 5)
    };
    clear_screen_area(gb, at, 7, 7);
}

/// `AnimationShowMonPic`: kafelki obrazka z `MonTiles` (baza $31 dla gracza, 0 dla przeciwnika), `Delay3`.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AnimationShowMonPic`, `GetTileIDList`, `GetMonSpriteTileMapPointerFromRowCount`,
/// `CopyPicTiles`, `CopyTileIDs_NoBGTransfer`.
async fn animation_show_mon_pic(gb: &mut Gb) {
    let enemy = gb.r8(H_WHOSE_TURN) != 0;
    let (at, base) = if enemy {
        (coord(12, 0), 0)
    } else {
        (coord(1, 5), 0x31)
    };
    gb.hram.auto_bg_transfer_enabled = 0;
    let tiles = gb.data.battle.front_tilemap.clone();
    copy_tile_ids_from_list(gb, at, base, &tiles, 7, 7);
    delay3(gb).await;
}

/// W turze przeciwnika AMNESIA i REST używają animacji stanów (`CONF_ANIM`, `SLP_ANIM`).
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `ShareMoveAnimations`.
///
/// # Uproszczenia
/// Zapis w konsoli zamiast podmiany (ruchy — ETAP R17).
fn share_move_animations(gb: &mut Gb) {
    if gb.r8(H_WHOSE_TURN) != 0 && matches!(gb.r8(W_ANIMATION_ID), 0x85 | 0x9C) {
        gb.port.log("[R17] AMNESIA/REST przeciwnika — kolejny etap");
    }
}

/// Wykonuje polecenia animacji: podanimacje (kafelki, bloki klatek) i efekty specjalne.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `PlayAnimation` (`.animationLoop`, `.playSubanimation`,
/// `.nextAnimationCommand`), `LoadMoveAnimationTiles` (`MoveAnimationTilesPointers`: 79, 79, 64 kafelki do
/// `vSprites` $31).
///
/// # Uproszczenia
/// Efekty specjalne (`SpecialEffectPointers`) i dźwięki ruchów (`GetMoveSound`) — ETAP R17 (zapis w konsoli).
async fn play_animation(gb: &mut Gb) {
    gb.w8(W_SUB_ANIM_TRANSFORM, 0);
    let id = gb.r8(W_ANIMATION_ID);
    let commands = gb
        .data
        .battle
        .anims
        .animations
        .get(usize::from(id.wrapping_sub(1)))
        .cloned()
        .unwrap_or_default();
    let mut i = 0;
    while let Some(&first) = commands.get(i) {
        if first >= FIRST_SE_ID {
            gb.port.log(&format!(
                "[R17] efekt specjalny animacji ${first:02X} — kolejny etap"
            ));
            i += 2;
            continue;
        }
        let sound = commands.get(i + 1).copied().unwrap_or(0xFF);
        let sub = commands.get(i + 2).copied().unwrap_or(0);
        i += 3;
        gb.w8(W_SUB_ANIM_FRAME_DELAY, first & 0x3F);
        let tileset = first >> 6;
        gb.w8(W_WHICH_BATTLE_ANIM_TILESET, tileset);
        gb.w8(W_ANIM_SOUND_ID, sound);
        let saved_obp0 = gb.io.obp0;
        gb.io.obp0 = gb.r8(W_ANIM_PALETTE);
        // LoadMoveAnimationTiles
        let (count, tiles) = match tileset {
            1 => (79, gb.data.battle.anims.tiles1.clone()),
            2 => (64, gb.data.battle.anims.tiles0.clone()),
            _ => (79, gb.data.battle.anims.tiles0.clone()),
        };
        gb.w8(W_TEMP_TILESET_NUM_TILES, count);
        let tiles: Vec<_> = tiles.into_iter().take(usize::from(count)).collect();
        copy_video_data(gb, 0x31, &tiles).await;
        let entries = load_subanimation(gb, sub);
        play_subanimation(gb, &entries).await;
        gb.io.obp0 = saved_obp0;
    }
}

/// Wpisy podanimacji `sub` w kolejności odtwarzania; ustawia `wSubAnimCounter` i `wSubAnimTransform`.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `LoadSubanimation`, `GetSubanimationTransform1`, `GetSubanimationTransform2`
/// (przy `SUBANIMTYPE_REVERSE` — od ostatniego wpisu).
fn load_subanimation(gb: &mut Gb, sub: u8) -> Vec<[u8; 3]> {
    let bytes = gb
        .data
        .battle
        .anims
        .subanimations
        .get(usize::from(sub))
        .cloned()
        .unwrap_or_default();
    let header = bytes.first().copied().unwrap_or(0);
    gb.w8(W_SUB_ANIM_COUNTER, header & 0x1F);
    let kind = header >> 5;
    let player_turn = gb.r8(H_WHOSE_TURN) == 0;
    let transform = if kind == SUBANIMTYPE_ENEMY {
        if player_turn { SUBANIMTYPE_HFLIP } else { 0 }
    } else if player_turn {
        0
    } else {
        kind
    };
    gb.w8(W_SUB_ANIM_TRANSFORM, transform);
    let mut entries: Vec<[u8; 3]> = bytes.get(1..).unwrap_or(&[]).as_chunks::<3>().0.to_vec();
    if transform == SUBANIMTYPE_REVERSE {
        entries.reverse();
    }
    entries
}

/// Rysuje kolejne bloki klatek podanimacji z efektem specjalnym animacji po każdym.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `PlaySubanimation` (`FrameBlockPointers`, `FrameBlockBaseCoords`,
/// `wFBMode`, `DoSpecialEffectByAnimationId`).
///
/// # Uproszczenia
/// Dźwięk podanimacji (`GetMoveSound`) — ETAP R16.
async fn play_subanimation(gb: &mut Gb, entries: &[[u8; 3]]) {
    if gb.r8(W_ANIM_SOUND_ID) != 0xFF {
        gb.port.log("[R17] dźwięk podanimacji — kolejny etap");
    }
    let mut dest = SHADOW_OAM;
    for &[block, base, mode] in entries {
        let [y, x] = gb
            .data
            .battle
            .anims
            .base_coords
            .get(usize::from(base))
            .copied()
            .unwrap_or([0, 0]);
        gb.w8(BASE_COORD_Y, y);
        gb.w8(BASE_COORD_X, x);
        gb.w8(W_FB_MODE, mode);
        dest = draw_frame_block(gb, block, dest).await;
        do_special_effect_by_animation_id(gb);
        let left = gb.r8(W_SUB_ANIM_COUNTER).wrapping_sub(1);
        gb.w8(W_SUB_ANIM_COUNTER, left);
        if left == 0 {
            return;
        }
    }
}

/// Wpisuje blok klatki do `wShadowOAM` od `dest` (z przekształceniem `wSubAnimTransform`), czeka
/// `wSubAnimFrameDelay` klatek i zależnie od `wFBMode` czyści OAM; zwraca następny adres zapisu.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `DrawFrameBlock` (`.flipHorizontalAndVertical`,
/// `.flipHorizontalTranslateDown`, `.flipBaseCoords`, `.nextTile`, `.resetFrameBlockDestAddr`,
/// `.advanceFrameBlockDestAddr`), `AnimationCleanOAM` (`DelayFrame`, `ClearSprites`).
async fn draw_frame_block(gb: &mut Gb, block: u8, dest: u16) -> u16 {
    let bytes = gb
        .data
        .battle
        .anims
        .frame_blocks
        .get(usize::from(block))
        .cloned()
        .unwrap_or_default();
    let count = bytes.first().copied().unwrap_or(0);
    gb.w8(W_NUM_FB_TILES, count);
    gb.w8(W_FB_TILE_COUNTER, 0);
    let transform = gb.r8(W_SUB_ANIM_TRANSFORM);
    let (base_y, base_x) = (gb.r8(BASE_COORD_Y), gb.r8(BASE_COORD_X));
    let mut de = dest;
    for (n, entry) in bytes
        .get(1..)
        .unwrap_or(&[])
        .as_chunks::<4>()
        .0
        .iter()
        .enumerate()
    {
        gb.w8(W_FB_TILE_COUNTER, u8::try_from(n + 1).unwrap_or(0));
        let [dy, dx, tile, flags] = *entry;
        let tile = tile.wrapping_add(0x31);
        let (y, x, flags) = match transform {
            SUBANIMTYPE_HVFLIP => {
                let flags = match flags {
                    0 => OAM_YFLIP | OAM_XFLIP,
                    OAM_XFLIP => OAM_YFLIP,
                    OAM_YFLIP => OAM_XFLIP,
                    _ => 0,
                };
                (
                    136_u8.wrapping_sub(base_y.wrapping_add(dy)),
                    168_u8.wrapping_sub(base_x.wrapping_add(dx)),
                    flags,
                )
            }
            SUBANIMTYPE_HFLIP => (
                base_y.wrapping_add(dy).wrapping_add(40),
                168_u8.wrapping_sub(base_x.wrapping_add(dx)),
                flags ^ OAM_XFLIP,
            ),
            SUBANIMTYPE_COORDFLIP => (
                136_u8.wrapping_sub(base_y).wrapping_add(dy),
                168_u8.wrapping_sub(base_x).wrapping_add(dx),
                flags,
            ),
            _ => (base_y.wrapping_add(dy), base_x.wrapping_add(dx), flags),
        };
        for value in [y, x, tile, flags] {
            gb.w8(de, value);
            de = de.wrapping_add(1);
        }
        if n + 1 == usize::from(count) {
            break;
        }
    }
    let mode = gb.r8(W_FB_MODE);
    if mode == 2 {
        return de;
    }
    let delay = gb.r8(W_SUB_ANIM_FRAME_DELAY);
    delay_frames(gb, delay).await;
    match mode {
        3 => de,
        4 => dest,
        _ => {
            if gb.r8(W_ANIMATION_ID) != GROWL {
                delay_frame(gb).await;
                clear_sprites(gb);
            }
            SHADOW_OAM
        }
    }
}

/// Efekt animacji po każdym bloku klatki (`AnimationIdSpecialEffects`).
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `DoSpecialEffectByAnimationId`, `DoPoofSpecialEffects` (dźwięk
/// `SFX_BALL_POOF` przy `wSubAnimCounter` = 5).
///
/// # Uproszczenia
/// Pozostałe efekty (błyski, Growl, Rock Slide, Poké Balle) — ETAP R17/R18 (zapis w konsoli).
fn do_special_effect_by_animation_id(gb: &mut Gb) {
    let id = gb.r8(W_ANIMATION_ID);
    let Some((_, routine)) = gb
        .data
        .battle
        .anims
        .anim_special_effects
        .iter()
        .find(|(a, _)| *a == id)
        .cloned()
    else {
        return;
    };
    if id == POOF_ANIM {
        if gb.r8(W_SUB_ANIM_COUNTER) == 5 {
            play_sound(gb, Sfx::BallPoof);
        }
        return;
    }
    gb.port.log(&format!("[R17] {routine} — kolejny etap"));
}

/// Wpisuje do `wTileMap` od `hl` pomniejszony obrazek (5×5 przy `wDownscaledMonSize` = 0, inaczej 3×3) z tilemapy
/// `DownscaledMonTiles_*` z kafelkami + `hBaseTileID` (`hAutoBGTransferEnabled` wyłączony na czas kopii, potem
/// włączony).
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `CopyDownscaledMonTiles`, `CopyTileIDs_NoBGTransfer`, `CopyTileIDs`.
pub fn copy_downscaled_mon_tiles(gb: &mut Gb, hl: u16, size: u8, base: u8) {
    let (tiles, width) = if size == 0 {
        (gb.data.battle.downscaled_5x5.clone(), 5)
    } else {
        (gb.data.battle.downscaled_3x3.clone(), 3)
    };
    gb.hram.auto_bg_transfer_enabled = 0;
    let mut source = tiles.iter();
    for row in 0..width {
        for column in 0..width {
            let tile = source.next().copied().unwrap_or(0).wrapping_add(base);
            write_tile(gb, hl.wrapping_add(row * 20).wrapping_add(column), tile);
        }
    }
    gb.hram.auto_bg_transfer_enabled = 1; // koniec `CopyTileIDs`
}

/// `PIC_SIZE` kafelków (7 × 7).
const PIC_TILES: u16 = 49;
/// `TILE_SIZE` (bajty 2bpp kafelka).
const TILE_SIZE: u16 = 16;

/// Kafelek jako 16 bajtów 2bpp (bit 7 = lewy piksel, najpierw bit niski koloru).
fn tile_to_2bpp(tile: &crate::data::Tile) -> [u8; 16] {
    let mut out = [0_u8; 16];
    for (row, pixels) in tile.as_chunks::<8>().0.iter().enumerate() {
        for (x, color) in pixels.iter().enumerate() {
            let mask = 0x80_u8 >> x;
            for plane in 0..2 {
                if color >> plane & 1 != 0
                    && let Some(byte) = out.get_mut(row * 2 + plane)
                {
                    *byte |= mask;
                }
            }
        }
    }
    out
}

/// 16 bajtów 2bpp jako kafelek (odwrotność [`tile_to_2bpp`]).
fn tile_from_2bpp(bytes: &[u8]) -> crate::data::Tile {
    let mut tile = [0_u8; 64];
    for (row, pair) in bytes.as_chunks::<2>().0.iter().take(8).enumerate() {
        for x in 0..8 {
            let bit = |b: u8| (b >> (7 - x)) & 1;
            if let Some(slot) = tile.get_mut(row * 8 + x) {
                *slot = bit(pair[0]) | bit(pair[1]) << 1;
            }
        }
    }
    tile
}

/// Pierwszy kafelek obrazka 7×7 strony `hWhoseTurn` w `wTileMap` przy `rows` widocznych wierszach (niżej o
/// 7 − `rows` wierszy).
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `GetMonSpriteTileMapPointerFromRowCount`.
fn get_mon_sprite_tile_map_pointer_from_row_count(gb: &Gb, rows: u8) -> u16 {
    let base = if gb.r8(H_WHOSE_TURN) != 0 {
        coord(12, 0)
    } else {
        coord(1, 5)
    };
    base.wrapping_add(u16::from(7_u8.saturating_sub(rows)) * 20)
}

/// `CopyPicTiles`: `rows` wierszy obrazka z `MonTiles` od `hl` (baza $31 dla gracza, 0 dla przeciwnika), bez
/// transferu tła w trakcie (`CopyTileIDs_NoBGTransfer`).
fn copy_pic_tiles(gb: &mut Gb, hl: u16, rows: u8) {
    let base = if gb.r8(H_WHOSE_TURN) != 0 { 0 } else { 0x31 };
    gb.hram.auto_bg_transfer_enabled = 0;
    let tiles = gb.data.battle.front_tilemap.clone();
    copy_tile_ids_from_list(gb, hl, base, &tiles, rows, 7);
}

/// `CopyTempPicToMonPic`: `wTempPic` (49 kafelków) do `vBackPic` (gracz) albo `vFrontPic` (przeciwnik), po 8
/// kafelków na klatkę.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `CopyTempPicToMonPic` (`CopyVideoData`, `ld bc, PIC_SIZE`).
async fn copy_temp_pic_to_mon_pic(gb: &mut Gb) {
    use crate::engine::battle::core::{V_BACK_PIC, V_FRONT_PIC};
    let dest = if gb.r8(H_WHOSE_TURN) != 0 {
        V_FRONT_PIC
    } else {
        V_BACK_PIC
    };
    let bytes: Vec<u8> = (0..PIC_TILES * TILE_SIZE)
        .map(|i| gb.r8(W_TEMP_PIC.wrapping_add(i)))
        .collect();
    let tiles: Vec<_> = bytes
        .as_chunks::<16>()
        .0
        .iter()
        .map(|t| tile_from_2bpp(t))
        .collect();
    copy_video_data(gb, dest, &tiles).await;
}

/// `wTempPic` wyzerowany (`FillMemory`, `PIC_SIZE` kafelków).
fn clear_temp_pic(gb: &mut Gb) {
    fill_memory(gb, W_TEMP_PIC, PIC_TILES * TILE_SIZE, 0);
}

/// Zastępuje obrazek strony `hWhoseTurn` małym sprite'em `MonsterSprite` (przeciwnik — przodem, gracz — tyłem).
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AnimationSubstitute` (`FillMemory` `wTempPic`, `CopyMonsterSpriteData` =
/// `FarCopyData2` po 16 bajtów do `wTempPic + $120…`, `CopyTempPicToMonPic`, `AnimationShowMonPic`).
///
/// # Zgodność ze sprzętem
/// `wTempPic` leży w unii z `wOverworldMap` — zapis zmienia te same bajty co na Game Boyu.
pub(crate) async fn animation_substitute(gb: &mut Gb) {
    clear_temp_pic(gb);
    let places: [(usize, u16); 4] = if gb.r8(H_WHOSE_TURN) != 0 {
        [
            (0, 0x120),
            (1, 0x120 + 0x70),
            (2, 0x120 + 0x10),
            (3, 0x120 + 0x10 + 0x70),
        ]
    } else {
        [
            (4, 0x120 + 0x70),
            (5, 0x120 + 0xE0),
            (6, 0x120 + 0x80),
            (7, 0x120 + 0xF0),
        ]
    };
    for (tile, offset) in places {
        let bytes = gb
            .data
            .battle
            .anims
            .monster_sprite
            .get(tile)
            .map_or([0; 16], tile_to_2bpp);
        gb.copy_bytes_to(W_TEMP_PIC.wrapping_add(offset), &bytes);
    }
    copy_temp_pic_to_mon_pic(gb).await;
    animation_show_mon_pic(gb).await;
}

/// Zamienia obrazek strony `hWhoseTurn` na mały czarny kształt `MinimizedMonSprite`.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AnimationMinimizeMon` (`FillMemory`, każdy wiersz do obu bajtów 2bpp od
/// `wTempPic + (PIC_WIDTH * 3 + 4) tiles + TILE_SIZE / 4`, `CopyTempPicToMonPic`, `Delay3`, `AnimationShowMonPic`).
pub(crate) async fn animation_minimize_mon(gb: &mut Gb) {
    clear_temp_pic(gb);
    let mut hl = W_TEMP_PIC + (7 * 3 + 4) * TILE_SIZE + TILE_SIZE / 4;
    for row in gb.data.battle.anims.minimized_mon_sprite.clone() {
        gb.w8(hl, row);
        gb.w8(hl.wrapping_add(1), row);
        hl = hl.wrapping_add(2);
    }
    copy_temp_pic_to_mon_pic(gb).await;
    delay3(gb).await;
    animation_show_mon_pic(gb).await;
}

/// Zsuwa obrazek strony `hWhoseTurn` w dół za ekran: 7 kroków po wierszu, każdy 3 klatki.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AnimationSlideMonDown` (`.loop`: `GetMonSpriteTileMapPointerFromRowCount`,
/// `CopyPicTiles`, `Delay3`, `AnimationHideMonPic`).
pub(crate) async fn animation_slide_mon_down(gb: &mut Gb) {
    for rows in (1..=7).rev() {
        let hl = get_mon_sprite_tile_map_pointer_from_row_count(gb, rows);
        copy_pic_tiles(gb, hl, rows);
        delay3(gb).await;
        animation_hide_mon_pic(gb);
    }
}

/// Wysuwa obrazek strony `hWhoseTurn` za ekran w poziomie (gracz w lewo, przeciwnik w prawo): 8 kroków po
/// kafelku, po każdym 3 klatki.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AnimationSlideMonOff` (`e = 8`, `wSlideMonDelay = 3`), `_AnimationSlideMonOff`
/// (`.PlayerNextTile`, `.EnemyNextTile`).
///
/// # Zgodność ze sprzętem
/// Błąd oryginału zachowany: `.PlayerNextTile` porównuje z $61 zamiast $62, więc prawy dolny kafelek obrazka
/// gracza znika już w pierwszym kroku.
pub(crate) async fn animation_slide_mon_off(gb: &mut Gb) {
    gb.w8(W_SLIDE_MON_DELAY, 3);
    let enemy = gb.r8(H_WHOSE_TURN) != 0;
    let start = if enemy { coord(12, 0) } else { coord(0, 5) };
    for _ in 0..8 {
        let mut hl = start;
        for _ in 0..7 {
            for _ in 0..8 {
                let tile = gb.r8(hl);
                let next = if enemy {
                    let a = tile.wrapping_sub(7);
                    if a < 0x30 { a } else { 0x7F }
                } else {
                    let a = tile.wrapping_add(7);
                    if a < 0x61 { a } else { 0x7F }
                };
                gb.w8(hl, next);
                hl = hl.wrapping_add(1);
            }
            hl = hl.wrapping_add(20 - 8);
        }
        let delay = gb.r8(W_SLIDE_MON_DELAY);
        delay_frames(gb, delay).await;
    }
}

/// Rysuje obrazek strony `hWhoseTurn` od nowa: gracz — z tyłu gatunku `wChangeMonPicPlayerTurnSpecies`,
/// przeciwnik — z przodu `wChangeMonPicEnemyTurnSpecies`.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `ChangeMonPic` (przeciwnik: `GetMonHeader`, `LoadFrontSpriteByMonIndex` w (12, 0);
/// gracz: `wBattleMonSpecies2` tymczasowo podmieniony, `GetMonHeader`, `predef LoadMonBackPic`, `CopyPicTiles`;
/// na końcu `RunPaletteCommand` `SET_PAL_BATTLE`).
///
/// # Uproszczenia
/// `RunPaletteCommand` na DMG nic nie robi (Super Game Boy — poza zakresem).
pub(crate) async fn change_mon_pic(gb: &mut Gb) {
    use crate::ram::{
        W_BATTLE_MON_SPECIES2, W_CHANGE_MON_PIC_ENEMY_TURN_SPECIES, W_CHANGE_MON_PIC_PLAYER_TURN_SPECIES,
    };
    if gb.r8(H_WHOSE_TURN) != 0 {
        let species = gb.r8(W_CHANGE_MON_PIC_ENEMY_TURN_SPECIES);
        gb.wram.cur_party_species = species;
        gb.wram.cur_species = species;
        gb.wram.sprite_flipped = 0;
        get_mon_header(gb);
        load_front_sprite_by_mon_index(gb, coord(12, 0)).await;
    } else {
        let saved = gb.r8(W_BATTLE_MON_SPECIES2);
        let species = gb.r8(W_CHANGE_MON_PIC_PLAYER_TURN_SPECIES);
        gb.w8(W_BATTLE_MON_SPECIES2, species);
        gb.wram.cur_species = species;
        get_mon_header(gb);
        crate::engine::battle::core::load_mon_back_pic(gb).await;
        let hl = get_mon_sprite_tile_map_pointer_from_row_count(gb, 7);
        copy_pic_tiles(gb, hl, 7);
        gb.w8(W_BATTLE_MON_SPECIES2, saved);
    }
    run_palette_command(gb);
}

/// `AnimationFlashMonPic`: obrazek strony `hWhoseTurn` narysowany od nowa z bieżących gatunków (`ChangeMonPic`).
pub(crate) async fn animation_flash_mon_pic(gb: &mut Gb) {
    set_change_mon_pic_species(gb, W_BATTLE_MON_SPECIES, W_ENEMY_MON_SPECIES);
    change_mon_pic(gb).await;
}

/// `AnimationTransformMon`: obrazek atakującego zamieniony na obrazek gatunku przeciwnej strony (Transform).
pub(crate) async fn animation_transform_mon(gb: &mut Gb) {
    set_change_mon_pic_species(gb, W_ENEMY_MON_SPECIES, W_BATTLE_MON_SPECIES);
    change_mon_pic(gb).await;
}

/// `wChangeMonPicPlayerTurnSpecies` = bajt `player`, `wChangeMonPicEnemyTurnSpecies` = bajt `enemy`.
fn set_change_mon_pic_species(gb: &mut Gb, player: u16, enemy: u16) {
    use crate::ram::{W_CHANGE_MON_PIC_ENEMY_TURN_SPECIES, W_CHANGE_MON_PIC_PLAYER_TURN_SPECIES};
    let (p, e) = (gb.r8(player), gb.r8(enemy));
    gb.w8(W_CHANGE_MON_PIC_PLAYER_TURN_SPECIES, p);
    gb.w8(W_CHANGE_MON_PIC_ENEMY_TURN_SPECIES, e);
}

/// Chowa zastępcę strony `hWhoseTurn` (zjazd w dół, gdy pękł, inaczej w bok) i pokazuje Pokémona: pomniejszonego po
/// Minimize albo narysowanego od nowa.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `HideSubstituteShowMonAnim` (`.substituteStillUp`, `AnimationSlideMonDown`,
/// `AnimationSlideMonOff`, `AnimationMinimizeMon`, `AnimationFlashMonPic`, `AnimationShowMonPic`).
pub(crate) async fn hide_substitute_show_mon_anim(gb: &mut Gb) {
    use crate::ram::{
        W_ENEMY_BATTLE_STATUS2, W_ENEMY_MON_MINIMIZED, W_PLAYER_BATTLE_STATUS2, W_PLAYER_MON_MINIMIZED,
    };
    let (minimized, status2) = if gb.r8(H_WHOSE_TURN) != 0 {
        (W_ENEMY_MON_MINIMIZED, W_ENEMY_BATTLE_STATUS2)
    } else {
        (W_PLAYER_MON_MINIMIZED, W_PLAYER_BATTLE_STATUS2)
    };
    if gb.r8(status2) & (1 << HAS_SUBSTITUTE_UP) != 0 {
        animation_slide_mon_off(gb).await;
    } else {
        animation_slide_mon_down(gb).await;
    }
    if gb.r8(minimized) != 0 {
        animation_minimize_mon(gb).await;
    } else {
        animation_flash_mon_pic(gb).await;
        animation_show_mon_pic(gb).await;
    }
}

/// Wysuwa Pokémona strony `hWhoseTurn` w bok i pokazuje z powrotem zastępcę.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `ReshowSubstituteAnim` (`AnimationSlideMonOff`, `AnimationSubstitute`,
/// `AnimationShowMonPic`).
pub(crate) async fn reshow_substitute_anim(gb: &mut Gb) {
    animation_slide_mon_off(gb).await;
    animation_substitute(gb).await;
    animation_show_mon_pic(gb).await;
}

/// [`hide_substitute_show_mon_anim`] z odwróconym `hWhoseTurn` (`AttackSubstitute`: `xor $01` przed i po
/// `callfar HideSubstituteShowMonAnim`).
pub(crate) async fn hide_substitute_show_mon_anim_turn_flipped(gb: &mut Gb) {
    let turn = gb.r8(H_WHOSE_TURN);
    gb.w8(H_WHOSE_TURN, turn ^ 1);
    hide_substitute_show_mon_anim(gb).await;
    let turn = gb.r8(H_WHOSE_TURN);
    gb.w8(H_WHOSE_TURN, turn ^ 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kafelek_2bpp_tam_i_z_powrotem() {
        let mut tile = [0_u8; 64];
        for (i, pixel) in tile.iter_mut().enumerate() {
            *pixel = u8::try_from(i * 7 % 4).unwrap();
        }
        let bytes = tile_to_2bpp(&tile);
        assert_eq!(tile_from_2bpp(&bytes), tile);
        // Pierwszy wiersz: kolory 0,3,2,1,0,3,2,1 → bit niski 01010101, wysoki 01100110.
        assert_eq!(bytes[0], 0b0101_0101);
        assert_eq!(bytes[1], 0b0110_0110);
    }
}
