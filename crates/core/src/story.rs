//! Kolejka „Następne kroki gry” (ETAP R32, #11 + #17 + #20 z `docs/DECYZJE-MENU.md`): etapy intro i kroki fabuły
//! do Hall of Fame. Narzędzie hosta, nie z ROM-u.
//!
//! Tabela [`STORY_STEPS`] podaje nazwy z pokered (flagi `EVENT_*`, obiekty `TOGGLE_*`, przedmioty, zmienne
//! `w…CurScript`, mapy); `rustred_asm::story::resolve_story` sprawdza je z danymi pokered i daje [`StoryStep`]
//! w [`crate::data::GameData::story`]. Klik kroku `n` ustawia „stan po” wszystkich kroków przed nim
//! ([`apply_story_state`]) i stawia gracza na miejscu kroku ([`story_step`]).

use crate::engine::items::inventory::{Inventory, add_item_to_inventory};
use crate::home::pokemon::{get_mon_header, index_to_pokedex};
use crate::hw::{
    NAME_LENGTH, PLAYER_DIR_DOWN, PLAYER_DIR_LEFT, PLAYER_DIR_RIGHT, PLAYER_DIR_UP, SPRITE_FACING_DOWN,
    SPRITE_FACING_LEFT, SPRITE_FACING_RIGHT, SPRITE_FACING_UP, sprite1,
};
use crate::mem::Gb;
use crate::tools::{locations, outdoor_start, place_player, place_player_on_warp};

/// Etap intro, od którego gra zaczyna się od nowa (PyRed „Pomiń do”, `intro.py` `STAGES`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntroStage {
    /// Ekran tytułowy (bez intro z Gengarem i Nidorino).
    Title,
    /// Menu główne (NEW GAME / OPTION).
    Menu,
    /// Przemowa Oaka od początku.
    Oak,
    /// Wybór imienia gracza.
    PlayerName,
    /// Wybór imienia rywala.
    RivalName,
}

/// Gra od włączenia konsoli, ale od etapu intro `stage`: `Init` bez filmu intro, potem ekran tytułowy, menu
/// główne albo przemowa Oaka (od początku, od imienia gracza albo rywala) — dalej jak zwykle.
///
/// # Źródło asm
/// `home/init.asm` → `Init` (bez `PlayIntro`), `engine/movie/title.asm` → `PrepareTitleScreen`,
/// `engine/menus/main_menu.asm` → `MainMenu` (`InitOptions`, czcionki) i `StartNewGame`.
///
/// # Uproszczenia
/// Narzędzie hosta (PyRed „Pomiń do”): pominięte ekrany nie są pokazywane; od przemowy Oaka opcje są jak po
/// `InitOptions` w menu głównym.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn start_at_intro_stage(gb: &mut Gb, stage: IntroStage) -> crate::exec::GameResult {
    use crate::engine::movie::title::{prepare_title_screen_names, title_screen_and_main_menu};
    crate::home::init::init_until_intro(gb).await;
    crate::home::init::init_after_intro(gb);
    prepare_title_screen_names(gb);
    match stage {
        IntroStage::Title => title_screen_and_main_menu(gb, false).await,
        IntroStage::Menu => title_screen_and_main_menu(gb, true).await,
        IntroStage::Oak | IntroStage::PlayerName | IntroStage::RivalName => {
            crate::engine::menus::main_menu::init_options(gb);
            crate::home::fade::load_gb_pal(gb);
            crate::home::load_font::load_font_tile_patterns(gb).await;
            crate::engine::menus::main_menu::start_new_game_from(gb, stage).await
        }
    }
}

