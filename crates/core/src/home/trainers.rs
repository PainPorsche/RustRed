//! `home/trainers.asm`: trenerzy na mapie — skrypt mapy z nagłówkami trenerów, widzenie, rozmowa, początek
//! i koniec walki (ETAP R25), teksty końca walki (ETAP R24).

use crate::data::TrainerHeader;
use crate::exec::GameResult;
use crate::home::text::{Src, print_text};
use crate::hw::{
    BIT_CUR_MAP_LOADED_1, BIT_CUR_MAP_LOADED_2, BIT_SCRIPTED_NPC_MOVEMENT, BIT_SEEN_BY_TRAINER,
    BIT_TRAINER_BATTLE, OPP_ID_OFFSET, PAD_CTRL_PAD,
};
use crate::mem::Gb;
use crate::ram::{
    W_AUDIO_FADE_OUT_CONTROL, W_BATTLE_RESULT, W_CUR_ENEMY_LEVEL, W_CUR_MAP_SCRIPT,
    W_END_BATTLE_LOSE_TEXT_POINTER, W_END_BATTLE_TEXT_ROM_BANK, W_END_BATTLE_WIN_TEXT_POINTER,
    W_ENEMY_MON_OR_TRAINER_CLASS, W_ENGAGED_TRAINER_CLASS, W_ENGAGED_TRAINER_SET, W_GYM_LEADER_NO,
    W_IS_IN_BATTLE, W_TRAINER_ENGAGE_DISTANCE, W_TRAINER_HEADER_FLAG_BIT, W_TRAINER_HEADER_PTR, W_TRAINER_NO,
    W_TRAINER_SPRITE_OFFSET,
};

/// `wStatusFlags7`, bit `BIT_USE_CUR_MAP_SCRIPT`.
pub const BIT_USE_CUR_MAP_SCRIPT: u8 = 4;
/// `wStatusFlags4`, bit `BIT_UNKNOWN_4_1`.
const BIT_UNKNOWN_4_1: u8 = 1;
/// `wStatusFlags5`, bit `BIT_UNKNOWN_5_4`.
const BIT_UNKNOWN_5_4: u8 = 4;
/// Wynik `TrainerEngage` w `wTrainerSpriteOffset`: trener zaczepia gracza.
pub const TRAINER_ENGAGES: u8 = 0xFF;

/// `wStatusFlags3`, bit `BIT_TALKED_TO_TRAINER`.
pub const BIT_TALKED_TO_TRAINER: u8 = 6;
/// `wStatusFlags3`, bit `BIT_PRINT_END_BATTLE_TEXT`.
pub const BIT_PRINT_END_BATTLE_TEXT: u8 = 7;

/// Zapamiętuje teksty po zwycięstwie i po porażce (`hl`, `de`) do `wEndBattleWinTextPointer` /
/// `wEndBattleLoseTextPointer` (bajt starszy pierwszy).
///
/// # Źródło asm
/// `home/trainers.asm` → `SaveEndBattleTextPointers`.
///
/// # Uproszczenia
/// Zamiast adresów w ROM-ie port zapisuje numery tekstów (`text_far`) etykiet `win` i `lose`, a bank = 0.
pub fn save_end_battle_text_pointers(gb: &mut Gb, win: &str, lose: &str) {
    gb.w8(W_END_BATTLE_TEXT_ROM_BANK, 0);
    for (at, label) in [
        (W_END_BATTLE_WIN_TEXT_POINTER, win),
        (W_END_BATTLE_LOSE_TEXT_POINTER, lose),
    ] {
        let index = gb.data.text.index(label).unwrap_or(0);
        gb.w16be(at, index);
    }
}

/// [`save_end_battle_text_pointers`] z numerami tekstów `win` i `lose` (teksty z nagłówka trenera).
///
/// # Źródło asm
/// `home/trainers.asm` → `SaveEndBattleTextPointers`.
///
/// # Uproszczenia
/// Jak [`save_end_battle_text_pointers`]; tekst-opakowanie `text_far X` + `text_end` zapisuje numer `X`.
pub fn save_end_battle_text_numbers(gb: &mut Gb, win: u16, lose: u16) {
    gb.w8(W_END_BATTLE_TEXT_ROM_BANK, 0);
    let win = far_target(gb, win);
    let lose = far_target(gb, lose);
    gb.w16be(W_END_BATTLE_WIN_TEXT_POINTER, win);
    gb.w16be(W_END_BATTLE_LOSE_TEXT_POINTER, lose);
}

