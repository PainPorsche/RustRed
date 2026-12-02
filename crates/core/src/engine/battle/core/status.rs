//! `engine/battle/core.asm` — statusy w turze (ETAP R11): sprawdzenie statusów przed ruchem
//! (`CheckPlayerStatusConditions`, `CheckEnemyStatusConditions`), obrażenia od dezorientacji
//! (`HandleSelfConfusionDamage`) oraz trucizna, oparzenie i Leech Seed po ruchu (`HandlePoisonBurnLeechSeed`);
//! ETAP R13: Bide, Thrash, wiązanie i Rage w toku (wznowienie tury w innym miejscu).

use super::turn::{
    BRN, CHARGING_UP, CONFUSED, FLINCHED, MOVE_EFFECT, MOVE_POWER, MOVE_TYPE, NEEDS_TO_RECHARGE, PAR, PSN,
    Resume, SEEDED, SLP_MASK, STORING_ENERGY, THRASHING_ABOUT, USING_RAGE, USING_TRAPPING_MOVE,
    apply_damage_to_pokemon, bit, calculate_damage, enemy_turn, get_damage_vars, get_move_name,
    get_move_name_to_string_buffer, print_far, set_bit,
};
use super::{battle_random, draw_huds_and_hp_bars, draw_player_hud_and_hp_bar};
use crate::engine::battle::animations::play_move_animation;
use crate::engine::battle::consts::{
    ABSORB, BADLY_POISONED, BIDE, BURN_PSN_ANIM, CHARGE_EFFECT, CONF_ANIM, CONF_PLAYER_ANIM, FLY_EFFECT,
    POUND, RAGE, SLP_ANIM, SLP_PLAYER_ANIM, STATUS_AFFECTED_ANIM, THRASH,
};
use crate::engine::gfx::hp_bar::update_hp_bar2;
use crate::exec::GameResult;
use crate::home::delay::delay_frames;
use crate::home::text::coord;
use crate::mem::Gb;
use crate::ram::{
    H_WHOSE_TURN, W_ANIMATION_TYPE, W_BATTLE_MON_DEFENSE, W_BATTLE_MON_HP, W_BATTLE_MON_MAX_HP,
    W_BATTLE_MON_STATUS, W_CRITICAL_HIT_OR_OHKO, W_DAMAGE, W_ENEMY_BATTLE_STATUS1, W_ENEMY_BATTLE_STATUS2,
    W_ENEMY_BATTLE_STATUS3, W_ENEMY_BIDE_ACCUMULATED_DAMAGE, W_ENEMY_CONFUSED_COUNTER, W_ENEMY_DISABLED_MOVE,
    W_ENEMY_DISABLED_MOVE_NUMBER, W_ENEMY_MON_DEFENSE, W_ENEMY_MON_HP, W_ENEMY_MON_MAX_HP,
    W_ENEMY_MON_STATUS, W_ENEMY_MOVE_NUM, W_ENEMY_NUM_ATTACKS_LEFT, W_ENEMY_SELECTED_MOVE,
    W_ENEMY_TOXIC_COUNTER, W_ENEMY_USED_MOVE, W_HP_BAR_MAX_HP, W_HP_BAR_NEW_HP, W_HP_BAR_OLD_HP,
    W_HP_BAR_TYPE, W_MOVE_MISSED, W_MOVE_TYPE, W_PLAYER_BATTLE_STATUS1, W_PLAYER_BATTLE_STATUS2,
    W_PLAYER_BATTLE_STATUS3, W_PLAYER_BIDE_ACCUMULATED_DAMAGE, W_PLAYER_CONFUSED_COUNTER,
    W_PLAYER_DISABLED_MOVE, W_PLAYER_DISABLED_MOVE_NUMBER, W_PLAYER_MOVE_NUM, W_PLAYER_NUM_ATTACKS_LEFT,
    W_PLAYER_SELECTED_MOVE, W_PLAYER_TOXIC_COUNTER, W_PLAYER_USED_MOVE,
};

/// `FRZ` (bit statusu).
const FRZ: u8 = 5;
/// `25 percent` (= 25 · 255 / 100): szansa pełnego paraliżu.
const FULLY_PARALYZED_CHANCE: u8 = 63;
/// `50 percent + 1`: dezorientacja rani, gdy `BattleRandom` ≥ tej wartości.
const HURT_ITSELF_THRESHOLD: u8 = 128;
/// Moc ataku w siebie przy dezorientacji.
const SELF_CONFUSION_POWER: u8 = 40;

