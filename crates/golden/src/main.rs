//! `rustred-golden` — golden trace z prawdziwego ROM-u pokered uruchomionego w emulatorze.
//!
//! Narzędzie deweloperskie (decyzje D10, D29): podaje skrypt wejść (`.wej`) emulatorowi `boytacean`, a na
//! początku każdego przerwania VBlank zapisuje wybrane zmienne RAM do CSV. Test portu
//! (`crates/core/tests/golden.rs`) podaje te same wejścia silnikowi RustRed i porównuje kolumny.
//!
//! Emulator, ROM i zrzuty nie trafiają do repozytorium ani do binarki aplikacji. ROM musi mieć SHA-1 z
//! `roms.sha1` w pokered (ten sam build, z którego pochodzi `pokered.sym`). Narzędzie nie zapisuje SRAM
//! (`.sav`) ani niczego poza wskazanym plikiem CSV.
//!
//! Użycie:
//! ```text
//! rustred-golden nagraj --skrypt crates/core/tests/golden/pallet.wej --out crates/core/tests/golden/pallet.csv
//!                       [--pokered DIR]
//! ```

#![forbid(unsafe_code)]

mod emu;
mod sha1;

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rustred_asm::fs::{FileKind, PokeredDir};
use rustred_asm::loader::load_constants;
use rustred_asm::sym::{SymAddress, read_sym};
use rustred_core::golden::{Script, TraceFile};

use crate::emu::{Emulator, RecordPlan};

/// Kolumny zapisywane w każdej klatce (etykieta z `pokered.sym` z opcjonalnym `+przesunięcie`; `#…` = skrót).
///
/// Wybór: wszystko, co zmieniają procedury chodzenia z ETAPU R3 (`OverworldLoop`, `AdvancePlayerSprite`,
/// `UpdatePlayerSprite`, `HandleLedges`, `_HandleMidJump`, `PrepareOAMData`, `RedrawRowOrColumn`).
const COLUMNS: &[&str] = &[
    "hJoyHeld",
    "hJoyPressed",
    "hJoyReleased",
    "hRandomAdd",
    "hRandomSub",
    "hSCX",
    "hSCY",
    "rSCX",
    "rSCY",
    "rBGP",
    "rOBP0",
    "rOBP1",
    "hRedrawRowOrColumnMode",
    "hRedrawRowOrColumnDest",
    "hRedrawRowOrColumnDest+1",
    "wCurMap",
    "wWalkCounter",
    "wYCoord",
    "wXCoord",
    "wYBlockCoord",
    "wXBlockCoord",
    "wPlayerDirection",
    "wPlayerMovingDirection",
    "wPlayerLastStopDirection",
    "wCheckFor180DegreeTurn",
    "wMiscFlags",
    "wMovementFlags",
    "wStatusFlags5",
    "wJoyIgnore",
    "wCurrentTileBlockMapViewPointer",
    "wCurrentTileBlockMapViewPointer+1",
    "wMapViewVRAMPointer",
    "wMapViewVRAMPointer+1",
    "wXOffsetSinceLastSpecialWarp",
    "wYOffsetSinceLastSpecialWarp",
    "wSimulatedJoypadStatesIndex",
    "wPlayerJumpingYScreenCoordsIndex",
    "wTileInFrontOfPlayer",
    "wStepCounter",
    "wSpritePlayerStateData1",
    "wSpritePlayerStateData1+1",
    "wSpritePlayerStateData1+2",
    "wSpritePlayerStateData1+3",
    "wSpritePlayerStateData1+4",
    "wSpritePlayerStateData1+5",
    "wSpritePlayerStateData1+6",
    "wSpritePlayerStateData1+7",
    "wSpritePlayerStateData1+8",
    "wSpritePlayerStateData1+9",
    "wSpritePlayerStateData1+10",
    "wSpritePlayerStateData1+11",
    "wSpritePlayerStateData1+12",
    "wSpritePlayerStateData2",
    "wSpritePlayerStateData2+2",
    "wSpritePlayerStateData2+3",
    "wSpritePlayerStateData2+4",
    "wSpritePlayerStateData2+5",
    "wSpritePlayerStateData2+6",
    "wSpritePlayerStateData2+7",
    "wSpritePlayerStateData2+14",
    "#wShadowOAMSprite00",
    "#wShadowOAMSprite36",
    "#wTileMap",
    "#tlo",
    // ETAP R4: warpy, połączenia, wczytanie mapy
    "wLastMap",
    "wDestinationWarpID",
    // hWarpDestinationMap ($FF8B) — bajt roboczy z 16 nazwami (m.in. hROMBankTemp z numerem banku ROM, którego port
    // nie ma); tylko w stanie startowym.
    "wNumberOfWarps",
    "wWarpedFromWhichWarp",
    "wWarpedFromWhichMap",
    "wCurMapTileset",
    "wCurMapHeight",
    "wCurMapWidth",
    "wCurrentMapHeight2",
    "wCurrentMapWidth2",
    "wCurMapConnections",
    "wMapBackgroundTile",
    "wIgnoreInputCounter",
    "wGrassTile",
    "wMapPalOffset",
    "wStatusFlags6",
    "wCurrentMapScriptFlags",
    "#wWarpEntries",
    "#wOverworldMap",
    // ETAP R5: tekst, okno, menu START, OPTION
    "hWY",
    "rWY",
    "hAutoBGTransferEnabled",
    "hAutoBGTransferPortion",
    // hDownArrowBlinkCount1/2 = $FF8B/$FF8C — bajty robocze wielu procedur (D37, hTextID); bez kolumn, tempo
    // migania ▼ widać w #wTileMap.
    "hFrameCounter",
    "wFontLoaded",
    "wLetterPrintingDelayFlags",
    "wOptions",
    "wTextDest",
    "wTextDest+1",
    "wCurrentMenuItem",
    "wLastMenuItem",
    "wMaxMenuItem",
    "wTopMenuItemX",
    "wTopMenuItemY",
    "wMenuCursorLocation",
    "wMenuCursorLocation+1",
    "wTileBehindCursor",
    "wBattleAndStartSavedMenuItem",
    "wOptionsTextSpeedCursorX",
    "wOptionsBattleAnimCursorX",
    "wOptionsBattleStyleCursorX",
    "wSpriteSetID",
    "#okno",
    // ETAP R6: wszystkie sprite'y (NPC) i całe OAM.
    "#wSpriteStateData1",
    "#wSpriteStateData2",
    "#wShadowOAM",
];

