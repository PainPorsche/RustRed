# Mapa asm → Rust

Zbiorcza mapa wszystkich **przeniesionych** procedur: plik i etykieta w pret/pokered (commit `3c81434`) → moduł
i funkcja w RustRed. Uzupełniana w każdym etapie. Plan przeniesienia (co, kiedy, skąd w PyRed): [PLAN.md §3](PLAN.md).
Szczegóły (liczby klatek, zmienne, uproszczenia) są w rustdoc każdej funkcji (`cargo doc --open`).

## Procedury

| Plik:etykieta asm | Rust | Etap | Weryfikacja |
|---|---|---|---|
| `home/vblank.asm:DelayFrame` | `rustred_core::home::vblank::delay_frame` | R2 | test: 1 klatka, `hVBlankOccurred`, odczyt joypada |
| `home/vblank.asm:VBlank` (Random, `hVBlankOccurred`, `hFrameCounter`, TrackPlayTime, ReadJoypad) | `rustred_core::home::vblank::vblank` | R2 | testy jednostkowe; uproszczenia w rustdoc |
| `home/delay.asm:DelayFrames` | `rustred_core::home::delay::delay_frames` | R2 | test: c klatek, c = 0 → 256 |
| `home/joypad.asm:ReadJoypad` | `rustred_core::home::joypad::read_joypad` | R2 | test w `vblank` |
| `home/joypad.asm:Joypad` | `rustred_core::home::joypad::joypad` | R2 | przez `joypad_` |
| `engine/joypad.asm:_Joypad`, `DiscardButtonPresses`, `TrySoftReset` | `rustred_core::engine::joypad::joypad_` | R2 | testy sekwencji: held/pressed/released, `wJoyIgnore`, `BIT_DISABLE_JOYPAD`, soft reset po 16 klatkach, licznik bez resetu |
| `home/joypad2.asm:JoypadLowSensitivity` | `rustred_core::home::joypad2::joypad_low_sensitivity` | R2 | testy trybów 1–3: zgłoszenia w klatkach 0, 30, 35, 40 |
| `home/random.asm:Random` | `rustred_core::home::random::random` | R2 | przez `random_` |
| `engine/math/random.asm:Random_` | `rustred_core::engine::math::random::random_` | R2 | testy `adc`/`sbc` z przeniesieniem |
| `engine/gfx/sprite_oam.asm:PrepareOAMData` (tylko przebieg i flaga C) | `rustred_core::engine::gfx::sprite_oam::prepare_oam_data_carry` | R2 | test: C dla 0/1/$FF, zapis $FF |
| `engine/play_time.asm:TrackPlayTime` | `rustred_core::engine::play_time::track_play_time` | R2 | testy: minuta, 255 godzin, bit licznika |
| `engine/play_time.asm:CountDownIgnoreInputBitReset` | `rustred_core::engine::play_time::count_down_ignore_input_bit_reset` | R2 | test 30 klatek, bity 5_1/5_2, `hJoyHeld` |
| `home/palettes.asm:GBPalNormal` | `rustred_core::home::palettes::gb_pal_normal` | R2 | wartości z pokered (test integracyjny) |
| `home/palettes.asm:GBPalWhiteOut`, `GBPalWhiteOutWithDelay3`, `Delay3` | `rustred_core::home::palettes::{gb_pal_white_out, gb_pal_white_out_with_delay3, delay3}` | R2 | — |
| `home/fade.asm:LoadGBPal` | `rustred_core::home::fade::load_gb_pal` | R2 | test: `wMapPalOffset` 0 i 6, poza tabelą bez zmian |
| `home/fade.asm:GBFadeOutToBlack`, `GBFadeInFromBlack`, `GBFadeOutToWhite`, `GBFadeInFromWhite`, `GBFadeIncCommon`, `GBFadeDecCommon` | `rustred_core::home::fade::{gb_fade_out_to_black, gb_fade_in_from_black, gb_fade_out_to_white, gb_fade_in_from_white}` | R2 | trace `rBGP` w każdej klatce: 4×8 / 3×8 klatek |
| `macros/coords.asm:event_displacement` | `rustred_core::home::overworld::event_displacement` | R2 | test wzoru |
| `home/overworld.asm:LoadTileBlockMap` (bez pasków połączeń) | `rustred_core::home::overworld::load_tile_block_map` | R2 | test ramki; render = PyRed |
| `home/overworld.asm:DrawTileBlock` | `rustred_core::home::overworld` (prywatna `draw_tile_block`) | R2 | przez `load_current_map_view` |
| `home/overworld.asm:LoadCurrentMapView` | `rustred_core::home::overworld::load_current_map_view` | R2 | test (2X−8, 2Y−8), render 4 map = PyRed piksel w piksel |
| `home/overworld.asm:OverworldLoop`, `OverworldLoopLessDelay` (z `.moveAhead`, `.noDirectionButtonsPressed`, `.holdIntermediateDirectionLoop`, `.displayDialogue` do `DisplayTextID`, liczenie kroków) | `rustred_core::home::overworld::overworld_loop` | R3 | golden trace'y Pallet Town i Route 1 |
| `home/overworld.asm:JoypadOverworld` (bez `RunMapScript`) | `rustred_core::home::overworld::joypad_overworld` | R3 | golden: symulowane przyciski przy skoku |
| `home/overworld.asm:CollisionCheckOnLand` (+ brzeg mapy jako ściana, D33) | `rustred_core::home::overworld::collision_check_on_land` | R3 | golden: tabliczka, płot, półka od dołu |
| `home/overworld.asm:CheckTilePassable` | `rustred_core::home::overworld::check_tile_passable` | R3 | golden |
| `home/overworld.asm:CheckForJumpingAndTilePairCollisions`, `CheckForTilePairCollisions2`, `CheckForTilePairCollisions` | `rustred_core::home::overworld::check_for_jumping_and_tile_pair_collisions` | R3 | golden; błąd odczytu tabeli z oryginału zachowany |
| `home/overworld.asm:IsSpriteInFrontOfPlayer`, `IsSpriteInFrontOfPlayer2` | `rustred_core::home::overworld::is_sprite_in_front_of_player` | R3 | golden (`wPlayerDirection`) |
| `home/overworld.asm:IsSpriteOrSignInFrontOfPlayer` (bez tabliczek) | `rustred_core::home::overworld::is_sprite_or_sign_in_front_of_player` | R3 | — |
| `home/overworld.asm:AdvancePlayerSprite`, `MoveTileBlockMapPointer*`, `Schedule*RowRedraw`, `Schedule*ColumnRedraw`, `CopyToRedrawRowOrColumnSrcTiles`, `ScheduleColumnRedrawHelper` | `rustred_core::home::overworld::advance_player_sprite` (+ prywatne `schedule_row_redraw`, `schedule_column_redraw`) | R3 | golden: przewinięcie, wskaźniki, skróty widoku; klatka lag (D32) |
| `home/overworld.asm:DoBikeSpeedup` | `rustred_core::home::overworld` (prywatna `do_bike_speedup`) | R3 | — (rower to późniejszy etap) |
| `home/overworld.asm:LoadTileBlockMap` (z paskami połączeń), `LoadNorthSouthConnectionsTileMap`, `LoadEastWestConnectionsTileMap` | `rustred_core::home::overworld::load_tile_block_map` | R2/R3 | golden Route 1 (widok przy Pallet Town) |
| `home/overworld.asm:HandleMidJump` → `engine/overworld/player_animations.asm:_HandleMidJump` | `rustred_core::engine::overworld::player_animations::handle_mid_jump_` | R3 | golden: `YPixels`, `Delay3` |
| `engine/overworld/ledges.asm:HandleLedges`, `LoadHoppingShadowOAM` | `rustred_core::engine::overworld::ledges::handle_ledges` | R3 | golden: klatka kopii cienia, OAM 36–39 |
| `engine/overworld/player_state.asm:_GetTileAndCoordsInFrontOfPlayer` | `rustred_core::engine::overworld::player_state::get_tile_and_coords_in_front_of_player` | R3 | test, golden (`wTileInFrontOfPlayer`) |
| `engine/overworld/movement.asm:UpdatePlayerSprite` | `rustred_core::engine::overworld::movement::update_player_sprite` | R3 | testy, golden (animacja, trawa) |
| `engine/overworld/sprite_collisions.asm:_UpdateSprites` (bez NPC) | `rustred_core::engine::overworld::sprite_collisions::update_sprites_` | R3 | golden |
| `engine/overworld/sprite_collisions.asm:DetectCollisionBetweenSprites`, `SetSpriteCollisionValues` | `rustred_core::engine::overworld::sprite_collisions::detect_collision_between_sprites` | R3 | testy, golden (`YADJUSTED`, `COLLISIONDATA`) |
| `engine/gfx/sprite_oam.asm:PrepareOAMData`, `GetSpriteScreenXY` | `rustred_core::engine::gfx::sprite_oam::prepare_oam_data` | R2/R3 | testy, golden (skróty OAM gracza i cienia) |
| `home/update_sprites.asm:UpdateSprites` | `rustred_core::home::update_sprites::update_sprites` | R3 | golden |
| `home/vcopy.asm:RedrawRowOrColumn` | `rustred_core::home::vcopy::redraw_row_or_column` | R3 | testy, golden (skrót widocznego okna tła) |
| `home/copy2.asm:CopyVideoDataDouble` (1 kafelek) | `rustred_core::home::copy2::copy_video_data_double` | R3 | golden (klatka na początku skoku) |
| `home/oam.asm:WriteOAMBlock` | `rustred_core::home::oam::write_oam_block` | R3 | golden (cień skoku) |
| `home/clear_sprites.asm:HideSprites` | `rustred_core::home::clear_sprites::hide_sprites` | R3 | test |
| `home/map_objects.asm:StartSimulatingJoypadStates` | `rustred_core::home::map_objects::start_simulating_joypad_states` | R3 | golden |
| `home/npc_movement.asm:IsPlayerCharacterBeingControlledByGame` | `rustred_core::home::npc_movement::is_player_character_being_controlled_by_game` | R3 | — |
| `home/overworld.asm:CheckWarpsNoCollision`, `CheckWarpsNoCollisionLoop`, `…Retry1/2`, `ContinueCheckWarpsNoCollisionLoop`, `WarpFound1` | `rustred_core::home::overworld_maps::check_warps_no_collision` | R4 | golden dom Reda (schody, drzwi) |
| `home/overworld.asm:CheckWarpsCollision` | `rustred_core::home::overworld_maps::check_warps_collision` | R4 | — |
| `home/overworld.asm:WarpFound2`, `PlayMapChangeSound` (bez dźwięku), `IgnoreInputForHalfSecond` | `rustred_core::home::overworld_maps` (prywatne `warp_found2`, `play_map_change_sound`; `ignore_input_for_half_second`) | R4 | golden (ściemnienie 32 klatki, `wLastMap`, `wIgnoreInputCounter`) |
| `home/overworld.asm:CheckMapConnections` | `rustred_core::home::overworld_maps::check_map_connections` | R4 | golden Pallet ↔ Route 1 (oba kierunki) |
| `home/overworld.asm:CheckIfInOutsideMap`, `ExtraWarpCheck` | `rustred_core::home::overworld_maps::{check_if_in_outside_map, extra_warp_check}` | R4 | golden |
| `home/overworld.asm:EnterMap` (bez walk, lotu, wymuszonego roweru) | `rustred_core::home::overworld_maps::enter_map` | R4 | golden |
| `home/overworld.asm:LoadMapData`, `LoadPlayerSpriteGraphics`, `LoadWalkingPlayerSpriteGraphics` | `rustred_core::home::overworld_maps::{load_map_data, load_map_data_lcd_off, load_player_sprite_graphics}` | R4 | golden (4 klatki `CopyVideoData`) |
| `home/overworld.asm:LoadMapHeader`, `CopyMapConnectionHeader` (bez NPC, tabliczek, dzikich, muzyki) | `rustred_core::home::overworld_maps::load_map_header` | R4 | golden (nagłówki połączeń, `#wWarpEntries`) |
| `home/overworld.asm:LoadDestinationWarpPosition` | `rustred_core::home::overworld_maps::load_destination_warp_position` | R4 | golden |
| `home/overworld.asm:RunMapScript` (tylko `RunNPCMovementScript`) | `rustred_core::home::overworld_maps::run_map_script` | R4 | golden (krok z drzwi) |
| `home/npc_movement.asm:RunNPCMovementScript` (wyjście z drzwi) | `rustred_core::home::npc_movement::run_npc_movement_script` | R4 | golden |
| `home/copy2.asm:CopyVideoData` | `rustred_core::home::copy2::copy_video_data` | R4 | golden |
| `engine/overworld/tilesets.asm:LoadTilesetHeader` | `rustred_core::engine::overworld::tilesets::load_tileset_header` | R4 | golden |
| `engine/overworld/clear_variables.asm:ClearVariablesOnEnterMap` | `rustred_core::engine::overworld::clear_variables::clear_variables_on_enter_map` | R4 | golden |
| `engine/overworld/auto_movement.asm:PlayerStepOutFromDoor` | `rustred_core::engine::overworld::auto_movement::player_step_out_from_door` | R4 | golden |
| `engine/overworld/doors.asm:IsPlayerStandingOnDoorTile` | `rustred_core::engine::overworld::doors::is_player_standing_on_door_tile` | R4 | golden |
| `engine/overworld/player_state.asm:IsPlayerFacingEdgeOfMap`, `IsWarpTileInFrontOfPlayer`, `IsSSAnneBowWarpTileInFrontOfPlayer`, `IsPlayerStandingOnDoorTileOrWarpTile` | `rustred_core::engine::overworld::player_state::{is_player_facing_edge_of_map, is_warp_tile_in_front_of_player, is_player_standing_on_door_tile_or_warp_tile}` | R4 | golden |
| `engine/overworld/player_animations.asm:IsPlayerStandingOnWarpPadOrHole` | `rustred_core::engine::overworld::player_animations::is_player_standing_on_warp_pad_or_hole` | R4 | — |
| `home/vblank.asm:VBlank` (+ `hSCX/hSCY` → `rSCX/rSCY`, `RedrawRowOrColumn`, `VBlankCopyDouble`, OAM DMA, `PrepareOAMData`) | `rustred_core::home::vblank::vblank` | R2/R3 | golden |
| przerwanie VBlank w środku procedury (sprzęt) | `rustred_core::home::vblank::vblank_interrupt` | R3 | golden (klatka lag) |
| `home/overworld.asm:LoadMapData` (fragment), `home/reset_player_sprite.asm:ResetPlayerSpriteData`, `LoadWalkingPlayerSpriteGraphics` | `rustred_core::tools::place_player`, `copy_tile_map_to_bg_map`, `load_player_sprite_graphics` | R3 | golden (stan startowy) |
| `home/text.asm:TextBoxBorder`, `PlaceString`, `PlaceNextChar` (znaki sterujące), `ScrollTextUpOneLine`, `ClearScreenArea` | `rustred_core::home::text::{text_box_border, place_string, scroll_text_up_one_line, clear_screen_area}` | R5 | golden tekst_snes, tabliczka |
| `home/text.asm:TextCommandProcessor` (+ `TextCommandJumpTable`), `PrintText`, `PrintText_NoCreatingTextBox` | `rustred_core::home::text::{text_command_processor, print_text, print_text_no_creating_text_box}` | R5 | golden |
| `home/print_text.asm:PrintLetterDelay` | `rustred_core::home::text::print_letter_delay` | R5 | golden (litery co klatkę), test (Szybki tekst) |
| `home/joypad2.asm:WaitForTextScrollButtonPress`, `ManualTextScroll`; `home/window.asm:HandleDownArrowBlinkTiming` | `rustred_core::home::text` | R5 | golden (tempo ▼, D40) |
| `home/window.asm:HandleMenuInput`, `PlaceMenuCursor`, `PlaceUnfilledArrowMenuCursor`, `EraseMenuCursor`, `Enable/DisableAutoTextBoxDrawing` | `rustred_core::home::window` | R5 | golden menu_start |
| `home/text_script.asm:DisplayTextID`, `AfterDisplayingTextID`, `HoldTextDisplayOpen`, `CloseTextDisplay`; `home/predef_text.asm:PrintPredefTextID` | `rustred_core::home::text_script` | R5 | golden |
| `engine/menus/display_text_id_init.asm:DisplayTextIDInit` | `rustred_core::engine::menus::display_text_id_init` | R5 | golden |
| `home/start_menu.asm:DisplayStartMenu`; `engine/menus/draw_start_menu.asm:DrawStartMenu`; `engine/menus/start_sub_menus.asm:StartMenu_Pokemon` (pusta drużyna), `StartMenu_Option` | `rustred_core::home::start_menu`, `rustred_core::engine::menus::{draw_start_menu, start_sub_menus}` | R5 | golden menu_start |
| `engine/menus/main_menu.asm:DisplayOptionMenu`, `SetOptionsFromCursorPositions`, `SetCursorPositionsFromOptions` | `rustred_core::engine::menus::main_menu` | R5 | golden menu_start (D42) |
| `home/hidden_events.asm:CheckForHiddenEventOrBookshelfOrCardKeyDoor`; `engine/overworld/hidden_events.asm:CheckForHiddenEvent`; `PrintBookshelfText`, `PrintCardKeyText` | `rustred_core::home::hidden_events`, `rustred_core::engine::overworld::hidden_events` | R5 | golden tekst_snes |
| `engine/overworld/map_sprites.asm:InitMapSprites`, `LoadMapSpriteTilePatterns`, `InitOutsideMapSprites`, `GetSplitMapSpriteSetID` | `rustred_core::engine::overworld::map_sprites` | R5 | golden tabliczka (D43) |
| `home/load_font.asm:LoadFontTilePatterns`, `LoadTextBoxTilePatterns` | `rustred_core::home::load_font` | R5 | golden (17 + 5 klatek, D41) |
| `home/copy2.asm:CopyVideoData`, `CopyVideoDataDouble`, `CopyScreenTileBufferToVRAM`, `ClearScreen`; `home/vcopy.asm:AutoBgMapTransfer`, `VBlankCopyBgMap` | `rustred_core::home::{copy2, vcopy}` | R5 | golden |
| `TX_START_ASM`: `BookOrSculptureText`, `RedsHouse1FTVText` | `rustred_core::engine::text_asm` | R5 | — |
| `engine/menus/main_menu.asm:InitOptions` + domyślne imiona | `rustred_core::tools::init_new_game` (narzędzie hosta do R7) | R5 | — |
| `home/overworld.asm:LoadMapHeader` (`.loadSpriteLoop`, `.trainerSprite`, `.itemBallSprite`, `.regularSprite`) | `rustred_core::home::overworld_maps` (prywatne `load_sprite_data`) | R6 | golden (stan NPC) |
| `engine/overworld/toggleable_objects.asm:MarkTownVisitedAndLoadToggleableObjects`, `InitializeToggleableObjectsFlags`, `IsObjectHidden` | `rustred_core::engine::overworld::toggleable_objects` | R6 | golden (Oak ukryty), test |
| `engine/overworld/sprite_collisions.asm:_UpdateSprites` (gałąź NPC), `UpdateNonPlayerSprite` | `rustred_core::engine::overworld::{sprite_collisions::update_sprites_, npc_movement::update_non_player_sprite}` | R6 | golden |
| `engine/overworld/movement.asm:UpdateNPCSprite` (losowo), `TryWalking` | `rustred_core::engine::overworld::npc_movement` | R6 | golden (Pallet, Route 1) |
| `engine/overworld/movement.asm:CanWalkOntoTile` (limit oddalenia z błędami) | `rustred_core::engine::overworld::npc_movement` (prywatne) | R6 | golden, test |
| `engine/overworld/movement.asm:UpdateSpriteInWalkingAnimation`, `UpdateSpriteMovementDelay`, `NotYetMoving` | `rustred_core::engine::overworld::npc_movement` (prywatne) | R6 | golden |
| `engine/overworld/movement.asm:MakeNPCFacePlayer`, `InitializeSpriteStatus`, `InitializeSpriteScreenPosition` | `rustred_core::engine::overworld::npc_movement` (prywatne) | R6 | golden rozmowa_mama, testy |
| `engine/overworld/movement.asm:CheckSpriteAvailability`, `UpdateSpriteImage`, `GetTileSpriteStandsOn` | `rustred_core::engine::overworld::npc_movement` (prywatne) | R6 | golden, test |
| `engine/overworld/turn_sprite.asm:UpdateSpriteFacingOffsetAndDelayMovement` | `rustred_core::engine::overworld::turn_sprite` | R6 | golden rozmowa_mama |
| `home/text_script.asm:DisplayTextID` (`.spriteHandling`); `scripts/RedsHouse1F.asm:RedsHouse1FMomText` (przed starterem) | `rustred_core::home::text_script::display_text_id`, `rustred_core::engine::text_asm` | R6 | golden rozmowa_mama |
| `engine/overworld/map_sprites.asm:InitMapSprites` slot po slocie; `home/overworld.asm:.loadNewMap` (`InitMapSprites`) | `rustred_core::engine::overworld::map_sprites` (`Loader`), `home::overworld_maps::check_map_connections` | R6 | golden (połączenia, zamknięcie tekstu) |