/// Adresy zmiennych strony, której jest tura (gracz albo przeciwnik).
struct Side {
    /// `wBattleMonStatus` / `wEnemyMonStatus`.
    status: u16,
    /// `w…BattleStatus1`.
    status1: u16,
    /// `w…BattleStatus2`.
    status2: u16,
    /// `w…BattleStatus1` drugiej strony.
    other_status1: u16,
    /// `w…DisabledMove`.
    disabled: u16,
    /// `w…DisabledMoveNumber`.
    disabled_number: u16,
    /// `w…ConfusedCounter`.
    confused_counter: u16,
    /// `w…UsedMove`.
    used_move: u16,
    /// `w…SelectedMove`.
    selected_move: u16,
    /// `w…MoveNum` (dane bieżącego ruchu).
    move_num: u16,
    /// `w…NumAttacksLeft` (licznik Bide, Thrash, wiązania).
    attacks_left: u16,
}

impl Side {
    /// Zmienne gracza (`enemy` = `false`) albo przeciwnika.
    const fn of(enemy: bool) -> Self {
        if enemy {
            Self {
                status: W_ENEMY_MON_STATUS,
                status1: W_ENEMY_BATTLE_STATUS1,
                status2: W_ENEMY_BATTLE_STATUS2,
                other_status1: W_PLAYER_BATTLE_STATUS1,
                disabled: W_ENEMY_DISABLED_MOVE,
                disabled_number: W_ENEMY_DISABLED_MOVE_NUMBER,
                confused_counter: W_ENEMY_CONFUSED_COUNTER,
                used_move: W_ENEMY_USED_MOVE,
                selected_move: W_ENEMY_SELECTED_MOVE,
                move_num: W_ENEMY_MOVE_NUM,
                attacks_left: W_ENEMY_NUM_ATTACKS_LEFT,
            }
        } else {
            Self {
                status: W_BATTLE_MON_STATUS,
                status1: W_PLAYER_BATTLE_STATUS1,
                status2: W_PLAYER_BATTLE_STATUS2,
                other_status1: W_ENEMY_BATTLE_STATUS1,
                disabled: W_PLAYER_DISABLED_MOVE,
                disabled_number: W_PLAYER_DISABLED_MOVE_NUMBER,
                confused_counter: W_PLAYER_CONFUSED_COUNTER,
                used_move: W_PLAYER_USED_MOVE,
                selected_move: W_PLAYER_SELECTED_MOVE,
                move_num: W_PLAYER_MOVE_NUM,
                attacks_left: W_PLAYER_NUM_ATTACKS_LEFT,
            }
        }
    }
}

/// Animacja `id` z `wAnimationType` = 0 (`xor a` / `ld [wAnimationType], a` / `call PlayMoveAnimation`).
async fn play_status_animation(gb: &mut Gb, id: u8) {
    gb.w8(W_ANIMATION_TYPE, 0);
    play_move_animation(gb, id).await;
}

