//! `engine/battle/animations.asm`: `CopyTileIDsFromList`, `CopyTileIDs` (ETAP R7a: Gengar w intro), silnik animacji
//! walki (`MoveAnimation`, `PlayAnimation`, `DrawFrameBlock`) i `CopyDownscaledMonTiles` (ETAP R9a); obrazek
//! Pokémona przy Substitute, Minimize i Transform (ETAP R15); efekty specjalne (`SpecialEffectPointers`,
//! `AnimationIdSpecialEffects`) i dźwięki ruchów (`GetMoveSound`) przy włączonych animacjach (ETAP R17).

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

use crate::audio::engine_2::get_cry_data;
use crate::engine::battle::consts::{
    BLOCKBALL_ANIM, GREATTOSS_ANIM, HIDEPIC_ANIM, POOF_ANIM, SHAKE_ANIM, SHOWPIC_ANIM, ULTRATOSS_ANIM,
};
use crate::engine::items::item_effects::ball::{GREAT_BALL, POKE_BALL, ULTRA_BALL};
use crate::home::audio::{Sfx, play_sound, play_sound_id, wait_for_sound_to_finish};
use crate::home::clear_sprites::clear_sprites;
use crate::home::copy2::{
    clear_screen, copy_video_data, load_screen_tiles_from_buffer1, load_screen_tiles_from_buffer2,
    save_screen_tiles_to_buffer1, save_screen_tiles_to_buffer2,
};
use crate::home::delay::delay_frames;
use crate::home::palettes::delay3;
use crate::home::palettes::run_palette_command;
use crate::home::pokemon::{get_mon_header, load_front_sprite_by_mon_index};
use crate::home::text::{clear_screen_area, coord};
use crate::home::tilemap::fill_memory;
use crate::home::vblank::{delay_frame, vblank_interrupt};
use crate::hw::{
    AMNESIA, BIT_BATTLE_ANIMATION, CONF_ANIM, FIRST_SE_ID, GROWL, REST, ROAR, SLP_ANIM, TOSS_ANIM,
};
use crate::ram::{
    H_MUTATE_WX, H_MUTATE_WY, H_WHOSE_TURN, W_ANIM_PALETTE, W_ANIM_SOUND_ID, W_ANIMATION_ID,
    W_ANIMATION_TYPE, W_FB_MODE, W_FB_TILE_COUNTER, W_FREQUENCY_MODIFIER, W_NUM_FB_TILES, W_SUB_ANIM_COUNTER,
    W_SUB_ANIM_FRAME_DELAY, W_SUB_ANIM_SUB_ENTRY_ADDR, W_SUB_ANIM_TRANSFORM, W_TEMP_TILESET_NUM_TILES,
    W_TEMPO_MODIFIER, W_UNUSED_MOVE_ANIM_BYTE, W_WHICH_BATTLE_ANIM_TILESET,
};
use crate::ram::{W_BATTLE_MON_SPECIES, W_ENEMY_MON_SPECIES, W_SLIDE_MON_DELAY, W_TEMP_PIC};
use crate::ram::{W_CUR_ITEM, W_IS_IN_BATTLE, W_NUM_SHAKES, W_POKE_BALL_ANIM_DATA};
use crate::ram::{
    W_DROPLET_TILE, W_FALLING_OBJECT_MOVEMENT_BYTE, W_FALLING_OBJECTS_MOVEMENT_DATA, W_FB_DEST_ADDR,
    W_FLASH_SCREEN_LONG_COUNTER, W_NUM_FALLING_OBJECTS, W_NUM_SHOOTING_BALLS, W_SAVED_Y,
    W_SLIDE_MON_UP_BOTTOM_ROW_LEFT_TILE, W_SPIRAL_BALLS_BASE_X, W_SPIRAL_BALLS_BASE_Y,
    W_SQUISH_MON_CURRENT_DIRECTION, W_TEMP_SCX, W_UNUSED_WATER_DROPLETS_BYTE,
};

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
/// `ShareMoveAnimations`, rzut Poké Ballem — `TossBallAnimation` (`toss_ball_animation`).
///
/// # Uproszczenia
/// Palety Super Game Boya pominięte.
pub async fn move_animation(gb: &mut Gb) {
    // PORSCHE (D82): znacznik dla przyspieszaczy hosta (#28, #29) — pamięci gry nie zmienia; czekanie na dźwięk
    // należy do odcinka, więc przyspiesza razem z animacją.
    let poprzedni = gb.port.zacznij_odcinek(crate::port::Odcinek::AnimacjaAtaku);
    wait_for_sound_to_finish(gb).await;
    // SetAnimationPalette (DMG)
    gb.w8(W_ANIM_PALETTE, 0xE4);
    gb.io.obp0 = 0xE4;
    gb.io.obp1 = 0x6C;
    let id = gb.r8(W_ANIMATION_ID);
    if id != 0 {
        if id == TOSS_ANIM {
            toss_ball_animation(gb).await;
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
    gb.port.zakoncz_odcinek(poprzedni);
}

/// Rzut Poké Ballem: rzut (Poké Ball wysoko, Great Ball środkiem, Ultra i Master Ball nisko), dym, zniknięcie
/// obrazka przeciwnika, potrząsania i dym z powrotem obrazka przy wyrwaniu się; w walce z trenerem rzut odbity.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `TossBallAnimation` (`wPokeBallAnimData`: starsza połowa = liczba animacji
/// z `.PokeBallAnimations`, młodsza = `wNumShakes`; `.BlockBall` z `SFX_FAINT_THUD`).
async fn toss_ball_animation(gb: &mut Gb) {
    if gb.r8(W_IS_IN_BATTLE) == 2 {
        gb.w8(W_ANIMATION_ID, TOSS_ANIM);
        play_animation(gb).await;
        if let Some(id) = gb.data.battle.sfx.id("SFX_FAINT_THUD") {
            crate::home::audio::play_sound_id(gb, id);
        }
        gb.w8(W_ANIMATION_ID, BLOCKBALL_ANIM);
        play_animation(gb).await;
        return;
    }
    let data = gb.r8(W_POKE_BALL_ANIM_DATA);
    gb.w8(W_NUM_SHAKES, data & 0x0F);
    let toss = match gb.r8(W_CUR_ITEM) {
        POKE_BALL => TOSS_ANIM,
        GREAT_BALL => GREATTOSS_ANIM,
        _ => ULTRATOSS_ANIM,
    };
    let sequence = [toss, POOF_ANIM, HIDEPIC_ANIM, SHAKE_ANIM, POOF_ANIM, SHOWPIC_ANIM];
    for anim in sequence.into_iter().take(usize::from(data >> 4)) {
        gb.w8(W_ANIMATION_ID, anim);
        play_animation(gb).await;
    }
}

/// Animacja trafienia według `wAnimationType`: potrząsanie ekranem (pion, poziom szybko/wolno) albo mrugnięcie
/// obrazka przeciwnika, z dźwiękiem trafienia.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `PlayApplyingAttackAnimation`, `AnimationTypePointerTable`,
/// `ShakeScreenVertically` … `ShakeScreenHorizontallySlow2`, `AnimationShakeScreenHorizontallySlow`,
/// `PlayApplyingAttackSound`, `AnimationBlinkEnemyMon`; `engine/gfx/screen_effects.asm` →
/// `PredefShakeScreenVertically`, `PredefShakeScreenHorizontally`.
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
            flip_turn(gb);
            animation_blink_mon(gb).await;
            flip_turn(gb);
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

/// `CallWithTurnFlipped` (połowa): odwraca `hWhoseTurn` (wywołane drugi raz przywraca stronę).
fn flip_turn(gb: &mut Gb) {
    let turn = gb.r8(H_WHOSE_TURN);
    gb.w8(H_WHOSE_TURN, turn ^ 1);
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
    let hl = get_mon_sprite_tile_map_pointer_from_row_count(gb, 7);
    copy_pic_tiles(gb, hl, 7);
    delay3(gb).await;
}

/// W turze przeciwnika AMNESIA i REST używają animacji stanów (`CONF_ANIM`, `SLP_ANIM`).
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `ShareMoveAnimations`.
fn share_move_animations(gb: &mut Gb) {
    if gb.r8(H_WHOSE_TURN) == 0 {
        return;
    }
    let replaced = match gb.r8(W_ANIMATION_ID) {
        AMNESIA => CONF_ANIM,
        REST => SLP_ANIM,
        _ => return,
    };
    gb.w8(W_ANIMATION_ID, replaced);
}

/// Numer efektu dźwiękowego wpisu `a` `MoveSoundTable` i modyfikatory `wFrequencyModifier`/`wTempoModifier`; przy
/// animacji GROWL i ROAR — krzyk atakującego z modyfikatorami dodanymi do `CryData`.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `GetMoveSound`, `IsCryMove`; `home/pokemon.asm` → `GetCryData`.
fn get_move_sound(gb: &mut Gb, a: u8) -> u8 {
    let [sfx, pitch, tempo] = gb
        .data
        .battle
        .sfx
        .move_sounds
        .get(usize::from(a))
        .copied()
        .unwrap_or_default();
    let anim = gb.r8(W_ANIMATION_ID);
    if anim == GROWL || anim == ROAR {
        let species = if gb.r8(H_WHOSE_TURN) != 0 {
            gb.r8(W_ENEMY_MON_SPECIES)
        } else {
            gb.r8(W_BATTLE_MON_SPECIES)
        };
        let cry = get_cry_data(gb, species);
        let freq = gb.r8(W_FREQUENCY_MODIFIER).wrapping_add(pitch);
        gb.w8(W_FREQUENCY_MODIFIER, freq);
        let t = gb.r8(W_TEMPO_MODIFIER).wrapping_add(tempo);
        gb.w8(W_TEMPO_MODIFIER, t);
        cry
    } else {
        gb.w8(W_FREQUENCY_MODIFIER, pitch);
        gb.w8(W_TEMPO_MODIFIER, tempo);
        sfx
    }
}

/// `wAnimSoundID` ≠ `NO_MOVE − 1`: dźwięk ruchu przez `GetMoveSound` i `PlaySound`.
fn play_anim_sound(gb: &mut Gb) {
    let sound = gb.r8(W_ANIM_SOUND_ID);
    if sound != 0xFF {
        let sfx = get_move_sound(gb, sound);
        play_sound_id(gb, sfx);
    }
}

/// Kafelki animacji zestawu `wWhichBattleAnimTileset` (79, 79 albo 64) do `vSprites` od kafelka $31.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `LoadMoveAnimationTiles`, `MoveAnimationTilesPointers` (zestaw 2 = początek
/// zestawu 0).
async fn load_move_animation_tiles(gb: &mut Gb) {
    let (count, tiles) = match gb.r8(W_WHICH_BATTLE_ANIM_TILESET) {
        1 => (79, gb.data.battle.anims.tiles1.clone()),
        2 => (64, gb.data.battle.anims.tiles0.clone()),
        _ => (79, gb.data.battle.anims.tiles0.clone()),
    };
    gb.w8(W_TEMP_TILESET_NUM_TILES, count);
    let tiles: Vec<_> = tiles.into_iter().take(usize::from(count)).collect();
    copy_video_data(gb, 0x31, &tiles).await;
}

/// Wykonuje polecenia animacji: podanimacje (kafelki, bloki klatek) i efekty specjalne z dźwiękami ruchów.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `PlayAnimation` (`.animationLoop`, `.playSubanimation`,
/// `.nextAnimationCommand`, `SpecialEffectPointers`, `GetMoveSound`, `PlaySound`), `LoadMoveAnimationTiles`.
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
            let sound = commands.get(i + 1).copied().unwrap_or(0xFF);
            i += 2;
            if sound != 0xFF {
                gb.w8(W_ANIM_SOUND_ID, sound);
                play_anim_sound(gb);
            }
            special_effect(gb, first).await;
            continue;
        }
        let sound = commands.get(i + 1).copied().unwrap_or(0xFF);
        let sub = commands.get(i + 2).copied().unwrap_or(0);
        i += 3;
        gb.w8(W_SUB_ANIM_FRAME_DELAY, first & 0x3F);
        gb.w8(W_WHICH_BATTLE_ANIM_TILESET, first >> 6);
        gb.w8(W_ANIM_SOUND_ID, sound);
        let saved_obp0 = gb.io.obp0;
        gb.io.obp0 = gb.r8(W_ANIM_PALETTE);
        load_move_animation_tiles(gb).await;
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

/// Dźwięk podanimacji, potem kolejne bloki klatek z efektem animacji po każdym (do zera `wSubAnimCounter`).
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `PlaySubanimation` (`GetMoveSound`, `PlaySound`, `FrameBlockPointers`,
/// `FrameBlockBaseCoords`, `wFBMode`, `DoSpecialEffectByAnimationId`).
async fn play_subanimation(gb: &mut Gb, entries: &[[u8; 3]]) {
    play_anim_sound(gb);
    set_fb_dest_addr(gb, SHADOW_OAM);
    let mut index = 0;
    loop {
        let [block, base, mode] = entries.get(index).copied().unwrap_or([0, 0, 0]);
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
        draw_frame_block(gb, block).await;
        let restart = do_special_effect_by_animation_id(gb).await;
        let left = gb.r8(W_SUB_ANIM_COUNTER).wrapping_sub(1);
        gb.w8(W_SUB_ANIM_COUNTER, left);
        if left == 0 {
            return;
        }
        if restart {
            // `DoBallShakeSpecialEffects`: wskaźnik o 4 wpisy wstecz, potem zwykłe `+3` — 3 wpisy wstecz.
            index = index.saturating_sub(3);
            continue;
        }
        if index + 1 >= entries.len() {
            return;
        }
        index += 1;
    }
}

/// `wFBDestAddr` (big endian: bajt wyższy pod pierwszym adresem).
fn set_fb_dest_addr(gb: &mut Gb, address: u16) {
    let [hi, lo] = address.to_be_bytes();
    gb.w8(W_FB_DEST_ADDR, hi);
    gb.w8(W_FB_DEST_ADDR + 1, lo);
}

/// Wpisuje blok klatki do `wShadowOAM` od `wFBDestAddr` (z przekształceniem `wSubAnimTransform`), czeka
/// `wSubAnimFrameDelay` klatek i zależnie od `wFBMode` czyści OAM i przesuwa adres zapisu.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `DrawFrameBlock` (`.flipHorizontalAndVertical`,
/// `.flipHorizontalTranslateDown`, `.flipBaseCoords`, `.nextTile`, `.resetFrameBlockDestAddr`,
/// `.advanceFrameBlockDestAddr`), `AnimationCleanOAM` (`DelayFrame`, `ClearSprites`).
async fn draw_frame_block(gb: &mut Gb, block: u8) {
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
    let mut de = u16::from_be_bytes([gb.r8(W_FB_DEST_ADDR), gb.r8(W_FB_DEST_ADDR + 1)]);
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
        set_fb_dest_addr(gb, de);
        return;
    }
    let delay = gb.r8(W_SUB_ANIM_FRAME_DELAY);
    delay_frames(gb, delay).await;
    match mode {
        3 => set_fb_dest_addr(gb, de),
        4 => {}
        _ => {
            if gb.r8(W_ANIMATION_ID) != GROWL {
                animation_clean_oam(gb).await;
            }
            set_fb_dest_addr(gb, SHADOW_OAM);
        }
    }
}

/// `AnimationCleanOAM`: `DelayFrame`, potem `ClearSprites`.
async fn animation_clean_oam(gb: &mut Gb) {
    delay_frame(gb).await;
    clear_sprites(gb);
}

/// Efekt animacji po każdym bloku klatki (`AnimationIdSpecialEffects`): błyski ekranu, nuty Growl, Rock Slide,
/// Explosion, Blizzard, Hyper Beam, Thunderbolt, dźwięk Poké Balla.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `DoSpecialEffectByAnimationId`, `AnimationIdSpecialEffects`
/// (`data/battle_anims/special_effects.asm`), `DoGrowlSpecialEffects`, `TailWhipAnimationUnused`,
/// `DoBlizzardSpecialEffects`, `FlashScreenEveryFourFrameBlocks`, `FlashScreenEveryEightFrameBlocks`,
/// `DoExplodeSpecialEffects`, `DoRockSlideSpecialEffects`, `DoPoofSpecialEffects`.
///
/// Rzut i potrząsanie Poké Ballem (ETAP R21): `DoBallTossSpecialEffects` (miganie `rOBP0` przy Ultra i Master Ball,
/// `SFX_BALL_TOSS`, unik ducha MAROWAKA, krótsza animacja w walce z trenerem), `DoBallShakeSpecialEffects`
/// (`SFX_TINK`, 40 klatek, kolejne potrząśnięcie — wynik `true`: podanimacja od nowa).
///
/// # Uproszczenia
/// Rejestr dźwięku `rAUD1SWEEP` przy uniku ducha pominięty; animacje wymiany (`Trade…`) poza zakresem (zapis
/// w konsoli).
async fn do_special_effect_by_animation_id(gb: &mut Gb) -> bool {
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
        return false;
    };
    let counter = gb.r8(W_SUB_ANIM_COUNTER);
    match routine.as_str() {
        "DoBallTossSpecialEffects" => do_ball_toss_special_effects(gb, counter),
        "DoBallShakeSpecialEffects" => return do_ball_shake_special_effects(gb, counter).await,
        "AnimationFlashScreen" => animation_flash_screen(gb).await,
        "TailWhipAnimationUnused" => {
            gb.w8(W_SUB_ANIM_COUNTER, 1);
            delay_frames(gb, 20).await;
        }
        "DoGrowlSpecialEffects" => {
            // CopyData: nuta z wShadowOAM (4 wpisy) do wShadowOAMSprite04
            for i in 0..16 {
                let b = gb.r8(SHADOW_OAM + i);
                gb.w8(SHADOW_OAM + 16 + i, b);
            }
            if counter.wrapping_sub(1) == 0 {
                animation_clean_oam(gb).await;
            }
        }
        "DoBlizzardSpecialEffects" => {
            if matches!(counter, 13 | 9 | 5 | 1) {
                animation_flash_screen(gb).await;
            }
        }
        "FlashScreenEveryFourFrameBlocks" => {
            if counter.trailing_zeros() >= 2 {
                animation_flash_screen(gb).await;
            }
        }
        "FlashScreenEveryEightFrameBlocks" => {
            if counter.trailing_zeros() >= 3 {
                animation_flash_screen(gb).await;
            }
        }
        "DoExplodeSpecialEffects" => {
            if counter == 1 {
                animation_hide_mon_pic(gb);
            } else if counter.trailing_zeros() >= 2 {
                animation_flash_screen(gb).await;
            }
        }
        "DoRockSlideSpecialEffects" => {
            if counter < 12 {
                if counter >= 8 {
                    shake_screen_horizontally(gb, 1).await;
                    shake_screen_vertically(gb, 1).await;
                } else if counter == 1 {
                    animation_flash_screen(gb).await;
                }
            }
        }
        "DoPoofSpecialEffects" => {
            if counter == 5 {
                play_sound(gb, Sfx::BallPoof);
            }
        }
        "TradeHidePokemon" => {
            if counter == 6 {
                clear_screen_area(gb, coord(7, 2), 7, 7);
            }
        }
        "TradeShakePokeball" => {
            if counter == 1 {
                trade_shake_pokeball(gb).await;
            }
        }
        "TradeJumpPokeball" => trade_jump_pokeball(gb).await,
        other => gb.port.log(&format!("{other} — efekt poza zakresem portu")),
    }
    false
}

