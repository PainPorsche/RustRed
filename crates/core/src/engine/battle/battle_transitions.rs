//! `engine/battle/battle_transitions.asm`: przejście z mapy do walki (ETAP R9a).

use crate::data::HalfCircle;
use crate::home::copy2::copy_video_data;
use crate::home::delay::delay_frames;
use crate::home::palettes::delay3;
use crate::home::text::{coord, peek, poke};
use crate::home::vblank::delay_frame;
use crate::hw::{LINK_STATE_BATTLING, OPP_ID_OFFSET};
use crate::mem::Gb;
use crate::port::Odcinek;
use crate::ram::{
    W_BATTLE_TRANSITION_CIRCLE_SCREEN_QUADRANT_X, W_BATTLE_TRANSITION_CIRCLE_SCREEN_QUADRANT_Y,
    W_BATTLE_TRANSITION_SPIRAL_DIRECTION,
};

/// `wSpritePlayerStateData1ImageIndex`.
const SPRITE_IMAGE_INDEX: u16 = 0xC102;
/// `wShadowOAMSprite04`.
const SHADOW_OAM_SPRITE04: u16 = 0xC310;
/// `hSpriteIndex` ($FF8C; numer sprite'a trenera, przy dzikim Pokémonie — dowolna pozostałość).
const H_SPRITE_INDEX: u16 = 0xFF8C;
/// Kafelek przejścia (`vChars1` $7F) wpisywany w `wTileMap`.
const BLACK: u8 = 0xFF;
/// Szerokość wiersza `wTileMap`.
const ROW: u16 = 20;

/// Animacja przejścia do walki według rodzaju walki, poziomów i mapy.
///
/// # Źródło asm
/// `engine/battle/battle_transitions.asm` → `BattleTransition` (czyszczenie bloków OAM poza graczem i trenerem,
/// `LoadBattleTransitionTile`, `GetBattleTransitionID_WildOrTrainer`, `…_CompareLevels`, `…_IsDungeonMap`,
/// tabela `BattleTransitions`).
///
/// # Zgodność ze sprzętem
/// Pętla liczenia sprite'ów trenera biegnie `hSpriteIndex` razy (przy 0 — 256 razy, przez kolejne bajty WRAM,
/// jak w oryginale).
///
/// # Uproszczenia
/// Brak.
pub async fn battle_transition(gb: &mut Gb) {
    // PORSCHE (D82): znacznik dla przyspieszaczy hosta — pamięci gry nie zmienia.
    let poprzedni = gb.port.zacznij_odcinek(Odcinek::PrzejscieDoWalki);
    gb.hram.auto_bg_transfer_enabled = 1;
    delay3(gb).await;
    gb.hram.wy = 0;
    gb.wram.update_sprites_enabled = 0xFF;
    delay_frame(gb).await;
    let mut c = gb.r8(H_SPRITE_INDEX);
    let mut b: u8 = 0;
    let mut hl = SPRITE_IMAGE_INDEX;
    loop {
        if gb.r8(hl) != 0xFF {
            b = b.wrapping_add(1);
        }
        hl = hl.wrapping_add(16);
        c = c.wrapping_sub(1);
        if c == 0 {
            break;
        }
    }
    let mut block = SHADOW_OAM_SPRITE04;
    for _ in 0..9 {
        if b.rotate_left(4) != block.to_le_bytes()[0] {
            gb.fill_mem(block, 16, 0);
        }
        block = block.wrapping_add(16);
    }
    delay3(gb).await;
    let tile = gb.data.battle.transition_tile.clone();
    copy_video_data(gb, 128 + 0x7F, &tile).await;
    let mut id = 0_u8;
    if gb.wram.link_state != LINK_STATE_BATTLING {
        if gb.wram.cur_opponent >= OPP_ID_OFFSET {
            id |= 1;
        }
        if transition_compare_levels(gb) {
            id |= 2;
        }
        if is_dungeon_map(gb) {
            id |= 4;
        }
    }
    match id {
        0 => double_circle(gb).await,
        1 | 3 => spiral(gb).await,
        2 => circle(gb).await,
        4 => horizontal_stripes(gb).await,
        5 => shrink(gb).await,
        6 => vertical_stripes(gb).await,
        _ => split(gb).await,
    }
    gb.port.zakoncz_odcinek(poprzedni);
}

