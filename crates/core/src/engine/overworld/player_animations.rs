//! `engine/overworld/player_animations.asm`: `_HandleMidJump` — skok z półki; `EnterMapAnim` i `_LeaveMapAnim`
//! — obrót gracza przy ucieczce (Escape Rope) i na padzie teleportu (ETAP R39); wyjście przez dziurę (ETAP R41);
//! lot ptaka (`DoFlyAnimation`) i wędkowanie (`FishingAnim`, ETAP R42).

use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound};
use crate::home::palettes::delay3;
use crate::home::update_sprites::update_sprites;
use crate::hw::{BIT_LEDGE_OR_FISHING, BIT_SCRIPTED_MOVEMENT_STATE, sprite1};
use crate::mem::Gb;

/// Jedna klatka skoku: Y sprite'a gracza z `PlayerJumpingYScreenCoords`; po 16 klatkach koniec skoku.
///
/// # Źródło asm
/// `engine/overworld/player_animations.asm` → `_HandleMidJump` (`home/overworld.asm:HandleMidJump` to `farjp`).
///
/// # Zgodność ze sprzętem
/// Indeks rośnie co wywołanie (raz na iterację `OverworldLoop`); przy 16 (`cp $10`): gdy krok się skończył —
/// `UpdateSprites`, `Delay3` (3 klatki), zerowanie `hJoyHeld/Pressed/Released`, indeksu, `BIT_LEDGE_OR_FISHING`,
/// `BIT_SCRIPTED_MOVEMENT_STATE` i `wJoyIgnore`.
///
/// # Uproszczenia
/// Brak.
///
/// # Errors
/// Nie zwraca błędu (typ wyniku dla spójności z procedurami, które czekają klatki).
pub async fn handle_mid_jump_(gb: &mut Gb) -> GameResult {
    let index = gb.wram.player_jumping_y_screen_coords_index;
    let next = index.wrapping_add(1);
    if next < 0x10 {
        gb.wram.player_jumping_y_screen_coords_index = next;
        let y = gb
            .data
            .overworld
            .player_jumping_y_screen_coords
            .get(usize::from(index))
            .copied()
            .unwrap_or(0x3C);
        gb.wram.set_spr1(sprite1::Y_PIXELS, y);
        return Ok(());
    }
    if gb.wram.walk_counter != 0 {
        return Ok(());
    }
    update_sprites(gb);
    delay3(gb).await;
    gb.hram.joy_held = 0;
    gb.hram.joy_pressed = 0;
    gb.hram.joy_released = 0;
    gb.wram.player_jumping_y_screen_coords_index = 0;
    gb.wram.movement_flags &= !(1 << BIT_LEDGE_OR_FISHING);
    gb.wram.status_flags5 &= !(1 << BIT_SCRIPTED_MOVEMENT_STATE);
    gb.wram.joy_ignore = 0;
    Ok(())
}

/// Czy gracz stoi na padzie teleportu (1) albo dziurze (2): zapis do `wStandingOnWarpPadOrHole`.
///
/// # Źródło asm
/// `engine/overworld/player_animations.asm` → `IsPlayerStandingOnWarpPadOrHole` (`WarpPadAndHoleData`).
pub fn is_player_standing_on_warp_pad_or_hole(gb: &mut Gb) {
    let tileset = gb.wram.cur_map_tileset;
    let tile = gb.wram.tile(8, 9).unwrap_or(0);
    let value = gb
        .data
        .overworld
        .warp_pad_hole
        .iter()
        .find(|[t, id, _]| *t == tileset && *id == tile)
        .map_or(0, |row| row[2]);
    gb.wram.standing_on_warp_pad_or_hole = value;
}

