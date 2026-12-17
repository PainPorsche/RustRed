//! `engine/battle/core.asm` — tura walki (ETAP R9b1; statusy — moduł [`super::status`], ETAP R11): pętla tury, wybór ruchu gracza i przeciwnika, kolejność,
//! wykonanie ruchu (obrażenia, krytyk, celność, typy, pasek HP), omdlenie przeciwnika; ETAP R13: ruchy dwuturowe,
//! wznowienia tury po Bide/Thrash/wiązaniu/Rage, kolejne trafienia ataków wielokrotnych, `HandleBuildingRage`;
//! ETAP R14: powrót do `Check…NeedsToChargeUp` po Mirror Move i Metronome, menu MIMIC, „instead,”.

use crate::engine::battle::animations::{
    hide_substitute_show_mon_anim, hide_substitute_show_mon_anim_turn_flipped, play_move_animation,
    reshow_substitute_anim,
};
use crate::engine::battle::consts::{
    ATTACK_DOWN1_EFFECT, ATTACK_DOWN2_EFFECT, CHARGE_EFFECT, COUNTER, DRAGON_RAGE, DRAIN_HP_EFFECT,
    DREAM_EATER_EFFECT, EFFECT_1E, EFFECTIVE, EXPLODE_EFFECT, EXPLOSION, FIGHTING, FLY_EFFECT, GHOST,
    HAZE_EFFECT, METRONOME_EFFECT, MIRROR_MOVE_EFFECT, NIGHT_SHADE, NORMAL, OHKO_EFFECT, QUICK_ATTACK,
    REFLECT_EFFECT, SEISMIC_TOSS, SELFDESTRUCT, SONICBOOM, SPECIAL, SPECIAL_DAMAGE_EFFECT,
    STATUS_AFFECTED_ANIM, STRUGGLE, SUPER_FANG_EFFECT, SWIFT_EFFECT, TWO_TO_FIVE_ATTACKS_EFFECT,
};
use crate::engine::battle::consts::{ATTACK_UP1_EFFECT, RAGE};
use crate::engine::battle::core::{
    HudVblank, battle_random, display_battle_menu, draw_enemy_hud_and_hp_bar, draw_huds_and_hp_bars,
    draw_huds_and_hp_bars_at, draw_player_hud_and_hp_bar, print_empty_string,
    read_player_mon_cur_hp_and_status,
};
use crate::engine::battle::effects::jump_move_effect;
use crate::engine::gfx::hp_bar::update_hp_bar2;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::copy2::{load_screen_tiles_from_buffer1, save_screen_tiles_to_buffer1};
use crate::home::delay::delay_frames;
use crate::home::palettes::delay3;
use crate::home::pokemon::get_mon_header;
use crate::home::print_num::print_number;
use crate::home::text::{
    Src, coord, place_string, poke, print_text, text_box_border, text_box_border_split,
    text_command_processor,
};
use crate::home::update_sprites::{work_vblank, work_vblank_at, work_vblank_at_hl};
use crate::home::window::{erase_menu_cursor, handle_menu_input};
use crate::hw::{PAD_A, PAD_B, PAD_DOWN, PAD_LEFT, PAD_RIGHT, PAD_SELECT, PAD_START, PAD_UP};
use crate::mem::Gb;
use crate::ram::{
    H_WHOSE_TURN, W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, W_AI_LAYER2_ENCOURAGEMENT, W_ANIMATION_ID,
    W_ANIMATION_TYPE, W_BATTLE_MENU_CURRENT_PP, W_BATTLE_MON_ATTACK, W_BATTLE_MON_DEFENSE, W_BATTLE_MON_HP,
    W_BATTLE_MON_LEVEL, W_BATTLE_MON_MAX_HP, W_BATTLE_MON_MOVES, W_BATTLE_MON_PP, W_BATTLE_MON_SPECIAL,
    W_BATTLE_MON_SPECIES, W_BATTLE_MON_SPEED, W_BATTLE_MON_STATUS, W_BATTLE_MON_TYPE, W_CRITICAL_HIT_OR_OHKO,
    W_DAMAGE, W_DAMAGE_MULTIPLIERS, W_ENEMY_BATTLE_STATUS1, W_ENEMY_BATTLE_STATUS2, W_ENEMY_BATTLE_STATUS3,
    W_ENEMY_DISABLED_MOVE, W_ENEMY_MON_ACCURACY_MOD, W_ENEMY_MON_ATTACK, W_ENEMY_MON_DEFENSE,
    W_ENEMY_MON_EVASION_MOD, W_ENEMY_MON_HP, W_ENEMY_MON_LEVEL, W_ENEMY_MON_MAX_HP, W_ENEMY_MON_MOVES,
    W_ENEMY_MON_SPECIAL, W_ENEMY_MON_SPECIES, W_ENEMY_MON_SPEED, W_ENEMY_MON_STATUS, W_ENEMY_MON_TYPE,
    W_ENEMY_MOVE_NUM, W_ENEMY_SELECTED_MOVE, W_ENEMY_USED_MOVE, W_ESCAPED_FROM_BATTLE,
    W_FIRST_MONS_NOT_OUT_YET, W_HP_BAR_MAX_HP, W_HP_BAR_NEW_HP, W_HP_BAR_OLD_HP, W_HP_BAR_TYPE,
    W_IS_IN_BATTLE, W_MAX_PP, W_MENU_ITEM_TO_SWAP, W_MON_DATA_LOCATION, W_MON_IS_DISOBEDIENT,
    W_MOVE_DIDNT_MISS, W_MOVE_GRAMMAR, W_MOVE_MENU_TYPE, W_MOVE_MISSED, W_MOVE_TYPE, W_MOVES, W_MOVES_STRING,
    W_NAME_LIST_INDEX, W_NUM_MOVES_MINUS_ONE, W_PLAYER_BATTLE_STATUS1, W_PLAYER_BATTLE_STATUS2,
    W_PLAYER_BATTLE_STATUS3, W_PLAYER_DISABLED_MOVE, W_PLAYER_MON_ACCURACY_MOD, W_PLAYER_MON_EVASION_MOD,
    W_PLAYER_MON_NUMBER, W_PLAYER_MOVE_LIST_INDEX, W_PLAYER_MOVE_NUM, W_PLAYER_SELECTED_MOVE,
    W_PLAYER_USED_MOVE, W_STRING_BUFFER, W_WHICH_POKEMON,
};
use crate::ram::{W_ENEMY_MON_ATTACK_MOD, W_PLAYER_MON_ATTACK_MOD};
use crate::ram::{W_ENEMY_MOVE_EFFECT, W_ENEMY_SUBSTITUTE_HP, W_PLAYER_MOVE_EFFECT, W_PLAYER_SUBSTITUTE_HP};

/// `wPartyMon1PP`.
const W_PARTY_MON1_PP: u16 = 0xD188;
/// `wNameBuffer`.
const W_NAME_BUFFER: u16 = 0xCD6D;
/// `wNameListType`.
const W_NAME_LIST_TYPE: u16 = 0xD0B6;
/// `wPredefBank`.
const W_PREDEF_BANK: u16 = 0xD0B7;
/// `wUnusedNamePointer`.
const W_UNUSED_NAME_POINTER: u16 = 0xCF8D;
/// `wEnemyMoveListIndex`.
const W_ENEMY_MOVE_LIST_INDEX: u16 = 0xCCE2;
/// `wPlayerMoveEffect` … `wPlayerMoveMaxPP` = `wPlayerMoveNum` + 1 … + 5.
pub(super) const MOVE_EFFECT: u16 = 1;
/// Przesunięcie mocy w danych ruchu.
pub(super) const MOVE_POWER: u16 = 2;
/// Przesunięcie typu.
pub(super) const MOVE_TYPE: u16 = 3;
/// Przesunięcie celności.
const MOVE_ACCURACY: u16 = 4;
/// `CANNOT_MOVE`.
pub(super) const CANNOT_MOVE: u8 = 0xFF;
/// `PP_MASK`.
const PP_MASK: u8 = 0x3F;
/// Bity statusu.
pub(super) const SLP_MASK: u8 = 0b111;
/// `FRZ`.
pub(super) const FRZ: u8 = 5;
/// `PAR`.
pub(super) const PAR: u8 = 6;
/// `PSN`.
pub(super) const PSN: u8 = 3;
/// `BRN`.
pub(super) const BRN: u8 = 4;
/// `wPlayerBattleStatus1`: `STORING_ENERGY`, `THRASHING_ABOUT`, `ATTACKING_MULTIPLE_TIMES`, `FLINCHED`,
/// `CHARGING_UP`, `USING_TRAPPING_MOVE`, `INVULNERABLE`, `CONFUSED`.
pub(super) const STORING_ENERGY: u8 = 0;
/// `THRASHING_ABOUT`.
pub(super) const THRASHING_ABOUT: u8 = 1;
/// `ATTACKING_MULTIPLE_TIMES`.
const ATTACKING_MULTIPLE_TIMES: u8 = 2;
/// `FLINCHED`.
pub(super) const FLINCHED: u8 = 3;
/// `CHARGING_UP`.
pub(super) const CHARGING_UP: u8 = 4;
/// `USING_TRAPPING_MOVE`.
pub(super) const USING_TRAPPING_MOVE: u8 = 5;
/// `INVULNERABLE`.
const INVULNERABLE: u8 = 6;
/// `CONFUSED`.
pub(super) const CONFUSED: u8 = 7;
/// `wPlayerBattleStatus2`: `USING_X_ACCURACY`, `PROTECTED_BY_MIST`, `GETTING_PUMPED`, `HAS_SUBSTITUTE_UP`,
/// `NEEDS_TO_RECHARGE`, `USING_RAGE`, `SEEDED`.
const USING_X_ACCURACY: u8 = 0;
/// `PROTECTED_BY_MIST`.
const PROTECTED_BY_MIST: u8 = 1;
/// `GETTING_PUMPED`.
const GETTING_PUMPED: u8 = 2;
/// `HAS_SUBSTITUTE_UP`.
pub(super) const HAS_SUBSTITUTE_UP: u8 = 4;
/// `NEEDS_TO_RECHARGE`.
pub(super) const NEEDS_TO_RECHARGE: u8 = 5;
/// `USING_RAGE`.
pub(super) const USING_RAGE: u8 = 6;
/// `SEEDED`.
pub(super) const SEEDED: u8 = 7;
/// `wPlayerBattleStatus3`: `HAS_LIGHT_SCREEN_UP`, `HAS_REFLECT_UP`, `TRANSFORMED`.
const HAS_LIGHT_SCREEN_UP: u8 = 1;
/// `HAS_REFLECT_UP`.
const HAS_REFLECT_UP: u8 = 2;
/// `TRANSFORMED`.
const TRANSFORMED: u8 = 3;
/// `ANIMATIONTYPE_*` (`wAnimationType`).
const ANIM_SHAKE_SCREEN_VERTICALLY: u8 = 1;
/// `ANIMATIONTYPE_SHAKE_SCREEN_HORIZONTALLY_HEAVY`.
const ANIM_SHAKE_SCREEN_HORIZONTALLY_HEAVY: u8 = 2;
/// `ANIMATIONTYPE_BLINK_ENEMY_MON_SPRITE`.
const ANIM_BLINK_ENEMY_MON_SPRITE: u8 = 4;
/// `ANIMATIONTYPE_SHAKE_SCREEN_HORIZONTALLY_LIGHT`.
const ANIM_SHAKE_SCREEN_HORIZONTALLY_LIGHT: u8 = 5;
/// `MAX_NEUTRAL_DAMAGE − MIN_NEUTRAL_DAMAGE`.
const MAX_DAMAGE_SPAN: u32 = 997;
/// Najwyższy modyfikator statystyki (+6).
const MAX_STAT_MOD: u8 = 0x0D;
/// Adres `_Multiply` (`$0D:7D41`, pokered `3c81434`) — HL w `Bankswitch` przy `callfar _Multiply`.
const MULTIPLY_FAR_ADDRESS: u16 = 0x7D41;

/// Bit zmiennej.
pub(super) fn bit(gb: &Gb, address: u16, n: u8) -> bool {
    gb.r8(address) & (1 << n) != 0
}

/// Ustawia albo kasuje bit zmiennej.
pub(super) fn set_bit(gb: &mut Gb, address: u16, n: u8, on: bool) {
    let value = gb.r8(address);
    gb.w8(address, if on { value | 1 << n } else { value & !(1 << n) });
}

/// Czy tura należy do przeciwnika (`hWhoseTurn` ≠ 0).
pub(super) fn enemy_turn(gb: &Gb) -> bool {
    gb.r8(H_WHOSE_TURN) != 0
}

/// Adres danych ruchu strony, której jest tura (`wPlayerMoveNum` albo `wEnemyMoveNum`).
fn move_data(gb: &Gb) -> u16 {
    if enemy_turn(gb) {
        W_ENEMY_MOVE_NUM
    } else {
        W_PLAYER_MOVE_NUM
    }
}

/// Efekt ruchu strony, której jest tura.
fn move_effect(gb: &Gb) -> u8 {
    gb.r8(move_data(gb) + MOVE_EFFECT)
}

/// `IsInArray` na liście efektów.
fn in_list(list: &[u8], value: u8) -> bool {
    list.contains(&value)
}

/// Tekst `text_far label` (z `text_end`).
pub(super) async fn print_far(gb: &mut Gb, labels: &[&str]) -> GameResult {
    let src = far_text(gb, labels);
    print_text(gb, src).await
}

/// Kolejność ruchów: `true` = gracz pierwszy (`QUICK_ATTACK`, `COUNTER`, potem szybkość; przy równej — 50%).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `MainInBattleLoop` (`.noLinkBattle`, `.playerDidNotUseQuickAttack`, `.compareSpeed`,
/// `.speedEqual`: `cp 50 percent + 1`).
fn move_order(gb: &mut Gb, player_move: u8, enemy_move: u8) -> bool {
    if player_move == QUICK_ATTACK && enemy_move != QUICK_ATTACK {
        return true;
    }
    if enemy_move == QUICK_ATTACK && player_move != QUICK_ATTACK {
        return false;
    }
    if player_move == COUNTER && enemy_move != COUNTER {
        return false;
    }
    if enemy_move == COUNTER && player_move != COUNTER {
        return true;
    }
    let (player, enemy) = (gb.r16be(W_BATTLE_MON_SPEED), gb.r16be(W_ENEMY_MON_SPEED));
    if player == enemy {
        battle_random(gb) < 128
    } else {
        player > enemy
    }
}