/// Przesuwa Y czterech pierwszych sprite'ów `wShadowOAM` o `distance` (ETAP R43: Poké Ball wymiany).
fn move_ball(gb: &mut Gb, distance: u8) {
    for entry in 0..4 {
        let at = SHADOW_OAM + entry * 4;
        let y = gb.r8(at).wrapping_add(distance);
        gb.w8(at, y);
    }
}

/// Koniec potrząsania Poké Ballem w animacji wymiany: piłka podskakuje (−12, −12, −8 co 3 klatki), sprite'y
/// znikają, dźwięk maszyny wymiany.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `TradeShakePokeball` (`BallMoveDistances1`, `AnimationCleanOAM`,
/// `SFX_TRADE_MACHINE`).
async fn trade_shake_pokeball(gb: &mut Gb) {
    for distance in [12_u8.wrapping_neg(), 12_u8.wrapping_neg(), 8_u8.wrapping_neg()] {
        move_ball(gb, distance);
        delay3(gb).await;
    }
    animation_clean_oam(gb).await;
    play_sound(gb, Sfx::TradeMachine);
}

/// Poké Ball skacze w animacji wymiany: przesunięcia `BallMoveDistances2` co 5 klatek z przewinięciem tła o 8 px
/// w lewo, `SFX_SWAP` przed odległością 12 i na końcu, potem `ClearScreen`.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `TradeJumpPokeball` (`BallMoveDistances2`, `.playSound`, `jp z, ClearScreen`).
async fn trade_jump_pokeball(gb: &mut Gb) {
    const BALL_MOVE_DISTANCES2: [u8; 8] = [11, 12, 0xF4, 0xF9, 7, 12, 0xF8, 8];
    for (i, distance) in BALL_MOVE_DISTANCES2.iter().enumerate() {
        move_ball(gb, *distance);
        let next = BALL_MOVE_DISTANCES2.get(i + 1).copied().unwrap_or(0xFF);
        if next == 12 || next == 0xFF {
            play_sound(gb, Sfx::Swap);
        }
        delay_frames(gb, 5).await;
        gb.hram.scx = gb.hram.scx.wrapping_sub(8);
    }
    crate::home::copy2::clear_screen(gb).await;
}

