//! `engine/battle/common_text.asm`: teksty początku walki i wypuszczenia Pokémona (ETAP R9a).

use crate::engine::battle::draw_hud_pokeball_gfx::draw_all_pokeballs;
use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::pokemon::play_cry_in_battle;
use crate::home::text::print_text;

use crate::hw::{POKEMON_TOWER_3F, POKEMON_TOWER_7F};
use crate::mem::Gb;
use crate::ram::{
    W_ENEMY_MON_HP, W_ENEMY_MON_MAX_HP, W_ENEMY_MON_SPECIES2, W_IS_IN_BATTLE, W_LAST_SWITCH_IN_ENEMY_MON_HP,
    W_MOVE_MISSED,
};

/// Krzyk i „Wild X appeared!” (dziki Pokémon) albo „X wants to fight!” (trener) z Poké Ballami drużyny.
///
/// # Źródło asm
/// `engine/battle/common_text.asm` → `PrintBeginningBattleText` (`.notPokemonTower`, `.wildBattle`, `.done`).
///
/// # Uproszczenia
/// Duch w Pokémon Tower (`.pokemonTower`) i walka z trenerem — etapy R22–R25 (zapis w konsoli).
///
/// # Errors
/// Soft reset w tekście.
pub async fn print_beginning_battle_text(gb: &mut Gb) -> GameResult {
    if gb.r8(W_IS_IN_BATTLE) != 1 {
        gb.port
            .log("[R22] tekst początku walki z trenerem — kolejny etap");
        return Ok(());
    }
    let map = gb.wram.cur_map;
    if (POKEMON_TOWER_3F..=POKEMON_TOWER_7F).contains(&map) {
        gb.port.log("[R25] duch w Pokémon Tower — kolejny etap");
    }
    let species = gb.r8(W_ENEMY_MON_SPECIES2);
    play_cry_in_battle(gb, species, false).await;
    let text = if gb.r8(W_MOVE_MISSED) != 0 {
        "_HookedMonAttackedText"
    } else {
        "_WildMonAppearedText"
    };
    draw_all_pokeballs(gb).await;
    let src = far_text(gb, &[text]);
    print_text(gb, src).await
}

/// „Go! / Do it! / Get'm! / The enemy's weak! X!” zależnie od procentu HP przeciwnika.
///
/// # Źródło asm
/// `engine/battle/common_text.asm` → `PrintSendOutMonMessage` (HP × 25 / (maks. HP / 4): ≥ 70 `GoText`,
/// ≥ 40 `DoItText`, ≥ 10 `GetmText`, reszta `EnemysWeakText`; zero HP — `GoText`), `PrintPlayerMon1Text`.
///
/// # Uproszczenia
/// `Multiply`/`Divide` bez zmiennych roboczych HRAM; dzielenie przez 0 (maks. HP < 4) daje 0.
///
/// # Errors
/// Soft reset w tekście.
pub async fn print_send_out_mon_message(gb: &mut Gb) -> GameResult {
    let hp = gb.r16be(W_ENEMY_MON_HP);
    let label = if hp == 0 {
        "_GoText"
    } else {
        gb.w16be(W_LAST_SWITCH_IN_ENEMY_MON_HP, hp);
        let divisor = u32::from((gb.r16be(W_ENEMY_MON_MAX_HP) >> 2) & 0xFF);
        let percent = (u32::from(hp) * 25).checked_div(divisor).unwrap_or(0) & 0xFF;
        match percent {
            70.. => "_GoText",
            40..70 => "_DoItText",
            10..40 => "_GetmText",
            _ => "_EnemysWeakText",
        }
    };
    let src = far_text(gb, &[label, "_PlayerMon1Text"]);
    // `PrintText`: praca od ostatniego `DelayFrame` (zejście gracza, `LoadBattleMonFromParty`) przekracza klatkę —
    // VBlank wypada w rysowaniu ramki (trace `dziki_ucieczka`).
    gb.wram.text_box_id = crate::hw::MESSAGE_BOX;
    crate::home::text::text_box_border(gb, crate::home::text::coord(0, 12), 4, 18);
    crate::home::update_sprites::work_vblank(gb, true).await;
    crate::home::update_sprites::update_sprites_split(gb).await;
    crate::home::palettes::delay3(gb).await;
    crate::home::text::print_text_no_creating_text_box(gb, src).await
}

/// „X enough! / Come back! / OK! / good!” przy zmianie Pokémona, zależnie od procentu HP straconego przez
/// przeciwnika od ostatniego wypuszczenia.
///
/// # Źródło asm
/// `engine/battle/common_text.asm` → `RetreatMon`, `PlayerMon2Text` (`text_asm`: (`wLastSwitchInEnemyMonHP` −
/// HP) × 25 / (maks. HP / 4); 0 — `EnoughText`, < 30 — `ComeBackText`, < 70 — `OKExclamationText`, reszta —
/// `GoodText`; po trzech pierwszych dalej `ComeBackText`).
///
/// # Zgodność ze sprzętem
/// Różnica liczona jest w 16 bitach z przeniesieniem (przy HP większym niż przy wypuszczeniu — wartość
/// przekręcona, jak w oryginale); wynik to najmłodszy bajt ilorazu.
///
/// # Uproszczenia
/// Najstarszy bajt `hMultiplicand` (w asm pozostałość po poprzednim mnożeniu) przyjęty jako 0; dzielenie przez 0
/// (maks. HP < 4) daje 0.
///
/// # Errors
/// Soft reset w tekście.
pub async fn retreat_mon(gb: &mut Gb) -> GameResult {
    let lost = gb
        .r16be(W_LAST_SWITCH_IN_ENEMY_MON_HP)
        .wrapping_sub(gb.r16be(W_ENEMY_MON_HP));
    let divisor = u32::from((gb.r16be(W_ENEMY_MON_MAX_HP) >> 2) & 0xFF);
    let percent = (u32::from(lost) * 25).checked_div(divisor).unwrap_or(0) & 0xFF;
    let parts: &[&str] = match percent {
        0 => &["_PlayerMon2Text", "_EnoughText", "_ComeBackText"],
        1..30 => &["_PlayerMon2Text", "_ComeBackText"],
        30..70 => &["_PlayerMon2Text", "_OKExclamationText", "_ComeBackText"],
        _ => &["_PlayerMon2Text", "_GoodText", "_ComeBackText"],
    };
    let src = far_text(gb, parts);
    print_text(gb, src).await
}
