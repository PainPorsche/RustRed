//! `engine/menus/save.asm`: zapis i wczytanie gry w SRAM (ETAP R29) — `SaveMenu`, `SaveGameData`, `TryLoadSaveFile`,
//! `CalcCheckSum`; układ SRAM z `ram/sram.asm`.

use std::rc::Rc;

use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::engine::pokemon::bills_pc::BOX_NUM_MASK;
use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound_wait_for_current, wait_for_sound_to_finish_oracle};
use crate::home::copy2::clear_screen;
use crate::home::delay::delay_frames;
use crate::home::load_font::{load_font_tile_patterns, load_text_box_tile_patterns};
use crate::home::text::poke;
use crate::home::text::{Src, clear_screen_area, coord, place_string, print_text};
use crate::hw::PC_ITEM_CAPACITY;
use crate::hw::{BIT_DOUBLE_SPACED_MENU, BIT_NO_TEXT_DELAY, BIT_SINGLE_SPACED_LINES, PAD_A, PAD_B};
use crate::mem::Gb;
use crate::ram::{W_BOX_MON_COUNTS, W_CHANGE_BOX_SAVED_MAP_TEXT_POINTER, W_CURRENT_BOX_NUM, W_NUM_BOX_ITEMS};

/// Rozmiar SRAM kartridża Pokémon Red (MBC3, 4 banki po 8 KiB) = rozmiar pliku `.sav`.
pub const SRAM_SIZE: usize = 0x8000;
/// Rozmiar banku SRAM.
const BANK_SIZE: usize = 0x2000;
/// Bank SRAM z danymi gry (`ASSERT BANK("Save Data") == BMODE_ADVANCED`).
const SAVE_BANK: usize = 1;
/// Początek okna SRAM w przestrzeni adresowej.
const SRAM_START: u16 = 0xA000;
/// Koniec okna SRAM (wyłącznie).
const SRAM_END: u16 = 0xC000;

/// `sGameData` / `sPlayerName` (bank 1).
pub const S_GAME_DATA: u16 = 0xA598;
/// `sMainData`.
pub const S_MAIN_DATA: u16 = 0xA5A3;
/// `sSpriteData`.
pub const S_SPRITE_DATA: u16 = 0xAD2C;
/// `sPartyData`.
pub const S_PARTY_DATA: u16 = 0xAF2C;
/// `sCurBoxData`.
pub const S_CUR_BOX_DATA: u16 = 0xB0C0;
/// `sTileAnimations`.
pub const S_TILE_ANIMATIONS: u16 = 0xB522;
/// `sGameDataEnd` = `sMainDataCheckSum`.
pub const S_MAIN_DATA_CHECK_SUM: u16 = 0xB523;

/// `wPlayerName`.
pub const W_PLAYER_NAME: u16 = 0xD158;
/// `NAME_LENGTH`.
pub const NAME_LENGTH: u16 = 11;
/// `wMainDataStart` (= `wPokedexOwned`, `wPartyDataEnd`).
pub const W_MAIN_DATA_START: u16 = 0xD2F7;
/// `wMainDataEnd` (= `wBoxDataStart`).
pub const W_MAIN_DATA_END: u16 = 0xDA80;
/// `wSpriteDataStart`.
pub const W_SPRITE_DATA_START: u16 = 0xC100;
/// `wSpriteDataEnd`.
pub const W_SPRITE_DATA_END: u16 = 0xC300;
/// `wPartyDataStart`.
pub const W_PARTY_DATA_START: u16 = 0xD163;
/// `wBoxDataStart`.
pub const W_BOX_DATA_START: u16 = W_MAIN_DATA_END;
/// `wBoxDataEnd`.
pub const W_BOX_DATA_END: u16 = 0xDEE2;
/// `wPokedexSeenEnd`.
const W_POKEDEX_SEEN_END: u16 = 0xD31D;
/// `wPlayerID`.
const W_PLAYER_ID: u16 = 0xD359;
/// `BIT_NO_PREVIOUS_MAP` w `wCurMapTileset`.
const BIT_NO_PREVIOUS_MAP: u8 = 7;

/// Cykle M jednego obrotu pętli `CopyData` (`ld a, [hli]` … `jr nz`).
const COPY_DATA_CYCLES: u32 = 13;
/// Cykle M jednego obrotu pętli `CalcCheckSum`.
const CHECK_SUM_CYCLES: u32 = 11;
/// Cykle M pracy między kolejnymi `VBlank` przy zapisie na mapie (klatka 17 556 minus obsługa przerwania): w trace'ie
/// `zapis` średnio 14 085–14 127 (pojedyncze odstępy 11 000–14 500 — obsługa przerwania trwa różnie długo).
pub const SAVE_VBLANK_PERIOD: u32 = 14_100;
/// To samo przy wczytaniu w menu głównym (krótsza obsługa przerwania): trace `wczytaj` średnio 15 141.
const LOAD_VBLANK_PERIOD: u32 = 15_140;
/// Cykle M od początku `SaveGameData` do pierwszego `VBlank` (praca zaczyna się po `DelayFrames` menu YES/NO,
/// przywróceniu kafelków i `UpdateSprites`; trace `zapis`: 12 886 i 12 899) — 14 przerwań na zapis jak w emulatorze.
const SAVE_FIRST_VBLANK: u32 = 12_890;
/// Cykle M od początku `LoadMainData` do pierwszego `VBlank` (po `LoadTextBoxTilePatterns` w `TryLoadSaveFile`;
/// trace `wczytaj`: 16 159) — 13 przerwań do zapisu `wSaveFileStatus` jak w emulatorze.
const LOAD_FIRST_VBLANK: u32 = 16_160;

/// Cykle M do pierwszego `VBlank`, gdy zapis zaczyna przycisk launchera #2 (tuż po `DelayFrame` pętli chodzenia).
pub const HOST_SAVE_FIRST_VBLANK: u32 = 14_000;

/// Bajty `sGameData` … `sMainDataCheckSum` (kolumna `#sGameData` golden trace'ów).
#[must_use]
pub fn game_data_bytes(gb: &Gb) -> &[u8] {
    gb.sram
        .get(sram_index(S_GAME_DATA)..=sram_index(S_MAIN_DATA_CHECK_SUM))
        .unwrap_or(&[])
}

/// Indeks bajtu SRAM banku danych gry pod adresem `address` ($A000–$BFFF).
#[must_use]
pub const fn sram_index(address: u16) -> usize {
    bank_index(SAVE_BANK, address)
}

/// Bajt pod adresem: SRAM banku `bank` (`rRAMB`) albo pamięć Game Boya.
fn read(gb: &Gb, bank: usize, address: u16) -> u8 {
    if (SRAM_START..SRAM_END).contains(&address) {
        gb.sram.get(bank_index(bank, address)).copied().unwrap_or(0xFF)
    } else {
        gb.r8(address)
    }
}

/// Zapis bajtu pod adres: SRAM banku `bank` albo pamięć Game Boya.
fn write(gb: &mut Gb, bank: usize, address: u16, value: u8) {
    if (SRAM_START..SRAM_END).contains(&address) {
        if let Some(slot) = gb.sram.get_mut(bank_index(bank, address)) {
            *slot = value;
        }
    } else {
        gb.w8(address, value);
    }
}

/// Indeks bajtu SRAM banku `bank` pod adresem `address` ($A000–$BFFF).
const fn bank_index(bank: usize, address: u16) -> usize {
    bank * BANK_SIZE + (address as usize).saturating_sub(SRAM_START as usize)
}

