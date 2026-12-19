//! Dane gry potrzebne silnikowi, wczytane z pokered przez crate `rustred-asm`.
//!
//! Silnik nie czyta plików; dostaje gotowe struktury. Dzięki temu dane Nintendo nie są w programie, a testy
//! silnika mogą podać własne wartości.

/// Palety `FadePal1`…`FadePal8` z `home/fade.asm`: po trzy bajty (`rBGP`, `rOBP0`, `rOBP1`), w kolejności
/// z ROM-u (kolejne etykiety leżą jedna za drugą, procedury fade'ów chodzą po nich wskaźnikiem).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FadePalettes(pub [u8; 24]);

impl FadePalettes {
    /// Bajt pod przesunięciem `offset` od `FadePal1` (0 = `rBGP` z `FadePal1`); `None` poza tabelą.
    #[must_use]
    pub fn byte(&self, offset: usize) -> Option<u8> {
        self.0.get(offset).copied()
    }
}

/// Wartości rejestrów ustawiane przez `GBPalNormal` (`home/palettes.asm`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NormalPalette {
    /// `rBGP` (w pokered `%11100100`).
    pub bgp: u8,
    /// `rOBP0` (w pokered `%11010000`).
    pub obp0: u8,
}

/// Wszystkie dane gry używane przez silnik (ETAPY R2–R3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameData {
    /// `FadePal1`…`FadePal8`.
    pub fade_palettes: FadePalettes,
    /// `GBPalNormal`.
    pub normal_palette: NormalPalette,
    /// Mapy (indeks = kolejność wczytania; szukaj po [`GameData::map`]).
    pub maps: Vec<MapData>,
    /// Tilesety (indeks = numer tilesetu, `constants/tileset_constants.asm`).
    pub tilesets: Vec<TilesetData>,
    /// Tabele i grafika chodzenia po mapie (ETAP R3).
    pub overworld: OverworldData,
    /// Teksty, mapa znaków, czcionka i tabele tekstów spoza map (ETAP R5).
    pub text: TextData,
    /// Arkusze sprite'ów i zestawy sprite'ów map zewnętrznych (`InitMapSprites`, ETAP R5).
    pub sprites: SpriteData,
    /// Grafiki i tabele intro, ekranu tytułowego i obrazki Pokémonów z tytułu (ETAP R7a).
    pub intro: IntroData,
    /// Grafiki i tabele przemowy Oaka i ekranu wpisywania imienia (ETAP R7b).
    pub oak_speech: OakSpeechData,
    /// Dane gatunków i ruchów (ETAP R8b).
    pub pokemon: PokemonData,
    /// Dane walk: dzikie Pokémony, przejścia, grafiki HUD (ETAP R9a).
    pub battle: BattleData,
    /// Mapa regionu: grafika, RLE i położenie map (ETAP R28).
    pub town_map: TownMapData,
    /// Grafika karty trenera (ETAP R40).
    pub trainer_card: TrainerCardData,
    /// Kolejka „Następne kroki gry” (ETAP R32) po sprawdzeniu z danymi pokered.
    pub story: Vec<crate::story::StoryStep>,
    /// Walkthrough (ETAP R33) po sprawdzeniu z danymi pokered.
    pub walkthrough: Vec<crate::walkthrough::WalkStep>,
    /// Palety Super Game Boya dla opcji #25 „Jakość PAIN / BEST” (ETAP R34).
    pub sgb: SgbData,
    /// Rower, Surf, lot i wędki (ETAP R42).
    pub travel: TravelData,
    /// Wspólne zdarzenia map: wymiany z NPC, ukryte teksty, windy (ETAP R43).
    pub map_events: MapEventsData,
}

/// Palety Super Game Boya i stałe `SetPal_Overworld` (`engine/gfx/palettes.asm`) — opcja launchera #25 BEST
/// (ETAP R34). Port odtwarza DMG (`wOnSGB = 0`), więc gra tego nie czyta; host koloruje obraz.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SgbData {
    /// `SuperPalettes` (`data/sgb/sgb_palettes.asm`, wersja RED): po 4 kolory RGB 5-bitowe (0–31), indeks = `PAL_*`.
    pub palettes: Vec<[[u8; 3]; 4]>,
    /// `PAL_ROUTE`.
    pub pal_route: u8,
    /// `PAL_GRAYMON` (Pokémon Tower i pokój Agathy).
    pub pal_graymon: u8,
    /// `PAL_CAVE`.
    pub pal_cave: u8,
    /// Tileset `CEMETERY`.
    pub cemetery: u8,
    /// Tileset `CAVERN`.
    pub cavern: u8,
    /// `NUM_CITY_MAPS` — mapy o mniejszym numerze to miasta (paleta = numer + 1).
    pub num_city_maps: u8,
    /// `FIRST_INDOOR_MAP`.
    pub first_indoor_map: u8,
    /// `CERULEAN_CAVE_2F`.
    pub cerulean_cave_2f: u8,
    /// `CERULEAN_CAVE_1F`.
    pub cerulean_cave_1f: u8,
    /// `LORELEIS_ROOM`.
    pub loreleis_room: u8,
    /// `BRUNOS_ROOM`.
    pub brunos_room: u8,
}

/// Wpis mapy regionu: położenie (`dn y, x` — starszy półbajt y, młodszy x) i nazwa z `data/maps/names.asm`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TownMapEntry {
    /// Współrzędne kratki mapy regionu (`y << 4 | x`).
    pub coords: u8,
    /// Nazwa miejsca (bez `@`).
    pub name: String,
}

/// Mapa regionu (ETAP R28): `engine/items/town_map.asm` (`LoadTownMap`, `CompressedMap`, `MonNestIcon`),
/// `gfx/font.asm` (`WorldMapTileGraphics`), `data/maps/town_map_entries.asm`, `data/maps/names.asm`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TownMapData {
    /// `CompressedMap` (`gfx/town_map/town_map.rle`) z bajtem 0 na końcu: starszy półbajt = kafelek − $60,
    /// młodszy = długość serii.
    pub compressed_map: Vec<u8>,
    /// `WorldMapTileGraphics` (`gfx/town_map/town_map.png`) — kafelki do `vChars2` od $60.
    pub tiles: Vec<Tile>,
    /// `MonNestIcon` (`gfx/town_map/mon_nest_icon.png`, 1bpp powielone jak w `FarCopyDataDouble`) — 1 kafelek.
    pub nest_icon: Vec<Tile>,
    /// `TownMapCursor` (`gfx/town_map/town_map_cursor.png`, 1bpp powielone jak w `CopyVideoDataDouble`) — 4 kafelki
    /// (ETAP R40).
    pub cursor: Vec<Tile>,
    /// `TownMapOrder` (`data/maps/town_map_order.asm`): numery map pod kursorem przedmiotu TOWN MAP (ETAP R40).
    pub order: Vec<u8>,
    /// `ExternalMapEntries`: wpisy map przed `FIRST_INDOOR_MAP` (indeks = numer mapy).
    pub external: Vec<TownMapEntry>,
    /// `InternalMapEntries`: (pierwsza mapa za grupą `INDOORGROUP_*`, wpis) w kolejności tabeli.
    pub internal: Vec<(u8, TownMapEntry)>,
}

/// Grafika karty trenera (ETAP R40): `gfx/trainer_card.asm` i `engine/menus/draw_badges.asm`; kafelki z PNG
/// w kolejności `.2bpp` (`rgbgfx`: wiersz po wierszu).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TrainerCardData {
    /// `TrainerInfoTextBoxTileGraphics` (`trainer_info.png`): 8 kafelków ramek (do `vChars2` $77) i tło (kafelek 8,
    /// do `vChars1` $57).
    pub text_box: Vec<Tile>,
    /// `BlankLeaderNames` (`blank_leader_names.png`, 22 puste kafelki imion liderów) i zaraz za nimi w ROM-ie
    /// `CircleTile` (`circle_tile.png`) — razem $17 kafelków kopiowanych do `vChars2` $60 (kółko = $76).
    pub leader_names: Vec<Tile>,
    /// `BadgeNumbersTileGraphics` (`badge_numbers.png`): cyfry 1–8 odznak (do `vChars1` $58).
    pub badge_numbers: Vec<Tile>,
    /// `GymLeaderFaceAndBadgeTileGraphics` (`badges.png`): po 8 kafelków na lidera — twarz 2 × 2, odznaka 2 × 2.
    pub faces_and_badges: Vec<Tile>,
}

