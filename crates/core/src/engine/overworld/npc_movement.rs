//! `engine/overworld/movement.asm` (część NPC) i `UpdateNonPlayerSprite` z `sprite_collisions.asm`: losowy ruch
//! NPC, obracanie do gracza, widoczność i limit oddalenia — z błędami oryginału (ETAP R6).

use crate::engine::overworld::sprite_collisions::detect_collision_between_sprites;
use crate::engine::overworld::toggleable_objects::is_object_hidden;
use crate::home::random::random;
use crate::home::text::{W_TILE_MAP, peek};
use crate::hw::{
    BIT_FACE_PLAYER, BIT_FONT_LOADED, BIT_NO_NPC_FACE_PLAYER, LEFT_RIGHT, MAP_TILESET_SIZE, MOVE_DOWN,
    MOVE_LEFT, MOVE_RIGHT, MOVE_UP, NPC_MOVEMENT_LEFT, NPC_MOVEMENT_RIGHT, NPC_MOVEMENT_UP, OAM_PRIO,
    PLAYER_DIR_DOWN, PLAYER_DIR_LEFT, PLAYER_DIR_UP, SPRITE_FACING_DOWN, SPRITE_FACING_LEFT,
    SPRITE_FACING_RIGHT, SPRITE_FACING_UP, STAY, UP_DOWN, WALK, sprite1, sprite2,
};
use crate::mem::Gb;

/// `SPRITESTATEDATA1_MOVEMENTSTATUS` 1: gotowy do ruchu.
const STATUS_READY: u8 = 1;
/// 2: odlicza `MOVEMENTDELAY`.
const STATUS_DELAYED: u8 = 2;
/// 3: w trakcie kroku.
const STATUS_WALKING: u8 = 3;

/// Bajt `wSpriteStateData1` bieżącego sprite'a.
fn s1(gb: &Gb, field: u8) -> u8 {
    gb.wram.spr1(gb.hram.current_sprite_offset.wrapping_add(field))
}

/// Zapis bajtu `wSpriteStateData1` bieżącego sprite'a.
fn set_s1(gb: &mut Gb, field: u8, value: u8) {
    let offset = gb.hram.current_sprite_offset.wrapping_add(field);
    gb.wram.set_spr1(offset, value);
}

/// Bajt `wSpriteStateData2` bieżącego sprite'a.
fn s2(gb: &Gb, field: u8) -> u8 {
    gb.wram.spr2(gb.hram.current_sprite_offset.wrapping_add(field))
}

/// Zapis bajtu `wSpriteStateData2` bieżącego sprite'a.
fn set_s2(gb: &mut Gb, field: u8, value: u8) {
    let offset = gb.hram.current_sprite_offset.wrapping_add(field);
    gb.wram.set_spr2(offset, value);
}

/// Sprite inny niż gracz: baza VRAM do `hTilePlayerStandingOn`, potem ruch NPC albo ruch skryptowy.
///
/// # Źródło asm
/// `engine/overworld/sprite_collisions.asm` → `UpdateNonPlayerSprite` (`a` = `IMAGEBASEOFFSET`).
///
/// # Uproszczenia
/// Brak.
pub fn update_non_player_sprite(gb: &mut Gb, image_base: u8) {
    gb.hram.tile_player_standing_on = image_base.wrapping_sub(1).rotate_left(4); // `dec a` / `swap a`
    if gb.hram.current_sprite_offset == gb.wram.npc_movement_script_sprite_offset {
        do_scripted_npc_movement(gb);
        return;
    }
    update_npc_sprite(gb);
}

/// [`update_non_player_sprite`] z możliwym VBlank przed `Random` w `.randomMovement` (`vblank_before_random`) —
/// dla [`crate::home::update_sprites::update_sprites_split`] (D57).
pub async fn update_non_player_sprite_split(gb: &mut Gb, image_base: u8, vblank_before_random: bool) {
    gb.hram.tile_player_standing_on = image_base.wrapping_sub(1).rotate_left(4);
    if gb.hram.current_sprite_offset == gb.wram.npc_movement_script_sprite_offset {
        do_scripted_npc_movement(gb);
        return;
    }
    if let Some(step) = update_npc_sprite_prelude(gb) {
        if vblank_before_random && step.scripted.is_none() {
            crate::home::vblank::vblank_interrupt(gb).await;
        }
        update_npc_sprite_finish(gb, step);
    }
}

