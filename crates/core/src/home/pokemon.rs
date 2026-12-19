//! `home/pokemon.asm`: `LoadFrontSpriteByMonIndex`, `PlayCry` (ETAP R7a).

use crate::engine::battle::core::copy_uncompressed_pic_to_hl;
use crate::exec::GameResult;
use crate::home::pics::load_mon_front_sprite;
use crate::home::vblank::vblank_interrupt;
use crate::mem::{Gb, V_CHARS2};

/// Klatki (przerwania `VBlank`) czekania `WaitForSoundToFinish` po krzyku gatunku, z golden trace'ów ekranu tytułowego (D49).
const CRY_FRAMES: &[(&str, u8)] = &[
    ("CHARMANDER", 45),
    ("PIKACHU", 48),
    ("PIDGEOTTO", 46),
    ("SCYTHER", 39),
    ("ABRA", 67),
    ("NIDORAN_M", 32),
    ("RHYDON", 62),
    ("ONIX", 72),
    ("WEEDLE", 47),
    ("CLEFAIRY", 21),
    ("DITTO", 33),
    ("GASTLY", 67),
    ("MAGIKARP", 55),
    ("BULBASAUR", 48),
    ("SQUIRTLE", 53),
    ("PONYTA", 44),
    // ETAP R7b: `sound_cry_nidorina` w przemowie Oaka (golden trace `przemowa`).
    ("NIDORINA", 38),
];

/// Jak [`load_front_sprite_by_mon_index`], ale obrazek odbity w poziomie (`wSpriteFlipped = 1`).
///
/// # Źródło asm
/// `home/pokemon.asm` → `LoadFlippedFrontSpriteByMonIndex` (`wSpriteFlipped = 1`, dalej `LoadFrontSpriteByMonIndex`).
///
/// # Uproszczenia
/// Jak w [`load_front_sprite_by_mon_index`].
pub async fn load_flipped_front_sprite_by_mon_index(gb: &mut Gb, hl: u16) {
    gb.wram.sprite_flipped = 1;
    load_front_sprite_by_mon_index(gb, hl).await;
}

/// Ładuje obrazek z przodu gatunku `wCurPartySpecies` do `vFrontPic` i wpisuje jego kafelki 7×7 od `hl`.
///
/// # Źródło asm
/// `home/pokemon.asm` → `LoadFrontSpriteByMonIndex` (`IndexToPokedex`, `LoadMonFrontSprite` do `vFrontPic`,
/// `hStartTileID = 0`, `CopyUncompressedPicToHL`, `wSpriteFlipped = 0`).
///
/// # Uproszczenia
/// „Rhydon trap” dla niepoprawnego numeru Pokédexu i `wPokedexNum` nie są modelowane (port pokazuje tylko gatunki
/// z `TitleMons` i NIDORINO z przemowy Oaka); numer banku ROM pominięty.
pub async fn load_front_sprite_by_mon_index(gb: &mut Gb, hl: u16) {
    load_mon_front_sprite(gb, V_CHARS2).await; // vFrontPic = vChars2
    gb.hram.start_tile_id = 0;
    copy_uncompressed_pic_to_hl(gb, hl, 0);
    gb.wram.sprite_flipped = 0;
}

/// Krzyk gatunku `species` i czekanie na koniec dźwięku.
///
/// # Źródło asm
/// `home/pokemon.asm` → `PlayCry` (`GetCryData`, `PlaySound`, `jp WaitForSoundToFinish`; `home/delay.asm` →
/// `WaitForSoundToFinish`: pętla bez `DelayFrame`, dopóki grają kanały 5, 6 i 8).
///
/// # Zgodność ze sprzętem
/// Czekanie trwa tyle klatek, ile krzyk na sprzęcie (przerwania `VBlank` w pętli `.waitLoop`).
///
/// # Uproszczenia
/// Dźwięku nie ma; długość krzyku pochodzi z tabeli zmierzonej w emulatorze (D49), dla gatunku spoza niej — z tabeli
/// pomiaru krzyków przeciwnika w walce (D66).
pub async fn play_cry(gb: &mut Gb, species: u8) {
    if gb.r8(crate::ram::W_IS_IN_BATTLE) != 0 {
        play_cry_audio2(gb, species).await;
        return;
    }
    let (name, table) = cry_outside_battle(gb, species);
    play_cry_from(gb, &name, table).await;
}