/// Wymiana z NPC (`npctrade` w `data/events/trades.asm`, ETAP R43).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NpcTrade {
    /// Gatunek oddawany przez gracza (numer wewnętrzny).
    pub give: u8,
    /// Gatunek otrzymywany.
    pub get: u8,
    /// `TRADE_DIALOGSET_*` (0–2): zestaw tekstów `TradeTextPointers1–3`.
    pub dialog_set: u8,
    /// Przezwisko otrzymanego Pokémona (`dname`, bez `@`).
    pub nickname: String,
}

/// Ławka z rozmową w Centrum (`bench_guy_text` w `data/events/bench_guys.asm`, ETAP R43).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BenchGuy {
    /// Mapa.
    pub map: u8,
    /// Kierunek gracza (`SPRITE_FACING_*`).
    pub facing: u8,
    /// Etykieta tekstu predef (`db_tx_pre`).
    pub text: String,
}

/// Winda (`<Mapa>Floors` i `<Mapa>WarpMaps` w `scripts/<Mapa>.asm`, ETAP R43).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Elevator {
    /// Etykieta mapy windy (np. `CeladonMartElevator`).
    pub map: String,
    /// Lista pięter dla `LoadItemList`: liczba, przedmioty `FLOOR_*`, `$FF`.
    pub floors: Vec<u8>,
    /// Cele pięter: (numer warpu, mapa).
    pub warp_maps: Vec<[u8; 2]>,
}

/// Źródło kafelka strzałki (`spinner` w `data/tilesets/spinner_tiles.asm`, ETAP R44).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpinnerSource {
    /// `SpinnerArrowAnimTiles` (`gfx/overworld/spinners.png`), kafelek o tym numerze.
    Anim(u8),
    /// Grafika tilesetu tabeli (`Facility_GFX` albo `Gym_GFX`), kafelek o tym numerze.
    Tileset(u8),
}

/// Wpis `spinner`: skąd kopiować jeden kafelek i dokąd (`vTileset` + `dest`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpinnerTile {
    /// Źródło.
    pub source: SpinnerSource,
    /// Kafelek celu w `vTileset`.
    pub dest: u8,
}

/// Pole strzałki (`map_coord_movement` w `<Mapa>ArrowTilePlayerMovement`, ETAP R44).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ArrowTile {
    /// Y w kratkach.
    pub y: u8,
    /// X w kratkach.
    pub x: u8,
    /// Lista RLE ruchu (`db PAD_*, liczba`): (przycisk, powtórzenia).
    pub moves: Vec<(u8, u8)>,
}

/// Wspólne zdarzenia map (ETAP R43): wymiany z NPC i ich animacja, ukryte teksty z tabelami, windy.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MapEventsData {
    /// `TradeMons` (numer = `TRADE_FOR_*`).
    pub trades: Vec<NpcTrade>,
    /// Teksty NPC wymiany `text_asm` + `ld a, TRADE_FOR_X` + `predef DoInGameTradeDialogue`: (etykieta, numer).
    pub trade_npcs: Vec<(String, u8)>,
    /// `TradingAnimationGraphics`: `gfx/trade/game_boy.png` (bez powtórzeń) i `link_cable.png` — do `vChars2`
    /// od kafelka $31.
    pub trading_gfx: Vec<Tile>,
    /// `TradingAnimationGraphics2`: `gfx/trade/cable_ball.png` — do `vSprites` od kafelka $7C.
    pub trading_gfx2: Vec<Tile>,
    /// `GameBoyTiles` (`gfx/trade/game_boy.tilemap`, 6 × 8).
    pub game_boy_tilemap: Vec<u8>,
    /// `LinkCableTiles` (`gfx/trade/link_cable.tilemap`, 12 × 3).
    pub link_cable_tilemap: Vec<u8>,
    /// `MapBadgeFlags` (`data/maps/badge_maps.asm`): (mapa sali, maska odznaki).
    pub map_badge_flags: Vec<[u8; 2]>,
    /// `BenchGuyTextPointers`.
    pub bench_guys: Vec<BenchGuy>,
    /// Windy z listami pięter.
    pub elevators: Vec<Elevator>,
    /// `FacilitySpinnerArrows` (8 wpisów: 4 kafelki animacji, 4 kafelki tilesetu; ETAP R44).
    pub facility_spinner_arrows: Vec<SpinnerTile>,
    /// `GymSpinnerArrows` (8 wpisów).
    pub gym_spinner_arrows: Vec<SpinnerTile>,
    /// `SpinnerArrowAnimTiles` (`gfx/overworld/spinners.png`, 4 kafelki).
    pub spinner_anim_tiles: Vec<Tile>,
    /// `SpinnerPlayerFacingDirections`: następny kierunek gracza dla `wSpritePlayerStateData1ImageIndex / 4`.
    pub spinner_facing: [u8; 4],
    /// Pola strzałek map (`<Mapa>ArrowTilePlayerMovement`): (etykieta mapy, pola).
    pub arrow_movements: Vec<(String, Vec<ArrowTile>)>,
}

/// Rower, Surf, lot i wędki (ETAP R42): grafiki gracza i ptaka, tabele kafelków wody, map z wymuszonym rowerem
/// lub Surfem, współrzędne animacji lotu i dane wędek.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TravelData {
    /// `RedBikeSprite` (`gfx/sprites/red_bike.png`): 24 kafelki jak [`OverworldData::player_sprite`].
    pub bike_sprite: Vec<Tile>,
    /// `SeelSprite` (`gfx/sprites/seel.png`): grafika gracza na wodzie, 24 kafelki.
    pub surf_sprite: Vec<Tile>,
    /// `BirdSprite` (`gfx/sprites/bird.png`): ptak w locie i na mapie lotu, 24 kafelki.
    pub bird_sprite: Vec<Tile>,
    /// `RedFishingTilesFront`, `…Back`, `…Side` (po 2 kafelki) i `RedFishingRodTiles` (3) — `RedFishingTiles`.
    pub fishing_tiles: Vec<Tile>,
    /// `FishingRodOAM` (`dbsprite`): Y, X, kafelek, atrybuty wędki dla kierunku w dół, w górę, w lewo, w prawo.
    pub fishing_rod_oam: Vec<[u8; 4]>,
    /// `TownMapUpArrow` (`gfx/town_map/up_arrow.png`, 1bpp powielone jak w `CopyVideoDataDouble`) — 1 kafelek.
    pub up_arrow: Vec<Tile>,
    /// `TilePairCollisionsWater` (`data/tilesets/pair_collision_tile_ids.asm`): tileset, kafelek 1, kafelek 2.
    pub tile_pair_collisions_water: Vec<[u8; 3]>,
    /// `BikeRidingTilesets` (`data/tilesets/bike_riding_tilesets.asm`).
    pub bike_riding_tilesets: Vec<u8>,
    /// `WaterTilesets` (`data/tilesets/water_tilesets.asm`).
    pub water_tilesets: Vec<u8>,
    /// `ForcedBikeOrSurfMaps` (`data/maps/force_bike_surf.asm`): mapa, Y, X (makro `force_bike_surf` zamienia
    /// kolejność współrzędnych).
    pub forced_bike_or_surf: Vec<[u8; 3]>,
    /// `FlyAnimationEnterScreenCoords` (`engine/overworld/player_animations.asm`): Y, X ptaka przy lądowaniu.
    pub fly_enter_coords: Vec<[u8; 2]>,
    /// `FlyAnimationScreenCoords1`: Y, X ptaka przy starcie.
    pub fly_coords1: Vec<[u8; 2]>,
    /// `FlyAnimationScreenCoords2` (z bajtami `$F0, $00` za listą): Y, X ptaka przy odlocie.
    pub fly_coords2: Vec<[u8; 2]>,
    /// `GoodRodMons` (`data/wild/good_rod.asm`): poziom, gatunek.
    pub good_rod_mons: Vec<[u8; 2]>,
    /// `SuperRodData` (`data/wild/super_rod.asm`): mapa i grupa ryb (poziom, gatunek) w kolejności tabeli.
    pub super_rod: Vec<(u8, Vec<[u8; 2]>)>,
}