/// Statusy przed ruchem strony `hWhoseTurn`: sen, zamrożenie, uwięzienie, wzdrygnięcie, ładowanie po Hyper Beam,
/// licznik blokady, dezorientacja (z raną w siebie), zablokowany ruch, pełny paraliż, Bide, Thrash, wiązanie
/// i Rage; wynik = miejsce, od którego tura toczy się dalej (`jp hl` w asm).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `CheckPlayerStatusConditions` (`.WakeUp`, `.FrozenCheck`, `.HeldInPlaceCheck`,
/// `.FlinchedCheck`, `.HyperBeamCheck`, `.AnyMoveDisabledCheck`, `.ConfusedCheck`, `.IsConfused`,
/// `.TriedToUseDisabledMoveCheck`, `.ParalysisCheck`, `.MonHurtItselfOrFullyParalysed`, `.FlyOrChargeEffect`,
/// `.BideCheck`, `.ThrashingAboutCheck`, `.MultiturnMoveCheck`, `.RageCheck`, `.returnToHL`),
/// `CheckEnemyStatusConditions` (to samo; przeciwnik śpiący — tekst przed animacją `SLP_ANIM`), `PrintMoveIsDisabledText`.
///
/// # Zgodność ze sprzętem
/// Przy pełnym paraliżu i ranie w siebie animacja `STATUS_AFFECTED_ANIM` zależy od efektu ruchu z poprzedniej tury
/// (`GetCurrentMove` jest dopiero po tym sprawdzeniu) — jak w oryginale.
/// Thrash ustawia numer ruchu THRASH także dla Petal Dance (animacja Thrash), a koniec szału — dezorientację
/// 2–5 tur; licznik wiązania maleje bez sprawdzania zera (koniec w `CheckNumAttacksLeft`) — jak w oryginale.
///
/// # Errors
/// Soft reset w tekstach.
pub(super) async fn check_status_conditions(gb: &mut Gb) -> GameResult<Resume> {
    let enemy = enemy_turn(gb);
    let side = Side::of(enemy);
    let status = gb.r8(side.status);
    if status & SLP_MASK != 0 {
        let left = (status & SLP_MASK).wrapping_sub(1);
        gb.w8(side.status, left);
        if left == 0 {
            print_far(gb, &["_WokeUpText"]).await?;
        } else if enemy {
            print_far(gb, &["_FastAsleepText"]).await?;
            play_status_animation(gb, SLP_ANIM).await;
        } else {
            play_status_animation(gb, SLP_PLAYER_ANIM).await;
            print_far(gb, &["_FastAsleepText"]).await?;
        }
        gb.w8(side.used_move, 0);
        return Ok(Resume::Done);
    }
    if status & (1 << FRZ) != 0 {
        print_far(gb, &["_IsFrozenText"]).await?;
        gb.w8(side.used_move, 0);
        return Ok(Resume::Done);
    }
    if bit(gb, side.other_status1, USING_TRAPPING_MOVE) {
        print_far(gb, &["_CantMoveText"]).await?;
        return Ok(Resume::Done);
    }
    if bit(gb, side.status1, FLINCHED) {
        set_bit(gb, side.status1, FLINCHED, false);
        print_far(gb, &["_FlinchedText"]).await?;
        return Ok(Resume::Done);
    }
    if bit(gb, side.status2, NEEDS_TO_RECHARGE) {
        set_bit(gb, side.status2, NEEDS_TO_RECHARGE, false);
        print_far(gb, &["_MustRechargeText"]).await?;
        return Ok(Resume::Done);
    }
    let disabled = gb.r8(side.disabled);
    if disabled != 0 {
        let left = disabled.wrapping_sub(1);
        gb.w8(side.disabled, left);
        if left.trailing_zeros() >= 4 {
            gb.w8(side.disabled, 0);
            gb.w8(side.disabled_number, 0);
            print_far(gb, &["_DisabledNoMoreText"]).await?;
        }
    }
    if bit(gb, side.status1, CONFUSED) {
        let left = gb.r8(side.confused_counter).wrapping_sub(1);
        gb.w8(side.confused_counter, left);
        if left == 0 {
            set_bit(gb, side.status1, CONFUSED, false);
            print_far(gb, &["_ConfusedNoMoreText"]).await?;
        } else {
            print_far(gb, &["_IsConfusedText"]).await?;
            play_status_animation(gb, if enemy { CONF_ANIM } else { CONF_PLAYER_ANIM }).await;
            if battle_random(gb) >= HURT_ITSELF_THRESHOLD {
                let only_confused = gb.r8(side.status1) & (1 << CONFUSED);
                gb.w8(side.status1, only_confused);
                handle_self_confusion_damage(gb, enemy).await?;
                mon_hurt_itself_or_fully_paralysed(gb, &side).await;
                return Ok(Resume::Done);
            }
        }
    }
    let disabled_number = gb.r8(side.disabled_number);
    if disabled_number != 0 && disabled_number == gb.r8(side.selected_move) {
        print_move_is_disabled_text(gb, &side).await?;
        return Ok(Resume::Done);
    }
    if gb.r8(side.status) & (1 << PAR) != 0 && battle_random(gb) < FULLY_PARALYZED_CHANCE {
        print_far(gb, &["_FullyParalyzedText"]).await?;
        mon_hurt_itself_or_fully_paralysed(gb, &side).await;
        return Ok(Resume::Done);
    }
    multiturn_checks(gb, &side, enemy).await
}