/// Krzyk gatunku `species` poza walką bez czekania na jego koniec (najpierw czeka na koniec bieżącego efektu) — na
/// koniec krzyku czeka [`crate::home::audio::wait_for_sound_to_finish_oracle`] (ETAP R38).
///
/// # Źródło asm
/// `engine/pokemon/bills_pc.asm` → `BillsPCDeposit`, `BillsPCWithdraw` (`GetCryData`, `PlaySoundWaitForCurrent`).
pub async fn start_cry(gb: &mut Gb, species: u8) {
    crate::home::audio::wait_for_sound_to_finish(gb).await;
    let (name, table) = cry_outside_battle(gb, species);
    let frames = table.iter().find(|(n, _)| *n == name).map_or(0, |(_, f)| *f);
    gb.sound_end = gb.frame.saturating_add(u64::from(frames));
}

/// [`play_cry`] poza walką, a w testach z wyrocznią `# pc` — tyle klatek, ile trwała pętla `WaitForSoundToFinish`
/// w emulatorze (ETAP R44: krzyk ARTICUNO przy lornetce; tabela D66 pochodzi z walki, gdzie faza klatki jest inna).
///
/// # Źródło asm
/// `home/pokemon.asm` → `PlayCry` (`PlaySound`, `jp WaitForSoundToFinish`).
pub async fn play_cry_oracle(gb: &mut Gb, species: u8) {
    if gb.r8(crate::ram::W_IS_IN_BATTLE) != 0 || gb.vblank_labels.is_none() {
        play_cry(gb, species).await;
        return;
    }
    // VBlank bywa już w `PlaySound` (silnik dźwięku przed pętlą czekania).
    if crate::home::update_sprites::oracle(gb)
        .is_some_and(|(label, ..)| label.starts_with("Audio1_PlaySound"))
    {
        vblank_interrupt(gb).await;
    }
    crate::home::audio::wait_for_sound_to_finish_oracle(gb).await;
}

/// Nazwa gatunku i tabela długości krzyku poza walką.
fn cry_outside_battle(gb: &Gb, species: u8) -> (String, &'static [(&'static str, u8)]) {
    let name = if species == gb.data.oak_speech.nidorina {
        "NIDORINA".to_owned() // `sound_cry_nidorina` w przemowie Oaka
    } else {
        gb.data
            .intro
            .mon_pic(species)
            .map_or_else(String::new, |p| p.name.clone())
    };
    // ETAP R16: gatunek spoza tabeli ekranu tytułowego (np. krzyki w ewolucji) — tabela pomiaru 151 gatunków (D66).
    let table = if CRY_FRAMES.iter().any(|(n, _)| *n == name) {
        CRY_FRAMES
    } else {
        crate::home::pomiary::ENEMY_CRY_FRAMES
    };
    (name, table)
}

/// Krzyk gatunku `species` w walce: długość z tabeli pomiaru (D66) — `send_out` = krzyk Pokémona gracza po „Go!”
/// (`SendOutMon`), inaczej krzyk przeciwnika (`PrintBeginningBattleText`).
///
/// # Źródło asm
/// `home/pokemon.asm` → `PlayCry`.
///
/// # Uproszczenia
/// Jak [`play_cry`].
pub async fn play_cry_in_battle(gb: &mut Gb, species: u8, send_out: bool) {
    if gb.r8(crate::ram::W_IS_IN_BATTLE) != 0 {
        play_cry_audio2(gb, species).await;
        return;
    }
    let name = gb
        .data
        .intro
        .mon_pic(species)
        .map_or_else(String::new, |p| p.name.clone());
    let table = if send_out {
        crate::home::pomiary::SEND_OUT_CRY_FRAMES
    } else {
        crate::home::pomiary::ENEMY_CRY_FRAMES
    };
    play_cry_from(gb, &name, table).await;
}

/// `PlayCry` w walce przez silnik czasu `Audio2` (ETAP R17): `GetCryData`, `PlaySound`, `WaitForSoundToFinish`.
///
/// # Źródło asm
/// `home/pokemon.asm` → `PlayCry`, `GetCryData`.
///
/// # Zgodność ze sprzętem
/// Krzyk zmienia części ułamkowe liczników nut kanałów 5 i 6 — od nich zależy długość kolejnych dźwięków (np. ruchów).
async fn play_cry_audio2(gb: &mut Gb, species: u8) {
    let id = crate::audio::engine_2::get_cry_data(gb, species);
    crate::home::audio::play_sound_id(gb, id);
    crate::home::audio::wait_for_sound_to_finish(gb).await;
}