/// `wSavedPlayerScreenY` ($CD4F).
const W_SAVED_PLAYER_SCREEN_Y: u16 = 0xCD4F;
/// `wSavedPlayerFacingDirection` ($CD50).
const W_SAVED_PLAYER_FACING_DIRECTION: u16 = 0xCD50;
/// `wFacingDirectionList` ($CD48, 4 bajty; obrót listy pisze też bajt przed nią).
const W_FACING_DIRECTION_LIST: u16 = 0xCD48;
/// `wPlayerSpinInPlaceAnimFrameDelay` = `wPlayerSpinWhileMovingUpOrDownAnimDeltaY` ($CD3D); dalej `…Delta`/`…MaxY`,
/// `…EndValue`/`…FrameDelay`, `wPlayerSpinInPlaceAnimSoundID`.
const W_SPIN_ANIM: u16 = 0xCD3D;
/// `wOnSGB` ($CF1B).
const W_ON_SGB: u16 = 0xCF1B;
/// `wStatusFlags7`, bit `BIT_USED_FLY`.
const BIT_USED_FLY: u8 = 7;
/// `PlayerSpinningFacingOrder`: `SPRITE_FACING_DOWN`, `_LEFT`, `_UP`, `_RIGHT`.
const PLAYER_SPINNING_FACING_ORDER: [u8; 4] = [0x00, 0x08, 0x04, 0x0C];

/// Wejście na mapę po warpie lotu albo lochu: gracz spada z góry ekranu, obracając się, potem obraca się w miejscu
/// (poza padem i dziurą).
///
/// # Źródło asm
/// `engine/overworld/player_animations.asm` → `EnterMapAnim` (`.dungeonWarpAnimation`, `.done`),
/// `PlayerSpinWhileMovingDown`, `PlayerSpinInPlace`, `InitFacingDirectionList`,
/// `RestoreFacingDirectionAndYScreenPos`.
///
/// Lot (`BIT_USED_FLY`, ETAP R42): ptak wlatuje na ekran (`FlyAnimationEnterScreenCoords`), potem grafika gracza.
///
/// # Uproszczenia
/// Z `PlayDefaultMusic` tylko czekanie na koniec efektu (muzyka nie gra).
pub async fn enter_map_anim(gb: &mut Gb) {
    init_facing_direction_list(gb);
    gb.wram.set_spr1(sprite1::Y_PIXELS, 0xEC);
    delay3(gb).await;
    crate::home::fade::gb_fade_in_from_white(gb).await;
    if gb.wram.status_flags7 & (1 << BIT_USED_FLY) != 0 {
        // .flyAnimation (ETAP R42)
        gb.wram.status_flags7 &= !(1 << BIT_USED_FLY);
        let bird: Vec<_> = gb.data.travel.bird_sprite.iter().take(12).copied().collect();
        crate::home::copy2::copy_video_data(gb, 0, &bird).await;
        load_bird_sprite_graphics(gb).await;
        play_sound(gb, Sfx::Fly);
        let coords = gb.data.travel.fly_enter_coords.clone();
        do_fly_animation(gb, 0, 12, 8, &coords).await;
        crate::home::overworld_maps::load_player_sprite_graphics(gb).await;
        crate::home::audio::play_default_music(gb).await;
        restore_facing_direction_and_y_screen_pos(gb);
        return;
    }
    play_sound(gb, Sfx::TeleportEnter1);
    let dungeon = gb.wram.status_flags6 & (1 << crate::hw::BIT_DUNGEON_WARP) != 0;
    gb.wram.status_flags6 &= !(1 << crate::hw::BIT_DUNGEON_WARP);
    if dungeon {
        crate::home::delay::delay_frames(gb, 50).await;
        player_spin_while_moving_up_or_down(gb, 0x10, 0x3C).await;
    } else {
        player_spin_while_moving_up_or_down(gb, 0x10, 0x3C).await;
        // `SFX_TELEPORT_ENTER_2` gra na kanale 8 i kończy się przed `SFX_TELEPORT_ENTER_1` (kanał 5), na który czeka
        // `PlayDefaultMusic` — port liczy jeden czas końca efektu, więc nie nadpisuje go krótszym dźwiękiem.
        is_player_standing_on_warp_pad_or_hole(gb);
        if gb.wram.standing_on_warp_pad_or_hole == 0 {
            player_spin_in_place(gb, [0, 1, 8, 0xFF]).await;
            // .restoreDefaultMusic: `PlayDefaultMusic` (muzyka nie gra) zaczyna od `WaitForSoundToFinish`.
            crate::home::audio::wait_for_sound_to_finish_oracle(gb).await;
        }
    }
    restore_facing_direction_and_y_screen_pos(gb);
}