/// Czy przeciwnik ma poziom ≥ poziom pierwszego nieomdlałego Pokémona gracza + 3 (ustawia też kierunek spirali).
///
/// # Źródło asm
/// `engine/battle/battle_transitions.asm` → `GetBattleTransitionID_CompareLevels`.
fn transition_compare_levels(gb: &mut Gb) -> bool {
    // `.faintedLoop` po `wPartyMon1HP` co 44 bajty (bez ograniczenia, jak w asm — tu najwyżej 256 Pokémonów).
    let mut hp = 0xD16C_u16; // wPartyMon1HP
    for _ in 0..256 {
        if gb.r8(hp) | gb.r8(hp.wrapping_add(1)) != 0 {
            break;
        }
        hp = hp.wrapping_add(44);
    }
    let level = gb.r8(hp.wrapping_add(32)); // MON_LEVEL − MON_HP
    let stronger = gb.wram.cur_enemy_level >= level.wrapping_add(3);
    gb.w8(W_BATTLE_TRANSITION_SPIRAL_DIRECTION, u8::from(!stronger));
    stronger
}

/// Czy bieżąca mapa to „loch” (`DungeonMaps1` albo przedział z `DungeonMaps2`, z błędem przerwania po pierwszej
/// parze o końcu ≥ mapie).
///
/// # Źródło asm
/// `engine/battle/battle_transitions.asm` → `GetBattleTransitionID_IsDungeonMap`.
fn is_dungeon_map(gb: &Gb) -> bool {
    let map = gb.wram.cur_map;
    if gb.data.battle.dungeon_maps1.contains(&map) {
        return true;
    }
    for &[first, last] in &gb.data.battle.dungeon_maps2 {
        if last < map {
            continue;
        }
        return map >= first;
    }
    false
}

/// `BattleTransition_BlackScreen`: wszystkie palety czarne.
fn black_screen(gb: &mut Gb) {
    gb.io.bgp = 0xFF;
    gb.io.obp0 = 0xFF;
    gb.io.obp1 = 0xFF;
}

/// `BattleTransition_TransferDelay3`: przesłanie `wTileMap` do VRAM przez 3 klatki.
async fn transfer_delay3(gb: &mut Gb) {
    gb.hram.auto_bg_transfer_enabled = 1;
    delay3(gb).await;
    gb.hram.auto_bg_transfer_enabled = 0;
}

/// `BattleTransition_FlashScreen`: trzy błyski (paleta tła z tabeli co 2 klatki).
///
/// # Źródło asm
/// `engine/battle/battle_transitions.asm` → `BattleTransition_FlashScreen`, `BattleTransition_FlashScreen_`.
async fn flash_screen(gb: &mut Gb) {
    let palettes = gb.data.battle.flash_palettes.clone();
    for _ in 0..3 {
        for &palette in &palettes {
            gb.io.bgp = palette;
            delay_frames(gb, 2).await;
        }
    }
    gb.hram.auto_bg_transfer_enabled = 0;
}

/// `BattleTransition_DoubleCircle` (dziki Pokémon słabszy, poza lochem): obie połówki koła naraz.
async fn double_circle(gb: &mut Gb) {
    flash_screen(gb).await;
    let (first, second) = (
        gb.data.battle.half_circle1.clone(),
        gb.data.battle.half_circle2.clone(),
    );
    for (a, b) in first.iter().zip(&second) {
        circle_sub2(gb, false, *a);
        circle_sub2(gb, true, *b);
        transfer_delay3(gb).await;
    }
    black_screen(gb);
}

/// `BattleTransition_Circle` (dziki Pokémon silniejszy, poza lochem): pełne koło połówka po połówce.
async fn circle(gb: &mut Gb) {
    flash_screen(gb).await;
    for (half, up) in [
        (gb.data.battle.half_circle1.clone(), false),
        (gb.data.battle.half_circle2.clone(), true),
    ] {
        for entry in &half {
            circle_sub2(gb, up, *entry);
            transfer_delay3(gb).await;
        }
    }
    black_screen(gb);
}