/// Czekanie na koniec krzyku `name` według tabeli `table` (0 dla gatunku spoza tabeli).
async fn play_cry_from(gb: &mut Gb, name: &str, table: &[(&str, u8)]) {
    // `WaitForSoundToFinish` wraca od razu przy włączonym alarmie niskiego HP (bit 7 `wLowHealthAlarm`, ETAP R10).
    if gb.r8(crate::ram::W_LOW_HEALTH_ALARM) & 0x80 != 0 {
        return;
    }
    let frames = table.iter().find(|(n, _)| *n == name).map_or(0, |(_, f)| *f);
    for _ in 0..frames {
        vblank_interrupt(gb).await;
    }
}

/// Numer Pokédexu gatunku `species` (numer wewnętrzny); 0 dla nieznanego.
///
/// # Źródło asm
/// `engine/menus/pokedex.asm` → `IndexToPokedex` (`PokedexOrder`).
#[must_use]
pub fn index_to_pokedex(gb: &Gb, species: u8) -> u8 {
    gb.data
        .pokemon
        .dex_order
        .get(usize::from(species.wrapping_sub(1)))
        .copied()
        .unwrap_or(0)
}

/// Numer wewnętrzny gatunku o nazwie `name` (pozycja w `MonsterNames` od 1); 0, gdy brak (ETAP R44).
#[must_use]
pub fn species_by_name(gb: &Gb, name: &str) -> u8 {
    gb.data
        .pokemon
        .names
        .iter()
        .position(|n| n == name)
        .and_then(|i| u8::try_from(i + 1).ok())
        .unwrap_or(0)
}

/// Nagłówek gatunku `wCurSpecies` (statystyki bazowe) do `wMonHeader`; bajt 0 = numer wewnętrzny.
///
/// # Źródło asm
/// `home/pokemon.asm` → `GetMonHeader` (`IndexToPokedex`, `BaseStats` + (numer − 1) × `BASE_DATA_SIZE`, kopia,
/// `wMonHIndex = wCurSpecies`).
///
/// # Uproszczenia
/// Skamieliny i duch (gatunki specjalne) — etapy walk; statystyki Mew (`MewBaseStats`) są w danych na miejscu 151; wskaźniki obrazków (`wMonHFrontSprite/BackSprite` —
/// adresy w ROM-ie) zostają zerami.
pub fn get_mon_header(gb: &mut Gb) {
    let species = gb.wram.cur_species;
    let dex = index_to_pokedex(gb, species);
    let Some(base) = gb
        .data
        .pokemon
        .base_stats
        .get(usize::from(dex.wrapping_sub(1)))
        .copied()
    else {
        return;
    };
    let mut header = [0_u8; 28];
    header[0] = species;
    header[1..6].copy_from_slice(&base.stats);
    header[6..8].copy_from_slice(&base.types);
    header[8] = base.catch_rate;
    header[9] = base.base_exp;
    header[10] = base.sprite_dim;
    header[15..19].copy_from_slice(&base.moves);
    header[19] = base.growth_rate;
    header[20..27].copy_from_slice(&base.tmhm); // wMonHLearnset (ETAP R36)
    gb.wram.mon_header = header;
}

/// Menu drużyny od nowa (ekran czyszczony, grafiki ikon wczytywane); `true` = wybrany Pokémon (`wWhichPokemon`,
/// `wCurPartySpecies`, `wBattleMonSpecies2`), `false` = B.
///
/// # Źródło asm
/// `home/pokemon.asm` → `DisplayPartyMenu` (`GBPalWhiteOutWithDelay3`, `ClearSprites`, `PartyMenuInit`,
/// `DrawPartyMenu`, `HandlePartyMenuInput`; animacje kafelków `hTileAnimations` wyłączone do końca wyboru).
///
/// # Errors
/// Soft reset w tekście i menu.
pub async fn display_party_menu(gb: &mut Gb) -> GameResult<bool> {
    let saved = gb.hram.tile_animations;
    gb.hram.tile_animations = 0;
    crate::home::palettes::gb_pal_white_out_with_delay3(gb).await;
    crate::home::clear_sprites::clear_sprites(gb);
    party_menu_init(gb).await;
    crate::engine::menus::party_menu::draw_party_menu_(gb).await?;
    handle_party_menu_input(gb, saved).await
}

/// Powrót do menu drużyny bez czyszczenia ekranu (rysowanie wpisów i komunikatu od nowa).
///
/// # Źródło asm
/// `home/pokemon.asm` → `GoBackToPartyMenu` (`PartyMenuInit`, `RedrawPartyMenu`, `HandlePartyMenuInput`).
///
/// # Errors
/// Soft reset w tekście i menu.
pub async fn go_back_to_party_menu(gb: &mut Gb) -> GameResult<bool> {
    let saved = gb.hram.tile_animations;
    gb.hram.tile_animations = 0;
    party_menu_init(gb).await;
    crate::engine::menus::party_menu::redraw_party_menu_(gb).await?;
    handle_party_menu_input(gb, saved).await
}