/// Dodatkowe kolumny nagrań od włączenia konsoli (`start wlaczenie`, ETAP R7a): rejestry LCD, cała pamięć obrazu
/// (kafelki, obie mapy tła, OAM) i zmienne intro, ekranu tytułowego i menu głównego.
const INTRO_COLUMNS: &[&str] = &[
    "rLCDC",
    "hAutoBGTransferDest",
    "hAutoBGTransferDest+1",
    "hDisableJoypadPolling",
    "hJoy5",
    "hJoy6",
    "hJoy7",
    "hTileAnimations",
    "wUpdateSpritesEnabled",
    "wOnSGB",
    "wCurOpponent",
    "wTitleMonSpecies",
    "wMoveDownSmallStarsOAMCount",
    "wIntroNidorinoBaseTile",
    "wBaseCoordX",
    "wBaseCoordY",
    "wPlayerCharacterOAMTile",
    "wStatusFlags7",
    "wElite4Flags",
    "wSaveFileStatus",
    "wCurPartySpecies",
    "wCurSpecies",
    "#wPlayerName",
    "#wRivalName",
    "#vChars0",
    "#vChars1",
    "#vChars2",
    "#vBGMap0",
    "#vBGMap1",
    "#oam",
    // ETAP R7b: przemowa Oaka, imiona, ekran wpisywania imienia, start nowej gry.
    "rWX",
    "wPlayerID",
    "wPlayerID+1",
    "wPlayerMoney",
    "wPlayerMoney+1",
    "wPlayerMoney+2",
    "wNumBoxItems",
    "wBoxItems",
    "wBoxItems+1",
    "wBoxItems+2",
    "wPartyCount",
    "wNumBagItems",
    "wDestinationMap",
    "wDefaultMap",
    "wMenuWatchedKeys",
    "wNamingScreenType",
    "wAlphabetCase",
    "wNamingScreenSubmitName",
    "wNamingScreenNameLength",
    "wNamingScreenLetter",
    "wAnimCounter",
    "wSpriteFlipped",
    "#wStringBuffer",
    "#wNameBuffer",
    // ETAP R8b: drużyna, Pokédex, startery.
    "#wPartyMons",
    "#wPartyMonOT",
    "#wPartyMonNicks",
    "#wPokedexOwned",
    "#wPokedexSeen",
    "wPlayerStarter",
    "wRivalStarter",
    "wPartySpecies",
];

/// Dodatkowe kolumny nagrań walki (`start walka`, ETAP R9a): zmienne walki i dzikich Pokémonów; `#etykieta:n`
/// = skrót `n` bajtów od etykiety. Razem z [`INTRO_COLUMNS`] (VRAM, LCD).
const BATTLE_COLUMNS: &[&str] = &[
    "wIsInBattle",
    "wBattleType",
    "wEnemyMonSpecies2",
    "wBattleMonSpecies2",
    "wCurEnemyLevel",
    "wBattleResult",
    "wNumRunAttempts",
    "wActionResultOrTookBattleTurn",
    "wPlayerMonNumber",
    "wWhichPokemon",
    "wFirstMonsNotOutYet",
    "wEscapedFromBattle",
    "wPartyGainExpFlags",
    "wPartyFoughtCurrentEnemyFlags",
    "wSavedTileAnimations",
    "wPlayerHPBarColor",
    "wEnemyHPBarColor",
    "wLowHealthAlarm",
    "wHPBarType",
    "hWhoseTurn",
    "hStartTileID",
    "wRepelRemainingSteps",
    "wNumberOfNoRandomBattleStepsLeft",
    "wGrassRate",
    "wWaterRate",
    "wStatusFlags2",
    "wStatusFlags4",
    "wAnimationID",
    "wForcePlayerToChooseMon",
    "wCriticalHitOrOHKO",
    "wMoveMissed",
    "wTextBoxID",
    "wDamage",
    "wDamage+1",
    "#wGrassMons:20",
    "#wWaterMons:20",
    "#wEnemyMonNick:11",
    "#wEnemyMon:36",
    "#wBattleMonNick:11",
    "#wBattleMon:29",
    "#wMiscBattleData:60",
    "#wPlayerMonUnmodifiedLevel:39",
    "#wBattleStatusData:24",
    "#wPlayerMoveNum:6",
    "#wEnemyMoveNum:6",
    // ETAP R20: torba, menu listy i użycie przedmiotu (mikstury w menu drużyny).
    "#wBagItems:41",
    "wListScrollOffset",
    "wMenuItemToSwap",
    "wBagSavedMenuItem",
    "wListCount",
    "wMaxItemQuantity",
    "wUsedItemOnWhichPokemon",
    "wPartyMenuTypeOrMessageID",
    "#wHPBarMaxHP:8",
    "wHPBarHPDifference+1",
    "hUILayoutFlags",
    // ETAP R21: łapanie — potrząśnięcia, złapany gatunek i pudełko PC (3 pierwsze miejsca).
    "wNumShakes",
    "wCapturedMonSpecies",
    "wBoxCount",
    "#wBoxSpecies:21",
    "#wBoxMons:99",
    "#wBoxMonOT:33",
    "#wBoxMonNicks:33",
    // ETAP R23: liczniki migania ▼ — wyrocznia liczby obrotów pętli menu i tekstu w klatce.
    "hDownArrowBlinkCount1",
    "hDownArrowBlinkCount2",
    // ETAP R24: walka z trenerem — drużyna przeciwnika, AI, nagroda, skrypt laboratorium i flagi zdarzeń.
    "wTrainerClass",
    "wTrainerNo",
    "wEnemyPartyCount",
    "#wEnemyPartySpecies:7",
    "#wEnemyMons:264",
    "#wEnemyMonNicks:66",
    "wEnemyMonPartyPos",
    "wAICount",
    "#wAmountMoneyWon:3",
    "wOaksLabCurScript",
    "#wEventFlags:320",
    // ETAP R25: trenerzy na mapie — krok skryptu mapy, nagłówek i zaczepiający trener.
    "wViridianForestCurScript",
    "wCurMapScript",
    "wTrainerHeaderFlagBit",
    "wEngagedTrainerClass",
    "wEngagedTrainerSet",
    "wSpriteIndex",
    // ETAP R26: paczka, Pokédex, mama — kroki skryptów Viridian City, Viridian Mart i Pallet Town.
    "wViridianCityCurScript",
    "wViridianMartCurScript",
    "wPalletTownCurScript",
    "wSavedNPCMovementDirections2Index",
    // ETAP R27: sklep i Pokédex — znacznik zakupu, wiersz listy Pokédexu, ostatni widziany gatunek.
    "wBoughtOrSoldItemInMart",
    "wPokedexNum",
    "wDexMaxSeenMon",
    // ETAP R37: Centrum Pokémon, przedmioty na mapie i ukryte, Itemfinder.
    "wLastBlackoutMap",
    "wPlayerCoins",
    "wPlayerCoins+1",
    "#wObtainedHiddenItemsFlags:16",
    "#wToggleableObjectFlags:32",
    // ETAP R38: komputery PC — przedmioty w PC, całe pudełko, menu PC i przenoszenie Pokémona.
    "#wNumBoxItems:102",
    "#wBoxCount:1122",
    "#wPartySpecies:7",
    "wCurrentBoxNum",
    "wParentMenuItem",
    "wPartyAndBillsPCSavedMenuItem",
    "wMonDataLocation",
    "wMoveMonType",
    "wNameListType",
    "#wLoadedMon:44",
    // ETAP R40: karta trenera (odznaki, ramki i rzędy `DrawBadges` — unia z `wWhichTownMapLocation`) i TOWN MAP.
    "wObtainedBadges",
    "#wBadgeNumberTile:20",
    "wTownMapSpriteBlinkingEnabled",
    // ETAP R41: ruchy pola (STRENGTH, CUT, głaz, warp lochu).
    "wStatusFlags1",
    "wCutTile",
    "wBoulderSpriteIndex",
    "wTileInFrontOfBoulderAndBoulderCollisionResult",
    "wDungeonWarpDestinationMap",
    "wWhichDungeonWarp",
    // ETAP R42: rower, Surf, lot i wędki.
    "wWalkBikeSurfState",
    "wWalkBikeSurfStateCopy",
    "wRodResponse",
    "wFlyAnimCounter",
    "wFlyAnimBirdSpriteImageIndex",
    // ETAP R43: wymiany z NPC, winda, podmiana bloków mapy.
    "#wInGameTradeGiveMonSpecies:38",
    "#wTradedPlayerMonSpecies:35",
    "#wCompletedInGameTradeFlags:2",
    "#wLinkEnemyTrainerName:11",
    "wTradedMonMovingRight",
    "wNewTileBlockID",
    "#wItemList:16",
    "#wElevatorWarpMaps:22",
    "wPokemonMansion1FCurScript",
    // ETAP R44: pomocnicy Oaka, strzałki Viridian Gym, menu tablicy w szkole.
    "wViridianGymCurScript",
    "hOaksAideResult",
    "hOaksAideNumMonsOwned",
    "#wOaksAideRewardItemName:13",
    "#wGymLeaderName:11",
    "wMenuItemOffset",
];