/// Pętla tury: zapis HP, omdlenia, menu walki, wybór ruchu, kolejność i ruchy obu stron.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `MainInBattleLoop` (`.selectPlayerMove`, `.selectEnemyMove`, `.noLinkBattle`,
/// `.playerDidNotUseQuickAttack`, `.compareSpeed`, `.speedEqual`, `.enemyMovesFirst`, `.playerMovesFirst`,
/// `.AIActionUsedEnemyFirst`, `.AIActionUsedPlayerFirst`), `CheckNumAttacksLeft`.
///
/// W walce z trenerem przed ruchem przeciwnika `TrainerAI` (przedmiot albo zmiana Pokémona zużywa turę; ETAP R24).
///
/// # Uproszczenia
/// Walka przez kabel nie istnieje.
///
/// # Errors
/// Soft reset w tekstach i menu.
#[allow(clippy::too_many_lines)] // jedna pętla `MainInBattleLoop` z obiema kolejnościami ruchów, jak w asm
pub async fn main_in_battle_loop(gb: &mut Gb) -> GameResult {
    let mut after_turn = false;
    loop {
        read_player_mon_cur_hp_and_status(gb);
        if gb.r16be(W_BATTLE_MON_HP) == 0 {
            if handle_player_mon_fainted(gb).await? {
                after_turn = false;
                continue;
            }
            return Ok(());
        }
        if gb.r16be(W_ENEMY_MON_HP) == 0 {
            if handle_enemy_mon_fainted(gb).await? {
                after_turn = false;
                continue;
            }
            return Ok(());
        }
        if after_turn {
            // Po turze `DrawHUDsAndHPBars` i odczyt HP przekraczają klatkę: VBlank w `CopyData` z
            // `SaveScreenTilesToBuffer1` (D64).
            // ETAP R13: tylko kopia z `wTileMap` (HL w źródle) — VBlank w `CopyData` z `LoadScreenTilesFromBuffer1`
            // w `DisplayBattleMenu` (HL w `wTileMapBackup`) ma własne miejsce.
            crate::home::update_sprites::work_vblank_at_hl_in(gb, "CopyData", 0xC3A0..0xC509, true).await;
        }
        save_screen_tiles_to_buffer1(gb);
        gb.w8(W_FIRST_MONS_NOT_OUT_YET, 0);
        let mut select_player = false;
        if gb.r8(W_PLAYER_BATTLE_STATUS2) & (1 << NEEDS_TO_RECHARGE | 1 << USING_RAGE) == 0 {
            set_bit(gb, W_ENEMY_BATTLE_STATUS1, FLINCHED, false);
            set_bit(gb, W_PLAYER_BATTLE_STATUS1, FLINCHED, false);
            if gb.r8(W_PLAYER_BATTLE_STATUS1) & (1 << THRASHING_ABOUT | 1 << CHARGING_UP) == 0 {
                let vblank = if after_turn {
                    HudVblank::Labels
                } else {
                    HudVblank::Letter(2)
                };
                if display_battle_menu(gb, vblank).await? {
                    return Ok(());
                }
                if gb.r8(W_ESCAPED_FROM_BATTLE) != 0 {
                    return Ok(());
                }
                if gb.r8(W_BATTLE_MON_STATUS) & (1 << FRZ | SLP_MASK) != 0
                    || gb.r8(W_PLAYER_BATTLE_STATUS1) & (1 << STORING_ENERGY | 1 << USING_TRAPPING_MOVE) != 0
                {
                } else if bit(gb, W_ENEMY_BATTLE_STATUS1, USING_TRAPPING_MOVE) {
                    gb.w8(W_PLAYER_SELECTED_MOVE, CANNOT_MOVE);
                } else {
                    select_player = gb.r8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN) == 0;
                }
            }
        }
        if select_player {
            gb.w8(W_MOVE_MENU_TYPE, 0);
            gb.w8(W_ANIMATION_ID, 1);
            gb.w8(W_MENU_ITEM_TO_SWAP, 0);
            let chosen = move_selection_menu(gb).await?;
            load_screen_tiles_from_buffer1(gb);
            draw_huds_and_hp_bars_at(gb, HudVblank::Labels).await;
            if !chosen {
                continue;
            }
        }
        select_enemy_move(gb);
        let player_move = gb.r8(W_PLAYER_SELECTED_MOVE);
        let enemy_move = gb.r8(W_ENEMY_SELECTED_MOVE);
        let player_first = move_order(gb, player_move, enemy_move);
        if player_first {
            if !execute_player_move(gb).await? {
                if gb.r8(W_ESCAPED_FROM_BATTLE) != 0 {
                    return Ok(());
                }
                if handle_enemy_mon_fainted(gb).await? {
                    after_turn = false;
                    continue;
                }
                return Ok(());
            }
            if gb.r8(W_ESCAPED_FROM_BATTLE) != 0 {
                return Ok(());
            }
            if !super::status::handle_poison_burn_leech_seed(gb).await? {
                if handle_player_mon_fainted(gb).await? {
                    after_turn = false;
                    continue;
                }
                return Ok(());
            }
            draw_huds_and_hp_bars_at(gb, HudVblank::None).await;
            gb.w8(H_WHOSE_TURN, 1);
            if crate::engine::battle::trainer_ai::trainer_ai(gb).await? {
                // .AIActionUsedPlayerFirst
            } else if !execute_enemy_move(gb).await? {
                if gb.r8(W_ESCAPED_FROM_BATTLE) != 0 {
                    return Ok(());
                }
                if handle_player_mon_fainted(gb).await? {
                    after_turn = false;
                    continue;
                }
                return Ok(());
            }
            if gb.r8(W_ESCAPED_FROM_BATTLE) != 0 {
                return Ok(());
            }
            if !super::status::handle_poison_burn_leech_seed(gb).await? {
                if handle_enemy_mon_fainted(gb).await? {
                    after_turn = false;
                    continue;
                }
                return Ok(());
            }
        } else {
            gb.w8(H_WHOSE_TURN, 1);
            if crate::engine::battle::trainer_ai::trainer_ai(gb).await? {
                // .AIActionUsedEnemyFirst
            } else if !execute_enemy_move(gb).await? {
                if gb.r8(W_ESCAPED_FROM_BATTLE) != 0 {
                    return Ok(());
                }
                if handle_player_mon_fainted(gb).await? {
                    after_turn = false;
                    continue;
                }
                return Ok(());
            }
            if gb.r8(W_ESCAPED_FROM_BATTLE) != 0 {
                return Ok(());
            }
            if !super::status::handle_poison_burn_leech_seed(gb).await? {
                if handle_enemy_mon_fainted(gb).await? {
                    after_turn = false;
                    continue;
                }
                return Ok(());
            }
            draw_huds_and_hp_bars(gb).await;
            if !execute_player_move(gb).await? {
                if gb.r8(W_ESCAPED_FROM_BATTLE) != 0 {
                    return Ok(());
                }
                if handle_enemy_mon_fainted(gb).await? {
                    after_turn = false;
                    continue;
                }
                return Ok(());
            }
            if gb.r8(W_ESCAPED_FROM_BATTLE) != 0 {
                return Ok(());
            }
            if !super::status::handle_poison_burn_leech_seed(gb).await? {
                if handle_player_mon_fainted(gb).await? {
                    after_turn = false;
                    continue;
                }
                return Ok(());
            }
        }
        draw_huds_and_hp_bars_at(gb, HudVblank::HpLengths).await;
        check_num_attacks_left(gb);
        after_turn = true;
    }
}

/// `CheckNumAttacksLeft`: koniec ruchu wiążącego (Wrap), gdy licznik doszedł do zera.
fn check_num_attacks_left(gb: &mut Gb) {
    use crate::ram::{W_ENEMY_NUM_ATTACKS_LEFT, W_PLAYER_NUM_ATTACKS_LEFT};
    if gb.r8(W_PLAYER_NUM_ATTACKS_LEFT) == 0 {
        set_bit(gb, W_PLAYER_BATTLE_STATUS1, USING_TRAPPING_MOVE, false);
    }
    if gb.r8(W_ENEMY_NUM_ATTACKS_LEFT) == 0 {
        set_bit(gb, W_ENEMY_BATTLE_STATUS1, USING_TRAPPING_MOVE, false);
    }
}

/// Menu ruchów w walce; `true` = wybrany ruch (`wPlayerSelectedMove`), `false` = B (powrót do menu walki). Przy
/// `wMoveMenuType` = 1 (MIMIC, ETAP R14) — menu ruchów przeciwnika z „WHICH TECHNIQUE?”, bez B i SELECT; wynik
/// w `wCurrentMenuItem` (numer pozycji od 0), zawsze `true`.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `MoveSelectionMenu` (`.regularmenu`, `.mimicmenu`, `.loadmoves`, `.writemoves`,
/// `.menuset`, `.selectedmoveknown`, `.matchedkeyspicked`, `.movelistindex1`), `SelectMenuItem` (`.battleselect`,
/// `.select`, `.notB`, `.moveselected`, `.noPP`, `.disabled`), `WhichTechniqueString`, `SelectMenuItem_CursorUp`,
/// `SelectMenuItem_CursorDown`, `AnyMoveToSelect`; `engine/battle/misc.asm` → `FormatMovesString`.
///
/// Przy `wMoveMenuType` = 2 (`.relearnmenu`, PP UP i ETHER z torby — ETAP R39) — ruchy Pokémona `wWhichPokemon`
/// z drużyny w ramce (4, 7), A albo B; `false` = B, wybór w `wCurrentMenuItem` i `wPlayerMoveListIndex`.
///
/// # Errors
/// Soft reset w menu i tekstach.
#[allow(clippy::too_many_lines)] // `MoveSelectionMenu` i `SelectMenuItem` z asm: trzy rodzaje menu (ETAP R39)
pub(crate) async fn move_selection_menu(gb: &mut Gb) -> GameResult<bool> {
    let mimic = gb.r8(W_MOVE_MENU_TYPE) == 1;
    let relearn = gb.r8(W_MOVE_MENU_TYPE) == 2;
    'menu: loop {
        if relearn {
            let which = u16::from(gb.wram.which_pokemon);
            gb.copy_mem(crate::ram::W_PARTY_MON1_MOVES + which * 44, W_MOVES, 4);
            format_moves_string(gb).await;
            text_box_border(gb, coord(4, 7), 4, 14);
            gb.hram.ui_layout_flags |= 1 << crate::hw::BIT_SINGLE_SPACED_LINES;
            place_string(gb, Src::Ram(W_MOVES_STRING), coord(6, 8)).await?;
            gb.hram.ui_layout_flags &= !(1 << crate::hw::BIT_SINGLE_SPACED_LINES);
            gb.wram.top_menu_item_y = 7;
            gb.wram.top_menu_item_x = 5;
            gb.wram.current_menu_item = 1;
            gb.wram.max_menu_item = gb.r8(W_NUM_MOVES_MINUS_ONE).wrapping_add(2);
            gb.wram.menu_watched_keys = PAD_UP | PAD_DOWN | PAD_A | PAD_B;
            gb.wram.last_menu_item = gb.r8(W_PLAYER_MOVE_LIST_INDEX).wrapping_add(1);
        } else if mimic {
            gb.copy_mem(W_ENEMY_MON_MOVES, W_MOVES, 4);
            format_moves_string(gb).await;
            text_box_border(gb, coord(0, 7), 4, 14);
            gb.hram.ui_layout_flags |= 1 << crate::hw::BIT_SINGLE_SPACED_LINES;
            place_string(gb, Src::Ram(W_MOVES_STRING), coord(2, 8)).await?;
            gb.hram.ui_layout_flags &= !(1 << crate::hw::BIT_SINGLE_SPACED_LINES);
            gb.wram.top_menu_item_y = 7;
            gb.wram.top_menu_item_x = 1;
            gb.wram.current_menu_item = 1;
            gb.wram.max_menu_item = gb.r8(W_NUM_MOVES_MINUS_ONE).wrapping_add(2);
            gb.wram.menu_watched_keys = PAD_UP | PAD_DOWN | PAD_A;
            gb.wram.last_menu_item = 1;
        } else {
            if !any_move_to_select(gb).await? {
                return Ok(true);
            }
            gb.copy_mem(W_BATTLE_MON_MOVES, W_MOVES, 4);
            format_moves_string(gb).await;
            text_box_border(gb, coord(4, 12), 4, 14);
            poke(gb, coord(4, 12), 0x7A); // '─'
            poke(gb, coord(10, 12), 0x7E); // '┘'
            // `ei` po ramce: VBlank zablokowany przez `di` wypada tutaj (wyrocznia `# pc`; ETAP R11; w grze bez).
            vblank_if_oracle_is(gb, &["MoveSelectionMenu", "MoveSelectionMenu.regularmenu"]).await;
            gb.hram.ui_layout_flags |= 1 << crate::hw::BIT_SINGLE_SPACED_LINES;
            place_string(gb, Src::Ram(W_MOVES_STRING), coord(6, 13)).await?;
            gb.hram.ui_layout_flags &= !(1 << crate::hw::BIT_SINGLE_SPACED_LINES);
            gb.wram.top_menu_item_y = 0x0C;
            gb.wram.top_menu_item_x = 5;
            let index = gb.r8(W_PLAYER_MOVE_LIST_INDEX).wrapping_add(1);
            gb.wram.current_menu_item = index;
            gb.wram.max_menu_item = gb.r8(W_NUM_MOVES_MINUS_ONE).wrapping_add(2);
            vblank_if_oracle_is(gb, &["MoveSelectionMenu.selectedmoveknown"]).await;
            gb.wram.menu_watched_keys = !(PAD_LEFT | PAD_RIGHT | PAD_START);
            gb.wram.last_menu_item = index;
        }
        // SelectMenuItem
        let mut first = true;
        let keys = loop {
            if relearn {
            } else if mimic {
                place_string(gb, encoded(gb, "WHICH TECHNIQUE?"), coord(1, 14)).await?;
            } else {
                print_menu_item(gb, first).await?;
                first = false;
                if let swap @ 1.. = gb.r8(W_MENU_ITEM_TO_SWAP) {
                    poke(gb, coord(5, 13).wrapping_add(u16::from(swap - 1) * 20), 0xEC); // '▷'
                }
            }
            gb.hram.ui_layout_flags |= 1 << crate::hw::BIT_DOUBLE_SPACED_MENU;
            let keys = handle_menu_input(gb).await?;
            gb.hram.ui_layout_flags &= !(1 << crate::hw::BIT_DOUBLE_SPACED_MENU);
            let last = gb.r8(W_NUM_MOVES_MINUS_ONE).wrapping_add(1);
            if keys & PAD_UP != 0 {
                if gb.wram.current_menu_item == 0 {
                    erase_menu_cursor(gb);
                    gb.wram.current_menu_item = last;
                }
                continue;
            }
            if keys & PAD_DOWN != 0 {
                if gb.wram.current_menu_item == last.wrapping_add(1) {
                    erase_menu_cursor(gb);
                    gb.wram.current_menu_item = 1;
                }
                continue;
            }
            if keys & PAD_SELECT != 0 {
                swap_moves_in_menu(gb);
                continue 'menu;
            }
            break keys;
        };
        gb.w8(W_MENU_ITEM_TO_SWAP, 0);
        let item = gb.wram.current_menu_item.wrapping_sub(1);
        gb.wram.current_menu_item = item;
        if mimic {
            return Ok(true);
        }
        gb.w8(W_PLAYER_MOVE_LIST_INDEX, item);
        if keys & PAD_B != 0 {
            return Ok(false);
        }
        if relearn {
            return Ok(true);
        }
        let pp = gb.r8(W_BATTLE_MON_PP + u16::from(item)) & PP_MASK;
        if pp == 0 {
            print_far(gb, &["_MoveNoPPText"]).await?;
            load_screen_tiles_from_buffer1(gb);
            continue;
        }
        let disabled = (gb.r8(W_PLAYER_DISABLED_MOVE) >> 4).wrapping_sub(1);
        if disabled == item {
            print_far(gb, &["_MoveDisabledText"]).await?;
            load_screen_tiles_from_buffer1(gb);
            continue;
        }
        let selected = gb.r8(W_BATTLE_MON_MOVES + u16::from(item));
        gb.w8(W_PLAYER_SELECTED_MOVE, selected);
        return Ok(true);
    }
}

/// SELECT w menu ruchów: pierwszy raz zaznacza ruch (`wMenuItemToSwap`), drugi zamienia oba ruchy i ich PP w walce
/// i w drużynie (z poprawką numeru zablokowanego ruchu); potem menu rysuje się od nowa.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `SwapMovesInMenu` (`.next`, `.swapMovesInPartyMon`, `.swapBytes`,
/// `.noMenuItemSelected`).
///
/// # Zgodność ze sprzętem
/// Kursor po zamianie wraca na `wPlayerMoveListIndex` (ostatnio użyty ruch), nie na zamieniony — jak w oryginale.
fn swap_moves_in_menu(gb: &mut Gb) {
    let swap = gb.r8(W_MENU_ITEM_TO_SWAP);
    let current = gb.wram.current_menu_item;
    if swap == 0 {
        gb.w8(W_MENU_ITEM_TO_SWAP, current);
        return;
    }
    let swap_bytes = |gb: &mut Gb, base: u16| {
        let a = base.wrapping_add(u16::from(swap.wrapping_sub(1)));
        let b = base.wrapping_add(u16::from(current.wrapping_sub(1)));
        let (x, y) = (gb.r8(a), gb.r8(b));
        gb.w8(b, x);
        gb.w8(a, y);
    };
    swap_bytes(gb, W_BATTLE_MON_MOVES);
    swap_bytes(gb, W_BATTLE_MON_PP);
    let disabled = gb.r8(W_PLAYER_DISABLED_MOVE);
    let slot = disabled >> 4;
    if current == slot {
        gb.w8(W_PLAYER_DISABLED_MOVE, (swap << 4).wrapping_add(disabled & 0x0F));
    } else if swap == slot {
        gb.w8(
            W_PLAYER_DISABLED_MOVE,
            (current << 4).wrapping_add(disabled & 0x0F),
        );
    }
    let party = crate::ram::W_PARTY_MON1_MOVES.wrapping_add(u16::from(gb.r8(W_PLAYER_MON_NUMBER)) * 44);
    swap_bytes(gb, party);
    swap_bytes(
        gb,
        party.wrapping_add(W_PARTY_MON1_PP - crate::ram::W_PARTY_MON1_MOVES),
    );
    gb.w8(W_MENU_ITEM_TO_SWAP, 0);
}

/// `AnyMoveToSelect`: `false` (z tekstem i 60 klatkami) i STRUGGLE, gdy żaden ruch nie ma PP albo jest zablokowany.
async fn any_move_to_select(gb: &mut Gb) -> GameResult<bool> {
    gb.w8(W_PLAYER_SELECTED_MOVE, STRUGGLE);
    let disabled = gb.r8(W_PLAYER_DISABLED_MOVE);
    let mut any = 0_u8;
    for i in 0..4_u8 {
        if disabled != 0 && i.wrapping_add(1) == disabled >> 4 {
            continue;
        }
        any |= gb.r8(W_BATTLE_MON_PP + u16::from(i));
    }
    let left = if disabled == 0 { any & PP_MASK } else { any };
    if left != 0 {
        return Ok(true);
    }
    print_far(gb, &["_NoMovesLeftText"]).await?;
    delay_frames(gb, 60).await;
    Ok(false)
}