/// Dzikie Pokémony jednej mapy (`def_grass_wildmons`, `def_water_wildmons`): częstość i 10 slotów (poziom,
/// gatunek). Przy częstości 0 sloty są zerami i `LoadWildData` ich nie kopiuje.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WildMap {
    /// Częstość spotkań w trawie (`wGrassRate`).
    pub grass_rate: u8,
    /// Sloty w trawie (`wGrassMons`): poziom, gatunek × 10.
    pub grass: [u8; 20],
    /// Częstość spotkań na wodzie (`wWaterRate`).
    pub water_rate: u8,
    /// Sloty na wodzie (`wWaterMons`).
    pub water: [u8; 20],
}

/// Połówka koła przejścia (`half_circle` w `battle_transitions.asm`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HalfCircle {
    /// `CIRCLE_RIGHT` (1) — kafelki w prawo; `CIRCLE_LEFT` (0) — w lewo.
    pub right: bool,
    /// Numer tabeli `BattleTransition_CircleData1–5` (od 0).
    pub data: u8,
    /// Kolumna kafelka startowego (`dwcoord`).
    pub x: u8,
    /// Wiersz kafelka startowego.
    pub y: u8,
}

/// Ramka `DisplayTextBoxID`: id, rogi (x1, y1, x2, y2) i opcjonalny napis (etykieta tekstu, x, y).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TextBox {
    /// `wTextBoxID`.
    pub id: u8,
    /// Lewy górny i prawy dolny róg (x1, y1, x2, y2).
    pub corners: [u8; 4],
    /// Napis: indeks tekstu w [`TextData::bodies`] i pozycja (x, y).
    pub text: Option<(u16, u8, u8)>,
}

/// Dane walk (ETAP R9a).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BattleData {
    /// Dzikie Pokémony map (`WildDataPointers`, indeks = numer mapy).
    pub wild: Vec<WildMap>,
    /// `WildMonEncounterSlotChances`: (suma narastająca − 1, slot × 2).
    pub slot_chances: Vec<[u8; 2]>,
    /// `DungeonMaps1` (bez końcowego $FF).
    pub dungeon_maps1: Vec<u8>,
    /// `DungeonMaps2`: pary (od, do).
    pub dungeon_maps2: Vec<[u8; 2]>,
    /// `BattleTransition_CircleData1–5` (z końcowym −1).
    pub circle_data: Vec<Vec<u8>>,
    /// `BattleTransition_HalfCircle1`.
    pub half_circle1: Vec<HalfCircle>,
    /// `BattleTransition_HalfCircle2`.
    pub half_circle2: Vec<HalfCircle>,
    /// `BattleTransition_FlashScreenPalettes` (bez końcowego 1).
    pub flash_palettes: Vec<u8>,
    /// `BattleTransitionTile` (`gfx/overworld/battle_transition.png`; jeden kafelek).
    pub transition_tile: Vec<Tile>,
    /// `BattleHudTiles1` (1bpp, kopiowane „podwójnie” do `vChars2` $6D).
    pub hud_tiles1: Vec<Tile>,
    /// `BattleHudTiles2` + `BattleHudTiles3` (po 3 kafelki, 1bpp, do `vChars2` $73).
    pub hud_tiles2: Vec<Tile>,
    /// `PTile` (`gfx/font/P.png`, pogrubione „P” do `PP` na ekranie statusu; 1bpp, do `vChars2` $72; ETAP R22).
    pub p_tile: Vec<Tile>,
    /// `HpBarAndStatusGraphics` (`gfx/font/font_battle_extra.png`, do `vChars2` $62).
    pub hp_bar_status: Vec<Tile>,
    /// `PokeballTileGraphics` (`gfx/battle/balls.png`, do `vSprites` $31).
    pub pokeball_tiles: Vec<Tile>,
    /// `PlayerBattleHUDGraphicsTiles` (3 bajty).
    pub player_hud_tiles: [u8; 3],
    /// `EnemyBattleHUDGraphicsTiles` (3 bajty).
    pub enemy_hud_tiles: [u8; 3],
    /// `RedPicBack` (4×4 kafelki).
    pub red_back: MonPic,
    /// `OldManPicBack`.
    pub old_man_back: MonPic,
    /// `GhostPic`.
    pub ghost: MonPic,
    /// Animacje walki.
    pub anims: AnimData,
    /// Efekty dźwiękowe banku walki (czas, ETAP R17).
    pub sfx: SfxData,
    /// `DownscaledMonTiles_5x5` (`gfx/pokemon/downscaled_5x5.tilemap`).
    pub downscaled_5x5: Vec<u8>,
    /// `DownscaledMonTiles_3x3`.
    pub downscaled_3x3: Vec<u8>,
    /// `MoveNames` (indeks = numer ruchu − 1), bez `@` (ETAP R9b1).
    pub move_names: Vec<String>,
    /// `BANK(MoveNames)` (`wPredefBank` w `GetName`).
    pub move_names_bank: u8,
    /// `TypeNames` (indeks = numer typu).
    pub type_names: Vec<String>,
    /// `TypeEffects`: (typ ataku, typ obrońcy, mnożnik × 10).
    pub type_effects: Vec<[u8; 3]>,
    /// `StatModifierRatios`: (licznik, mianownik) dla modyfikatora 1–13.
    pub stat_mod_ratios: Vec<[u8; 2]>,
    /// `HighCriticalMoves`.
    pub high_crit_moves: Vec<u8>,
    /// `MoveGrammar`: zbiory ruchów gramatyki 0–3 (pozostałe — 4).
    pub move_grammar: Vec<Vec<u8>>,
    /// `MonTiles` (`gfx/pokemon/front.tilemap`, 7 × 7).
    pub front_tilemap: Vec<u8>,
    /// Listy efektów ruchów (`data/battle/*.asm`).
    pub effect_lists: EffectLists,
    /// Nazwy, flagi i ceny przedmiotów (ETAP R20).
    pub items: ItemData,
    /// Drużyny, nazwy, obrazki, nagrody i AI trenerów (ETAP R24).
    pub trainers: TrainerData,
}

/// Dane przedmiotów (ETAP R20): `ItemNames`, `KeyItemFlags`, `ItemPrices`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ItemData {
    /// `ItemNames` (indeks = numer przedmiotu − 1, z piętrami windy), bez `@`.
    pub names: Vec<String>,
    /// `BANK(ItemNames)` (`wPredefBank` w `GetName`).
    pub names_bank: u8,
    /// `KeyItemFlags` jako tablica bitów (`bit_array`: bit `n % 8` bajtu `n / 8` = przedmiot `n + 1`).
    pub key_item_flags: Vec<u8>,
    /// `ItemPrices`: cena BCD (3 bajty) przedmiotu (indeks = numer − 1).
    pub prices: Vec<[u8; 3]>,
    /// `TechnicalMachines` (ETAP R36): ruchy 50 TM, potem 5 HM.
    pub machine_moves: Vec<u8>,
    /// `TechnicalMachinePrices` (ETAP R36): cena TM w tysiącach (indeks = numer TM − 1).
    pub tm_prices: Vec<u8>,
}

/// Listy efektów ruchów sterujące `ExecutePlayerMove`/`ExecuteEnemyMove` (ETAP R9b1).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EffectLists {
    /// `ResidualEffects1` (bez obrażeń i testu celności).
    pub residual1: Vec<u8>,
    /// `ResidualEffects2` (po animacji, zamiast obrażeń).
    pub residual2: Vec<u8>,
    /// `AlwaysHappenSideEffects`.
    pub always_happen: Vec<u8>,
    /// `SpecialEffects` razem z `SpecialEffectsCont` (jak `IsInArray` do $FF).
    pub special: Vec<u8>,
    /// `SpecialEffectsCont`.
    pub special_cont: Vec<u8>,
    /// `SetDamageEffects`.
    pub set_damage: Vec<u8>,
}