/// Koniec [`check_status_conditions`]: Bide, Thrash / Petal Dance, wiązanie w toku i Rage.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `CheckPlayerStatusConditions` `.BideCheck`, `.ThrashingAboutCheck`,
/// `.MultiturnMoveCheck`, `.RageCheck` (przeciwnik: `.checkIfUsingBide`, `.checkIfThrashingAbout`,
/// `.checkIfUsingMultiturnMove`, `.checkIfUsingRage`).
///
/// # Errors
/// Soft reset w tekstach.
async fn multiturn_checks(gb: &mut Gb, side: &Side, enemy: bool) -> GameResult<Resume> {
    if bit(gb, side.status1, STORING_ENERGY) {
        return bide_check(gb, side, enemy).await;
    }
    if bit(gb, side.status1, THRASHING_ABOUT) {
        gb.w8(side.move_num, THRASH);
        print_far(gb, &["_ThrashingAboutText"]).await?;
        let left = gb.r8(side.attacks_left).wrapping_sub(1);
        gb.w8(side.attacks_left, left);
        if left == 0 {
            set_bit(gb, side.status1, THRASHING_ABOUT, false);
            set_bit(gb, side.status1, CONFUSED, true);
            let turns = (battle_random(gb) & 3) + 2;
            gb.w8(side.confused_counter, turns);
        }
        return Ok(Resume::CalcMoveDamage);
    }
    if bit(gb, side.status1, USING_TRAPPING_MOVE) {
        print_far(gb, &["_AttackContinuesText"]).await?;
        let left = gb.r8(side.attacks_left).wrapping_sub(1);
        gb.w8(side.attacks_left, left);
        return Ok(Resume::GetAnimationType);
    }
    if bit(gb, side.status2, USING_RAGE) {
        gb.w8(W_MOVE_TYPE, RAGE); // wNamedObjectIndex
        get_move_name_to_string_buffer(gb, RAGE);
        gb.w8(side.move_num + MOVE_EFFECT, 0);
        return Ok(Resume::CanExecuteMove);
    }
    Ok(Resume::Normal)
}

/// Bide w toku: dolicza `wDamage` do sumy obrażeń, a gdy licznik dojdzie do zera — „unleashed energy!”, obrażenia
/// = 2 × suma (moc 1, ruch BIDE; zero = chybienie), wznowienie w `HandleIfMoveMissed`.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `CheckPlayerStatusConditions` `.BideCheck`, `.UnleashEnergy`, `.next`
/// (przeciwnik: `.checkIfUsingBide`, `.unleashEnergy`, z `SwapPlayerAndEnemyLevels`, które port wykonuje
/// w [`super::turn`] na wejściu `HandleIfMoveMissed`).
///
/// # Zgodność ze sprzętem
/// Suma i podwojenie na 16 bitach z zawinięciem (przeniesienie z `rl` ginie); dolicza się to, co akurat jest
/// w `wDamage` (także obrażenia z poprzedniej tury) — jak w oryginale.
///
/// # Errors
/// Soft reset w tekście.
async fn bide_check(gb: &mut Gb, side: &Side, enemy: bool) -> GameResult<Resume> {
    let (accumulated, power) = if enemy {
        (W_ENEMY_BIDE_ACCUMULATED_DAMAGE, W_ENEMY_MOVE_NUM + MOVE_POWER)
    } else {
        (W_PLAYER_BIDE_ACCUMULATED_DAMAGE, W_PLAYER_MOVE_NUM + MOVE_POWER)
    };
    gb.w8(side.move_num, 0);
    let sum = gb.r16be(accumulated).wrapping_add(gb.r16be(W_DAMAGE));
    gb.w16be(accumulated, sum);
    let left = gb.r8(side.attacks_left).wrapping_sub(1);
    gb.w8(side.attacks_left, left);
    if left != 0 {
        return Ok(Resume::Done);
    }
    set_bit(gb, side.status1, STORING_ENERGY, false);
    print_far(gb, &["_UnleashedEnergyText"]).await?;
    gb.w8(power, 1);
    let damage = gb.r16be(accumulated).wrapping_shl(1);
    gb.w16be(W_DAMAGE, damage);
    if damage == 0 {
        gb.w8(W_MOVE_MISSED, 1);
    }
    gb.w16be(accumulated, 0);
    gb.w8(side.move_num, BIDE);
    Ok(Resume::HandleIfMoveMissed)
}