/// VBlank w długiej pracy, gdy wyrocznia `# pc` bieżącej klatki wskazuje dokładnie jedną z etykiet `labels` (bez
/// dopasowania etykiet lokalnych po prefiksie; tylko w testach). ETAP R17: w `MoveSelectionMenu` miejsce po ramce
/// (`.regularmenu`, `ei`) i po zapisie `wMaxMenuItem` (`.selectedmoveknown +26`) mają różne etykiety.
async fn vblank_if_oracle_is(gb: &mut Gb, labels: &[&str]) {
    if crate::home::update_sprites::oracle(gb).is_some_and(|(name, _, _)| labels.contains(&name)) {
        work_vblank(gb, false).await;
    }
}

/// `FormatMovesString`: nazwy ruchów z `wMoves` (przez `GetName`) rozdzielone `<NEXT>`, puste — `-`;
/// `wNumMovesMinusOne`.
///
/// # Zgodność ze sprzętem
/// `GetName` szuka nazwy liniowo od początku listy — przy dalekich ruchach budowa trwa ponad klatkę: VBlank w
/// skanie nazwy ruchu, który wskazuje wyrocznia (`# pc K: GetName… $HL $BC`, B = numer ruchu; ETAP R11); w grze bez
/// VBlank.
pub(crate) async fn format_moves_string(gb: &mut Gb) {
    let mut pos: u16 = 0;
    let mut count = 0_u8;
    for i in 0..4_u16 {
        let id = gb.r8(W_MOVES + i);
        if id == 0 {
            break;
        }
        get_move_name_vblank(gb, id, Some(count)).await;
        for j in 0..20_u16 {
            let byte = gb.r8(W_NAME_BUFFER + j);
            if byte == crate::hw::ch::TERMINATOR {
                break;
            }
            if copy_name_loop_vblank(gb, pos) {
                work_vblank(gb, false).await;
            }
            gb.w8(W_MOVES_STRING + pos, byte);
            pos += 1;
        }
        gb.w8(W_NUM_MOVES_MINUS_ONE, count);
        count += 1;
        gb.w8(W_MOVES_STRING + pos, crate::hw::ch::NEXT);
        pos += 1;
    }
    if count < 4 {
        let dash = gb
            .data
            .text
            .encode("-")
            .and_then(|b| b.first().copied())
            .unwrap_or(0xE3);
        loop {
            gb.w8(W_MOVES_STRING + pos, dash);
            pos += 1;
            count += 1;
            if count == 4 {
                break;
            }
            gb.w8(W_MOVES_STRING + pos, crate::hw::ch::NEXT);
            pos += 1;
        }
    }
    // ETAP R36: VBlank bywa tuż przed końcem napisu (wyrocznia `# pc`; w grze bez).
    work_vblank_at(gb, "FormatMovesString.done", false).await;
    gb.w8(W_MOVES_STRING + pos, crate::hw::ch::TERMINATOR);
}

/// Czy w testach VBlank wypada w `FormatMovesString.copyNameLoop` przed zapisem bajtu `pos` napisu (ETAP R12): DE =
/// miejsce zapisu (`+6` — po `ld [de], a`, przed `inc de`: bajt już zapisany); w grze — nie.
fn copy_name_loop_vblank(gb: &Gb, pos: u16) -> bool {
    crate::home::update_sprites::oracle(gb).is_some_and(|(label, _, regs)| {
        label == "FormatMovesString.copyNameLoop"
            && regs.is_some_and(|(_, de, offset)| {
                de.wrapping_sub(W_MOVES_STRING)
                    .wrapping_add(u16::from(offset == 6))
                    == pos
            })
    })
}

/// `GetName` dla listy `MoveNames`: `wNameListIndex`, `wNameListType`, `wPredefBank`, `wNamedObjectIndex`
/// i 20 bajtów listy od nazwy ruchu `id` (z kolejnymi nazwami) do `wNameBuffer`.
///
/// # Źródło asm
/// `home/names2.asm` → `GetName` (`.otherEntries`, `.nextName`, `CopyData` `NAME_BUFFER_LENGTH`, `.gotPtr`).
pub(crate) fn get_move_name(gb: &mut Gb, id: u8) {
    get_move_name_start(gb, id);
    get_move_name_copy(gb, id);
}

/// Początek [`get_move_name`]: zmienne listy nazw i `wNamedObjectIndex` (przed przeszukaniem listy).
fn get_move_name_start(gb: &mut Gb, id: u8) {
    gb.w8(W_NAME_LIST_INDEX, id);
    gb.w8(W_PREDEF_BANK, gb.data.battle.move_names_bank);
    gb.w8(W_NAME_LIST_TYPE, 2); // MOVE_NAME
    gb.w8(W_MOVE_TYPE, id); // wNamedObjectIndex
}

/// [`get_move_name`] z `FormatMovesString` z możliwym VBlank (tylko w testach, z wyroczni `# pc`): na wejściu
/// `GetName` (przed `wNamedObjectIndex`; B = licznik ruchów `count`) albo w przeszukiwaniu listy (`GetName.…`;
/// B = numer ruchu `id`; z `GetCurrentMove` — `count` = `None`, tylko przeszukiwanie). Trace bez BC — pierwsze
/// wywołanie w klatce.
pub(crate) async fn get_move_name_vblank(gb: &mut Gb, id: u8, count: Option<u8>) {
    let at = |gb: &Gb, local: bool, b: u8| {
        crate::home::update_sprites::oracle(gb).is_some_and(|(label, _, regs)| {
            // ETAP R17: także tuż przed `call GetName` (`FormatMovesString.printMoveNameLoop`, B = licznik ruchów).
            let name_ok = if local {
                label.starts_with("GetName.")
            } else {
                label == "GetName" || label == "FormatMovesString.printMoveNameLoop"
            };
            name_ok && regs.is_none_or(|(bc, _, _)| bc.to_be_bytes()[0] == b)
        })
    };
    gb.w8(W_NAME_LIST_INDEX, id);
    gb.w8(W_PREDEF_BANK, gb.data.battle.move_names_bank);
    gb.w8(W_NAME_LIST_TYPE, 2); // MOVE_NAME
    if let Some(count) = count
        && at(gb, false, count)
    {
        work_vblank(gb, false).await;
    }
    gb.w8(W_MOVE_TYPE, id); // wNamedObjectIndex
    // ETAP R15: także `.otherEntries` przed przeszukaniem listy (B jeszcze sprzed `GetName`: licznik ruchów albo 0
    // po `CopyData` w `GetCurrentMove`).
    let other_entries = crate::home::update_sprites::oracle(gb).is_some_and(|(label, _, regs)| {
        label == "GetName.otherEntries"
            && regs.is_none_or(|(bc, _, _)| bc.to_be_bytes()[0] == count.unwrap_or(0))
    });
    if other_entries || at(gb, true, id) {
        work_vblank(gb, false).await;
    }
    get_move_name_copy_split(gb, id).await;
    // ETAP R12: VBlank także po kopii (`GetName.gotPtr`, BC = 0 po `CopyData`), przed `CopyToStringBuffer`.
    work_vblank_at(gb, "GetName.gotPtr", false).await;
}

/// Koniec [`get_move_name`]: nazwa (z kolejnymi) do `wNameBuffer`, `wUnusedNamePointer`.
fn get_move_name_copy(gb: &mut Gb, id: u8) {
    let bytes = move_name_bytes(gb, id);
    gb.copy_bytes_to(W_NAME_BUFFER, &bytes);
    let [lo, hi] = (W_NAME_BUFFER + 20).to_le_bytes();
    gb.w8(W_UNUSED_NAME_POINTER, lo);
    gb.w8(W_UNUSED_NAME_POINTER + 1, hi);
}

/// Adres listy `MoveNames` w ROM-ie (`$2C:4000`, `pokered.sym`) — do rozpoznania kopii nazwy w wyroczni `# pc`.
const MOVE_NAMES_ADDRESS: u16 = 0x4000;

/// Adres tabeli `Moves` w ROM-ie (`$0E:4000`, `pokered.sym`) — do rozpoznania kopii danych ruchu w wyroczni `# pc`
/// (ETAP R15).
const MOVES_ADDRESS: u16 = 0x4000;

/// Adres nazwy ruchu `id` w `MoveNames` (nazwy po kolei, każda z `@`).
fn move_name_address(gb: &Gb, id: u8) -> u16 {
    let before = gb
        .data
        .battle
        .move_names
        .iter()
        .take(usize::from(id.wrapping_sub(1)))
        .map(|name| gb.data.text.encode(name).map_or(0, |b| b.len()) + 1)
        .sum::<usize>();
    MOVE_NAMES_ADDRESS.wrapping_add(u16::try_from(before).unwrap_or(0))
}

/// [`get_move_name_copy`] z możliwym VBlank w `CopyData` (wyrocznia `# pc` z DE; ETAP R11; od R12 także HL =
/// źródło w `MoveNames`, bo w jednej klatce bywa kilka kopii).
async fn get_move_name_copy_split(gb: &mut Gb, id: u8) {
    let bytes = move_name_bytes(gb, id);
    let src = move_name_address(gb, id);
    crate::home::update_sprites::copy_data_split_from(gb, Some(src), W_NAME_BUFFER, &bytes).await;
    let [lo, hi] = (W_NAME_BUFFER + 20).to_le_bytes();
    gb.w8(W_UNUSED_NAME_POINTER, lo);
    gb.w8(W_UNUSED_NAME_POINTER + 1, hi);
}

/// 20 bajtów listy `MoveNames` od nazwy ruchu `id` (z kolejnymi nazwami, jak `CopyData` `NAME_BUFFER_LENGTH`).
fn move_name_bytes(gb: &Gb, id: u8) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(20);
    let mut index = id.wrapping_sub(1);
    while bytes.len() < 20 {
        let Some(name) = gb.data.battle.move_names.get(usize::from(index)) else {
            bytes.push(crate::hw::ch::TERMINATOR);
            continue;
        };
        bytes.extend(gb.data.text.encode(name).unwrap_or_default());
        bytes.push(crate::hw::ch::TERMINATOR);
        index = index.wrapping_add(1);
    }
    bytes.truncate(20);
    bytes
}

/// Ramka TYPE/PP wskazanego ruchu (`wPlayerSelectedMove` też ustawiany); `first` — pierwsze rysowanie po zbudowaniu
/// menu (VBlank w grze w `GetMaxPP`).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `PrintMenuItem` (`.notDisabled`, `.moveDisabled`); `engine/items/item_effects.asm` →
/// `GetMaxPP`, `AddBonusPP`; `engine/battle/print_type.asm` → `PrintMoveType`.
///
/// # Zgodność ze sprzętem
/// Po wybraniu FIGHT praca od odczytu przycisków do `GetMaxPP` trwa prawie klatkę — VBlank wypada w `AddBonusPP`
/// (`work_vblank`, D64).
async fn print_menu_item(gb: &mut Gb, first: bool) -> GameResult {
    gb.hram.auto_bg_transfer_enabled = 0;
    crate::home::text::text_box_border_oracle(gb, coord(0, 8), 3, 9).await;
    let disabled = gb.r8(W_PLAYER_DISABLED_MOVE);
    if disabled != 0 && disabled >> 4 == gb.wram.current_menu_item {
        place_string(gb, encoded(gb, "disabled!"), coord(1, 10)).await?;
    } else {
        gb.wram.current_menu_item = gb.wram.current_menu_item.wrapping_sub(1);
        let item = gb.wram.current_menu_item;
        gb.w8(H_WHOSE_TURN, 0);
        let selected = gb.r8(W_BATTLE_MON_MOVES + u16::from(item));
        gb.w8(W_PLAYER_SELECTED_MOVE, selected);
        let number = gb.r8(W_PLAYER_MON_NUMBER);
        gb.w8(W_WHICH_POKEMON, number);
        gb.w8(W_MON_DATA_LOCATION, 4); // BATTLE_MON_DATA
        let pp = gb.r8(W_BATTLE_MON_PP + u16::from(item));
        get_max_pp(gb, selected, pp, first).await;
        gb.wram.current_menu_item = item.wrapping_add(1);
        gb.w8(W_BATTLE_MENU_CURRENT_PP, pp & PP_MASK);
        place_string(gb, encoded(gb, "TYPE"), coord(1, 9)).await?;
        let slash = gb
            .data
            .text
            .encode("/")
            .and_then(|b| b.first().copied())
            .unwrap_or(0xF3);
        poke(gb, coord(7, 11), slash);
        poke(gb, coord(5, 9), slash);
        // ETAP R11: VBlank na wejściu `PrintNumber` (wyrocznia `# pc` z HL = pole liczby; w grze bez).
        crate::home::update_sprites::work_vblank_at_hl(gb, "PrintNumber", coord(5, 11), false).await;
        print_number(gb, coord(5, 11), u32::from(pp & PP_MASK), 2, 0);
        let max = gb.r8(W_MAX_PP);
        crate::home::update_sprites::work_vblank_at_hl(gb, "PrintNumber", coord(8, 11), false).await;
        print_number(gb, coord(8, 11), u32::from(max), 2, 0);
        get_current_move(gb).await;
        // ETAP R11: `predef PrintMoveType` — VBlank w mechanizmie `Predef` (wyrocznia `# pc`; w grze bez).
        for label in ["Predef", "GetPredefPointer", "GetPredefRegisters"] {
            work_vblank_at(gb, label, false).await;
        }
        let move_type = gb.r8(W_PLAYER_MOVE_NUM + MOVE_TYPE);
        let name = gb
            .data
            .battle
            .type_names
            .get(usize::from(move_type))
            .cloned()
            .unwrap_or_default();
        place_string(gb, encoded(gb, &name), coord(2, 10)).await?;
    }
    gb.hram.auto_bg_transfer_enabled = 1;
    delay3(gb).await;
    Ok(())
}

/// Napis w znakach gry z `@`.
fn encoded(gb: &Gb, text: &str) -> Src {
    let mut bytes = gb.data.text.encode(text).unwrap_or_default();
    bytes.push(crate::hw::ch::TERMINATOR);
    Src::Bytes(std::rc::Rc::from(bytes), 0)
}

/// Maks. PP ruchu `id` przy bieżącym bajcie PP `pp` do `wMaxPP` (bonus PP Up = ⌊PP / 5⌋, najwyżej 7, za każde
/// użycie).
///
/// # Źródło asm
/// `engine/items/item_effects.asm` → `GetMaxPP`, `AddBonusPP`; `home/copy.asm` → `FarCopyData` (`wBuffer` =
/// `BANK(Moves)`, dane ruchu do `wMoveData`).
pub(crate) async fn get_max_pp(gb: &mut Gb, id: u8, pp: u8, vblank: bool) {
    let data = gb
        .data
        .pokemon
        .moves
        .get(usize::from(id.wrapping_sub(1)))
        .copied()
        .unwrap_or_default();
    // ETAP R17: VBlank bywa na wejściu (`GetMaxPP.sourceWithOneMon`; wyrocznia `# pc`; w grze bez).
    crate::home::update_sprites::work_vblank_at(gb, "GetMaxPP", false).await;
    add_n_times_vblank(gb, None).await;
    gb.wram.naming_screen_name_length = gb.data.pokemon.moves_bank; // wBuffer
    gb.copy_bytes_to(W_NAME_BUFFER, &data); // wMoveData
    let base = data[5];
    gb.w8(W_NAME_BUFFER + 6, (pp & 0xC0) | base); // wPPUpCountAndMaxPP
    gb.w8(W_MAX_PP, 0); // wUsingPPUp (ten sam bajt)
    // ETAP R38: kilka ruchów w jednej klatce (ekran statusu) — ruch rozstrzyga `wCurrentMenuItem` z trace'u.
    let this_move = |gb: &Gb| {
        crate::home::update_sprites::expected_column(gb, "wCurrentMenuItem")
            .is_none_or(|want| want == u32::from(gb.wram.current_menu_item))
    };
    if this_move(gb) {
        crate::home::update_sprites::work_vblank_at(gb, "_Divide", vblank).await;
    }
    // ETAP R11: VBlank bywa też w pętli `AddBonusPP` (wyrocznia `# pc`; w grze bez).
    if this_move(gb) {
        crate::home::update_sprites::work_vblank_at(gb, "AddBonusPP", false).await;
    }
    let ups = pp >> 6;
    let bonus = (base / 5).min(7);
    let mut value = (pp & 0xC0) | base;
    for _ in 0..ups {
        value = value.wrapping_add(bonus);
    }
    gb.w8(W_NAME_BUFFER + 6, value);
    gb.w8(W_MAX_PP, value & PP_MASK);
}

/// VBlank w `AddNTimes` (adres danych ruchu: `Moves` + 6 × (numer − 1), dla dalekich ruchów długa pętla) — tylko
/// w testach, z wyroczni `# pc` (ETAP R11). `GetCurrentMove` ma w DE adres docelowy (`de` = `Some`), `GetMaxPP` —
/// inny; trace bez rejestrów — pierwsze wywołanie w klatce.
pub(super) async fn add_n_times_vblank(gb: &mut Gb, de: Option<u16>) {
    let hit = crate::home::update_sprites::oracle(gb).is_some_and(|(label, _, regs)| {
        let name_ok = label == "AddNTimes" || label.starts_with("AddNTimes.");
        let de_ok = regs.is_none_or(|(_, reg, _)| match de {
            Some(de) => reg == de,
            None => reg != W_PLAYER_MOVE_NUM && reg != W_ENEMY_MOVE_NUM,
        });
        name_ok && de_ok
    });
    if hit {
        work_vblank(gb, false).await;
    }
}

