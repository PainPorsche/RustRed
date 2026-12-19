//! `home/overworld.asm`: mapa bloków i widok ekranu (`LoadTileBlockMap`, `DrawTileBlock`, `LoadCurrentMapView`)
//! oraz chodzenie po mapie (`OverworldLoop`, `JoypadOverworld`, `CollisionCheckOnLand`, `AdvancePlayerSprite`).

use crate::engine::overworld::ledges::handle_ledges;
use crate::engine::overworld::player_animations::handle_mid_jump_;
use crate::engine::overworld::player_state::get_tile_and_coords_in_front_of_player;
use crate::exec::GameResult;
use crate::home::fade::load_gb_pal;
use crate::home::hidden_events::check_for_hidden_event_or_bookshelf_or_card_key_door;
use crate::home::joypad::joypad;
use crate::home::npc_movement::is_player_character_being_controlled_by_game;
use crate::home::overworld_maps::{
    ConnectionHeader, Next, check_map_connections, check_warps_collision, check_warps_no_collision,
    enter_map, extra_warp_check, leaves_map_without_connection, run_map_script,
};
use crate::home::text_script::display_text_id;
use crate::home::update_sprites::update_sprites;
use crate::home::vblank::{delay_frame, vblank_interrupt};
use crate::hw::{
    BIT_FACE_PLAYER, BIT_LEDGE_OR_FISHING, BIT_SCRIPTED_MOVEMENT_STATE, BIT_SEEN_BY_TRAINER, BIT_SPINNING,
    BIT_STANDING_ON_WARP, BIT_TRAINER_BATTLE, BIT_TURNING, BIT_UNKNOWN_5_2, BIT_WARP_FROM_CUR_SCRIPT,
    BIT_WILD_ENCOUNTER_COOLDOWN, PAD_A, PAD_B, PAD_CTRL_PAD, PAD_DOWN, PAD_LEFT, PAD_RIGHT, PAD_START,
    PAD_UP, PLAYER_DIR_DOWN, PLAYER_DIR_LEFT, PLAYER_DIR_RIGHT, PLAYER_DIR_UP, REDRAW_COL, REDRAW_ROW,
    SPRITE_FACING_DOWN, SPRITE_FACING_RIGHT, SPRITE_FACING_UP, sprite1,
};
use crate::mem::{
    BLOCK_HEIGHT, BLOCK_WIDTH, Gb, MAP_BORDER, SCREEN_BLOCK_HEIGHT, SCREEN_BLOCK_WIDTH, SCREEN_HEIGHT,
    SCREEN_WIDTH, SURROUNDING_WIDTH, W_OVERWORLD_MAP,
};

/// Adres w `wOverworldMap` lewego górnego bloku widoku dla pozycji (`x`, `y`) na mapie o szerokości `width`.
///
/// # Źródło asm
/// `macros/coords.asm` → makro `event_displacement`:
/// `wOverworldMap + 7 + width + (width + 6) × (y >> 1) + (x >> 1)` (liczone przy asemblacji w `warp_event`/`fly_warp`).
///
/// # Zgodność ze sprzętem
/// Widok 6×5 bloków zaczyna się 2 bloki w lewo i 2 w górę od bloku gracza, więc lewy górny kafelek ekranu to
/// kafelek mapy (2X − 8, 2Y − 8). Wynik obcięty do 16 bitów jak `dw`.
///
/// # Uproszczenia
/// Brak.
#[must_use]
pub fn event_displacement(width: u8, x: u8, y: u8) -> u16 {
    let width = u32::from(width);
    let offset = 7 + width + (width + 6) * u32::from(y >> 1) + u32::from(x >> 1);
    // `dw` zapisuje młodsze 16 bitów (zamierzone obcięcie, jak przy asemblacji).
    (u32::from(W_OVERWORLD_MAP).wrapping_add(offset) & 0xFFFF) as u16
}

/// Wypełnia `wOverworldMap` blokiem obramowania, wpisuje do środka bloki bieżącej mapy, a w ramkę paski map
/// sąsiednich.
///
/// # Źródło asm
/// `home/overworld.asm` → `LoadTileBlockMap` (`.backgroundTileLoop`, `.rowLoop`, `.northConnection` …
/// `.eastConnection`), `LoadNorthSouthConnectionsTileMap`, `LoadEastWestConnectionsTileMap`.
///
/// # Zgodność ze sprzętem
/// Układ bufora jak w oryginale: szerokość wiersza `wCurMapWidth + 6`, mapa od wiersza 3 i kolumny 3. Paski:
/// kolejność północ, południe, zachód, wschód; północ/południe — 3 wiersze po `length` bloków, zachód/wschód —
/// `length` wierszy po 3 bloki; źródło przesuwa się o szerokość sąsiedniej mapy. Dane z nagłówków
/// `wNorthConnectionHeader` … (`LoadMapHeader`).
///
/// # Uproszczenia
/// Samo przejście na sąsiednią mapę (`CheckMapConnections`) jest poza zakresem. Mapa większa niż bufor (w oryginale
/// pisze poza `wOverworldMapEnd`) jest obcinana do bufora; blok spoza danych sąsiedniej mapy (w oryginale dalsze
/// bajty ROM-u) to 0 (D28); `…ConnectionStripSrc` to w porcie przesunięcie w blokach, nie adres ROM. Zwraca `false`,
/// gdy w danych nie ma mapy `wCurMap`.
pub fn load_tile_block_map(gb: &mut Gb) -> bool {
    fill_overworld_background(gb);
    copy_map_blocks_and_strips(gb)
}

/// Pierwsza część `LoadTileBlockMap` (`.backgroundTileLoop`): cały `wOverworldMap` blokiem obramowania.
pub fn fill_overworld_background(gb: &mut Gb) {
    let background = gb.wram.map_background_tile;
    gb.wram.overworld_map.fill(background);
}

/// Druga część `LoadTileBlockMap` (`.rowLoop`, paski połączeń); `false`, gdy nie ma mapy `wCurMap` w danych.
pub fn copy_map_blocks_and_strips(gb: &mut Gb) -> bool {
    let data = gb.data.clone();
    let Some(map) = data.map(gb.wram.cur_map) else {
        return false;
    };
    let width = usize::from(gb.wram.cur_map_width);
    let height = usize::from(gb.wram.cur_map_height);
    let stride = width + MAP_BORDER * 2;
    let start = stride * MAP_BORDER + MAP_BORDER;
    // hMapStride ($FF8B, ten sam bajt co hPreviousTileset)
    gb.hram.warp_destination_map = gb.wram.cur_map_width.wrapping_add(6);
    for row in 0..height {
        let Some(source) = map.blocks.get(row * width..row * width + width) else {
            break;
        };
        let dest = start + row * stride;
        if let Some(target) = gb.wram.overworld_map.get_mut(dest..dest + width) {
            target.copy_from_slice(source);
        }
    }
    // .northConnection … .eastConnection: nagłówki z WRAM (LoadMapHeader), kolejność N, S, W, E.
    for index in 0..4 {
        let header = ConnectionHeader::read(gb, index);
        if header.map == 0xFF {
            continue;
        }
        let Some(neighbour) = data.map(header.map) else {
            continue;
        };
        let (rows, columns) = if index < 2 {
            (MAP_BORDER, usize::from(header.strip_length))
        } else {
            (usize::from(header.strip_length), MAP_BORDER)
        };
        // hNorthSouthConnectionStripWidth / hEastWestConnectedMapWidth — znów bajt $FF8B
        gb.hram.warp_destination_map = if index < 2 {
            header.strip_length
        } else {
            header.width
        };
        // `…ConnectionStripSrc` to w ROM-ie adres bloków sąsiada; port liczy przesunięcie z danych mapy (ETAP R29:
        // nagłówki wczytane z `.sav` zawierają adresy ROM-u Game Boya, port nie zna adresów ROM-u).
        let direction = [
            crate::data::ConnectionDirection::North,
            crate::data::ConnectionDirection::South,
            crate::data::ConnectionDirection::West,
            crate::data::ConnectionDirection::East,
        ]
        .get(index)
        .copied();
        let mut source = map
            .connections
            .iter()
            .find(|c| Some(c.direction) == direction && c.map == header.map)
            .map_or(usize::from(header.strip_src), |c| usize::from(c.source));
        let mut dest = usize::from(header.strip_dest.wrapping_sub(W_OVERWORLD_MAP));
        for _ in 0..rows {
            for i in 0..columns {
                let block = neighbour.blocks.get(source + i).copied().unwrap_or(0);
                if let Some(slot) = gb.wram.overworld_map.get_mut(dest + i) {
                    *slot = block;
                }
            }
            source += usize::from(header.width);
            dest += stride;
        }
    }
    true
}

/// Rozpisuje blok `block` (4×4 kafelki) do `wSurroundingTiles` od indeksu `dest`.
///
/// # Źródło asm
/// `home/overworld.asm` → `DrawTileBlock` (`wTilesetBlocksPtr + block × 16`, 4 wiersze po 4 kafelki,
/// skok o `SURROUNDING_WIDTH`).
///
/// # Uproszczenia
/// Numer bloku spoza zestawu bloków w oryginale czyta dalsze bajty ROM-u; tu kafelki dostają wartość 0.
fn draw_tile_block(gb: &mut Gb, block: u8, dest: usize) {
    let tiles = gb
        .data
        .tileset(gb.wram.cur_map_tileset)
        .and_then(|t| t.blocks.get(usize::from(block)).copied())
        .unwrap_or([0; 16]);
    for row in 0..BLOCK_HEIGHT {
        let at = dest + row * SURROUNDING_WIDTH;
        if let (Some(target), Some(source)) = (
            gb.wram.surrounding_tiles.get_mut(at..at + BLOCK_WIDTH),
            tiles.get(row * BLOCK_WIDTH..row * BLOCK_WIDTH + BLOCK_WIDTH),
        ) {
            target.copy_from_slice(source);
        }
    }
}