/// Po pełnym paraliżu albo ranie w siebie: koniec Bide, Thrash, ładowania i wiązania; przy efekcie Fly / ładowania
/// animacja `STATUS_AFFECTED_ANIM` (potem koniec ruchu).
///
/// # Źródło asm
/// `.MonHurtItselfOrFullyParalysed`, `.FlyOrChargeEffect`, `.NotFlyOrChargeEffect` (i odpowiedniki przeciwnika).
async fn mon_hurt_itself_or_fully_paralysed(gb: &mut Gb, side: &Side) {
    let cleared = gb.r8(side.status1)
        & !(1 << STORING_ENERGY | 1 << THRASHING_ABOUT | 1 << CHARGING_UP | 1 << USING_TRAPPING_MOVE);
    gb.w8(side.status1, cleared);
    let effect = gb.r8(side.move_num + MOVE_EFFECT);
    if effect == FLY_EFFECT || effect == CHARGE_EFFECT {
        play_status_animation(gb, STATUS_AFFECTED_ANIM).await;
    }
}

/// „X's Y is disabled!” — wybrany ruch został zablokowany po wyborze; kończy ładowanie ruchu.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `PrintMoveIsDisabledText`, `MoveIsDisabledText`.
///
/// # Errors
/// Soft reset w tekście.
async fn print_move_is_disabled_text(gb: &mut Gb, side: &Side) -> GameResult {
    set_bit(gb, side.status1, CHARGING_UP, false);
    let id = gb.r8(side.selected_move);
    get_move_name(gb, id);
    print_far(gb, &["_MoveIsDisabledText"]).await
}

/// Atak w siebie przy dezorientacji: „It hurt itself in its confusion!”, obrażenia z mocą 40 bez typu, krytyka
/// i losowości (atak i obrona własne), animacja POUND od strony przeciwnej, odjęcie HP.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `HandleSelfConfusionDamage` (gracz), `CheckEnemyStatusConditions` `.isConfused`
/// (przeciwnik, kod wpisany w miejscu).
///
/// # Zgodność ze sprzętem
/// Obrona przeciwnika jest na chwilę zastąpiona własną, a w danych ruchu zostaje moc 40 i typ NORMAL (przywracany
/// jest tylko efekt) — jak w oryginale. Gracz: animacja z `hWhoseTurn` = 1 i potem HUD gracza; przeciwnik:
/// animacja z `hWhoseTurn` = 0 bez osobnego HUD-u.
///
/// # Errors
/// Soft reset w tekście.
pub(super) async fn handle_self_confusion_damage(gb: &mut Gb, enemy: bool) -> GameResult {
    print_far(gb, &["_HurtItselfText"]).await?;
    let (target_defense, own_defense, move_num) = if enemy {
        (W_BATTLE_MON_DEFENSE, W_ENEMY_MON_DEFENSE, W_ENEMY_MOVE_NUM)
    } else {
        (W_ENEMY_MON_DEFENSE, W_BATTLE_MON_DEFENSE, W_PLAYER_MOVE_NUM)
    };
    let saved_defense = gb.r16be(target_defense);
    let own = gb.r16be(own_defense);
    gb.w16be(target_defense, own);
    let saved_effect = gb.r8(move_num + MOVE_EFFECT);
    gb.w8(move_num + MOVE_EFFECT, 0);
    gb.w8(W_CRITICAL_HIT_OR_OHKO, 0);
    gb.w8(move_num + MOVE_POWER, SELF_CONFUSION_POWER);
    gb.w8(move_num + MOVE_TYPE, 0);
    if let Some((power, attack, defense, level)) = get_damage_vars(gb) {
        calculate_damage(gb, power, attack, defense, level);
    }
    gb.w8(move_num + MOVE_EFFECT, saved_effect);
    gb.w16be(target_defense, saved_defense);
    gb.w8(W_ANIMATION_TYPE, 0);
    if enemy {
        gb.w8(H_WHOSE_TURN, 0);
        play_move_animation(gb, POUND).await;
        gb.w8(H_WHOSE_TURN, 1);
        apply_damage_to_pokemon(gb, false).await?;
    } else {
        gb.w8(H_WHOSE_TURN, 1);
        play_move_animation(gb, POUND).await;
        draw_player_hud_and_hp_bar(gb).await;
        gb.w8(H_WHOSE_TURN, 0);
        apply_damage_to_pokemon(gb, true).await?;
    }
    Ok(())
}