/// Wyjście z mapy przy warpie lotu albo lochu: przy ucieczce (`BIT_ESCAPE_WARP`) wyciszenie muzyki i obrót
/// w miejscu, potem gracz odlatuje w górę ekranu, obracając się; na padzie teleportu — od razu w górę.
///
/// # Źródło asm
/// `engine/overworld/player_animations.asm` → `_LeaveMapAnim` (`.spinWhileMovingUp`, `.playerStandingOnWarpPad`,
/// `.playerNotStandingOnWarpPadOrHole`), `PlayerSpinInPlace`, `PlayerSpinWhileMovingUpOrDown`,
/// `GetPlayerTeleportAnimFrameDelay`; `home/overworld.asm` → `LeaveMapAnim`.
///
/// Lot (ETAP R42): ptak macha skrzydłami w miejscu, potem odlatuje po `FlyAnimationScreenCoords1` i
/// `FlyAnimationScreenCoords2`.
pub async fn leave_map_anim(gb: &mut Gb) {
    init_facing_direction_list(gb);
    is_player_standing_on_warp_pad_or_hole(gb);
    match gb.wram.standing_on_warp_pad_or_hole {
        0 => {
            crate::home::audio::stop_music(gb, 4).await;
            if gb.wram.status_flags6 & (1 << crate::engine::battle::consts::BIT_ESCAPE_WARP) == 0 {
                // .flyAnimation (ETAP R42)
                load_bird_sprite_graphics(gb).await;
                do_fly_animation(gb, 0xFF, 8, 0x0C, &[]).await;
                play_sound(gb, Sfx::Fly);
                let coords1 = gb.data.travel.fly_coords1.clone();
                do_fly_animation(gb, 0, 0x0C, 0x0C, &coords1).await;
                crate::home::delay::delay_frames(gb, 40).await;
                let coords2 = gb.data.travel.fly_coords2.clone();
                do_fly_animation(gb, 0, 11, 8, &coords2).await;
                crate::home::fade::gb_fade_out_to_white(gb).await;
                restore_facing_direction_and_y_screen_pos(gb);
                return;
            }
            let sound = gb.data.battle.sfx.id(Sfx::TeleportExit2.name()).unwrap_or(0xFF);
            player_spin_in_place(gb, [16, 0xFF, 0, sound]).await;
        }
        1 => {}
        _ => {
            leave_map_through_hole_anim(gb).await;
            return;
        }
    }
    // .spinWhileMovingUp
    play_sound(gb, Sfx::TeleportExit1);
    player_spin_while_moving_up_or_down(gb, 0xF0, 0xEC).await;
    is_player_standing_on_warp_pad_or_hole(gb);
    if gb.wram.standing_on_warp_pad_or_hole != 1 {
        crate::home::delay::delay_frames(gb, 10).await;
    }
    crate::home::fade::gb_fade_out_to_white(gb).await;
    restore_facing_direction_and_y_screen_pos(gb);
}

/// Wyjście przez dziurę: górna połowa gracza zjeżdża o 8 pikseli w dół (dolna znika), po 2 klatkach znika cały
/// sprite, ekran blednie do bieli.
///
/// # Źródło asm
/// `engine/overworld/player_animations.asm` → `LeaveMapThroughHoleAnim` (ETAP R41).
async fn leave_map_through_hole_anim(gb: &mut Gb) {
    const HIDDEN_Y: u8 = 160; // SCREEN_HEIGHT_PX + OAM_Y_OFS
    const OAM: u16 = 0xC300; // wShadowOAM: Y, X, kafelek, atrybuty
    gb.wram.update_sprites_enabled = 0xFF;
    gb.w8(OAM + 2 * 4 + 2, gb.r8(OAM + 2));
    gb.w8(OAM + 3 * 4 + 2, gb.r8(OAM + 4 + 2));
    gb.w8(OAM, HIDDEN_Y);
    gb.w8(OAM + 4, HIDDEN_Y);
    crate::home::delay::delay_frames(gb, 2).await;
    gb.w8(OAM + 2 * 4, HIDDEN_Y);
    gb.w8(OAM + 3 * 4, HIDDEN_Y);
    crate::home::fade::gb_fade_out_to_white(gb).await;
    gb.wram.update_sprites_enabled = 1;
    restore_facing_direction_and_y_screen_pos(gb);
}