/// Buduje widok ekranu: 6×5 bloków z `wOverworldMap` do `wSurroundingTiles`, potem 20×18 kafelków do `wTileMap`.
///
/// # Źródło asm
/// `home/overworld.asm` → `LoadCurrentMapView` (`.rowLoop`, `.adjustForYCoordWithinTileBlock`,
/// `.adjustForXCoordWithinTileBlock`, `.copyToVisibleAreaBuffer`).
///
/// # Zgodność ze sprzętem
/// Początek widoku z `wCurrentTileBlockMapViewPointer`; `wYBlockCoord` = 1 przesuwa o 2 wiersze kafelków,
/// `wXBlockCoord` = 1 o 2 kolumny — dokładnie jak w asm.
///
/// # Uproszczenia
/// Wskaźnik spoza `wOverworldMap` (w oryginale czytałby inną pamięć WRAM) daje blok 0.
pub fn load_current_map_view(gb: &mut Gb) {
    let stride = usize::from(gb.wram.cur_map_width) + MAP_BORDER * 2;
    let base = usize::from(
        gb.wram
            .current_tile_block_map_view_pointer
            .wrapping_sub(W_OVERWORLD_MAP),
    );
    for block_row in 0..SCREEN_BLOCK_HEIGHT {
        for block_col in 0..SCREEN_BLOCK_WIDTH {
            let block = gb
                .wram
                .overworld_map
                .get(base + block_row * stride + block_col)
                .copied()
                .unwrap_or(0);
            let dest = block_row * BLOCK_HEIGHT * SURROUNDING_WIDTH + block_col * BLOCK_WIDTH;
            draw_tile_block(gb, block, dest);
        }
    }
    let mut source = 0;
    if gb.wram.y_block_coord != 0 {
        source += SURROUNDING_WIDTH * 2;
    }
    if gb.wram.x_block_coord != 0 {
        source += BLOCK_WIDTH / 2;
    }
    for row in 0..SCREEN_HEIGHT {
        let from = source + row * SURROUNDING_WIDTH;
        let to = row * SCREEN_WIDTH;
        if let (Some(src), Some(dst)) = (
            gb.wram.surrounding_tiles.get(from..from + SCREEN_WIDTH),
            gb.wram.tile_map.get_mut(to..to + SCREEN_WIDTH),
        ) {
            dst.copy_from_slice(src);
        }
    }
}

/// [`load_current_map_view`] z możliwym VBlank (tylko w testach, z wyroczni `# pc`): w `DrawTileBlock` albo w kopii
/// widoku do `wTileMap` (`.rowLoop2`/`.rowInnerLoop2`; DE = kafelek celu, przy PC = `.rowInnerLoop2` + 2 już
/// zapisany) — dalsze kafelki dostają nowy widok
/// dopiero po przerwaniu (ETAP R39: `ItemUseReloadOverworldData`).
///
/// # Źródło asm
/// Jak [`load_current_map_view`].
pub async fn load_current_map_view_split(gb: &mut Gb) {
    crate::home::update_sprites::work_vblank_at(gb, "DrawTileBlock", false).await;
    let before = gb.wram.tile_map;
    load_current_map_view(gb);
    if let Some(split) = view_copy_split(gb) {
        let after = gb.wram.tile_map;
        if let (Some(dst), Some(src)) = (gb.wram.tile_map.get_mut(split..), before.get(split..)) {
            dst.copy_from_slice(src);
        }
        crate::home::update_sprites::work_vblank(gb, false).await;
        gb.wram.tile_map = after;
    }
}

/// Przerwania `VBlank` w `LoadCurrentMapView` z listy przerwań widoku golden trace'u (D57); przy włączonym
/// `hAutoBGTransferEnabled` (ETAP R44) z częściową kopią `wTileMap` przed pierwszym z nich (`before_view` = widok
/// sprzed kopii).
async fn view_interrupt_vblanks(gb: &mut Gb, before_view: &[u8; 360]) {
    // Pierwsze przerwanie: wywołanie zaczęło się w tej klatce (n ≥ 1); kolejne: ta sama kopia (n = 0).
    let mut continued = false;
    loop {
        let row = gb.trace.as_ref().map_or(usize::MAX, |t| t.rows.len());
        let found = gb.view_interrupts.as_mut().and_then(|list| {
            list.iter()
                .position(|&(r, n)| r == row && (n == 0) == continued)
                .map(|i| list.remove(i))
        });
        if found.is_none() {
            break;
        }
        // ETAP R44: przy włączonym `hAutoBGTransferEnabled` (po okienku z obrazkiem) VBlank przenosi
        // `wTileMap` do mapy okna — część kafelków za miejscem przerwania ma jeszcze stary widok.
        let full = (!continued && gb.hram.auto_bg_transfer_enabled != 0)
            .then(|| view_copy_split(gb))
            .flatten()
            .map(|split| {
                let after = gb.wram.tile_map;
                if let (Some(dst), Some(src)) = (gb.wram.tile_map.get_mut(split..), before_view.get(split..))
                {
                    dst.copy_from_slice(src);
                }
                after
            });
        vblank_interrupt(gb).await;
        if let Some(after) = full {
            gb.wram.tile_map = after;
        }
        continued = true;
    }
}

/// Indeks kafelka `wTileMap`, przed którym VBlank przerwał kopię widoku w `LoadCurrentMapView` (wyrocznia `# pc`:
/// `.rowLoop2`/`.rowInnerLoop2`/`.noCarry3`, DE = kafelek celu; przy `.rowInnerLoop2` + 2 kafelek pod DE już
/// zapisany); `None` poza kopią.
fn view_copy_split(gb: &Gb) -> Option<usize> {
    crate::home::update_sprites::oracle(gb).and_then(|(label, _, regs)| {
        let copy = label.starts_with("LoadCurrentMapView.rowInnerLoop2")
            || label.starts_with("LoadCurrentMapView.rowLoop2")
            || label.starts_with("LoadCurrentMapView.noCarry3");
        let written = u16::from(label == "LoadCurrentMapView.rowInnerLoop2");
        copy.then(|| {
            regs.map(|(_, de, pc)| {
                let de = if pc == 2 { de.wrapping_add(written) } else { de };
                usize::from(de.wrapping_sub(crate::home::text::coord(0, 0)))
            })
        })
        .flatten()
    })
}

/// Pętla chodzenia po mapie: dwie klatki na iterację, przyciski, obrót w miejscu, kolizje, krok.
///
/// # Źródło asm
/// `home/overworld.asm` → `OverworldLoop` / `OverworldLoopLessDelay` (`.moveAhead`, `.moveAhead2`,
/// `.noDirectionButtonsPressed`, `.handleDirectionButtonPress`, `.holdIntermediateDirectionLoop`,
/// `.noDirectionChange`, `.displayDialogue`, `.checkForOpponent`, liczenie kroków po `AdvancePlayerSprite`).
///
/// # Zgodność ze sprzętem
/// - Każda iteracja zaczyna się od dwóch `DelayFrame` i `LoadGBPal`; krok to 8 wywołań `AdvancePlayerSprite`
///   po 2 piksele = 16 klatek. Obrót o 180° z postoju zajmuje jedną iterację bez ruchu (`wCheckFor180DegreeTurn`).
/// - Kolizja: gracz stoi, ale kierunek i animacja chodzenia w miejscu idą dalej (`UpdateSprites` przed
///   `CollisionCheckOnLand`).
/// - Skok z półki: `HandleMidJump` w każdej iteracji, symulowane przyciski (`JoypadOverworld`), jedna klatka
///   na kopię grafiki cienia i `Delay3` na końcu — liczby klatek zgodne z golden trace'em Route 1.
///
/// # Uproszczenia
/// Poza zakresem ETAPU R3 (późniejsze etapy), opisane też w `docs/etapy/ETAP-R3.md`:
/// - skrypty map (`RunMapScript`), teksty i menu START (`DisplayTextID`; A i START wykonują wszystko do
///   `DisplayTextID`), ukryte obiekty (`CheckForHiddenEventOrBookshelfOrCardKeyDoor` — traktowane jak „nic”),
///   tabliczki (`wNumSigns` poza modelem = 0),
/// - warpy (`CheckWarpsNoCollision`, `CheckWarpsCollision`, `ExtraWarpCheck`, `WarpFound2`, lot), połączenia map
///   (`CheckMapConnections`; zamiast nich brzeg mapy działa jak ściana — patrz [`collision_check_on_land`]),
/// - walki (`NewBattle` → `InitBattle`: zawsze „bez walki”), Safari (`SafariZoneCheck`, `SafariZoneCheckSteps`),
///   Surf (`CollisionCheckOnWater`), strzałki
///   (`LoadSpinnerArrowTiles` — od ETAPU R44), dźwięk kolizji.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`] z `Joypad` (A+B+START+SELECT).
pub async fn overworld_loop(gb: &mut Gb) -> GameResult {
    run_overworld(gb, Next::OverworldLoop).await
}

/// Pętla chodzenia od etykiety `next`: `EnterMap` (wczytanie mapy, potem dwie klatki), `OverworldLoop` (dwie
/// klatki) albo `OverworldLoopLessDelay` (jedna klatka).
///
/// # Źródło asm
/// `home/overworld.asm` → `EnterMap`, `OverworldLoop`, `OverworldLoopLessDelay` (skoki `jp` z procedur warpów
/// i połączeń map).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`] z `Joypad`.
pub async fn run_overworld(gb: &mut Gb, mut next: Next) -> GameResult {
    // Czy krok zaczął się po pełnym sprawdzeniu kolizji (klatka „lag” w `AdvancePlayerSprite`).
    let mut lag = false;
    loop {
        if next == Next::EnterMap {
            enter_map(gb).await;
        }
        delay_frame(gb).await;
        if next != Next::LessDelay {
            delay_frame(gb).await;
        }
        next = overworld_iteration(gb, &mut lag).await?;
    }
}