/// Dane czasu efektów dźwiękowych banku walki (`Audio2`, ETAP R17): nagłówki, bajty poleceń, numery efektów,
/// `MoveSoundTable` i `CryData`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SfxData {
    /// `SFX_Headers_2` (3 bajty na kanał; adresy kanałów = przesunięcia w [`SfxData::code`]).
    pub headers: Vec<u8>,
    /// Bajty poleceń efektów sekcji „Sound Effects 2” (adresowane przesunięciem).
    pub code: Vec<u8>,
    /// Adres bajtu `sound_ret` w [`SfxData::code`] (`Audio2_CryRet`).
    pub cry_ret: u16,
    /// Numery efektów (`SFX_*`, `CRY_SFX_START`, …) z `constants/music_constants.asm`.
    pub ids: Vec<(String, u8)>,
    /// `MoveSoundTable` (indeks = numer animacji − 1): efekt, modyfikator wysokości, modyfikator tempa.
    pub move_sounds: Vec<[u8; 3]>,
    /// `CryData` (indeks = gatunek − 1): numer krzyku (od `CRY_SFX_START`, co 3), wysokość, długość.
    pub cries: Vec<[u8; 3]>,
    /// `CRY_SFX_START`.
    pub cry_sfx_start: u8,
    /// `CRY_SFX_END`.
    pub cry_sfx_end: u8,
    /// `BATTLE_SFX_START`.
    pub battle_sfx_start: u8,
    /// `BATTLE_SFX_END`.
    pub battle_sfx_end: u8,
    /// `NOISE_INSTRUMENTS_END`.
    pub noise_instruments_end: u8,
    /// Adresy `SFX_Pokeflute_Ch5`, `_Ch6`, `_Ch7` w [`SfxData::code`] (`Music_PokeFluteInBattle`, ETAP R39).
    pub pokeflute: [u16; 3],
}

impl SfxData {
    /// Numer efektu `name` (np. `SFX_DAMAGE`).
    #[must_use]
    pub fn id(&self, name: &str) -> Option<u8> {
        self.ids.iter().find(|(n, _)| n == name).map(|&(_, id)| id)
    }
}

/// Dane animacji walki (ETAP R9a): polecenia, podanimacje, bloki klatek, współrzędne, efekty specjalne, kafelki.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AnimData {
    /// `AttackAnimationPointers` (indeks = numer animacji − 1): bajty poleceń bez końcowego −1 — podanimacja
    /// `[(tileset << 6) | opóźnienie, dźwięk − 1, podanimacja]`, efekt specjalny `[id ≥ FIRST_SE_ID, dźwięk − 1]`.
    pub animations: Vec<Vec<u8>>,
    /// `SubanimationPointers`: bajt `(typ << 5) | n` i n wpisów `[blok, współrzędne, tryb]`.
    pub subanimations: Vec<Vec<u8>>,
    /// `FrameBlockPointers`: liczba kafelków i wpisy `[Y, X, kafelek, atrybuty]`.
    pub frame_blocks: Vec<Vec<u8>>,
    /// `FrameBlockBaseCoords`: (Y, X).
    pub base_coords: Vec<[u8; 2]>,
    /// `AnimationIdSpecialEffects`: (numer animacji, procedura).
    pub anim_special_effects: Vec<(u8, String)>,
    /// `SpecialEffectPointers`: (numer efektu, procedura).
    pub special_effects: Vec<(u8, String)>,
    /// `MoveAnimationTiles0` (`gfx/battle/move_anim_0.png`).
    pub tiles0: Vec<Tile>,
    /// `MoveAnimationTiles1`.
    pub tiles1: Vec<Tile>,
    /// `MonsterSprite` (`gfx/sprites/monster.png`): kafelki 0–3 przodem, 4–7 tyłem (`AnimationSubstitute`, ETAP R15).
    pub monster_sprite: Vec<Tile>,
    /// `MinimizedMonSprite` (`engine/battle/animations.asm`): 5 wierszy 1bpp (`AnimationMinimizeMon`, ETAP R15).
    pub minimized_mon_sprite: Vec<u8>,
    /// `SlideDownMonTiles_7x5` (`gfx/pokemon/slide_down_7x5.tilemap`, ETAP R17).
    pub slide_down_7x5: Vec<u8>,
    /// `SlideDownMonTiles_7x3`.
    pub slide_down_7x3: Vec<u8>,
    /// `SpiralBallAnimationCoordinates`: pary (Y, X) z końcowym $FF.
    pub spiral_ball_coords: Vec<u8>,
    /// `FallingObjects_DeltaXs`.
    pub falling_delta_xs: Vec<u8>,
    /// `FallingObjects_InitialXCoords`.
    pub falling_initial_x: Vec<u8>,
    /// `FallingObjects_InitialMovementData`.
    pub falling_initial_movement: Vec<u8>,
    /// `UpwardBallsAnimXCoordinatesPlayerTurn` (z końcowym $FF).
    pub upward_balls_player: Vec<u8>,
    /// `UpwardBallsAnimXCoordinatesEnemyTurn` (z końcowym $FF).
    pub upward_balls_enemy: Vec<u8>,
    /// `WavyScreenLineOffsets` (z końcowym $80).
    pub wavy_offsets: Vec<u8>,
    /// `FlashScreenLongMonochrome` (palety `dc`, koniec = 1).
    pub flash_screen_long: Vec<u8>,
}

/// Statystyki bazowe gatunku (`base_stats/*.asm`, nagłówek kopiowany przez `GetMonHeader`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BaseStats {
    /// Numer Pokédexu.
    pub dex: u8,
    /// HP, atak, obrona, szybkość, specjalna.
    pub stats: [u8; 5],
    /// Typy.
    pub types: [u8; 2],
    /// Catch rate.
    pub catch_rate: u8,
    /// Bazowe doświadczenie.
    pub base_exp: u8,
    /// Wymiary obrazka z przodu (szerokość × 16 + wysokość).
    pub sprite_dim: u8,
    /// Ruchy na poziomie 1.
    pub moves: [u8; 4],
    /// Tempo wzrostu (`GROWTH_*`).
    pub growth_rate: u8,
    /// Flagi TM/HM (makro `tmhm`, ETAP R36): bit `n % 8` bajtu `n / 8` = maszyna `n` z `TechnicalMachines`.
    pub tmhm: [u8; 7],
}

/// Wpis Pokédexu (`dex_entries.asm`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DexEntry {
    /// Gatunek („LIZARD”), bez `@`.
    pub species: String,
    /// Wzrost: stopy.
    pub feet: u8,
    /// Wzrost: cale.
    pub inches: u8,
    /// Waga w dziesiątych funta.
    pub weight: u16,
    /// Etykieta opisu (`_CharmanderDexEntry`).
    pub description: String,
}

/// Gatunki i ruchy (ETAP R8b).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PokemonData {
    /// `MonsterNames` (indeks = numer wewnętrzny − 1).
    pub names: Vec<String>,
    /// `PokedexOrder`: numer Pokédexu dla numeru wewnętrznego − 1.
    pub dex_order: Vec<u8>,
    /// `BaseStats` (indeks = numer Pokédexu − 1).
    pub base_stats: Vec<BaseStats>,
    /// `PokedexEntryPointers` (indeks = numer wewnętrzny − 1).
    pub dex_entries: Vec<DexEntry>,
    /// Ruchy z poziomami z `EvosMovesPointerTable` (indeks = numer wewnętrzny − 1).
    pub learnsets: Vec<Vec<(u8, u8)>>,
    /// Ewolucje z `EvosMovesPointerTable` (indeks = numer wewnętrzny − 1): bajty wpisów bez końcowego 0
    /// (`EVOLVE_LEVEL` poziom gatunek, `EVOLVE_ITEM` przedmiot poziom gatunek, `EVOLVE_TRADE` poziom gatunek).
    pub evolutions: Vec<Vec<u8>>,
    /// `HMMoves` (`data/moves/hm_moves.asm`): ruchy, których nie da się zapomnieć (`IsMoveHM`).
    pub hm_moves: Vec<u8>,
    /// `Moves`: 6 bajtów ruchu (animacja, efekt, moc, typ, celność, PP; indeks = numer ruchu − 1).
    pub moves: Vec<[u8; 6]>,
    /// `BANK(Moves)` (zapisywany przez `FarCopyData` do `wBuffer`), z tabeli symboli `rustred_asm::symbole`.
    pub moves_bank: u8,
    /// `GrowthRateTable`: (a, b, c, d, e) wzoru a/b·n³ + c·n² + d·n − e.
    pub growth_rates: Vec<[i32; 5]>,
    /// `PokedexTileGraphics` (`gfx/pokedex/pokedex.png`).
    pub pokedex_tiles: Vec<Tile>,
    /// Pierwszy kafelek `PokeballTileGraphics` (`gfx/battle/balls.png`).
    pub pokeball_tile: Vec<Tile>,
    /// `MonPartyData`: ikona drużyny (`ICON_*`) dla numeru Pokédexu − 1.
    pub icons: Vec<u8>,
}