/// `DoBallTossSpecialEffects` (patrz [`do_special_effect_by_animation_id`]).
fn do_ball_toss_special_effects(gb: &mut Gb, counter: u8) {
    if gb.r8(W_CUR_ITEM) <= ULTRA_BALL {
        gb.io.obp0 ^= 0b0011_1100;
    }
    if counter == 11 {
        crate::home::audio::play_sound(gb, Sfx::BallToss);
    }
    if gb.r8(W_IS_IN_BATTLE) == 2 {
        if counter == 3 {
            gb.w8(W_SUB_ANIM_COUNTER, 2);
        }
        return;
    }
    if gb.r8(W_POKE_BALL_ANIM_DATA) == 0x10 && matches!(counter, 1..=3) {
        // .moveGhostMarowakLeft: 7 wierszy od (17, 0), `AnimCopyRowRight` po 7 kafelków.
        for row in 0..7 {
            let mut at = coord(17, 0) + row * 20;
            for _ in 0..7 {
                let tile = gb.r8(at);
                gb.w8(at.wrapping_add(1), tile);
                at = at.wrapping_sub(1);
            }
        }
    }
}

/// `DoBallShakeSpecialEffects`; `true` = kolejne potrząśnięcie (podanimacja od nowa, `wSubAnimCounter` = 5).
async fn do_ball_shake_special_effects(gb: &mut Gb, counter: u8) -> bool {
    if counter == 4 {
        crate::home::audio::play_sound(gb, Sfx::Tink);
        delay_frames(gb, 40).await;
    }
    if gb.r8(W_SUB_ANIM_COUNTER) != 1 {
        return false;
    }
    let shakes = gb.r8(W_NUM_SHAKES).wrapping_sub(1);
    gb.w8(W_NUM_SHAKES, shakes);
    if shakes == 0 {
        return false;
    }
    gb.w8(W_SUB_ANIM_COUNTER, 5);
    true
}