/// Jedna iteracja `OverworldLoop` od `LoadGBPal` do skoku z powrotem do pętli, do `EnterMap` albo do
/// `OverworldLoopLessDelay`.
///
/// # Źródło asm
/// `home/overworld.asm` → `OverworldLoopLessDelay` od `call LoadGBPal`.
#[allow(clippy::too_many_lines)] // jedna iteracja `OverworldLoop` z asm
async fn overworld_iteration(gb: &mut Gb, lag: &mut bool) -> GameResult<Next> {
    {
        load_gb_pal(gb);
        if gb.wram.movement_flags & (1 << BIT_LEDGE_OR_FISHING) != 0 {
            handle_mid_jump_(gb).await?; // HandleMidJump: farjp _HandleMidJump
        }
        if gb.wram.walk_counter != 0 {
            // .moveAhead (ETAP R44: `LoadSpinnerArrowTiles` przy `BIT_SPINNING`)
            if gb.wram.movement_flags & (1 << BIT_SPINNING) != 0 {
                crate::engine::overworld::spinners::load_spinner_arrow_tiles(gb).await;
            }
            crate::home::update_sprites::update_sprites_split(gb).await;
        } else {
            // Narzędzia launchera (#16, #17+, #18) — tylko gdy gracz stoi i gra nie steruje nim sama.
            if gb.wram.joy_ignore == 0
                && gb.wram.simulated_joypad_states_index == 0
                && !is_player_character_being_controlled_by_game(gb)
            {
                match gb.port.take_request() {
                    Some(crate::port::HostRequest::WildBattle) => {
                        if crate::tools::force_wild_encounter(gb)
                            && crate::engine::battle::core::init_battle_common(gb).await?
                        {
                            return battle_occurred(gb).await;
                        }
                    }
                    Some(crate::port::HostRequest::NextGrass) => crate::tools::next_grass(gb),
                    Some(crate::port::HostRequest::NextTrainer) => crate::tools::next_trainer(gb),
                    Some(crate::port::HostRequest::SaveGame) => {
                        // #2 Zapisz grę (ETAP R29): `SaveGameData` bez menu, praca od początku klatki.
                        let mut clock = crate::engine::menus::save::WorkClock::new(
                            crate::engine::menus::save::HOST_SAVE_FIRST_VBLANK,
                            crate::engine::menus::save::SAVE_VBLANK_PERIOD,
                        );
                        crate::engine::menus::save::save_game_data_with(gb, &mut clock).await;
                    }
                    Some(crate::port::HostRequest::LoadGame) => {
                        // #3 Wczytaj grę (ETAP R29): jak CONTINUE z menu głównego.
                        if crate::engine::menus::save::host_load_game(gb).await? {
                            return Ok(Next::EnterMap);
                        }
                    }
                    Some(crate::port::HostRequest::EditorRead) => {
                        // #19 edytor save'ów (ETAP R31): migawka bez zmiany pamięci gry.
                        gb.port.editor_snapshot(crate::tools::editor_snapshot(gb));
                    }
                    Some(crate::port::HostRequest::EditorWrite) => {
                        if let Some(sram) = gb.port.take_editor_write() {
                            match crate::tools::editor_apply(gb, &sram) {
                                Ok(()) => gb.port.log("[EDYTOR] Zmiany zapisane w działającej grze."),
                                Err(blad) => gb.port.log(&format!("[EDYTOR] Odrzucono zmiany: {blad}.")),
                            }
                        }
                        gb.port.editor_snapshot(crate::tools::editor_snapshot(gb));
                    }
                    Some(crate::port::HostRequest::StoryStep(n)) => {
                        // Kolejka kroków gry (ETAP R32): po teleporcie wejście na mapę jak po warpie.
                        if crate::story::story_step(gb, usize::from(n)) {
                            return Ok(Next::EnterMap);
                        }
                    }
                    None => {}
                }
            }
            joypad_overworld(gb).await?;
            gb.wram.status_flags3 &= !(1 << BIT_WARP_FROM_CUR_SCRIPT);
            if gb.wram.status_flags6 & ((1 << crate::hw::BIT_FLY_WARP) | (1 << crate::hw::BIT_DUNGEON_WARP))
                != 0
            {
                // ETAP R39: Escape Rope; ETAP R41: DIG, TELEPORT i dziury w lochach; ETAP R42: lot.
                handle_fly_warp_or_dungeon_warp(gb).await;
                return Ok(Next::EnterMap);
            }
            if gb.wram.cur_opponent != 0 {
                // ETAP R24: trener wybrany przez skrypt mapy (np. rywal w laboratorium) — `.newBattle`.
                return opponent_battle(gb).await;
            }
            let buttons = if gb.wram.status_flags5 & (1 << BIT_SCRIPTED_MOVEMENT_STATE) != 0 {
                gb.hram.joy_held
            } else {
                gb.hram.joy_pressed
            };
            if buttons & PAD_START != 0 {
                gb.hram.text_id = 0; // TEXT_START_MENU
                display_dialogue(gb).await?;
                return check_for_opponent(gb).await;
            }
            if buttons & PAD_A != 0 {
                if gb.wram.status_flags5 & (1 << BIT_UNKNOWN_5_2) != 0 {
                    no_direction_buttons_pressed(gb).await;
                    return Ok(Next::OverworldLoop);
                }
                if is_player_character_being_controlled_by_game(gb) {
                    return check_for_opponent(gb).await;
                }
                check_for_hidden_event_or_bookshelf_or_card_key_door(gb).await?;
                if gb.hram.item_already_found == 0 {
                    return Ok(Next::OverworldLoop);
                }
                is_sprite_or_sign_in_front_of_player(gb);
                if gb.hram.text_id != 0 {
                    display_dialogue(gb).await?;
                    return check_for_opponent(gb).await;
                }
                return Ok(Next::OverworldLoop);
            }
            let held = gb.hram.joy_held;
            let (direction, y_step, x_step) = if held & PAD_DOWN != 0 {
                (PLAYER_DIR_DOWN, Some(1), None)
            } else if held & PAD_UP != 0 {
                (PLAYER_DIR_UP, Some(0xFF), None)
            } else if held & PAD_LEFT != 0 {
                (PLAYER_DIR_LEFT, None, Some(0xFF))
            } else if held & PAD_RIGHT != 0 {
                (PLAYER_DIR_RIGHT, None, Some(1))
            } else {
                no_direction_buttons_pressed(gb).await;
                return Ok(Next::OverworldLoop);
            };
            if let Some(step) = y_step {
                gb.wram.set_spr1(sprite1::Y_STEP_VECTOR, step);
            }
            if let Some(step) = x_step {
                gb.wram.set_spr1(sprite1::X_STEP_VECTOR, step);
            }
            // .handleDirectionButtonPress
            gb.wram.player_direction = direction;
            if gb.wram.status_flags5 & (1 << BIT_SCRIPTED_MOVEMENT_STATE) == 0
                && gb.wram.check_for_180_degree_turn != 0
                && gb.wram.player_last_stop_direction != direction
            {
                hold_intermediate_direction(gb);
                if new_battle(gb).await? {
                    return battle_occurred(gb).await;
                }
                return Ok(Next::OverworldLoop);
            }
            // .noDirectionChange
            gb.wram.player_moving_direction = gb.wram.player_direction;
            crate::home::update_sprites::update_sprites_split(gb).await;
            // Model kosztu klatki (D32): pełne sprawdzenie kolizji (bez skoku i symulowanych przycisków), co najmniej
            // jeden NPC na mapie (UpdateSprites) i widok — razem więcej niż klatka.
            *lag = gb.wram.movement_flags & (1 << BIT_LEDGE_OR_FISHING) == 0
                && gb.wram.simulated_joypad_states_index == 0
                && gb.wram.num_sprites > 0;
            if gb.wram.walk_bike_surf_state == 2 {
                // .surfing (ETAP R42)
                if collision_check_on_water(gb).await {
                    return Ok(Next::OverworldLoop);
                }
            } else if collision_check_on_land(gb).await {
                if gb.wram.movement_flags & (1 << BIT_STANDING_ON_WARP) == 0 {
                    return Ok(Next::OverworldLoop);
                }
                if extra_warp_check(gb) {
                    return Ok(check_warps_collision(gb).await);
                }
                return Ok(Next::OverworldLoop);
            }
            gb.wram.walk_counter = 8;
        }
        // .moveAhead2
        gb.wram.misc_flags &= !(1 << BIT_TURNING);
        if gb.wram.walk_bike_surf_state == 1 && gb.wram.movement_flags & (1 << BIT_LEDGE_OR_FISHING) == 0 {
            do_bike_speedup(gb, *lag).await;
        }
        advance_player_sprite(gb, *lag).await;
        if gb.wram.walk_counter != 0 {
            return Ok(check_map_connections(gb).await); // „ta kontrola chyba nigdy się nie uda” (komentarz w asm)
        }
        // krok skończony: liczenie kroków
        if gb.wram.status_flags5 & (1 << BIT_SCRIPTED_MOVEMENT_STATE) == 0 {
            gb.wram.step_counter = gb.wram.step_counter.wrapping_sub(1);
            if gb.wram.status_flags2 & (1 << BIT_WILD_ENCOUNTER_COOLDOWN) != 0 {
                gb.wram.number_of_no_random_battle_steps_left =
                    gb.wram.number_of_no_random_battle_steps_left.wrapping_sub(1);
                if gb.wram.number_of_no_random_battle_steps_left == 0 {
                    gb.wram.status_flags2 &= !(1 << BIT_WILD_ENCOUNTER_COOLDOWN);
                }
            }
        }
        if gb.r8(crate::ram::W_IS_IN_BATTLE) != 0 {
            return check_warps_no_collision(gb).await;
        }
        crate::engine::events::poison::apply_out_of_battle_poison_damage(gb).await?;
        if gb.r8(crate::ram::W_OUT_OF_BATTLE_BLACKOUT) != 0 {
            handle_black_out(gb).await;
            return Ok(Next::EnterMap);
        }
        // .newBattle
        let battle = new_battle(gb).await?;
        gb.wram.movement_flags &= !(1 << BIT_STANDING_ON_WARP);
        if battle {
            return battle_occurred(gb).await;
        }
        check_warps_no_collision(gb).await
    }
}