/// `InitFacingDirectionList`: zapamiętuje kierunek i Y gracza, kopiuje `PlayerSpinningFacingOrder` (adres wpisu
/// z bieżącym kierunkiem, który asm zwraca w HL, nie jest dalej używany).
fn init_facing_direction_list(gb: &mut Gb) {
    let facing = gb.wram.spr1(sprite1::IMAGE_INDEX);
    gb.w8(W_SAVED_PLAYER_FACING_DIRECTION, facing);
    gb.w8(W_SAVED_PLAYER_SCREEN_Y, gb.wram.spr1(sprite1::Y_PIXELS));
    gb.copy_bytes_to(W_FACING_DIRECTION_LIST, &PLAYER_SPINNING_FACING_ORDER);
}

/// `SpinPlayerSprite`: kierunek z `hl` do sprite'a gracza, lista przesunięta o jeden w lewo (pierwszy na koniec).
fn spin_player_sprite(gb: &mut Gb, hl: u16) {
    gb.wram.set_spr1(sprite1::IMAGE_INDEX, gb.r8(hl));
    gb.copy_mem(W_FACING_DIRECTION_LIST, W_FACING_DIRECTION_LIST - 1, 4);
    gb.w8(W_FACING_DIRECTION_LIST + 3, gb.r8(W_FACING_DIRECTION_LIST - 1));
}

/// `PlayerSpinInPlace` z parametrami `[opóźnienie, zmiana, koniec, dźwięk]` (dźwięk $FF = bez): obrót, dźwięk przy
/// opóźnieniu podzielnym przez 4, opóźnienie += zmiana, `DelayFrames` do wartości końcowej.
async fn player_spin_in_place(gb: &mut Gb, params: [u8; 4]) {
    gb.copy_bytes_to(W_SPIN_ANIM, &params);
    loop {
        spin_player_sprite(gb, W_FACING_DIRECTION_LIST);
        let c = gb.r8(W_SPIN_ANIM);
        if c.trailing_zeros() >= 2 {
            let sound = gb.r8(W_SPIN_ANIM + 3);
            if sound != 0xFF {
                // Jedyny dźwięk tej ścieżki to `SFX_TELEPORT_EXIT_2` (bez czekania na koniec).
                play_sound(gb, Sfx::TeleportExit2);
            }
        }
        let next = gb.r8(W_SPIN_ANIM + 1).wrapping_add(c);
        gb.w8(W_SPIN_ANIM, next);
        if gb.r8(W_SPIN_ANIM + 2) == next {
            return;
        }
        crate::home::delay::delay_frames(gb, next).await;
    }
}