/// Czy etykieta wyroczni to `name` albo jej etykieta lokalna (`name.x`).
fn is_label(label: &str, name: &str) -> bool {
    label == name || label.strip_prefix(name).is_some_and(|rest| rest.starts_with('.'))
}

/// Zegar długiej pracy zapisu i wczytania (kopie i sumy kontrolne ~11 klatek) w cyklach M — w grze wyznacza
/// miejsca przerwań `VBlank`, w testach rozstrzyga je wyrocznia `# pc` z rejestrami (wzór z ETAPU R28).
#[derive(Debug)]
pub struct WorkClock {
    /// Cykle M od początku pracy.
    cycles: u32,
    /// Chwila następnego `VBlank`.
    next: u32,
    /// Cykle pracy między kolejnymi `VBlank`.
    period: u32,
    /// Bank SRAM kopii i sum kontrolnych (`rRAMB`; zapis gry — bank 1, pudełka — 2 i 3).
    bank: usize,
}

impl WorkClock {
    /// Zegar na początku pracy z pierwszym `VBlank` po `first` cyklach, kolejnymi co `period`.
    #[must_use]
    pub const fn new(first: u32, period: u32) -> Self {
        Self {
            cycles: 0,
            next: first,
            period,
            bank: SAVE_BANK,
        }
    }

    /// `VBlank`, jeśli wypada teraz: w testach, gdy wyrocznia `# pc` bieżącej klatki spełnia `hit` (etykieta, HL,
    /// BC/DE/przesunięcie PC), w grze — gdy zegar minął chwilę przerwania.
    async fn tick(&mut self, gb: &mut Gb, hit: impl Fn(&str, u16, Option<(u16, u16, u16)>) -> bool) {
        let due = self.cycles >= self.next;
        let fire = if gb.vblank_labels.is_some() {
            crate::home::update_sprites::oracle(gb).is_some_and(|(label, hl, regs)| hit(label, hl, regs))
        } else {
            due
        };
        if fire {
            if due {
                self.next = self.next.saturating_add(self.period);
            }
            crate::home::vblank::vblank_interrupt(gb).await;
        } else if due && gb.vblank_labels.is_none() {
            self.next = self.next.saturating_add(self.period);
        }
    }

    /// Dolicza `cost` cykli.
    const fn add(&mut self, cost: u32) {
        self.cycles = self.cycles.saturating_add(cost);
    }

    /// `VBlank` w kodzie procedury `name` między pętlami (np. `ld c, a` / `cp c` po sumie kontrolnej).
    async fn tick_in(&mut self, gb: &mut Gb, name: &str, cost: u32) {
        self.tick(gb, |label, _, _| is_label(label, name)).await;
        self.add(cost);
    }
}

/// Kopiuje `bc` bajtów spod `hl` pod `de` (WRAM ↔ SRAM banku 1).
///
/// # Źródło asm
/// `home/copy.asm` → `CopyData`.
///
/// # Zgodność ze sprzętem
/// 13 cykli M na bajt; `VBlank` może przerwać kopię między dowolnymi bajtami — w testach przed bajtem, którego
/// adres docelowy wynika z DE i przesunięcia PC wyroczni (po `ld [de], a`, przed `inc de` bajt już zapisany).
async fn copy_data(gb: &mut Gb, clock: &mut WorkClock, hl: u16, de: u16, bc: u16) {
    let next_target = |de: u16, regs: Option<(u16, u16, u16)>| {
        regs.map(|(_, oracle_de, offset)| {
            if offset == 2 {
                oracle_de.wrapping_add(1)
            } else {
                oracle_de
            }
        }) == Some(de)
    };
    for i in 0..bc {
        let target = de.wrapping_add(i);
        clock
            .tick(gb, |label, _, regs| {
                is_label(label, "CopyData") && next_target(target, regs)
            })
            .await;
        let byte = read(gb, clock.bank, hl.wrapping_add(i));
        write(gb, clock.bank, target, byte);
        clock.add(COPY_DATA_CYCLES);
    }
    let end = de.wrapping_add(bc);
    clock
        .tick(gb, |label, _, regs| {
            is_label(label, "CopyData") && next_target(end, regs)
        })
        .await;
}

/// Suma kontrolna: dopełnienie 8-bitowej sumy `bc` bajtów od `hl`.
///
/// # Źródło asm
/// `engine/menus/save.asm` → `CalcCheckSum`.
///
/// # Zgodność ze sprzętem
/// 11 cykli M na bajt; `VBlank` w testach przed bajtem pod HL wyroczni.
async fn calc_check_sum(gb: &mut Gb, clock: &mut WorkClock, hl: u16, bc: u16) -> u8 {
    let mut d = 0_u8;
    for i in 0..bc {
        let at = hl.wrapping_add(i);
        clock
            .tick(gb, |label, oracle_hl, _| {
                is_label(label, "CalcCheckSum") && oracle_hl == at
            })
            .await;
        d = d.wrapping_add(read(gb, clock.bank, at));
        clock.add(CHECK_SUM_CYCLES);
    }
    let end = hl.wrapping_add(bc);
    clock
        .tick(gb, |label, oracle_hl, _| {
            is_label(label, "CalcCheckSum") && oracle_hl == end
        })
        .await;
    !d
}

/// Suma kontrolna danych gry w SRAM (`sGameData` … `sGameDataEnd`) bez zegara — do sprawdzenia pliku `.sav`.
///
/// # Źródło asm
/// `engine/menus/save.asm` → `CalcCheckSum` (`ld hl, sGameData`, `ld bc, sGameDataEnd - sGameData`).
#[must_use]
pub fn game_data_check_sum(sram: &[u8]) -> Option<u8> {
    let bytes = sram.get(sram_index(S_GAME_DATA)..sram_index(S_MAIN_DATA_CHECK_SUM))?;
    Some(!bytes.iter().fold(0_u8, |d, b| d.wrapping_add(*b)))
}

/// Suma kontrolna danych gry w SRAM z zegarem pracy; `true`, gdy zgadza się z `sMainDataCheckSum`.
async fn check_sum_matches(gb: &mut Gb, clock: &mut WorkClock, name: &str) -> bool {
    clock.tick_in(gb, name, 0).await;
    let sum = calc_check_sum(gb, clock, S_GAME_DATA, S_MAIN_DATA_CHECK_SUM - S_GAME_DATA).await;
    clock.tick_in(gb, name, 10).await;
    sum == read(gb, SAVE_BANK, S_MAIN_DATA_CHECK_SUM)
}

/// Zapis gry: `wSaveFileStatus = 2`, dane główne, bieżące pudełko, drużyna i Pokédex do SRAM; plik `.sav` oddany
/// hostowi przez port.
///
/// # Źródło asm
/// `engine/menus/save.asm` → `SaveGameData` (`SaveMainData`, `SaveCurrentBoxData`, `SavePartyAndDexData`).
///
/// # Zgodność ze sprzętem
/// Praca trwa ≈ 11 klatek (≈ 5 KiB kopii i trzy sumy po 3979 bajtów): `VBlank` z [`WorkClock`] (w testach z
/// wyroczni `# pc`); w przerwanych klatkach SRAM jest zapisany częściowo, jak na Game Boyu.
///
/// # Uproszczenia
/// Rejestry MBC (`rRAMG`, `rBMODE`, `rRAMB`) nie są modelowane — numer banku jest w [`WorkClock`].
pub async fn save_game_data(gb: &mut Gb) {
    let mut clock = WorkClock::new(SAVE_FIRST_VBLANK, SAVE_VBLANK_PERIOD);
    save_game_data_with(gb, &mut clock).await;
}