/// Efekt specjalny `id` polecenia animacji (`SpecialEffectPointers`).
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `PlayAnimation` (`.searchSpecialEffectTableLoop`, `jp hl`),
/// `data/battle_anims/special_effect_pointers.asm`.
async fn special_effect(gb: &mut Gb, id: u8) {
    let routine = gb
        .data
        .battle
        .anims
        .special_effects
        .iter()
        .find(|(e, _)| *e == id)
        .map_or_else(String::new, |(_, r)| r.clone());
    match routine.as_str() {
        "AnimationFlashScreen" => animation_flash_screen(gb).await,
        "AnimationDarkScreenPalette" => gb.io.bgp = 0x6F,
        "AnimationResetScreenPalette" => gb.io.bgp = 0xE4,
        "AnimationDarkenMonPalette" => gb.io.bgp = 0xF9,
        "AnimationLightScreenPalette" => gb.io.bgp = 0x90,
        "AnimationShakeScreen" => shake_screen_horizontally(gb, 8).await,
        "AnimationWaterDropletsEverywhere" => animation_water_droplets_everywhere(gb).await,
        "AnimationFlashScreenLong" => animation_flash_screen_long(gb).await,
        "AnimationSlideMonUp" => animation_slide_mon_up(gb).await,
        "AnimationSlideMonDown" => animation_slide_mon_down(gb).await,
        "AnimationFlashMonPic" => animation_flash_mon_pic(gb).await,
        "AnimationSlideMonOff" => animation_slide_mon_off(gb).await,
        "AnimationBlinkMon" => animation_blink_mon(gb).await,
        "AnimationMoveMonHorizontally" => animation_move_mon_horizontally(gb).await,
        "AnimationResetMonPosition" => animation_reset_mon_position(gb).await,
        "AnimationHideMonPic" => animation_hide_mon_pic(gb),
        "AnimationSquishMonPic" => animation_squish_mon_pic(gb).await,
        "AnimationShootBallsUpward" => animation_shoot_balls_upward(gb).await,
        "AnimationShootManyBallsUpward" => animation_shoot_many_balls_upward(gb).await,
        "AnimationBoundUpAndDown" => {
            for _ in 0..5 {
                animation_slide_mon_down(gb).await;
            }
            animation_show_mon_pic(gb).await;
        }
        "AnimationMinimizeMon" => animation_minimize_mon(gb).await,
        "AnimationSlideMonDownAndHide" => animation_slide_mon_down_and_hide(gb).await,
        "AnimationTransformMon" => animation_transform_mon(gb).await,
        "AnimationLeavesFalling" => {
            let saved = gb.io.obp0;
            gb.io.obp0 = gb.r8(W_ANIM_PALETTE);
            animation_falling_objects(gb, 0x37, 3).await;
            gb.io.obp0 = saved;
        }
        "AnimationPetalsFalling" => {
            animation_falling_objects(gb, 0x71, 20).await;
            clear_sprites(gb);
        }
        "AnimationSlideMonHalfOff" => {
            slide_mon_off(gb, 4, 4).await;
            delay3(gb).await;
        }
        "AnimationShakeEnemyHUD" => animation_shake_enemy_hud(gb).await,
        "AnimationSpiralBallsInward" => animation_spiral_balls_inward(gb).await,
        "AnimationDelay10" => delay_frames(gb, 10).await,
        "AnimationFlashEnemyMonPic" => {
            flip_turn(gb);
            animation_flash_mon_pic(gb).await;
            flip_turn(gb);
        }
        "AnimationHideEnemyMonPic" => {
            gb.hram.auto_bg_transfer_enabled = 0;
            flip_turn(gb);
            animation_hide_mon_pic(gb);
            flip_turn(gb);
            gb.hram.auto_bg_transfer_enabled = 1;
            delay3(gb).await;
        }
        "AnimationBlinkEnemyMon" => {
            flip_turn(gb);
            animation_blink_mon(gb).await;
            flip_turn(gb);
        }
        "AnimationShowMonPic" => animation_show_mon_pic(gb).await,
        "AnimationShowEnemyMonPic" => {
            flip_turn(gb);
            animation_show_mon_pic(gb).await;
            flip_turn(gb);
        }
        "AnimationSlideEnemyMonOff" => {
            flip_turn(gb);
            animation_slide_mon_off(gb).await;
            flip_turn(gb);
        }
        "AnimationShakeBackAndForth" => animation_shake_back_and_forth(gb).await,
        "AnimationSubstitute" => animation_substitute(gb).await,
        "AnimationWavyScreen" => animation_wavy_screen(gb).await,
        other => gb.port.log(&format!("nieznany efekt animacji {other}")),
    }
}