/// Numer tekstu wskazanego przez opakowanie `text_far X` + `text_end`; inne teksty bez zmian.
fn far_target(gb: &Gb, index: u16) -> u16 {
    match gb.data.text.bytes(index) {
        Some([0x17, lo, hi, 0x00, 0x50, ..]) => u16::from_le_bytes([*lo, *hi]),
        _ => index,
    }
}

/// Nagłówki trenerów bieżącej mapy.
fn map_headers(gb: &Gb) -> &[TrainerHeader] {
    gb.data
        .map(gb.wram.cur_map)
        .and_then(|m| m.trainers.as_ref())
        .map_or(&[], |t| t.headers.as_slice())
}

/// Nagłówek trenera spod `wTrainerHeaderPtr` (`None` — koniec tabeli, `db -1`).
fn current_header(gb: &Gb) -> Option<TrainerHeader> {
    let index = gb.r16be(W_TRAINER_HEADER_PTR);
    map_headers(gb).get(usize::from(index)).copied()
}

/// Zapamiętuje nagłówek trenera `index` bieżącej mapy w `wTrainerHeaderPtr`.
///
/// # Źródło asm
/// `home/trainers.asm` → `StoreTrainerHeaderPointer`.
///
/// # Uproszczenia
/// Zamiast adresu nagłówka w ROM-ie — numer nagłówka w tabeli mapy (port nie ma ROM-u).
pub fn store_trainer_header_pointer(gb: &mut Gb, index: u16) {
    gb.w16be(W_TRAINER_HEADER_PTR, index);
}

/// `FlagAction` na fladze trenera: bajt `flag_byte` + `bit / 8`, bit `bit % 8`; `set` — ustawia, inaczej zwraca stan.
///
/// # Źródło asm
/// `home/trainers.asm` → `TrainerFlagAction` (`predef_jump FlagActionPredef`).
fn trainer_flag_action(gb: &mut Gb, flag_byte: u16, bit: u8, set: bool) -> bool {
    let at = flag_byte.wrapping_add(u16::from(bit >> 3));
    let mask = 1 << (bit & 7);
    let value = gb.r8(at);
    if set {
        gb.w8(at, value | mask);
    }
    value & mask != 0
}

/// Czy trener z nagłówka `header` jest już pokonany (`wTrainerHeaderFlagBit` = jego bit).
fn trainer_beaten(gb: &mut Gb, header: TrainerHeader) -> bool {
    gb.w8(W_TRAINER_HEADER_FLAG_BIT, header.flag_bit);
    trainer_flag_action(gb, header.flag_byte, header.flag_bit, false)
}

/// Skrypt mapy z trenerami: `EnableAutoTextBoxDrawing` i krok `var` (`w<Mapa>CurScript`) z trzech kroków trenerów.
///
/// # Źródło asm
/// `scripts/ViridianForest.asm` → `ViridianForest_Script` (i 24 mapy o tym samym skrypcie, D89);
/// `home/trainers.asm` → `ExecuteCurMapScriptInTable` (`BIT_USE_CUR_MAP_SCRIPT` wybiera `wCurMapScript`),
/// `CallFunctionInTable`.
///
/// # Errors
/// Soft reset w tekście trenera.
pub async fn trainer_map_script(gb: &mut Gb, var: &str) -> GameResult {
    crate::home::window::enable_auto_text_box_drawing(gb);
    let step = execute_cur_map_script_in_table(gb, var);
    match step {
        0 => Box::pin(check_fighting_map_trainers(gb)).await,
        1 => Box::pin(display_enemy_trainer_text_and_start_battle(gb)).await?,
        2 => end_trainer_battle(gb),
        _ => {}
    }
    end_cur_map_script_in_table(gb, var);
    Ok(())
}