/// Jeden fragment koła: wiersze kafelków $FF od punktu `entry` według tabeli `BattleTransition_CircleDataN`.
///
/// # Źródło asm
/// `engine/battle/battle_transitions.asm` → `BattleTransition_Circle_Sub2`, `BattleTransition_Circle_Sub3`
/// (`wBattleTransitionCircleScreenQuadrantX/Y`).
fn circle_sub2(gb: &mut Gb, up: bool, entry: HalfCircle) {
    let data = gb
        .data
        .battle
        .circle_data
        .get(usize::from(entry.data))
        .cloned()
        .unwrap_or_default();
    gb.w8(W_BATTLE_TRANSITION_CIRCLE_SCREEN_QUADRANT_Y, u8::from(up));
    gb.w8(
        W_BATTLE_TRANSITION_CIRCLE_SCREEN_QUADRANT_X,
        u8::from(entry.right),
    );
    let step = |hl: u16, right: bool| {
        if right {
            hl.wrapping_add(1)
        } else {
            hl.wrapping_sub(1)
        }
    };
    let mut hl = coord(entry.x, entry.y);
    let mut bytes = data.iter().copied();
    loop {
        let start = hl;
        let c = bytes.next().unwrap_or(1);
        let mut at = start;
        for _ in 0..(if c == 0 { 256 } else { u16::from(c) }) {
            poke(gb, at, BLACK);
            at = step(at, entry.right);
        }
        hl = if up {
            start.wrapping_sub(ROW)
        } else {
            start.wrapping_add(ROW)
        };
        match bytes.next() {
            None | Some(0xFF) => return,
            Some(0) => {}
            Some(n) => {
                for _ in 0..n {
                    hl = step(hl, !entry.right);
                }
            }
        }
    }
}

/// `wInwardSpiralUpdateScreenCounter` ($CD3D).
const W_INWARD_SPIRAL_UPDATE_SCREEN_COUNTER: u16 = 0xCD3D;
/// `wOutwardSpiralTileMapPointer` ($D09A, bajt starszy pierwszy).
const W_OUTWARD_SPIRAL_TILE_MAP_POINTER: u16 = 0xD09A;
/// `wOutwardSpiralCurrentDirection` ($D09F).
const W_OUTWARD_SPIRAL_CURRENT_DIRECTION: u16 = 0xD09F;

/// `BattleTransition_Spiral` (trener poza lochem): spirala do środka (słabszy) albo od środka (silniejszy).
///
/// # Źródło asm
/// `engine/battle/battle_transitions.asm` → `BattleTransition_Spiral` (`.outwardSpiral`, `.done`: zerowanie
/// `wOutwardSpiralTileMapPointer`).
async fn spiral(gb: &mut Gb) {
    if gb.r8(W_BATTLE_TRANSITION_SPIRAL_DIRECTION) != 0 {
        inward_spiral(gb).await;
    } else {
        // .outwardSpiral: 120 klatek po 3 kafelki.
        gb.w8(W_OUTWARD_SPIRAL_CURRENT_DIRECTION, 3);
        gb.w16be(W_OUTWARD_SPIRAL_TILE_MAP_POINTER, coord(10, 10));
        for _ in 0..120 {
            for _ in 0..3 {
                outward_spiral_step(gb);
            }
            delay_frame(gb).await;
        }
    }
    black_screen(gb);
    gb.w16be(W_OUTWARD_SPIRAL_TILE_MAP_POINTER, 0);
}