/// Dane bieżącego ruchu strony `hWhoseTurn` do `wPlayerMoveNum`/`wEnemyMoveNum` i jego nazwa do `wNameBuffer`
/// i `wStringBuffer`.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `GetCurrentMove`; `home/names2.asm` → `GetName`; `home/copy.asm` → `FarCopyData`;
/// `CopyToStringBuffer`.
///
/// # Zgodność ze sprzętem
/// VBlank w przeszukiwaniu listy nazw w testach z wyroczni `# pc` (ETAP R11; w grze bez).
///
/// # Uproszczenia
/// `TestBattle` nie istnieje w wersji detalicznej.
pub async fn get_current_move(gb: &mut Gb) {
    // ETAP R12: VBlank bywa na początku (`.player`, przed `.selected`; wyrocznia `# pc`; w grze bez).
    work_vblank_at(gb, "GetCurrentMove.player", false).await;
    let (dest, id) = if enemy_turn(gb) {
        (W_ENEMY_MOVE_NUM, gb.r8(W_ENEMY_SELECTED_MOVE))
    } else {
        (W_PLAYER_MOVE_NUM, gb.r8(W_PLAYER_SELECTED_MOVE))
    };
    gb.w8(W_NAME_LIST_INDEX, id); // `.selected`: wNameListIndex (wNamedObjectIndex ustawia dopiero GetName)
    let data = gb
        .data
        .pokemon
        .moves
        .get(usize::from(id.wrapping_sub(1)))
        .copied()
        .unwrap_or_default();
    add_n_times_vblank(gb, Some(dest)).await;
    gb.wram.naming_screen_name_length = gb.data.pokemon.moves_bank; // wBuffer
    let source = MOVES_ADDRESS.wrapping_add(u16::from(id.wrapping_sub(1)).wrapping_mul(6));
    for (i, byte) in (0_u16..).zip(data) {
        gb.w8(dest + i, byte);
        // ETAP R15: VBlank bywa w `CopyData` z `FarCopyData` po zapisie bajtu (`+2`, HL = źródło + i + 1;
        // wyrocznia `# pc`; w grze bez).
        work_vblank_at_hl(gb, "CopyData", source.wrapping_add(i + 1), false).await;
    }
    // ETAP R12: VBlank bywa po `FarCopyData`, przed `GetName` (wyrocznia `# pc`; w grze bez).
    work_vblank_at(gb, "GetCurrentMove.selected", false).await;
    get_move_name_vblank(gb, id, None).await;
    copy_to_string_buffer_vblank(gb).await;
}

/// `CopyToStringBuffer` z `wNameBuffer` (do `@` włącznie) z możliwym VBlank: na wejściu i w `CopyString` przed
/// bajtem pod HL (wyrocznie `# pc`, ETAP R12; w grze bez).
pub(crate) async fn copy_to_string_buffer_vblank(gb: &mut Gb) {
    work_vblank_at(gb, "CopyToStringBuffer", false).await;
    for i in 0..20_u16 {
        work_vblank_at_hl(gb, "CopyString", W_STRING_BUFFER + i, false).await;
        let byte = gb.r8(W_NAME_BUFFER + i);
        gb.w8(W_STRING_BUFFER + i, byte);
        if byte == crate::hw::ch::TERMINATOR {
            break;
        }
    }
}

/// `SelectEnemyMove`: losowy ruch z 4 slotów (25% każdy), z pominięciem pustych i zablokowanych; trener losuje
/// z zestawu `AIEnemyTrainerChooseMoves` (ETAP R24).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `SelectEnemyMove` (`.noLinkBattle`, `.canSelectMove`, `.atLeastTwoMovesAvailable`,
/// `.chooseRandomMove`, `.moveChosen`).
///
/// # Uproszczenia
/// Walka przez kabel nie istnieje.
fn select_enemy_move(gb: &mut Gb) {
    if gb.r8(W_ENEMY_BATTLE_STATUS2) & (1 << NEEDS_TO_RECHARGE | 1 << USING_RAGE) != 0
        || gb.r8(W_ENEMY_BATTLE_STATUS1) & (1 << CHARGING_UP | 1 << THRASHING_ABOUT) != 0
        || gb.r8(W_ENEMY_MON_STATUS) & (1 << FRZ | SLP_MASK) != 0
        || gb.r8(W_ENEMY_BATTLE_STATUS1) & (1 << USING_TRAPPING_MOVE | 1 << STORING_ENERGY) != 0
    {
        return;
    }
    if bit(gb, W_PLAYER_BATTLE_STATUS1, USING_TRAPPING_MOVE) {
        gb.w8(W_ENEMY_SELECTED_MOVE, CANNOT_MOVE);
        return;
    }
    if gb.r8(W_ENEMY_MON_MOVES + 1) == 0 && gb.r8(W_ENEMY_DISABLED_MOVE) != 0 {
        gb.w8(W_ENEMY_SELECTED_MOVE, STRUGGLE);
        return;
    }
    let moves = if gb.r8(W_IS_IN_BATTLE) == 1 {
        W_ENEMY_MON_MOVES
    } else {
        crate::engine::battle::trainer_ai::ai_enemy_trainer_choose_moves(gb)
    };
    loop {
        let r = battle_random(gb);
        let b: u8 = if r < 63 {
            1
        } else if r < 127 {
            2
        } else if r < 190 {
            3
        } else {
            4
        };
        gb.w8(W_ENEMY_MOVE_LIST_INDEX, b - 1);
        let id = gb.r8(moves + u16::from(b - 1));
        if gb.r8(W_ENEMY_DISABLED_MOVE) >> 4 == b || id == 0 {
            continue;
        }
        gb.w8(W_ENEMY_SELECTED_MOVE, id);
        return;
    }
}

/// Miejsce, od którego toczy się ruch po sprawdzeniu statusów (`jp hl` z `Check…StatusConditions`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Resume {
    /// Ruch normalnie (`.check…StatusConditionsDone`: `GetCurrentMove` i dalej).
    Normal,
    /// Koniec ruchu (`Execute…MoveDone`).
    Done,
    /// `PlayerCanExecuteMove` / `EnemyCanExecuteMove` (Rage).
    CanExecuteMove,
    /// `PlayerCalcMoveDamage` / `EnemyCalcMoveDamage` (Thrash, bez `DecrementPP`).
    CalcMoveDamage,
    /// `HandleIfPlayerMoveMissed` / `HandleIfEnemyMoveMissed` (Bide uwalnia energię).
    HandleIfMoveMissed,
    /// `GetPlayerAnimationType` / `GetEnemyAnimationType` (wiązanie trwa, kolejne trafienia).
    GetAnimationType,
    /// `CheckIfPlayerNeedsToChargeUp` / `CheckIfEnemyNeedsToChargeUp` (po nieposłuszeństwie i po skopiowaniu
    /// ruchu przez Mirror Move albo Metronome, ETAP R14).
    NeedsToChargeUp,
}

/// Koniec [`execute_move_tail`]: ruch skończony (`b` z asm: `false` = cel omdlał) albo powrót do
/// `Check…NeedsToChargeUp` z ruchem skopiowanym przez Mirror Move / Metronome.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tail {
    /// `Execute…MoveDone` albo omdlenie celu.
    Done(bool),
    /// `jp CheckIfPlayerNeedsToChargeUp` / `jp CheckIfEnemyNeedsToChargeUp`.
    NeedsToChargeUp,
}

/// Ruch gracza; `false` = przeciwnik omdlał (`b` = 0 w asm).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `ExecutePlayerMove`, `CheckIfPlayerNeedsToChargeUp`, `PlayerCanExecuteChargingMove`,
/// `PlayerCanExecuteMove`, `PlayerCalcMoveDamage`, `HandleIfPlayerMoveMissed`, `GetPlayerAnimationType`,
/// `PlayPlayerMoveAnimation`, `PlayerCheckIfFlyOrChargeEffect`, `MirrorMoveCheck`, `ExecutePlayerMoveDone`;
/// `engine/battle/decrement_pp.asm`.
///
/// # Zgodność ze sprzętem
/// Druga tura ruchu dwuturowego zdejmuje `CHARGING_UP` i `INVULNERABLE`; pełny paraliż albo rana w siebie w turze
/// ładowania zdejmuje tylko `CHARGING_UP` — Fly/Dig zostaje nietykalny do końca walki (błąd oryginału).
///
/// # Errors
/// Soft reset w tekstach.
async fn execute_player_move(gb: &mut Gb) -> GameResult<bool> {
    gb.w8(H_WHOSE_TURN, 0);
    if gb.r8(W_PLAYER_SELECTED_MOVE) == CANNOT_MOVE {
        return Ok(execute_move_done(gb));
    }
    gb.w8(W_MOVE_MISSED, 0);
    gb.w8(W_MON_IS_DISOBEDIENT, 0);
    gb.w8(W_MOVE_DIDNT_MISS, 0);
    gb.w8(W_DAMAGE_MULTIPLIERS, EFFECTIVE);
    if gb.r8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN) != 0 {
        return Ok(execute_move_done(gb));
    }
    let mut entry = match super::status::check_status_conditions(gb).await? {
        Resume::Done => return Ok(execute_move_done(gb)),
        Resume::Normal => {
            get_current_move(gb).await;
            if bit(gb, W_PLAYER_BATTLE_STATUS1, CHARGING_UP) {
                // PlayerCanExecuteChargingMove
                set_bit(gb, W_PLAYER_BATTLE_STATUS1, CHARGING_UP, false);
                set_bit(gb, W_PLAYER_BATTLE_STATUS1, INVULNERABLE, false);
                Resume::CanExecuteMove
            } else {
                if !super::disobedience::check_for_disobedience(gb).await? {
                    return Ok(execute_move_done(gb));
                }
                Resume::NeedsToChargeUp
            }
        }
        other => other,
    };
    loop {
        if entry == Resume::NeedsToChargeUp {
            // CheckIfPlayerNeedsToChargeUp
            let effect = move_effect(gb);
            if effect == CHARGE_EFFECT || effect == FLY_EFFECT {
                return jump_move_effect(gb).await.map(|()| execute_move_done(gb));
            }
            entry = Resume::CanExecuteMove;
        }
        if entry == Resume::CanExecuteMove {
            // PlayerCanExecuteMove
            display_used_move_text(gb).await?;
            decrement_pp(gb);
            let effect = move_effect(gb);
            let lists = gb.data.battle.effect_lists.clone();
            if in_list(&lists.residual1, effect) {
                jump_move_effect(gb).await?;
                return Ok(execute_move_done(gb));
            }
            if in_list(&lists.special_cont, effect) {
                jump_move_effect(gb).await?;
            }
            entry = Resume::CalcMoveDamage;
        }
        match execute_move_tail(gb, false, entry).await? {
            Tail::Done(b) => return Ok(b),
            Tail::NeedsToChargeUp => entry = Resume::NeedsToChargeUp,
        }
    }
}

/// Ruch przeciwnika; `false` = Pokémon gracza omdlał.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `ExecuteEnemyMove`, `CheckIfEnemyNeedsToChargeUp`, `EnemyCanExecuteChargingMove`,
/// `EnemyCanExecuteMove`, `EnemyCalcMoveDamage` (z `SwapPlayerAndEnemyLevels`), `HandleIfEnemyMoveMissed`,
/// `GetEnemyAnimationType`, `PlayEnemyMoveAnimation`, `EnemyCheckIfFlyOrChargeEffect`,
/// `EnemyCheckIfMirrorMoveEffect`, `ExecuteEnemyMoveDone`.
///
/// # Zgodność ze sprzętem
/// `ExecuteEnemyMoveDone` nie zeruje `wActionResultOrTookBattleTurn` (w przeciwieństwie do ruchu gracza); druga
/// tura ruchu dwuturowego pobiera nazwę ruchu od nowa (`GetName`, `CopyToStringBuffer`), bo `GetCurrentMove` jest
/// pomijane.
///
/// # Uproszczenia
/// Jak [`execute_player_move`].
///
/// # Errors
/// Soft reset w tekstach.
async fn execute_enemy_move(gb: &mut Gb) -> GameResult<bool> {
    if gb.r8(W_ENEMY_SELECTED_MOVE) == CANNOT_MOVE {
        return Ok(true);
    }
    let encouragement = gb.r8(W_AI_LAYER2_ENCOURAGEMENT).wrapping_add(1);
    gb.w8(W_AI_LAYER2_ENCOURAGEMENT, encouragement);
    gb.w8(W_MOVE_MISSED, 0);
    gb.w8(W_MOVE_DIDNT_MISS, 0);
    gb.w8(W_DAMAGE_MULTIPLIERS, EFFECTIVE);
    let mut entry = match super::status::check_status_conditions(gb).await? {
        Resume::Done => return Ok(true),
        Resume::Normal => {
            if bit(gb, W_ENEMY_BATTLE_STATUS1, CHARGING_UP) {
                // EnemyCanExecuteChargingMove
                set_bit(gb, W_ENEMY_BATTLE_STATUS1, CHARGING_UP, false);
                set_bit(gb, W_ENEMY_BATTLE_STATUS1, INVULNERABLE, false);
                let id = gb.r8(W_ENEMY_MOVE_NUM);
                get_move_name_to_string_buffer(gb, id);
                Resume::CanExecuteMove
            } else {
                get_current_move(gb).await;
                Resume::NeedsToChargeUp
            }
        }
        other => other,
    };
    loop {
        if entry == Resume::NeedsToChargeUp {
            // CheckIfEnemyNeedsToChargeUp
            let effect = move_effect(gb);
            if effect == CHARGE_EFFECT || effect == FLY_EFFECT {
                return jump_move_effect(gb).await.map(|()| true);
            }
            entry = Resume::CanExecuteMove;
        }
        if entry == Resume::CanExecuteMove {
            // EnemyCanExecuteMove
            gb.w8(W_MON_IS_DISOBEDIENT, 0);
            display_used_move_text(gb).await?;
            let effect = move_effect(gb);
            let lists = gb.data.battle.effect_lists.clone();
            if in_list(&lists.residual1, effect) {
                jump_move_effect(gb).await?;
                return Ok(true);
            }
            if in_list(&lists.special_cont, effect) {
                jump_move_effect(gb).await?;
            }
            entry = Resume::CalcMoveDamage;
        }
        match execute_move_tail(gb, true, entry).await? {
            Tail::Done(b) => return Ok(b),
            Tail::NeedsToChargeUp => entry = Resume::NeedsToChargeUp,
        }
    }
}

/// `GetName` (lista ruchów) i `CopyToStringBuffer`: nazwa ruchu `id` w `wNameBuffer` i `wStringBuffer`.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `.RageCheck` / `.checkIfUsingRage` (`GetMoveName`, `CopyToStringBuffer`),
/// `EnemyCanExecuteChargingMove`; `home/names2.asm` → `GetName`; `home/copy_string.asm` → `CopyToStringBuffer`.
pub(super) fn get_move_name_to_string_buffer(gb: &mut Gb, id: u8) {
    get_move_name(gb, id);
    for i in 0..20_u16 {
        let byte = gb.r8(W_NAME_BUFFER + i);
        gb.w8(W_STRING_BUFFER + i, byte);
        if byte == crate::hw::ch::TERMINATOR {
            break;
        }
    }
}

/// `ExecutePlayerMoveDone`: `wActionResultOrTookBattleTurn = 0`, `b = 1`; w turze przeciwnika
/// (`ExecuteEnemyMoveDone`) tylko `b = 1`.
fn execute_move_done(gb: &mut Gb) -> bool {
    if !enemy_turn(gb) {
        gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
    }
    true
}

/// `SwapPlayerAndEnemyLevels`.
fn swap_levels(gb: &mut Gb) {
    let (player, enemy) = (gb.r8(W_BATTLE_MON_LEVEL), gb.r8(W_ENEMY_MON_LEVEL));
    gb.w8(W_BATTLE_MON_LEVEL, enemy);
    gb.w8(W_ENEMY_MON_LEVEL, player);
}

