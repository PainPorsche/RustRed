//! `engine/battle/move_effects/transform.asm` — Transform (kopia gatunku, typów, ruchów i statystyk celu).

use crate::engine::battle::animations::{
    animation_transform_mon, hide_substitute_show_mon_anim, reshow_substitute_anim,
};
use crate::engine::battle::effects::{
    enemy_turn, play_current_move_animation, print_but_it_failed_text, print_far,
};
use crate::engine::battle::move_effects::substitute::HAS_SUBSTITUTE_UP;
use crate::exec::GameResult;
use crate::home::names::get_mon_name;
use crate::hw::BIT_BATTLE_ANIMATION;
use crate::mem::Gb;
use crate::ram::{
    H_WHOSE_TURN, W_BATTLE_MON_SPECIES, W_ENEMY_BATTLE_STATUS1, W_ENEMY_BATTLE_STATUS2,
    W_ENEMY_BATTLE_STATUS3, W_ENEMY_MON_SPECIES, W_ENEMY_MON_STAT_MODS, W_ENEMY_MON_UNMODIFIED_ATTACK,
    W_PLAYER_BATTLE_STATUS1, W_PLAYER_BATTLE_STATUS2, W_PLAYER_BATTLE_STATUS3, W_PLAYER_MON_STAT_MODS,
    W_PLAYER_MON_UNMODIFIED_ATTACK, W_PLAYER_MOVE_LIST_INDEX, W_TRANSFORMED_ENEMY_MON_ORIGINAL_DVS,
};

/// `INVULNERABLE` (`w…BattleStatus1`).
const INVULNERABLE: u8 = 6;
/// `TRANSFORMED` (`w…BattleStatus3`).
const TRANSFORMED: u8 = 3;
/// Przesunięcie `…Type1` w strukturze `battle_struct`.
const TYPE1: u16 = 5;
/// Przesunięcie `…DVs`.
const DVS: u16 = 12;
/// Przesunięcie `…Attack`.
const ATTACK: u16 = 17;
/// Przesunięcie `…Moves`.
const MOVES: u16 = 8;
/// Przesunięcie `…PP`.
const PP: u16 = 25;
/// `(NUM_STATS - 1) * 2` — atak, obrona, szybkość, specjalna (albo modyfikatory).
const STATS_BYTES: u16 = 8;

/// Zamienia atakującego w Pokémona drugiej strony: gatunek, typy, `CatchRate`, ruchy (PP po 5), DV, statystyki
/// bez poziomu i max HP, statystyki niezmienione i modyfikatory; ustawia `TRANSFORMED`, „transformed into …!”.
///
/// # Źródło asm
/// `engine/battle/move_effects/transform.asm` → `TransformEffect_` (`.hitTest`, `.transformEffect`,
/// `.gotAnimToPlay`, `.next`, `.copyPPLoop`, `.lessThanFourMoves`, `.copyStats`, `.copyBasedOnTurn`, `.failed`),
/// `TransformedText`.
///
/// # Zgodność ze sprzętem
/// Błędy oryginału zachowane: sprawdzenie `INVULNERABLE` w turze gracza czyta `wPlayerBattleStatus1` (własny
/// bajt zamiast celu), a w turze przeciwnika `hWhoseTurn` (zawsze 1 — nigdy nie zawodzi); w turze gracza
/// `wPlayerMoveListIndex` = 0. Po pierwszym pustym ruchu PP reszty = 0. W turze przeciwnika jego DV trafiają do
/// `wTransformedEnemyMonOriginalDVs`. Przy wyłączonych animacjach `AnimationTransformMon`, inaczej animacja ruchu;
/// zastępca atakującego jest chowany przed animacją i pokazywany po niej.
///
/// # Errors
/// Soft reset w tekstach.
pub async fn transform_effect(gb: &mut Gb) -> GameResult {
    let enemy = enemy_turn(gb);
    let (source, dest, status3, status2) = if enemy {
        (
            W_BATTLE_MON_SPECIES,
            W_ENEMY_MON_SPECIES,
            W_ENEMY_BATTLE_STATUS3,
            W_ENEMY_BATTLE_STATUS2,
        )
    } else {
        (
            W_ENEMY_MON_SPECIES,
            W_BATTLE_MON_SPECIES,
            W_PLAYER_BATTLE_STATUS3,
            W_PLAYER_BATTLE_STATUS2,
        )
    };
    let tested = if enemy {
        let _ = gb.r8(W_ENEMY_BATTLE_STATUS1); // nadpisane przez `ldh a, [hWhoseTurn]`
        gb.r8(H_WHOSE_TURN)
    } else {
        gb.w8(W_PLAYER_MOVE_LIST_INDEX, 0);
        gb.r8(W_PLAYER_BATTLE_STATUS1)
    };
    if tested & (1 << INVULNERABLE) != 0 {
        return print_but_it_failed_text(gb).await;
    }
    let substitute = gb.r8(status2) & (1 << HAS_SUBSTITUTE_UP) != 0;
    if substitute {
        hide_substitute_show_mon_anim(gb).await;
    }
    if gb.wram.options & (1 << BIT_BATTLE_ANIMATION) != 0 {
        animation_transform_mon(gb).await;
    } else {
        play_current_move_animation(gb, false).await;
    }
    if substitute {
        reshow_substitute_anim(gb).await;
    }
    let value = gb.r8(status3);
    gb.w8(status3, value | 1 << TRANSFORMED);
    let species = gb.r8(source);
    gb.w8(dest, species);
    gb.copy_mem(source + TYPE1, dest + TYPE1, 7); // typy, `CatchRate`, ruchy
    if enemy {
        let dvs = [gb.r8(dest + DVS), gb.r8(dest + DVS + 1)];
        gb.copy_bytes_to(W_TRANSFORMED_ENEMY_MON_ORIGINAL_DVS, &dvs);
    }
    gb.copy_mem(source + DVS, dest + DVS, 2);
    gb.copy_mem(source + ATTACK, dest + ATTACK, STATS_BYTES);
    let mut blank = false;
    for i in 0..4 {
        blank |= gb.r8(source + MOVES + i) == 0;
        gb.w8(dest + PP + i, if blank { 0 } else { 5 });
    }
    gb.wram.pokedex_num = species; // wNamedObjectIndex
    get_mon_name(gb);
    let (stats, mods) = if enemy {
        (
            (W_PLAYER_MON_UNMODIFIED_ATTACK, W_ENEMY_MON_UNMODIFIED_ATTACK),
            (W_PLAYER_MON_STAT_MODS, W_ENEMY_MON_STAT_MODS),
        )
    } else {
        (
            (W_ENEMY_MON_UNMODIFIED_ATTACK, W_PLAYER_MON_UNMODIFIED_ATTACK),
            (W_ENEMY_MON_STAT_MODS, W_PLAYER_MON_STAT_MODS),
        )
    };
    gb.copy_mem(stats.0, stats.1, STATS_BYTES);
    gb.copy_mem(mods.0, mods.1, STATS_BYTES);
    print_far(gb, &["_TransformedText"]).await
}