/// `.checkForOpponent`: po tekście albo menu START walka, gdy skrypt wybrał przeciwnika (`wCurOpponent`), inaczej
/// powrót do `OverworldLoop`.
///
/// # Źródło asm
/// `home/overworld.asm` → `OverworldLoopLessDelay.checkForOpponent`.
///
/// # Errors
/// Soft reset w walce.
async fn check_for_opponent(gb: &mut Gb) -> GameResult<Next> {
    if gb.wram.cur_opponent != 0 {
        return opponent_battle(gb).await;
    }
    Ok(Next::OverworldLoop)
}

/// `.newBattle` z wybranym przeciwnikiem: `NewBattle`, zerowanie `BIT_STANDING_ON_WARP`, po walce
/// `.battleOccurred`, bez walki `CheckWarpsNoCollision`.
///
/// # Źródło asm
/// `home/overworld.asm` → `OverworldLoopLessDelay.newBattle`.
///
/// # Errors
/// Soft reset w walce.
async fn opponent_battle(gb: &mut Gb) -> GameResult<Next> {
    let battle = new_battle(gb).await?;
    gb.wram.movement_flags &= !(1 << BIT_STANDING_ON_WARP);
    if battle {
        return battle_occurred(gb).await;
    }
    check_warps_no_collision(gb).await
}

/// Walka po kroku albo obrocie (trener albo dziki Pokémon); `false` w lochu po warpie, przy ruchu sterowanym
/// przez grę i przy wyłączonych walkach.
///
/// # Źródło asm
/// `home/overworld.asm` → `NewBattle` (`BIT_ON_DUNGEON_WARP`, `IsPlayerCharacterBeingControlledByGame`,
/// `BIT_NO_BATTLES`, `farjp InitBattle`).
///
/// # Errors
/// Soft reset w walce.
async fn new_battle(gb: &mut Gb) -> GameResult<bool> {
    if gb.wram.status_flags3 & (1 << crate::hw::BIT_ON_DUNGEON_WARP) != 0
        || is_player_character_being_controlled_by_game(gb)
        || gb.wram.status_flags4 & (1 << crate::hw::BIT_NO_BATTLES) != 0
    {
        return Ok(false);
    }
    crate::engine::battle::core::init_battle(gb).await
}

/// Po walce: kasuje flagi trenera, oznacza mapę do ponownego wczytania i — gdy drużyna żyje (albo to laboratorium
/// Oaka) — po 10 klatkach wraca przez `EnterMap`; po porażce skrypt mapy z `wIsInBattle = $FF` i `HandleBlackOut`.
///
/// # Źródło asm
/// `home/overworld.asm` → `OverworldLoopLessDelay.battleOccurred` (`.notCinnabarGym`, `.noFaintCheck`,
/// `.allPokemonFainted`).
///
/// # Errors
/// Soft reset w skrypcie mapy.
async fn battle_occurred(gb: &mut Gb) -> GameResult<Next> {
    gb.wram.status_flags3 &= !(1 << BIT_TALKED_TO_TRAINER);
    gb.wram.status_flags7 &= !(1 << crate::hw::BIT_TRAINER_BATTLE);
    gb.wram.current_map_script_flags |=
        1 << crate::hw::BIT_CUR_MAP_LOADED_1 | 1 << crate::hw::BIT_CUR_MAP_LOADED_2;
    gb.hram.joy_held = 0;
    if gb.wram.cur_map == crate::hw::CINNABAR_GYM {
        gb.wram.set_event(EVENT_2A7, true);
    }
    gb.wram.status_flags4 |= 1 << crate::hw::BIT_BATTLE_OVER_OR_BLACKOUT;
    if gb.wram.cur_map != crate::hw::OAKS_LAB {
        let alive = (0..u16::from(gb.wram.party_count)).any(|i| {
            let at = usize::from(i) * 44;
            gb.wram
                .party_mons
                .get(at + 1..at + 3)
                .is_some_and(|hp| hp != [0, 0])
        });
        if !alive {
            gb.w8(crate::ram::W_IS_IN_BATTLE, 0xFF);
            crate::home::overworld_maps::run_map_script(gb).await?;
            handle_black_out(gb).await;
            return Ok(Next::EnterMap);
        }
    }
    // ETAP R19: po długim końcu walki (doświadczenie dla dwóch Pokémonów) VBlank wypada przed `DelayFrames`
    // (`.noFaintCheck`; w testach z wyroczni `# pc`, w grze bez).
    crate::home::update_sprites::work_vblank_at(gb, "OverworldLoopLessDelay", false).await;
    crate::home::delay::delay_frames(gb, 10).await;
    Ok(Next::EnterMap)
}

/// Porażka (wszystkie Pokémony omdlałe): ściemnienie, wyciszenie muzyki, połowa pieniędzy, leczenie i warp do
/// `wLastBlackoutMap`; dalej `EnterMap` (komunikat „blacked out” wypisała już walka).
///
/// # Źródło asm
/// `home/overworld.asm` → `HandleBlackOut` (`GBFadeOutToBlack`, `StopMusic` z `$08`,
/// `res BIT_BATTLE_OVER_OR_BLACKOUT`, `ResetStatusAndHalveMoneyOnBlackout`, `PrepareForSpecialWarp`,
/// `PlayDefaultMusicFadeOutCurrent`, `jp SpecialEnterMap`).
///
/// # Uproszczenia
/// Muzyka nie gra (`PlayDefaultMusicFadeOutCurrent` pominięte, wyciszenie tylko jako czas).
async fn handle_black_out(gb: &mut Gb) {
    crate::home::fade::gb_fade_out_to_black(gb).await;
    crate::home::audio::stop_music(gb, 8).await;
    gb.wram.status_flags4 &= !(1 << crate::hw::BIT_BATTLE_OVER_OR_BLACKOUT);
    crate::engine::events::black_out::reset_status_and_halve_money_on_blackout(gb);
    crate::engine::overworld::special_warps::prepare_for_special_warp(gb).await;
    crate::engine::menus::main_menu::special_enter_map_prepare(gb).await;
}

/// Warp lotu albo lochu: zerowanie stanu walki i roweru, animacja wyjścia, warp specjalny i wejście na mapę.
///
/// # Źródło asm
/// `home/overworld.asm` → `HandleFlyWarpOrDungeonWarp` (`LeaveMapAnim`, `PrepareForSpecialWarp`,
/// `jp SpecialEnterMap`).
async fn handle_fly_warp_or_dungeon_warp(gb: &mut Gb) {
    crate::home::update_sprites::update_sprites_split(gb).await;
    crate::home::palettes::delay3(gb).await;
    gb.w8(crate::ram::W_BATTLE_RESULT, 0);
    gb.w8(W_WALK_BIKE_SURF_STATE, 0);
    gb.w8(crate::ram::W_IS_IN_BATTLE, 0);
    gb.wram.map_pal_offset = 0;
    gb.wram.status_flags6 |= 1 << crate::hw::BIT_FLY_OR_DUNGEON_WARP;
    gb.wram.status_flags6 &= !(1 << crate::engine::battle::consts::BIT_ALWAYS_ON_BIKE);
    crate::engine::overworld::player_animations::leave_map_anim(gb).await;
    crate::engine::overworld::special_warps::prepare_for_special_warp(gb).await;
    crate::engine::menus::main_menu::special_enter_map_prepare(gb).await;
}

/// `wWalkBikeSurfState` ($D700).
const W_WALK_BIKE_SURF_STATE: u16 = 0xD700;

/// `wStatusFlags3`, bit `BIT_TALKED_TO_TRAINER`.
const BIT_TALKED_TO_TRAINER: u8 = 6;
/// `EVENT_2A7` (Cinnabar Gym po walce).
const EVENT_2A7: u16 = 0x2A7;

/// `.noDirectionButtonsPressed`: koniec obrotu, zapamiętanie kierunku zatrzymania.
///
/// # Źródło asm
/// `home/overworld.asm` → `OverworldLoop.noDirectionButtonsPressed`.
async fn no_direction_buttons_pressed(gb: &mut Gb) {
    gb.wram.misc_flags &= !(1 << BIT_TURNING);
    crate::home::update_sprites::update_sprites_split(gb).await;
    gb.wram.check_for_180_degree_turn = 1;
    let moving = gb.wram.player_moving_direction;
    if moving != 0 {
        gb.wram.player_last_stop_direction = moving;
        gb.wram.player_moving_direction = 0;
    }
}

/// Obrót o 180° z postoju: pośredni kierunek (praktycznie niewidoczny), `BIT_TURNING`, nowy kierunek ruchu.
///
/// # Źródło asm
/// `home/overworld.asm` → `OverworldLoop` od `swap a` do `.holdIntermediateDirectionLoop` (komentarz w asm:
/// pośredni kierunek nie zdąży się pokazać, bo VBlank go nie widzi).
fn hold_intermediate_direction(gb: &mut Gb) {
    let combined = (gb.wram.player_last_stop_direction << 4) | gb.wram.player_direction;
    let intermediate = match combined {
        x if x == (PLAYER_DIR_DOWN << 4) | PLAYER_DIR_UP => Some(PLAYER_DIR_LEFT),
        x if x == (PLAYER_DIR_UP << 4) | PLAYER_DIR_DOWN => Some(PLAYER_DIR_RIGHT),
        x if x == (PLAYER_DIR_RIGHT << 4) | PLAYER_DIR_LEFT => Some(PLAYER_DIR_DOWN),
        x if x == (PLAYER_DIR_LEFT << 4) | PLAYER_DIR_RIGHT => Some(PLAYER_DIR_UP),
        _ => None,
    };
    if let Some(direction) = intermediate {
        gb.wram.player_moving_direction = direction;
    }
    gb.wram.misc_flags |= 1 << BIT_TURNING;
    gb.wram.check_for_180_degree_turn = 0; // dec [hl] / jr nz — do zera
    gb.wram.player_moving_direction = gb.wram.player_direction;
}