/// Bajty nagłówków połączeń porównywane w każdej klatce (bez `…ConnectionStripSrc` — adres ROM, którego port nie ma).
const CONNECTION_BYTES: &[u16] = &[0, 3, 4, 5, 6, 7, 8, 9, 10];

/// Zmienne zapisywane raz, w chwili `start` — z nich test buduje stan portu.
const START_STATE: &[&str] = &[
    // ETAP R7b: skrypt pokoju Reda (`RedsHouse2FDefaultScript` tylko przy nowej grze).
    "wRedsHouse2FCurScript",
    "wOptions",
    "wLetterPrintingDelayFlags",
    "wPartyCount",
    "wBattleAndStartSavedMenuItem",
    "wSpriteSetID",
    "wFontLoaded",
    "wLinkState",
    "hUILayoutFlags",
    "hClearLetterPrintingDelayFlags",
    "hAutoBGTransferDest",
    "hAutoBGTransferDest+1",
    "wDisableVBlankWYUpdate",
    "wPlayerName",
    "wPlayerName+1",
    "wPlayerName+2",
    "wPlayerName+3",
    "wPlayerName+4",
    "wPlayerName+5",
    "wPlayerName+6",
    "wPlayerName+7",
    "wPlayerName+8",
    "wPlayerName+9",
    "wPlayerName+10",
    "wRivalName",
    "wRivalName+1",
    "wRivalName+2",
    "wRivalName+3",
    "wRivalName+4",
    "wRivalName+5",
    "wRivalName+6",
    "wRivalName+7",
    "wRivalName+8",
    "wRivalName+9",
    "wRivalName+10",
    "wCurMap",
    "wCurMapTileset",
    "wCurMapHeight",
    "wCurMapWidth",
    "wYCoord",
    "wXCoord",
    "wYBlockCoord",
    "wXBlockCoord",
    "wCurrentTileBlockMapViewPointer",
    "wCurrentTileBlockMapViewPointer+1",
    "wMapViewVRAMPointer",
    "wMapViewVRAMPointer+1",
    "hSCX",
    "hSCY",
    "rSCX",
    "rSCY",
    "wWalkCounter",
    "wPlayerDirection",
    "wPlayerMovingDirection",
    "wPlayerLastStopDirection",
    "wCheckFor180DegreeTurn",
    "wMiscFlags",
    "wMovementFlags",
    "wStatusFlags2",
    "wStatusFlags3",
    "wStatusFlags4",
    "wStatusFlags5",
    "wStatusFlags6",
    "wStatusFlags7",
    "wJoyIgnore",
    "wUpdateSpritesEnabled",
    "wNumSprites",
    "wGrassTile",
    "wFontLoaded",
    "wWalkBikeSurfState",
    "wCurOpponent",
    "wNPCMovementScriptPointerTableNum",
    "wIsInBattle",
    "wSimulatedJoypadStatesIndex",
    "wOverrideSimulatedJoypadStatesMask",
    "wPlayerJumpingYScreenCoordsIndex",
    "wStepCounter",
    "wNumberOfNoRandomBattleStepsLeft",
    "wXOffsetSinceLastSpecialWarp",
    "wYOffsetSinceLastSpecialWarp",
    "wMapPalOffset",
    "wSafariZoneGameOver",
    "wTileInFrontOfPlayer",
    "wTilePlayerStandingOn",
    "wOutOfBattleBlackout",
    "hJoyHeld",
    "hJoyPressed",
    "hJoyReleased",
    "hJoyLast",
    "hRandomAdd",
    "hRandomSub",
    "hFrameCounter",
    "hSoftReset",
    "hRedrawRowOrColumnMode",
    "hRedrawRowOrColumnDest",
    "hRedrawRowOrColumnDest+1",
    "rBGP",
    "rOBP0",
    "rOBP1",
    "wPlayTimeHours",
    "wPlayTimeMaxed",
    "wPlayTimeMinutes",
    "wPlayTimeSeconds",
    "wPlayTimeFrames",
    "wLastMap",
    "wDestinationWarpID",
    "hWarpDestinationMap",
    "wStatusFlags1",
    "wCurrentMapScriptFlags",
    "wStandingOnWarpPadOrHole",
    "wWarpedFromWhichWarp",
    "wWarpedFromWhichMap",
    "wIgnoreInputCounter",
    // ETAP R9a: częstość spotkań (skrypty z `poke wGrassRate 0`; port wczytuje ją z mapy w `LoadWildData`).
    "wGrassRate",
];