/// Przemowa Oaka, wybór imion i ekran wpisywania imienia (`engine/movie/oak_speech/*.asm`,
/// `engine/menus/naming_screen.asm`, ETAP R7b).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OakSpeechData {
    /// Obrazki trenerów i gracza (`ProfOakPic`, `Rival1Pic`, `RedPicFront`, `ShrinkPic1`, `ShrinkPic2`); w polu
    /// `name` etykieta.
    pub pics: Vec<MonPic>,
    /// `IntroFadePalettes` (`FadeInIntroPic`).
    pub fade_palettes: Vec<u8>,
    /// Pierwsze 12 kafelków `RedSprite` (kopiowane do `vSprites` przed zmniejszeniem Reda).
    pub red_sprite: Vec<Tile>,
    /// `MonPartySpritePointers`: (pierwszy kafelek w `vSprites`, kafelki) dla każdej kopii `LoadMonPartySpriteGfx`.
    pub party_icon_copies: Vec<(u16, Vec<Tile>)>,
    /// `PartyMonSpeeds`.
    pub party_mon_speeds: Vec<u8>,
    /// `HpBarAndStatusGraphics` (`gfx/font/font_battle_extra.png`).
    pub hp_bar_status: Vec<Tile>,
    /// `ED_Tile` (`gfx/font/ED.png`, 1bpp; jeden kafelek).
    pub ed_tile: Vec<Tile>,
    /// `UpperCaseAlphabet` i `LowerCaseAlphabet` jako napisy `charmap` (45 znaków i napis przełącznika z `@`).
    pub alphabets: [String; 2],
    /// `NEW NAME` i imiona `PLAYERNAME1–3` (wersja RED).
    pub player_names: Vec<String>,
    /// `NEW NAME` i imiona `RIVALNAME1–3`.
    pub rival_names: Vec<String>,
    /// `DebugNewGamePlayerName` i `DebugNewGameRivalName` (bez `@`).
    pub debug_names: [String; 2],
    /// `NewGameWarp`: mapa, X, Y, tileset.
    pub new_game_warp: [u8; 4],
    /// Numery gatunków `NIDORINO` (obrazek w przemowie) i `NIDORINA` (krzyk `sound_cry_nidorina`).
    pub nidorino: u8,
    /// Patrz [`OakSpeechData::nidorino`].
    pub nidorina: u8,
    /// Numer przedmiotu `POTION` (`AddItemToInventory` w `OakSpeech`).
    pub potion: u8,
}

impl OakSpeechData {
    /// Obrazek o etykiecie `label`.
    #[must_use]
    pub fn pic(&self, label: &str) -> Option<&MonPic> {
        self.pics.iter().find(|p| p.name == label)
    }
}

/// Obrazek Pokémona z przodu (`gfx/pokemon/front/*.png`): wymiary w kafelkach i kafelki wiersz po wierszu.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MonPic {
    /// Numer gatunku (`constants/pokemon_constants.asm`).
    pub species: u8,
    /// Nazwa stałej gatunku, np. `CHARMANDER`.
    pub name: String,
    /// Szerokość w kafelkach (górna połowa `wMonHSpriteDim`).
    pub width: u8,
    /// Wysokość w kafelkach.
    pub height: u8,
    /// Kafelki od lewej do prawej, z góry na dół.
    pub tiles: Vec<Tile>,
}

/// Dane trenerów (ETAP R24): `data/trainers/*.asm` i obrazki z `gfx/pics.asm`; indeks tablic = klasa − 1.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrainerData {
    /// Drużyny wszystkich klas kolejno jak w ROM-ie (`YoungsterData`, `BugCatcherData`, …): każdy trener to bajty
    /// `poziom, gatunek…, 0` albo `$FF, poziom, gatunek, …, 0`.
    pub parties: Vec<u8>,
    /// Początek danych klasy w [`TrainerData::parties`] (`TrainerDataPointers`).
    pub party_offsets: Vec<usize>,
    /// `TrainerNames`.
    pub names: Vec<String>,
    /// Obrazek klasy (`TrainerPicAndMoneyPointers`, nazwa = etykieta, np. `Rival1Pic`).
    pub pics: Vec<MonPic>,
    /// Podstawa nagrody klasy (`bcd3`, 3 bajty BCD).
    pub base_money: Vec<[u8; 3]>,
    /// `TrainerClassMoveChoiceModifications`: numery modyfikacji wyboru ruchu (bez końcowego 0).
    pub move_choices: Vec<Vec<u8>>,
    /// `TrainerAIPointers`: liczba użyć AI na Pokémona i nazwa procedury (`GenericAI`, `BrockAI`, …).
    pub ai: Vec<(u8, String)>,
    /// `LoneMoves`: (numer Pokémona, ruch).
    pub lone_moves: Vec<[u8; 2]>,
    /// `TeamMoves`: (klasa, ruch).
    pub team_moves: Vec<[u8; 2]>,
    /// `TrainerNamePointers`: nazwa do tekstu po walce albo `None` = `wTrainerName` (rywal, liderzy).
    pub defeat_names: Vec<Option<String>>,
}

/// Wpis OAM (`dbsprite`): Y, X, kafelek, atrybuty.
pub type OamEntry = [u8; 4];

/// Dane intro (`engine/movie/intro.asm`, `splash.asm`, `title.asm`, `title2.asm`) — ETAP R7a.
///
/// Grafiki są w kolejności kafelków `.2bpp` po regułach `Makefile` (`--columns`, `tools/gfx`
/// `--remove-duplicates`/`--trim-whitespace`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IntroData {
    /// `NintendoCopyrightLogoGraphics` + `GameFreakLogoGraphics` (`gfx/splash/copyright.png`,
    /// `gfx/title/gamefreak_inc.png`) — leżą w ROM-ie jedna za drugą.
    pub copyright: Vec<Tile>,
    /// Liczba kafelków `NintendoCopyrightLogoGraphics`.
    pub copyright_logo_len: usize,
    /// `CopyrightTextString` (`$4E` = `next`, `$50` = `@`).
    pub copyright_text: Vec<u8>,
    /// `GameFreakIntro`: `gamefreak_presents.png`, `gamefreak_logo.png` i pusty kafelek.
    pub gamefreak_intro: Vec<Tile>,
    /// `FightIntroBackMon`: `gengar.png` (kolumnami, bez powtórzeń) i pusty kafelek.
    pub gengar: Vec<Tile>,
    /// `FightIntroFrontMon`: `red_nidorino_1/2/3.png` (kolumnami).
    pub nidorino: Vec<Tile>,
    /// Liczba kafelków jednej klatki Nidorino (`FightIntroFrontMon2 − FightIntroFrontMon`).
    pub nidorino_frame_len: u8,
    /// `GengarIntroTiles1–3` (`gfx/intro/gengar_*.tilemap`, 7×7).
    pub gengar_tilemaps: Vec<Vec<u8>>,
    /// `IntroNidorinoAnimation0–7`: pary (ΔY, ΔX) do `ANIMATION_END`.
    pub nidorino_animations: Vec<Vec<(u8, u8)>>,
    /// Kafelki 3 i 19 `MoveAnimationTiles1` (gwiazda) i `FallingStar`.
    pub star_tiles: Vec<Tile>,
    /// `GameFreakLogoOAMData`.
    pub gamefreak_logo_oam: Vec<OamEntry>,
    /// `GameFreakShootingStarOAMData`.
    pub shooting_star_oam: Vec<OamEntry>,
    /// `SmallStarsOAM`.
    pub small_star_oam: OamEntry,
    /// `SmallStarsWaveCoordsPointerTable`: fale (Y, X) gwiazdek; pusta fala = `SmallStarsEmptyWave`.
    pub small_star_waves: Vec<Vec<(u8, u8)>>,
    /// `PokemonLogoGraphics` (`gfx/title/pokemon_logo.png`).
    pub pokemon_logo: Vec<Tile>,
    /// `Version_GFX` (`gfx/title/red_version.png`, 1bpp — oba bity takie same).
    pub version: Vec<Tile>,
    /// `PlayerCharacterTitleGraphics` (`gfx/title/player.png`).
    pub player: Vec<Tile>,
    /// `DisplayTitleScreen.tileScreenCopyrightTiles`.
    pub title_copyright_tiles: Vec<u8>,
    /// `.TitleScreenPokemonLogoYScrolls`: pary (przesunięcie, liczba klatek) bez końcowego 0.
    pub logo_y_scrolls: Vec<(u8, u8)>,
    /// `VersionOnTitleScreenText` (wersja RED, z `@`).
    pub version_text: Vec<u8>,
    /// `TitleScroll_In`, `TitleScroll_Out`, `TitleScroll_WaitBall` (bajty `$sd` bez końcowego 0).
    pub title_scroll: [Vec<u8>; 3],
    /// `TitleBallYTable` (z zerami jak w ROM-ie).
    pub title_ball_y: Vec<u8>,
    /// `TitleMons` (wersja RED).
    pub title_mons: Vec<u8>,
    /// `STARTER1`–`STARTER3`.
    pub starters: [u8; 3],
    /// Obrazki z przodu wszystkich gatunków (ETAP R9a; wcześniej tylko z `TitleMons`).
    pub mon_pics: Vec<MonPic>,
    /// Obrazki z tyłu wszystkich gatunków (`XPicBack`, 4×4 kafelki; ETAP R9a).
    pub mon_back_pics: Vec<MonPic>,
}