/// [`save_game_data`] z podanym zegarem pracy (przycisk launchera #2 zaczyna w innej fazie klatki).
pub async fn save_game_data_with(gb: &mut Gb, clock: &mut WorkClock) {
    gb.wram.save_file_status = 2;
    save_main_data(gb, clock).await;
    save_current_box_data(gb, clock).await;
    save_party_and_dex_data(gb, clock).await;
    gb.port.save_sram(gb.sram.clone());
}

/// Imię gracza, dane główne, sprite'y, pudełko i animacje kafelków do SRAM, suma kontrolna.
///
/// # Źródło asm
/// `engine/menus/save.asm` → `SaveMainData`.
async fn save_main_data(gb: &mut Gb, clock: &mut WorkClock) {
    clock.tick_in(gb, "SaveMainData", 20).await;
    copy_data(gb, clock, W_PLAYER_NAME, S_GAME_DATA, NAME_LENGTH).await;
    clock.tick_in(gb, "SaveMainData", 9).await;
    copy_data(
        gb,
        clock,
        W_MAIN_DATA_START,
        S_MAIN_DATA,
        W_MAIN_DATA_END - W_MAIN_DATA_START,
    )
    .await;
    clock.tick_in(gb, "SaveMainData", 9).await;
    copy_data(
        gb,
        clock,
        W_SPRITE_DATA_START,
        S_SPRITE_DATA,
        W_SPRITE_DATA_END - W_SPRITE_DATA_START,
    )
    .await;
    clock.tick_in(gb, "SaveMainData", 9).await;
    copy_data(
        gb,
        clock,
        W_BOX_DATA_START,
        S_CUR_BOX_DATA,
        W_BOX_DATA_END - W_BOX_DATA_START,
    )
    .await;
    clock.tick_in(gb, "SaveMainData", 13).await;
    let animations = gb.hram.tile_animations;
    write(gb, SAVE_BANK, S_TILE_ANIMATIONS, animations);
    let sum = calc_check_sum(gb, clock, S_GAME_DATA, S_MAIN_DATA_CHECK_SUM - S_GAME_DATA).await;
    clock.tick_in(gb, "SaveMainData", 16).await;
    write(gb, SAVE_BANK, S_MAIN_DATA_CHECK_SUM, sum);
}

/// Bieżące pudełko do SRAM, suma kontrolna.
///
/// # Źródło asm
/// `engine/menus/save.asm` → `SaveCurrentBoxData`.
async fn save_current_box_data(gb: &mut Gb, clock: &mut WorkClock) {
    clock.tick_in(gb, "SaveCurrentBoxData", 20).await;
    copy_data(
        gb,
        clock,
        W_BOX_DATA_START,
        S_CUR_BOX_DATA,
        W_BOX_DATA_END - W_BOX_DATA_START,
    )
    .await;
    clock.tick_in(gb, "SaveCurrentBoxData", 6).await;
    let sum = calc_check_sum(gb, clock, S_GAME_DATA, S_MAIN_DATA_CHECK_SUM - S_GAME_DATA).await;
    clock.tick_in(gb, "SaveCurrentBoxData", 16).await;
    write(gb, SAVE_BANK, S_MAIN_DATA_CHECK_SUM, sum);
}

/// Drużyna i Pokédex (tylko flagi złapanych i widzianych) do SRAM, suma kontrolna.
///
/// # Źródło asm
/// `engine/menus/save.asm` → `SavePartyAndDexData`.
async fn save_party_and_dex_data(gb: &mut Gb, clock: &mut WorkClock) {
    clock.tick_in(gb, "SavePartyAndDexData", 20).await;
    copy_data(
        gb,
        clock,
        W_PARTY_DATA_START,
        S_PARTY_DATA,
        W_MAIN_DATA_START - W_PARTY_DATA_START,
    )
    .await;
    clock.tick_in(gb, "SavePartyAndDexData", 9).await;
    copy_data(
        gb,
        clock,
        W_MAIN_DATA_START,
        S_MAIN_DATA,
        W_POKEDEX_SEEN_END - W_MAIN_DATA_START,
    )
    .await;
    clock.tick_in(gb, "SavePartyAndDexData", 6).await;
    let sum = calc_check_sum(gb, clock, S_GAME_DATA, S_MAIN_DATA_CHECK_SUM - S_GAME_DATA).await;
    clock.tick_in(gb, "SavePartyAndDexData", 16).await;
    write(gb, SAVE_BANK, S_MAIN_DATA_CHECK_SUM, sum);
}

/// Wczytuje zapis z SRAM; zła suma kontrolna — „The file data is destroyed!” i 100 klatek. Wynik
/// w `wSaveFileStatus`: 2 = zapis wczytany, 1 = uszkodzony.
///
/// # Źródło asm
/// `engine/menus/save.asm` → `TryLoadSaveFile` (`ClearScreen`, `LoadFontTilePatterns`, `LoadTextBoxTilePatterns`,
/// `LoadMainData`, `LoadCurrentBoxData`, `LoadPartyAndDexData`, `.badsum`: `BIT_NO_TEXT_DELAY`,
/// `FileDataDestroyedText`, `DelayFrames(100)`).
///
/// # Zgodność ze sprzętem
/// Kopie i sumy kontrolne trwają kilka klatek — `VBlank` jak w [`save_game_data`]; dane z pliku są niezaufane, ale
/// gra przyjmuje każdy zapis o zgodnej sumie (jak na Game Boyu) — zakresy sprawdza host przed wczytaniem.
///
/// # Errors
/// Soft reset z `PrintText`.
pub async fn try_load_save_file(gb: &mut Gb) -> GameResult {
    clear_screen(gb).await;
    load_font_tile_patterns(gb).await;
    load_text_box_tile_patterns(gb).await;
    let mut clock = WorkClock::new(LOAD_FIRST_VBLANK, LOAD_VBLANK_PERIOD);
    let ok = load_main_data(gb, &mut clock).await
        && load_current_box_data(gb, &mut clock).await
        && load_party_and_dex_data(gb, &mut clock).await;
    // VBlank po powrocie z `LoadPartyAndDexData`, przed zapisem `wSaveFileStatus` (trace `wczytaj`).
    clock.tick_in(gb, "TryLoadSaveFile", 8).await;
    if ok {
        gb.wram.save_file_status = 2;
        return Ok(());
    }
    gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
    let src = far_text(gb, &["_FileDataDestroyedText"]);
    print_text(gb, src).await?;
    delay_frames(gb, 100).await;
    gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
    gb.wram.save_file_status = 1;
    Ok(())
}