/// Obrażenia i celność od `…CalcMoveDamage` do `MoveHitTest`; `true` = ruch o mocy 0 (`CalculateDamage` z `z`,
/// dalej `…CheckIfFlyOrChargeEffect`). Counter chybiony pomija test celności. Poziomy w turze przeciwnika zostają
/// zamienione (`SwapPlayerAndEnemyLevels` na wejściu).
async fn calc_move_damage(gb: &mut Gb, enemy: bool) -> bool {
    let lists = gb.data.battle.effect_lists.clone();
    let effect = move_effect(gb);
    if enemy {
        swap_levels(gb);
    }
    if in_list(&lists.set_damage, effect) {
        move_hit_test(gb);
        return false;
    }
    critical_hit_test(gb);
    if handle_counter_move(gb) {
        return false;
    }
    if enemy {
        swap_levels(gb);
    }
    let vars = get_damage_vars(gb);
    if enemy {
        swap_levels(gb);
    }
    let Some((power, attack, defense, level)) = vars else {
        return true;
    };
    // ETAP R11: VBlank w mnożeniu / dzieleniu `CalculateDamage` (przed zapisem `wDamage`), gdy następne losowanie
    // należy już do późniejszej klatki (wyrocznia `# pc`; w grze bez). ETAP R12: nie, gdy HL = `wDamage` /
    // `wDamage + 1` — to już dzielenie w `RandomizeDamage`.
    let in_randomize = crate::home::update_sprites::oracle(gb)
        .is_some_and(|(_, hl, _)| hl == W_DAMAGE || hl == W_DAMAGE + 1);
    if gb.random_needs_vblank() && !in_randomize {
        for label in ["Multiply", "_Multiply", "Divide", "_Divide"] {
            work_vblank_at(gb, label, false).await;
        }
    }
    if !calculate_damage(gb, power, attack, defense, level) {
        return true;
    }
    adjust_damage_for_move_type(gb).await;
    randomize_damage(gb).await;
    // VBlank w `CalcHitChance` (przed zapisem przeliczonej celności) — wyrocznia `# pc`.
    if hit_chance_vblank(gb) {
        work_vblank(gb, false).await;
    }
    move_hit_test(gb);
    false
}

/// Rodzaj animacji trafienia (`Get…AnimationType`): gracz — mrugnięcie przeciwnika albo lekkie potrząsanie,
/// przeciwnik — potrząsanie pionowe albo mocne poziome (ruch z efektem).
fn animation_type(enemy: bool, effect: u8) -> u8 {
    match (enemy, effect == 0) {
        (false, true) => ANIM_BLINK_ENEMY_MON_SPRITE,
        (false, false) => ANIM_SHAKE_SCREEN_HORIZONTALLY_LIGHT,
        (true, true) => ANIM_SHAKE_SCREEN_VERTICALLY,
        (true, false) => ANIM_SHAKE_SCREEN_HORIZONTALLY_HEAVY,
    }
}

/// Wspólna dalsza część ruchu od punktu `entry`: obrażenia i celność, animacja, efekty, atak, teksty krytyka
/// i skuteczności, Rage celu, kolejne trafienia ataku wielokrotnego.
///
/// # Źródło asm
/// Od `PlayerCalcMoveDamage` / `EnemyCalcMoveDamage` do końca `ExecutePlayerMove` / `ExecuteEnemyMove` (wersje
/// gracza i przeciwnika różnią się zamianą poziomów, rodzajem animacji i rysowanym HUD-em), `MultiHitText`,
/// `HitXTimesText`.
///
/// # Zgodność ze sprzętem
/// Kolejne trafienia ataku wielokrotnego wracają do `Get…AnimationType` bez liczenia obrażeń i celności (te same
/// obrażenia), wiązanie w toku też — jak w oryginale.
#[allow(clippy::too_many_lines)] // wspólna druga połowa `ExecutePlayerMove`/`ExecuteEnemyMove`, jak w asm
async fn execute_move_tail(gb: &mut Gb, enemy: bool, entry: Resume) -> GameResult<Tail> {
    let lists = gb.data.battle.effect_lists.clone();
    let mut entry = entry;
    loop {
        let effect = move_effect(gb);
        // `None` = `…CheckIfFlyOrChargeEffect`, `Some(typ)` = `Play…MoveAnimation`.
        let animation = if entry == Resume::GetAnimationType {
            Some(animation_type(enemy, effect))
        } else {
            let zero_power = if entry == Resume::HandleIfMoveMissed {
                if enemy {
                    swap_levels(gb); // `.unleashEnergy`
                }
                false
            } else {
                calc_move_damage(gb, enemy).await
            };
            let missed = gb.r8(W_MOVE_MISSED) != 0;
            if enemy {
                swap_levels(gb); // `.moveDidNotMiss`, `HandleExplosionMiss`, `EnemyCheckIfFlyOrChargeEffect`
            }
            if zero_power || (missed && effect != EXPLODE_EFFECT) {
                None
            } else if missed {
                Some(0)
            } else {
                Some(animation_type(enemy, effect))
            }
        };
        if let Some(animation) = animation {
            let own_status2 = if enemy {
                W_ENEMY_BATTLE_STATUS2
            } else {
                W_PLAYER_BATTLE_STATUS2
            };
            if bit(gb, own_status2, HAS_SUBSTITUTE_UP) {
                hide_substitute_show_mon_anim(gb).await;
            }
            gb.w8(W_ANIMATION_TYPE, animation);
            let id = gb.r8(move_data(gb));
            play_move_animation(gb, id).await;
            handle_exploding_animation(gb).await;
            if enemy {
                draw_enemy_hud_and_hp_bar(gb);
            } else {
                draw_player_hud_and_hp_bar(gb).await;
            }
            if bit(gb, own_status2, HAS_SUBSTITUTE_UP) {
                reshow_substitute_anim(gb).await;
            }
        } else {
            // PlayerCheckIfFlyOrChargeEffect; PORSCHE (D82): znacznik dla #29 — pamięci gry nie zmienia.
            let poprzedni = gb.port.zacznij_odcinek(crate::port::Odcinek::PauzaPoRuchu);
            delay_frames(gb, 30).await;
            gb.port.zakoncz_odcinek(poprzedni);
            if effect == FLY_EFFECT || effect == CHARGE_EFFECT {
                gb.w8(W_ANIMATION_TYPE, 0);
                play_move_animation(gb, STATUS_AFFECTED_ANIM).await;
            }
        }
        // MirrorMoveCheck / EnemyCheckIfMirrorMoveEffect
        if effect == MIRROR_MOVE_EFFECT {
            if !super::mirror_move::mirror_move_copy_move(gb).await? {
                return Ok(Tail::Done(execute_move_done(gb)));
            }
            if !enemy {
                gb.w8(W_MON_IS_DISOBEDIENT, 0);
            }
            return Ok(Tail::NeedsToChargeUp);
        }
        if effect == METRONOME_EFFECT {
            super::mirror_move::metronome_pick_move(gb).await;
            return Ok(Tail::NeedsToChargeUp);
        }
        if in_list(&lists.residual2, effect) {
            jump_move_effect(gb).await?;
            return Ok(Tail::Done(true));
        }
        if gb.r8(W_MOVE_MISSED) != 0 {
            print_move_failure_text(gb).await?;
            if effect != EXPLODE_EFFECT {
                return Ok(Tail::Done(execute_move_done(gb)));
            }
        } else {
            apply_attack(gb).await?;
            print_critical_ohko_text(gb).await?;
            display_effectiveness(gb).await?;
            gb.w8(W_MOVE_DIDNT_MISS, 1);
        }
        if in_list(&lists.always_happen, effect) {
            jump_move_effect(gb).await?;
        }
        let target_hp = if enemy { W_BATTLE_MON_HP } else { W_ENEMY_MON_HP };
        if gb.r16be(target_hp) == 0 {
            return Ok(Tail::Done(false));
        }
        handle_building_rage(gb).await?;
        let (status1, attacks_left, hits) = if enemy {
            (
                W_ENEMY_BATTLE_STATUS1,
                crate::ram::W_ENEMY_NUM_ATTACKS_LEFT,
                crate::ram::W_ENEMY_NUM_HITS,
            )
        } else {
            (
                W_PLAYER_BATTLE_STATUS1,
                crate::ram::W_PLAYER_NUM_ATTACKS_LEFT,
                crate::ram::W_PLAYER_NUM_HITS,
            )
        };
        if bit(gb, status1, ATTACKING_MULTIPLE_TIMES) {
            let left = gb.r8(attacks_left).wrapping_sub(1);
            gb.w8(attacks_left, left);
            if left != 0 {
                entry = Resume::GetAnimationType;
                continue;
            }
            set_bit(gb, status1, ATTACKING_MULTIPLE_TIMES, false);
            print_far(gb, &[if enemy { "_HitXTimesText" } else { "_MultiHitText" }]).await?;
            gb.w8(hits, 0);
        }
        // ETAP R13: efekt ruchu czytany od nowa — Twineedle zmienia go w `TwoToFiveAttacksEffect` na truciznę.
        let effect = move_effect(gb);
        if effect != 0 && !in_list(&lists.special, effect) {
            jump_move_effect(gb).await?;
        }
        return Ok(Tail::Done(execute_move_done(gb)));
    }
}

/// Rage celu: gdy trafiony Pokémon jest w szale (i atak nie ma +6), „<USER>'s RAGE is building!” i +1 do ataku
/// (`StatModifierUpEffect` z odwróconą turą, ruch celu na chwilę 0 / `ATTACK_UP1_EFFECT`, potem RAGE / 0).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `HandleBuildingRage` (`.next`), `BuildingRageText`.
///
/// # Zgodność ze sprzętem
/// Po wszystkim ruch celu to RAGE z efektem 0 — także gdy szał wywołał MIMIC czy Metronome (jak w oryginale).
///
/// # Errors
/// Soft reset w tekstach.
async fn handle_building_rage(gb: &mut Gb) -> GameResult {
    let (status2, attack_mod, move_num) = if enemy_turn(gb) {
        (
            W_PLAYER_BATTLE_STATUS2,
            W_PLAYER_MON_ATTACK_MOD,
            W_PLAYER_MOVE_NUM,
        )
    } else {
        (W_ENEMY_BATTLE_STATUS2, W_ENEMY_MON_ATTACK_MOD, W_ENEMY_MOVE_NUM)
    };
    if !bit(gb, status2, USING_RAGE) || gb.r8(attack_mod) == MAX_STAT_MOD {
        return Ok(());
    }
    let turn = gb.r8(H_WHOSE_TURN);
    gb.w8(H_WHOSE_TURN, turn ^ 1);
    gb.w8(move_num, 0);
    gb.w8(move_num + MOVE_EFFECT, ATTACK_UP1_EFFECT);
    print_far(gb, &["_BuildingRageText"]).await?;
    crate::engine::battle::effects::stat_modifier_up_effect(gb).await?;
    gb.w8(move_num + MOVE_EFFECT, 0);
    gb.w8(move_num, RAGE);
    gb.w8(H_WHOSE_TURN, turn);
    Ok(())
}

/// „X used Y!”: `<USER>`, `used`, nazwa ruchu, `!` (gramatyka z `MoveGrammar`).
///
/// # Źródło asm
/// `engine/battle/used_move_text.asm` → `DisplayUsedMoveText`, `UsedMoveText`, `GetMoveGrammar`, `MoveNameText`.
async fn display_used_move_text(gb: &mut Gb) -> GameResult {
    // ETAP R12: VBlank bywa na wejściu (`ld hl, UsedMoveText`; wyrocznia `# pc`; w grze bez).
    work_vblank_at(gb, "DisplayUsedMoveText", false).await;
    // PrintText: ramka, UpdateSprites, Delay3; potem `UsedMoveText` = `_ActorNameText` + `text_asm`.
    gb.wram.text_box_id = 1; // MESSAGE_BOX
    // Po ruchu gracza `DrawHUDsAndHPBars` i `ExecuteEnemyMove` przekraczają klatkę: VBlank po górnej krawędzi
    // `TextBoxBorder` (D64).
    let enemy = enemy_turn(gb);
    text_box_border_split(gb, coord(0, 12), 4, 18, enemy).await;
    crate::home::update_sprites::update_sprites_split(gb).await;
    delay3(gb).await;
    let actor = far_text(gb, &["_ActorNameText"]);
    let bc = text_command_processor(gb, actor, coord(1, 14)).await?;
    let (id, used) = if enemy_turn(gb) {
        (gb.r8(W_ENEMY_MOVE_NUM), W_ENEMY_USED_MOVE)
    } else {
        (gb.r8(W_PLAYER_MOVE_NUM), W_PLAYER_USED_MOVE)
    };
    gb.w8(used, id);
    let grammar = gb
        .data
        .battle
        .move_grammar
        .iter()
        .position(|set| set.contains(&id))
        .map_or(4, |g| u8::try_from(g).unwrap_or(4));
    gb.w8(W_MOVE_GRAMMAR, grammar);
    let used_text = if gb.r8(W_MON_IS_DISOBEDIENT) != 0 || grammar < 3 {
        "_UsedMove2Text"
    } else {
        "_UsedMove1Text"
    };
    let end = [
        "_EndUsedMove1Text",
        "_EndUsedMove2Text",
        "_EndUsedMove3Text",
        "_EndUsedMove4Text",
        "_EndUsedMove5Text",
    ]
    .get(usize::from(grammar))
    .copied()
    .unwrap_or("_EndUsedMove5Text");
    // `_MoveNameText` kończy się `text "@"` bez `text_end`: procesor czyta dalej bajty `_EndUsedMove1Text`
    // (`text "!"`, `done`) i drukuje „!” bez zmiany `wTextDest`; dopiero potem `text_far` końcówki drukuje ją
    // jeszcze raz w tym samym miejscu (3 klatki opóźnienia litery więcej).
    let bang = gb
        .data
        .text
        .encode("!")
        .and_then(|b| b.first().copied())
        .unwrap_or(0xE7);
    // `UsedMoveText_CheckObedience`: nieposłuszny Pokémon używa innego ruchu — „instead,” przed nazwą (ETAP R14).
    let rest = if gb.r8(W_MON_IS_DISOBEDIENT) != 0 {
        far_text(gb, &[used_text, "_UsedInsteadText", "_MoveNameText"])
    } else {
        far_text(gb, &[used_text, "_MoveNameText"])
    };
    let bc = text_command_processor(gb, rest, bc).await?;
    // Ten sam procesor (bez nowego `wTextDest`): `TextCommand_START` = `PlaceString`; `done` nie zmienia kursora.
    let saved = gb.wram.letter_printing_delay_flags;
    gb.wram.letter_printing_delay_flags =
        (saved | (1 << crate::hw::BIT_TEXT_DELAY)) ^ gb.hram.clear_letter_printing_delay_flags;
    let fallthrough = Src::Bytes(std::rc::Rc::from(vec![bang, 0x57]), 0);
    place_string(gb, fallthrough, bc).await?;
    gb.wram.letter_printing_delay_flags = saved;
    let end = far_text(gb, &[end]);
    text_command_processor(gb, end, bc).await?;
    Ok(())
}

/// `DecrementPP`: PP użytego ruchu w `wBattleMonPP` i w drużynie (poza STRUGGLE, Bide, Thrash, atakami
/// wielokrotnymi i Rage).
fn decrement_pp(gb: &mut Gb) {
    if gb.r8(W_PLAYER_SELECTED_MOVE) == STRUGGLE {
        return;
    }
    if gb.r8(W_PLAYER_BATTLE_STATUS1)
        & (1 << STORING_ENERGY | 1 << THRASHING_ABOUT | 1 << ATTACKING_MULTIPLE_TIMES)
        != 0
        || bit(gb, W_PLAYER_BATTLE_STATUS2, USING_RAGE)
    {
        return;
    }
    let index = u16::from(gb.r8(W_PLAYER_MOVE_LIST_INDEX));
    let at = W_BATTLE_MON_PP + index;
    let value = gb.r8(at).wrapping_sub(1);
    gb.w8(at, value);
    if bit(gb, W_PLAYER_BATTLE_STATUS3, TRANSFORMED) {
        return;
    }
    let party = W_PARTY_MON1_PP + u16::from(gb.r8(W_PLAYER_MON_NUMBER)) * 44 + index;
    let value = gb.r8(party).wrapping_sub(1);
    gb.w8(party, value);
}

/// `CriticalHitTest`: szansa = bazowa szybkość / 2 (× 2 bez Focus Energy, / 2 z błędem Focus Energy), × 4 dla
/// ruchów z wysokim krytykiem albo / 2 dla zwykłych; trafienie, gdy `rlc³(Random)` < szansa.
fn critical_hit_test(gb: &mut Gb) {
    gb.w8(W_CRITICAL_HIT_OR_OHKO, 0);
    let enemy = enemy_turn(gb);
    gb.wram.cur_species = gb.r8(if enemy {
        W_ENEMY_MON_SPECIES
    } else {
        W_BATTLE_MON_SPECIES
    });
    get_mon_header(gb);
    let mut b = gb.wram.mon_header[4] >> 1;
    let data = move_data(gb);
    if gb.r8(data + MOVE_POWER) == 0 {
        return;
    }
    let id = gb.r8(data);
    let status2 = if enemy {
        W_ENEMY_BATTLE_STATUS2
    } else {
        W_PLAYER_BATTLE_STATUS2
    };
    if bit(gb, status2, GETTING_PUMPED) {
        b >>= 1;
    } else {
        b = b.saturating_mul(2);
    }
    if gb.data.battle.high_crit_moves.contains(&id) {
        b = b.saturating_mul(2);
        b = b.saturating_mul(2);
    } else {
        b >>= 1;
    }
    let r = battle_random(gb).rotate_left(3);
    if r < b {
        gb.w8(W_CRITICAL_HIT_OR_OHKO, 1);
    }
}