| `home/init.asm:Init`, `SoftReset`, `ClearVram` | `rustred_core::home::init::{init, soft_reset, clear_vram}` | R7a | golden wlaczenie, menu_glowne |
| `engine/gfx/palettes.asm:LoadSGB`, `CheckSGB` (DMG: 39 + 8 klatek busy-wait) | `rustred_core::engine::gfx::palettes::load_sgb` | R7a | golden wlaczenie |
| `home/palettes.asm:RunPaletteCommand` (DMG: nic), `home/lcd.asm:DisableLCD`, `EnableLCD`, `home/clear_sprites.asm:ClearSprites` | `rustred_core::home::{palettes::run_palette_command, lcd, clear_sprites::clear_sprites}` | R7a | golden |
| `engine/movie/intro.asm:PlayIntro`, `PlayShootingStar`, `PlayIntroScene`, `AnimateIntroNidorino`, `UpdateIntroNidorinoOAM`, `InitIntroNidorinoOAM`, `IntroMoveMon`, `IntroCopyTiles`, `IntroDrawBlackBars`, `IntroClearMiddleOfScreen`, `LoadIntroGraphics` | `rustred_core::engine::movie::intro` | R7a | golden wlaczenie (bez przerwania), menu_glowne (A w locie gwiazdy i walce) |
| `engine/movie/splash.asm:LoadShootingStarGraphics`, `AnimateShootingStar`, `MoveDownSmallStars` | `rustred_core::engine::movie::splash` | R7a | golden |
| `engine/movie/title.asm:PrepareTitleScreen`, `DisplayTitleScreen`, `TitleScreenPickNewMon`, `TitleScreenScrollInMon`, `ScrollTitleScreenGameVersion`, `DrawPlayerCharacter`, `ClearBothBGMaps`, `LoadTitleMonSprite`, `TitleScreenCopyTileMapToVRAM`, `LoadCopyrightAndTextBoxTiles`, `LoadCopyrightTiles`, `PrintGameVersionOnTitleScreen` | `rustred_core::engine::movie::title` | R7a | golden (zmiana Pokémona — tylko tabela, D49) |
| `engine/movie/title2.asm:TitleScroll`, `_TitleScroll`, `GetTitleBallY`, `TitleScreenAnimateBallIfStarterOut` | `rustred_core::engine::movie::title2` | R7a | golden wlaczenie |
| `home/overworld.asm:CheckForUserInterruption` | `rustred_core::home::overworld::check_for_user_interruption` | R7a | golden menu_glowne |
| `home/pokemon.asm:LoadFrontSpriteByMonIndex`, `PlayCry` (czas z tabeli); `home/pics.asm:LoadMonFrontSprite`, `LoadUncompressedSpriteData` (dekompresja — czas z tabeli) | `rustred_core::home::{pokemon, pics}` | R7a | golden, test wyrównania 7×7 |
| `engine/battle/core.asm:CopyUncompressedPicToHL`, `engine/battle/animations.asm:CopyTileIDsFromList`, `CopyTileIDs` | `rustred_core::engine::battle::{core, animations}` | R7a | golden (Gengar, Pokémon na tytule) |
| `home/tilemap.asm:SaveScreenTilesToBuffer1`, `LoadScreenTilesFromBuffer1`; `home/overworld.asm:LoadTilesetTilePatternData` | `rustred_core::home::copy2`, `home::overworld_maps::load_tileset_tile_pattern_data` | R7a | golden |
| `engine/menus/main_menu.asm:MainMenu` (bez zapisu), `InitOptions` | `rustred_core::engine::menus::main_menu::{main_menu, init_options}` | R7a | golden menu_glowne |
| `engine/menus/main_menu.asm:StartNewGame`, `SpecialEnterMap` | `rustred_core::engine::menus::main_menu::{start_new_game, special_enter_map}` | R7b | golden przemowa, imiona |
| `engine/movie/oak_speech/oak_speech.asm:OakSpeech`, `PrepareOakSpeech`, `FadeInIntroPic`, `MovePicLeft`, `IntroDisplayPicCenteredOrUpperRight` | `rustred_core::engine::movie::oak_speech::oak_speech` | R7b | golden przemowa |
| `engine/movie/oak_speech/oak_speech2.asm:ChoosePlayerName`, `ChooseRivalName`, `OakSpeechSlidePic*`, `DisplayIntroNameTextBox`, `GetDefaultName` | `rustred_core::engine::movie::oak_speech::oak_speech2` | R7b | golden przemowa, imiona |
| `engine/movie/oak_speech/init_player_data.asm:InitPlayerData2` | `rustred_core::engine::movie::oak_speech::init_player_data` | R7b | golden |
| `engine/menus/naming_screen.asm:DisplayNamingScreen`, `PrintAlphabet`, `PrintNicknameAndUnderscores`, `CalcStringLength`, `PrintNamingText`, `LoadEDTile` | `rustred_core::engine::menus::naming_screen` | R7b | golden imiona |
| `engine/gfx/mon_icons.asm:LoadMonPartySpriteGfx`, `AnimatePartyMon_ForceSpeed1` | `rustred_core::engine::gfx::mon_icons` | R7b | golden imiona (VRAM, OAM) |
| `engine/overworld/special_warps.asm:PrepareForSpecialWarp`, `LoadSpecialWarpData` (nowa gra) | `rustred_core::engine::overworld::special_warps` | R7b | golden |
| `engine/items/inventory.asm:AddItemToInventory_` | `rustred_core::engine::items::inventory` | R7b | test, golden (PC) |
| `scripts/PalletTown.asm` (wszystkie kroki), `scripts/OaksLab.asm` (kroki 0–7), teksty `PalletTownOakText` i laboratorium (`text_asm`) | `rustred_core::scripts::{pallet_town, oaks_lab}`, `engine::text_asm` | R8a | golden pallet_oak |
| `scripts/OaksLab.asm` (kroki 8–11, `OaksLab*PokeBallText`, `OaksLabSelectedPokeBallScript`, teksty rywala); `engine/events/starter_dex.asm`; `engine/menus/pokedex.asm:ShowPokedexData`, `IndexToPokedex`; `engine/gfx/load_pokedex_tiles.asm` | `rustred_core::scripts::oaks_lab`, `engine::{events::starter_dex, menus::pokedex}`, `home::pokemon` | R8b | golden starter |
| `engine/pokemon/add_mon.asm:_AddPartyMon`, `AddPartyMon_WriteMovePP`; `home/move_mon.asm:CalcStat`; `engine/pokemon/experience.asm:CalcExperience`; `engine/pokemon/evos_moves.asm:WriteMonMoves`; `home/pokemon.asm:GetMonHeader` | `rustred_core::engine::pokemon::add_mon`, `home::pokemon` | R8b | golden starter, przezwisko |
| `engine/menus/naming_screen.asm:AskName`, `PrintNamingText` (`NAME_MON_SCREEN`); `engine/gfx/mon_icons.asm:WriteMonPartySpriteOAMBySpecies`; `home/yes_no.asm`, `engine/menus/text_box.asm:DisplayTwoOptionMenu`; `home/print_num.asm`, `home/names.asm:GetMonName`, `home/reload_tiles.asm`, `home/reload_sprites.asm` | `rustred_core::engine::menus::naming_screen`, `engine::gfx::mon_icons`, `home::{yes_no, print_num, names, reload_tiles, reload_sprites}` | R8b | golden |
| `home/overworld.asm:NewBattle`, `.battleOccurred`, `MapEntryAfterBattle`; `engine/overworld/wild_mons.asm:LoadWildData`; `engine/overworld/player_state.asm:IsPlayerStandingOnWarp` | `rustred_core::home::overworld::{new_battle, battle_occurred}`, `home::overworld_maps::enter_map`, `engine::overworld::{wild_mons, player_state}` | R9a | golden dziki_ucieczka |
| `engine/battle/wild_encounters.asm:TryDoWildEncounter`, `engine/overworld/is_player_just_outside_map.asm` | `rustred_core::engine::battle::wild_encounters` | R9a | golden dziki_ucieczka |
| `engine/battle/core.asm`: `InitBattle`, `InitBattleCommon`, `InitWildBattle`, `_InitBattleCommon`, `IsGhostBattle`, `LoadEnemyMonData`, `DoBattleTransitionAndInitBattleVariables`, `LoadHudAndHpBarAndStatusTilePatterns`, `SlidePlayerAndEnemySilhouettesOnScreen`, `LoadPlayerBackPic`, `LoadMonBackPic`, `StartBattle`, `SlideTrainerPicOffScreen`, `AnyPartyAlive`, `HasMonFainted`, `LoadBattleMonFromParty`, `ApplyBurnAndParalysisPenalties`, `ApplyBadgeStatBoosts`, `SendOutMon`, `AnimateSendingOutMon`, `ReadPlayerMonCurHPAndStatus`, `DrawHUDsAndHPBars`, `DrawPlayerHUDAndHPBar`, `DrawEnemyHUDAndHPBar`, `CenterMonName`, `MainInBattleLoop` (do menu), `DisplayBattleMenu`, `BattleMenu_RunWasSelected`, `TryRunningFromBattle`, `PrintEmptyString`, `BattleRandom`, `PlayMoveAnimation` | `rustred_core::engine::battle::core` | R9a | golden dziki_ucieczka |
| `engine/battle/battle_transitions.asm` (8 przejść), `init_battle_variables.asm`, `common_text.asm:PrintBeginningBattleText`, `PrintSendOutMonMessage`, `draw_hud_pokeball_gfx.asm`, `end_of_battle.asm`, `scale_sprites.asm:ScaleSpriteByTwo`; `audio/play_battle_music.asm` (bez dźwięku) | `rustred_core::engine::battle::{battle_transitions, init_battle_variables, common_text, draw_hud_pokeball_gfx, end_of_battle, scale_sprites}` | R9a | golden dziki_ucieczka (podwójne koło); pozostałe przejścia bez trace'u |
| `engine/battle/animations.asm`: `MoveAnimation`, `PlayAnimation`, `LoadSubanimation`, `PlaySubanimation`, `DrawFrameBlock`, `AnimationCleanOAM`, `DoSpecialEffectByAnimationId` (`DoPoofSpecialEffects`), `CopyDownscaledMonTiles` | `rustred_core::engine::battle::animations` | R9a | golden (POOF_ANIM) |
| `home/pokemon.asm:DrawHPBar`, `PrintLevel`, `PrintStatusConditionNotFainted`; `home/palettes.asm:GetHealthBarColor`; `engine/gfx/hp_bar.asm:GetHPBarLength`; `engine/pokemon/status_screen.asm:DrawHP`; `engine/menus/text_box.asm:DisplayTextBoxID_` (tabele ramek); `home/delay.asm:WaitForSoundToFinish`, `PlaySoundWaitForCurrent` (czas efektów) | `rustred_core::engine::{gfx::hp_bar, menus::text_box}`, `engine::battle::core`, `home::audio` | R9a | golden |
| `engine/battle/core.asm`: `MainInBattleLoop` (tura), `MoveSelectionMenu`, `SelectMenuItem`, `PrintMenuItem`, `AnyMoveToSelect`, `SelectEnemyMove` (dziki), `ExecutePlayerMove`, `ExecuteEnemyMove`, `SwapPlayerAndEnemyLevels`, `GetCurrentMove`, `CheckForDisobedience` (wykrycie), `CriticalHitTest`, `HandleCounterMove`, `GetDamageVarsForPlayerAttack`, `GetDamageVarsForEnemyAttack`, `GetEnemyMonStat`, `CalculateDamage`, `AdjustDamageForMoveType`, `RandomizeDamage`, `MoveHitTest`, `CalcHitChance`, `ApplyAttackToEnemyPokemon`, `ApplyAttackToPlayerPokemon`, `PrintCriticalOHKOText`, `PrintMoveFailureText`, `HandlePoisonBurnLeechSeed` (wykrycie), `CheckNumAttacksLeft`, `HandleEnemyMonFainted`, `FaintEnemyPokemon`, `SlideDownFaintedMonPic`, `EndLowHealthAlarm`, `PlayBattleVictoryMusic` (czas); `engine/battle/misc.asm:FormatMovesString`; `engine/battle/used_move_text.asm`; `engine/battle/decrement_pp.asm`; `engine/battle/display_effectiveness.asm`; `engine/battle/print_type.asm:PrintMoveType`; `engine/items/item_effects.asm:GetMaxPP`, `AddBonusPP`; `home/names2.asm:GetName` (ruchy) | `rustred_core::engine::battle::core::turn` | R9b1 | golden dziki_wygrana |
| `engine/battle/effects.asm`: `JumpMoveEffect`, `StatModifierUpEffect`, `StatModifierDownEffect`, `PrintStatText`, `PlayCurrentMoveAnimation(2)`, `CheckTargetSubstitute`, `ConditionalPrintButItFailed` | `rustred_core::engine::battle::effects` | R9b1 | golden dziki_wygrana (TAIL WHIP) |
| `engine/battle/experience.asm:GainExperience`, `DivideExpDataByNumMonsGainingExp`, `BoostExp`; `engine/pokemon/experience.asm:CalcExperience`, `CalcLevelFromExperience`; `home/move_mon.asm:CalcStat` (z punktami statystyk); `engine/battle/core.asm:CalculateModifiedStats`; `engine/pokemon/status_screen.asm:PrintStatsBox` (`LEVEL_UP_STATS_BOX`); `engine/pokemon/evos_moves.asm:EvolutionAfterBattle` (pętla) | `rustred_core::engine::battle::{experience, end_of_battle}` | R9b1 | golden dziki_wygrana (EXP; awans bez trace'u) |
| `engine/battle/animations.asm:PlayApplyingAttackAnimation`, `PlayApplyingAttackSound`, `AnimationBlinkEnemyMon`, `AnimationBlinkMon`, `CallWithTurnFlipped`, `AnimationShakeScreenHorizontallySlow`, `AnimationHideMonPic`, `AnimationShowMonPic`; `engine/gfx/screen_effects.asm:PredefShakeScreenVertically`, `PredefShakeScreenHorizontally`; `engine/gfx/hp_bar.asm:UpdateHPBar2` | `rustred_core::engine::battle::animations`, `engine::gfx::hp_bar` | R9b1 | golden dziki_wygrana |
| `home/text.asm`: `<USER>`/`<TARGET>` (`PlaceMoveUsersName`, `PlaceMoveTargetsName`), `TextCommand_NUM`; `home/print_text.asm:PrintLetterDelay` (pętla po VBlank) | `rustred_core::home::text` | R9b1 | golden |
| `engine/battle/core.asm`: `HandlePlayerMonFainted`, `RemoveFaintedPlayerMon`, `HandlePlayerBlackOut`, `FaintEnemyPokemon` (omdlenie obu), `StartBattle.checkAnyPartyAlive`; `audio/low_health_alarm.asm:Music_DoLowHealthAlarm` (licznik w VBlank) | `rustred_core::engine::battle::core::turn`, `home::audio::music_do_low_health_alarm` | R10 | golden dziki_porazka |
| `home/overworld.asm`: `.allPokemonFainted`, `HandleBlackOut`, `StopMusic` (czas); `engine/events/black_out.asm:ResetStatusAndHalveMoneyOnBlackout`; `engine/math/bcd.asm:DivideBCD` (wynik); `engine/events/heal_party.asm:HealParty`; `engine/items/item_effects.asm:RestoreBonusPP`; `engine/overworld/special_warps.asm:LoadSpecialWarpData` (warp ucieczki i lotu, `FlyWarpDataPtr`); `engine/menus/main_menu.asm:SpecialEnterMap` | `rustred_core::home::overworld`, `engine::events::{black_out, heal_party}`, `engine::overworld::special_warps`, `home::audio::stop_music` | R10 | golden dziki_porazka |
| `home/pathfinding.asm:MoveSprite`, `CalcDifference`, `DivideBytes`; `engine/overworld/pathfinding.asm:FindPathToPlayer`, `CalcPositionOfPlayerRelativeToNPC`, `ConvertNPCMovementDirectionsToJoypadMasks` | `rustred_core::home::pathfinding`, `engine::overworld::pathfinding` | R8a | test, golden |
| `engine/overworld/movement.asm:UpdateNPCSprite` (ruch skryptowy), `DoScriptedNPCMovement`, `AnimScriptedNPCMovement`; `engine/overworld/auto_movement.asm:PalletMovementScript*`, `_EndNPCMovementScript`; `home/npc_movement.asm:RunNPCMovementScript` | `rustred_core::engine::overworld::{npc_movement, auto_movement}`, `home::npc_movement` | R8a | golden pallet_oak |
| `home/map_objects.asm:SetSpriteFacingDirectionAndDelay`, `DecodeRLEList`, `SetSpriteMovementBytesToFF`; `engine/overworld/toggleable_objects.asm:ShowObject`, `HideObject`; `engine/overworld/emotion_bubbles.asm:EmotionBubble`; `home/vcopy.asm:UpdateMovingBgTiles` | `rustred_core::home::map_objects`, `engine::overworld::{toggleable_objects, emotion_bubbles}`, `home::vcopy` | R8a | golden |
| `home/pokemon.asm:LoadFlippedFrontSpriteByMonIndex`; `engine/battle/core.asm:CopyUncompressedPicToHL` (`.flipped`); `home/load_font.asm:LoadHpBarAndStatusTilePatterns`; `home/reset_player_sprite.asm`; `home/tilemap.asm:FillMemory`; `engine/overworld/clear_variables.asm` (pełne); `scripts/RedsHouse2F.asm` | `rustred_core::home::{pokemon, load_font, reset_player_sprite, tilemap}`, `engine::{battle::core, overworld::clear_variables}`, `scripts::reds_house_2f` | R7b | golden przemowa |

## Dane (parsery `rustred-asm`)

| Plik / makro w pokered | Rust | Etap |
|---|---|---|
| wyrażenia RGBDS (`rgbasm(5)`) | `rustred_asm::expr::evaluate` | R2 |
| `DEF … EQU/=`, `REDEF`, `const_def`, `const`, `const_export`, `shift_const`, `const_skip`, `const_next`, `dw_const`, `map_const`, `IF/ELSE/ENDC` | `rustred_asm::consts::Constants` | R2 |
| `home/fade.asm:FadePal1–8` (makro `dc`) | `rustred_asm::palettes::read_fade_palettes` | R2 |
| `home/palettes.asm:GBPalNormal` | `rustred_asm::palettes::read_normal_palette` | R2 |
| `pokered.sym` | `rustred_asm::sym::read_sym` | R2 |
| `data/maps/map_header_pointers.asm`, `data/maps/headers/*.asm`, `data/maps/objects/*.asm` (blok obramowania), `maps.asm` + `maps/*.blk` | `rustred_asm::maps::load_maps` | R2 |
| `data/tilesets/tileset_headers.asm`, `gfx/tilesets.asm`, `gfx/tilesets/*.png`, `gfx/blocksets/*.bst` | `rustred_asm::maps::load_tilesets` | R2 |
| `data/tilesets/collision_tile_ids.asm` (`<Tileset>_Coll`, makro `coll_tiles`) | `rustred_asm::tables::read_terminated` w `load_tilesets` | R3 |
| `macros/scripts/maps.asm:connection` (dane w `data/maps/headers/*.asm`) | `rustred_asm::maps::read_connections` | R3 |
| `data/tilesets/pair_collision_tile_ids.asm:TilePairCollisionsLand`, `data/tilesets/ledge_tiles.asm:LedgeTiles`, `engine/overworld/player_animations.asm:PlayerJumpingYScreenCoords`, `engine/overworld/ledges.asm:LedgeHoppingShadowOAMBlock` | `rustred_asm::tables::read_label_bytes` / `read_terminated` w `rustred_asm::loader::load_overworld_data` | R3 |
| `data/maps/objects/*.asm` (`warp_event`, liczba `object_event`) | `rustred_asm::maps::read_warps`, `load_maps` | R4 |
| `data/tilesets/door_tile_ids.asm`, `warp_tile_ids.asm`, `warp_carpet_tile_ids.asm`, `dungeon_tilesets.asm`, `warp_pad_hole_tile_ids.asm` | `rustred_asm::tables::{read_pointer_table, read_list_at, read_terminated}` | R4 |
| `data/maps/special_warps.asm:FlyWarpDataPtr` | `rustred_asm::tables::read_fly_warps` | R4 |
| `data/sprites/facings.asm:SpriteFacingAndAnimationTable` | `rustred_asm::tables::read_sprite_facing` | R3 |
| `gfx/sprites/red.png` (`RedSprite`), `gfx/overworld/shadow.png` (`LedgeHoppingShadow`) | `rustred_asm::loader::load_overworld_data` | R3 |
| `macros/scripts/text.asm` (makra tekstu), `constants/charmap.asm`, `text/*.asm`, `data/text/*.asm`, `scripts/*.asm` | `rustred_asm::texts::{TextEncoder, read_charmap, read_labels}`, `loader::load_text_data` | R5 |
| `TextPointers`, `bg_event` (tabliczki), `hidden_events.asm` (`hidden_event`, `hidden_text_predef`) | `rustred_asm::texts::{read_text_pointers, read_bg_events, read_hidden_events, hidden_events}` | R5 |
| `data/tilesets/bookshelf_tile_ids.asm`, `data/text_predef_pointers.asm`, `SilphCoMapList` | `rustred_asm::texts::{read_bookshelves, read_text_predefs}`, `loader` | R5 |
| `gfx/font/font.png`, `gfx/font/font_extra.png` (ramki okna) | `rustred_asm::loader::load_text_data` | R5 |
| `data/sprites/sprites.asm`, `gfx/sprites.asm`, `data/maps/sprite_sets.asm` | `rustred_asm::sprites::load_sprite_data` | R5 |
| `tileset_headers.asm` (`TILEANIM_*`), `pokered.sym` (banki) | `rustred_asm::maps::read_tileset_headers`, `loader` | R5 |
| `data/maps/objects/*.asm` (`object_event`, `object_const_def`), stałe `TEXT_*` z `scripts/*.asm` (`def_text_pointers`, `dw_const`) | `rustred_asm::objects::{read_object_events, read_object_consts, text_constants}` | R6 |
| `data/maps/toggleable_objects.asm` (`toggleable_objects_for`, `toggle_object_state`) | `rustred_asm::objects::read_toggleable_objects` | R6 |
| `trainer_const`, `add_tm`/`add_hm` (`constants/trainer_constants.asm`, `item_constants.asm`); dalsze kafelki grafik sprite'ów w sekcji `gfx/sprites.asm` | `rustred_asm::consts::Constants`, `rustred_asm::sprites::load_sprite_data` | R6 |
| `gfx/splash/*.png`, `gfx/title/*.png`, `gfx/intro/*.png` (`--columns`, `tools/gfx --remove-duplicates --preserve`), `gfx/intro/gengar_*.tilemap`, `gfx/battle/move_anim_1.png` (`--trim-whitespace`), `gfx/pokemon/front/*.png` (przez `base_stats` i `gfx/pics.asm`) | `rustred_asm::intro::load_intro_data`, `rustred_asm::image::{remove_duplicates, trim_whitespace}` | R7a |
| `engine/movie/{intro,splash,title,title2}.asm` (`db`, `dbsprite`, `next`, `"@"`, etykiety lokalne bez dwukropka), `data/pokemon/title_mons.asm` | `rustred_asm::tables::read_label_bytes`, `rustred_asm::intro` | R7a |
| `gfx/pics.asm` (`ProfOakPic`, `Rival1Pic`), `gfx/player.asm`, `data/icon_pointers.asm` (`mon_icon_header`), `engine/gfx/mon_icons.asm` (`INC_FRAME_*`), `gfx/font/font_battle_extra.png`, `ED.png`, `data/text/alphabets.asm`, `constants/player_constants.asm` (`EQUS`, wersja RED), `data/maps/special_warps.asm:NewGameWarp`, `IntroFadePalettes` (`dc`) | `rustred_asm::oak_speech::load_oak_speech_data` | R7b |
| `data/pokemon/{names,dex_order,base_stats,dex_entries,dex_text,evos_moves,menu_icons}.asm`, `data/moves/moves.asm` (`percent`), `data/growth_rates.asm`, `gfx/pokedex/pokedex.png`, `gfx/battle/balls.png`, `BANK(Moves)` z `pokered.sym` | `rustred_asm::pokemon::load_pokemon_data` | R8b |
| `data/wild/grass_water.asm`, `data/wild/maps/*.asm` (`IF DEF(_RED)`), `data/wild/probabilities.asm` (`wild_chance`), `data/maps/dungeon_maps.asm`, tabele `battle_transitions.asm`, `draw_hud_pokeball_gfx.asm`, `gfx/battle/*.png`, `gfx/font/font_battle_extra.png`, `gfx/overworld/battle_transition.png`, `gfx/pokemon/back/*.png`, `gfx/pokemon/downscaled_*.tilemap`, `data/pokemon/mew.asm`, `data/moves/animations.asm`, `data/battle_anims/*.asm`, `data/text_boxes.asm` | `rustred_asm::battle::{load_battle_data, load_anim_data, read_wild_map, read_slot_chances}`, `rustred_asm::texts::read_text_boxes`, `rustred_asm::intro::read_pic` | R9a |
| `data/moves/names.asm` (`li`), `data/types/names.asm`, `type_matchups.asm`, `data/battle/stat_modifiers.asm`, `critical_hit_moves.asm`, `data/moves/grammar.asm`, `gfx/pokemon/front.tilemap`, `data/battle/{residual_effects_1,residual_effects_2,always_happen_effects,set_damage_effects,special_effects}.asm`, `constants/{move_effect,move,type}_constants.asm` | `rustred_asm::battle::load_turn_data`, `rustred_core::engine::battle::consts` (test zgodności) | R9b1 |
| `home/vcopy.asm:FlowerTile1–3`, `engine/overworld/emotion_bubbles.asm` (grafiki, `EmotionBubblesOAMBlock`); bloki spoza blocksetu z bajtów sekcji `gfx/tilesets.asm` | `rustred_asm::loader::load_overworld_data`, `rustred_asm::maps::load_tilesets` | R8a |
| `gfx/tilesets.asm` (bajty sekcji, $600 od `_GFX`), `Makefile` (`--trim-whitespace`, `--preserve` dla tilesetów) | `rustred_asm::maps::load_tilesets`, `rustred_asm::image::{trim_whitespace_preserving, tiles_to_2bpp, tiles_from_2bpp}` | R7b |

## Narzędzia spoza ROM-u

| Narzędzie | Rust | Odpowiednik w PyRed |
|---|---|---|
| ustawienie gracza na mapie (teleport bez przejścia) | `rustred_core::tools::place_player` | `pyred/overworld/warps.py:teleport` |
| render do PNG, pomiary, klatka intro | `rustred-headless render`, `pomiar`, `intro` | `tools/reference.py` (zrzuty), skrypty pomiarów |
| obraz LCD (tło + sprite'y) | `rustred_core::render::render` | `pyred/overworld/map.py` + rysowanie sprite'ów |
| golden trace z emulatora | `rustred-golden nagraj` (`crates/golden`) | `tools/reference.py` (PyBoy) |
| LOKACJE (lista i teleport) | `rustred_core::tools::{locations, outdoor_start, place_player_on_warp}` | `pyred/locations.py`, `pyred/overworld/warps.py:teleport` |
| #16 Dzika walka, #18 Następny dziki | `rustred_core::tools::{force_wild_encounter, next_grass, grass_positions}`, `port::HostRequest` | `pyred/battle.py:try_wild_encounter`, `pyred/story.py` |
| zrzuty i bajty RAM emulatora (diagnostyka trace'ów) | `rustred-golden nagraj --zrzuty N`, `--ram K1-K2:$ADRES:N` | — |
| pomiar czasów obrazków i krzyków 151 gatunków (tabele `home::pomiary`) | `rustred-golden pomiar` | — |
| wyrocznie VBlank w trace'ach: `# pc K: Etykieta $HL`, `# przerwane losowanie`, `# przerwanie przycisków` (D67) | `rustred-golden nagraj`, `home::update_sprites::{work_vblank_at, work_vblank_at_hl, work_vblank_at_hl_in}`, `Gb::{random_needs_vblank, apply_random_interrupt}` | — |