/// `AnimationFlashScreen`: tło w odwróconych kolorach (2 klatki), białe (2 klatki), potem poprzednia paleta.
async fn animation_flash_screen(gb: &mut Gb) {
    let saved = gb.io.bgp;
    gb.io.bgp = 0x1B;
    delay_frames(gb, 2).await;
    gb.io.bgp = 0;
    delay_frames(gb, 2).await;
    gb.io.bgp = saved;
}

/// Miga paletami tła `FlashScreenLongMonochrome` trzy razy (pierwszy obieg po 2 klatki, następne po 1).
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AnimationFlashScreenLong`, `FlashScreenLongDelay`.
async fn animation_flash_screen_long(gb: &mut Gb) {
    gb.w8(W_FLASH_SCREEN_LONG_COUNTER, 3);
    let palettes = gb.data.battle.anims.flash_screen_long.clone();
    loop {
        for &p in palettes.iter().take_while(|&&p| p != 1) {
            gb.io.bgp = p;
            let delay = if gb.r8(W_FLASH_SCREEN_LONG_COUNTER) == 3 {
                2
            } else {
                1
            };
            delay_frames(gb, delay).await;
        }
        let left = gb.r8(W_FLASH_SCREEN_LONG_COUNTER).wrapping_sub(1);
        gb.w8(W_FLASH_SCREEN_LONG_COUNTER, left);
        if left == 0 {
            return;
        }
    }
}

/// `BattleAnimWriteOAMEntry`: `e` += 8, wpis (Y = `e`, X = `wBaseCoordX`, kafelek `d`, atrybuty 0) pod `hl`;
/// zwraca nowe (`hl`, `e`).
fn battle_anim_write_oam_entry(gb: &mut Gb, hl: u16, e: u8, d: u8) -> (u16, u8) {
    let e = e.wrapping_add(8);
    let x = gb.r8(BASE_COORD_X);
    for (i, value) in (0_u16..).zip([e, x, d, 0]) {
        gb.w8(hl.wrapping_add(i), value);
    }
    (hl.wrapping_add(4), e)
}

/// Krople wody na całym ekranie przesuwane w 32 krokach (Surf, Mist, Toxic).
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AnimationWaterDropletsEverywhere`, `_AnimationWaterDroplets`.
async fn animation_water_droplets_everywhere(gb: &mut Gb) {
    gb.w8(W_WHICH_BATTLE_ANIM_TILESET, 0);
    load_move_animation_tiles(gb).await;
    gb.w8(BASE_COORD_X, 0xF0); // -16
    gb.w8(W_DROPLET_TILE, 0x71);
    for _ in 0..32 {
        for (y, unused) in [(16, 0), (24, 32)] {
            gb.w8(BASE_COORD_Y, y);
            gb.w8(W_UNUSED_WATER_DROPLETS_BYTE, unused);
            let mut hl = SHADOW_OAM;
            loop {
                let y = gb.r8(BASE_COORD_Y);
                let x = gb.r8(BASE_COORD_X).wrapping_add(27);
                gb.w8(BASE_COORD_X, x);
                let tile = gb.r8(W_DROPLET_TILE);
                for (i, value) in (0_u16..).zip([y, x, tile, 0]) {
                    gb.w8(hl.wrapping_add(i), value);
                }
                hl = hl.wrapping_add(4);
                if x < 144 {
                    continue;
                }
                gb.w8(BASE_COORD_X, x.wrapping_sub(168));
                let y = y.wrapping_add(16);
                gb.w8(BASE_COORD_Y, y);
                if y >= 112 {
                    break;
                }
            }
            animation_clean_oam(gb).await;
            delay_frame(gb).await;
        }
    }
}

/// Przesuwa obrazek strony `hWhoseTurn` w górę 7 razy (po 2 klatki), dokładając od dołu kolejne wiersze kafelków.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AnimationSlideMonUp`, `_AnimationSlideMonUp` (`CopyData` wierszy,
/// `wSlideMonUpBottomRowLeftTile`).
async fn animation_slide_mon_up(gb: &mut Gb) {
    let enemy = gb.r8(H_WHOSE_TURN) != 0;
    let (hl, de, first, bottom) = if enemy {
        (coord(12, 1), coord(12, 0), 0xFF, coord(12, 6))
    } else {
        (coord(1, 6), coord(1, 5), 0x30, coord(1, 11))
    };
    gb.w8(W_SLIDE_MON_UP_BOTTOM_ROW_LEFT_TILE, first);
    for _ in 0..7 {
        let (mut from, mut to) = (hl, de);
        for _ in 0..6 {
            for i in 0..7 {
                let b = gb.r8(from.wrapping_add(i));
                gb.w8(to.wrapping_add(i), b);
            }
            (from, to) = (to.wrapping_add(40), from);
        }
        let mut a = gb.r8(W_SLIDE_MON_UP_BOTTOM_ROW_LEFT_TILE).wrapping_add(1);
        gb.w8(W_SLIDE_MON_UP_BOTTOM_ROW_LEFT_TILE, a);
        for i in 0..7 {
            gb.w8(bottom.wrapping_add(i), a);
            a = a.wrapping_add(7);
        }
        delay_frames(gb, 2).await;
    }
}

/// `AnimationBlinkMon`: obrazek strony `hWhoseTurn` znika i wraca 6 razy (po 5 klatek).
async fn animation_blink_mon(gb: &mut Gb) {
    for _ in 0..6 {
        animation_hide_mon_pic(gb);
        delay_frames(gb, 5).await;
        animation_show_mon_pic(gb).await;
        delay_frames(gb, 5).await;
    }
}

/// `AnimationMoveMonHorizontally`: obrazek przesunięty o kafelek do środka ekranu (gracz (2, 5), przeciwnik
/// (11, 0)), 3 klatki.
async fn animation_move_mon_horizontally(gb: &mut Gb) {
    animation_hide_mon_pic(gb);
    let hl = if gb.r8(H_WHOSE_TURN) != 0 {
        coord(11, 0)
    } else {
        coord(2, 5)
    };
    copy_pic_tiles_split(gb, hl, 7).await;
    delay_frames(gb, 3).await;
}

/// `AnimationResetMonPosition`: czyści obrazek przesunięty przez [`animation_move_mon_horizontally`] i rysuje go na
/// zwykłym miejscu.
async fn animation_reset_mon_position(gb: &mut Gb) {
    let at = if gb.r8(H_WHOSE_TURN) != 0 {
        coord(11, 0)
    } else {
        coord(2, 5)
    };
    clear_screen_area(gb, at, 7, 7);
    animation_show_mon_pic(gb).await;
}