/// Miejsce kroku.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepTarget {
    /// Gra od nowa od etapu intro.
    Intro(IntroStage),
    /// Pole (`x`, `y`) mapy i kierunek gracza (`PLAYER_DIR_*`).
    At(&'static str, u8, u8, u8),
    /// Warp (od 0) mapy, jak wejście przez drzwi; `wLastMap` z listy LOKACJI.
    Warp(&'static str, usize),
    /// Mapa jak w LOKACJACH: punkt lądowania lotu / pierwszy warp (zewnętrzne) albo warp wejściowy (budynki).
    Map(&'static str),
}

/// Krok w postaci nazw z pokered (tabela [`STORY_STEPS`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepDef {
    /// Stały klucz kroku (zapis „Wykonane” w ustawieniach launchera; nazwy wyświetlane są w `teksty.rs`).
    pub key: &'static str,
    /// Czy gra ma już całą logikę kroku (inaczej launcher pokazuje „jeszcze nie działa”).
    pub works: bool,
    /// Miejsce kroku.
    pub target: StepTarget,
    /// Flagi `EVENT_*` ustawiane, gdy krok jest za graczem.
    pub events: &'static [&'static str],
    /// Flagi `EVENT_*` zerowane, gdy krok jest za graczem.
    pub events_off: &'static [&'static str],
    /// Obiekty `TOGGLE_*` ukryte po kroku.
    pub hide: &'static [&'static str],
    /// Obiekty `TOGGLE_*` pokazane po kroku.
    pub show: &'static [&'static str],
    /// Zmienne skryptów map (`w…CurScript`) po kroku.
    pub scripts: &'static [(&'static str, u8)],
    /// Odznaka (bit `wObtainedBadges`) zdobyta w kroku.
    pub badge: Option<u8>,
    /// Przedmioty (`ITEM` z `item_constants.asm`) dodane do torby po kroku.
    pub give: &'static [&'static str],
    /// Przedmioty zabrane z torby po kroku.
    pub take: &'static [&'static str],
    /// Startery gracza i rywala (`wPlayerStarter`, `wRivalStarter`); przy pustej drużynie gracz dostaje swojego
    /// na poziomie 5.
    pub starters: Option<(&'static str, &'static str)>,
}

impl StepDef {
    /// Krok bez zmian stanu (szablon tabeli).
    const fn new(key: &'static str, works: bool, target: StepTarget) -> Self {
        Self {
            key,
            works,
            target,
            events: &[],
            events_off: &[],
            hide: &[],
            show: &[],
            scripts: &[],
            badge: None,
            give: &[],
            take: &[],
            starters: None,
        }
    }

    /// Krok, po którym ustawione są flagi `events`.
    const fn ev(key: &'static str, works: bool, target: StepTarget, events: &'static [&'static str]) -> Self {
        let mut s = Self::new(key, works, target);
        s.events = events;
        s
    }

    /// Walka z liderem sali: flaga i odznaka `badge`.
    const fn gym(key: &'static str, map: &'static str, events: &'static [&'static str], badge: u8) -> Self {
        let mut s = Self::ev(key, false, StepTarget::Map(map), events);
        s.badge = Some(badge);
        s
    }
}

/// Krok po sprawdzeniu z danymi pokered (numery flag, obiektów i przedmiotów).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoryStep {
    /// Stały klucz kroku.
    pub key: &'static str,
    /// Czy gra ma już całą logikę kroku.
    pub works: bool,
    /// Miejsce kroku.
    pub target: StepTarget,
    /// Numery flag `EVENT_*` ustawianych po kroku.
    pub events: Vec<u16>,
    /// Numery flag `EVENT_*` zerowanych po kroku.
    pub events_off: Vec<u16>,
    /// Numery obiektów `TOGGLE_*` ukrytych po kroku.
    pub hide: Vec<u8>,
    /// Numery obiektów `TOGGLE_*` pokazanych po kroku.
    pub show: Vec<u8>,
    /// Zmienne skryptów map po kroku (etykieta z [`Gb::address_of`], wartość).
    pub scripts: Vec<(&'static str, u8)>,
    /// Bit odznaki.
    pub badge: Option<u8>,
    /// Przedmioty dodane do torby.
    pub give: Vec<u8>,
    /// Przedmioty zabrane z torby.
    pub take: Vec<u8>,
    /// Gatunki starterów gracza i rywala.
    pub starters: Option<(u8, u8)>,
}

/// Skrót: pole mapy z kierunkiem.
const fn at(map: &'static str, x: u8, y: u8, dir: u8) -> StepTarget {
    StepTarget::At(map, x, y, dir)
}

/// Skrót: mapa jak w LOKACJACH.
const fn map(label: &'static str) -> StepTarget {
    StepTarget::Map(label)
}