/// Zdarzenia, których bajt flag trafia do stanu startowego (sprawdzane w kodzie: R3 — Safari, R8a — skrypt Pallet).
const START_EVENTS: &[&str] = &["EVENT_IN_SAFARI_ZONE", "EVENT_FOLLOWED_OAK_INTO_LAB"];

/// Bloki pamięci stanu startowego walki poza kolumnami (ETAP R9a): drużyna, torba, Pokédex, odznaki.
const BATTLE_START_MEMORY: &[(&str, u16)] =
    &[("wPartySpecies", 7), ("wNumBagItems", 42), ("wObtainedBadges", 1)];

/// Zmienne stanu startowego walki poza kolumnami (ETAP R9a): liczniki animacji wody i kwiatów.
const BATTLE_START_STATE: &[&str] = &["hMovingBGTilesCounter1", "wMovingBGTilesCounter2"];

/// Liczba bajtów stanu sprite'a gracza i bloków OAM (gracz, cień skoku) zapisywana w stanie startowym.
const SPRITE_STATE_LEN: u16 = 16;

/// Argumenty wiersza poleceń.
struct Args {
    /// Plik skryptu wejść.
    script: PathBuf,
    /// Plik wynikowy CSV.
    out: PathBuf,
    /// Katalog pokered (z ROM-em i `pokered.sym`).
    pokered: PathBuf,
    /// Plik diagnostyczny: adres przerwanego kodu (PC, bank ROM) w każdej nagranej klatce.
    pc: Option<PathBuf>,
    /// Co ile klatek zapisać obraz LCD emulatora do `zrzuty/emu/` (diagnostyka; katalog poza gitem).
    shots: u64,
    /// Diagnostyka: bajty RAM w nagranej klatce (`--ram K:$ADRES:DŁUGOŚĆ`).
    ram: Option<(usize, usize, u16, u16)>,
    /// Polecenie `pomiar` (ETAP R9m) zamiast `nagraj`.
    pomiar: bool,
}

/// Czyta argumenty `nagraj --skrypt … --out … [--pokered …]`.
fn parse_args() -> Result<Args, String> {
    let mut args = std::env::args().skip(1);
    let pomiar = match args.next().as_deref() {
        Some("nagraj") => false,
        Some("pomiar") => true,
        _ => {
            return Err("użycie: rustred-golden nagraj --skrypt PLIK.wej --out PLIK.csv [--pokered DIR] [--pc PLIK] \
                        [--zrzuty N] [--ram K1-K2:$ADRES:N]\n       rustred-golden pomiar --skrypt PRZYGOTOWANIE.wej \
                        --out PLIK.rs [--pokered DIR]"
                .into());
        }
    };
    let (mut script, mut out, mut pc, mut shots, mut ram) = (None, None, None, 0, None);
    let mut pokered = std::env::var_os("POKERED_DIR").map_or_else(|| PathBuf::from("pokered"), PathBuf::from);
    while let Some(flag) = args.next() {
        let value = args.next().ok_or_else(|| format!("brak wartości dla {flag}"))?;
        match flag.as_str() {
            "--skrypt" => script = Some(PathBuf::from(value)),
            "--out" => out = Some(PathBuf::from(value)),
            "--pokered" => pokered = PathBuf::from(value),
            "--pc" => pc = Some(PathBuf::from(value)),
            "--zrzuty" => shots = value.parse().map_err(|_| "--zrzuty: liczba klatek")?,
            "--ram" => {
                let parts: Vec<&str> = value.split(':').collect();
                let parsed = match parts.as_slice() {
                    [k, a, n] => {
                        let (from, to) = k.split_once('-').unwrap_or((k, k));
                        Some((
                            from.parse().ok(),
                            to.parse().ok(),
                            u16::from_str_radix(a.trim_start_matches('$'), 16).ok(),
                            n.parse().ok(),
                        ))
                    }
                    _ => None,
                };
                let Some((Some(from), Some(to), Some(a), Some(n))) = parsed else {
                    return Err("--ram K1[-K2]:$ADRES:DŁUGOŚĆ".into());
                };
                ram = Some((from, to, a, n));
            }
            _ => return Err(format!("nieznana opcja: {flag}")),
        }
    }
    Ok(Args {
        script: script.ok_or("brak --skrypt")?,
        out: out.ok_or("brak --out")?,
        pokered,
        pc,
        shots,
        ram,
        pomiar,
    })
}