impl IntroData {
    /// Obrazek gatunku `species`.
    #[must_use]
    pub fn mon_pic(&self, species: u8) -> Option<&MonPic> {
        self.mon_pics.iter().find(|p| p.species == species)
    }

    /// Obrazek z tyłu gatunku `species`.
    #[must_use]
    pub fn mon_back_pic(&self, species: u8) -> Option<&MonPic> {
        self.mon_back_pics.iter().find(|p| p.species == species)
    }
}

/// Treść tekstu w bajtach jak w ROM-ie (`TX_*`, znaki z `charmap`), albo powód, dla którego nie da się jej odtworzyć.
///
/// `TX_FAR` ma postać `$17, lo, hi, $00`: zamiast adresu i banku — numer tekstu w [`TextData::bodies`]. Bajt
/// `TX_START_ASM` ($08) kończy część tekstową; dalszy kod asm silnik wykonuje procedurą przypisaną do nazwy tekstu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextBody {
    /// Bajty tekstu.
    Bytes(Vec<u8>),
    /// Tekst, którego parser nie umie zakodować (np. `text_ram` bez `pokered.sym`); powód do konsoli.
    Unsupported(String),
}

/// Półka z książkami albo rzeźba (`BookshelfTileIDs`): tileset, kafelek przed graczem, tekst.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bookshelf {
    /// Numer tilesetu.
    pub tileset: u8,
    /// Kafelek na współrzędnych (8, 7) ekranu (przed graczem patrzącym w górę).
    pub tile: u8,
    /// Numer tekstu predef (`db_tx_pre`, indeks w [`TextData::predefs`] + 1).
    pub text: u8,
}

/// Teksty i grafiki tekstu wczytane z pokered.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TextData {
    /// `TextBoxCoordTable` i `TextBoxTextAndCoordTable` (`data/text_boxes.asm`, `DisplayTextBoxID`; ETAP R9a).
    pub text_boxes: Vec<TextBox>,
    /// Nazwy etykiet tekstów (indeks = numer tekstu).
    pub names: Vec<String>,
    /// Treści tekstów.
    pub bodies: Vec<TextBody>,
    /// `charmap`: napis → bajt (do kodowania imion i napisów menu).
    pub charmap: Vec<(String, u8)>,
    /// Czcionka 1bpp (`gfx/font/font.png`, 128 kafelków; kopiowana do `vFont` = kafelki $80–$FF).
    pub font: Vec<Tile>,
    /// Kafelki ramek tekstu (`gfx/font/font_extra.png`, 32 kafelki od `vChars2` $60).
    pub text_box_tiles: Vec<Tile>,
    /// Półki i rzeźby.
    pub bookshelves: Vec<Bookshelf>,
    /// Mapy z drzwiami na kartę (`SilphCoMapList`).
    pub card_key_maps: Vec<u8>,
    /// `TextPredefs`: numer tekstu dla każdego tekstu predef (id predef = indeks + 1).
    pub predefs: Vec<u16>,
}

impl TextData {
    /// Numer tekstu o etykiecie `name`.
    #[must_use]
    pub fn index(&self, name: &str) -> Option<u16> {
        self.names
            .iter()
            .position(|n| n == name)
            .and_then(|i| u16::try_from(i).ok())
    }

    /// Numer predef (od 1) tekstu o etykiecie `name` w `TextPredefs` (makro `tx_pre_id`).
    #[must_use]
    pub fn predef_id(&self, name: &str) -> Option<u8> {
        let text = self.index(name)?;
        let at = self.predefs.iter().position(|p| *p == text)?;
        u8::try_from(at.checked_add(1)?).ok()
    }

    /// Bajty tekstu o numerze `index`.
    #[must_use]
    pub fn bytes(&self, index: u16) -> Option<&[u8]> {
        match self.bodies.get(usize::from(index))? {
            TextBody::Bytes(b) => Some(b),
            TextBody::Unsupported(_) => None,
        }
    }

    /// Koduje napis według `charmap` (najdłuższe dopasowanie); `None`, gdy znaku nie ma w mapie.
    #[must_use]
    pub fn encode(&self, text: &str) -> Option<Vec<u8>> {
        let mut out = Vec::new();
        let mut rest = text;
        while !rest.is_empty() {
            let (len, byte) = self
                .charmap
                .iter()
                .filter(|(s, _)| !s.is_empty() && rest.starts_with(s.as_str()))
                .map(|(s, b)| (s.len(), *b))
                .max_by_key(|(l, _)| *l)?;
            out.push(byte);
            rest = rest.get(len..)?;
        }
        Some(out)
    }
}

/// Arkusz sprite'a (`SpriteSheetPointerTable`): grafika i liczba kafelków jednej połowy (`overworld_sprite X, n`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SpriteSheet {
    /// Etykieta grafiki, np. `OakSprite`.
    pub label: String,
    /// Kafelki od etykiety w ROM-ie: PNG (stojąca połowa, potem chodząca), a gdy grafika ma tylko jedną połowę —
    /// dalej początek następnych grafik tej sekcji (tyle kopiuje `LoadMapSpriteTilePatterns`).
    pub tiles: Vec<Tile>,
    /// Liczba kafelków w połowie (12 dla postaci, 4 dla obiektów nieruchomych).
    pub tile_count: u8,
}

/// Sprite'y map: arkusze i zestawy dla map zewnętrznych.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SpriteData {
    /// Arkusze w kolejności numerów `SPRITE_*` (indeks 0 = `SPRITE_RED` = 1).
    pub sheets: Vec<SpriteSheet>,
    /// `MapSpriteSets`: zestaw dla każdej mapy zewnętrznej (numer mapy = indeks).
    pub map_sprite_sets: Vec<u8>,
    /// `SpriteSets`: po `SPRITE_SET_LENGTH` (11) numerów sprite'ów na zestaw.
    pub sprite_sets: Vec<[u8; 11]>,
    /// `SplitMapSpriteSets`: (podział `EAST_WEST`/`NORTH_SOUTH`, linia, zestaw zachód/północ, zestaw wschód/południe).
    pub split_sets: Vec<[u8; 4]>,
    /// `ToggleableObjectStates` (`data/maps/toggleable_objects.asm`) w kolejności globalnych indeksów (ETAP R6).
    pub toggleable: Vec<ToggleableObject>,
}

/// Wpis `toggle_object_state`: obiekt mapy, który skrypty mogą pokazać albo ukryć.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToggleableObject {
    /// Numer mapy (`toggleable_objects_for`).
    pub map: u8,
    /// Numer obiektu na mapie (od 1, jak `object_const_def`; = numer sprite'a).
    pub object: u8,
    /// `OFF` na starcie gry (`InitializeToggleableObjectsFlags` ustawia flagę).
    pub off: bool,
}

/// `object_event` z `data/maps/objects/<Mapa>.asm` w układzie bajtów z ROM-u (czytanym przez `LoadMapHeader`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectEvent {
    /// `SPRITE_*` (`SPRITESTATEDATA1_PICTUREID`).
    pub sprite: u8,
    /// Y + 4 (`SPRITESTATEDATA2_MAPY`).
    pub y: u8,
    /// X + 4 (`SPRITESTATEDATA2_MAPX`).
    pub x: u8,
    /// `STAY`/`WALK` (`SPRITESTATEDATA2_MOVEMENTBYTE1`).
    pub movement1: u8,
    /// Kierunek albo zakres ruchu (`wMapSpriteData` bajt 0).
    pub movement2: u8,
    /// Numer tekstu z flagami `TRAINER`/`ITEM`.
    pub text: u8,
    /// Klasa i numer trenera albo przedmiot i 0 (`wMapSpriteExtraData`); zwykły NPC: 0, 0.
    pub extra: [u8; 2],
}