/// Pełna lista kroków (zatwierdzona przez właściciela 2026-12-15, D96): etapy intro, potem fabuła do Hall of Fame.
/// „Stan po” mają dokładnie tylko kroki z logiką w grze; pozostałe ustawiają flagę ukończenia i odznakę.
pub const STORY_STEPS: &[StepDef] = &[
    StepDef::new("tytul", true, StepTarget::Intro(IntroStage::Title)),
    StepDef::new("menu", true, StepTarget::Intro(IntroStage::Menu)),
    StepDef::new("oak", true, StepTarget::Intro(IntroStage::Oak)),
    StepDef::new("imie", true, StepTarget::Intro(IntroStage::PlayerName)),
    StepDef::new("rywal", true, StepTarget::Intro(IntroStage::RivalName)),
    StepDef {
        scripts: &[("wRedsHouse2FCurScript", 1)],
        ..StepDef::new("pokoj_reda", true, at("RedsHouse2F", 3, 6, PLAYER_DIR_UP))
    },
    StepDef::new("wyjdz_z_domu", true, StepTarget::Warp("RedsHouse1F", 2)),
    // `PalletTownDefaultScript` przy `wYCoord` = 1; po kroku: Oak w laboratorium i jego przemowa (skrypty 0–5).
    StepDef {
        events: &[
            "EVENT_OAK_APPEARED_IN_PALLET",
            "EVENT_FOLLOWED_OAK_INTO_LAB",
            "EVENT_FOLLOWED_OAK_INTO_LAB_2",
            "EVENT_OAK_ASKED_TO_CHOOSE_MON",
        ],
        hide: &["TOGGLE_PALLET_TOWN_OAK", "TOGGLE_OAKS_LAB_OAK_2"],
        show: &["TOGGLE_OAKS_LAB_OAK_1"],
        scripts: &[("wPalletTownCurScript", 5), ("wOaksLabCurScript", 6)],
        ..StepDef::new("oak_w_trawie", true, at("PalletTown", 10, 2, PLAYER_DIR_UP))
    },
    // Poké Ball Charmandera (6, 3); po kroku rywal ma Squirtle'a i czeka na gracza w wierszu 6 (skrypt 10).
    StepDef {
        events: &["EVENT_GOT_STARTER"],
        hide: &["TOGGLE_STARTER_BALL_1", "TOGGLE_STARTER_BALL_2"],
        scripts: &[("wOaksLabCurScript", 10)],
        starters: Some(("CHARMANDER", "SQUIRTLE")),
        ..StepDef::new("starter", true, at("OaksLab", 6, 4, PLAYER_DIR_UP))
    },
    StepDef {
        events: &["EVENT_BATTLED_RIVAL_IN_OAKS_LAB"],
        hide: &["TOGGLE_OAKS_LAB_RIVAL"],
        scripts: &[("wOaksLabCurScript", 18)],
        ..StepDef::new("rywal_w_laboratorium", true, at("OaksLab", 5, 5, PLAYER_DIR_DOWN))
    },
    StepDef::new("route1", true, at("Route1", 10, 32, PLAYER_DIR_UP)),
    StepDef {
        events: &["EVENT_GOT_OAKS_PARCEL"],
        scripts: &[("wViridianMartCurScript", 2)],
        give: &["OAKS_PARCEL"],
        ..StepDef::new("paczka", true, StepTarget::Warp("ViridianMart", 0))
    },
    // Oddanie paczki: dalej skrypt 15 (rywal przychodzi do Oaka) zaczyna wręczenie Pokédexu.
    StepDef {
        events: &["EVENT_OAK_GOT_PARCEL"],
        take: &["OAKS_PARCEL"],
        scripts: &[("wOaksLabCurScript", 15)],
        ..StepDef::new("paczka_dla_oaka", true, at("OaksLab", 5, 3, PLAYER_DIR_UP))
    },
    // `OaksLabOakGivesPokedexScript` i `OaksLabRivalLeavesWithPokedexScript`.
    StepDef {
        events: &[
            "EVENT_GOT_POKEDEX",
            "EVENT_1ST_ROUTE22_RIVAL_BATTLE",
            "EVENT_ROUTE22_RIVAL_WANTS_BATTLE",
        ],
        events_off: &["EVENT_2ND_ROUTE22_RIVAL_BATTLE"],
        hide: &[
            "TOGGLE_POKEDEX_1",
            "TOGGLE_POKEDEX_2",
            "TOGGLE_LYING_OLD_MAN",
            "TOGGLE_OAKS_LAB_RIVAL",
        ],
        show: &["TOGGLE_OLD_MAN", "TOGGLE_ROUTE_22_RIVAL_1"],
        scripts: &[("wOaksLabCurScript", 18), ("wPalletTownCurScript", 5)],
        ..StepDef::new("pokedex", true, at("OaksLab", 5, 3, PLAYER_DIR_UP))
    },
    StepDef {
        events: &["EVENT_GOT_TOWN_MAP", "EVENT_ENTERED_BLUES_HOUSE"],
        hide: &["TOGGLE_TOWN_MAP"],
        give: &["TOWN_MAP"],
        ..StepDef::new("mapa_od_daisy", false, StepTarget::Warp("BluesHouse", 0))
    },
    StepDef {
        events: &["EVENT_BEAT_ROUTE22_RIVAL_1ST_BATTLE"],
        events_off: &["EVENT_ROUTE22_RIVAL_WANTS_BATTLE"],
        hide: &["TOGGLE_ROUTE_22_RIVAL_1"],
        ..StepDef::new("route22_rywal", false, map("Route22"))
    },
    StepDef::new("las", true, map("Route2")),
    StepDef::new("pewter", true, map("ViridianForest")),
    StepDef::gym("brock", "PewterGym", &["EVENT_BEAT_BROCK"], 0),
    StepDef::new("mt_moon", true, map("Route3")),
    StepDef::ev(
        "skamielina",
        false,
        map("MtMoonB2F"),
        &["EVENT_BEAT_MT_MOON_EXIT_SUPER_NERD", "EVENT_GOT_DOME_FOSSIL"],
    ),
    StepDef::new("cerulean", true, map("Route4")),
    StepDef::ev(
        "rywal_cerulean",
        false,
        map("CeruleanCity"),
        &["EVENT_BEAT_CERULEAN_RIVAL"],
    ),
    StepDef::gym("misty", "CeruleanGym", &["EVENT_BEAT_MISTY"], 1),
    StepDef::ev(
        "nugget_bridge",
        false,
        map("Route24"),
        &["EVENT_BEAT_ROUTE24_ROCKET"],
    ),
    StepDef::ev("bill", false, map("BillsHouse"), &["EVENT_GOT_SS_TICKET"]),
    StepDef::ev(
        "zlodziej",
        false,
        map("CeruleanTrashedHouse"),
        &["EVENT_BEAT_CERULEAN_ROCKET_THIEF"],
    ),
    StepDef::new("vermilion", true, map("Route6")),
    StepDef::ev("ss_anne", false, map("VermilionDock"), &["EVENT_GOT_HM01"]),
    StepDef::gym("surge", "VermilionGym", &["EVENT_BEAT_LT_SURGE"], 2),
    StepDef::new("rock_tunnel", true, map("Route9")),
    StepDef::new("lavender", true, map("Route10")),
    StepDef::new("celadon", true, map("Route7")),
    StepDef::gym("erika", "CeladonGym", &["EVENT_BEAT_ERIKA"], 3),
    StepDef::ev(
        "rocket_hideout",
        false,
        map("GameCorner"),
        &["EVENT_BEAT_ROCKET_HIDEOUT_GIOVANNI"],
    ),
    StepDef::ev(
        "rywal_wieza",
        false,
        map("PokemonTower2F"),
        &["EVENT_BEAT_POKEMON_TOWER_RIVAL"],
    ),
    StepDef::ev(
        "marowak",
        false,
        map("PokemonTower6F"),
        &["EVENT_BEAT_GHOST_MAROWAK"],
    ),
    StepDef::ev("fuji", false, map("PokemonTower7F"), &["EVENT_RESCUED_MR_FUJI"]),
    StepDef::ev("flet", false, map("MrFujisHouse"), &["EVENT_GOT_POKE_FLUTE"]),
    StepDef::ev("snorlax", false, map("Route12"), &["EVENT_BEAT_ROUTE12_SNORLAX"]),
    StepDef::new("fuchsia", true, map("Route15")),
    StepDef::gym("koga", "FuchsiaGym", &["EVENT_BEAT_KOGA"], 4),
    StepDef::ev("safari", false, map("SafariZoneGate"), &["EVENT_GOT_HM03"]),
    StepDef::ev("zeby", false, map("WardensHouse"), &["EVENT_GOT_HM04"]),
    StepDef::new("napoj", false, map("Route7Gate")),
    StepDef::ev(
        "rywal_silph",
        false,
        map("SilphCo7F"),
        &["EVENT_BEAT_SILPH_CO_RIVAL"],
    ),
    StepDef::ev(
        "silph_giovanni",
        false,
        map("SilphCo11F"),
        &["EVENT_BEAT_SILPH_CO_GIOVANNI"],
    ),
    StepDef::gym("sabrina", "SaffronGym", &["EVENT_BEAT_SABRINA"], 5),
    StepDef::new("cinnabar", true, map("Route21")),
    StepDef::new("rezydencja", false, map("PokemonMansion1F")),
    StepDef::gym("blaine", "CinnabarGym", &["EVENT_BEAT_BLAINE"], 6),
    StepDef::gym(
        "giovanni",
        "ViridianGym",
        &["EVENT_BEAT_VIRIDIAN_GYM_GIOVANNI"],
        7,
    ),
    StepDef::ev(
        "route22_rywal2",
        false,
        map("Route22"),
        &["EVENT_BEAT_ROUTE22_RIVAL_2ND_BATTLE"],
    ),
    StepDef::new("victory_road", true, map("Route23")),
    StepDef::new("indigo", true, map("IndigoPlateau")),
    StepDef::ev(
        "lorelei",
        false,
        map("LoreleisRoom"),
        &["EVENT_BEAT_LORELEIS_ROOM_TRAINER_0"],
    ),
    StepDef::ev(
        "bruno",
        false,
        map("BrunosRoom"),
        &["EVENT_BEAT_BRUNOS_ROOM_TRAINER_0"],
    ),
    StepDef::ev(
        "agatha",
        false,
        map("AgathasRoom"),
        &["EVENT_BEAT_AGATHAS_ROOM_TRAINER_0"],
    ),
    StepDef::ev(
        "lance",
        false,
        map("LancesRoom"),
        &["EVENT_BEAT_LANCES_ROOM_TRAINER_0"],
    ),
    StepDef::ev(
        "mistrz",
        false,
        map("ChampionsRoom"),
        &["EVENT_BEAT_CHAMPION_RIVAL"],
    ),
    StepDef::new("hall_of_fame", false, map("HallOfFame")),
];