/// `.displayDialogue`: menu START albo tekst tabliczki/ukrytego obiektu przez `DisplayTextID`.
///
/// # Źródło asm
/// `home/overworld.asm` → `OverworldLoop.displayDialogue` (`predef GetTileAndCoordsInFrontOfPlayer`,
/// `UpdateSprites`, `BIT_TURNING`/`BIT_SEEN_BY_TRAINER`, `wTilePlayerStandingOn = lda_coord 8, 9`,
/// `call DisplayTextID`).
///
/// # Uproszczenia
/// `wEnteringCableClub` (Cable Club) i `.checkForOpponent` (walki) — późniejsze etapy.
///
/// # Errors
/// Soft reset z `Joypad`.
async fn display_dialogue(gb: &mut Gb) -> GameResult {
    get_tile_and_coords_in_front_of_player(gb);
    update_sprites(gb);
    if gb.wram.misc_flags & ((1 << BIT_TURNING) | (1 << BIT_SEEN_BY_TRAINER)) != 0 {
        return Ok(());
    }
    gb.wram.tile_player_standing_on = gb.wram.tile(8, 9).unwrap_or(0);
    Box::pin(display_text_id(gb)).await
}

/// Czyta przyciski w pętli chodzenia, z wymuszonym „w dół” na Cycling Road i symulowanymi przyciskami.
///
/// # Źródło asm
/// `home/overworld.asm` → `JoypadOverworld` (`.notForcedDownwards`, `.doneSimulating`).
///
/// # Zgodność ze sprzętem
/// Zeruje wektory kroku gracza, woła `Joypad`; symulowane stany czytane od końca (`wSimulatedJoypadStatesEnd +
/// indeks`); stan 0 zeruje też `hJoyPressed/Released`. Po ostatnim stanie czyści symulację i maskę bitów
/// `wMovementFlags` jak w asm.
///
/// # Uproszczenia
/// `RunMapScript`: ruch skryptowy i skrypty przeniesionych map ([`run_map_script`]).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn joypad_overworld(gb: &mut Gb) -> GameResult {
    gb.wram.set_spr1(sprite1::Y_STEP_VECTOR, 0);
    gb.wram.set_spr1(sprite1::X_STEP_VECTOR, 0);
    run_map_script(gb).await?;
    joypad(gb).await?;
    if gb.wram.status_flags7 & (1 << BIT_TRAINER_BATTLE) == 0
        && Some(gb.wram.cur_map) == route17(gb)
        && gb.hram.joy_held & (PAD_CTRL_PAD | PAD_B | PAD_A) == 0
    {
        gb.hram.joy_held = PAD_DOWN;
    }
    if gb.wram.status_flags5 & (1 << BIT_SCRIPTED_MOVEMENT_STATE) == 0 {
        return Ok(());
    }
    if gb.wram.override_simulated_joypad_states_mask & gb.hram.joy_held != 0 {
        return Ok(());
    }
    let index = gb.wram.simulated_joypad_states_index.wrapping_sub(1);
    gb.wram.simulated_joypad_states_index = index;
    if index == 0xFF {
        // .doneSimulating
        gb.wram.unused_override_simulated_joypad_states_index = 0;
        gb.wram.simulated_joypad_states_index = 0;
        gb.wram.simulated_joypad_states[0] = 0;
        gb.wram.joy_ignore = 0;
        gb.hram.joy_held = 0;
        gb.wram.movement_flags &=
            (1 << BIT_SPINNING) | (1 << BIT_LEDGE_OR_FISHING) | (1 << 5) | (1 << 4) | (1 << 3);
        gb.wram.status_flags5 &= !(1 << BIT_SCRIPTED_MOVEMENT_STATE);
        return Ok(());
    }
    let state = gb
        .wram
        .simulated_joypad_states
        .get(usize::from(index))
        .copied()
        .unwrap_or(0);
    gb.hram.joy_held = state;
    if state == 0 {
        gb.hram.joy_pressed = 0;
        gb.hram.joy_released = 0;
    }
    Ok(())
}

/// Numer mapy `ROUTE_17` (Cycling Road) z danych.
fn route17(gb: &Gb) -> Option<u8> {
    gb.data.map_by_label("Route17").map(|m| m.id)
}

/// Czy przed graczem jest sprite NPC w zasięgu `range` pikseli; ustawia `wPlayerDirection` i `hTextID`.
///
/// # Źródło asm
/// `home/overworld.asm` → `IsSpriteInFrontOfPlayer` (`range` = $10) / `IsSpriteInFrontOfPlayer2` (`range` w `d`).
///
/// # Zgodność ze sprzętem
/// Pozycja gracza na ekranie ($3C, $40) ± zasięg w kierunku `FACINGDIRECTION`; `wPlayerDirection` ustawiany
/// zawsze (efekt uboczny jak w oryginale). Znaleziony NPC dostaje `BIT_FACE_PLAYER`, `hTextID` = numer sprite'a.
///
/// # Uproszczenia
/// Brak (bez NPC na mapie pętla nic nie znajduje).
pub fn is_sprite_in_front_of_player(gb: &mut Gb, range: u8) {
    let (mut b, mut c) = (0x3C_u8, 0x40_u8);
    let direction = match gb.wram.spr1(sprite1::FACING_DIRECTION) {
        SPRITE_FACING_UP => {
            b = b.wrapping_sub(range);
            PLAYER_DIR_UP
        }
        SPRITE_FACING_DOWN => {
            b = b.wrapping_add(range);
            PLAYER_DIR_DOWN
        }
        SPRITE_FACING_RIGHT => {
            c = c.wrapping_add(range);
            PLAYER_DIR_RIGHT
        }
        _ => {
            c = c.wrapping_sub(range);
            PLAYER_DIR_LEFT
        }
    };
    gb.wram.player_direction = direction;
    let count = gb.wram.num_sprites;
    let mut offset: u8 = 0x10;
    for e in 1..=count {
        let w = &gb.wram;
        if w.spr1(offset) != 0
            && w.spr1(offset.wrapping_add(sprite1::IMAGE_INDEX)) != 0xFF
            && w.spr1(offset.wrapping_add(sprite1::Y_PIXELS)) == b
            && w.spr1(offset.wrapping_add(sprite1::X_PIXELS)) == c
        {
            let status_at = (offset & 0xF0) | sprite1::MOVEMENT_STATUS;
            let status = gb.wram.spr1(status_at) | (1 << BIT_FACE_PLAYER);
            gb.wram.set_spr1(status_at, status);
            gb.hram.text_id = e;
            return;
        }
        offset = offset.wrapping_add(0x10);
    }
}

/// Tabliczka albo NPC przed graczem (przycisk A); lada wydłuża zasięg rozmowy.
///
/// # Źródło asm
/// `home/overworld.asm` → `IsSpriteOrSignInFrontOfPlayer` (`.extendRangeOverCounter`, `wTilesetTalkingOverTiles`).
///
/// # Uproszczenia
/// Brak (tabliczki od ETAPU R5: `.signLoop` po `wSignCoords`/`wSignTextIDs`).
pub fn is_sprite_or_sign_in_front_of_player(gb: &mut Gb) {
    gb.hram.text_id = 0;
    if gb.wram.num_signs != 0 {
        let (d, e, _) = get_tile_and_coords_in_front_of_player(gb);
        for i in 0..usize::from(gb.wram.num_signs.min(16)) {
            let coords = (
                gb.wram.sign_coords.get(2 * i).copied(),
                gb.wram.sign_coords.get(2 * i + 1).copied(),
            );
            if coords == (Some(d), Some(e)) {
                gb.hram.text_id = gb.wram.sign_text_ids.get(i).copied().unwrap_or(0);
                return;
            }
        }
    }
    let (_, _, tile) = get_tile_and_coords_in_front_of_player(gb);
    let counter = gb
        .data
        .tileset(gb.wram.cur_map_tileset)
        .is_some_and(|t| t.counter_tiles.contains(&tile));
    is_sprite_in_front_of_player(gb, if counter { 0x20 } else { 0x10 });
}

/// Czy gracz zderzy się z czymś na lądzie (C = 1 → `true`); sprawdza też skok z półki.
///
/// # Źródło asm
/// `home/overworld.asm` → `CollisionCheckOnLand` (dane kolizji sprite'ów, `IsSpriteInFrontOfPlayer`,
/// `CheckForJumpingAndTilePairCollisions` z `TilePairCollisionsLand`, `CheckTilePassable`).
///
/// # Zgodność ze sprzętem
/// Kolejność sprawdzeń jak w asm; podczas skoku i symulowanych przycisków kolizji nie ma. Może trwać klatkę
/// (początek skoku z półki).
///
/// # Uproszczenia
/// - Dźwięk `SFX_COLLISION` pominięty.
/// - **Brzeg mapy bez połączenia działa jak ściana** (D33): w oryginale krok poza mapę bez sąsiada w tym kierunku
///   wczytałby mapę $FF (błąd poza grą — normalnie zapobiegają temu nieprzechodnie bloki obramowania).
pub async fn collision_check_on_land(gb: &mut Gb) -> bool {
    if gb.wram.movement_flags & (1 << BIT_LEDGE_OR_FISHING) != 0 || gb.wram.simulated_joypad_states_index != 0
    {
        return false;
    }
    if gb.wram.spr1(sprite1::COLLISION_DATA) & gb.wram.player_direction != 0 {
        return true;
    }
    gb.hram.text_id = 0;
    is_sprite_in_front_of_player(gb, 0x10);
    if gb.hram.text_id != 0 {
        return true;
    }
    if check_for_jumping_and_tile_pair_collisions(gb).await {
        return true;
    }
    if check_tile_passable(gb) {
        return true;
    }
    gb.wram.movement_flags & (1 << BIT_LEDGE_OR_FISHING) == 0
        && leaves_map_without_connection(gb, gb.wram.player_direction)
}