/// `HandleCounterMove`; `true` = Counter (trafiony albo nie — dalsze obliczenia pominięte).
fn handle_counter_move(gb: &mut Gb) -> bool {
    let enemy = enemy_turn(gb);
    let (other_selected, other_power, own) = if enemy {
        (
            W_PLAYER_SELECTED_MOVE,
            W_PLAYER_MOVE_NUM + MOVE_POWER,
            gb.r8(W_ENEMY_SELECTED_MOVE),
        )
    } else {
        (
            W_ENEMY_SELECTED_MOVE,
            W_ENEMY_MOVE_NUM + MOVE_POWER,
            gb.r8(W_PLAYER_SELECTED_MOVE),
        )
    };
    if own != COUNTER {
        return false;
    }
    gb.w8(W_MOVE_MISSED, 1);
    if gb.r8(other_selected) == COUNTER || gb.r8(other_power) == 0 {
        return true;
    }
    let other_type = gb.r8(other_power + 1);
    if other_type != NORMAL && other_type != FIGHTING {
        return true;
    }
    let damage = gb.r16be(W_DAMAGE);
    if damage == 0 {
        return true;
    }
    gb.w16be(W_DAMAGE, damage.saturating_mul(2));
    gb.w8(W_MOVE_MISSED, 0);
    move_hit_test(gb);
    true
}

/// Moc, atak, obrona i poziom do `CalculateDamage` (`None` przy mocy 0); `wDamage` = 0.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `GetDamageVarsForPlayerAttack`, `GetDamageVarsForEnemyAttack` (Reflect / Light
/// Screen podwajają obronę; przy krytyku statystyki bez modyfikatorów z drużyny / `GetEnemyMonStat`; > 255 —
/// obie / 4, atak najmniej 1; poziom × 2 przy krytyku).
pub(super) fn get_damage_vars(gb: &mut Gb) -> Option<(u8, u8, u16, u8)> {
    gb.w16be(W_DAMAGE, 0);
    let enemy = enemy_turn(gb);
    let data = move_data(gb);
    let power = gb.r8(data + MOVE_POWER);
    if power == 0 {
        return None;
    }
    let special = gb.r8(data + MOVE_TYPE) >= SPECIAL;
    let crit = gb.r8(W_CRITICAL_HIT_OR_OHKO) != 0;
    let number = u16::from(gb.r8(W_PLAYER_MON_NUMBER)) * 44;
    let (mut defense, mut attack) = if enemy {
        let (def_addr, screen, atk_addr) = if special {
            (W_BATTLE_MON_SPECIAL, HAS_LIGHT_SCREEN_UP, W_ENEMY_MON_SPECIAL)
        } else {
            (W_BATTLE_MON_DEFENSE, HAS_REFLECT_UP, W_ENEMY_MON_ATTACK)
        };
        let mut d = gb.r16be(def_addr);
        if bit(gb, W_PLAYER_BATTLE_STATUS3, screen) {
            d = d.wrapping_shl(1);
        }
        let mut a = gb.r16be(atk_addr);
        if crit {
            let party = if special { 0xD195 } else { 0xD191 }; // wPartyMon1Special / wPartyMon1Defense
            d = gb.r16be(party + number);
            a = get_enemy_mon_stat(gb, if special { 5 } else { 2 });
        }
        (d, a)
    } else {
        let (def_addr, screen, atk_addr) = if special {
            (W_ENEMY_MON_SPECIAL, HAS_LIGHT_SCREEN_UP, W_BATTLE_MON_SPECIAL)
        } else {
            (W_ENEMY_MON_DEFENSE, HAS_REFLECT_UP, W_BATTLE_MON_ATTACK)
        };
        let mut d = gb.r16be(def_addr);
        if bit(gb, W_ENEMY_BATTLE_STATUS3, screen) {
            d = d.wrapping_shl(1);
        }
        let mut a = gb.r16be(atk_addr);
        if crit {
            d = get_enemy_mon_stat(gb, if special { 5 } else { 3 });
            let party = if special { 0xD195 } else { 0xD18F }; // wPartyMon1Special / wPartyMon1Attack
            a = gb.r16be(party + number);
        }
        (d, a)
    };
    if (defense | attack) > 0xFF {
        defense >>= 2;
        attack >>= 2;
        if attack == 0 {
            attack = 1;
        }
    }
    let level_addr = if enemy {
        W_ENEMY_MON_LEVEL
    } else {
        W_BATTLE_MON_LEVEL
    };
    let mut level = gb.r8(level_addr);
    if crit {
        level = level.wrapping_shl(1);
    }
    let _ = W_PLAYER_BATTLE_STATUS1;
    Some((power, u8::try_from(attack & 0xFF).unwrap_or(0), defense, level))
}

/// `GetEnemyMonStat`: statystyka przeciwnika bez modyfikatorów (z nagłówka, DV i poziomu — `CalcStat`).
fn get_enemy_mon_stat(gb: &mut Gb, stat: u8) -> u16 {
    let level = gb.r8(W_ENEMY_MON_LEVEL);
    gb.wram.cur_enemy_level = level;
    gb.wram.cur_species = gb.r8(W_ENEMY_MON_SPECIES);
    get_mon_header(gb);
    let dvs = [
        gb.r8(crate::ram::W_ENEMY_MON_DVS),
        gb.r8(crate::ram::W_ENEMY_MON_DVS + 1),
    ];
    gb.w8(crate::ram::W_LOADED_MON_SPEED_EXP, dvs[0]);
    gb.w8(crate::ram::W_LOADED_MON_SPEED_EXP + 1, dvs[1]);
    let header = gb.wram.mon_header;
    crate::engine::pokemon::add_mon::calc_stat_value(&header, dvs, stat, level)
}

/// `CalculateDamage`: ((2 × poziom / 5 + 2) × moc × atak / obrona) / 50, do 997, + `wDamage`, + 2; `false` przy
/// mocy 0.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `CalculateDamage` (`.skipbp`, `.dont_cap_1`, `.dont_cap_2`, `.cap`, `.dont_cap_3`);
/// Explosion dzieli obronę przez 2 (najmniej 1).
///
/// OHKO przez `JumpToOHKOMoveEffect` (`OneHitKOEffect_`; `false`, gdy atakujący jest wolniejszy).
pub(super) fn calculate_damage(gb: &mut Gb, power: u8, attack: u8, defense: u16, level: u8) -> bool {
    let effect = move_effect(gb);
    let mut c = u32::from(defense & 0xFF);
    if effect == EXPLODE_EFFECT {
        c >>= 1;
        if c == 0 {
            c = 1;
        }
    }
    if effect == OHKO_EFFECT {
        // JumpToOHKOMoveEffect: dalej jak przy mocy 0, gdy atakujący jest wolniejszy (`wMoveMissed` = 1).
        crate::engine::battle::move_effects::one_hit_ko::one_hit_ko_effect(gb);
        return gb.r8(W_MOVE_MISSED) != 1;
    }
    if effect != TWO_TO_FIVE_ATTACKS_EFFECT && effect != EFFECT_1E && power == 0 {
        return false;
    }
    let doubled = u32::from(level) * 2;
    let mut q = doubled / 5 + 2;
    q = (q * u32::from(power)) & 0xFF_FFFF;
    q = (q * u32::from(attack)) & 0xFF_FFFF;
    q = q.checked_div(c).unwrap_or(0);
    q /= 50;
    let damage = u32::from(gb.r16be(W_DAMAGE));
    let mut total = q + (damage >> 8);
    let capped = |v: u32| v > MAX_DAMAGE_SPAN;
    total = if capped(total) { MAX_DAMAGE_SPAN } else { total };
    let mut sum = total + damage;
    if sum > MAX_DAMAGE_SPAN {
        sum = MAX_DAMAGE_SPAN;
    }
    gb.w16be(W_DAMAGE, u16::try_from(sum + 2).unwrap_or(999));
    true
}

/// `AdjustDamageForMoveType`: STAB ×1,5 i mnożniki z `TypeEffects` (dla każdego pasującego typu obrońcy).
///
/// # Zgodność ze sprzętem
/// VBlank bywa w mnożeniu / dzieleniu przez 10 (HL = `wDamage`; w testach z wyroczni `# pc`, ETAP R12; w grze bez).
async fn adjust_damage_for_move_type(gb: &mut Gb) {
    let enemy = enemy_turn(gb);
    let (attacker, defender) = if enemy {
        (W_ENEMY_MON_TYPE, W_BATTLE_MON_TYPE)
    } else {
        (W_BATTLE_MON_TYPE, W_ENEMY_MON_TYPE)
    };
    let (own1, own2) = (gb.r8(attacker), gb.r8(attacker + 1));
    let (target1, target2) = (gb.r8(defender), gb.r8(defender + 1));
    let move_type = gb.r8(move_data(gb) + MOVE_TYPE);
    gb.w8(W_MOVE_TYPE, move_type);
    if move_type == own1 || move_type == own2 {
        let damage = gb.r16be(W_DAMAGE);
        gb.w16be(W_DAMAGE, damage.wrapping_add(damage >> 1));
        let m = gb.r8(W_DAMAGE_MULTIPLIERS) | 0x80;
        gb.w8(W_DAMAGE_MULTIPLIERS, m);
    }
    let effects = gb.data.battle.type_effects.clone();
    for [attacking, defending, multiplier] in effects {
        if attacking != move_type || (defending != target1 && defending != target2) {
            continue;
        }
        let stab = gb.r8(W_DAMAGE_MULTIPLIERS) & 0x80;
        gb.w8(W_DAMAGE_MULTIPLIERS, multiplier.wrapping_add(stab));
        let product = u32::from(gb.r16be(W_DAMAGE)) * u32::from(multiplier);
        let quotient = product / 10;
        let value = u16::try_from(quotient & 0xFFFF).unwrap_or(0);
        // Kilka mnożników (typ podwójny) ma tę samą etykietę i HL — rozstrzyga `wDamage` z trace'u.
        let state_ok = crate::home::update_sprites::expected_column(gb, "wDamage+1")
            .is_none_or(|want| want == u32::from(gb.r8(W_DAMAGE + 1)));
        if state_ok {
            for label in ["Multiply", "_Multiply", "Divide", "_Divide"] {
                work_vblank_at_hl(gb, label, W_DAMAGE, false).await;
            }
        }
        gb.w16be(W_DAMAGE, value);
        if value == 0 {
            gb.w8(W_MOVE_MISSED, 1);
        }
    }
}

/// Czy w testach wyrocznia `# pc` bieżącej klatki wskazuje `MoveHitTest` / `CalcHitChance` (ETAP R11): wprost albo `Multiply` /
/// `Divide` wołane z jego pętli. Rozróżnienie od tych samych procedur w `RandomizeDamage`: w mnożeniu rejestr D =
/// licznik pętli `CalcHitChance` (2 albo 1; w `RandomizeDamage` — typ obrońcy), w dzieleniu (D i E robocze) HL ≠
/// `wDamage + 1` (`RandomizeDamage` trzyma tam wskaźnik obrażeń).
fn hit_chance_vblank(gb: &Gb) -> bool {
    let is = |label: &str, name: &str| {
        label == name || label.strip_prefix(name).is_some_and(|rest| rest.starts_with('.'))
    };
    crate::home::update_sprites::oracle(gb).is_some_and(|(label, hl, regs)| {
        // `MoveHitTest` przed `CalcHitChance` tylko sprawdza warunki — ten sam stan pamięci.
        // ETAP R14: także w `CheckTargetSubstitute` (wołanym z `MoveHitTest`).
        if label.starts_with("CalcHitChance")
            || is(label, "MoveHitTest")
            || is(label, "CheckTargetSubstitute")
        {
            return true;
        }
        let Some((_, de, _)) = regs else {
            return false;
        };
        if is(label, "Multiply") || is(label, "_Multiply") {
            matches!(de.to_be_bytes()[0], 1 | 2)
        } else if label == "Bankswitch" {
            // ETAP R13: `callfar _Multiply` (HL = adres `_Multiply`, bank $0D) z licznikiem pętli w D.
            hl == MULTIPLY_FAR_ADDRESS && matches!(de.to_be_bytes()[0], 1 | 2)
        } else if is(label, "Divide") || is(label, "_Divide") {
            hl != W_DAMAGE && hl != W_DAMAGE + 1
        } else {
            false
        }
    })
}

/// `RandomizeDamage`: obrażenia ≥ 2 × los z 217–255 / 255.
async fn randomize_damage(gb: &mut Gb) {
    let damage = gb.r16be(W_DAMAGE);
    if damage < 2 {
        return;
    }
    let r = loop {
        // Pętla trwa (`callfar Random`): VBlank może wypaść między losowaniami (w testach — wyrocznia z trace'u).
        if gb.random_needs_vblank() {
            gb.apply_random_interrupt();
            work_vblank(gb, false).await;
        }
        let r = battle_random(gb).rotate_right(1);
        if r >= 217 {
            break r;
        }
    };
    let value = u32::from(damage) * u32::from(r) / 255;
    // `Multiply` i `Divide` (`callfar`) po pętli też bywają przerwane przez VBlank (przed zapisem `wDamage`); gdy
    // wyrocznia wskazuje `CalcHitChance`, VBlank wypada dopiero tam (ETAP R11, [`execute_move_tail`]).
    if gb.random_needs_vblank() && !hit_chance_vblank(gb) {
        work_vblank(gb, false).await;
    }
    gb.w16be(W_DAMAGE, u16::try_from(value & 0xFFFF).unwrap_or(0));
}

/// `MoveHitTest`: Dream Eater na nieśpiącego, Swift, Substitute, Fly/Dig, Mist, X Accuracy, potem celność
/// skalowana stopniami (`CalcHitChance`) wobec `BattleRandom`.
pub(crate) fn move_hit_test(gb: &mut Gb) {
    let enemy = enemy_turn(gb);
    let (target_status1, target_status) = if enemy {
        (W_PLAYER_BATTLE_STATUS1, W_BATTLE_MON_STATUS)
    } else {
        (W_ENEMY_BATTLE_STATUS1, W_ENEMY_MON_STATUS)
    };
    let effect = move_effect(gb);
    let missed = 'test: {
        if effect == DREAM_EATER_EFFECT && gb.r8(target_status) & SLP_MASK == 0 {
            break 'test true;
        }
        if effect == SWIFT_EFFECT {
            return;
        }
        let substitute = bit(
            gb,
            if enemy {
                W_PLAYER_BATTLE_STATUS2
            } else {
                W_ENEMY_BATTLE_STATUS2
            },
            HAS_SUBSTITUTE_UP,
        );
        if substitute && (effect == DRAIN_HP_EFFECT || effect == DREAM_EATER_EFFECT) {
            break 'test true;
        }
        if bit(gb, target_status1, INVULNERABLE) {
            break 'test true;
        }
        let mist = (ATTACK_DOWN1_EFFECT..=HAZE_EFFECT).contains(&effect)
            || (ATTACK_DOWN2_EFFECT..=REFLECT_EFFECT).contains(&effect);
        let target_status2 = if enemy {
            W_PLAYER_BATTLE_STATUS2
        } else {
            W_ENEMY_BATTLE_STATUS2
        };
        if mist && bit(gb, target_status2, PROTECTED_BY_MIST) {
            break 'test true;
        }
        let own_status2 = if enemy {
            W_ENEMY_BATTLE_STATUS2
        } else {
            W_PLAYER_BATTLE_STATUS2
        };
        if bit(gb, own_status2, USING_X_ACCURACY) {
            return;
        }
        calc_hit_chance(gb);
        let accuracy = gb.r8(move_data(gb) + MOVE_ACCURACY);
        battle_random(gb) >= accuracy
    };
    if missed {
        gb.w16be(W_DAMAGE, 0);
        gb.w8(W_MOVE_MISSED, 1);
        let status1 = if enemy {
            W_ENEMY_BATTLE_STATUS1
        } else {
            W_PLAYER_BATTLE_STATUS1
        };
        set_bit(gb, status1, USING_TRAPPING_MOVE, false);
    }
}

/// `CalcHitChance`: celność × współczynnik celności atakującego × współczynnik (14 − unik obrońcy), najmniej 1,
/// najwyżej 255.
fn calc_hit_chance(gb: &mut Gb) {
    let enemy = enemy_turn(gb);
    let (accuracy_mod, evasion_mod) = if enemy {
        (gb.r8(W_ENEMY_MON_ACCURACY_MOD), gb.r8(W_PLAYER_MON_EVASION_MOD))
    } else {
        (gb.r8(W_PLAYER_MON_ACCURACY_MOD), gb.r8(W_ENEMY_MON_EVASION_MOD))
    };
    let at = move_data(gb) + MOVE_ACCURACY;
    let mut value = u32::from(gb.r8(at));
    for modifier in [accuracy_mod, 14_u8.wrapping_sub(evasion_mod)] {
        let [num, den] = gb
            .data
            .battle
            .stat_mod_ratios
            .get(usize::from(modifier.wrapping_sub(1)))
            .copied()
            .unwrap_or([1, 1]);
        value = (value & 0xFF_FFFF) * u32::from(num);
        value = value.checked_div(u32::from(den)).unwrap_or(0);
        if value.trailing_zeros() >= 16 {
            value = 1;
        }
    }
    let result = if value & 0xFF00 != 0 {
        0xFF
    } else {
        u8::try_from(value & 0xFF).unwrap_or(0xFF)
    };
    gb.w8(at, result);
}