/// Ustawia „stan po” kroku `step`: flagi `EVENT_*`, obiekty `TOGGLE_*`, zmienne skryptów map, odznakę, przedmioty
/// w torbie i startery (przy pustej drużynie — starter gracza na poziomie 5).
///
/// # Uproszczenia
/// Narzędzie hosta: zapis prosto do WRAM, bez skryptów, dźwięków i klatek.
pub fn apply_story_state(gb: &mut Gb, step: &StoryStep) {
    for &event in &step.events {
        gb.wram.set_event(event, true);
    }
    for &event in &step.events_off {
        gb.wram.set_event(event, false);
    }
    for (&index, hide) in step
        .hide
        .iter()
        .zip(std::iter::repeat(true))
        .chain(step.show.iter().zip(std::iter::repeat(false)))
    {
        if let Some(byte) = gb.wram.toggleable_object_flags.get_mut(usize::from(index >> 3)) {
            let mask = 1 << (index & 7);
            if hide {
                *byte |= mask;
            } else {
                *byte &= !mask;
            }
        }
    }
    for &(label, value) in &step.scripts {
        gb.write_symbol(label, value);
    }
    if let Some(bit) = step.badge {
        gb.wram.obtained_badges[0] |= 1 << (bit & 7);
    }
    for &item in &step.give {
        if !crate::home::map_objects::is_item_in_bag(gb, item) {
            gb.wram.cur_party_species = item; // wCurItem
            gb.wram.item_quantity = 1;
            add_item_to_inventory(gb, Inventory::Bag);
        }
    }
    for &item in &step.take {
        take_item(gb, item);
    }
    if let Some((player, rival)) = step.starters {
        gb.wram.player_starter = player;
        gb.wram.rival_starter = rival;
        if gb.wram.party_count == 0 {
            give_starter(gb, player, STARTER_LEVEL);
        }
    }
}