/// Po ruchu strony `hWhoseTurn`: obrażenia od oparzenia albo trucizny (z animacją), Leech Seed (animacja ABSORB od
/// przeciwnika, HP przechodzi do niego); `false` = Pokémon tej strony omdlał (HUD-y i 20 klatek).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `HandlePoisonBurnLeechSeed` (`.poisoned`, `.notBurnedOrPoisoned`,
/// `.notLeechSeeded`), `HurtByPoisonText`, `HurtByBurnText`, `HurtByLeechSeedText`.
///
/// # Errors
/// Soft reset w tekstach.
pub(super) async fn handle_poison_burn_leech_seed(gb: &mut Gb) -> GameResult<bool> {
    let enemy = enemy_turn(gb);
    let (hp, status, status2) = if enemy {
        (W_ENEMY_MON_HP, W_ENEMY_MON_STATUS, W_ENEMY_BATTLE_STATUS2)
    } else {
        (W_BATTLE_MON_HP, W_BATTLE_MON_STATUS, W_PLAYER_BATTLE_STATUS2)
    };
    let value = gb.r8(status);
    if value & (1 << BRN | 1 << PSN) != 0 {
        let text = if value & (1 << BRN) != 0 {
            "_HurtByBurnText"
        } else {
            "_HurtByPoisonText"
        };
        print_far(gb, &[text]).await?;
        play_status_animation(gb, BURN_PSN_ANIM).await;
        decrease_own_hp(gb, hp).await;
    }
    if bit(gb, status2, SEEDED) {
        let turn = gb.r8(H_WHOSE_TURN);
        gb.w8(H_WHOSE_TURN, turn ^ 1);
        play_status_animation(gb, ABSORB).await;
        gb.w8(H_WHOSE_TURN, turn);
        let damage = decrease_own_hp(gb, hp).await;
        increase_enemy_hp(gb, damage).await;
        print_far(gb, &["_HurtByLeechSeedText"]).await?;
    }
    if gb.r16be(hp) != 0 {
        return Ok(true);
    }
    draw_huds_and_hp_bars(gb).await;
    delay_frames(gb, 20).await;
    Ok(false)
}

/// Odejmuje 1/16 maks. HP (najmniej 1; przy Toxic × licznik, który rośnie) od HP `hp` strony `hWhoseTurn`,
/// animuje pasek; zwraca obliczone obrażenia (bez obcięcia do HP).
///
/// # Źródło asm
/// `engine/battle/core.asm` → `HandlePoisonBurnLeechSeed_DecreaseOwnHP` (`.nonZeroDamage`, `.toxicTicksLoop`,
/// `.noToxic`, `.noOverkill`), `UpdateCurMonHPBar`.
///
/// # Zgodność ze sprzętem
/// 1/16 liczone jak w asm (`srl`/`rr` dwa razy na 16 bitach, potem dwa razy tylko młodszy bajt — poprawne do 1023 HP);
/// licznik Toxic działa także przy Leech Seed (błąd oryginału), mnożenie 16-bitowe z zawinięciem.
async fn decrease_own_hp(gb: &mut Gb, hp: u16) -> u16 {
    let max_addr = if hp == W_ENEMY_MON_HP {
        W_ENEMY_MON_MAX_HP
    } else {
        W_BATTLE_MON_MAX_HP
    };
    let max = gb.r16be(max_addr);
    let [max_hi, max_lo] = max.to_be_bytes();
    gb.w8(W_HP_BAR_MAX_HP + 1, max_hi);
    gb.w8(W_HP_BAR_MAX_HP, max_lo);
    let mut damage = one_sixteenth_max_hp(max);
    let (status3, counter) = if enemy_turn(gb) {
        (W_ENEMY_BATTLE_STATUS3, W_ENEMY_TOXIC_COUNTER)
    } else {
        (W_PLAYER_BATTLE_STATUS3, W_PLAYER_TOXIC_COUNTER)
    };
    if bit(gb, status3, BADLY_POISONED) {
        let ticks = gb.r8(counter).wrapping_add(1);
        gb.w8(counter, ticks);
        let mut total = 0_u16;
        let mut a = ticks;
        loop {
            total = total.wrapping_add(damage);
            a = a.wrapping_sub(1);
            if a == 0 {
                break;
            }
        }
        damage = total;
    }
    let old = gb.r16be(hp);
    gb.w8(W_HP_BAR_OLD_HP, old.to_le_bytes()[0]);
    gb.w8(W_HP_BAR_OLD_HP + 1, old.to_le_bytes()[1]);
    let new = old.saturating_sub(damage);
    gb.w16be(hp, new);
    gb.w8(W_HP_BAR_NEW_HP, new.to_le_bytes()[0]);
    gb.w8(W_HP_BAR_NEW_HP + 1, new.to_le_bytes()[1]);
    update_cur_mon_hp_bar(gb).await;
    damage
}