/// [`update_non_player_sprite`] z VBlank już po `Random` w `.randomMovement`, przed `TryWalking` (ETAP R25:
/// wyrocznia `# pc` w `CanWalkOntoTile` — trener po podejściu stoi i losuje kierunek).
pub async fn update_non_player_sprite_split_after_random(gb: &mut Gb, image_base: u8) {
    gb.hram.tile_player_standing_on = image_base.wrapping_sub(1).rotate_left(4);
    if gb.hram.current_sprite_offset == gb.wram.npc_movement_script_sprite_offset {
        do_scripted_npc_movement(gb);
        return;
    }
    if let Some(step) = update_npc_sprite_prelude(gb) {
        if step.scripted.is_none() {
            let r = random(gb, false);
            crate::home::vblank::vblank_interrupt(gb).await;
            update_npc_sprite_finish_with(gb, step.hl, r);
        } else {
            update_npc_sprite_finish(gb, step);
        }
    }
}

/// NPC idzie razem z graczem według `wNPCMovementDirections2`: 2 piksele na wywołanie, 8 wywołań na krok.
///
/// # Źródło asm
/// `engine/overworld/movement.asm` → `DoScriptedNPCMovement` (`BIT_SCRIPTED_MOVEMENT_STATE`,
/// `BIT_INIT_SCRIPTED_MOVEMENT`, `InitScriptedNPCMovement`, `.move`, `wScriptedNPCWalkCounter`,
/// `wNPCMovementDirections2Index`), `GetSpriteScreenYPointer`, `GetSpriteScreenXPointer`.
///
/// # Zgodność ze sprzętem
/// Inny bajt niż 4 kierunki (np. `NPC_CHANGE_FACING`, $FF) — nic (`.noMatch`).
///
/// # Uproszczenia
/// Brak.
fn do_scripted_npc_movement(gb: &mut Gb) {
    use crate::hw::{BIT_INIT_SCRIPTED_MOVEMENT, BIT_SCRIPTED_MOVEMENT_STATE, NPC_MOVEMENT_DOWN};
    if gb.wram.status_flags5 & (1 << BIT_SCRIPTED_MOVEMENT_STATE) == 0 {
        return;
    }
    let started = gb.wram.status_flags4 & (1 << BIT_INIT_SCRIPTED_MOVEMENT) != 0;
    gb.wram.status_flags4 |= 1 << BIT_INIT_SCRIPTED_MOVEMENT;
    if !started {
        gb.wram.npc_movement_directions2_index = 0;
        gb.wram.scripted_npc_walk_counter = 8;
        anim_scripted_npc_movement(gb);
        return;
    }
    let at = crate::home::pathfinding::W_NPC_MOVEMENT_DIRECTIONS2
        .wrapping_add(u16::from(gb.wram.npc_movement_directions2_index));
    let (field, facing, delta) = match gb.read_address(at).unwrap_or(0xFF) {
        NPC_MOVEMENT_UP => (sprite1::Y_PIXELS, SPRITE_FACING_UP, 0xFE),
        NPC_MOVEMENT_DOWN => (sprite1::Y_PIXELS, SPRITE_FACING_DOWN, 2),
        NPC_MOVEMENT_LEFT => (sprite1::X_PIXELS, SPRITE_FACING_LEFT, 0xFE),
        NPC_MOVEMENT_RIGHT => (sprite1::X_PIXELS, SPRITE_FACING_RIGHT, 2),
        _ => return,
    };
    let value = s1(gb, field).wrapping_add(delta);
    set_s1(gb, field, value);
    set_s1(gb, sprite1::FACING_DIRECTION, facing);
    anim_scripted_npc_movement(gb);
    gb.wram.scripted_npc_walk_counter = gb.wram.scripted_npc_walk_counter.wrapping_sub(1);
    if gb.wram.scripted_npc_walk_counter != 0 {
        return;
    }
    gb.wram.scripted_npc_walk_counter = 8;
    gb.wram.npc_movement_directions2_index = gb.wram.npc_movement_directions2_index.wrapping_add(1);
}