/// Poziom startera (`OaksLabSelectedPokeBallScript`: `ld a, 5` / `wCurEnemyLevel`).
const STARTER_LEVEL: u8 = 5;

/// Zabiera z torby całą pozycję przedmiotu `item` (lista par zakończona `$FF`).
fn take_item(gb: &mut Gb, item: u8) {
    let count = usize::from(gb.wram.num_bag_items);
    let list = &mut gb.wram.bag_items;
    let Some(pos) = (0..count).find(|&i| list.get(i * 2) == Some(&item)) else {
        return;
    };
    let end = (count * 2 + 1).min(list.len());
    if let Some(tail) = list.get_mut(pos * 2..end) {
        tail.rotate_left(2.min(tail.len()));
    }
    gb.wram.num_bag_items = gb.wram.num_bag_items.saturating_sub(1);
}

/// Daje graczowi Pokémona `species` na poziomie `level` jako pierwszego w drużynie (gdy drużyna jest pusta).
///
/// # Źródło asm
/// `engine/pokemon/add_mon.asm` → `_AddPartyMon` (te same pola struktury), bez `AskName` (imię = nazwa gatunku).
///
/// # Uproszczenia
/// Narzędzie hosta: DV trenera `$98/$88` zamiast losowych (jak „Dodaj” edytora save'ów, D95), bez przerwań `VBlank`.
fn give_starter(gb: &mut Gb, species: u8, level: u8) {
    use crate::engine::pokemon::add_mon::{calc_experience, calc_stat_value, write_moves};
    gb.wram.cur_species = species;
    get_mon_header(gb);
    let header = gb.wram.mon_header;
    let dvs = [0x98, 0x88];
    let mut mon = [0_u8; 44];
    mon[0] = species;
    let hp = calc_stat_value(&header, dvs, 1, level).to_be_bytes();
    mon[1..3].copy_from_slice(&hp);
    mon[5] = header[6];
    mon[6] = header[7];
    mon[7] = header[8];
    let mut moves = [0; 4];
    moves.copy_from_slice(header.get(15..19).unwrap_or(&[0; 4]));
    write_moves(gb, &mut moves, species, level);
    mon[8..12].copy_from_slice(&moves);
    mon[12..14].copy_from_slice(&gb.wram.player_id);
    let exp = calc_experience(gb, header[19], level).to_be_bytes();
    mon[14..17].copy_from_slice(&exp[1..4]);
    mon[27..29].copy_from_slice(&dvs);
    for (i, &id) in moves.iter().enumerate() {
        mon[29 + i] = id
            .checked_sub(1)
            .and_then(|m| gb.data.pokemon.moves.get(usize::from(m)))
            .map_or(0, |data| data[5]);
    }
    mon[33] = level;
    for stat in 1..=5_u8 {
        let value = calc_stat_value(&header, dvs, stat, level).to_be_bytes();
        let pos = 34 + usize::from(stat - 1) * 2;
        mon[pos..pos + 2].copy_from_slice(&value);
    }
    let names = usize::from(NAME_LENGTH);
    let nick = gb
        .data
        .pokemon
        .names
        .get(usize::from(species.saturating_sub(1)))
        .and_then(|n| gb.data.text.encode(&format!("{n}@")))
        .unwrap_or_default();
    let w = &mut gb.wram;
    w.party_count = 1;
    w.party_species[0] = species;
    w.party_species[1] = 0xFF;
    if let Some(dest) = w.party_mons.get_mut(..mon.len()) {
        dest.copy_from_slice(&mon);
    }
    let player = w.player_name;
    if let Some(dest) = w.party_mon_ot.get_mut(..names) {
        dest.copy_from_slice(player.get(..names).unwrap_or(&[0; 11]));
    }
    if let Some(dest) = w.party_mon_nicks.get_mut(..names) {
        for (slot, byte) in dest.iter_mut().zip(nick.iter().chain(std::iter::repeat(&0x50))) {
            *slot = *byte;
        }
    }
    let dex = index_to_pokedex(gb, species);
    if let Some(bit) = dex.checked_sub(1) {
        let (byte, mask) = (usize::from(bit / 8), 1 << (bit % 8));
        for flags in [&mut gb.wram.pokedex_owned, &mut gb.wram.pokedex_seen] {
            if let Some(b) = flags.get_mut(byte) {
                *b |= mask;
            }
        }
    }
}