/// Czy kafelek przed graczem jest nieprzechodni (C = 1 → `true`).
///
/// # Źródło asm
/// `home/overworld.asm` → `CheckTilePassable` (lista `wTilesetCollisionPtr` = `<Tileset>_Coll`).
///
/// # Uproszczenia
/// Brak.
pub fn check_tile_passable(gb: &mut Gb) -> bool {
    let (_, _, tile) = get_tile_and_coords_in_front_of_player(gb);
    !gb.data
        .tileset(gb.wram.cur_map_tileset)
        .is_some_and(|t| t.collision.contains(&tile))
}

/// Skok z półki i kolizje par kafelków (różnice wysokości); `true` = kolizja.
///
/// # Źródło asm
/// `home/overworld.asm` → `CheckForJumpingAndTilePairCollisions`, `CheckForTilePairCollisions2`,
/// `CheckForTilePairCollisions` (z tabelą `TilePairCollisionsLand`).
///
/// # Zgodność ze sprzętem
/// Odczyt tabeli bajt po bajcie jak w asm — łącznie z błędem oryginału: gdy kafelek pod graczem pasuje do
/// pierwszego kafelka pary, a przed graczem nie pasuje drugi, wskaźnik zostaje na drugim kafelku i dalsza część
/// tabeli jest czytana z przesunięciem.
///
/// # Uproszczenia
/// Brak.
pub async fn check_for_jumping_and_tile_pair_collisions(gb: &mut Gb) -> bool {
    let table = tile_pair_collisions_land(gb);
    // ETAP R44: przy wielu NPC (Viridian Gym) VBlank bywa na wejściu do `predef GetTileAndCoordsInFrontOfPlayer`
    // (HL = `TilePairCollisionsLand`) — tylko z wyroczni testów.
    if gb.vblank_labels.is_some() {
        crate::home::update_sprites::work_vblank_at_hl(
            gb,
            "GetPredefPointer",
            TILE_PAIR_COLLISIONS_LAND_ROM,
            false,
        )
        .await;
    }
    check_for_jumping_and_tile_pair_collisions_with(gb, &table).await
}

/// Adres ROM `TilePairCollisionsLand` (bank 0, $0C7E; sprawdzany z `pokered.sym`) — rejestr HL w wyroczni VBlank.
pub const TILE_PAIR_COLLISIONS_LAND_ROM: u16 = 0x0C7E;

/// [`check_for_jumping_and_tile_pair_collisions`] z tabelą par kafelków `table` (bajty z końcowym $FF; na wodzie
/// `TilePairCollisionsWater` — ETAP R42).
async fn check_for_jumping_and_tile_pair_collisions_with(gb: &mut Gb, table: &[u8]) -> bool {
    get_tile_and_coords_in_front_of_player(gb);
    handle_ledges(gb).await;
    if gb.wram.movement_flags & (1 << BIT_LEDGE_OR_FISHING) != 0 {
        return false;
    }
    gb.wram.tile_player_standing_on = gb.wram.tile(8, 9).unwrap_or(0);
    // ETAP R25: na mapie ze skryptem trenerów praca na początku kroku potrafi przekroczyć klatkę — VBlank w pętli
    // `CheckForTilePairCollisions` (w testach z wyroczni `# pc`, w grze bez).
    crate::home::update_sprites::work_vblank_at(gb, "CheckForTilePairCollisions", false).await;
    check_for_tile_pair_collisions(gb, table)
}

/// `TilePairCollisionsLand` jako ciąg bajtów z końcowym $FF.
fn tile_pair_collisions_land(gb: &Gb) -> Vec<u8> {
    let mut table: Vec<u8> = gb
        .data
        .overworld
        .tile_pair_collisions_land
        .iter()
        .flatten()
        .copied()
        .collect();
    table.push(0xFF);
    table
}

/// Kolizja par kafelków na lądzie między kafelkiem pod graczem ((8, 9) → `wTilePlayerStandingOn`)
/// a `wTileInFrontOfPlayer`; `true` = kolizja (różnica wysokości).
///
/// # Źródło asm
/// `home/overworld.asm` → `CheckForTilePairCollisions2` z `TilePairCollisionsLand` (pchanie głazu, ETAP R41).
pub fn check_for_tile_pair_collisions2_land(gb: &mut Gb) -> bool {
    gb.wram.tile_player_standing_on = gb.wram.tile(8, 9).unwrap_or(0);
    let table = tile_pair_collisions_land(gb);
    check_for_tile_pair_collisions(gb, &table)
}

/// `TilePairCollisionsWater` jako ciąg bajtów z końcowym $FF (ETAP R42).
#[must_use]
pub fn tile_pair_collisions_water(gb: &Gb) -> Vec<u8> {
    let mut table: Vec<u8> = gb
        .data
        .travel
        .tile_pair_collisions_water
        .iter()
        .flatten()
        .copied()
        .collect();
    table.push(0xFF);
    table
}

/// Kolizja par kafelków z tabelą `table` między `wTilePlayerStandingOn` a `wTileInFrontOfPlayer` (bez odczytu
/// kafelka pod graczem — jak `CheckForTilePairCollisions` wołane z `ItemUseSurfboard`, ETAP R42).
#[must_use]
pub fn check_for_tile_pair_collisions_table(gb: &Gb, table: &[u8]) -> bool {
    check_for_tile_pair_collisions(gb, table)
}

/// Czy gracz na wodzie zderzy się z czymś (C = 1 → `true`); przed przechodnim kafelkiem lądu schodzi z wody
/// (`wWalkBikeSurfState` = 0, grafika pieszo, muzyka mapy).
///
/// # Źródło asm
/// `home/overworld.asm` → `CollisionCheckOnWater` (`.checkIfNextTileIsPassable`, `.collision`, `.stopSurfing`,
/// `.checkIfVermilionDockTileset`) z `TilePairCollisionsWater`.
///
/// # Zgodność ze sprzętem
/// Jak w asm: przy NPC w kierunku ruchu (`wSpritePlayerStateData1CollisionData`) procedura skacze do sprawdzenia
/// przechodniości ze starym C = $F0 (komentarz w pokered: „bug?”) — takiego kafelka nie ma na listach, więc to
/// zawsze kolizja. Kafelek $32 na tilesecie `SHIP_PORT` (trap S.S. Anne) kończy Surf, $14 i $48 — nie.
///
/// # Uproszczenia
/// `SFX_COLLISION` nie gra (bez czasu — nic na niego nie czeka).
pub async fn collision_check_on_water(gb: &mut Gb) -> bool {
    if gb.wram.status_flags5 & (1 << BIT_SCRIPTED_MOVEMENT_STATE) != 0 {
        return false;
    }
    let tile = if gb.wram.spr1(sprite1::COLLISION_DATA) & gb.wram.player_direction != 0 {
        STALE_C_TILE
    } else {
        let table = tile_pair_collisions_water(gb);
        if check_for_jumping_and_tile_pair_collisions_with(gb, &table).await {
            return true;
        }
        let (_, _, tile) = get_tile_and_coords_in_front_of_player(gb);
        match tile {
            WATER_TILE | SAFARI_EAST_SHORE_TILE => return false,
            EAST_SHORE_TILE if gb.wram.cur_map_tileset != crate::hw::SHIP_PORT => return false,
            EAST_SHORE_TILE => {
                stop_surfing(gb).await;
                return false;
            }
            other => other,
        }
    };
    let passable = gb
        .data
        .tileset(gb.wram.cur_map_tileset)
        .is_some_and(|t| t.collision.contains(&tile));
    if passable {
        stop_surfing(gb).await;
        return false;
    }
    true
}

/// Kafelek wody we wszystkich tilesetach z wodą.
const WATER_TILE: u8 = 0x14;
/// Wschodni brzeg (albo lewy kafelek trapu S.S. Anne na `SHIP_PORT`).
const EAST_SHORE_TILE: u8 = 0x32;
/// Wschodni brzeg w Safari Zone.
const SAFARI_EAST_SHORE_TILE: u8 = 0x48;
/// Wartość C po wcześniejszych procedurach pętli (komentarz w `CollisionCheckOnWater`: zawsze $F0).
const STALE_C_TILE: u8 = 0xF0;

/// `.stopSurfing`: pieszo, grafika gracza, muzyka mapy.
async fn stop_surfing(gb: &mut Gb) {
    gb.wram.walk_bike_surf_state = 0;
    crate::home::overworld_maps::load_player_sprite_graphics(gb).await;
    crate::home::audio::play_default_music(gb).await;
}

/// Czy można tu jechać rowerem (C = 1 → `true`): Route 23, Indigo Plateau albo tileset z `BikeRidingTilesets`.
///
/// # Źródło asm
/// `home/overworld.asm` → `IsBikeRidingAllowed` (ETAP R42).
#[must_use]
pub fn is_bike_riding_allowed(gb: &Gb) -> bool {
    let map = gb.wram.cur_map;
    if map == ROUTE_23 || map == INDIGO_PLATEAU {
        return true;
    }
    gb.data
        .travel
        .bike_riding_tilesets
        .contains(&gb.wram.cur_map_tileset)
}