/// Ściska obrazek w poziomie aż zniknie (Teleport, Sky Attack).
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AnimationSquishMonPic`, `_AnimationSquishMonPic`, `AnimCopyRowLeft`,
/// `AnimCopyRowRight` (`ld c, 2` / `jp DelayFrame` — jedna klatka).
async fn animation_squish_mon_pic(gb: &mut Gb) {
    for _ in 0..4 {
        let (hl, de) = if gb.r8(H_WHOSE_TURN) != 0 {
            (coord(16, 0), coord(14, 0))
        } else {
            (coord(5, 5), coord(3, 5))
        };
        gb.w8(W_SQUISH_MON_CURRENT_DIRECTION, 0);
        squish_rows(gb, hl, false).await;
        gb.w8(W_SQUISH_MON_CURRENT_DIRECTION, 1);
        squish_rows(gb, de, true).await;
    }
    animation_hide_mon_pic(gb);
    delay_frame(gb).await;
}

/// `_AnimationSquishMonPic`: 7 wierszy od `hl` — 3 kafelki o jeden w lewo (albo w prawo), zwolniony kafelek pusty;
/// `Delay3`.
async fn squish_rows(gb: &mut Gb, hl: u16, right: bool) {
    let mut row = hl;
    for _ in 0..7 {
        let mut at = row;
        for _ in 0..3 {
            let b = gb.r8(at);
            if right {
                gb.w8(at.wrapping_add(1), b);
                at = at.wrapping_sub(1);
            } else {
                gb.w8(at.wrapping_sub(1), b);
                at = at.wrapping_add(1);
            }
        }
        let blank = if right {
            at.wrapping_add(1)
        } else {
            at.wrapping_sub(1)
        };
        gb.w8(blank, 0x7F);
        row = row.wrapping_add(20);
    }
    delay3(gb).await;
}

/// Jedna kolumna 5 „kul energii” wylatujących w górę (Teleport, Sky Attack).
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AnimationShootBallsUpward`.
async fn animation_shoot_balls_upward(gb: &mut Gb) {
    let (y, x) = if gb.r8(H_WHOSE_TURN) != 0 {
        (0, 16 * 8)
    } else {
        (6 * 8, 5 * 8)
    };
    gb.w8(BASE_COORD_Y, y);
    gb.w8(BASE_COORD_X, x);
    shoot_balls_upward(gb, 5, 1).await;
    animation_clean_oam(gb).await;
}

/// `_AnimationShootBallsUpward`: `b` kul nad sobą, przesuwanych o 4 piksele w górę co `c` klatek, aż każda dojdzie
/// do `wBaseCoordY` + 8.
async fn shoot_balls_upward(gb: &mut Gb, b: u8, c: u8) {
    gb.w8(W_WHICH_BATTLE_ANIM_TILESET, 0);
    load_move_animation_tiles(gb).await;
    let (mut hl, mut e) = (SHADOW_OAM, gb.r8(BASE_COORD_Y));
    for _ in 0..b {
        (hl, e) = battle_anim_write_oam_entry(gb, hl, e, 0x7A);
    }
    delay_frame(gb).await;
    gb.w8(W_NUM_SHOOTING_BALLS, b);
    loop {
        let mut hl = SHADOW_OAM;
        for _ in 0..b {
            let top = gb.r8(BASE_COORD_Y).wrapping_add(8);
            let y = gb.r8(hl);
            if y == top {
                gb.w8(hl, 0);
                let left = gb.r8(W_NUM_SHOOTING_BALLS).wrapping_sub(1);
                gb.w8(W_NUM_SHOOTING_BALLS, left);
            } else {
                gb.w8(hl, y.wrapping_sub(4));
            }
            hl = hl.wrapping_add(4);
        }
        delay_frames(gb, c).await;
        if gb.r8(W_NUM_SHOOTING_BALLS) == 0 {
            return;
        }
    }
}

/// Kilka kolumn kul energii (`UpwardBallsAnimXCoordinates…`).
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AnimationShootManyBallsUpward`.
async fn animation_shoot_many_balls_upward(gb: &mut Gb) {
    let (xs, y) = if gb.r8(H_WHOSE_TURN) != 0 {
        (gb.data.battle.anims.upward_balls_enemy.clone(), 0x28)
    } else {
        (gb.data.battle.anims.upward_balls_player.clone(), 0x50)
    };
    gb.w8(W_SAVED_Y, y);
    for x in xs {
        let saved = gb.r8(W_SAVED_Y);
        gb.w8(BASE_COORD_Y, saved);
        if x == 0xFF {
            break;
        }
        gb.w8(BASE_COORD_X, x);
        shoot_balls_upward(gb, 4, 1).await;
    }
    animation_clean_oam(gb).await;
}

/// Obrazek zsuwa się o 2 i 4 wiersze (po 8 klatek) i znika; `wTempPic` wyzerowany do obrazka strony (Acid Armor).
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AnimationSlideMonDownAndHide` (`TILEMAP_SLIDE_DOWN_MON_PIC_7X5`, `_7X3`).
async fn animation_slide_mon_down_and_hide(gb: &mut Gb) {
    for (tiles, rows) in [
        (gb.data.battle.anims.slide_down_7x5.clone(), 5),
        (gb.data.battle.anims.slide_down_7x3.clone(), 3),
    ] {
        animation_hide_mon_pic(gb);
        let hl = get_mon_sprite_tile_map_pointer_from_row_count(gb, rows);
        let base = if gb.r8(H_WHOSE_TURN) != 0 { 0 } else { 0x31 };
        gb.hram.auto_bg_transfer_enabled = 0;
        copy_tile_ids_from_list(gb, hl, base, &tiles, rows, 7);
        delay_frames(gb, 8).await;
    }
    animation_hide_mon_pic(gb);
    clear_temp_pic(gb);
    copy_temp_pic_to_mon_pic(gb).await;
}

/// Spadające liście (`d` = $37, 3 obiekty) albo płatki ($71, 20 obiektów) aż pierwszy dojdzie do Y = 104.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AnimationFallingObjects`, `InitMultipleObjectsOAM`,
/// `FallingObjects_InitXCoords`, `FallingObjects_InitMovementData`, `FallingObjects_UpdateMovementByte`,
/// `FallingObjects_UpdateOAMEntry`.
async fn animation_falling_objects(gb: &mut Gb, d: u8, count: u8) {
    gb.w8(W_NUM_FALLING_OBJECTS, count);
    init_multiple_objects_oam(gb, 1, count, d).await;
    let initial_x = gb.data.battle.anims.falling_initial_x.clone();
    let initial_movement = gb.data.battle.anims.falling_initial_movement.clone();
    for i in 0..count {
        let x = initial_x.get(usize::from(i)).copied().unwrap_or(0);
        gb.w8(SHADOW_OAM + 1 + 4 * u16::from(i), x);
        let m = initial_movement.get(usize::from(i)).copied().unwrap_or(0);
        gb.w8(W_FALLING_OBJECTS_MOVEMENT_DATA + u16::from(i), m);
    }
    gb.w8(SHADOW_OAM, 0);
    let deltas = gb.data.battle.anims.falling_delta_xs.clone();
    loop {
        for i in 0..gb.r8(W_NUM_FALLING_OBJECTS) {
            let slot = W_FALLING_OBJECTS_MOVEMENT_DATA + u16::from(i);
            // FallingObjects_UpdateMovementByte
            let mut m = gb.r8(slot).wrapping_add(1);
            if m & 0x7F == 9 {
                m = (m & 0x80) ^ 0x80;
            }
            gb.w8(W_FALLING_OBJECT_MOVEMENT_BYTE, m);
            // FallingObjects_UpdateOAMEntry
            let entry = SHADOW_OAM + 4 * u16::from(i);
            let y = gb.r8(entry).wrapping_add(2);
            gb.w8(entry, if y < 112 { y } else { 160 });
            let delta = deltas.get(usize::from(m & 0x7F)).copied().unwrap_or(0);
            let x = gb.r8(entry + 1);
            let (x, attr) = if m & 0x80 != 0 {
                (x.wrapping_sub(delta), OAM_XFLIP)
            } else {
                (x.wrapping_add(delta), 0)
            };
            gb.w8(entry + 1, x);
            gb.w8(entry + 3, attr);
            gb.w8(slot, m);
        }
        delay3(gb).await;
        if gb.r8(SHADOW_OAM) == 104 {
            return;
        }
    }
}