/// Krok `index` w działającej grze (prośba hosta, gdy gracz stoi na mapie) albo na początku nowej gry: „stan po”
/// wszystkich wcześniejszych krokach fabuły i gracz na miejscu kroku. `true`, gdy gracz stoi na nowym miejscu
/// (pętla chodzenia wchodzi wtedy na mapę od `EnterMap`); kroki intro i błędy — `false` z komunikatem w konsoli.
///
/// # Uproszczenia
/// Narzędzie hosta (`docs/DECYZJE-MENU.md` #11, #17): bez ściemniania, jak teleport LOKACJI; flagi kroków po
/// `index` zostają.
pub fn story_step(gb: &mut Gb, index: usize) -> bool {
    let steps = gb.data.story.clone();
    let Some(step) = steps.get(index) else {
        return false;
    };
    for earlier in steps.get(..index).unwrap_or(&[]) {
        apply_story_state(gb, earlier);
    }
    let placed = match step.target {
        StepTarget::Intro(_) => return false,
        StepTarget::At(label, x, y, dir) => place_player(gb, label, x, y).map(|()| face(gb, dir)),
        StepTarget::Warp(label, warp) => {
            let last = entry_last_map(gb, label);
            place_player_on_warp(gb, label, warp, last)
        }
        StepTarget::Map(label) => place_on_map(gb, label),
    };
    match placed {
        Ok(()) => {
            gb.port.log(&format!("[KROK] {}. {}", index + 1, step.key));
            true
        }
        Err(error) => {
            gb.port
                .log(&format!("[KROK] {}. {}: {error}", index + 1, step.key));
            false
        }
    }
}