/// Wczytuje imię gracza, dane główne, sprite'y i pudełko z SRAM (po sprawdzeniu sumy kontrolnej); `false` =
/// zła suma (`CheckSumFailed`).
///
/// # Źródło asm
/// `engine/menus/save.asm` → `LoadMainData` (suma liczona drugi raz, gdy pierwsza się nie zgadza;
/// `.checkSumMatched`: `set BIT_NO_PREVIOUS_MAP, [wCurMapTileset]`, `sTileAnimations` → `hTileAnimations`).
async fn load_main_data(gb: &mut Gb, clock: &mut WorkClock) -> bool {
    if !check_sum_matches(gb, clock, "LoadMainData").await
        && !check_sum_matches(gb, clock, "LoadMainData").await
    {
        return false;
    }
    copy_data(gb, clock, S_GAME_DATA, W_PLAYER_NAME, NAME_LENGTH).await;
    clock.tick_in(gb, "LoadMainData", 9).await;
    copy_data(
        gb,
        clock,
        S_MAIN_DATA,
        W_MAIN_DATA_START,
        W_MAIN_DATA_END - W_MAIN_DATA_START,
    )
    .await;
    clock.tick_in(gb, "LoadMainData", 14).await;
    gb.wram.cur_map_tileset |= 1 << BIT_NO_PREVIOUS_MAP;
    copy_data(
        gb,
        clock,
        S_SPRITE_DATA,
        W_SPRITE_DATA_START,
        W_SPRITE_DATA_END - W_SPRITE_DATA_START,
    )
    .await;
    clock.tick_in(gb, "LoadMainData", 7).await;
    gb.hram.tile_animations = read(gb, SAVE_BANK, S_TILE_ANIMATIONS);
    copy_data(
        gb,
        clock,
        S_CUR_BOX_DATA,
        W_BOX_DATA_START,
        W_BOX_DATA_END - W_BOX_DATA_START,
    )
    .await;
    clock.tick_in(gb, "LoadMainData", 12).await;
    true
}

/// Wczytuje bieżące pudełko z SRAM (po sprawdzeniu sumy kontrolnej).
///
/// # Źródło asm
/// `engine/menus/save.asm` → `LoadCurrentBoxData`.
async fn load_current_box_data(gb: &mut Gb, clock: &mut WorkClock) -> bool {
    if !check_sum_matches(gb, clock, "LoadCurrentBoxData").await {
        return false;
    }
    copy_data(
        gb,
        clock,
        S_CUR_BOX_DATA,
        W_BOX_DATA_START,
        W_BOX_DATA_END - W_BOX_DATA_START,
    )
    .await;
    clock.tick_in(gb, "LoadCurrentBoxData", 12).await;
    true
}

/// Wczytuje drużynę i flagi Pokédexu z SRAM (po sprawdzeniu sumy kontrolnej).
///
/// # Źródło asm
/// `engine/menus/save.asm` → `LoadPartyAndDexData`.
async fn load_party_and_dex_data(gb: &mut Gb, clock: &mut WorkClock) -> bool {
    if !check_sum_matches(gb, clock, "LoadPartyAndDexData").await {
        return false;
    }
    copy_data(
        gb,
        clock,
        S_PARTY_DATA,
        W_PARTY_DATA_START,
        W_MAIN_DATA_START - W_PARTY_DATA_START,
    )
    .await;
    clock.tick_in(gb, "LoadPartyAndDexData", 9).await;
    copy_data(
        gb,
        clock,
        S_MAIN_DATA,
        W_MAIN_DATA_START,
        W_POKEDEX_SEEN_END - W_MAIN_DATA_START,
    )
    .await;
    clock.tick_in(gb, "LoadPartyAndDexData", 12).await;
    true
}

/// Przycisk launchera #3: SRAM z pliku `.sav` (sprawdzony przez hosta [`validate_sav`]), `TryLoadSaveFile`
/// i — przy zgodnej sumie — `.pressedA` z CONTINUE (wybielenie, kierunek w dół, 10 klatek, `SpecialEnterMap`);
/// `true` = wywołujący skacze do `EnterMap`.
///
/// # Źródło asm
/// `engine/menus/save.asm` → `TryLoadSaveFile`; `engine/menus/main_menu.asm` → `MainMenu.pressedA`.
///
/// # Uproszczenia
/// Narzędzie hosta spoza ROM-u: na Game Boyu wczytanie wymaga włączenia konsoli i CONTINUE; tu bez ekranu
/// tytułowego. Przy złej sumie (plik zmieniony po walidacji) gra pokazuje „The file data is destroyed!” i wraca na
/// mapę z niezmienionym stanem pamięci (asm nie kopiuje danych przy złej sumie).
///
/// # Errors
/// Soft reset z `PrintText`.
pub async fn host_load_game(gb: &mut Gb) -> GameResult<bool> {
    let Some(sram) = gb.port.take_loaded_sram() else {
        return Ok(false);
    };
    if sram.len() != SRAM_SIZE {
        return Ok(false);
    }
    gb.sram = sram;
    try_load_save_file(gb).await?;
    if gb.wram.save_file_status != 2 {
        crate::home::text_script::close_text_display(gb).await;
        return Ok(false);
    }
    crate::home::palettes::gb_pal_white_out_with_delay3(gb).await;
    clear_screen(gb).await;
    gb.wram.player_direction = crate::hw::PLAYER_DIR_DOWN;
    delay_frames(gb, 10).await;
    crate::engine::menus::main_menu::enter_saved_game_prepare(gb).await;
    Ok(true)
}

/// Czy w SRAM jest imię gracza zakończone `@` (w ciągu `NAME_LENGTH` bajtów) — znak, że może tam być zapis.
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `CheckForPlayerNameInSRAM`.
#[must_use]
pub fn check_for_player_name_in_sram(gb: &Gb) -> bool {
    (0..NAME_LENGTH).any(|i| read(gb, SAVE_BANK, S_GAME_DATA + i) == crate::hw::ch::TERMINATOR)
}

/// Czy można zapisać bez pytania: `true` (flaga Z) — brak imienia w SRAM albo ten sam `wPlayerID`; `false` —
/// zapis innej gry albo uszkodzony (pytanie „The older file will be erased”).
///
/// # Źródło asm
/// `engine/menus/save.asm` → `CheckPreviousSaveFile` (komentarz w pokered mówi „z set, gdy dane uszkodzone”, ale
/// `jr nz, .next` po złej sumie zwraca NZ — pytanie się pojawia; port robi to samo).
///
/// # Zgodność ze sprzętem
/// Suma liczona bez `VBlank` w środku (jedno sprawdzenie ≈ 2,5 klatki pracy) — przybliżenie, patrz Uproszczenia.
///
/// # Uproszczenia
/// Czas sumy kontrolnej (≈ 44 000 cykli) liczony zegarem jak w zapisie.
pub async fn check_previous_save_file(gb: &mut Gb, clock: &mut WorkClock) -> bool {
    clock.tick_in(gb, "CheckPreviousSaveFile", 14).await;
    if read(gb, SAVE_BANK, S_GAME_DATA) == 0 {
        return true;
    }
    if !check_sum_matches(gb, clock, "CheckPreviousSaveFile").await {
        return false;
    }
    let saved = u16::from_le_bytes([
        read(gb, SAVE_BANK, S_MAIN_DATA + (W_PLAYER_ID - W_MAIN_DATA_START)),
        read(gb, SAVE_BANK, S_MAIN_DATA + (W_PLAYER_ID - W_MAIN_DATA_START) + 1),
    ]);
    let id = u16::from_le_bytes([gb.r8(W_PLAYER_ID), gb.r8(W_PLAYER_ID + 1)]);
    saved == id
}