/// 1/16 maks. HP (najmniej 1) jak w asm: `srl b` / `rr c` dwa razy, potem `srl c` dwa razy (starszy bajt po
/// dwóch przesunięciach zostaje w wyniku — poprawne do 1023 HP).
fn one_sixteenth_max_hp(max: u16) -> u16 {
    let [hi, _] = max.to_be_bytes();
    let mut c = (max >> 2).to_be_bytes()[1] >> 2;
    if c == 0 {
        c = 1;
    }
    u16::from_be_bytes([hi >> 2, c])
}

/// Dodaje `damage` do HP strony przeciwnej (najwyżej maks. HP) i animuje jej pasek.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `HandlePoisonBurnLeechSeed_IncreaseEnemyHP` (`.noOverfullHeal`), `UpdateCurMonHPBar`
/// z odwróconym `hWhoseTurn`.
///
/// # Zgodność ze sprzętem
/// Suma HP 16-bitowa z zawinięciem (przeniesienie z `adc` ginie), porównanie z maks. HP po zawinięciu.
async fn increase_enemy_hp(gb: &mut Gb, damage: u16) {
    let (hp, max_addr) = if enemy_turn(gb) {
        (W_BATTLE_MON_HP, W_BATTLE_MON_MAX_HP)
    } else {
        (W_ENEMY_MON_HP, W_ENEMY_MON_MAX_HP)
    };
    let max = gb.r16be(max_addr);
    let [max_hi, max_lo] = max.to_be_bytes();
    gb.w8(W_HP_BAR_MAX_HP + 1, max_hi);
    gb.w8(W_HP_BAR_MAX_HP, max_lo);
    let old = gb.r16be(hp);
    gb.w8(W_HP_BAR_OLD_HP, old.to_le_bytes()[0]);
    gb.w8(W_HP_BAR_OLD_HP + 1, old.to_le_bytes()[1]);
    let mut new = old.wrapping_add(damage);
    if new >= max {
        new = max;
    }
    gb.w16be(hp, new);
    gb.w8(W_HP_BAR_NEW_HP, new.to_le_bytes()[0]);
    gb.w8(W_HP_BAR_NEW_HP + 1, new.to_le_bytes()[1]);
    let turn = gb.r8(H_WHOSE_TURN);
    gb.w8(H_WHOSE_TURN, turn ^ 1);
    update_cur_mon_hp_bar(gb).await;
    gb.w8(H_WHOSE_TURN, turn);
}

/// Pasek HP strony `hWhoseTurn` (gracz — (10, 9), typ 1; przeciwnik — (2, 2), typ 0) przez `UpdateHPBar2`.
///
/// # Źródło asm
/// `engine/battle/core.asm` → `UpdateCurMonHPBar`.
async fn update_cur_mon_hp_bar(gb: &mut Gb) {
    let (hl, kind) = if enemy_turn(gb) {
        (coord(2, 2), 0)
    } else {
        (coord(10, 9), 1)
    };
    gb.w8(W_HP_BAR_TYPE, kind);
    update_hp_bar2(gb, hl).await;
}

#[cfg(test)]
mod tests {
    //! Testy jednostkowe arytmetyki trucizny (bez danych gry).

    use super::one_sixteenth_max_hp as sixteenth;

    #[test]
    fn szesnasta_czesc_hp_jak_w_asm() {
        assert_eq!(sixteenth(20), 1);
        assert_eq!(sixteenth(15), 1);
        assert_eq!(sixteenth(160), 10);
        assert_eq!(sixteenth(1023), 63);
        // Od 1024 HP starszy bajt przechodzi do wyniku (założenie „HP < 1024” w asm).
        assert_eq!(sixteenth(1024), 0x0101);
    }
}