/// `InitMultipleObjectsOAM`: kafelki zestawu `tileset`, potem `c` wpisów OAM z kafelkiem `d` (Y co 8 od 8, X = 0).
async fn init_multiple_objects_oam(gb: &mut Gb, tileset: u8, c: u8, d: u8) {
    gb.w8(W_WHICH_BATTLE_ANIM_TILESET, tileset);
    load_move_animation_tiles(gb).await;
    gb.w8(BASE_COORD_X, 0);
    let (mut hl, mut e) = (SHADOW_OAM, 0);
    for _ in 0..c {
        (hl, e) = battle_anim_write_oam_entry(gb, hl, e, d);
    }
}

/// Trzy kule wkręcające się spiralą w obrazek (Focus Energy), potem błysk ekranu.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AnimationSpiralBallsInward`, `SpiralBallAnimationCoordinates`.
async fn animation_spiral_balls_inward(gb: &mut Gb) {
    let (base_y, base_x) = if gb.r8(H_WHOSE_TURN) != 0 {
        (0xD8, 80)
    } else {
        (0, 0)
    };
    gb.w8(W_SPIRAL_BALLS_BASE_Y, base_y);
    gb.w8(W_SPIRAL_BALLS_BASE_X, base_x);
    init_multiple_objects_oam(gb, 0, 3, 0x7A).await;
    let coords = gb.data.battle.anims.spiral_ball_coords.clone();
    let mut start = 0;
    'frames: loop {
        let mut hl = start;
        let mut de = SHADOW_OAM;
        for _ in 0..3 {
            let y = coords.get(hl).copied().unwrap_or(0xFF);
            if y == 0xFF {
                break 'frames;
            }
            let x = coords.get(hl + 1).copied().unwrap_or(0);
            let by = gb.r8(W_SPIRAL_BALLS_BASE_Y);
            gb.w8(de, by.wrapping_add(y));
            let bx = gb.r8(W_SPIRAL_BALLS_BASE_X);
            gb.w8(de + 1, bx.wrapping_add(x));
            de = de.wrapping_add(4);
            hl += 2;
        }
        delay_frames(gb, 5).await;
        start += 2;
    }
    animation_clean_oam(gb).await;
    animation_flash_screen(gb).await;
}

/// Potrząsanie HUD-em przeciwnika: kopia obrazka gracza w sprite'ach, tło w `vBGMap0` przewijane `hSCX`, okno
/// zasłania dół ekranu.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AnimationShakeEnemyHUD`, `ShakeEnemyHUD_WritePlayerMonPicOAM`,
/// `ShakeEnemyHUD_ShakeBG`, `BattleAnimCopyTileMapToVRAM`.
async fn animation_shake_enemy_hud(gb: &mut Gb) {
    use crate::engine::battle::core::V_BACK_PIC;
    let tiles: Vec<_> = (0..PIC_TILES)
        .map(|i| {
            gb.vram
                .tiles
                .get(usize::from(V_BACK_PIC + i))
                .copied()
                .unwrap_or([0; 64])
        })
        .collect();
    copy_video_data(gb, 0, &tiles).await;
    gb.hram.scx = 0;
    battle_anim_copy_tile_map_to_vram(gb, 0x9800).await;
    gb.hram.wy = 144;
    battle_anim_copy_tile_map_to_vram(gb, 0x9C00 - 0x20 * 7).await;
    gb.hram.wy = 7 * 8;
    // ShakeEnemyHUD_WritePlayerMonPicOAM
    gb.w8(BASE_COORD_X, 0x10);
    gb.w8(BASE_COORD_Y, 0x30);
    let (mut hl, mut d) = (SHADOW_OAM, 0_u8);
    for column in 0..7 {
        let mut e = gb.r8(BASE_COORD_Y);
        for _ in 0..5 {
            (hl, e) = battle_anim_write_oam_entry(gb, hl, e, d);
            d = d.wrapping_add(1);
        }
        if column == 6 {
            break;
        }
        d = d.wrapping_add(2);
        let x = gb.r8(BASE_COORD_X).wrapping_add(8);
        gb.w8(BASE_COORD_X, x);
    }
    battle_anim_copy_tile_map_to_vram(gb, 0x9800).await;
    animation_hide_mon_pic(gb);
    delay3(gb).await;
    // ShakeEnemyHUD_ShakeBG (d = 2, e = 8)
    let temp = gb.hram.scx;
    gb.w8(W_TEMP_SCX, temp);
    for _ in 0..8 {
        gb.hram.scx = gb.r8(W_TEMP_SCX).wrapping_add(2);
        delay_frames(gb, 2).await;
        gb.hram.scx = gb.r8(W_TEMP_SCX).wrapping_sub(2);
        delay_frames(gb, 2).await;
    }
    gb.hram.scx = gb.r8(W_TEMP_SCX);
    animation_show_mon_pic(gb).await;
    clear_sprites(gb);
    gb.hram.wy = 144;
    battle_anim_copy_tile_map_to_vram(gb, 0x9C00).await;
    gb.hram.wy = 0;
    save_screen_tiles_to_buffer1(gb);
    battle_anim_copy_tile_map_to_vram(gb, 0x9800).await;
    clear_screen(gb).await;
    delay3(gb).await;
    load_screen_tiles_from_buffer1(gb);
    battle_anim_copy_tile_map_to_vram(gb, 0x9C00).await;
}

/// `BattleAnimCopyTileMapToVRAM`: `hAutoBGTransferDest` = `hl`, `Delay3`.
async fn battle_anim_copy_tile_map_to_vram(gb: &mut Gb, hl: u16) {
    gb.hram.auto_bg_transfer_dest = hl;
    delay3(gb).await;
}