/// Obraz NPC w ruchu skryptowym: slot VRAM × $10 + kierunek + klatka animacji (co 4 wywołania).
///
/// # Źródło asm
/// `engine/overworld/movement.asm` → `AnimScriptedNPCMovement`, `AdvanceScriptedNPCAnimFrameCounter`.
///
/// # Zgodność ze sprzętem
/// `hSpriteAnimFrameCounter` jest ustawiany tylko przy zmianie klatki — w pozostałych wywołaniach obraz bierze jego
/// poprzednią wartość (ten sam bajt co `hCoordsInFrontOfPlayerMatch`), jak w oryginale.
fn anim_scripted_npc_movement(gb: &mut Gb) {
    let slot = s2(gb, sprite2::IMAGE_BASE_OFFSET).wrapping_sub(1).rotate_left(4);
    let facing = s1(gb, sprite1::FACING_DIRECTION);
    if ![
        SPRITE_FACING_DOWN,
        SPRITE_FACING_UP,
        SPRITE_FACING_LEFT,
        SPRITE_FACING_RIGHT,
    ]
    .contains(&facing)
    {
        return;
    }
    let base = slot.wrapping_add(facing);
    gb.hram.sprite_vram_slot_and_facing = base;
    let intra = s1(gb, sprite1::INTRA_ANIM_FRAME_COUNTER).wrapping_add(1);
    set_s1(gb, sprite1::INTRA_ANIM_FRAME_COUNTER, intra);
    if intra == 4 {
        set_s1(gb, sprite1::INTRA_ANIM_FRAME_COUNTER, 0);
        let frame = s1(gb, sprite1::ANIM_FRAME_COUNTER).wrapping_add(1) & 3;
        set_s1(gb, sprite1::ANIM_FRAME_COUNTER, frame);
        gb.hram.coords_in_front_of_player_match = frame; // hSpriteAnimFrameCounter
    }
    let image = gb.hram.coords_in_front_of_player_match.wrapping_add(base);
    set_s1(gb, sprite1::IMAGE_INDEX, image);
}

/// Jedna klatka NPC: inicjalizacja, widoczność, obrót do gracza, odliczanie, krok albo wybór nowego kroku.
///
/// # Źródło asm
/// `engine/overworld/movement.asm` → `UpdateNPCSprite` (`.randomMovement`, `.determineDirection`, `.moveDown`,
/// `.notDown`, `.moveUp`, `.notUp`, `.moveLeft`, `.notLeft`, `.moveRight`).
///
/// # Zgodność ze sprzętem
/// Kierunek z bajtu ruchu 2 (`DOWN`/`UP`/`LEFT`/`RIGHT` — stały), inaczej z `Random` (progi $40/$80/$C0) z
/// ograniczeniem `UP_DOWN`/`LEFT_RIGHT`; `STAY` przechodzi tę samą ścieżkę (obrót bez kroku).
///
/// Ruch skryptowy (bajt ruchu 1 < `WALK`): kolejny bajt `wNPCMovementDirections` (pozycja = bajt ruchu 1, który
/// rośnie), $FF kończy ruch (`res BIT_SCRIPTED_NPC_MOVEMENT`), $FE czyta bajt spod `wNPCMovementDirections + $FE`
/// (błąd oryginału); kierunek przez te same progi co losowanie; kafelek docelowy nie jest sprawdzany.
///
/// # Uproszczenia
/// `NPC_CHANGE_FACING` w liście `MoveSprite` (sam obrót, `ChangeFacingDirection`) — pierwszy raz w R8b; tu NPC stoi.
#[allow(clippy::many_single_char_names)] // b/c/d/e/hl — rejestry z asm
#[allow(clippy::too_many_lines)] // jedna procedura `UpdateNPCSprite`
pub fn update_npc_sprite(gb: &mut Gb) {
    if let Some(step) = update_npc_sprite_prelude(gb) {
        update_npc_sprite_finish(gb, step);
    }
}

/// Dalszy ciąg `UpdateNPCSprite` po `.randomMovement`: `hl` z `GetTileSpriteStandsOn` i — dla ruchu skryptowego —
/// gotowy bajt kierunku (bez `Random`).
#[derive(Debug, Clone, Copy)]
pub struct NpcStep {
    /// Wskaźnik kafelka (albo bajtu ruchu przy ruchu skryptowym).
    hl: u16,
    /// Bajt kierunku z listy ruchu skryptowego; `None` = losowanie (`call Random`).
    scripted: Option<u8>,
}