/// Kafelki paska HP i statusów, tekst bez opóźnienia i kursor menu drużyny (od zapamiętanej pozycji; przy
/// `wForcePlayerToChooseMon` tylko A).
///
/// # Źródło asm
/// `home/pokemon.asm` → `PartyMenuInit` (`LoadHpBarAndStatusTilePatterns`, `BIT_NO_TEXT_DELAY`,
/// `wMonDataLocation = 0`, `wMenuWatchMovingOutOfBounds = 0`, `wTopMenuItemY/X = 1/0`,
/// `wPartyAndBillsPCSavedMenuItem`, `.storeMaxMenuItemID`, `.next`).
async fn party_menu_init(gb: &mut Gb) {
    crate::home::load_font::load_hp_bar_and_status_tile_patterns(gb).await;
    gb.wram.status_flags5 |= 1 << crate::hw::BIT_NO_TEXT_DELAY;
    gb.wram.mon_data_location = 0;
    gb.wram.menu_watch_moving_out_of_bounds = 0;
    gb.wram.top_menu_item_y = 1;
    gb.wram.top_menu_item_x = 0;
    let saved = gb.wram.party_and_bills_pc_saved_menu_item[0];
    gb.wram.current_menu_item = saved;
    gb.wram.max_menu_item = gb.wram.party_count.saturating_sub(1);
    let force = crate::ram::W_FORCE_PLAYER_TO_CHOOSE_MON;
    gb.wram.menu_watched_keys = if gb.r8(force) == 0 {
        crate::hw::PAD_A | crate::hw::PAD_B
    } else {
        gb.w8(force, 0);
        crate::hw::PAD_A
    };
    gb.wram.last_menu_item = saved;
}

/// Wybór w menu drużyny z animacją ikony; `true` = wybrany Pokémon, `false` = B albo pusta drużyna. Przy wybranym
/// Pokémonie do zamiany (`wMenuItemToSwap` ≠ 0) A zamienia go z Pokémonem pod kursorem, B anuluje zamianę — w obu
/// przypadkach wybór trwa dalej.
///
/// # Źródło asm
/// `home/pokemon.asm` → `HandlePartyMenuInput` (`wMenuWrappingEnabled = 1`, `wPartyMenuAnimMonEnabled = $40`,
/// `HandleMenuInput_`, `PlaceUnfilledArrowMenuCursor`, `wPartyAndBillsPCSavedMenuItem`, `.noPokemonChosen`,
/// `.swappingPokemon`, `.cancelSwap`, `.handleSwap`).
///
/// # Errors
/// Soft reset w menu.
async fn handle_party_menu_input(gb: &mut Gb, tile_animations: u8) -> GameResult<bool> {
    let keys = loop {
        gb.wram.menu_wrapping_enabled = 1;
        gb.wram.party_menu_anim_mon_enabled = 0x40;
        let keys = crate::home::window::handle_menu_input_(gb).await?;
        crate::home::window::place_unfilled_arrow_menu_cursor(gb);
        gb.wram.party_menu_anim_mon_enabled = 0;
        gb.wram.party_and_bills_pc_saved_menu_item[0] = gb.wram.current_menu_item;
        gb.wram.status_flags5 &= !(1 << crate::hw::BIT_NO_TEXT_DELAY);
        if gb.r8(crate::ram::W_MENU_ITEM_TO_SWAP) == 0 {
            break keys;
        }
        if keys & crate::hw::PAD_B != 0 {
            // .cancelSwap
            crate::engine::menus::start_sub_menus::erase_party_menu_cursors(gb);
            gb.w8(crate::ram::W_MENU_ITEM_TO_SWAP, 0);
            gb.w8(crate::ram::W_PARTY_MENU_TYPE_OR_MESSAGE_ID, 0);
            crate::engine::menus::party_menu::redraw_party_menu_(gb).await?;
        } else {
            // .handleSwap
            gb.wram.which_pokemon = gb.wram.current_menu_item;
            crate::engine::menus::start_sub_menus::switch_party_mon(gb).await?;
        }
    };
    gb.hram.tile_animations = tile_animations;
    if keys & crate::hw::PAD_B != 0 || gb.wram.party_count == 0 {
        return Ok(false);
    }
    let which = gb.wram.current_menu_item;
    gb.wram.which_pokemon = which;
    let species = gb.r8(crate::ram::W_PARTY_SPECIES.wrapping_add(u16::from(which)));
    gb.wram.cur_party_species = species;
    gb.w8(crate::ram::W_BATTLE_MON_SPECIES2, species);
    Ok(true)
}