/// Krok spirali od środka: dalej w tym samym kierunku, dopóki pole obok jest czarne, inaczej skręt.
///
/// # Źródło asm
/// `engine/battle/battle_transitions.asm` → `BattleTransition_OutwardSpiral_` (`wOutwardSpiralTileMapPointer`,
/// `wOutwardSpiralCurrentDirection`).
fn outward_spiral_step(gb: &mut Gb) {
    let hl = gb.r16be(W_OUTWARD_SPIRAL_TILE_MAP_POINTER);
    let direction = gb.r8(W_OUTWARD_SPIRAL_CURRENT_DIRECTION);
    let (probe, keep): (u16, u16) = match direction {
        0 => (hl.wrapping_sub(1), hl.wrapping_sub(ROW)),
        1 => (hl.wrapping_add(ROW), hl.wrapping_sub(1)),
        2 => (hl.wrapping_add(1), hl.wrapping_add(ROW)),
        _ => (hl.wrapping_sub(ROW), hl.wrapping_add(1)),
    };
    let next = if peek(gb, probe) == BLACK {
        poke(gb, keep, BLACK);
        keep
    } else {
        poke(gb, probe, BLACK);
        gb.w8(W_OUTWARD_SPIRAL_CURRENT_DIRECTION, (direction + 1) % 4);
        probe
    };
    gb.w16be(W_OUTWARD_SPIRAL_TILE_MAP_POINTER, next);
}

/// `BattleTransition_InwardSpiral`: spirala od brzegów do środka, co 7 kafelków 3 klatki (licznik
/// `wInwardSpiralUpdateScreenCounter`).
async fn inward_spiral(gb: &mut Gb) {
    gb.w8(W_INWARD_SPIRAL_UPDATE_SCREEN_COUNTER, 7);
    let mut hl = coord(0, 0);
    let mut c: u8 = 17;
    inward_spiral_line(gb, &mut hl, c, ROW).await;
    c += 1;
    let mut first = true;
    loop {
        if !first {
            inward_spiral_line(gb, &mut hl, c, ROW).await;
        }
        first = false;
        c += 1;
        inward_spiral_line(gb, &mut hl, c, 1).await;
        c -= 2;
        inward_spiral_line(gb, &mut hl, c, ROW.wrapping_neg()).await;
        c += 1;
        inward_spiral_line(gb, &mut hl, c, 0xFFFF).await;
        c -= 2;
        if c == 0 {
            return;
        }
    }
}

/// `BattleTransition_InwardSpiral_`: `c` kafelków $FF z krokiem `de`.
async fn inward_spiral_line(gb: &mut Gb, hl: &mut u16, c: u8, de: u16) {
    for _ in 0..c {
        poke(gb, *hl, BLACK);
        *hl = hl.wrapping_add(de);
        let mut counter = gb.r8(W_INWARD_SPIRAL_UPDATE_SCREEN_COUNTER).wrapping_sub(1);
        if counter == 0 {
            transfer_delay3(gb).await;
            counter = 7;
        }
        gb.w8(W_INWARD_SPIRAL_UPDATE_SCREEN_COUNTER, counter);
    }
}

/// `BattleTransition_Shrink` (słabszy trener w lochu): obraz zbiega się do środka.
async fn shrink(gb: &mut Gb) {
    for _ in 0..9 {
        gb.hram.auto_bg_transfer_enabled = 0;
        copy_tiles1(gb, coord(0, 7), coord(0, 8), ROW.wrapping_mul(2).wrapping_neg());
        copy_tiles1(gb, coord(0, 10), coord(0, 9), ROW * 2);
        copy_tiles2(gb, coord(8, 0), coord(9, 0), 2_u16.wrapping_neg()).await;
        copy_tiles2(gb, coord(11, 0), coord(10, 0), 2).await;
        gb.hram.auto_bg_transfer_enabled = 1;
        delay_frames(gb, 6).await;
    }
    black_screen(gb);
    delay_frames(gb, 10).await;
}

/// `BattleTransition_Split` (silniejszy trener w lochu): obraz rozjeżdża się na boki.
async fn split(gb: &mut Gb) {
    gb.hram.auto_bg_transfer_enabled = 0;
    for _ in 0..9 {
        copy_tiles1(gb, coord(0, 16), coord(0, 17), ROW.wrapping_mul(2).wrapping_neg());
        copy_tiles1(gb, coord(0, 1), coord(0, 0), ROW * 2);
        copy_tiles2(gb, coord(18, 0), coord(19, 0), 2_u16.wrapping_neg()).await;
        copy_tiles2(gb, coord(1, 0), coord(0, 0), 2).await;
        transfer_delay3(gb).await;
        delay3(gb).await;
    }
    black_screen(gb);
    delay_frames(gb, 10).await;
}