/// Obrażenia dla celu (`ApplyAttackToEnemyPokemon`/`…PlayerPokemon`): Super Fang, Seismic Toss/Night Shade,
/// `SonicBoom`, Dragon Rage, Psywave, OHKO, potem odjęcie HP, animacja paska i oba HUD-y.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `ApplyAttackToEnemyPokemon`, `ApplyDamageToEnemyPokemon`, `ApplyAttackToPlayerPokemon`,
/// `ApplyDamageToPlayerPokemon`, `ApplyAttackTo*PokemonDone`.
///
/// # Errors
/// Soft reset w tekstach `AttackSubstitute`.
async fn apply_attack(gb: &mut Gb) -> GameResult {
    let enemy = enemy_turn(gb);
    let data = move_data(gb);
    let effect = gb.r8(data + MOVE_EFFECT);
    let (target_hp, own_level) = if enemy {
        (W_BATTLE_MON_HP, W_ENEMY_MON_LEVEL)
    } else {
        (W_ENEMY_MON_HP, W_BATTLE_MON_LEVEL)
    };
    if effect == SUPER_FANG_EFFECT {
        let half = gb.r16be(target_hp) >> 1;
        gb.w16be(W_DAMAGE, half.max(1));
    } else if effect == SPECIAL_DAMAGE_EFFECT {
        let level = gb.r8(own_level);
        let id = gb.r8(data);
        let b = if id == SEISMIC_TOSS || id == NIGHT_SHADE {
            level
        } else if id == SONICBOOM {
            20
        } else if id == DRAGON_RAGE {
            40
        } else {
            let limit = level.wrapping_add(level >> 1);
            loop {
                let r = battle_random(gb);
                if r != 0 && r < limit {
                    break r;
                }
            }
        };
        gb.w16be(W_DAMAGE, u16::from(b));
    } else if effect != OHKO_EFFECT && gb.r8(data + MOVE_POWER) == 0 {
        draw_huds_and_hp_bars(gb).await;
        return Ok(());
    }
    apply_damage_to_pokemon(gb, enemy).await
}

/// Odejmuje `wDamage` od HP Pokémona gracza (`to_player`) albo przeciwnika (przy przekroczeniu HP `wDamage` = HP
/// sprzed ataku), animuje pasek i rysuje oba HUD-y; cel z zastępcą — [`attack_substitute`].
///
/// # Źródło asm
/// `engine/battle/core.asm` → `ApplyDamageToEnemyPokemon`, `ApplyDamageToPlayerPokemon`,
/// `ApplyAttackToEnemyPokemonDone`, `ApplyAttackToPlayerPokemonDone`.
///
/// # Errors
/// Soft reset w tekstach `AttackSubstitute`.
pub(super) async fn apply_damage_to_pokemon(gb: &mut Gb, to_player: bool) -> GameResult {
    let (target_hp, target_max) = if to_player {
        (W_BATTLE_MON_HP, W_BATTLE_MON_MAX_HP)
    } else {
        (W_ENEMY_MON_HP, W_ENEMY_MON_MAX_HP)
    };
    let damage = gb.r16be(W_DAMAGE);
    if damage == 0 {
        draw_huds_and_hp_bars(gb).await;
        return Ok(());
    }
    let substitute = bit(
        gb,
        if to_player {
            W_PLAYER_BATTLE_STATUS2
        } else {
            W_ENEMY_BATTLE_STATUS2
        },
        HAS_SUBSTITUTE_UP,
    );
    if substitute {
        return attack_substitute(gb).await;
    }
    let old = gb.r16be(target_hp);
    gb.w8(W_HP_BAR_OLD_HP, old.to_le_bytes()[0]);
    gb.w8(W_HP_BAR_OLD_HP + 1, old.to_le_bytes()[1]);
    let new = old.checked_sub(damage).unwrap_or_else(|| {
        gb.w16be(W_DAMAGE, old);
        0
    });
    gb.w16be(target_hp, new);
    let max = gb.r16be(target_max);
    gb.w8(W_HP_BAR_MAX_HP, max.to_le_bytes()[0]);
    gb.w8(W_HP_BAR_MAX_HP + 1, max.to_le_bytes()[1]);
    gb.w8(W_HP_BAR_NEW_HP, new.to_le_bytes()[0]);
    gb.w8(W_HP_BAR_NEW_HP + 1, new.to_le_bytes()[1]);
    let (hl, kind) = if to_player {
        (coord(10, 9), 1)
    } else {
        (coord(2, 2), 0)
    };
    gb.w8(W_HP_BAR_TYPE, kind);
    update_hp_bar2(gb, hl).await;
    draw_huds_and_hp_bars(gb).await;
    Ok(())
}

/// Obrażenia trafiają w zastępcę strony przeciwnej do `hWhoseTurn`: „The SUBSTITUTE took damage…”; obrażenia ponad
/// $FF albo większe od jego HP — „…SUBSTITUTE broke!”, zjazd zastępcy, wyzerowany efekt ruchu atakującego i HUD-y.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `AttackSubstitute` (`.applyDamageToSubstitute`, `.substituteBroke`, `.nullifyEffect`),
/// `SubstituteTookDamageText`, `SubstituteBrokeText`.
///
/// # Zgodność ze sprzętem
/// Jak w oryginale: zastępca wybierany według `hWhoseTurn`, więc rana w siebie i odrzut Jump Kick trafiają
/// w zastępcę przeciwnika; po zniszczeniu `wDamage` się nie zmienia; HP zastępcy równe obrażeniom daje zastępcę
/// z 0 HP (`ret nc`), bez rysowania HUD-ów.
///
/// # Errors
/// Soft reset w tekstach.
async fn attack_substitute(gb: &mut Gb) -> GameResult {
    print_far(gb, &["_SubstituteTookDamageText"]).await?;
    let (substitute_hp, status2) = if gb.r8(H_WHOSE_TURN) == 0 {
        (W_ENEMY_SUBSTITUTE_HP, W_ENEMY_BATTLE_STATUS2)
    } else {
        (W_PLAYER_SUBSTITUTE_HP, W_PLAYER_BATTLE_STATUS2)
    };
    let [high, low] = gb.r16be(W_DAMAGE).to_be_bytes();
    if high == 0 {
        let (left, broke) = gb.r8(substitute_hp).overflowing_sub(low);
        gb.w8(substitute_hp, left);
        if !broke {
            return Ok(());
        }
    }
    let value = gb.r8(status2);
    gb.w8(status2, value & !(1 << HAS_SUBSTITUTE_UP));
    print_far(gb, &["_SubstituteBrokeText"]).await?;
    hide_substitute_show_mon_anim_turn_flipped(gb).await;
    let effect = if gb.r8(H_WHOSE_TURN) == 0 {
        W_PLAYER_MOVE_EFFECT
    } else {
        W_ENEMY_MOVE_EFFECT
    };
    gb.w8(effect, 0);
    draw_huds_and_hp_bars(gb).await;
    Ok(())
}

/// `PrintCriticalOHKOText`: „Critical hit!” / „One-hit KO!”, potem zawsze 20 klatek.
async fn print_critical_ohko_text(gb: &mut Gb) -> GameResult {
    match gb.r8(W_CRITICAL_HIT_OR_OHKO) {
        0 => {}
        1 => {
            print_far(gb, &["_CriticalHitText"]).await?;
            gb.w8(W_CRITICAL_HIT_OR_OHKO, 0);
        }
        _ => {
            print_far(gb, &["_OHKOText"]).await?;
            gb.w8(W_CRITICAL_HIT_OR_OHKO, 0);
        }
    }
    delay_frames(gb, 20).await;
    Ok(())
}

/// `DisplayEffectiveness`: „It's super effective!” / „It's not very effective…”.
///
/// # Źródło asm
/// `engine/battle/display_effectiveness.asm`.
async fn display_effectiveness(gb: &mut Gb) -> GameResult {
    let m = gb.r8(W_DAMAGE_MULTIPLIERS) & 0x7F;
    if m == EFFECTIVE {
        return Ok(());
    }
    let text = if m > EFFECTIVE {
        "_SuperEffectiveText"
    } else {
        "_NotVeryEffectiveText"
    };
    print_far(gb, &[text]).await
}

/// `HandleExplodingAnimation`: po animacji Selfdestruct / Explosion trafiającej cel (nie w Fly/Dig, nie typu GHOST)
/// dodatkowa animacja `MEGA_PUNCH` z potrząsaniem (`ANIMATIONTYPE_SHAKE_SCREEN_HORIZONTALLY_LIGHT`).
///
/// # Zgodność ze sprzętem
/// W turze przeciwnika sprawdzany jest `wEnemyBattleStatus1` (błąd oryginału: status atakującego, nie celu).
async fn handle_exploding_animation(gb: &mut Gb) {
    let (types, id) = if enemy_turn(gb) {
        (W_BATTLE_MON_TYPE, gb.r8(W_ENEMY_MOVE_NUM))
    } else {
        (W_ENEMY_MON_TYPE, gb.r8(W_PLAYER_MOVE_NUM))
    };
    if id != SELFDESTRUCT && id != EXPLOSION {
        return;
    }
    if bit(gb, W_ENEMY_BATTLE_STATUS1, INVULNERABLE)
        || gb.r8(types) == GHOST
        || gb.r8(types + 1) == GHOST
        || gb.r8(W_MOVE_MISSED) != 0
    {
        return;
    }
    gb.w8(W_ANIMATION_TYPE, ANIM_SHAKE_SCREEN_HORIZONTALLY_LIGHT);
    play_move_animation(gb, ANIM_SHAKE_SCREEN_HORIZONTALLY_LIGHT).await; // MEGA_PUNCH
}

/// `PrintMoveFailureText`: „X's attack missed!” / „It doesn't affect…” / „Unaffected”; po chybionym Jump Kick /
/// Hi Jump Kick tekst „kept going and crashed!”, potrząsanie i 1 HP obrażeń dla atakującego.
///
/// # Zgodność ze sprzętem
/// `wDamage` jest już 0, więc odrzut zawsze wynosi 1 (zamiast 1/8 obrażeń — błąd oryginału); obrażenia przez
/// `ApplyDamageTo…Pokemon` atakującego bez zamiany tury.
async fn print_move_failure_text(gb: &mut Gb) -> GameResult {
    let text = if gb.r8(W_DAMAGE_MULTIPLIERS).trailing_zeros() >= 7 {
        "_DoesntAffectMonText"
    } else if gb.r8(W_CRITICAL_HIT_OR_OHKO) == 0xFF {
        "_UnaffectedText"
    } else {
        "_AttackMissedText"
    };
    print_far(gb, &[text]).await?;
    gb.w8(W_CRITICAL_HIT_OR_OHKO, 0);
    if move_effect(gb) != crate::engine::battle::consts::JUMP_KICK_EFFECT {
        return Ok(());
    }
    let damage = gb.r16be(W_DAMAGE) >> 3;
    gb.w16be(W_DAMAGE, if damage == 0 { 1 } else { damage });
    print_far(gb, &["_KeptGoingAndCrashedText"]).await?;
    crate::engine::battle::animations::shake_screen_horizontally(gb, 4).await;
    let enemy = enemy_turn(gb);
    apply_damage_to_pokemon(gb, !enemy).await
}

/// Omdlenie przeciwnika: zsunięcie obrazka, tekst, doświadczenie; w walce z trenerem następny Pokémon trenera albo
/// zwycięstwo; `true` = walka trwa dalej (`MainInBattleLoop`).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `HandleEnemyMonFainted` (`AnyEnemyPokemonAliveCheck`, `TrainerBattleVictory`,
/// `.skipReplacingBattleMon`, `ReplaceFaintedEnemyMon`), [`faint_enemy_pokemon`].
///
/// # Errors
/// Soft reset w tekstach.
async fn handle_enemy_mon_fainted(gb: &mut Gb) -> GameResult<bool> {
    gb.w8(crate::ram::W_IN_HANDLE_PLAYER_MON_FAINTED, 0);
    faint_enemy_pokemon(gb).await?;
    if !super::any_party_alive(gb) {
        handle_player_black_out(gb).await?;
        return Ok(false);
    }
    if gb.r16be(W_BATTLE_MON_HP) != 0 {
        crate::engine::battle::core::draw_player_hud_and_hp_bar_at(gb, HudVblank::PlayerHpLength).await;
    }
    if gb.r8(W_IS_IN_BATTLE) == 1 {
        return Ok(false);
    }
    if !super::any_enemy_pokemon_alive_check(gb) {
        trainer_battle_victory(gb).await?;
        return Ok(false);
    }
    if gb.r16be(W_BATTLE_MON_HP) == 0 {
        // `DoUseNextMonDialogue` — w walce z trenerem bez pytania (wywołanie zbędne, jak w oryginale).
        if do_use_next_mon_dialogue(gb).await? {
            return Ok(false);
        }
        choose_next_mon(gb).await?;
    }
    // .skipReplacingBattleMon
    gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 1);
    replace_fainted_enemy_mon(gb).await?;
    gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
    Ok(true)
}

/// Następny Pokémon trenera: kolor paska HP, Poké Balle przeciwnika, `EnemySendOut`, zerowanie ruchu i oceny AI.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `ReplaceFaintedEnemyMon` (`GetBattleHealthBarColor`, `DrawEnemyPokeballs`,
/// `EnemySendOut`, `wEnemyMoveNum`, `wActionResultOrTookBattleTurn`, `wAILayer2Encouragement` = 0).
///
/// # Uproszczenia
/// Walka przez kabel (ucieczka przeciwnika) nie istnieje.
///
/// # Errors
/// Soft reset w tekstach i menu.
async fn replace_fainted_enemy_mon(gb: &mut Gb) -> GameResult {
    let color = crate::engine::gfx::hp_bar::get_health_bar_color(0x30);
    gb.w8(crate::ram::W_ENEMY_HP_BAR_COLOR, color);
    crate::engine::battle::draw_hud_pokeball_gfx::draw_enemy_pokeballs(gb).await;
    super::enemy_send_out(gb).await?;
    gb.w8(crate::ram::W_ENEMY_MOVE_NUM, 0);
    gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
    gb.w8(crate::ram::W_AI_LAYER2_ENCOURAGEMENT, 0);
    Ok(())
}

/// Zwycięstwo nad trenerem: „X defeated Y!”, obrazek trenera wjeżdża, tekst trenera po walce, nagroda
/// do `wPlayerMoney`.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `TrainerBattleVictory` (`EndLowHealthAlarm`, `PlayBattleVictoryMusic`,
/// `TrainerDefeatedText`, `ScrollTrainerPicAfterBattle`, `DelayFrames 40`, `PrintEndBattleText`,
/// `MoneyForWinningText`, `AddBCDPredef`).
///
/// # Uproszczenia
/// Muzyka nie gra (tylko `SFX_STOP_ALL_MUSIC` i `Delay3` z `PlayBattleVictoryMusic`); `BIT_NO_MAP_MUSIC` po
/// ostatniej walce z rywalem ustawiany jak w asm.
///
/// # Errors
/// Soft reset w tekstach.
async fn trainer_battle_victory(gb: &mut Gb) -> GameResult {
    end_low_health_alarm(gb);
    if gb.r8(crate::ram::W_TRAINER_CLASS) == crate::engine::battle::get_trainer_name::RIVAL3 {
        gb.wram.status_flags7 |= 1 << crate::hw::BIT_NO_MAP_MUSIC;
    }
    play_battle_victory_music(gb).await;
    print_far(gb, &["_TrainerDefeatedText"]).await?;
    crate::engine::battle::scroll_draw_trainer_pic::scroll_trainer_pic_after_battle(gb).await;
    delay_frames(gb, 40).await;
    crate::home::trainers::print_end_battle_text(gb).await?;
    print_far(gb, &["_MoneyForWinningText"]).await?;
    crate::engine::math::bcd::add_bcd(
        gb,
        crate::ram::W_PLAYER_MONEY + 2,
        crate::ram::W_AMOUNT_MONEY_WON + 2,
        3,
    );
    Ok(())
}

/// `EndLowHealthAlarm`: alarm wyłączony do końca walki, kanał 5 zerowany (koniec bieżącego efektu).
fn end_low_health_alarm(gb: &mut Gb) {
    gb.w8(crate::ram::W_LOW_HEALTH_ALARM, 0);
    gb.w8(crate::ram::W_CHANNEL_SOUND_IDS + 4, 0);
    // Wyzerowany kanał 5 kończy efekt (np. `SFX_PRESS_AB` po tekście tuż przed omdleniem; ETAP R12).
    gb.sound_end = gb.sound_end.min(gb.frame);
    gb.w8(crate::ram::W_LOW_HEALTH_ALARM_DISABLED, 1);
}