/// Początek `ExecuteCurMapScriptInTable`: nagłówek trenerów 0, krok z `var` (albo z `wCurMapScript` przy
/// `BIT_USE_CUR_MAP_SCRIPT`) do `wCurMapScript`; zwraca krok do wykonania (ETAP R44: wspólne dla skryptów map
/// z dodatkowymi krokami).
///
/// # Źródło asm
/// `home/trainers.asm` → `ExecuteCurMapScriptInTable` (`StoreTrainerHeaderPointer`, `.useProvidedIndex`).
pub fn execute_cur_map_script_in_table(gb: &mut Gb, var: &str) -> u8 {
    store_trainer_header_pointer(gb, 0);
    let mut step = gb.read_symbol(var).unwrap_or(0);
    let override_step = gb.wram.status_flags7 & (1 << BIT_USE_CUR_MAP_SCRIPT) != 0;
    gb.wram.status_flags7 &= !(1 << BIT_USE_CUR_MAP_SCRIPT);
    if override_step {
        step = gb.r8(W_CUR_MAP_SCRIPT);
    }
    gb.w8(W_CUR_MAP_SCRIPT, step);
    step
}

/// Koniec `ExecuteCurMapScriptInTable` i skryptu mapy: `var` = `wCurMapScript` (`ld a, [wCurMapScript]` /
/// `ld [w<Mapa>CurScript], a`).
pub fn end_cur_map_script_in_table(gb: &mut Gb, var: &str) {
    let step = gb.r8(W_CUR_MAP_SCRIPT);
    gb.write_symbol(var, step);
}

/// Nagłówek trenera, z którym rozmawia tekst `text` bieżącej mapy (`text_asm` + `TalkToTrainer`).
#[must_use]
pub fn talk_header(gb: &Gb, text: u16) -> Option<u8> {
    gb.data
        .map(gb.wram.cur_map)
        .and_then(|m| m.trainers.as_ref())
        .and_then(|t| t.talk_texts.iter().find(|(i, _)| *i == text))
        .map(|(_, n)| *n)
}

/// Rozmowa z trenerem (A): po walce tekst „po walce”, inaczej tekst przed walką, teksty końca walki i — gdy
/// trener sam nie zaczepił gracza — początek walki.
///
/// # Źródło asm
/// `home/trainers.asm` → `TalkToTrainer`, `ReadTrainerHeaderInfo` (przesunięcia 0, 2, 4, 6, 8, 10),
/// `TrainerFlagAction`; teksty `<Mapa>Youngster…Text` (`text_asm`, `ld hl, …TrainerHeaderN`, `jp TextScriptEnd`).
///
/// # Errors
/// Soft reset w tekście.
pub async fn talk_to_trainer(gb: &mut Gb, index: u8) -> GameResult {
    store_trainer_header_pointer(gb, u16::from(index));
    let Some(header) = current_header(gb) else {
        return Ok(());
    };
    if trainer_beaten(gb, header) {
        return print_text(gb, Src::Text(header.after, 0)).await;
    }
    print_text(gb, Src::Text(header.before, 0)).await?;
    save_end_battle_text_numbers(gb, header.end, header.end);
    gb.wram.status_flags7 |= 1 << BIT_USE_CUR_MAP_SCRIPT;
    if gb.wram.misc_flags & (1 << BIT_SEEN_BY_TRAINER) != 0 {
        return Ok(());
    }
    engage_map_trainer(gb);
    gb.w8(W_CUR_MAP_SCRIPT, gb.r8(W_CUR_MAP_SCRIPT).wrapping_add(1));
    start_trainer_battle(gb);
    Ok(())
}