/// Menu SAVE z menu START: ekran informacji, „Would you like to SAVE the game?”, YES/NO, ewentualnie „The older
/// file will be erased to save. Okay?”, zapis, „Now saving...”, 120 klatek, „`<PLAYER>` saved the game!”,
/// `SFX_SAVE` i 30 klatek.
///
/// # Źródło asm
/// `engine/menus/save.asm` → `SaveMenu` (`PrintSaveScreenText`, `SaveTheGame_YesOrNo`, `wSaveFileStatus`,
/// `CheckPreviousSaveFile`, `.save`: `SaveGameData`, `ClearScreenArea` (1, 13) 4 × 18, `NowSavingString` w (1, 14),
/// `DelayFrames(120)`, `GameSavedText`, `PlaySoundWaitForCurrent`, `WaitForSoundToFinish`, `DelayFrames(30)`).
///
/// # Uproszczenia
/// Dźwięk nie gra — czas `SFX_SAVE` z tabeli (w testach z wyroczni).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn save_menu(gb: &mut Gb) -> GameResult {
    crate::engine::menus::main_menu::print_save_screen_text(gb).await?;
    let src = far_text(gb, &["_WouldYouLikeToSaveText"]);
    if save_the_game_yes_or_no(gb, src).await? != 0 {
        return Ok(());
    }
    let mut clock = WorkClock::new(SAVE_FIRST_VBLANK, SAVE_VBLANK_PERIOD);
    if gb.wram.save_file_status != 1 && !check_previous_save_file(gb, &mut clock).await {
        let src = far_text(gb, &["_OlderFileWillBeErasedText"]);
        if save_the_game_yes_or_no(gb, src).await? != 0 {
            return Ok(());
        }
        clock = WorkClock::new(SAVE_FIRST_VBLANK, SAVE_VBLANK_PERIOD);
    }
    save_game_data_with(gb, &mut clock).await;
    clear_screen_area(gb, coord(1, 13), 4, 18);
    let src = Src::Bytes(
        Rc::from(gb.data.text.encode("Now saving...@").unwrap_or_default()),
        0,
    );
    place_string(gb, src, coord(1, 14)).await?;
    delay_frames(gb, 120).await;
    let src = far_text(gb, &["_GameSavedText"]);
    print_text(gb, src).await?;
    play_sound_wait_for_current(gb, Sfx::Save).await;
    wait_for_sound_to_finish_oracle(gb).await;
    delay_frames(gb, 30).await;
    Ok(())
}

/// Tekst i menu YES/NO w (0, 7); zwraca `wCurrentMenuItem` (0 = YES).
///
/// # Źródło asm
/// `engine/menus/save.asm` → `SaveTheGame_YesOrNo` (`PrintText`, `hlcoord 0, 7`, `lb bc, 8, 1`,
/// `TWO_OPTION_MENU` → `DisplayTextBoxID`).
///
/// # Errors
/// Soft reset z `Joypad`.
async fn save_the_game_yes_or_no(gb: &mut Gb, src: Src) -> GameResult<u8> {
    print_text(gb, src).await?;
    gb.wram.text_box_id = crate::hw::TWO_OPTION_MENU;
    crate::home::yes_no::display_two_option_menu(gb, coord(0, 7), 8, 1).await?;
    Ok(gb.wram.current_menu_item)
}

/// `NUM_BOXES`.
const NUM_BOXES: u8 = 12;
/// Pudełka w jednym banku SRAM (`NUM_BOXES / 2`).
const BOXES_PER_BANK: u8 = NUM_BOXES / 2;
/// `sBox1` (bank 2) i `sBox7` (bank 3).
const S_BOX1: u16 = SRAM_START;
/// Długość danych pudełka (`wBoxDataEnd - wBoxDataStart`).
const BOX_DATA_LENGTH: u16 = W_BOX_DATA_END - W_BOX_DATA_START;
/// `sBank2AllBoxesChecksum` / `sBank3AllBoxesChecksum`; dalej sumy sześciu pudełek.
const S_ALL_BOXES_CHECKSUM: u16 = S_BOX1 + BOXES_PER_BANK as u16 * BOX_DATA_LENGTH;
/// Banki pudełek (`BANK("Saved Boxes 1")`, `BANK("Saved Boxes 2")`).
const BOX_BANKS: [usize; 2] = [2, 3];
/// `BIT_HAS_CHANGED_BOXES` w `wCurrentBoxNum`.
const BIT_HAS_CHANGED_BOXES: u8 = 7;
/// Cykle M do pierwszego `VBlank` przy zerowaniu pudełek (po powrocie z menu YES/NO; trace `pc_pudelko`: 7 240).
const EMPTY_BOXES_FIRST_VBLANK: u32 = 7_300;
/// Cykle M do pierwszego `VBlank` przy zmianie pudełka (po `HandleMenuInput`; trace `pc_pudelko`: 14 105 i 14 170).
const CHANGE_BOX_FIRST_VBLANK: u32 = 14_100;
/// Cykle M pracy między kolejnymi `VBlank` przy pudełkach w Centrum Pokémon (trace `pc_pudelko`: 14 270–14 340).
const BOX_VBLANK_PERIOD: u32 = 14_300;

/// Adres `TextPredefs` w ROM-ie (`$00:3F22`, `pokered.sym`) — w porcie zastępuje go znacznik
/// [`crate::home::text_script::TEXT_PREDEFS`].
const TEXT_PREDEFS_ADDRESS: u16 = 0x3F22;

/// Bank SRAM i adres pudełka `wCurrentBoxNum`.
///
/// # Źródło asm
/// `engine/menus/save.asm` → `GetBoxSRAMLocation`, `BoxSRAMPointerTable`.
///
/// # Uproszczenia
/// Numer spoza 0–11 (tylko z uszkodzonych danych) liczony modulo 12 — asm czytałby adres spoza tabeli.
fn get_box_sram_location(gb: &Gb) -> (usize, u16) {
    let number = (gb.r8(W_CURRENT_BOX_NUM) & BOX_NUM_MASK) % NUM_BOXES;
    let bank = if number < BOXES_PER_BANK { 2 } else { 3 };
    (
        bank,
        S_BOX1 + u16::from(number % BOXES_PER_BANK) * BOX_DATA_LENGTH,
    )
}

/// Sumy kontrolne banku pudełek: wszystkich razem i każdego z sześciu osobno.
///
/// # Źródło asm
/// `engine/menus/save.asm` → `CalcCheckSum` (`sBank2AllBoxesChecksum - sBox1` bajtów), `CalcIndividualBoxCheckSums`.
async fn calc_box_check_sums(gb: &mut Gb, clock: &mut WorkClock) {
    let sum = calc_check_sum(gb, clock, S_BOX1, S_ALL_BOXES_CHECKSUM - S_BOX1).await;
    write(gb, clock.bank, S_ALL_BOXES_CHECKSUM, sum);
    clock.add(20);
    for i in 0..u16::from(BOXES_PER_BANK) {
        let end = S_BOX1 + (i + 1) * BOX_DATA_LENGTH;
        let sum = calc_check_sum(gb, clock, end - BOX_DATA_LENGTH, BOX_DATA_LENGTH).await;
        // `VBlank` w samej pętli (HL = koniec pudełka): przed zapisem sumy (przesunięcie PC 8–9) albo po nim.
        let in_loop = |label: &str, hl: u16, regs: Option<(u16, u16, u16)>, before: bool| {
            is_label(label, "CalcIndividualBoxCheckSums")
                && hl == end
                && regs.is_none_or(|(_, _, offset)| matches!(offset, 8 | 9) == before)
        };
        clock
            .tick(gb, |label, hl, regs| in_loop(label, hl, regs, true))
            .await;
        write(gb, clock.bank, S_ALL_BOXES_CHECKSUM + 1 + i, sum);
        clock
            .tick(gb, |label, hl, regs| in_loop(label, hl, regs, false))
            .await;
        clock.add(25);
    }
}