/// Obrazek drga szybko w lewo i w prawo 16 razy (Double Team; obrazek znika na końcu).
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AnimationShakeBackAndForth` (drugie `ClearScreenArea` czyści od lewej pozycji —
/// 9 kolumn obejmuje obie).
async fn animation_shake_back_and_forth(gb: &mut Gb) {
    let (hl, de) = if gb.r8(H_WHOSE_TURN) != 0 {
        (coord(11, 0), coord(13, 0))
    } else {
        (coord(0, 5), coord(2, 5))
    };
    for _ in 0..16 {
        copy_pic_tiles(gb, hl, 7);
        delay3(gb).await;
        clear_screen_area(gb, hl, 7, 9);
        copy_pic_tiles(gb, de, 7);
        delay3(gb).await;
        clear_screen_area(gb, hl, 7, 9);
    }
}

/// Liczba obiegów pętli `AnimationWavyScreen` przypadających na klatkę (pętla czeka na linię 143 i H-blank bez
/// `DelayFrame`; zmierzone w trace'ie `dziki_animacje_ekran`).
const WAVY_SCREEN_ITERATIONS_PER_FRAME: u16 = 2;

/// Falujący ekran (Psywave, Psychic): `rSCX` zmieniany co linię według `WavyScreenLineOffsets` przez 255 obiegów.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AnimationWavyScreen`, `WavyScreen_SetSCX`.
///
/// # Zgodność ze sprzętem
/// Pętla na `rLY`/`rSTAT` bez `DelayFrame` robi 2 obiegi na klatkę (trace `dziki_animacje_ekran`: BC maleje o 2,
/// 127 klatek); `rSCX` w chwili VBlank jak w emulatorze.
///
/// # Uproszczenia
/// Przesunięcia linii w obrazie jako efekt rastrowy (`raster_scx`), bez liczenia cykli H-blank.
async fn animation_wavy_screen(gb: &mut Gb) {
    battle_anim_copy_tile_map_to_vram(gb, 0x9800).await;
    delay3(gb).await;
    gb.hram.auto_bg_transfer_enabled = 0;
    gb.hram.wy = 144;
    let offsets = gb.data.battle.anims.wavy_offsets.clone();
    let len = offsets
        .iter()
        .position(|&o| o == 0x80)
        .unwrap_or(offsets.len())
        .max(1);
    let mut start = 0;
    let mut iterations = 0_u16;
    for _ in 0..255 {
        start = (start + 1) % len;
        iterations += 1;
        gb.io.scx = offsets.get((start + len - 1) % len).copied().unwrap_or(0);
        if iterations.is_multiple_of(WAVY_SCREEN_ITERATIONS_PER_FRAME) {
            // Linie 0–143 z kolejnymi przesunięciami; w chwili VBlank `rSCX` ma ostatnią zapisaną wartość (z emulatora:
            // wpis o jeden przed początkiem następnego obiegu).
            gb.io.raster_scx = (0..144_u8)
                .map(|line| {
                    (
                        line,
                        offsets
                            .get((start + usize::from(line)) % len)
                            .copied()
                            .unwrap_or(0),
                    )
                })
                .collect();
            vblank_interrupt(gb).await;
        }
    }
    gb.hram.wy = 0;
    // Nieparzysty ostatni obieg kończy się na linii 143 — VBlank wypada w `CopyData` `SaveScreenTilesToBuffer2`.
    if !iterations.is_multiple_of(WAVY_SCREEN_ITERATIONS_PER_FRAME) {
        vblank_interrupt(gb).await;
    }
    save_screen_tiles_to_buffer2(gb);
    clear_screen(gb).await;
    gb.hram.auto_bg_transfer_enabled = 1;
    delay3(gb).await;
    load_screen_tiles_from_buffer2(gb);
    battle_anim_copy_tile_map_to_vram(gb, 0x9C00).await;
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

/// [`copy_pic_tiles`] z możliwym VBlank w środku `CopyTileIDs` (wyrocznia `# pc` z HL = pole kafelka; w grze bez;
/// ETAP R24 — przesunięcie obrazka przeciwnika w TAIL WHIP).
async fn copy_pic_tiles_split(gb: &mut Gb, hl: u16, rows: u8) {
    let base = if gb.r8(H_WHOSE_TURN) != 0 { 0 } else { 0x31 };
    gb.hram.auto_bg_transfer_enabled = 0;
    *gb.hram.down_arrow_blink_count1() = base; // hBaseTileID ($FF8B)
    let tiles = gb.data.battle.front_tilemap.clone();
    let mut source = tiles.iter();
    for row in 0..u16::from(rows) {
        for column in 0..7_u16 {
            let at = hl.wrapping_add(row * 20).wrapping_add(column);
            crate::home::update_sprites::work_vblank_at_hl(gb, "CopyTileIDs", at, false).await;
            let tile = source.next().copied().unwrap_or(0).wrapping_add(base);
            write_tile(gb, at, tile);
        }
    }
    gb.hram.auto_bg_transfer_enabled = 1;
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
    slide_mon_off(gb, 8, 3).await;
}

/// `_AnimationSlideMonOff`: `e` kroków po kafelku, po każdym `wSlideMonDelay` (= `delay`) klatek.
async fn slide_mon_off(gb: &mut Gb, e: u8, delay: u8) {
    gb.w8(W_SLIDE_MON_DELAY, delay);
    let enemy = gb.r8(H_WHOSE_TURN) != 0;
    let start = if enemy { coord(12, 0) } else { coord(0, 5) };
    for _ in 0..e {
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

/// `wCoordAdjustmentAmount` ($D08A).
pub const W_COORD_ADJUSTMENT_AMOUNT: u16 = 0xD08A;

/// X kolejnych `count` wpisów `wShadowOAM` od `sprite` += `wCoordAdjustmentAmount`; wpis z X ≥ 168 chowa się pod
/// ekran (Y = 160).
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AdjustOAMBlockXPos2` (`AdjustOAMBlockXPos` z adresem w `de`).
pub fn adjust_oam_block_x_pos2(gb: &mut Gb, sprite: usize, count: usize) {
    let amount = gb.r8(W_COORD_ADJUSTMENT_AMOUNT);
    for i in sprite..sprite + count {
        let Some(x) = gb.wram.shadow_oam.get(i * 4 + 1).copied() else {
            return;
        };
        let x = x.wrapping_add(amount);
        if x >= 168
            && let Some(y) = gb.wram.shadow_oam.get_mut(i * 4)
        {
            *y = 160;
        }
        if let Some(slot) = gb.wram.shadow_oam.get_mut(i * 4 + 1) {
            *slot = x;
        }
    }
}

/// Y kolejnych `count` wpisów `wShadowOAM` od `sprite` += `wCoordAdjustmentAmount`; przy Y ≥ 112 błąd oryginału
/// wpisuje 160 do atrybutów poprzedniego wpisu.
///
/// # Źródło asm
/// `engine/battle/animations.asm` → `AdjustOAMBlockYPos2` (`AdjustOAMBlockYPos` z adresem w `de`).
pub fn adjust_oam_block_y_pos2(gb: &mut Gb, sprite: usize, count: usize) {
    let amount = gb.r8(W_COORD_ADJUSTMENT_AMOUNT);
    for i in sprite..sprite + count {
        let Some(y) = gb.wram.shadow_oam.get(i * 4).copied() else {
            return;
        };
        let y = y.wrapping_add(amount);
        if y >= 112 {
            // `dec hl` / `ld [hli], a`: bajt przed Y to atrybuty poprzedniego wpisu (poza tablicą — `wShadowOAM` − 1).
            let previous = (0xC300_u16 + u16::try_from(i * 4).unwrap_or(0)).wrapping_sub(1);
            gb.w8(previous, 160);
        }
        if let Some(slot) = gb.wram.shadow_oam.get_mut(i * 4) {
            *slot = y;
        }
    }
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