/// `wBattleTransitionCopyTilesOffset` = `offset` (młodszy bajt pierwszy, ETAP R25).
fn save_copy_tiles_offset(gb: &mut Gb, offset: u16) {
    let [lo, hi] = offset.to_le_bytes();
    gb.w8(crate::ram::W_BATTLE_TRANSITION_COPY_TILES_OFFSET, lo);
    gb.w8(crate::ram::W_BATTLE_TRANSITION_COPY_TILES_OFFSET + 1, hi);
}

/// `BattleTransition_CopyTiles1`: 8 wierszy kopiowanych z `hl` do `de` (kolejne źródło = poprzedni cel +
/// `offset`, zapisany w `wBattleTransitionCopyTilesOffset`), potem wiersz $FF w ostatnim celu.
fn copy_tiles1(gb: &mut Gb, mut hl: u16, mut de: u16, offset: u16) {
    save_copy_tiles_offset(gb, offset);
    for _ in 0..8 {
        for i in 0..ROW {
            let byte = peek(gb, hl.wrapping_add(i));
            poke(gb, de.wrapping_add(i), byte);
        }
        let old_hl = hl;
        hl = de.wrapping_add(offset);
        de = old_hl;
    }
    for i in 0..ROW {
        poke(gb, de.wrapping_add(i), BLACK);
    }
}

/// `BattleTransition_CopyTiles2`: 9 kolumn (po 18 kafelków) z `hl` do `de`, potem kolumna $FF.
///
/// # Zgodność ze sprzętem
/// Kopia bywa przerwana przez VBlank (ETAP R25, przejście `Shrink` w Viridian Forest) — w testach przed bajtem,
/// gdy wyrocznia `# pc` wskazuje `BattleTransition_CopyTiles2` z DE = cel tego bajtu; w grze bez VBlank.
async fn copy_tiles2(gb: &mut Gb, mut hl: u16, mut de: u16, offset: u16) {
    save_copy_tiles_offset(gb, offset);
    for _ in 0..9 {
        for row in 0..18 {
            let (src, dest) = (hl.wrapping_add(row * ROW), de.wrapping_add(row * ROW));
            // DE wskazuje następny cel; HL — następne źródło albo (w `.noCarry2` przed `ld l, a`) poprzednie.
            let hit = crate::home::update_sprites::oracle(gb).is_some_and(|(label, at, regs)| {
                label.starts_with("BattleTransition_CopyTiles2")
                    && (at == src || at.wrapping_add(ROW) == src)
                    && regs.is_some_and(|(_, reg_de, _)| reg_de == dest)
            });
            if hit {
                crate::home::vblank::vblank_interrupt(gb).await;
            }
            let byte = peek(gb, src);
            poke(gb, dest, byte);
        }
        let old_hl = hl;
        hl = de.wrapping_add(offset);
        de = old_hl;
    }
    for row in 0..18 {
        poke(gb, de.wrapping_add(row * ROW), BLACK);
    }
}

/// `BattleTransition_VerticalStripes` (silniejszy dziki Pokémon w lochu).
async fn vertical_stripes(gb: &mut Gb) {
    let (mut hl, mut de) = (coord(0, 0), coord(1, 17));
    gb.hram.auto_bg_transfer_enabled = 0;
    for _ in 0..18 {
        for at in [hl, de] {
            for i in 0..10 {
                poke(gb, at.wrapping_add(i * 2), BLACK);
            }
        }
        transfer_delay3(gb).await;
        de = de.wrapping_sub(ROW);
        hl = hl.wrapping_add(ROW);
    }
    black_screen(gb);
}

/// `BattleTransition_HorizontalStripes` (słabszy dziki Pokémon w lochu).
async fn horizontal_stripes(gb: &mut Gb) {
    let (mut hl, mut de) = (coord(0, 0), coord(19, 1));
    gb.hram.auto_bg_transfer_enabled = 0;
    for _ in 0..20 {
        for at in [hl, de] {
            for i in 0..9 {
                poke(gb, at.wrapping_add(i * ROW * 2), BLACK);
            }
        }
        transfer_delay3(gb).await;
        hl = hl.wrapping_add(1);
        de = de.wrapping_sub(1);
    }
    black_screen(gb);
}