/// `UpdateNPCSprite` do wywołania `Random` w `.randomMovement` (bez niego); `None`, gdy procedura skończyła się
/// wcześniej. Podział pozwala wstawić VBlank przed `Random` (D57).
#[allow(clippy::too_many_lines)] // jedna procedura `UpdateNPCSprite`
pub fn update_npc_sprite_prelude(gb: &mut Gb) -> Option<NpcStep> {
    let number = gb.hram.current_sprite_offset >> 4;
    let index = usize::from(number.wrapping_sub(1)) * 2;
    gb.wram.cur_sprite_movement2 = gb.wram.map_sprite_data.get(index).copied().unwrap_or(0);
    let status = s1(gb, sprite1::MOVEMENT_STATUS);
    if status == 0 {
        initialize_sprite_status(gb);
        return None;
    }
    if check_sprite_availability(gb) {
        return None;
    }
    let status = s1(gb, sprite1::MOVEMENT_STATUS);
    if status & (1 << BIT_FACE_PLAYER) != 0 {
        make_npc_face_player(gb);
        return None;
    }
    if gb.wram.font_loaded & (1 << BIT_FONT_LOADED) != 0 {
        not_yet_moving(gb);
        return None;
    }
    match status {
        STATUS_DELAYED => {
            update_sprite_movement_delay(gb);
            return None;
        }
        STATUS_WALKING => {
            update_sprite_in_walking_animation(gb);
            return None;
        }
        _ => {}
    }
    if gb.wram.walk_counter != 0 {
        return None;
    }
    initialize_sprite_screen_position(gb);
    let byte1 = s2(gb, sprite2::MOVEMENT_BYTE1);
    let (hl, r) = if byte1 != STAY && byte1 != WALK {
        // Ruch skryptowy: `hl` wskazuje bajt ruchu 1 (kafelka nie ma — `CanWalkOntoTile` i tak przepuszcza).
        let pointer = 0xC200 + u16::from(gb.hram.current_sprite_offset) + u16::from(sprite2::MOVEMENT_BYTE1);
        set_s2(gb, sprite2::MOVEMENT_BYTE1, byte1.wrapping_add(1));
        gb.wram.npc_num_scripted_steps = gb.wram.npc_num_scripted_steps.wrapping_sub(1);
        let list = crate::home::pathfinding::W_NPC_MOVEMENT_DIRECTIONS;
        let mut value = gb
            .read_address(list.wrapping_add(u16::from(byte1)))
            .unwrap_or(STAY);
        if value == crate::hw::NPC_CHANGE_FACING {
            return None; // ChangeFacingDirection — R8b
        }
        if value == STAY {
            set_s2(gb, sprite2::MOVEMENT_BYTE1, STAY);
            gb.wram.status_flags5 &= !(1 << crate::hw::BIT_SCRIPTED_NPC_MOVEMENT);
            gb.wram.simulated_joypad_states_index = 0;
            gb.wram.unused_override_simulated_joypad_states_index = 0;
            return None;
        }
        if value == WALK {
            set_s2(gb, sprite2::MOVEMENT_BYTE1, 1);
            value = gb.read_address(list.wrapping_add(u16::from(WALK))).unwrap_or(0);
        }
        (pointer, Some(value))
    } else {
        // .randomMovement: GetTileSpriteStandsOn (Random — w `update_npc_sprite_finish`).
        (get_tile_sprite_stands_on(gb), None)
    };
    Some(NpcStep { hl, scripted: r })
}

/// `UpdateNPCSprite` od `call Random` (flaga C = 0 po `add hl, de`) w `.randomMovement` do `TryWalking`.
#[allow(clippy::many_single_char_names)] // b/c/d/e/hl — rejestry z asm
pub fn update_npc_sprite_finish(gb: &mut Gb, step: NpcStep) {
    let r = match step.scripted {
        Some(value) => value,
        None => random(gb, false),
    };
    update_npc_sprite_finish_with(gb, step.hl, r);
}

/// `UpdateNPCSprite.determineDirection` z gotowym `r` (wynik `Random` albo kierunek ruchu skryptowego).
#[allow(clippy::many_single_char_names)] // b/c/d/e/hl — rejestry z asm
fn update_npc_sprite_finish_with(gb: &mut Gb, hl: u16, r: u8) {
    let movement2 = gb.wram.cur_sprite_movement2;
    let direction = match movement2 {
        MOVE_DOWN => Dir::Down,
        MOVE_UP => Dir::Up,
        MOVE_LEFT => Dir::Left,
        MOVE_RIGHT => Dir::Right,
        _ if r < NPC_MOVEMENT_UP => {
            if movement2 == LEFT_RIGHT {
                Dir::Left
            } else {
                Dir::Down
            }
        }
        _ if r < NPC_MOVEMENT_LEFT => {
            if movement2 == LEFT_RIGHT {
                Dir::Right
            } else {
                Dir::Up
            }
        }
        _ if r < NPC_MOVEMENT_RIGHT => {
            if movement2 == UP_DOWN {
                Dir::Up
            } else {
                Dir::Left
            }
        }
        _ => {
            if movement2 == UP_DOWN {
                Dir::Down
            } else {
                Dir::Right
            }
        }
    };
    let (tile, d, e, b, c) = match direction {
        Dir::Down => (hl.wrapping_add(40), 1, 0, 4, SPRITE_FACING_DOWN),
        Dir::Up => (hl.wrapping_sub(40), 0xFF, 0, 8, SPRITE_FACING_UP),
        Dir::Left => (hl.wrapping_sub(2), 0, 0xFF, 2, SPRITE_FACING_LEFT),
        Dir::Right => (hl.wrapping_add(2), 0, 1, 1, SPRITE_FACING_RIGHT),
    };
    try_walking(gb, b, c, d, e, tile);
}