/// Czy któryś trener widzi gracza: wykrzyknik, trener podchodzi, następny krok skryptu.
///
/// # Źródło asm
/// `home/trainers.asm` → `CheckFightingMapTrainers` (`predef EmotionBubble` z `EXCLAMATION_BUBBLE`,
/// `wJoyIgnore = PAD_CTRL_PAD`, `TrainerWalkUpToPlayer_Bank0`).
pub async fn check_fighting_map_trainers(gb: &mut Gb) {
    check_for_engaging_trainers(gb).await;
    if gb.wram.sprite_index == 0xFF {
        gb.wram.sprite_index = 0;
        gb.w8(W_TRAINER_HEADER_FLAG_BIT, 0);
        return;
    }
    gb.wram.status_flags7 |= 1 << BIT_TRAINER_BATTLE;
    gb.wram.emotion_bubble_sprite_index = gb.wram.sprite_index;
    gb.wram.which_emotion_bubble = 0; // EXCLAMATION_BUBBLE
    crate::engine::overworld::emotion_bubbles::emotion_bubble(gb).await;
    gb.wram.joy_ignore = PAD_CTRL_PAD;
    gb.hram.joy_held = 0;
    crate::engine::overworld::trainer_sight::trainer_walk_up_to_player(gb);
    gb.w8(W_CUR_MAP_SCRIPT, gb.r8(W_CUR_MAP_SCRIPT).wrapping_add(1));
}

/// Po podejściu trenera: jego tekst (rozmowa przez `DisplayTextID`) i początek walki.
///
/// # Źródło asm
/// `home/trainers.asm` → `DisplayEnemyTrainerTextAndStartBattle` (czeka, aż skończy się `BIT_SCRIPTED_NPC_MOVEMENT`).
///
/// # Errors
/// Soft reset w tekście.
pub async fn display_enemy_trainer_text_and_start_battle(gb: &mut Gb) -> GameResult {
    if gb.wram.status_flags5 & (1 << BIT_SCRIPTED_NPC_MOVEMENT) != 0 {
        return Ok(());
    }
    gb.wram.joy_ignore = 0;
    gb.hram.text_id = gb.wram.sprite_index; // hSpriteIndex = hTextID
    Box::pin(crate::home::text_script::display_text_id(gb)).await?;
    start_trainer_battle(gb);
    Ok(())
}

/// Przeciwnik z zaczepiającego trenera i flagi walki z trenerem; następny krok skryptu.
///
/// # Źródło asm
/// `home/trainers.asm` → `StartTrainerBattle`, `InitBattleEnemyParameters`.
pub fn start_trainer_battle(gb: &mut Gb) {
    gb.wram.joy_ignore = 0;
    init_battle_enemy_parameters(gb);
    gb.wram.status_flags3 |= 1 << BIT_TALKED_TO_TRAINER | 1 << BIT_PRINT_END_BATTLE_TEXT;
    gb.wram.status_flags4 |= 1 << BIT_UNKNOWN_4_1;
    gb.w8(W_CUR_MAP_SCRIPT, gb.r8(W_CUR_MAP_SCRIPT).wrapping_add(1));
}

/// `wCurOpponent` i `wTrainerNo` (albo poziom dzikiego Pokémona) z `wEngagedTrainerClass`/`Set`.
///
/// # Źródło asm
/// `home/trainers.asm` → `InitBattleEnemyParameters`.
pub fn init_battle_enemy_parameters(gb: &mut Gb) {
    let class = gb.r8(W_ENGAGED_TRAINER_CLASS);
    let set = gb.r8(W_ENGAGED_TRAINER_SET);
    gb.wram.cur_opponent = class;
    gb.w8(W_ENEMY_MON_OR_TRAINER_CLASS, class);
    if class >= OPP_ID_OFFSET {
        gb.w8(W_TRAINER_NO, set);
    } else {
        gb.w8(W_CUR_ENEMY_LEVEL, set);
    }
}