/// `ROUTE_23`.
const ROUTE_23: u8 = 0x22;
/// `INDIGO_PLATEAU`.
const INDIGO_PLATEAU: u8 = 0x09;

/// Przegląd tabeli par kafelków bajt po bajcie (`CheckForTilePairCollisions`).
fn check_for_tile_pair_collisions(gb: &Gb, table: &[u8]) -> bool {
    let c = gb.wram.tile_in_front_of_player;
    let standing = gb.wram.tile_player_standing_on;
    let tileset = gb.wram.cur_map_tileset;
    let byte = |i: usize| table.get(i).copied().unwrap_or(0xFF);
    let mut hl = 0_usize;
    // Każdy obrót pętli przesuwa wskaźnik do przodu, a tabela kończy się $FF — pętla jest skończona.
    loop {
        let a = byte(hl);
        hl += 1;
        if a == 0xFF {
            return false;
        }
        if a != tileset {
            hl += 2; // inc hl / .retry: inc hl
            continue;
        }
        // .tilesetMatches
        if byte(hl) == standing {
            // .currentTileMatchesFirstInPair: inc hl; porównanie z drugim kafelkiem; przy braku dopasowania
            // skok do pętli z hl na drugim kafelku (cecha oryginału)
            hl += 1;
            if byte(hl) == c {
                return true;
            }
            continue;
        }
        hl += 1;
        if byte(hl) == standing {
            // .currentTileMatchesSecondInPair: dec hl / ld a, [hli] / cp c / inc hl
            if byte(hl - 1) == c {
                return true;
            }
            hl += 1;
            continue;
        }
        hl += 1; // .retry
    }
}

/// Przesuwa NPC o (−`b2`, −`c2`) pikseli (gracz idzie, tło się przewija); przy wielu NPC VBlank w środku pętli
/// (ETAP R44, tylko z wyroczni testów).
///
/// # Źródło asm
/// `home/overworld.asm` → `AdvancePlayerSprite.spriteShiftLoop`.
async fn shift_sprites(gb: &mut Gb, b2: u8, c2: u8) {
    let mut offset: u8 = 0x10;
    for _ in 0..gb.wram.num_sprites {
        // ETAP R44: przy wielu NPC (Viridian Gym) VBlank bywa w `.spriteShiftLoop` — tylko z wyroczni testów (HL =
        // `…YPixels` przed zapisem Y albo `…XPixels` przed zapisem X tego sprite'a).
        let y_pixels = 0xC100 | u16::from(offset | sprite1::Y_PIXELS);
        if gb.vblank_labels.is_some() {
            crate::home::update_sprites::work_vblank_at_hl(
                gb,
                "AdvancePlayerSprite.spriteShiftLoop",
                y_pixels,
                false,
            )
            .await;
        }
        let y = gb.wram.spr1(offset | sprite1::Y_PIXELS).wrapping_sub(b2);
        gb.wram.set_spr1(offset | sprite1::Y_PIXELS, y);
        if gb.vblank_labels.is_some() {
            crate::home::update_sprites::work_vblank_at_hl_in(
                gb,
                "AdvancePlayerSprite.spriteShiftLoop",
                y_pixels + 1..y_pixels + 3,
                false,
            )
            .await;
        }
        let x = gb.wram.spr1(offset | sprite1::X_PIXELS).wrapping_sub(c2);
        gb.wram.set_spr1(offset | sprite1::X_PIXELS, x);
        offset = offset.wrapping_add(0x10);
    }
}

/// Jeden krok animacji ruchu gracza: współrzędne, widok, przewinięcie tła i przesunięcie NPC.
///
/// # Źródło asm
/// `home/overworld.asm` → `AdvancePlayerSprite`, `MoveTileBlockMapPointerEast/West/South/North`,
/// `ScheduleNorthRowRedraw`, `ScheduleSouthRowRedraw`, `ScheduleEastColumnRedraw`, `ScheduleWestColumnRedraw`
/// (z `CopyToRedrawRowOrColumnSrcTiles` i `ScheduleColumnRedrawHelper`).
///
/// # Zgodność ze sprzętem
/// - `wWalkCounter--`; przy 0 nowe `wXCoord/wYCoord`.
/// - W pierwszej klatce kroku (licznik 7): `wMapViewVRAMPointer` ± 2 kolumny / ± $40 z zawinięciem w $9800–$9BFF,
///   `wX/YBlockCoord` i wskaźnik bloków, `LoadCurrentMapView` (zawsze — także bez zmiany bloku, jak w asm) i
///   zaplanowanie przerysowania wiersza/kolumny w VBlank.
/// - **Klatka lag** (`lag = true`): po pełnym `CollisionCheckOnLand` w tej samej iteracji `LoadCurrentMapView` nie
///   mieści się w klatce — na GB VBlank przerywa kopię do `wTileMap`, więc pierwsza iteracja kroku trwa 3 klatki,
///   a cały krok 17 (golden trace'y: każdy zwykły krok w Pallet Town i na Route 1). Przy symulowanych przyciskach
///   (skok z półki) sprawdzenie kolizji kończy się od razu i iteracja mieści się w klatce — krok trwa 16 klatek.
///   Port odtwarza tę klatkę ([`crate::home::vblank::vblank_interrupt`]); `lag` liczy pętla ([`overworld_loop`]).
/// - `hSCX/hSCY` ± 2 piksele na wywołanie; NPC przesuwani o −2 piksele (`wNumSprites`).
///
/// # Uproszczenia
/// Bajt `wTileMap`, na którym VBlank przerywa kopię, zależy od liczby cykli procesora (NPC, skrypty mapy) — w
/// trace'ach od 95 do 360. Port przerywa po całej kopii. Na ekran to nie wpływa (VBlank nie czyta `wTileMap`
/// przy chodzeniu); test golden sprawdza, że stan emulatora to nowy początek + stary koniec bufora.
// Nazwy jednoliterowe to rejestry z asm (`b` = wektor Y, `c` = wektor X).
#[allow(clippy::many_single_char_names)]
pub async fn advance_player_sprite(gb: &mut Gb, lag: bool) {
    let b = gb.wram.spr1(sprite1::Y_STEP_VECTOR);
    let c = gb.wram.spr1(sprite1::X_STEP_VECTOR);
    let w = &mut gb.wram;
    w.walk_counter = w.walk_counter.wrapping_sub(1);
    if w.walk_counter == 0 {
        w.y_coord = w.y_coord.wrapping_add(b);
        w.x_coord = w.x_coord.wrapping_add(c);
    }
    if w.walk_counter == 7 {
        let [low, high] = w.map_view_vram_pointer.to_le_bytes();
        let pointer = match (b, c) {
            (_, 1) => [((low.wrapping_add(2)) & 0x1F) | (low & 0xE0), high],
            (_, 0xFF) => [((low.wrapping_sub(2)) & 0x1F) | (low & 0xE0), high],
            (1, _) => match low.overflowing_add(0x40) {
                (l, true) => [l, (high.wrapping_add(1) & 0x03) | 0x98],
                (l, false) => [l, high],
            },
            (0xFF, _) => match low.overflowing_sub(0x40) {
                (l, true) => [l, (high.wrapping_sub(1) & 0x03) | 0x98],
                (l, false) => [l, high],
            },
            _ => [low, high],
        };
        w.map_view_vram_pointer = u16::from_le_bytes(pointer);
        // .adjustXCoordWithinBlock
        let stride = u16::from(w.cur_map_width.wrapping_add(6));
        let x_block = w.x_block_coord.wrapping_add(c);
        w.x_block_coord = x_block;
        if x_block == 2 {
            w.x_block_coord = 0;
            w.x_offset_since_last_special_warp = w.x_offset_since_last_special_warp.wrapping_add(1);
            w.current_tile_block_map_view_pointer = w.current_tile_block_map_view_pointer.wrapping_add(1);
        } else if x_block == 0xFF {
            w.x_block_coord = 1;
            w.x_offset_since_last_special_warp = w.x_offset_since_last_special_warp.wrapping_sub(1);
            w.current_tile_block_map_view_pointer = w.current_tile_block_map_view_pointer.wrapping_sub(1);
        } else {
            let y_block = w.y_block_coord.wrapping_add(b);
            w.y_block_coord = y_block;
            if y_block == 2 {
                w.y_block_coord = 0;
                w.y_offset_since_last_special_warp = w.y_offset_since_last_special_warp.wrapping_add(1);
                w.current_tile_block_map_view_pointer =
                    w.current_tile_block_map_view_pointer.wrapping_add(stride);
            } else if y_block == 0xFF {
                w.y_block_coord = 1;
                // ETAP R44: przy wielu NPC (Viridian Gym) VBlank bywa już tu (`.checkForMoveToNorthBlock` + 7, po
                // `wYBlockCoord = 1`, przed `wYOffsetSinceLastSpecialWarp` i wskaźnikiem bloków) — tylko
                // z wyroczni testów.
                if gb.vblank_labels.is_some() {
                    crate::home::update_sprites::work_vblank_at(
                        gb,
                        "AdvancePlayerSprite.checkForMoveToNorthBlock",
                        false,
                    )
                    .await;
                }
                let w = &mut gb.wram;
                w.y_offset_since_last_special_warp = w.y_offset_since_last_special_warp.wrapping_sub(1);
                w.current_tile_block_map_view_pointer =
                    w.current_tile_block_map_view_pointer.wrapping_sub(stride);
            }
        }
        // .updateMapView: po pełnym sprawdzeniu kolizji LoadCurrentMapView nie mieści się w klatce — VBlank
        // przychodzi w jego trakcie (klatka „lag”); przerwanie tuż po nim, przed przerysowaniem i przewinięciem.
        let before_view = gb.wram.tile_map;
        load_current_map_view(gb);
        // W testach zgodności klatki lag pochodzą z golden trace'u (D57; w laboratorium `LoadCurrentMapView` potrafi
        // przerwać kilka VBlanków z rzędu), w grze — z heurystyki D32.
        if gb.view_interrupts.is_some() {
            view_interrupt_vblanks(gb, &before_view).await;
        } else if lag {
            vblank_interrupt(gb).await;
        }
        // ETAP R37: VBlank bywa też w kopii wiersza do `wRedrawRowOrColumnSrcTiles` (las; tylko wyrocznia testów).
        if gb.vblank_labels.is_some() {
            crate::home::update_sprites::work_vblank_at(gb, "ScheduleNorthRowRedraw", false).await;
            crate::home::update_sprites::work_vblank_at(gb, "ScheduleSouthRowRedraw", false).await;
            // ETAP R44: także w samej pętli kopii (brama Route 15 2F — mała mapa).
            crate::home::update_sprites::work_vblank_at(gb, "CopyToRedrawRowOrColumnSrcTiles", false).await;
        }
        match (b, c) {
            (1, _) => schedule_row_redraw(gb, 16, 0x200),
            (0xFF, _) => schedule_row_redraw(gb, 0, 0),
            (_, 1) => schedule_column_redraw(gb, 18),
            (_, 0xFF) => schedule_column_redraw(gb, 0),
            _ => {}
        }
    }
    // .scrollBackgroundAndSprites
    let (b2, c2) = (b << 1, c << 1); // sla b / sla c
    gb.hram.scy = gb.hram.scy.wrapping_add(b2);
    gb.hram.scx = gb.hram.scx.wrapping_add(c2);
    shift_sprites(gb, b2, c2).await;
}