/// Kierunek kroku NPC.
#[derive(Clone, Copy)]
enum Dir {
    /// W dół.
    Down,
    /// W górę.
    Up,
    /// W lewo.
    Left,
    /// W prawo.
    Right,
}

/// Ustawia kierunek i wektor kroku, sprawdza pole docelowe i zaczyna krok (16 klatek).
///
/// # Źródło asm
/// `engine/overworld/movement.asm` → `TryWalking` (`b` kierunek 1/2/4/8, `c` `SPRITE_FACING_*`, `d`/`e` wektor,
/// `hl` kafelek docelowy w `wTileMap`).
///
/// # Uproszczenia
/// Brak.
#[allow(clippy::many_single_char_names)] // b/c/d/e/hl — rejestry z asm
fn try_walking(gb: &mut Gb, b: u8, c: u8, d: u8, e: u8, hl: u16) -> bool {
    set_s1(gb, sprite1::FACING_DIRECTION, c);
    set_s1(gb, sprite1::Y_STEP_VECTOR, d);
    set_s1(gb, sprite1::X_STEP_VECTOR, e);
    let tile = peek(gb, hl);
    if !can_walk_onto_tile(gb, b, tile, d, e) {
        return false;
    }
    let y = s2(gb, sprite2::MAP_Y).wrapping_add(d);
    set_s2(gb, sprite2::MAP_Y, y);
    let x = s2(gb, sprite2::MAP_X).wrapping_add(e);
    set_s2(gb, sprite2::MAP_X, x);
    set_s2(gb, sprite2::WALK_ANIMATION_COUNTER, 0x10);
    set_s1(gb, sprite1::MOVEMENT_STATUS, STATUS_WALKING);
    update_sprite_image(gb);
    true
}

/// Klatka kroku: animacja co 4 klatki, przesunięcie o wektor, po 16 klatkach losowe opóźnienie.
///
/// # Źródło asm
/// `engine/overworld/movement.asm` → `UpdateSpriteInWalkingAnimation` (`.noNextAnimationFrame`,
/// `.initNextMovementCounter`).
///
/// # Zgodność ze sprzętem
/// Opóźnienie = `hRandomAdd & $7F`; 0 daje w praktyce 256 klatek (błąd oryginału).
///
/// # Uproszczenia
/// Brak.
fn update_sprite_in_walking_animation(gb: &mut Gb) {
    let intra = s1(gb, sprite1::INTRA_ANIM_FRAME_COUNTER).wrapping_add(1);
    set_s1(gb, sprite1::INTRA_ANIM_FRAME_COUNTER, intra);
    if intra == 4 {
        set_s1(gb, sprite1::INTRA_ANIM_FRAME_COUNTER, 0);
        let frame = s1(gb, sprite1::ANIM_FRAME_COUNTER).wrapping_add(1) & 3;
        set_s1(gb, sprite1::ANIM_FRAME_COUNTER, frame);
    }
    let y = s1(gb, sprite1::Y_PIXELS).wrapping_add(s1(gb, sprite1::Y_STEP_VECTOR));
    set_s1(gb, sprite1::Y_PIXELS, y);
    let x = s1(gb, sprite1::X_PIXELS).wrapping_add(s1(gb, sprite1::X_STEP_VECTOR));
    set_s1(gb, sprite1::X_PIXELS, x);
    let counter = s2(gb, sprite2::WALK_ANIMATION_COUNTER).wrapping_sub(1);
    set_s2(gb, sprite2::WALK_ANIMATION_COUNTER, counter);
    if counter != 0 {
        return;
    }
    if s2(gb, sprite2::MOVEMENT_BYTE1) < WALK {
        set_s1(gb, sprite1::MOVEMENT_STATUS, STATUS_READY);
        return;
    }
    random(gb, false); // `cp WALK` / `jr nc` — flaga C = 0
    let delay = gb.hram.random_add & 0x7F;
    set_s2(gb, sprite2::MOVEMENT_DELAY, delay);
    set_s1(gb, sprite1::MOVEMENT_STATUS, STATUS_DELAYED);
    set_s1(gb, sprite1::Y_STEP_VECTOR, 0);
    set_s1(gb, sprite1::X_STEP_VECTOR, 0);
}