/// `PlayerSpinWhileMovingUpOrDown` (z ustawieniem parametrów jak `PlayerSpinWhileMovingDown` i `_LeaveMapAnim`):
/// obrót, Y gracza += `delta`, do `max_y`, co `GetPlayerTeleportAnimFrameDelay` klatek (2 na SGB, inaczej 3).
///
/// # Zgodność ze sprzętem
/// Jak w asm: HL po zapisie parametrów wskazuje `wPlayerSpinWhileMovingUpOrDownAnimFrameDelay`, więc
/// `SpinPlayerSprite` wpisuje jako obrazek gracza opóźnienie (3), a nie kierunek z listy — w locie gracz się nie
/// obraca; lista i tak się przesuwa.
async fn player_spin_while_moving_up_or_down(gb: &mut Gb, delta: u8, max_y: u8) {
    let hl = W_SPIN_ANIM + 2;
    let frame_delay = (gb.r8(W_ON_SGB) ^ 1).wrapping_add(2);
    gb.copy_bytes_to(W_SPIN_ANIM, &[delta, max_y, frame_delay]);
    loop {
        spin_player_sprite(gb, hl);
        let y = gb.wram.spr1(sprite1::Y_PIXELS).wrapping_add(delta);
        gb.wram.set_spr1(sprite1::Y_PIXELS, y);
        if y == max_y {
            return;
        }
        crate::home::delay::delay_frames(gb, frame_delay).await;
    }
}

/// `RestoreFacingDirectionAndYScreenPos`.
fn restore_facing_direction_and_y_screen_pos(gb: &mut Gb) {
    gb.wram
        .set_spr1(sprite1::Y_PIXELS, gb.r8(W_SAVED_PLAYER_SCREEN_Y));
    gb.wram
        .set_spr1(sprite1::IMAGE_INDEX, gb.r8(W_SAVED_PLAYER_FACING_DIRECTION));
}

/// `wFlyAnimUsingCoordList` ($CD3D), dalej `wFlyAnimCounter`, `wFlyAnimBirdSpriteImageIndex`.
const W_FLY_ANIM: u16 = 0xCD3D;

/// `DoFlyAnimation` z parametrami `wFlyAnimUsingCoordList` (`using` = $FF — w miejscu), `wFlyAnimCounter`
/// i `wFlyAnimBirdSpriteImageIndex`: co 3 klatki ptak macha skrzydłami (obrazek ^ 1) i — przy liście — przenosi się
/// na kolejne Y, X z `coords`.
///
/// # Źródło asm
/// `engine/overworld/player_animations.asm` → `DoFlyAnimation` (`.skipCopyingCoords`; ETAP R42).
async fn do_fly_animation(gb: &mut Gb, using: u8, counter: u8, image: u8, coords: &[[u8; 2]]) {
    gb.copy_bytes_to(W_FLY_ANIM, &[using, counter, image]);
    let mut next = coords.iter();
    loop {
        let image = gb.r8(W_FLY_ANIM + 2) ^ 1;
        gb.w8(W_FLY_ANIM + 2, image);
        gb.wram.set_spr1(sprite1::IMAGE_INDEX, image);
        delay3(gb).await;
        if gb.r8(W_FLY_ANIM) != 0xFF {
            let [y, x] = next.next().copied().unwrap_or([0, 0]);
            gb.wram.set_spr1(sprite1::Y_PIXELS, y);
            gb.wram.set_spr1(sprite1::X_PIXELS, x);
        }
        let count = gb.r8(W_FLY_ANIM + 1).wrapping_sub(1);
        gb.w8(W_FLY_ANIM + 1, count);
        if count == 0 {
            return;
        }
    }
}

/// `LoadBirdSpriteGraphics`: `BirdSprite` do `vNPCSprites` i druga połowa (kafelki 12–23) do `vNPCSprites2`
/// (2 × `CopyVideoData`, 4 klatki).
///
/// # Źródło asm
/// `engine/overworld/player_animations.asm` → `LoadBirdSpriteGraphics` (ETAP R42).
async fn load_bird_sprite_graphics(gb: &mut Gb) {
    let bird = gb.data.travel.bird_sprite.clone();
    let (first, second) = bird.split_at(bird.len().min(12));
    crate::home::copy2::copy_video_data(gb, 0x00, first).await;
    crate::home::copy2::copy_video_data(gb, 0x80, second).await;
}

/// `wShadowOAMSprite39` ($C39C): wędka.
const W_SHADOW_OAM_SPRITE39: u16 = 0xC39C;
/// `SPRITE_FACING_UP`.
const FACING_UP: u8 = 0x04;