/// Gracz zwrócony w kierunku `dir` (`PLAYER_DIR_*`).
fn face(gb: &mut Gb, dir: u8) {
    let facing = match dir {
        PLAYER_DIR_UP => SPRITE_FACING_UP,
        PLAYER_DIR_LEFT => SPRITE_FACING_LEFT,
        PLAYER_DIR_RIGHT => SPRITE_FACING_RIGHT,
        _ => SPRITE_FACING_DOWN,
    };
    gb.wram.set_spr1(sprite1::FACING_DIRECTION, facing);
    let dir = if matches!(dir, PLAYER_DIR_UP | PLAYER_DIR_LEFT | PLAYER_DIR_RIGHT) {
        dir
    } else {
        PLAYER_DIR_DOWN
    };
    gb.wram.player_direction = dir;
    gb.wram.player_moving_direction = dir;
    gb.wram.player_last_stop_direction = dir;
}

/// `wLastMap` wejścia do budynku `label` z listy LOKACJI (mapa zewnętrzna, z której prowadzą drzwi).
fn entry_last_map(gb: &Gb, label: &str) -> Option<u8> {
    locations(&gb.data)
        .into_iter()
        .find(|l| l.label == label && l.warp.is_some())
        .and_then(|l| l.last_map)
}

/// Gracz na mapie `label` jak w LOKACJACH: budynek — warp wejściowy, mapa zewnętrzna — [`outdoor_start`].
fn place_on_map(gb: &mut Gb, label: &str) -> Result<(), crate::tools::PlaceError> {
    let entry = locations(&gb.data).into_iter().find(|l| l.label == label);
    if let Some(warp) = entry.as_ref().and_then(|l| l.warp) {
        let last = entry.and_then(|l| l.last_map);
        return place_player_on_warp(gb, label, warp, last);
    }
    let data = std::rc::Rc::clone(&gb.data);
    let (x, y) = data
        .map_by_label(label)
        .and_then(|m| outdoor_start(&data, m))
        .ok_or_else(|| crate::tools::PlaceError::UnknownMap(label.to_owned()))?;
    place_player(gb, label, x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn klucze_krokow_sa_unikalne_i_proste() {
        let mut klucze: Vec<&str> = STORY_STEPS.iter().map(|s| s.key).collect();
        assert!(klucze.iter().all(|k| {
            k.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        }));
        klucze.sort_unstable();
        klucze.dedup();
        assert_eq!(klucze.len(), STORY_STEPS.len());
        assert_eq!(STORY_STEPS.len(), 61);
    }

    #[test]
    fn najpierw_intro_potem_fabula() {
        let intro = STORY_STEPS
            .iter()
            .take_while(|s| matches!(s.target, StepTarget::Intro(_)))
            .count();
        assert_eq!(intro, 5);
        assert!(
            STORY_STEPS[5..]
                .iter()
                .all(|s| !matches!(s.target, StepTarget::Intro(_)))
        );
        let odznaki: Vec<u8> = STORY_STEPS.iter().filter_map(|s| s.badge).collect();
        assert_eq!(odznaki, (0..8).collect::<Vec<u8>>());
    }
}