/// Po walce: flaga pokonanego trenera (po porażce tylko zerowanie skryptu), przedmiot-Voltorb znika, krok 0.
///
/// # Źródło asm
/// `home/trainers.asm` → `EndTrainerBattle` (`wToggleableObjectList`, `predef HideObject`),
/// `ResetButtonPressedAndMapScript`.
pub fn end_trainer_battle(gb: &mut Gb) {
    gb.wram.current_map_script_flags |= 1 << BIT_CUR_MAP_LOADED_1 | 1 << BIT_CUR_MAP_LOADED_2;
    gb.wram.status_flags3 &= !(1 << BIT_PRINT_END_BATTLE_TEXT);
    gb.wram.misc_flags &= !(1 << BIT_SEEN_BY_TRAINER);
    if gb.r8(W_IS_IN_BATTLE) == 0xFF {
        reset_button_pressed_and_map_script(gb);
        return;
    }
    if let Some(header) = current_header(gb) {
        let bit = gb.r8(W_TRAINER_HEADER_FLAG_BIT);
        trainer_flag_action(gb, header.flag_byte, bit, true);
    }
    if gb.r8(W_ENEMY_MON_OR_TRAINER_CLASS) < OPP_ID_OFFSET {
        let sprite = gb.wram.sprite_index;
        let list = gb.wram.toggleable_object_list;
        let entry = list
            .chunks(2)
            .take_while(|pair| pair.first() != Some(&0xFF))
            .find(|pair| pair.first() == Some(&sprite));
        if let Some(&[_, index]) = entry {
            gb.wram.toggleable_object_index = index;
            crate::engine::overworld::toggleable_objects::hide_object(gb);
        }
    }
    let unknown = gb.wram.status_flags5 & (1 << BIT_UNKNOWN_5_4) != 0;
    gb.wram.status_flags5 &= !(1 << BIT_UNKNOWN_5_4);
    if unknown {
        return;
    }
    reset_button_pressed_and_map_script(gb);
}

/// Zeruje `wJoyIgnore`, stan przycisków i `wCurMapScript`.
///
/// # Źródło asm
/// `home/trainers.asm` → `ResetButtonPressedAndMapScript`.
pub fn reset_button_pressed_and_map_script(gb: &mut Gb) {
    gb.wram.joy_ignore = 0;
    gb.hram.joy_held = 0;
    gb.hram.joy_pressed = 0;
    gb.hram.joy_released = 0;
    gb.w8(W_CUR_MAP_SCRIPT, 0);
}

/// Szuka niepokonanego trenera, który widzi gracza: `wSpriteIndex` = jego sprite albo $FF.
///
/// # Źródło asm
/// `home/trainers.asm` → `CheckForEngagingTrainers` (nagłówki co 12 bajtów do `db -1`, `predef TrainerEngage`).
///
/// # Zgodność ze sprzętem
/// ETAP R44: przy wielu trenerach i NPC (Viridian Gym) VBlank bywa na wejściu do `predef TrainerEngage` — w testach
/// z wyroczni `# pc` (`Predef`/`GetPredefPointer`, trener rozpoznany po kolumnie `wSpriteIndex`), w grze bez.
pub async fn check_for_engaging_trainers(gb: &mut Gb) {
    let mut index = gb.r16be(W_TRAINER_HEADER_PTR);
    if let Some(header) = current_header(gb) {
        gb.w8(W_TRAINER_HEADER_FLAG_BIT, header.flag_bit);
    }
    loop {
        store_trainer_header_pointer(gb, index);
        let Some(header) = current_header(gb) else {
            gb.wram.sprite_index = 0xFF;
            gb.w8(W_TRAINER_HEADER_FLAG_BIT, 0xFF);
            return;
        };
        gb.wram.sprite_index = header.flag_bit;
        if !trainer_beaten(gb, header) {
            gb.w8(W_TRAINER_ENGAGE_DISTANCE, header.engage_distance);
            gb.w8(W_TRAINER_SPRITE_OFFSET, header.flag_bit.rotate_left(4));
            if gb.vblank_labels.is_some()
                && crate::home::update_sprites::oracle(gb)
                    .is_some_and(|(label, ..)| label == "Predef" || label.starts_with("GetPredefPointer"))
                && crate::home::update_sprites::expected_column(gb, "wSpriteIndex")
                    == Some(u32::from(header.flag_bit))
            {
                crate::home::update_sprites::work_vblank_take_now(gb).await;
            }
            crate::engine::overworld::trainer_sight::trainer_engage(gb);
            if gb.r8(W_TRAINER_SPRITE_OFFSET) != 0 {
                return;
            }
        }
        index = index.wrapping_add(1);
    }
}