/// Wpis `<Mapa>_TextPointers` (numer tekstu mapy = indeks + 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapText {
    /// Tekst o numerze w [`TextData::bodies`].
    Text(u16),
    /// Etykieta, której tekstu nie udało się znaleźć (np. kod asm bez `text_*`).
    Missing(String),
}

/// Tabliczka (`bg_event x, y, TEXT_…`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sign {
    /// X w kratkach.
    pub x: u8,
    /// Y w kratkach.
    pub y: u8,
    /// Numer tekstu mapy (1 = pierwszy wpis `TextPointers`).
    pub text_id: u8,
}

/// Procedura ukrytego obiektu (`hidden_event … , Funkcja, argument`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HiddenFunction {
    /// `call EnableAutoTextBoxDrawing` + `tx_pre_jump Tekst` — pokazuje tekst predef o tym numerze
    /// (`PrintPredefTextID`).
    PredefText(u8),
    /// Inna procedura (np. PC, przedmioty) — kolejne etapy; nazwa do konsoli.
    Other(String),
}

/// Ukryty obiekt mapy (`HiddenEventMaps`/`HiddenEventPointers`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HiddenEvent {
    /// X w kratkach.
    pub x: u8,
    /// Y w kratkach.
    pub y: u8,
    /// Procedura.
    pub function: HiddenFunction,
    /// Argument procedury (`wHiddenEventFunctionArgument`).
    pub argument: u8,
    /// Bank ROM procedury z `pokered.sym` (`wHiddenEventFunctionRomBank`); 0 bez pliku symboli.
    pub bank: u8,
}

/// Wpis `SpriteFacingAndAnimationTable` (`data/sprites/facings.asm`): cztery kafelki i układ OAM.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FacingEntry {
    /// Numery kafelków (`.StandingDown` itd.): lewy górny, prawy górny, lewy dolny, prawy dolny.
    pub tiles: [u8; 4],
    /// Cztery wpisy OAM (`.NormalOAM`/`.FlippedOAM`): przesunięcie Y, przesunięcie X, atrybuty
    /// (z bitami `UNDER_GRASS` i `FACING_END` z `constants/oam_constants.asm`).
    pub oam: [[u8; 3]; 4],
}

/// Dane chodzenia po mapie z pokered (ETAP R3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverworldData {
    /// `RedSprite` (`gfx/sprites/red.png`): 24 kafelki — 12 trafia do VRAM od kafelka $00, 12 od $80
    /// (`LoadPlayerSpriteGraphicsCommon`).
    pub player_sprite: Vec<Tile>,
    /// `LedgeHoppingShadow` (`gfx/overworld/shadow.png`, 1 bit na piksel): cień przy skoku z półki.
    pub ledge_shadow: Tile,
    /// `LedgeHoppingShadowOAMBlock` (`engine/overworld/ledges.asm`): 4 × (kafelek, atrybuty).
    pub ledge_shadow_oam: Vec<[u8; 2]>,
    /// `TilePairCollisionsLand` (`data/tilesets/pair_collision_tile_ids.asm`): tileset, kafelek 1, kafelek 2.
    pub tile_pair_collisions_land: Vec<[u8; 3]>,
    /// `LedgeTiles` (`data/tilesets/ledge_tiles.asm`): kierunek sprite'a, kafelek pod graczem, kafelek półki,
    /// wymagany przycisk.
    pub ledge_tiles: Vec<[u8; 4]>,
    /// `PlayerJumpingYScreenCoords` (`engine/overworld/player_animations.asm`): Y sprite'a w kolejnych klatkach skoku.
    pub player_jumping_y_screen_coords: Vec<u8>,
    /// `SpriteFacingAndAnimationTable`: 32 wpisy (16 dla sprite'ów z kierunkiem, 16 dla nieruchomych).
    pub sprite_facing: Vec<FacingEntry>,
    /// `WarpTileListPointers` (`data/tilesets/warp_carpet_tile_ids.asm`): kafelki „dywanu” przed graczem dla kierunku
    /// w dół, w górę, w lewo, w prawo.
    pub warp_carpet_tiles: Vec<Vec<u8>>,
    /// `DungeonTilesets` (`data/tilesets/dungeon_tilesets.asm`).
    pub dungeon_tilesets: Vec<u8>,
    /// `WarpPadAndHoleData` (`data/tilesets/warp_pad_hole_tile_ids.asm`): tileset, kafelek, wartość
    /// `wStandingOnWarpPadOrHole`.
    pub warp_pad_hole: Vec<[u8; 3]>,
    /// `FlyWarpDataPtr` (`data/maps/special_warps.asm`): mapa, X, Y — punkt lądowania lotu (start LOKACJI miast).
    pub fly_warps: Vec<(u8, u8, u8)>,
    /// `DungeonWarpList` + `DungeonWarpData` (`data/maps/special_warps.asm`): mapa, numer warpu, X, Y — miejsce
    /// lądowania po dziurze (ETAP R41).
    pub dungeon_warps: Vec<(u8, u8, u8, u8)>,
    /// `CutTreeBlockSwaps` (`data/tilesets/cut_tree_blocks.asm`): blok z drzewem → blok po ścięciu (ETAP R41).
    pub cut_tree_block_swaps: Vec<[u8; 2]>,
    /// `SSAnneSmokePuffTile` (`gfx/overworld/smoke.png`): kurz spod popchniętego głazu (ETAP R41).
    pub smoke_tile: Tile,
    /// `FlowerTile1–3` (`home/vcopy.asm`, `gfx/tilesets/flower/flower*.png`): klatki animacji kwiatów.
    pub flower_tiles: Vec<Tile>,
    /// `EmotionBubbles` (`gfx/emotes/shock.png`, `question.png`, `happy.png`): po 4 kafelki.
    pub emotion_bubbles: Vec<Tile>,
    /// `EmotionBubblesOAMBlock`: 4 × (kafelek, atrybuty).
    pub emotion_bubble_oam: Vec<[u8; 2]>,
    /// `PokeCenterFlashingMonitorAndHealBall` (`gfx/overworld/heal_machine.png`) i 16 bajtów za nią: 3 kafelki.
    pub heal_machine_tiles: Vec<Tile>,
    /// `PokeCenterOAMData`: ekran maszyny leczącej i 6 Poké Balli (Y, X, kafelek, atrybuty).
    pub heal_machine_oam: Vec<[u8; 4]>,
    /// `HiddenItemCoords` (`data/events/hidden_item_coords.asm`): mapa, Y, X; numer wpisu = numer flagi.
    pub hidden_item_coords: Vec<[u8; 3]>,
    /// `HiddenCoinCoords` (`data/events/hidden_coins.asm`): mapa, Y, X; numer wpisu = numer flagi.
    pub hidden_coin_coords: Vec<[u8; 3]>,
    /// `SafariZoneRestHouses` (`data/maps/rest_house_maps.asm`).
    pub safari_zone_rest_houses: Vec<u8>,
}

impl Default for OverworldData {
    /// Puste tabele (testy jednostkowe silnika podają własne wartości).
    fn default() -> Self {
        Self {
            player_sprite: Vec::new(),
            ledge_shadow: [0; 64],
            ledge_shadow_oam: Vec::new(),
            tile_pair_collisions_land: Vec::new(),
            ledge_tiles: Vec::new(),
            player_jumping_y_screen_coords: Vec::new(),
            sprite_facing: Vec::new(),
            warp_carpet_tiles: Vec::new(),
            dungeon_tilesets: Vec::new(),
            warp_pad_hole: Vec::new(),
            fly_warps: Vec::new(),
            dungeon_warps: Vec::new(),
            cut_tree_block_swaps: Vec::new(),
            smoke_tile: [0; 64],
            flower_tiles: Vec::new(),
            emotion_bubbles: Vec::new(),
            emotion_bubble_oam: Vec::new(),
            heal_machine_tiles: Vec::new(),
            heal_machine_oam: Vec::new(),
            hidden_item_coords: Vec::new(),
            hidden_coin_coords: Vec::new(),
            safari_zone_rest_houses: Vec::new(),
        }
    }
}