/// Zamienia `etykieta[+n]` na adres.
fn resolve(symbols: &HashMap<String, SymAddress>, target: &str) -> Result<u16, String> {
    let (name, offset) = target.split_once('+').unwrap_or((target, "0"));
    let offset: u16 = offset
        .parse()
        .map_err(|_| format!("złe przesunięcie: {target}"))?;
    let base = match name {
        // Rejestry I/O nie są w pokered.sym (constants/hardware.inc).
        "rSCY" => 0xFF42,
        "rSCX" => 0xFF43,
        "rBGP" => 0xFF47,
        "rOBP0" => 0xFF48,
        "rOBP1" => 0xFF49,
        "rWY" => 0xFF4A,
        "rWX" => 0xFF4B,
        "rLCDC" => 0xFF40,
        _ => {
            symbols
                .get(name)
                .ok_or_else(|| format!("brak etykiety w pokered.sym: {name}"))?
                .address
        }
    };
    base.checked_add(offset)
        .ok_or_else(|| format!("adres poza zakresem: {target}"))
}

/// Zapis atomowy: plik tymczasowy w tym samym katalogu, potem `rename` (CWE-377).
fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = path
        .file_name()
        .ok_or("zła ścieżka wyjścia")?
        .to_string_lossy()
        .into_owned();
    let temp = dir.join(format!(".{name}.tmp"));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .map_err(|e| format!("{}: {e}", temp.display()))?;
    let written = file.write_all(text.as_bytes()).and_then(|()| file.sync_all());
    drop(file);
    if let Err(e) = written.and_then(|()| std::fs::rename(&temp, path)) {
        let _ = std::fs::remove_file(&temp);
        return Err(format!("{}: {e}", path.display()));
    }
    Ok(())
}