/// Klasa i numer zaczepiającego trenera (`wSpriteIndex`) z `wMapSpriteExtraData`; muzyka spotkania.
///
/// # Źródło asm
/// `home/trainers.asm` → `EngageMapTrainer`, `PlayTrainerMusic`.
///
/// # Uproszczenia
/// Muzyka nie gra (port nie odtwarza muzyki poza walką): zapisane tylko `wAudioFadeOutControl` i pominięte
/// `SFX_STOP_ALL_MUSIC` / `MUSIC_MEET_*` (`EvilTrainerList`, `FemaleTrainerList`).
pub fn engage_map_trainer(gb: &mut Gb) {
    let at = usize::from(gb.wram.sprite_index.wrapping_sub(1)) * 2;
    let extra = gb.wram.map_sprite_extra_data;
    gb.w8(W_ENGAGED_TRAINER_CLASS, extra.get(at).copied().unwrap_or(0));
    gb.w8(W_ENGAGED_TRAINER_SET, extra.get(at + 1).copied().unwrap_or(0));
    play_trainer_music(gb);
}

/// `PlayTrainerMusic` bez dźwięku (rywal i liderzy bez muzyki spotkania).
fn play_trainer_music(gb: &mut Gb) {
    let class = gb.r8(W_ENGAGED_TRAINER_CLASS);
    let rivals = [
        crate::engine::battle::consts::OPP_RIVAL1,
        OPP_ID_OFFSET.wrapping_add(crate::engine::battle::get_trainer_name::RIVAL2),
        OPP_ID_OFFSET.wrapping_add(crate::engine::battle::get_trainer_name::RIVAL3),
    ];
    if rivals.contains(&class) || gb.r8(W_GYM_LEADER_NO) != 0 {
        return;
    }
    gb.w8(W_AUDIO_FADE_OUT_CONTROL, 0);
}

/// Numer tekstu po walce: po zwycięstwie (`wBattleResult` = 0) albo po porażce.
///
/// # Źródło asm
/// `home/trainers.asm` → `GetSavedEndBattleTextPointer`.
#[must_use]
pub fn get_saved_end_battle_text_pointer(gb: &Gb) -> u16 {
    if gb.r8(W_BATTLE_RESULT) == 0 {
        gb.r16be(W_END_BATTLE_WIN_TEXT_POINTER)
    } else {
        gb.r16be(W_END_BATTLE_LOSE_TEXT_POINTER)
    }
}

/// Tekst trenera po walce („NAZWA: …”), gdy ustawiony jest `BIT_PRINT_END_BATTLE_TEXT` (bit kasowany).
///
/// # Źródło asm
/// `home/trainers.asm` → `PrintEndBattleText`, `TrainerEndBattleText` (`_TrainerNameText`, tekst
/// z [`get_saved_end_battle_text_pointer`]); `SaveTrainerName`, `SetEnemyTrainerToStayAndFaceAnyDirection`,
/// `WaitForSoundToFinish`.
///
/// # Errors
/// Soft reset w tekście.
pub async fn print_end_battle_text(gb: &mut Gb) -> GameResult {
    let flags = gb.wram.status_flags3;
    gb.wram.status_flags3 &= !(1 << BIT_PRINT_END_BATTLE_TEXT);
    if flags & (1 << BIT_PRINT_END_BATTLE_TEXT) == 0 {
        return Ok(());
    }
    crate::engine::battle::save_trainer_name::save_trainer_name(gb);
    let name = gb.data.text.index("_TrainerNameText").unwrap_or(0).to_le_bytes();
    let text = get_saved_end_battle_text_pointer(gb).to_le_bytes();
    let bytes = vec![
        0x17,
        name[0],
        name[1],
        0x00,
        0x17,
        text[0],
        text[1],
        0x00,
        crate::hw::ch::TERMINATOR,
    ];
    print_text(gb, Src::Bytes(std::rc::Rc::from(bytes), 0)).await?;
    crate::engine::overworld::auto_movement::set_enemy_trainer_to_stay_and_face_any_direction(gb);
    crate::home::audio::wait_for_sound_to_finish(gb).await;
    Ok(())
}