/// Zleca przerysowanie dwóch górnych wierszy `wTileMap` pod `wMapViewVRAMPointer` (ETAP R43: winda).
///
/// # Źródło asm
/// `home/overworld.asm` → `ScheduleNorthRowRedraw`.
pub fn schedule_north_row_redraw(gb: &mut Gb) {
    schedule_row_redraw(gb, 0, 0);
}

/// `ScheduleNorthRowRedraw` (`row` = 0, `add` = 0) / `ScheduleSouthRowRedraw` (`row` = 16, `add` = $200).
fn schedule_row_redraw(gb: &mut Gb, row: usize, add: u16) {
    let start = row * SCREEN_WIDTH;
    if let Some(src) = gb.wram.tile_map.get(start..start + SCREEN_WIDTH * 2) {
        gb.wram.redraw_row_or_column_src_tiles.copy_from_slice(src);
    }
    let [low, high] = gb.wram.map_view_vram_pointer.wrapping_add(add).to_le_bytes();
    let high = if add == 0 { high } else { (high & 0x03) | 0x98 };
    gb.hram.redraw_row_or_column_dest = u16::from_le_bytes([low, high]);
    gb.hram.redraw_row_or_column_mode = REDRAW_ROW;
}

/// `ScheduleWestColumnRedraw` (`column` = 0) / `ScheduleEastColumnRedraw` (`column` = 18).
fn schedule_column_redraw(gb: &mut Gb, column: u8) {
    for row in 0..SCREEN_HEIGHT {
        for i in 0..2 {
            let tile = gb.wram.tile(usize::from(column) + i, row).unwrap_or(0);
            if let Some(slot) = gb.wram.redraw_row_or_column_src_tiles.get_mut(row * 2 + i) {
                *slot = tile;
            }
        }
    }
    let [low, high] = gb.wram.map_view_vram_pointer.to_le_bytes();
    let low = (low.wrapping_add(column) & 0x1F) | (low & 0xE0);
    gb.hram.redraw_row_or_column_dest = u16::from_le_bytes([low, high]);
    gb.hram.redraw_row_or_column_mode = REDRAW_COL;
}

/// Rower: drugi krok animacji w tej samej iteracji (2× szybciej), poza skryptem NPC i jazdą w górę/bok na Cycling Road.
///
/// # Źródło asm
/// `home/overworld.asm` → `DoBikeSpeedup`.
///
/// # Uproszczenia
/// Brak (sam rower to późniejszy etap — `wWalkBikeSurfState` = 1 w R3 nie występuje).
async fn do_bike_speedup(gb: &mut Gb, lag: bool) {
    if gb.wram.npc_movement_script_pointer_table_num != 0 {
        return;
    }
    if Some(gb.wram.cur_map) == route17(gb) && gb.hram.joy_held & (PAD_UP | PAD_LEFT | PAD_RIGHT) != 0 {
        return;
    }
    Box::pin(advance_player_sprite(gb, lag)).await;
}

/// Czeka do `c` klatek na przerwanie przez gracza: `true`, gdy wciśnięto START albo A (`hJoy5`) albo trzymane jest
/// dokładnie UP+SELECT+B.
///
/// # Źródło asm
/// `home/overworld.asm` → `CheckForUserInterruption` (`DelayFrame`, `JoypadLowSensitivity`, porównanie `hJoyHeld`
/// z `PAD_UP + PAD_SELECT + PAD_B`, `hJoy5 & (PAD_START | PAD_A)`, `dec c`). Używana tylko w intro i na ekranie
/// tytułowym.
///
/// # Zgodność ze sprzętem
/// Każdy obrót to jedna klatka; `c = 0` daje 256 obrotów (`dec c` przed sprawdzeniem zera) — jak w asm.
///
/// # Uproszczenia
/// Brak (`IF DEF(_DEBUG)`: SELECT przerywa tylko w wersji debug — tu wersja zwykła).
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`] z `JoypadLowSensitivity`.
pub async fn check_for_user_interruption(gb: &mut Gb, c: u8) -> crate::exec::GameResult<bool> {
    let mut c = c;
    loop {
        crate::home::vblank::delay_frame(gb).await;
        crate::home::joypad2::joypad_low_sensitivity(gb).await?;
        if gb.hram.joy_held == PAD_UP | crate::hw::PAD_SELECT | PAD_B {
            return Ok(true);
        }
        if gb.hram.joy5 & (PAD_START | PAD_A) != 0 {
            return Ok(true);
        }
        c = c.wrapping_sub(1);
        if c == 0 {
            return Ok(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{MapData, TilesetData};
    use crate::mem::tests::{test_data, test_gb};
    use std::rc::Rc;

    /// Gb z mapą 2×2 bloków (bloki 1, 2, 3, 4) i tilesetem, w którym blok `n` ma kafelki `n*16 + i`.
    fn gb_with_map() -> Gb {
        let mut data = test_data();
        data.maps.push(MapData {
            label: "Test".into(),
            const_name: "TEST".into(),
            id: 7,
            width: 2,
            height: 2,
            tileset: 0,
            border_block: 0,
            blocks: vec![1, 2, 3, 4],
            connections: Vec::new(),
            warps: Vec::new(),
            object_count: 0,
            texts: Vec::new(),
            texts2: Vec::new(),
            signs: Vec::new(),
            hidden_events: Vec::new(),
            objects: Vec::new(),
            trainers: None,
        });
        let blocks = (0..8_u8)
            .map(|b| std::array::from_fn(|i| b * 16 + u8::try_from(i).unwrap()))
            .collect();
        data.tilesets.push(TilesetData {
            name: "T".into(),
            tiles: Vec::new(),
            blocks,
            grass_tile: None,
            counter_tiles: Vec::new(),
            collision: Vec::new(),
            door_tiles: Vec::new(),
            warp_tiles: Vec::new(),
            animations: 0,
        });
        let mut gb = test_gb();
        gb.data = Rc::new(data);
        gb.wram.cur_map = 7;
        gb.wram.cur_map_width = 2;
        gb.wram.cur_map_height = 2;
        gb.wram.map_background_tile = 0;
        gb
    }

    #[test]
    fn event_displacement_jak_makro() {
        // PalletTown (szerokość 10), pozycja (5, 6): wOverworldMap + 7 + 10 + 16 × 3 + 2.
        assert_eq!(
            event_displacement(10, 5, 6),
            W_OVERWORLD_MAP + 7 + 10 + 16 * 3 + 2
        );
    }

    #[test]
    fn mapa_w_ramce_obramowania() {
        let mut gb = gb_with_map();
        assert!(load_tile_block_map(&mut gb));
        let stride = 2 + 6;
        let at = |x: usize, y: usize| gb.wram.overworld_map[y * stride + x];
        assert_eq!([at(3, 3), at(4, 3), at(3, 4), at(4, 4)], [1, 2, 3, 4]);
        assert_eq!(at(0, 0), 0);
        assert_eq!(at(5, 3), 0);
    }

    #[test]
    fn widok_zaczyna_sie_od_kafelka_2x_minus_8() {
        let mut gb = gb_with_map();
        load_tile_block_map(&mut gb);
        // Gracz na (0, 0): lewy górny kafelek ekranu = kafelek mapy (-8, -8); kafelek mapy (0, 0) = blok 1,
        // jego lewy górny kafelek ma numer 16 i leży na ekranie w (8, 8).
        gb.wram.x_coord = 0;
        gb.wram.y_coord = 0;
        gb.wram.current_tile_block_map_view_pointer = event_displacement(2, 0, 0);
        load_current_map_view(&mut gb);
        assert_eq!(gb.wram.tile(8, 8), Some(16));
        assert_eq!(gb.wram.tile(12, 8), Some(32)); // blok 2
        assert_eq!(gb.wram.tile(8, 12), Some(48)); // blok 3
        // Pozycja nieparzysta (1, 1): przesunięcie o 2 kafelki w każdą stronę.
        gb.wram.x_coord = 1;
        gb.wram.y_coord = 1;
        gb.wram.x_block_coord = 1;
        gb.wram.y_block_coord = 1;
        gb.wram.current_tile_block_map_view_pointer = event_displacement(2, 1, 1);
        load_current_map_view(&mut gb);
        assert_eq!(gb.wram.tile(6, 6), Some(16));
    }
}