/// Plan nagrania: kolumny na klatkę ([`COLUMNS`], bajty nagłówków połączeń) i stan startowy ([`START_STATE`],
/// stan sprite'a gracza, bloki OAM, wpisy warpów, bajty flag zdarzeń).
#[allow(clippy::too_many_lines)] // jedna lista adresów planu i kolumn
fn build_plan(
    symbols: &HashMap<String, SymAddress>,
    consts: &rustred_asm::consts::Constants,
    power_on: bool,
    battle: bool,
    full: bool,
) -> Result<RecordPlan, String> {
    let mut plan = RecordPlan {
        init: resolve(symbols, "Init")?,
        loaded_rom_bank: resolve(symbols, "hLoadedROMBank")?,
        overworld_loop: resolve(symbols, "OverworldLoop")?,
        walk_counter: resolve(symbols, "wWalkCounter")?,
        movement_flags: resolve(symbols, "wMovementFlags")?,
        // `Random`: push hl/de/bc (3 bajty) + `farcall Random_` (ld b, n; ld hl, nn; call — 8 bajtów).
        random_done: resolve(symbols, "Random")?.wrapping_add(11),
        update_sprites: resolve(symbols, "_UpdateSprites")?,
        update_sprites_skip: resolve(symbols, "_UpdateSprites.skipSprite")?,
        current_sprite_offset: resolve(symbols, "hCurrentSpriteOffset")?,
        delay_frame: resolve(symbols, "DelayFrame")?,
        draw_tile_block_return: resolve(symbols, "LoadCurrentMapView.rowInnerLoop")?.wrapping_add(8),
        load_current_map_view: (
            resolve(symbols, "LoadCurrentMapView")?,
            resolve(symbols, "AdvancePlayerSprite")?,
        ),
        random_vars: (resolve(symbols, "hRandomAdd")?, resolve(symbols, "hRandomSub")?),
        calc_stat: (
            resolve(symbols, "CalcStat")?,
            resolve(symbols, "AddEnemyMonToPlayerParty")?,
        ),
        joypad: (
            resolve(symbols, "Joypad")?,
            resolve(symbols, "_Joypad")?,
            resolve(symbols, "PrintLetterDelay.checkButtons")?,
            resolve(symbols, "PrintLetterDelay.buttonsNotPressed")?,
        ),
        ..RecordPlan::default()
    };
    let intro: &[&str] = if power_on || battle { INTRO_COLUMNS } else { &[] };
    let battle_columns: &[&str] = if battle { BATTLE_COLUMNS } else { &[] };
    for column in COLUMNS.iter().chain(intro).chain(battle_columns) {
        let source = match *column {
            "#wPlayerName" => emu::Source::Name(resolve(symbols, "wPlayerName")?),
            "#wRivalName" => emu::Source::Name(resolve(symbols, "wRivalName")?),
            "#wStringBuffer" => emu::Source::Name(resolve(symbols, "wStringBuffer")?),
            "#wNameBuffer" => emu::Source::Name(resolve(symbols, "wNameBuffer")?),
            "#wPartyMons" => emu::Source::Hash(resolve(symbols, "wPartyMons")?, 6 * 44),
            "#wPartyMonOT" => emu::Source::Hash(resolve(symbols, "wPartyMonOT")?, 6 * 11),
            "#wPartyMonNicks" => emu::Source::Hash(resolve(symbols, "wPartyMonNicks")?, 6 * 11),
            "#wPokedexOwned" => emu::Source::Hash(resolve(symbols, "wPokedexOwned")?, 19),
            "#wPokedexSeen" => emu::Source::Hash(resolve(symbols, "wPokedexSeen")?, 19),
            "#vChars0" => emu::Source::Hash(0x8000, 0x800),
            "#vChars1" => emu::Source::Hash(0x8800, 0x800),
            "#vChars2" => emu::Source::Hash(0x9000, 0x800),
            "#vBGMap0" => emu::Source::Hash(0x9800, 0x400),
            "#vBGMap1" => emu::Source::Hash(0x9C00, 0x400),
            "#oam" => emu::Source::Hash(0xFE00, 0xA0),
            "#wShadowOAMSprite00" => emu::Source::Hash(resolve(symbols, "wShadowOAMSprite00")?, 16),
            "#wShadowOAMSprite36" => emu::Source::Hash(resolve(symbols, "wShadowOAMSprite36")?, 16),
            "#wTileMap" => emu::Source::Hash(resolve(symbols, "wTileMap")?, 360),
            "#wWarpEntries" => emu::Source::Hash(resolve(symbols, "wWarpEntries")?, 128),
            "#wOverworldMap" => emu::Source::Hash(resolve(symbols, "wOverworldMap")?, 1300),
            "#tlo" => emu::Source::BgWindow,
            "#okno" => emu::Source::WindowMap,
            "#wSpriteStateData1" => emu::Source::Hash(resolve(symbols, "wSpriteStateData1")?, 256),
            "#wSpriteStateData2" => emu::Source::Hash(resolve(symbols, "wSpriteStateData2")?, 256),
            "#wShadowOAM" => emu::Source::Hash(resolve(symbols, "wShadowOAM")?, 160),
            name => match name.strip_prefix('#').and_then(|n| n.split_once(':')) {
                Some((label, len)) => emu::Source::Hash(
                    resolve(symbols, label)?,
                    len.parse().map_err(|_| format!("zła długość kolumny: {name}"))?,
                ),
                None => emu::Source::Byte(resolve(symbols, name)?),
            },
        };
        plan.columns.push(((*column).to_owned(), source));
    }
    for header in [
        "wNorthConnectionHeader",
        "wSouthConnectionHeader",
        "wWestConnectionHeader",
        "wEastConnectionHeader",
    ] {
        for offset in CONNECTION_BYTES {
            let name = format!("{header}+{offset}");
            let address = resolve(symbols, &name)?;
            plan.columns.push((name, emu::Source::Byte(address)));
        }
    }
    let mut state_names: Vec<String> = START_STATE.iter().map(|s| (*s).to_owned()).collect();
    for base in [
        "wSpritePlayerStateData1",
        "wSpritePlayerStateData2",
        "wShadowOAMSprite00",
        "wShadowOAMSprite36",
    ] {
        state_names.extend((0..SPRITE_STATE_LEN).map(|i| format!("{base}+{i}")));
    }
    // Pozostałości poprzednich map: LoadMapHeader nadpisuje tylko wpisy nowej mapy (jak w oryginale).
    state_names.extend((0..128).map(|i| format!("wWarpEntries+{i}")));
    // ETAP R6: NPC w chwili `start` (status, odliczanie, pozycje, przesunięcia od startu) i obiekty przełączane.
    for (base, len) in [
        ("wSpriteStateData1", 256),
        ("wSpriteStateData2", 256),
        ("wMapSpriteData", 32),
        ("wMapSpriteExtraData", 32),
        ("wToggleableObjectFlags", 32),
        ("wToggleableObjectList", 33),
        ("wTownVisitedFlag", 2),
        ("wShadowOAM", 160),
    ] {
        let first = if base.starts_with("wSpriteStateData") {
            16
        } else {
            0
        };
        state_names.extend((first..len).map(|i| format!("{base}+{i}")));
    }
    state_names.push("wNPCMovementScriptSpriteOffset".to_owned());
    state_names.push("hTilePlayerStandingOn".to_owned());
    for event in START_EVENTS {
        let index = consts.require(event).map_err(|e| e.to_string())?;
        state_names.push(format!("wEventFlags+{}", index / 8));
    }
    if battle {
        // ETAP R9a: stan startowy walki = każda kolumna-bajt i każdy blok skrótu (port nie odtwarza drogi do
        // Route 1: drużyny, Pokédexu, VRAM); cała VRAM i OAM jako bloki pamięci.
        for (name, source) in &plan.columns {
            match source {
                emu::Source::Byte(_) if !state_names.contains(name) => state_names.push(name.clone()),
                emu::Source::Hash(address, len) => plan.start_memory.push((*address, *len)),
                emu::Source::Name(address) => plan.start_memory.push((*address, 11)),
                _ => {}
            }
        }
        plan.start_memory.push((0x8000, 0x2000));
        plan.start_memory.push((0xFE00, 0xA0));
        for (label, len) in BATTLE_START_MEMORY {
            plan.start_memory.push((resolve(symbols, label)?, *len));
        }
        for name in BATTLE_START_STATE {
            if !state_names.iter().any(|n| n == name) {
                state_names.push((*name).to_owned());
            }
        }
    }
    if full {
        // ETAP R29 (`start pelny`): cała WRAM i HRAM jako stan startowy — zapis gry kopiuje do SRAM ~5 KiB WRAM,
        // więc port musi mieć każdy bajt jak emulator; kolumna SRAM danych gry (sGameData … sMainDataCheckSum).
        plan.start_memory.push((0xC000, 0x2000));
        plan.start_memory.push((0xFF80, 0x7F));
        plan.columns
            .push(("#sGameData".to_owned(), emu::Source::Sram(0x2598, 0xF8C)));
        // ETAP R38: banki 2 i 3 — pudełka PC z sumami kontrolnymi.
        plan.columns
            .push(("#sBoxes".to_owned(), emu::Source::Sram(0x4000, 0x4000)));
    }
    for name in state_names {
        let address = resolve(symbols, &name)?;
        plan.start_state.push((name, address));
    }

    Ok(plan)
}