/// Wędkowanie: po 10 klatkach grafika gracza z wędką (`RedFishingTiles`) i wędka w OAM 39, 100 klatek, potem
/// „Not even a nibble!” albo „Looks like there's nothing here.”, a przy braniu 10 drgnięć gracza i wędki, dymek „!”
/// i „Oh! It's a bite!”.
///
/// # Źródło asm
/// `engine/overworld/player_animations.asm` → `FishingAnim` (`.loop`, `.ShakePlayerSprite`,
/// `.skipHidingFishingRod`, `.skipUnhidingFishingRod`, `.done`), `FishingRodOAM`, `RedFishingTiles`;
/// `engine/gfx/mon_icons.asm` → `LoadAnimSpriteGfx` (ETAP R42).
///
/// # Zgodność ze sprzętem
/// `BIT_LEDGE_OR_FISHING` chroni ostatnie 4 wpisy OAM przed `PrepareOAMData` (wędka w OAM 39); przy graczu
/// zwróconym w górę wędka chowa się na czas dymku. Wpis `FishingRodOAM` wybiera obrazek gracza jako przesunięcie
/// w bajtach (0, 4, 8, 12 — jak w asm).
///
/// # Errors
/// Soft reset w tekście.
pub async fn fishing_anim(gb: &mut Gb) -> GameResult {
    crate::home::delay::delay_frames(gb, 10).await;
    gb.wram.movement_flags |= 1 << BIT_LEDGE_OR_FISHING;
    let red: Vec<_> = gb.data.overworld.player_sprite.iter().take(12).copied().collect();
    crate::home::copy2::copy_video_data(gb, 0, &red).await;
    let tiles = gb.data.travel.fishing_tiles.clone();
    for (start, (first, count)) in [
        (0_usize, (0x02_u16, 2_usize)),
        (2, (0x06, 2)),
        (4, (0x0A, 2)),
        (6, (0xFD, 3)),
    ] {
        let part: Vec<_> = tiles.iter().skip(start).take(count).copied().collect();
        crate::home::copy2::copy_video_data(gb, first, &part).await;
    }
    let facing = gb.wram.spr1(sprite1::IMAGE_INDEX);
    let rod: Vec<u8> = gb
        .data
        .travel
        .fishing_rod_oam
        .iter()
        .flatten()
        .copied()
        .skip(usize::from(facing))
        .take(4)
        .collect();
    gb.copy_bytes_to(W_SHADOW_OAM_SPRITE39, &rod);
    crate::home::delay::delay_frames(gb, 100).await;
    let label = match gb.r8(crate::engine::items::item_effects::W_ROD_RESPONSE) {
        0 => "_NoNibbleText",
        2 => "_NothingHereText",
        _ => {
            for _ in 0..10 {
                let y = gb.wram.spr1(sprite1::Y_PIXELS) ^ 1;
                gb.wram.set_spr1(sprite1::Y_PIXELS, y);
                let oam = gb.r8(W_SHADOW_OAM_SPRITE39) ^ 1;
                gb.w8(W_SHADOW_OAM_SPRITE39, oam);
                delay3(gb).await;
            }
            let up = gb.wram.spr1(sprite1::IMAGE_INDEX) == FACING_UP;
            if up {
                gb.w8(W_SHADOW_OAM_SPRITE39, 160); // SCREEN_HEIGHT_PX + OAM_Y_OFS
            }
            gb.wram.emotion_bubble_sprite_index = 0;
            gb.wram.which_emotion_bubble = 0; // EXCLAMATION_BUBBLE
            crate::engine::overworld::emotion_bubbles::emotion_bubble(gb).await;
            if gb.wram.spr1(sprite1::IMAGE_INDEX) == FACING_UP {
                gb.w8(W_SHADOW_OAM_SPRITE39, 0x44);
            }
            "_ItsABiteText"
        }
    };
    crate::engine::battle::effects::print_far(gb, &[label]).await?;
    gb.wram.movement_flags &= !(1 << BIT_LEDGE_OR_FISHING);
    crate::home::load_font::load_font_tile_patterns(gb).await;
    Ok(())
}