impl GameData {
    /// Mapa o numerze `id` (`wCurMap`).
    #[must_use]
    pub fn map(&self, id: u8) -> Option<&MapData> {
        self.maps.iter().find(|m| m.id == id)
    }

    /// Mapa o etykiecie `label` (np. `PalletTown`).
    #[must_use]
    pub fn map_by_label(&self, label: &str) -> Option<&MapData> {
        self.maps.iter().find(|m| m.label == label)
    }

    /// Tileset o numerze `id`.
    #[must_use]
    pub fn tileset(&self, id: u8) -> Option<&TilesetData> {
        self.tilesets.get(usize::from(id))
    }
}

/// Mapa z pokered: wymiary, tileset, blok obramowania i numery bloków (`maps/<Mapa>.blk`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapData {
    /// Etykieta mapy, np. `PalletTown`.
    pub label: String,
    /// Stała mapy, np. `PALLET_TOWN` (numer = indeks w `MapHeaderPointers`).
    pub const_name: String,
    /// Numer mapy (`wCurMap`).
    pub id: u8,
    /// Szerokość w blokach 32×32 (`wCurMapWidth`).
    pub width: u8,
    /// Wysokość w blokach (`wCurMapHeight`).
    pub height: u8,
    /// Numer tilesetu (`wCurMapTileset`).
    pub tileset: u8,
    /// Blok obramowania z `data/maps/objects/<Mapa>.asm` (`wMapBackgroundTile`).
    pub border_block: u8,
    /// `width × height` numerów bloków, wiersz po wierszu (z „przelaniem” do następnego `INCBIN`, jak w ROM-ie).
    pub blocks: Vec<u8>,
    /// Połączenia z sąsiednimi mapami (`connection` w `data/maps/headers/<Mapa>.asm`) — w R3 tylko do rysowania
    /// pasków sąsiednich map w ramce `wOverworldMap`.
    pub connections: Vec<MapConnection>,
    /// Warpy (`warp_event` w `data/maps/objects/<Mapa>.asm`) w układzie `wWarpEntries`: Y, X, numer warpu docelowego
    /// (od 0), mapa docelowa (`LAST_MAP` = $FF).
    pub warps: Vec<[u8; 4]>,
    /// Liczba NPC i przedmiotów na mapie (`object_event`; `wNumSprites` po `LoadMapHeader`).
    pub object_count: u8,
    /// `<Mapa>_TextPointers` (ETAP R5).
    pub texts: Vec<MapText>,
    /// Druga tabela tekstów (`<Mapa>_TextPointers2`), gdy skrypt mapy wpisze ją do `wCurMapTextPtr` (ETAP R26).
    pub texts2: Vec<MapText>,
    /// Tabliczki (`bg_event`) w kolejności z pliku obiektów.
    pub signs: Vec<Sign>,
    /// Ukryte obiekty mapy.
    pub hidden_events: Vec<HiddenEvent>,
    /// NPC, trenerzy i przedmioty (`object_event`) w kolejności z pliku (ETAP R6).
    pub objects: Vec<ObjectEvent>,
    /// Trenerzy mapy (`<Mapa>TrainerHeaders` w `scripts/<Mapa>.asm`, ETAP R25); `None` — mapa bez trenerów.
    pub trainers: Option<MapTrainers>,
}

/// Nagłówek trenera (makro `trainer` z `macros/scripts/maps.asm`) z numerami tekstów zamiast wskaźników.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrainerHeader {
    /// Bit flagi (`db CURRENT_TRAINER_BIT`; to też numer sprite'a trenera — `wSpriteIndex`).
    pub flag_bit: u8,
    /// Zasięg wzroku w pikselach (`db \2 << 4`).
    pub engage_distance: u8,
    /// Adres bajtu flag (`dw wEventFlags + (EVENT − CURRENT_TRAINER_BIT) / 8`).
    pub flag_byte: u16,
    /// Tekst przed walką (`TextBeforeBattle`, numer w [`TextData::bodies`]).
    pub before: u16,
    /// Tekst po walce przy ponownej rozmowie (`TextAfterBattle`).
    pub after: u16,
    /// Tekst końca walki (`TextEndBattle`, wygrana i porażka).
    pub end: u16,
}

/// Trenerzy mapy: nagłówki, teksty `text_asm` z `TalkToTrainer` i skrypt mapy (ETAP R25).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapTrainers {
    /// Nagłówki w kolejności z pliku (koniec listy `db -1`).
    pub headers: Vec<TrainerHeader>,
    /// Teksty rozmowy z trenerem: (numer tekstu z `text_asm` + `ld hl, …TrainerHeaderN` + `call TalkToTrainer`,
    /// indeks nagłówka).
    pub talk_texts: Vec<(u16, u8)>,
    /// Zmienna kroku skryptu (`w<Mapa>CurScript`), gdy skrypt mapy to tylko `ExecuteCurMapScriptInTable` z trzema
    /// krokami `CheckFightingMapTrainers`, `DisplayEnemyTrainerTextAndStartBattle`, `EndTrainerBattle`; `None` —
    /// skrypt z dodatkowymi krokami (liderzy, rywal, drzwi), jeszcze nieprzeniesiony.
    pub script_var: Option<String>,
}

/// Kierunek połączenia map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionDirection {
    /// `north`.
    North,
    /// `south`.
    South,
    /// `west`.
    West,
    /// `east`.
    East,
}

/// Dane połączenia policzone jak makro `connection` (`macros/scripts/maps.asm`) przy asemblacji.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapConnection {
    /// Kierunek.
    pub direction: ConnectionDirection,
    /// Numer sąsiedniej mapy (`db \3`).
    pub map: u8,
    /// Przesunięcie w blokach sąsiedniej mapy (`\2_Blocks + _blk`).
    pub source: u16,
    /// Przesunięcie w `wOverworldMap` (`wOverworldMap + _map`).
    pub dest: u16,
    /// Długość paska w blokach (`_len`).
    pub length: u8,
    /// Szerokość sąsiedniej mapy w blokach (`\3_WIDTH`).
    pub connected_width: u8,
    /// Wyrównanie Y przy wejściu na sąsiednią mapę (`_y`, bajt ze znakiem jak `db`).
    pub y_align: u8,
    /// Wyrównanie X (`_x`).
    pub x_align: u8,
    /// Przesunięcie lewego górnego rogu widoku sąsiedniej mapy w `wOverworldMap` (`_win`).
    pub window: u16,
}

/// Kafelek 8×8 jako 64 indeksy kolorów 0–3 (0 = najjaśniejszy), wiersz po wierszu — to, co leży w VRAM.
pub type Tile = [u8; 64];

/// Tileset z pokered: grafika kafelków, bloki 4×4 kafelki i dane z `Tilesets` (`tileset_headers.asm`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TilesetData {
    /// Nazwa z `tileset_headers.asm`, np. `Overworld`.
    pub name: String,
    /// Kafelki z `gfx/tilesets/<nazwa>.png` w kolejności VRAM (numer kafelka = indeks).
    pub tiles: Vec<Tile>,
    /// Bloki z `gfx/blocksets/<nazwa>.bst`: po 16 numerów kafelków (4 wiersze po 4).
    pub blocks: Vec<[u8; 16]>,
    /// Kafelek trawy (`wGrassTile`); `None` = brak (`-1`).
    pub grass_tile: Option<u8>,
    /// Kafelki lady (counter tiles), przez które się rozmawia.
    pub counter_tiles: Vec<u8>,
    /// Kafelki, po których można chodzić (`<Nazwa>_Coll` z `data/tilesets/collision_tile_ids.asm`, bez
    /// końcowego `-1`).
    pub collision: Vec<u8>,
    /// Kafelki drzwi (`DoorTileIDPointers` w `data/tilesets/door_tile_ids.asm`); pusta lista = tileset bez drzwi.
    pub door_tiles: Vec<u8>,
    /// Kafelki warpów (`WarpTileIDPointers` w `data/tilesets/warp_tile_ids.asm`).
    pub warp_tiles: Vec<u8>,
    /// Animacja kafelków w VBlank (`TILEANIM_*`: 0 brak, 1 woda, 2 woda i kwiaty → `hTileAnimations`).
    pub animations: u8,
}