/// `PlayBattleVictoryMusic`: `SFX_STOP_ALL_MUSIC` po bieżącym efekcie, `PlayMusic`, `Delay3` (muzyka nie gra).
///
/// # Zgodność ze sprzętem
/// Start muzyki (`Audio2_PlaySound.playMusic`) bywa przerwany przez VBlank — w testach z wyroczni `# pc`
/// (ETAP R24), w grze bez.
async fn play_battle_victory_music(gb: &mut Gb) {
    crate::home::audio::wait_for_sound_to_finish(gb).await;
    gb.sound_end = gb.frame; // SFX_STOP_ALL_MUSIC
    crate::audio::engine_2::audio2_play_sound(gb, crate::audio::engine_2::SFX_STOP_ALL_MUSIC);
    crate::home::update_sprites::work_vblank_at(gb, "Audio2_PlaySound", false).await;
    delay3(gb).await;
}

/// Omdlenie przeciwnika: zerowanie stanów, zsunięcie obrazka, muzyka zwycięstwa, przy omdlałym Pokémonie gracza —
/// [`remove_fainted_player_mon`]; gdy drużyna żyje — tekst i doświadczenie.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `FaintEnemyPokemon` (`.wild`, `.wild_win`, `.sfxplayed`, `.playermonnotfaint`,
/// `.giveExpToMonsThatFought`, `.halveExpDataLoop`, `.gainExpFlagsLoop` — EXP. ALL, ETAP R39).
///
/// # Errors
/// Soft reset w tekstach.
async fn faint_enemy_pokemon(gb: &mut Gb) -> GameResult {
    use crate::ram::{
        W_BATTLE_RESULT, W_ENEMY_DISABLED_MOVE_NUMBER, W_ENEMY_MON_MINIMIZED, W_ENEMY_STATS_TO_DOUBLE,
    };
    read_player_mon_cur_hp_and_status(gb);
    let wild = gb.r8(W_IS_IN_BATTLE) == 1;
    if !wild {
        let pos = u16::from(gb.r8(crate::ram::W_ENEMY_MON_PARTY_POS));
        gb.w16be(crate::ram::W_ENEMY_MON1_HP.wrapping_add(pos * 44), 0);
    }
    set_bit(gb, W_PLAYER_BATTLE_STATUS1, ATTACKING_MULTIPLE_TIMES, false);
    gb.w8(crate::ram::W_PLAYER_BIDE_ACCUMULATED_DAMAGE, 0);
    gb.fill_mem(W_ENEMY_STATS_TO_DOUBLE, 5, 0);
    gb.w8(W_ENEMY_DISABLED_MOVE, 0);
    gb.w8(W_ENEMY_DISABLED_MOVE_NUMBER, 0);
    gb.w8(W_ENEMY_MON_MINIMIZED, 0);
    gb.fill_mem(W_PLAYER_USED_MOVE, 2, 0);
    slide_down_fainted_mon_pic(gb, coord(12, 5), coord(12, 6)).await?;
    crate::home::text::clear_screen_area(gb, coord(0, 0), 4, 11);
    if wild {
        // .wild_win: EndLowHealthAlarm, PlayBattleVictoryMusic
        end_low_health_alarm(gb);
        play_battle_victory_music(gb).await;
    } else {
        // Walka z trenerem: `SFX_FAINT_FALL` (czekanie na koniec na kanale 5), potem `SFX_FAINT_THUD`.
        gb.w8(crate::ram::W_FREQUENCY_MODIFIER, 0);
        gb.w8(crate::ram::W_TEMPO_MODIFIER, 0);
        let fall = gb.data.battle.sfx.id("SFX_FAINT_FALL").unwrap_or(0);
        crate::home::audio::wait_for_sound_to_finish(gb).await;
        crate::home::audio::play_sound_id(gb, fall);
        while gb.r8(crate::ram::W_CHANNEL_SOUND_IDS + 4) == fall {
            crate::home::vblank::vblank_interrupt(gb).await;
        }
        if let Some(thud) = gb.data.battle.sfx.id("SFX_FAINT_THUD") {
            crate::home::audio::play_sound_id(gb, thud);
        }
        crate::home::audio::wait_for_sound_to_finish(gb).await;
    }
    // .sfxplayed: muzyka zwycięstwa gra także wtedy, gdy Pokémon gracza też omdlał (błąd oryginału).
    if gb.r16be(W_BATTLE_MON_HP) == 0 && gb.r8(crate::ram::W_IN_HANDLE_PLAYER_MON_FAINTED) == 0 {
        remove_fainted_player_mon(gb).await?;
    }
    if !super::any_party_alive(gb) {
        return Ok(());
    }
    print_far(gb, &["_EnemyMonFaintedText"]).await?;
    print_empty_string(gb).await?;
    save_screen_tiles_to_buffer1(gb);
    gb.w8(W_BATTLE_RESULT, 0);
    // ETAP R39: EXP. ALL — połowa EXP i punktów statystyk dla walczących, druga połowa dla całej drużyny.
    let exp_all = crate::home::map_objects::is_item_in_bag(gb, EXP_ALL);
    if exp_all {
        for i in 0..7 {
            let at = crate::ram::W_ENEMY_MON_BASE_STATS + i;
            gb.w8(at, gb.r8(at) >> 1);
        }
    }
    gb.w8(crate::ram::W_BOOST_EXP_BY_EXP_ALL, 0);
    crate::engine::battle::experience::gain_experience(gb).await?;
    if !exp_all {
        return Ok(());
    }
    gb.w8(crate::ram::W_BOOST_EXP_BY_EXP_ALL, 1);
    let count = gb.r8(crate::ram::W_PARTY_COUNT);
    let flags = (0..count).fold(0_u8, |b, _| b << 1 | 1);
    gb.w8(crate::ram::W_PARTY_GAIN_EXP_FLAGS, flags);
    crate::engine::battle::experience::gain_experience(gb).await
}

/// `EXP_ALL`.
const EXP_ALL: u8 = 0x4B;

/// Omdlenie Pokémona gracza: [`remove_fainted_player_mon`], porażka, gdy nikt w drużynie nie ma HP, przy
/// jednoczesnym omdleniu przeciwnika w dzikiej walce — koniec walki, inaczej „Use next #MON?” i wybór następnego
/// Pokémona; `true` = walka trwa dalej (`MainInBattleLoop`).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `HandlePlayerMonFainted` (`.doUseNextMonDialogue`), [`do_use_next_mon_dialogue`],
/// [`choose_next_mon`].
///
/// W walce z trenerem przy omdleniu obu Pokémonów — zwycięstwo albo następny Pokémon trenera (ETAP R24).
///
/// # Errors
/// Soft reset w tekstach i menu.
pub(crate) async fn handle_player_mon_fainted(gb: &mut Gb) -> GameResult<bool> {
    gb.w8(crate::ram::W_IN_HANDLE_PLAYER_MON_FAINTED, 1);
    remove_fainted_player_mon(gb).await?;
    if !super::any_party_alive(gb) {
        handle_player_black_out(gb).await?;
        return Ok(false);
    }
    if gb.r16be(W_ENEMY_MON_HP) == 0 {
        faint_enemy_pokemon(gb).await?;
        if gb.r8(W_IS_IN_BATTLE) == 1 {
            return Ok(false);
        }
        if !super::any_enemy_pokemon_alive_check(gb) {
            trainer_battle_victory(gb).await?;
            return Ok(false);
        }
    }
    if do_use_next_mon_dialogue(gb).await? {
        return Ok(false);
    }
    if choose_next_mon(gb).await? {
        return Ok(true);
    }
    // Przeciwnik też omdlał: następny Pokémon trenera.
    gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 1);
    replace_fainted_enemy_mon(gb).await?;
    gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
    Ok(true)
}

/// „Use next #MON?” z YES/NO w dzikiej walce; NO — próba ucieczki ze szybkością pierwszego Pokémona drużyny;
/// `true` = ucieczka udana.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `DoUseNextMonDialogue` (`PrintEmptyString`, `SaveScreenTilesToBuffer1`, walka
/// z trenerem bez pytania, `UseNextMonText`, `.displayYesNoBox` w (13, 9), `.tryRunning` z `wPartyMon1Speed`).
///
/// # Zgodność ze sprzętem
/// Ucieczka liczy szybkość pierwszego Pokémona drużyny, nie omdlałego (błąd oryginału).
///
/// # Errors
/// Soft reset w tekstach i menu.
async fn do_use_next_mon_dialogue(gb: &mut Gb) -> GameResult<bool> {
    print_empty_string(gb).await?;
    save_screen_tiles_to_buffer1(gb);
    if gb.r8(W_IS_IN_BATTLE) != 1 {
        return Ok(false);
    }
    print_far(gb, &["_UseNextMonText"]).await?;
    loop {
        gb.wram.text_box_id = crate::hw::TWO_OPTION_MENU;
        let no = crate::home::yes_no::display_two_option_menu(gb, coord(13, 9), 10, 14).await?;
        if !no {
            return Ok(false);
        }
        if gb.wram.current_menu_item != 0 {
            return super::try_running_from_battle(gb, crate::ram::W_PARTY_MON1_SPEED).await;
        }
    }
}

/// Menu drużyny „Bring out which #MON?” do wyboru zdrowego Pokémona i jego wypuszczenie; `true` = przeciwnik ma HP.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `ChooseNextMon` (`BATTLE_PARTY_MENU`, `.checkIfMonChosen`, `.goBackToPartyMenu`,
/// `.monChosen` z `HasMonFainted`, `.notLinkBattle`: flagi doświadczenia, `LoadBattleMonFromParty`,
/// `GBPalWhiteOut`, `LoadHudTilePatterns`, `LoadScreenTilesFromBuffer1`, `GBPalNormal`, `SendOutMon`).
///
/// # Uproszczenia
/// Walka przez kabel (`LinkBattleExchangeData`) — nie ma walk przez kabel.
///
/// # Errors
/// Soft reset w tekstach i menu.
async fn choose_next_mon(gb: &mut Gb) -> GameResult<bool> {
    gb.w8(
        crate::ram::W_PARTY_MENU_TYPE_OR_MESSAGE_ID,
        crate::engine::menus::party_menu::BATTLE_PARTY_MENU,
    );
    let mut chosen = crate::home::pokemon::display_party_menu(gb).await?;
    loop {
        if chosen && !super::has_mon_fainted(gb).await? {
            break;
        }
        chosen = crate::home::pokemon::go_back_to_party_menu(gb).await?;
    }
    gb.w8(W_ACTION_RESULT_OR_TOOK_BATTLE_TURN, 0);
    crate::home::clear_sprites::clear_sprites(gb);
    let which = gb.wram.which_pokemon;
    gb.w8(W_PLAYER_MON_NUMBER, which);
    for flags in [
        crate::ram::W_PARTY_GAIN_EXP_FLAGS,
        crate::ram::W_PARTY_FOUGHT_CURRENT_ENEMY_FLAGS,
    ] {
        super::flag_set(gb, flags, which);
    }
    super::load_battle_mon_from_party(gb);
    crate::home::palettes::gb_pal_white_out(gb);
    super::load_hud_tile_patterns(gb).await;
    crate::home::copy2::load_screen_tiles_from_buffer1(gb);
    crate::home::palettes::gb_pal_normal(gb);
    super::send_out_mon(gb).await?;
    Ok(gb.r16be(W_ENEMY_MON_HP) != 0)
}

/// Zeruje flagi omdlałego Pokémona gracza, wyłącza alarm niskiego HP, zsuwa obrazek; przy wywołaniu z
/// [`handle_player_mon_fainted`] — krzyk i „X fainted!”.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `RemoveFaintedPlayerMon` (`FlagActionPredef` z `FLAG_RESET`, `.skipWaitForSound`,
/// `ClearScreenArea`, `SlideDownFaintedMonPic`, `PlayCry`, `PlayerMonFaintedText`).
///
/// # Zgodność ze sprzętem
/// Rejestr `a` po teście alarmu trafia do `wEnemyBideAccumulatedDamage` i `wBattleMonStatus`: wartość
/// `wLowHealthAlarm` (bit 7 = 0, zwykle 0), a przy włączonym alarmie `$80` (`WaitForSoundToFinish` wraca od razu
/// z `and $80`) — jak w oryginale.
///
/// # Errors
/// Soft reset w tekście.
async fn remove_fainted_player_mon(gb: &mut Gb) -> GameResult {
    use crate::ram::{
        W_BATTLE_RESULT, W_ENEMY_BIDE_ACCUMULATED_DAMAGE, W_LOW_HEALTH_ALARM, W_PARTY_GAIN_EXP_FLAGS,
    };
    let which = gb.r8(W_PLAYER_MON_NUMBER);
    let at = W_PARTY_GAIN_EXP_FLAGS.wrapping_add(u16::from(which / 8));
    let flags = gb.r8(at) & !(1 << (which % 8));
    gb.w8(at, flags);
    set_bit(gb, W_ENEMY_BATTLE_STATUS1, ATTACKING_MULTIPLE_TIMES, false);
    let mut a = gb.r8(W_LOW_HEALTH_ALARM);
    if a & 0x80 != 0 {
        gb.w8(W_LOW_HEALTH_ALARM, 0xFF); // DISABLE_LOW_HEALTH_ALARM
        crate::home::audio::wait_for_sound_to_finish(gb).await;
        a = 0x80;
    }
    gb.w8(W_ENEMY_BIDE_ACCUMULATED_DAMAGE, a);
    gb.w8(W_ENEMY_BIDE_ACCUMULATED_DAMAGE + 1, a);
    gb.w8(W_BATTLE_MON_STATUS, a);
    read_player_mon_cur_hp_and_status(gb);
    crate::home::text::clear_screen_area(gb, coord(9, 7), 5, 11);
    slide_down_fainted_mon_pic(gb, coord(1, 10), coord(1, 11)).await?;
    gb.w8(W_BATTLE_RESULT, 1);
    if gb.r8(crate::ram::W_IN_HANDLE_PLAYER_MON_FAINTED) == 0 {
        return Ok(());
    }
    let species = gb.r8(W_BATTLE_MON_SPECIES);
    crate::home::pokemon::play_cry_in_battle(gb, species, true).await;
    print_far(gb, &["_PlayerMonFaintedText"]).await
}

/// Koniec drużyny: „X is out of useable #MON! X blacked out!”, zejście z roweru na stałe, czyszczenie ekranu.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `HandlePlayerBlackOut` (`.notRival1Battle`, `.noLinkBattle`; paleta
/// `SET_PAL_BATTLE_BLACK`, `res BIT_ALWAYS_ON_BIKE`, `ClearScreen`).
///
/// Pierwsza walka z rywalem (`OPP_RIVAL1`, ETAP R24): obrazek rywala wjeżdża, „Yeah! Am I great or what?”,
/// w laboratorium Oaka bez porażki.
///
/// # Uproszczenia
/// Walka przez kabel nie istnieje. Paleta SGB — na DMG bez zmian (opcja #25 BEST koloruje obraz po stronie hosta, R34).
///
/// # Errors
/// Soft reset w tekście.
pub(crate) async fn handle_player_black_out(gb: &mut Gb) -> GameResult {
    if gb.r8(crate::ram::W_CUR_OPPONENT) == crate::engine::battle::consts::OPP_RIVAL1 {
        crate::home::text::clear_screen_area(gb, coord(0, 0), 8, 21);
        crate::engine::battle::scroll_draw_trainer_pic::scroll_trainer_pic_after_battle(gb).await;
        delay_frames(gb, 40).await;
        print_far(gb, &["_Rival1WinText"]).await?;
        if gb.wram.cur_map == crate::hw::OAKS_LAB {
            return Ok(());
        }
    }
    crate::home::palettes::run_palette_command(gb);
    print_far(gb, &["_PlayerBlackedOutText2"]).await?;
    gb.wram.status_flags6 &= !(1 << crate::engine::battle::consts::BIT_ALWAYS_ON_BIKE);
    crate::home::copy2::clear_screen(gb).await;
    Ok(())
}

/// `SlideDownFaintedMonPic`: obrazek 7×7 zsuwa się o wiersz 7 razy co 2 klatki (bez opóźnienia liter).
async fn slide_down_fainted_mon_pic(gb: &mut Gb, hl: u16, de: u16) -> GameResult {
    let saved = gb.wram.status_flags5;
    gb.wram.status_flags5 |= 1 << crate::hw::BIT_NO_TEXT_DELAY;
    let spaces = Src::Bytes(
        std::rc::Rc::from(vec![0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x50]),
        0,
    );
    for _ in 0..7 {
        let (mut src, mut dst) = (hl, de);
        for _ in 0..6 {
            for i in 0..7 {
                let byte = crate::home::text::peek(gb, src.wrapping_add(i));
                poke(gb, dst.wrapping_add(i), byte);
            }
            src = src.wrapping_sub(20);
            dst = dst.wrapping_sub(20);
        }
        place_string(gb, spaces.clone(), src.wrapping_add(20)).await?;
        delay_frames(gb, 2).await;
    }
    gb.wram.status_flags5 = saved;
    Ok(())
}