/// ETAP R9b1: dopisuje do trace'u etykietę (także lokalną) i rejestry HL, BC i DE oraz przesunięcie PC od etykiety (BC,
/// DE i `+N` od ETAPU R11) kodu, który VBlank przerwał poza `DelayFrame` (`# pc K: Etykieta $HL $BC $DE +N`) —
/// wyrocznia miejsc `work_vblank_at` w porcie.
fn add_vblank_labels(
    trace: &mut TraceFile,
    symbols: &HashMap<String, SymAddress>,
    pcs: &[(u8, u16, u16, u16, u16)],
) {
    let mut labels: Vec<(u8, u16, &str)> = symbols
        .iter()
        .filter(|(_, a)| a.address < 0x8000)
        .map(|(name, a)| {
            (
                if a.address < 0x4000 { 0 } else { a.bank },
                a.address,
                name.as_str(),
            )
        })
        .collect();
    // ETAP R24: przy wspólnym adresie wygrywa ostatnia etykieta — końce danych (`…End`, np. `TheEndGfxEnd` przed
    // `PrintStatusAilment`) idą na początek, żeby wskazać kod.
    labels.sort_unstable_by_key(|&(b, a, name)| (b, a, !name.ends_with("End"), name));
    let mut keys: Vec<usize> = trace.sprite_interrupts.iter().map(|e| e.0).collect();
    // ETAP R25: VBlank w `DelayFrame` przed `halt` (praca skończyła się tuż po przerwaniu) — `DelayFrame` czeka
    // na następny VBlank; port w testach dokłada wtedy klatkę.
    if let (Ok(delay), Ok(halt)) = (
        resolve(symbols, "DelayFrame"),
        resolve(symbols, "DelayFrame.halt"),
    ) {
        keys.extend(
            pcs.iter()
                .enumerate()
                .filter(|(_, (_, pc, ..))| (delay..=halt).contains(pc))
                .map(|(key, _)| key),
        );
        keys.sort_unstable();
    }
    keys.dedup();
    for key in keys {
        let Some(&(bank, pc, hl, bc, de)) = pcs.get(key) else {
            continue;
        };
        if pc >= 0x8000 {
            continue;
        }
        let bank = if pc < 0x4000 { 0 } else { bank };
        let at = labels.partition_point(|&(b, a, _)| (b, a) <= (bank, pc));
        if let Some(&(b, start, name)) = at.checked_sub(1).and_then(|i| labels.get(i))
            && b == bank
        {
            trace.vblank_labels.push((key, name.to_owned(), hl));
            trace.vblank_regs.push((key, bc, de, pc.wrapping_sub(start)));
        }
    }
}

/// Główna praca: wczytanie, emulacja, zapis.
#[allow(clippy::too_many_lines)] // kolejne kroki narzędzia jedno po drugim (od ETAPU R29 także `start pelny`)
fn run() -> Result<String, String> {
    let args = parse_args()?;
    let script_text = String::from_utf8(
        rustred_asm::fs::read_regular_file(&args.script, FileKind::Asm.limit()).map_err(|e| e.to_string())?,
    )
    .map_err(|_| "skrypt nie jest w UTF-8".to_owned())?;
    let script = Script::parse(&script_text).map_err(|e| format!("{}: {e}", args.script.display()))?;

    let dir = PokeredDir::open(&args.pokered).map_err(|e| e.to_string())?;
    let rom = dir
        .read("pokered.gbc", FileKind::Rom)
        .map_err(|e| e.to_string())?;
    let expected = dir
        .read_text("roms.sha1", FileKind::Asm)
        .map_err(|e| e.to_string())?
        .lines()
        .find(|l| l.ends_with("*pokered.gbc"))
        .and_then(|l| l.split_whitespace().next().map(str::to_owned))
        .ok_or("brak pokered.gbc w roms.sha1")?;
    let actual = sha1::sha1_hex(&rom);
    if actual != expected {
        return Err(format!(
            "SHA-1 ROM-u {actual} ≠ {expected} z roms.sha1 — zbuduj pokered (`make red`)"
        ));
    }
    let symbols = read_sym(
        &dir.read_text("pokered.sym", FileKind::Sym)
            .map_err(|e| e.to_string())?,
    );
    let consts = load_constants(&dir).map_err(|e| e.to_string())?;

    let event_address = |name: &str| -> Result<(u16, u8), String> {
        let index = consts.require(name).map_err(|e| e.to_string())?;
        let index = u16::try_from(index).map_err(|_| format!("zły numer zdarzenia: {name}"))?;
        Ok((
            resolve(&symbols, &format!("wEventFlags+{}", index / 8))?,
            1 << (index % 8),
        ))
    };

    let plan = build_plan(
        &symbols,
        &consts,
        script.power_on(),
        script.battle(),
        script.full(),
    )?;
    if args.pomiar {
        return pomiar(&args, &dir, &rom, &script, &plan, &symbols, &consts);
    }
    let mut emulator = Emulator::new(&rom)?;
    emulator.shot_every = args.shots;
    emulator.ram_dump = args.ram;
    let mut pcs = Vec::new();
    let trace = emulator.run(
        &script,
        &plan,
        |target| resolve(&symbols, target),
        event_address,
        &mut pcs,
    )?;
    let mut trace = trace;
    add_vblank_labels(&mut trace, &symbols, &pcs);
    if let Some(path) = &args.pc {
        let mut text =
            String::from("# klatka,bank,pc — adres powrotu przerwanego kodu na wejściu do VBlank\n");
        for (frame, (bank, pc, _, _, _)) in pcs.iter().enumerate() {
            let _ = writeln!(text, "{frame},{bank:02X},{pc:04X}");
        }
        write_atomic(path, &text)?;
    }
    let trace = TraceFile {
        origin: format!(
            "{}, ROM SHA-1 {actual}, boytacean 0.15.0",
            args.script
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
        ),
        ..trace
    };
    write_atomic(&args.out, &trace.to_csv())?;
    if !emulator.shots.is_empty() {
        let dir = Path::new("zrzuty/emu");
        std::fs::create_dir_all(dir).map_err(|e| format!("zrzuty/emu: {e}"))?;
        for (frame, gray) in &emulator.shots {
            write_gray_png(&dir.join(format!("{frame:06}.png")), gray, 160)?;
        }
        // Arkusz nagranej części: po 8 obrazów w wierszu, w kolejności klatek.
        let recorded: Vec<_> = emulator
            .shots
            .iter()
            .filter(|(frame, _)| *frame > emulator.start_frame)
            .collect();
        let rows = recorded.len().div_ceil(8);
        let mut sheet = vec![255_u8; rows * 144 * 8 * 160];
        for (i, (_, gray)) in recorded.iter().enumerate() {
            let (cx, cy) = ((i % 8) * 160, (i / 8) * 144);
            for (y, line) in gray.as_chunks::<160>().0.iter().enumerate() {
                let start = (cy + y) * 8 * 160 + cx;
                if let Some(dst) = sheet.get_mut(start..start + 160) {
                    dst.copy_from_slice(line);
                }
            }
        }
        write_gray_png(&dir.join("arkusz.png"), &sheet, 8 * 160)?;
    }
    Ok(format!(
        "zapisano {} ({} klatek)",
        args.out.display(),
        trace.rows.len()
    ))
}