/// Pierwsza zmiana pudełka: wszystkie 12 pudełek w SRAM staje się puste (liczba 0 i `$FF`), z sumami kontrolnymi.
///
/// # Źródło asm
/// `engine/menus/save.asm` → `EmptyAllSRAMBoxes`, `EmptySRAMBoxesInBank`, `EmptySRAMBox`.
///
/// # Zgodność ze sprzętem
/// Sumy dwóch banków (4 × 6732 bajty po 11 cykli M) trwają ≈ 21 klatek — `VBlank` jak w [`save_game_data`].
async fn empty_all_sram_boxes(gb: &mut Gb) {
    let mut clock = WorkClock::new(EMPTY_BOXES_FIRST_VBLANK, BOX_VBLANK_PERIOD);
    for bank in BOX_BANKS {
        clock.bank = bank;
        for i in 0..u16::from(BOXES_PER_BANK) {
            empty_sram_box(gb, bank, S_BOX1 + i * BOX_DATA_LENGTH);
        }
        calc_box_check_sums(gb, &mut clock).await;
    }
}

/// Puste pudełko pod `hl`: liczba Pokémonów 0 i koniec listy `$FF` (reszta danych zostaje).
///
/// # Źródło asm
/// `engine/menus/save.asm` → `EmptySRAMBox`.
fn empty_sram_box(gb: &mut Gb, bank: usize, hl: u16) {
    write(gb, bank, hl, 0);
    write(gb, bank, hl.wrapping_add(1), 0xFF);
}

/// Kopiuje całe pudełko z `hl` do `de` (WRAM ↔ bank SRAM z zegara), oznacza źródło jako puste i liczy sumy banku.
///
/// # Źródło asm
/// `engine/menus/save.asm` → `CopyBoxToOrFromSRAM`.
async fn copy_box_to_or_from_sram(gb: &mut Gb, clock: &mut WorkClock, hl: u16, de: u16) {
    copy_data(gb, clock, hl, de, BOX_DATA_LENGTH).await;
    empty_sram_box(gb, clock.bank, hl);
    clock.add(20);
    calc_box_check_sums(gb, clock).await;
}

/// CHANGE BOX: pytanie, wybór z 12 pudełek, stare pudełko do SRAM, nowe do WRAM i zapis gry.
///
/// # Źródło asm
/// `engine/menus/save.asm` → `ChangeBox` (`EmptyAllSRAMBoxes` przy pierwszej zmianie, `DisplayChangeBoxMenu`,
/// `BIT_DOUBLE_SPACED_MENU`, `CopyBoxToOrFromSRAM` × 2, `RestoreMapTextPointer`, `SaveGameData`,
/// `SetMapTextPointer`, `SFX_SAVE`).
///
/// # Zgodność ze sprzętem
/// Wybór tego samego pudełka też zapisuje grę. Po zapisie `wCurMapTextPtr` = adres `wChangeBoxSavedMapTextPointer`,
/// nie jego zawartość (błąd oryginału) — bez skutku, bo `PrintPredefTextID` przywraca wskaźnik z `hSavedMapTextPtr`.
///
/// # Errors
/// Soft reset w menu i tekstach.
pub async fn change_box(gb: &mut Gb) -> GameResult {
    let src = far_text(gb, &["_WhenYouChangeBoxText"]);
    print_text(gb, src).await?;
    crate::home::yes_no::yes_no_choice(gb).await?;
    if gb.wram.current_menu_item != 0 {
        return Ok(());
    }
    if gb.r8(W_CURRENT_BOX_NUM) & (1 << BIT_HAS_CHANGED_BOXES) == 0 {
        empty_all_sram_boxes(gb).await;
    }
    display_change_box_menu(gb).await?;
    crate::home::update_sprites::update_sprites_split(gb).await;
    gb.hram.ui_layout_flags |= 1 << BIT_DOUBLE_SPACED_MENU;
    let keys = crate::home::window::handle_menu_input(gb).await?;
    gb.hram.ui_layout_flags &= !(1 << BIT_DOUBLE_SPACED_MENU);
    if keys & PAD_B != 0 {
        return Ok(());
    }
    let mut clock = WorkClock::new(CHANGE_BOX_FIRST_VBLANK, BOX_VBLANK_PERIOD);
    let (bank, address) = get_box_sram_location(gb);
    clock.bank = bank;
    copy_box_to_or_from_sram(gb, &mut clock, W_BOX_DATA_START, address).await;
    let number = gb.wram.current_menu_item | 1 << BIT_HAS_CHANGED_BOXES;
    gb.w8(W_CURRENT_BOX_NUM, number);
    let (bank, address) = get_box_sram_location(gb);
    clock.bank = bank;
    copy_box_to_or_from_sram(gb, &mut clock, address, W_BOX_DATA_START).await;
    let pointer = match gb.wram.cur_map_text_ptr {
        crate::home::text_script::TEXT_PREDEFS => TEXT_PREDEFS_ADDRESS,
        other => other,
    };
    let [lo, hi] = pointer.to_le_bytes();
    gb.copy_bytes_to(W_CHANGE_BOX_SAVED_MAP_TEXT_POINTER, &[lo, hi]);
    gb.wram.cur_map_text_ptr = gb.hram.saved_map_text_ptr; // RestoreMapTextPointer
    clock.bank = SAVE_BANK;
    save_game_data_with(gb, &mut clock).await;
    gb.hram.saved_map_text_ptr = gb.wram.cur_map_text_ptr; // SetMapTextPointer
    gb.wram.cur_map_text_ptr = W_CHANGE_BOX_SAVED_MAP_TEXT_POINTER;
    play_sound_wait_for_current(gb, Sfx::Save).await;
    wait_for_sound_to_finish_oracle(gb).await;
    Ok(())
}

/// Lista 12 pudełek (Poké Ball przy niepustych), numer bieżącego i „Choose a `<PKMN>` BOX.”.
///
/// # Źródło asm
/// `engine/menus/save.asm` → `DisplayChangeBoxMenu` (`.singleDigitBoxNum`, `.next`, `.loop`,
/// `.skipPlacingPokeball`), `BoxNames`, `BoxNoText`, `ChooseABoxText`.
///
/// # Errors
/// Soft reset w tekście.
async fn display_change_box_menu(gb: &mut Gb) -> GameResult {
    use crate::engine::pokemon::bills_pc::{box_number, fixed, place_box_number};
    use crate::home::text::text_box_border_oracle;
    gb.hram.auto_bg_transfer_enabled = 0;
    gb.wram.menu_watched_keys = PAD_A | PAD_B;
    gb.wram.max_menu_item = NUM_BOXES - 1;
    gb.wram.top_menu_item_y = 1;
    gb.wram.top_menu_item_x = 12;
    gb.wram.menu_watch_moving_out_of_bounds = 0;
    let number = gb.r8(W_CURRENT_BOX_NUM) & BOX_NUM_MASK;
    gb.wram.current_menu_item = number;
    gb.wram.last_menu_item = number;
    text_box_border_oracle(gb, coord(0, 0), 2, 9).await;
    let src = far_text(gb, &["_ChooseABoxText"]);
    print_text(gb, src).await?;
    text_box_border_oracle(gb, coord(11, 0), 12, 7).await;
    gb.hram.ui_layout_flags |= 1 << BIT_SINGLE_SPACED_LINES;
    let names: Vec<String> = (1..=NUM_BOXES).map(|n| format!("BOX{n:2}")).collect();
    let names = fixed(gb, &format!("{}@", names.join("<NEXT>")));
    place_string(gb, names, coord(13, 1)).await?;
    gb.hram.ui_layout_flags &= !(1 << BIT_SINGLE_SPACED_LINES);
    let digits = box_number(gb);
    place_box_number(gb, digits, coord(9, 2));
    let text = fixed(gb, "BOX No.@");
    place_string(gb, text, coord(1, 2)).await?;
    get_mon_counts_for_all_boxes(gb);
    for i in 0..NUM_BOXES {
        if gb.r8(W_BOX_MON_COUNTS + u16::from(i)) != 0 {
            poke(gb, coord(18, 1 + i), POKEBALL_TILE);
        }
    }
    gb.hram.auto_bg_transfer_enabled = 1;
    Ok(())
}