/// Odlicza opóźnienie NPC; po zejściu do 0 — gotowy do ruchu.
///
/// # Źródło asm
/// `engine/overworld/movement.asm` → `UpdateSpriteMovementDelay` (`.tickMoveCounter`, `.moving`).
///
/// # Uproszczenia
/// Brak.
fn update_sprite_movement_delay(gb: &mut Gb) {
    if s2(gb, sprite2::MOVEMENT_BYTE1) < WALK {
        set_s2(gb, sprite2::MOVEMENT_DELAY, 0);
    } else {
        let delay = s2(gb, sprite2::MOVEMENT_DELAY).wrapping_sub(1);
        set_s2(gb, sprite2::MOVEMENT_DELAY, delay);
        if delay != 0 {
            not_yet_moving(gb);
            return;
        }
    }
    set_s1(gb, sprite1::MOVEMENT_STATUS, STATUS_READY);
    not_yet_moving(gb);
}

/// Klatka stania: pierwsza klatka animacji i obraz.
///
/// # Źródło asm
/// `engine/overworld/movement.asm` → `NotYetMoving`.
fn not_yet_moving(gb: &mut Gb) {
    set_s1(gb, sprite1::ANIM_FRAME_COUNTER, 0);
    update_sprite_image(gb);
}

/// Obraca NPC przodem do gracza (po rozmowie), o ile `BIT_NO_NPC_FACE_PLAYER` jest wyłączony.
///
/// # Źródło asm
/// `engine/overworld/movement.asm` → `MakeNPCFacePlayer`.
///
/// # Uproszczenia
/// Brak.
fn make_npc_face_player(gb: &mut Gb) {
    if gb.wram.status_flags3 & (1 << BIT_NO_NPC_FACE_PLAYER) != 0 {
        not_yet_moving(gb);
        return;
    }
    let status = s1(gb, sprite1::MOVEMENT_STATUS) & !(1 << BIT_FACE_PLAYER);
    set_s1(gb, sprite1::MOVEMENT_STATUS, status);
    let direction = gb.wram.player_direction;
    let facing = if direction & PLAYER_DIR_UP != 0 {
        SPRITE_FACING_DOWN
    } else if direction & PLAYER_DIR_DOWN != 0 {
        SPRITE_FACING_UP
    } else if direction & PLAYER_DIR_LEFT != 0 {
        SPRITE_FACING_RIGHT
    } else {
        SPRITE_FACING_LEFT
    };
    set_s1(gb, sprite1::FACING_DIRECTION, facing);
    not_yet_moving(gb);
}

/// Pierwsza klatka NPC na mapie: gotowy, niewidoczny, przesunięcie od startu 8/8.
///
/// # Źródło asm
/// `engine/overworld/movement.asm` → `InitializeSpriteStatus`.
fn initialize_sprite_status(gb: &mut Gb) {
    set_s1(gb, sprite1::MOVEMENT_STATUS, STATUS_READY);
    set_s1(gb, sprite1::IMAGE_INDEX, 0xFF);
    set_s2(gb, sprite2::Y_DISPLACEMENT, 8);
    set_s2(gb, sprite2::X_DISPLACEMENT, 8);
}

/// Pozycja NPC na ekranie z pozycji na mapie względem gracza (`swap` = × 16).
///
/// # Źródło asm
/// `engine/overworld/movement.asm` → `InitializeSpriteScreenPosition`.
fn initialize_sprite_screen_position(gb: &mut Gb) {
    let y = s2(gb, sprite2::MAP_Y)
        .wrapping_sub(gb.wram.y_coord)
        .rotate_left(4)
        .wrapping_sub(4);
    set_s1(gb, sprite1::Y_PIXELS, y);
    let x = s2(gb, sprite2::MAP_X)
        .wrapping_sub(gb.wram.x_coord)
        .rotate_left(4);
    set_s1(gb, sprite1::X_PIXELS, x);
}