/// `rustred-golden pomiar` (ETAP R9m, D66): przygotowanie ze skryptu (do `start walka` — gracz przed trawą), potem
/// dla każdego gatunku ten sam stan, trawa i drużyna z tym gatunkiem, spotkanie i wypuszczenie Pokémona; wynik —
/// tabele czasów w Ruście (przerwania VBlank w obrazku z przodu, z tyłu i w krzyku).
fn pomiar(
    args: &Args,
    dir: &PokeredDir,
    rom: &[u8],
    script: &Script,
    plan: &emu::RecordPlan,
    symbols: &HashMap<String, SymAddress>,
    consts: &rustred_asm::consts::Constants,
) -> Result<String, String> {
    if !script.battle() {
        return Err("pomiar: skrypt musi kończyć przygotowanie poleceniem `start walka`".into());
    }
    let commands: Vec<_> = script
        .commands
        .iter()
        .take_while(|c| **c != rustred_core::golden::Command::StartBattle)
        .cloned()
        .chain([rustred_core::golden::Command::StartBattle])
        .collect();
    let prep = Script { commands };
    let event = |name: &str| -> Result<(u16, u8), String> {
        let index = u16::try_from(consts.require(name).map_err(|e| e.to_string())?)
            .map_err(|_| format!("zły numer zdarzenia: {name}"))?;
        Ok((
            resolve(symbols, &format!("wEventFlags+{}", index / 8))?,
            1 << (index % 8),
        ))
    };
    let mut emulator = Emulator::new(rom)?;
    emulator.run(&prep, plan, |t| resolve(symbols, t), event, &mut Vec::new())?;
    let state = emulator.save_state()?;
    let back = symbols.get("LoadMonBackPic").ok_or("brak LoadMonBackPic")?;
    let points = emu::MeasurePoints {
        front: resolve(symbols, "LoadMonFrontSprite")?,
        cry: resolve(symbols, "PlayCry")?,
        back: (back.bank, back.address),
        delay_frame: resolve(symbols, "DelayFrame")?,
        loaded_rom_bank: resolve(symbols, "hLoadedROMBank")?,
    };
    let data = rustred_asm::intro::load_intro_data(dir, consts).map_err(|e| e.to_string())?;
    let grass = resolve(symbols, "wGrassRate")?;
    let party_species = resolve(symbols, "wPartySpecies")?;
    let party_mon = resolve(symbols, "wPartyMons")?;
    let mut rows = Vec::new();
    let mut failed = Vec::new();
    for pic in &data.mon_pics {
        emulator.load_state(&state)?;
        emulator.poke(grass, 255);
        for slot in 0..10_u16 {
            emulator.poke(grass + 1 + slot * 2, 5);
            emulator.poke(grass + 2 + slot * 2, pic.species);
        }
        emulator.poke(party_species, pic.species);
        emulator.poke(party_mon, pic.species);
        let m = emulator.measure(&points, 3000)?;
        if m.iter().any(Option::is_none) {
            failed.push(pic.name.clone());
        }
        rows.push((pic.name.clone(), m));
    }
    rows.sort();
    let value = |v: Option<u8>| v.map_or_else(|| "0".to_owned(), |v| v.to_string());
    let mut text = String::from(
        "//! Czasy obrazków i krzyków wszystkich gatunków zmierzone w emulatorze (ETAP R9m, D49, D66):\n\
         //! `rustred-golden pomiar --skrypt crates/core/tests/golden/dziki_ucieczka.wej --out …` (walka z dzikim\n\
         //! Pokémonem na Route 1, muzyka walki). Plik generowany — nie edytować ręcznie.\n\n",
    );
    for (title, column, name) in [
        (
            "Przerwania VBlank w dekompresji obrazka z przodu w walce (`LoadMonFrontSprite` do `CopyVideoData`).",
            0,
            "BATTLE_UNCOMPRESS_FRAMES",
        ),
        (
            "Przerwania VBlank w `LoadMonBackPic` (dekompresja, `ScaleSpriteByTwo`, `InterlaceMergeSpriteBuffers`).",
            2,
            "BACK_UNCOMPRESS_FRAMES",
        ),
        (
            "Przerwania VBlank w `PlayCry` przeciwnika (`PrintBeginningBattleText`, do końca `WaitForSoundToFinish`).",
            1,
            "ENEMY_CRY_FRAMES",
        ),
        (
            "Przerwania VBlank w `PlayCry` Pokémona gracza (`SendOutMon`, do `PrintEmptyString`).",
            3,
            "SEND_OUT_CRY_FRAMES",
        ),
    ] {
        let _ = writeln!(text, "/// {title}");
        let _ = writeln!(text, "pub const {name}: &[(&str, u8)] = &[");
        for (species, m) in &rows {
            let _ = writeln!(text, "    (\"{species}\", {}),", value(m[column]));
        }
        text.push_str("];\n\n");
    }
    write_atomic(&args.out, &format!("{}\n", text.trim_end()))?;
    Ok(format!(
        "zapisano {} ({} gatunków; niepełne pomiary: {})",
        args.out.display(),
        rows.len(),
        if failed.is_empty() {
            "brak".to_owned()
        } else {
            failed.join(", ")
        }
    ))
}

/// Zapisuje obraz o szerokości `width` w odcieniach szarości (diagnostyka `--zrzuty`; obraz gry — tylko do `zrzuty/`, poza gitem).
fn write_gray_png(path: &Path, gray: &[u8], width: u32) -> Result<(), String> {
    let mut bytes = Vec::new();
    {
        let height = u32::try_from(gray.len()).map_err(|e| e.to_string())? / width;
        let mut encoder = png::Encoder::new(&mut bytes, width, height);
        encoder.set_color(png::ColorType::Grayscale);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer.write_image_data(gray).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

fn main() -> ExitCode {
    match run() {
        Ok(message) => {
            #[allow(clippy::print_stdout)] // narzędzie wiersza poleceń: wynik na stdout
            {
                println!("{message}");
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            let clean: String = message
                .chars()
                .map(|c| if c.is_control() { '?' } else { c })
                .collect();
            #[allow(clippy::print_stderr)] // komunikat błędu dla użytkownika
            {
                eprintln!("błąd: {clean}");
            }
            ExitCode::FAILURE
        }
    }
}