/// Kafelek Poké Balla w menu pudełek (`vChars2 tile $78`).
const POKEBALL_TILE: u8 = 0x78;

/// Liczby Pokémonów 12 pudełek do `wBoxMonCounts` (bieżącego — z WRAM).
///
/// # Źródło asm
/// `engine/menus/save.asm` → `GetMonCountsForAllBoxes`, `GetMonCountsForBoxesInBank`.
fn get_mon_counts_for_all_boxes(gb: &mut Gb) {
    let mut to = W_BOX_MON_COUNTS;
    for bank in BOX_BANKS {
        for i in 0..u16::from(BOXES_PER_BANK) {
            let count = read(gb, bank, S_BOX1 + i * BOX_DATA_LENGTH);
            gb.w8(to, count);
            to += 1;
        }
    }
    let current = u16::from(gb.r8(W_CURRENT_BOX_NUM) & BOX_NUM_MASK);
    gb.w8(W_BOX_MON_COUNTS + current, gb.r8(W_BOX_DATA_START));
}

/// Wypełnia cały SRAM (4 banki) bajtami `$FF`.
///
/// # Źródło asm
/// `engine/menus/save.asm` → `ClearAllSRAMBanks` (`.PadSRAM_FF`); `home/tilemap.asm` → `FillMemory`.
///
/// # Zgodność ze sprzętem
/// 32 KiB po 10 cykli M to ≈ 20 klatek: `VBlank` z liczby cykli (trace `kasowanie_zapisu`).
pub async fn clear_all_sram_banks(gb: &mut Gb) {
    let mut next = CLEAR_SRAM_FIRST_VBLANK;
    for i in 0..SRAM_SIZE {
        let cycles = u32::try_from(i)
            .unwrap_or(u32::MAX)
            .saturating_mul(FILL_MEMORY_CYCLES);
        if cycles >= next {
            next = next.saturating_add(CLEAR_SRAM_VBLANK_PERIOD);
            crate::home::vblank::vblank_interrupt(gb).await;
        }
        if let Some(slot) = gb.sram.get_mut(i) {
            *slot = 0xFF;
        }
    }
}

/// Cykle M jednego obrotu pętli `FillMemory`.
const FILL_MEMORY_CYCLES: u32 = 10;
/// Cykle M od początku `ClearAllSRAMBanks` do pierwszego `VBlank`.
const CLEAR_SRAM_FIRST_VBLANK: u32 = 14_000;
/// Cykle M pracy między kolejnymi `VBlank` na ekranie tytułowym (muzyka gra, bez sprite'ów mapy).
const CLEAR_SRAM_VBLANK_PERIOD: u32 = 15_140;

/// Błąd sprawdzenia pliku `.sav` przed wczytaniem do gry (przycisk launchera #3; dane z pliku są niezaufane).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SavError {
    /// Rozmiar inny niż 32 KiB.
    Rozmiar(usize),
    /// Brak imienia gracza zakończonego `@` (`CheckForPlayerNameInSRAM`).
    BrakZapisu,
    /// Suma kontrolna niezgodna (`CheckSumFailed`).
    SumaKontrolna,
    /// Pole poza zakresem: nazwa pola i wartość.
    Zakres(&'static str, u32),
}

impl std::fmt::Display for SavError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rozmiar(n) => write!(f, "plik ma {n} B zamiast {SRAM_SIZE} B"),
            Self::BrakZapisu => f.write_str("w pliku nie ma zapisu gry (brak imienia gracza)"),
            Self::SumaKontrolna => f.write_str("zła suma kontrolna — „The file data is destroyed!”"),
            Self::Zakres(pole, wartosc) => write!(f, "pole {pole} poza zakresem ({wartosc})"),
        }
    }
}

impl std::error::Error for SavError {}