/// Czy NPC jest niewidoczny (ukryty obiekt, poza ekranem, za oknem tekstu); widoczny dostaje obraz i priorytet trawy.
///
/// # Źródło asm
/// `engine/overworld/movement.asm` → `CheckSpriteAvailability` (`.skipYVisibilityTest`, `.skipXVisibilityTest`,
/// `.spriteInvisible`, `.spriteVisible`, `.notInGrass`).
///
/// # Zgodność ze sprzętem
/// Ruch skryptowy pomija oba testy pozycji (skok do `.skipXVisibilityTest`); trawa porównywana z prawym górnym
/// kafelkiem pod sprite'em (ostatni odczyt pętli), jak w oryginale.
///
/// # Uproszczenia
/// Brak.
fn check_sprite_availability(gb: &mut Gb) -> bool {
    let invisible = |gb: &mut Gb| {
        set_s1(gb, sprite1::IMAGE_INDEX, 0xFF);
        true
    };
    if is_object_hidden(gb) {
        return invisible(gb);
    }
    if s2(gb, sprite2::MOVEMENT_BYTE1) >= WALK {
        let b = s2(gb, sprite2::MAP_Y);
        let a = gb.wram.y_coord;
        if a != b && (a > b || a.wrapping_add(8) < b) {
            return invisible(gb);
        }
        let b = s2(gb, sprite2::MAP_X);
        let a = gb.wram.x_coord;
        if a != b && (a > b || a.wrapping_add(9) < b) {
            return invisible(gb);
        }
    }
    let hl = get_tile_sprite_stands_on(gb);
    let corners = [hl, hl.wrapping_add(1), hl.wrapping_sub(20), hl.wrapping_sub(19)];
    let mut last = 0;
    for at in corners {
        last = peek(gb, at);
        if last >= MAP_TILESET_SIZE {
            return invisible(gb);
        }
    }
    if gb.wram.walk_counter != 0 {
        return false;
    }
    update_sprite_image(gb);
    let priority = if gb.wram.grass_tile == last { OAM_PRIO } else { 0 };
    set_s2(gb, sprite2::GRASS_PRIORITY, priority);
    false
}

/// `IMAGEINDEX` = klatka animacji + kierunek + baza VRAM (`hTilePlayerStandingOn`).
///
/// # Źródło asm
/// `engine/overworld/movement.asm` → `UpdateSpriteImage`.
fn update_sprite_image(gb: &mut Gb) {
    let image = s1(gb, sprite1::ANIM_FRAME_COUNTER)
        .wrapping_add(s1(gb, sprite1::FACING_DIRECTION))
        .wrapping_add(gb.hram.tile_player_standing_on);
    set_s1(gb, sprite1::IMAGE_INDEX, image);
}

/// Czy NPC może wejść na kafelek `c` w kierunku `b`; przy porażce ustawia losowe opóźnienie.
///
/// # Źródło asm
/// `engine/overworld/movement.asm` → `CanWalkOntoTile` (`.notScripted`, `.tilePassableLoop`, `.upwards`,
/// `.checkHorizontal`, `.left`, `.passable`, `.impassable`).
///
/// # Zgodność ze sprzętem
/// Błędy oryginału zachowane: przesunięcie Y < 5 blokuje każdy ruch inny niż w górę (NPC „utyka” po 4 krokach w
/// górę), w prawo i w dół limitu nie ma (do przepełnienia licznika); `STAY` przechodzi test kafelka i dopiero
/// potem odpada.
///
/// # Uproszczenia
/// Brak.
#[allow(clippy::many_single_char_names)] // b/c/d/e/hl — rejestry z asm
fn can_walk_onto_tile(gb: &mut Gb, b: u8, c: u8, d: u8, e: u8) -> bool {
    let byte1 = s2(gb, sprite2::MOVEMENT_BYTE1);
    if byte1 < WALK {
        return true;
    }
    let passable = gb
        .data
        .tileset(gb.wram.cur_map_tileset)
        .is_some_and(|t| t.collision.contains(&c));
    if !passable || byte1 == STAY {
        return impassable(gb);
    }
    if s1(gb, sprite1::Y_PIXELS).wrapping_add(4).wrapping_add(d) >= 0x80
        || s1(gb, sprite1::X_PIXELS).wrapping_add(e) >= 0x90
    {
        return impassable(gb);
    }
    detect_collision_between_sprites(gb);
    if s1(gb, sprite1::COLLISION_DATA) & b != 0 {
        return impassable(gb);
    }
    let ydisp = s2(gb, sprite2::Y_DISPLACEMENT);
    let new_y = if d & 0x80 != 0 {
        let Some(v) = ydisp.checked_sub(1) else {
            return impassable(gb);
        };
        v
    } else {
        let v = ydisp.wrapping_add(d);
        if v < 5 {
            return impassable(gb);
        }
        v
    };
    let xdisp = s2(gb, sprite2::X_DISPLACEMENT);
    let new_x = if e & 0x80 != 0 {
        let Some(v) = xdisp.checked_sub(1) else {
            return impassable(gb);
        };
        v
    } else {
        xdisp.wrapping_add(e) // `cp $5` bez skoku (błąd oryginału)
    };
    set_s2(gb, sprite2::X_DISPLACEMENT, new_x);
    set_s2(gb, sprite2::Y_DISPLACEMENT, new_y);
    true
}

/// `.impassable`: opóźnienie zamiast kroku (status 2, wektor 0, `MOVEMENTDELAY` = `hRandomAdd & $7F`).
fn impassable(gb: &mut Gb) -> bool {
    set_s1(gb, sprite1::MOVEMENT_STATUS, STATUS_DELAYED);
    set_s1(gb, sprite1::Y_STEP_VECTOR, 0);
    set_s1(gb, sprite1::X_STEP_VECTOR, 0);
    random(gb, false); // flaga C z `add $8` = 0
    let delay = gb.hram.random_add & 0x7F;
    set_s2(gb, sprite2::MOVEMENT_DELAY, delay);
    false
}

/// Adres w `wTileMap` lewego dolnego kafelka pod NPC (`wTileMap + 20 × (wiersz + 1) + kolumna`).
///
/// # Źródło asm
/// `engine/overworld/movement.asm` → `GetTileSpriteStandsOn`.
fn get_tile_sprite_stands_on(gb: &Gb) -> u16 {
    let c = u16::from((s1(gb, sprite1::Y_PIXELS).wrapping_add(4) & 0xF0) >> 1);
    let e = u16::from(s1(gb, sprite1::X_PIXELS) >> 3) + 20;
    W_TILE_MAP + 5 * c + e
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mem::tests::test_gb;

    /// NPC w slocie 1 stojący na ekranie w (y, x) pikseli.
    fn gb_with_npc(byte1: u8, movement2: u8) -> Gb {
        let mut gb = test_gb();
        gb.hram.current_sprite_offset = 0x10;
        gb.wram.set_spr1(0x10, 5);
        gb.wram.set_spr2(0x10 | sprite2::MOVEMENT_BYTE1, byte1);
        gb.wram.map_sprite_data[0] = movement2;
        gb.wram.toggleable_object_list[0] = 0xFF;
        gb
    }

    #[test]
    fn pierwsza_klatka_inicjalizuje_status() {
        let mut gb = gb_with_npc(WALK, 0);
        update_npc_sprite(&mut gb);
        assert_eq!(gb.wram.spr1(0x10 | sprite1::MOVEMENT_STATUS), STATUS_READY);
        assert_eq!(gb.wram.spr1(0x10 | sprite1::IMAGE_INDEX), 0xFF);
        assert_eq!(gb.wram.spr2(0x10 | sprite2::Y_DISPLACEMENT), 8);
    }

    #[test]
    fn obrot_do_gracza_i_obraz() {
        let mut gb = gb_with_npc(STAY, MOVE_LEFT);
        gb.hram.tile_player_standing_on = 0x10;
        gb.wram.set_spr1(
            0x10 | sprite1::MOVEMENT_STATUS,
            STATUS_READY | (1 << BIT_FACE_PLAYER),
        );
        gb.wram.player_direction = PLAYER_DIR_UP;
        make_npc_face_player(&mut gb);
        assert_eq!(gb.wram.spr1(0x10 | sprite1::FACING_DIRECTION), SPRITE_FACING_DOWN);
        assert_eq!(gb.wram.spr1(0x10 | sprite1::MOVEMENT_STATUS), STATUS_READY);
        assert_eq!(gb.wram.spr1(0x10 | sprite1::IMAGE_INDEX), 0x10);
    }

    #[test]
    fn limit_oddalenia_z_bledem_oryginalu() {
        let mut gb = gb_with_npc(WALK, 0);
        gb.wram.set_spr2(0x10 | sprite2::Y_DISPLACEMENT, 4);
        gb.wram.set_spr2(0x10 | sprite2::X_DISPLACEMENT, 8);
        gb.wram.set_spr1(0x10 | sprite1::Y_PIXELS, 0x3C);
        gb.wram.set_spr1(0x10 | sprite1::X_PIXELS, 0x40);
        // Y < 5: krok w prawo (d = 0) jest zablokowany, choć poziomo limitu nie ma.
        assert!(!can_walk_or_skip(&mut gb, 1, 0, 1));
        assert_eq!(gb.wram.spr1(0x10 | sprite1::MOVEMENT_STATUS), STATUS_DELAYED);
    }

    /// `can_walk_onto_tile` z kafelkiem przechodnim w teście (tileset bez listy → każdy kafelek blokuje).
    fn can_walk_or_skip(gb: &mut Gb, b: u8, d: u8, e: u8) -> bool {
        can_walk_onto_tile(gb, b, 0, d, e)
    }

    #[test]
    fn kafelek_pod_npc() {
        let mut gb = gb_with_npc(WALK, 0);
        gb.wram.set_spr1(0x10 | sprite1::Y_PIXELS, 0x3C);
        gb.wram.set_spr1(0x10 | sprite1::X_PIXELS, 0x40);
        // wiersz (0x3C + 4) / 8 = 8 → 9; kolumna 8.
        assert_eq!(get_tile_sprite_stands_on(&gb), W_TILE_MAP + 9 * 20 + 8);
    }
}