/// Sprawdza plik `.sav` przed wczytaniem do gry: rozmiar 32 KiB, imię gracza, suma kontrolna i zakresy pól,
/// których gra nie sprawdza, a które indeksują tablice (mapa, drużyna, gatunki, poziomy, torba, pudełko).
///
/// # Źródło asm
/// `engine/menus/main_menu.asm` → `CheckForPlayerNameInSRAM`; `engine/menus/save.asm` → `LoadMainData`
/// (suma kontrolna). Zakresy z `constants/` (`NUM_POKEMON`, `MAX_LEVEL`, `PARTY_LENGTH`, `BAG_ITEM_CAPACITY`,
/// `MONS_PER_BOX`) i liczby map w danych pokered.
///
/// # Errors
/// [`SavError`] — pierwszy znaleziony problem.
pub fn validate_sav(sram: &[u8], num_maps: usize) -> Result<(), SavError> {
    if sram.len() != SRAM_SIZE {
        return Err(SavError::Rozmiar(sram.len()));
    }
    let byte = |address: u16| sram.get(sram_index(address)).copied().unwrap_or(0);
    // Adres w SRAM odpowiadający zmiennej WRAM z bloku danych głównych albo drużyny.
    let main = |w: u16| S_MAIN_DATA + (w - W_MAIN_DATA_START);
    let party = |w: u16| S_PARTY_DATA + (w - W_PARTY_DATA_START);
    if !(0..NAME_LENGTH).any(|i| byte(S_GAME_DATA + i) == crate::hw::ch::TERMINATOR) {
        return Err(SavError::BrakZapisu);
    }
    if game_data_check_sum(sram) != Some(byte(S_MAIN_DATA_CHECK_SUM)) {
        return Err(SavError::SumaKontrolna);
    }
    let cur_map = byte(main(0xD35E)); // wCurMap
    if usize::from(cur_map) >= num_maps {
        return Err(SavError::Zakres("wCurMap", u32::from(cur_map)));
    }
    let count = byte(party(W_PARTY_DATA_START)); // wPartyCount
    if count > 6 {
        return Err(SavError::Zakres("wPartyCount", u32::from(count)));
    }
    for i in 0..u16::from(count) {
        let species = byte(party(W_PARTY_DATA_START + 1 + i));
        if species == 0 || species > 190 {
            return Err(SavError::Zakres("wPartySpecies", u32::from(species)));
        }
        let mon = party(0xD16B) + i * 44; // wPartyMon1 + i * PARTYMON_STRUCT_LENGTH
        let level = byte(mon + 33); // MON_LEVEL
        if !(1..=100).contains(&level) {
            return Err(SavError::Zakres("wPartyMon level", u32::from(level)));
        }
    }
    if byte(party(W_PARTY_DATA_START + 1 + u16::from(count))) != 0xFF {
        return Err(SavError::Zakres("wPartySpecies end", u32::from(count)));
    }
    let bag = byte(main(0xD31D)); // wNumBagItems
    if bag > 20 {
        return Err(SavError::Zakres("wNumBagItems", u32::from(bag)));
    }
    let boxed = byte(S_CUR_BOX_DATA); // wBoxCount
    if boxed > 20 {
        return Err(SavError::Zakres("wBoxCount", u32::from(boxed)));
    }
    let items = byte(main(W_NUM_BOX_ITEMS));
    if items > PC_ITEM_CAPACITY {
        return Err(SavError::Zakres("wNumBoxItems", u32::from(items)));
    }
    // Pudełka w bankach 2 i 3 (ETAP R38) — tylko, gdy gra już je założyła (pierwsza zmiana pudełka zeruje wszystkie).
    let current = byte(main(W_CURRENT_BOX_NUM));
    if current & BOX_NUM_MASK >= NUM_BOXES {
        return Err(SavError::Zakres("wCurrentBoxNum", u32::from(current)));
    }
    if current & (1 << BIT_HAS_CHANGED_BOXES) != 0 {
        for bank in BOX_BANKS {
            for i in 0..u16::from(BOXES_PER_BANK) {
                let at = bank_index(bank, S_BOX1 + i * BOX_DATA_LENGTH);
                let count = sram.get(at).copied().unwrap_or(0);
                if count > 20 {
                    return Err(SavError::Zakres("sBox", u32::from(count)));
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plik `.sav` z imieniem „A@”, jedną liczbą Pokémonów i poprawną sumą kontrolną.
    fn sav() -> Vec<u8> {
        let mut s = vec![0_u8; SRAM_SIZE];
        let at = |a: u16| sram_index(a);
        s[at(S_GAME_DATA)] = 0x80;
        s[at(S_GAME_DATA + 1)] = 0x50;
        s[at(S_PARTY_DATA)] = 1;
        s[at(S_PARTY_DATA + 1)] = 0xB0; // CHARMANDER
        s[at(S_PARTY_DATA + 2)] = 0xFF;
        s[at(S_PARTY_DATA + (0xD16B - W_PARTY_DATA_START) + 33)] = 5;
        let sum = game_data_check_sum(&s).unwrap();
        s[at(S_MAIN_DATA_CHECK_SUM)] = sum;
        s
    }

    #[test]
    fn uklad_sram_jak_w_sram_asm() {
        assert_eq!(sram_index(S_GAME_DATA), 0x2598);
        assert_eq!(S_MAIN_DATA - S_GAME_DATA, NAME_LENGTH);
        assert_eq!(S_SPRITE_DATA - S_MAIN_DATA, W_MAIN_DATA_END - W_MAIN_DATA_START);
        assert_eq!(
            S_PARTY_DATA - S_SPRITE_DATA,
            W_SPRITE_DATA_END - W_SPRITE_DATA_START
        );
        assert_eq!(
            S_CUR_BOX_DATA - S_PARTY_DATA,
            W_MAIN_DATA_START - W_PARTY_DATA_START
        );
        assert_eq!(
            S_TILE_ANIMATIONS - S_CUR_BOX_DATA,
            W_BOX_DATA_END - W_BOX_DATA_START
        );
        assert_eq!(S_MAIN_DATA_CHECK_SUM, S_TILE_ANIMATIONS + 1);
    }

    #[test]
    fn suma_kontrolna_to_dopelnienie_sumy() {
        let mut s = vec![0_u8; SRAM_SIZE];
        assert_eq!(game_data_check_sum(&s), Some(0xFF));
        s[sram_index(S_GAME_DATA)] = 1;
        s[sram_index(S_TILE_ANIMATIONS)] = 2;
        assert_eq!(game_data_check_sum(&s), Some(!3));
        assert_eq!(game_data_check_sum(&[0; 10]), None);
    }

    #[test]
    fn walidacja_sav() {
        assert_eq!(validate_sav(&sav(), 248), Ok(()));
        assert_eq!(validate_sav(&[0; 100], 248), Err(SavError::Rozmiar(100)));
        assert_eq!(validate_sav(&vec![0; SRAM_SIZE], 248), Err(SavError::BrakZapisu));
        let mut zla_suma = sav();
        zla_suma[sram_index(S_MAIN_DATA_CHECK_SUM)] ^= 1;
        assert_eq!(validate_sav(&zla_suma, 248), Err(SavError::SumaKontrolna));
        // Poziom 0 przy poprawnej sumie.
        let mut s = sav();
        s[sram_index(S_PARTY_DATA + (0xD16B - W_PARTY_DATA_START) + 33)] = 0;
        let sum = game_data_check_sum(&s).unwrap();
        s[sram_index(S_MAIN_DATA_CHECK_SUM)] = sum;
        assert!(matches!(validate_sav(&s, 248), Err(SavError::Zakres(..))));
        // Mapa spoza listy.
        assert!(matches!(
            validate_sav(&sav(), 0),
            Err(SavError::Zakres("wCurMap", 0))
        ));
    }

    /// Zmienia bajty pliku z [`sav`] i poprawia sumę kontrolną.
    fn zmieniony(zmiany: &[(usize, u8)]) -> Vec<u8> {
        let mut s = sav();
        for &(at, value) in zmiany {
            s[at] = value;
        }
        let sum = game_data_check_sum(&s).unwrap();
        s[sram_index(S_MAIN_DATA_CHECK_SUM)] = sum;
        s
    }

    #[test]
    fn walidacja_pudelek_i_przedmiotow_w_pc() {
        let main = |w: u16| sram_index(S_MAIN_DATA + (w - W_MAIN_DATA_START));
        let (number, items) = (main(W_CURRENT_BOX_NUM), main(W_NUM_BOX_ITEMS));
        let box9 = bank_index(3, S_BOX1 + 2 * BOX_DATA_LENGTH);
        for (zmiany, want) in [
            (vec![(items, 50)], Ok(())),
            (vec![(items, 51)], Err(SavError::Zakres("wNumBoxItems", 51))),
            (vec![(number, 11)], Ok(())),
            (vec![(number, 12)], Err(SavError::Zakres("wCurrentBoxNum", 12))),
            // Bez `BIT_HAS_CHANGED_BOXES` pudełka w SRAM są nieużywane.
            (vec![(number, 2), (box9, 21)], Ok(())),
            (vec![(number, 0x82), (box9, 20)], Ok(())),
            (
                vec![(number, 0x82), (box9, 21)],
                Err(SavError::Zakres("sBox", 21)),
            ),
        ] {
            assert_eq!(validate_sav(&zmieniony(&zmiany), 248), want);
        }
    }

    #[test]
    fn polozenie_pudelek_jak_box_sram_pointer_table() {
        let mut gb = crate::mem::tests::test_gb();
        for (number, bank, address) in [
            (0, 2, 0xA000),
            (0x85, 2, 0xB5EA),
            (6, 3, 0xA000),
            (0x8B, 3, 0xB5EA),
            (0xFF, 3, 0xA462), // poza tabelą: 127 mod 12 = 7
        ] {
            gb.w8(W_CURRENT_BOX_NUM, number);
            assert_eq!(get_box_sram_location(&gb), (bank, address), "{number}");
        }
        assert_eq!(S_ALL_BOXES_CHECKSUM, 0xBA4C);
    }

    proptest::proptest! {
        #[test]
        fn walidacja_nie_panikuje(dane in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..40_000)) {
            let _ = validate_sav(&dane, 248);
        }
    }
}
