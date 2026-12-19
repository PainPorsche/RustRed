//! `engine/movie/trade.asm`: animacja wymiany z Game Boyem gracza po lewej (wymiany z NPC, ETAP R43).

use crate::engine::battle::animations::{copy_tile_ids_from_list, move_animation};
use crate::engine::gfx::mon_icons::{load_mon_party_sprite_gfx, write_mon_party_sprite_oam_by_species};
use crate::engine::movie::trade2::{trade_print_enemy_mon_info_text, trade_print_player_mon_info_text};
use crate::exec::GameResult;
use crate::home::clear_sprites::clear_sprites;
use crate::home::copy2::{clear_screen, copy_screen_tile_buffer_to_vram};
use crate::home::delay::delay_frames;
use crate::home::fade::load_gb_pal;
use crate::home::lcd::{disable_lcd, enable_lcd};
use crate::home::names::get_mon_name;
use crate::home::oam::write_oam_block;
use crate::home::palettes::delay3;
use crate::home::pokemon::{get_mon_header, load_flipped_front_sprite_by_mon_index, play_cry};
use crate::home::text::{clear_screen_area, coord, text_box_border};
use crate::home::tilemap::fill_memory;
use crate::home::vblank::delay_frame;
use crate::hw::{
    BIT_NO_TEXT_DELAY, ICON_TRADEBUBBLE, ICONOFFSET, LCDC_BG_9C00, LCDC_BG_ON, LCDC_DEFAULT, LCDC_OBJ_ON,
    LCDC_ON, LCDC_WIN_ON, OAM_PAL1, OAM_XFLIP, OAM_YFLIP, REDRAW_ROW, TRADE_BALL_DROP_ANIM,
    TRADE_BALL_POOF_ANIM, TRADE_BALL_SHAKE_ANIM, TRADE_BALL_TILT_ANIM, ch,
};
use crate::mem::{Gb, V_BG_MAP0, V_CHARS2};
use crate::ram::{
    W_ANIMATION_ID, W_ANIMATION_TYPE, W_LEFT_GB_MON_SPECIES, W_LINK_CABLE_ANIM_BULGE_TOGGLE,
    W_MON_PARTY_SPRITE_SPECIES, W_RIGHT_GB_MON_SPECIES, W_STRING_BUFFER, W_TRADED_ENEMY_MON_SPECIES,
    W_TRADED_MON_MOVING_RIGHT, W_TRADED_PLAYER_MON_SPECIES, W_WHOLE_SCREEN_PALETTE_MON_SPECIES,
};

/// `vBGMap1` ($9C00).
const V_BG_MAP1: u16 = 0x9C00;
/// `rLCDC` animacji: okno z `vBGMap0`, tło z `vBGMap1`, sprite'y 8 × 8 (`LCDC_ON | LCDC_WIN_9800 | LCDC_WIN_ON |
/// LCDC_BLOCK21 | LCDC_BG_9C00 | LCDC_OBJ_8 | LCDC_OBJ_ON | LCDC_BG_ON`).
const LCDC_TRADE_WINDOW: u8 = LCDC_ON | LCDC_WIN_ON | LCDC_BG_9C00 | LCDC_OBJ_ON | LCDC_BG_ON;
/// Jak [`LCDC_TRADE_WINDOW`], ale bez okna (`LCDC_WIN_OFF`).
const LCDC_TRADE_NO_WINDOW: u8 = LCDC_ON | LCDC_BG_9C00 | LCDC_OBJ_ON | LCDC_BG_ON;
/// `Trade_BallInsideLinkCableOAMBlock`.
const BALL_INSIDE_LINK_CABLE_OAM_BLOCK: [[u8; 2]; 4] = [
    [0x7E, 0],
    [0x7E, OAM_XFLIP],
    [0x7E, OAM_YFLIP],
    [0x7E, OAM_XFLIP | OAM_YFLIP],
];

/// Kroki sekwencji `InternalClockTradeFuncSequence`.
#[derive(Debug, Clone, Copy)]
enum TradeFunc {
    /// `LoadTradingGFXAndMonNames`.
    LoadTradingGfxAndMonNames,
    /// `Trade_ShowPlayerMon`.
    ShowPlayerMon,
    /// `Trade_DrawOpenEndOfLinkCable`.
    DrawOpenEndOfLinkCable,
    /// `Trade_AnimateBallEnteringLinkCable`.
    AnimateBallEnteringLinkCable,
    /// `Trade_AnimLeftToRight`.
    AnimLeftToRight,
    /// `Trade_Delay100`.
    Delay100,
    /// `Trade_ShowClearedWindow`.
    ShowClearedWindow,
    /// `PrintTradeWentToText`.
    PrintTradeWentToText,
    /// `PrintTradeForSendsText`.
    PrintTradeForSendsText,
    /// `PrintTradeFarewellText`.
    PrintTradeFarewellText,
    /// `Trade_AnimRightToLeft`.
    AnimRightToLeft,
    /// `Trade_ShowEnemyMon`.
    ShowEnemyMon,
    /// `Trade_Cleanup`.
    Cleanup,
}

/// `InternalClockTradeFuncSequence`.
const INTERNAL_CLOCK_TRADE_FUNC_SEQUENCE: [TradeFunc; 16] = [
    TradeFunc::LoadTradingGfxAndMonNames,
    TradeFunc::ShowPlayerMon,
    TradeFunc::DrawOpenEndOfLinkCable,
    TradeFunc::AnimateBallEnteringLinkCable,
    TradeFunc::AnimLeftToRight,
    TradeFunc::Delay100,
    TradeFunc::ShowClearedWindow,
    TradeFunc::PrintTradeWentToText,
    TradeFunc::PrintTradeForSendsText,
    TradeFunc::PrintTradeFarewellText,
    TradeFunc::AnimRightToLeft,
    TradeFunc::ShowClearedWindow,
    TradeFunc::DrawOpenEndOfLinkCable,
    TradeFunc::ShowEnemyMon,
    TradeFunc::Delay100,
    TradeFunc::Cleanup,
];

/// Animacja wymiany z Game Boyem gracza po lewej: Pokémon gracza wchodzi w kabel, przechodzi na prawy Game Boy,
/// teksty, Pokémon przeciwnika wraca i wychodzi z kabla.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `InternalClockTradeAnim`, `TradeAnimCommon` (zapis i przywrócenie `wOptions`, `hSCY`,
/// `hSCX`; `wOptions = 0`), `InternalClockTradeFuncSequence`.
///
/// # Uproszczenia
/// `ExternalClockTradeAnim` (kabel, Game Boy gracza po prawej, `Trade_SlideTextBoxOffScreen` po Pokémonie
/// przeciwnika, `Trade_SwapNames`, `PrintTradeWillTradeText`) — klub kablowy poza zakresem.
///
/// # Errors
/// Soft reset w tekstach.
pub async fn internal_clock_trade_anim(gb: &mut Gb) -> GameResult {
    let player = gb.r8(W_TRADED_PLAYER_MON_SPECIES);
    gb.w8(W_LEFT_GB_MON_SPECIES, player);
    let enemy = gb.r8(W_TRADED_ENEMY_MON_SPECIES);
    gb.w8(W_RIGHT_GB_MON_SPECIES, enemy);
    let (options, scy, scx) = (gb.wram.options, gb.hram.scy, gb.hram.scx);
    gb.wram.options = 0;
    gb.hram.scy = 0;
    gb.hram.scx = 0;
    for func in INTERNAL_CLOCK_TRADE_FUNC_SEQUENCE {
        Box::pin(trade_func(gb, func)).await?;
    }
    gb.hram.scx = scx;
    gb.hram.scy = scy;
    gb.wram.options = options;
    Ok(())
}

/// Jeden krok sekwencji (`TradeFuncPointerTable`).
async fn trade_func(gb: &mut Gb, func: TradeFunc) -> GameResult {
    match func {
        TradeFunc::LoadTradingGfxAndMonNames => load_trading_gfx_and_mon_names(gb),
        TradeFunc::ShowPlayerMon => trade_show_player_mon(gb).await?,
        TradeFunc::DrawOpenEndOfLinkCable => trade_draw_open_end_of_link_cable(gb).await,
        TradeFunc::AnimateBallEnteringLinkCable => trade_animate_ball_entering_link_cable(gb).await,
        TradeFunc::AnimLeftToRight => trade_anim_left_to_right(gb).await?,
        TradeFunc::Delay100 => delay_frames(gb, 100).await,
        TradeFunc::ShowClearedWindow => trade_show_cleared_window(gb).await,
        TradeFunc::PrintTradeWentToText => {
            print(gb, "_TradeWentToText").await?;
            delay_frames(gb, 200).await;
            trade_slide_text_box_off_screen(gb).await;
        }
        TradeFunc::PrintTradeForSendsText => {
            print(gb, "_TradeForText").await?;
            delay_frames(gb, 80).await;
            print(gb, "_TradeSendsText").await?;
            delay_frames(gb, 80).await;
        }
        TradeFunc::PrintTradeFarewellText => {
            print(gb, "_TradeWavesFarewellText").await?;
            delay_frames(gb, 80).await;
            print(gb, "_TradeTransferredText").await?;
            delay_frames(gb, 80).await;
            trade_slide_text_box_off_screen(gb).await;
        }
        TradeFunc::AnimRightToLeft => trade_anim_right_to_left(gb).await?,
        TradeFunc::ShowEnemyMon => trade_show_enemy_mon(gb).await?,
        TradeFunc::Cleanup => {
            load_gb_pal(gb);
            gb.wram.status_flags5 &= !(1 << BIT_NO_TEXT_DELAY);
        }
    }
    Ok(())
}

/// `PrintText` tekstu `text_far label`.
async fn print(gb: &mut Gb, label: &str) -> GameResult {
    crate::engine::text_asm::print_far(gb, label).await.map(|_| ())
}

/// `Trade_ClearTileMap`: `wTileMap` wypełnione spacjami.
fn trade_clear_tile_map(gb: &mut Gb) {
    gb.wram.tile_map.fill(ch::SPACE);
}

/// `Trade_CopyTileMapToVRAM`: automatyczna kopia `wTileMap` przez 3 klatki.
async fn trade_copy_tile_map_to_vram(gb: &mut Gb) {
    gb.hram.auto_bg_transfer_enabled = 1;
    delay3(gb).await;
    gb.hram.auto_bg_transfer_enabled = 0;
}

/// Grafika wymiany do VRAM przy wyłączonym LCD, obie mapy tła wyczyszczone, nazwy obu gatunków.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `LoadTradingGFXAndMonNames` (`TradingAnimationGraphics` do `vChars2` od $31,
/// `TradingAnimationGraphics2` do `vSprites` od $7C, `FillMemory` 2 × `TILEMAP_AREA`, `wUpdateSpritesEnabled = $FF`,
/// `BIT_NO_TEXT_DELAY`, `rOBP0 = $E4` bez SGB; nazwa gracza do `wStringBuffer`, przeciwnika w `wNameBuffer`).
fn load_trading_gfx_and_mon_names(gb: &mut Gb) {
    trade_clear_tile_map(gb);
    disable_lcd(gb);
    let gfx = gb.data.map_events.trading_gfx.clone();
    gb.vram.write_tiles(V_CHARS2 + 0x31, &gfx);
    let gfx2 = gb.data.map_events.trading_gfx2.clone();
    gb.vram.write_tiles(0x7C, &gfx2);
    fill_memory(gb, V_BG_MAP0, 2 * 0x400, ch::SPACE);
    clear_sprites(gb);
    gb.wram.update_sprites_enabled = 0xFF;
    gb.wram.status_flags5 |= 1 << BIT_NO_TEXT_DELAY;
    gb.io.obp0 = 0xE4;
    enable_lcd(gb);
    gb.hram.auto_bg_transfer_enabled = 0;
    gb.wram.pokedex_num = gb.r8(W_TRADED_PLAYER_MON_SPECIES); // wNamedObjectIndex
    get_mon_name(gb);
    let name = gb.wram.name_buffer;
    gb.copy_bytes_to(W_STRING_BUFFER, name.get(..11).unwrap_or_default());
    gb.wram.pokedex_num = gb.r8(W_TRADED_ENEMY_MON_SPECIES);
    get_mon_name(gb);
}

/// Opis i obrazek Pokémona gracza wjeżdżają z prawej, potem Poké Ball połyka Pokémona i spada; krzyk.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_ShowPlayerMon` (`.slideScreenLoop`: `rWX` i `hSCX` od $7E co 2 w dół,
/// `Trade_Delay80`, `TRADE_BALL_POOF_ANIM`, `TRADE_BALL_DROP_ANIM`, `PlayCry`).
async fn trade_show_player_mon(gb: &mut Gb) -> GameResult {
    gb.io.lcdc = LCDC_TRADE_WINDOW;
    gb.hram.wy = 0x50;
    gb.io.wx = 0x86;
    gb.hram.scx = 0x86;
    gb.hram.auto_bg_transfer_enabled = 0;
    text_box_border(gb, coord(4, 0), 6, 10);
    trade_print_player_mon_info_text(gb).await?;
    copy_screen_tile_buffer_to_vram(gb, 0x98).await;
    clear_screen(gb).await;
    let species = gb.r8(W_TRADED_PLAYER_MON_SPECIES);
    trade_load_mon_sprite(gb, species).await;
    let mut a: u8 = 0x7E;
    while a != 0 {
        delay_frame(gb).await;
        gb.io.wx = a;
        gb.hram.scx = a;
        a = a.wrapping_sub(2);
    }
    delay_frames(gb, 80).await;
    trade_show_animation(gb, TRADE_BALL_POOF_ANIM).await;
    trade_show_animation(gb, TRADE_BALL_DROP_ANIM).await;
    play_cry(gb, species).await;
    gb.hram.auto_bg_transfer_enabled = 0;
    Ok(())
}

/// Otwarty koniec kabla na środku ekranu z dźwiękiem leczenia.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_DrawOpenEndOfLinkCable` (`Trade_CopyCableTilesOffScreen` do `vBGMap1 + $8C`
/// — kopiuje puste kafelki, jak w oryginale; `hSCX = $A0`, `TILEMAP_LINK_CABLE` w (6, 2), `SFX_HEAL_HP`,
/// 20 × `hSCX += 4` bez czekania).
async fn trade_draw_open_end_of_link_cable(gb: &mut Gb) {
    trade_clear_tile_map(gb);
    copy_screen_tile_buffer_to_vram(gb, 0x98).await;
    trade_copy_cable_tiles_off_screen(gb, V_BG_MAP1 + 0x8C).await;
    gb.hram.scx = 0xA0;
    delay_frame(gb).await;
    gb.io.lcdc = LCDC_TRADE_NO_WINDOW;
    let tiles = gb.data.map_events.link_cable_tilemap.clone();
    copy_tile_ids_from_list(gb, coord(6, 2), 0, &tiles, 3, 12);
    trade_copy_tile_map_to_vram(gb).await;
    crate::home::audio::play_sound(gb, crate::home::audio::Sfx::HealHp);
    gb.hram.scx = gb.hram.scx.wrapping_add(4 * 20);
}

/// Poké Ball potrząsa się i jedzie kablem w prawo z pulsującym kablem i dźwiękiem co 3 klatki.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_AnimateBallEnteringLinkCable` (`TRADE_BALL_SHAKE_ANIM`, `rOBP0 = %11100100`,
/// `.moveBallInsideLinkCableLoop`: X od $60 co 4 do $A0, `wLinkCableAnimBulgeToggle` → kafelek $7E/$7F,
/// `SFX_TINK`; `.ballSpriteReachedEdgeOfScreen`).
async fn trade_animate_ball_entering_link_cable(gb: &mut Gb) {
    trade_show_animation(gb, TRADE_BALL_SHAKE_ANIM).await;
    delay_frames(gb, 10).await;
    gb.io.obp0 = 0b1110_0100;
    gb.w8(W_LINK_CABLE_ANIM_BULGE_TOGGLE, 0);
    let (y, mut x): (u8, u8) = (0x20, 0x60);
    loop {
        write_oam_block(gb, 0, y, x, &BALL_INSIDE_LINK_CABLE_OAM_BLOCK);
        let toggle = gb.r8(W_LINK_CABLE_ANIM_BULGE_TOGGLE) ^ 1;
        gb.w8(W_LINK_CABLE_ANIM_BULGE_TOGGLE, toggle);
        for sprite in 0..4 {
            if let Some(tile) = gb.wram.shadow_oam.get_mut(sprite * 4 + 2) {
                *tile = toggle.wrapping_add(0x7E);
            }
        }
        delay3(gb).await;
        x = x.wrapping_add(4);
        if x >= 0xA0 {
            break;
        }
        crate::home::audio::play_sound(gb, crate::home::audio::Sfx::Tink);
    }
    clear_sprites(gb);
    gb.hram.auto_bg_transfer_enabled = 1;
    clear_screen(gb).await;
    copy_screen_tile_buffer_to_vram(gb, 0x98).await;
    delay3(gb).await;
    gb.hram.auto_bg_transfer_enabled = 0;
}

/// Pokémon w bańce przechodzi kablem z lewego Game Boya do prawego.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_AnimLeftToRight` (baza OAM ($54, $1C), `Trade_DrawLeftGameboy`,
/// `Trade_CopyCableTilesOffScreen` do `vBGMap1 + $8C`, 6 + 4 + 6 odcinków poziomo, `Trade_AnimMonMoveVertical`).
async fn trade_anim_left_to_right(gb: &mut Gb) -> GameResult {
    trade_init_gameboy_transfer_gfx(gb).await;
    gb.w8(W_TRADED_MON_MOVING_RIGHT, 1);
    gb.io.obp0 = 0b1110_0100;
    gb.wram.base_coord_x = 0x54;
    gb.wram.base_coord_y = 0x1C;
    let species = gb.r8(W_LEFT_GB_MON_SPECIES);
    gb.w8(W_MON_PARTY_SPRITE_SPECIES, species);
    trade_write_circled_mon_oam(gb);
    trade_draw_left_gameboy(gb).await?;
    trade_copy_tile_map_to_vram(gb).await;
    trade_draw_cable_across_screen(gb);
    trade_copy_cable_tiles_off_screen(gb, V_BG_MAP1 + 0x8C).await;
    trade_anim_mon_move_horizontal(gb, 6).await;
    gb.hram.auto_bg_transfer_enabled = 1;
    trade_draw_cable_across_screen(gb);
    trade_anim_mon_move_horizontal(gb, 4).await;
    trade_draw_right_gameboy(gb).await?;
    trade_anim_mon_move_horizontal(gb, 6).await;
    gb.hram.auto_bg_transfer_enabled = 0;
    trade_anim_mon_move_vertical(gb).await;
    clear_sprites(gb);
    Ok(())
}

/// Pokémon w bańce wraca kablem z prawego Game Boya do lewego.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_AnimRightToLeft` (baza OAM ($64, $44), `Trade_DrawRightGameboy`,
/// `Trade_CopyCableTilesOffScreen` do `vBGMap1 + $94`, najpierw pionowo, potem 6 + 4 + 6 odcinków).
async fn trade_anim_right_to_left(gb: &mut Gb) -> GameResult {
    trade_init_gameboy_transfer_gfx(gb).await;
    gb.w8(W_TRADED_MON_MOVING_RIGHT, 0);
    gb.wram.base_coord_x = 0x64;
    gb.wram.base_coord_y = 0x44;
    let species = gb.r8(W_RIGHT_GB_MON_SPECIES);
    gb.w8(W_MON_PARTY_SPRITE_SPECIES, species);
    trade_write_circled_mon_oam(gb);
    trade_draw_right_gameboy(gb).await?;
    trade_copy_tile_map_to_vram(gb).await;
    trade_draw_cable_across_screen(gb);
    trade_copy_cable_tiles_off_screen(gb, V_BG_MAP1 + 0x94).await;
    trade_anim_mon_move_vertical(gb).await;
    trade_anim_mon_move_horizontal(gb, 6).await;
    gb.hram.auto_bg_transfer_enabled = 1;
    trade_draw_cable_across_screen(gb);
    trade_anim_mon_move_horizontal(gb, 4).await;
    trade_draw_left_gameboy(gb).await?;
    trade_anim_mon_move_horizontal(gb, 6).await;
    gb.hram.auto_bg_transfer_enabled = 0;
    clear_sprites(gb);
    Ok(())
}

/// Czysty ekran, ikony drużyny w VRAM, okno schowane.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_InitGameboyTransferGfx`, `Trade_LoadMonPartySpriteGfx` (`rOBP1 = %11010000`,
/// `LoadMonPartySpriteGfx`).
async fn trade_init_gameboy_transfer_gfx(gb: &mut Gb) {
    gb.hram.auto_bg_transfer_enabled = 1;
    clear_screen(gb).await;
    gb.hram.auto_bg_transfer_enabled = 0;
    gb.io.obp1 = 0b1101_0000;
    load_mon_party_sprite_gfx(gb).await;
    delay_frame(gb).await;
    gb.io.lcdc = LCDC_TRADE_WINDOW;
    gb.hram.scx = 0;
    gb.hram.wy = 0x90;
}

/// Lewy Game Boy z wychodzącym kablem i ramką z imieniem gracza.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_DrawLeftGameboy` (kabel $5D + 8 × $5E od (11, 4), `TILEMAP_GAME_BOY` w (5, 3),
/// ramka w (4, 12), `wPlayerName` w (5, 14), `DelayFrame`).
async fn trade_draw_left_gameboy(gb: &mut Gb) -> GameResult {
    trade_clear_tile_map(gb);
    crate::home::text::poke(gb, coord(11, 4), 0x5D);
    for column in 12..20 {
        crate::home::text::poke(gb, coord(column, 4), 0x5E);
    }
    let tiles = gb.data.map_events.game_boy_tilemap.clone();
    copy_tile_ids_from_list(gb, coord(5, 3), 0, &tiles, 8, 6);
    text_box_border(gb, coord(4, 12), 2, 7);
    let name = crate::ram::W_PLAYER_NAME;
    crate::home::text::place_string(gb, crate::home::text::Src::Ram(name), coord(5, 14)).await?;
    delay_frame(gb).await;
    Ok(())
}

/// Prawy Game Boy z kablem wchodzącym z lewej i z góry oraz ramką z imieniem przeciwnika.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_DrawRightGameboy` (14 × $5E od (0, 4), $5F, 4 × $61, $60 i $5D w kolumnach
/// 14 i 13, `TILEMAP_GAME_BOY` w (7, 8), ramka w (6, 0), `wLinkEnemyTrainerName` w (7, 2), `DelayFrame`).
async fn trade_draw_right_gameboy(gb: &mut Gb) -> GameResult {
    use crate::home::text::poke;
    trade_clear_tile_map(gb);
    for column in 0..14 {
        poke(gb, coord(column, 4), 0x5E);
    }
    poke(gb, coord(14, 4), 0x5F);
    for row in 5..9 {
        poke(gb, coord(14, row), 0x61);
    }
    poke(gb, coord(14, 9), 0x60);
    poke(gb, coord(13, 9), 0x5D);
    let tiles = gb.data.map_events.game_boy_tilemap.clone();
    copy_tile_ids_from_list(gb, coord(7, 8), 0, &tiles, 8, 6);
    text_box_border(gb, coord(6, 0), 2, 7);
    let name = crate::ram::W_LINK_ENEMY_TRAINER_NAME;
    crate::home::text::place_string(gb, crate::home::text::Src::Ram(name), coord(7, 2)).await?;
    delay_frame(gb).await;
    Ok(())
}

/// `Trade_DrawCableAcrossScreen`: sam kabel przez cały wiersz 4.
fn trade_draw_cable_across_screen(gb: &mut Gb) {
    trade_clear_tile_map(gb);
    for column in 0..20 {
        crate::home::text::poke(gb, coord(column, 4), 0x5E);
    }
}

/// Kopiuje wiersze 4–5 `wTileMap` przez VBlank pod `dest` (poza ekran — kabel ciągnie się przy przewijaniu)
/// i czeka 10 klatek.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_CopyCableTilesOffScreen` (`CopyToRedrawRowOrColumnSrcTiles` z (0, 4),
/// `hRedrawRowOrColumnDest`, `REDRAW_ROW`).
async fn trade_copy_cable_tiles_off_screen(gb: &mut Gb, dest: u16) {
    let start = 4 * crate::mem::SCREEN_WIDTH;
    if let Some(src) = gb.wram.tile_map.get(start..start + 2 * crate::mem::SCREEN_WIDTH) {
        gb.wram.redraw_row_or_column_src_tiles.copy_from_slice(src);
    }
    gb.hram.redraw_row_or_column_dest = dest;
    gb.hram.redraw_row_or_column_mode = REDRAW_ROW;
    delay_frames(gb, 10).await;
}

/// `b` odcinków po 16 pikseli przewijania tła (8 klatek po 2 px), po każdym zmiana klatki ikony.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_AnimMonMoveHorizontal` (`.scrollLoop`, `Trade_AnimCircledMon`).
async fn trade_anim_mon_move_horizontal(gb: &mut Gb, b: u8) {
    let right = gb.r8(W_TRADED_MON_MOVING_RIGHT) == 1;
    for _ in 0..b {
        for _ in 0..8 {
            gb.hram.scx = if right {
                gb.hram.scx.wrapping_add(2)
            } else {
                gb.hram.scx.wrapping_sub(2)
            };
            delay_frame(gb).await;
        }
        trade_anim_circled_mon(gb);
    }
}

/// Miganie kabla (`rBGP ^ $3C`) i druga klatka ikony oraz bańki (kafelki 20 sprite'ów `^ ICONOFFSET`).
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_AnimCircledMon`.
fn trade_anim_circled_mon(gb: &mut Gb) {
    gb.io.bgp ^= 0x3C;
    for sprite in 0..20 {
        if let Some(tile) = gb.wram.shadow_oam.get_mut(sprite * 4 + 2) {
            *tile ^= ICONOFFSET;
        }
    }
}

/// Ikona gatunku `wMonPartySpriteSpecies` w bańce (4 bloki) przesunięta o bazę.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_WriteCircledMonOAM` (`WriteMonPartySpriteOAMBySpecies`,
/// `Trade_WriteCircleOAMBlock` z `Trade_CircleOAMBlocks`, `Trade_AddOffsetsToOAMCoords`).
fn trade_write_circled_mon_oam(gb: &mut Gb) {
    let species = gb.r8(W_MON_PARTY_SPRITE_SPECIES);
    write_mon_party_sprite_oam_by_species(gb, species);
    let base = ICON_TRADEBUBBLE << 2;
    let attr = OAM_PAL1;
    let blocks: [([[u8; 2]; 4], u8, u8); 4] = [
        (
            [[base, attr], [base + 1, attr], [base + 2, attr], [base + 3, attr]],
            8,
            8,
        ),
        (
            [
                [base + 1, attr | OAM_XFLIP],
                [base, attr | OAM_XFLIP],
                [base + 3, attr | OAM_XFLIP],
                [base + 2, attr | OAM_XFLIP],
            ],
            24,
            8,
        ),
        (
            [
                [base + 2, attr | OAM_YFLIP],
                [base + 3, attr | OAM_YFLIP],
                [base, attr | OAM_YFLIP],
                [base + 1, attr | OAM_YFLIP],
            ],
            8,
            24,
        ),
        (
            [
                [base + 3, attr | OAM_XFLIP | OAM_YFLIP],
                [base + 2, attr | OAM_XFLIP | OAM_YFLIP],
                [base + 1, attr | OAM_XFLIP | OAM_YFLIP],
                [base, attr | OAM_XFLIP | OAM_YFLIP],
            ],
            24,
            24,
        ),
    ];
    for (block, (tiles, x, y)) in (1_u8..).zip(blocks) {
        write_oam_block(gb, block, y, x, &tiles);
    }
    trade_add_offsets_to_oam_coords(gb);
}

/// `Trade_AddOffsetsToOAMCoords`: do Y i X 20 sprite'ów dodaje `wBaseCoordY` i `wBaseCoordX`.
fn trade_add_offsets_to_oam_coords(gb: &mut Gb) {
    let (y, x) = (gb.wram.base_coord_y, gb.wram.base_coord_x);
    for sprite in 0..20 {
        if let Some(entry) = gb.wram.shadow_oam.get_mut(sprite * 4..sprite * 4 + 2) {
            entry[0] = entry[0].wrapping_add(y);
            entry[1] = entry[1].wrapping_add(x);
        }
    }
}

/// Przejście przez pionowy odcinek kabla: w prawo 4 × 4 px i w dół 4 × 10 px (albo w górę i w lewo), co 8 klatek.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_AnimMonMoveVertical` (`.doAnim`).
async fn trade_anim_mon_move_vertical(gb: &mut Gb) {
    let steps: [(u8, u8); 2] = if gb.r8(W_TRADED_MON_MOVING_RIGHT) != 0 {
        [(4, 0), (0, 10)]
    } else {
        [(0, 0u8.wrapping_sub(10)), (0u8.wrapping_sub(4), 0)]
    };
    for (x, y) in steps {
        gb.wram.base_coord_x = x;
        gb.wram.base_coord_y = y;
        for _ in 0..4 {
            trade_add_offsets_to_oam_coords(gb);
            trade_anim_circled_mon(gb);
            delay_frames(gb, 8).await;
        }
    }
}

/// Obrazek gatunku `species` odbity w poziomie w (7, 2) i 10 klatek.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_LoadMonSprite` (`wCurPartySpecies`, `wCurSpecies`,
/// `wWholeScreenPaletteMonSpecies`, `hAutoBGTransferEnabled ^ 1`, `GetMonHeader`,
/// `LoadFlippedFrontSpriteByMonIndex`).
///
/// # Uproszczenia
/// Paleta Super Game Boya (`SET_PAL_POKEMON_WHOLE_SCREEN`) pominięta.
async fn trade_load_mon_sprite(gb: &mut Gb, species: u8) {
    gb.wram.cur_party_species = species;
    gb.wram.cur_species = species;
    gb.w8(W_WHOLE_SCREEN_PALETTE_MON_SPECIES, species);
    gb.hram.auto_bg_transfer_enabled ^= 1;
    get_mon_header(gb);
    load_flipped_front_sprite_by_mon_index(gb, coord(7, 2)).await;
    delay_frames(gb, 10).await;
}

/// Czysty ekran, okno na całym ekranie, tło przesunięte o $90.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_ShowClearedWindow` (`LCDC_DEFAULT`, `rWX = 7`, `hWY = 0`, `hSCX = $90`).
async fn trade_show_cleared_window(gb: &mut Gb) {
    gb.hram.auto_bg_transfer_enabled = 1;
    clear_screen(gb).await;
    gb.io.lcdc = LCDC_DEFAULT;
    gb.io.wx = 7;
    gb.hram.wy = 0;
    gb.hram.scx = 0x90;
}

/// Pokémon przeciwnika wychodzi z Poké Balla, opis w dolnej ramce, krzyk, „Take good care of X.”.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_ShowEnemyMon` (`TRADE_BALL_TILT_ANIM`, ramka w (4, 10),
/// `Trade_PrintEnemyMonInfoText`, `TRADE_BALL_POOF_ANIM`, `PlayCry`, `Trade_Delay100`, `ClearScreenArea`,
/// `PrintTradeTakeCareText`).
async fn trade_show_enemy_mon(gb: &mut Gb) -> GameResult {
    trade_show_animation(gb, TRADE_BALL_TILT_ANIM).await;
    trade_show_cleared_window(gb).await;
    text_box_border(gb, coord(4, 10), 6, 10);
    trade_print_enemy_mon_info_text(gb).await?;
    trade_copy_tile_map_to_vram(gb).await;
    gb.hram.auto_bg_transfer_enabled = 1;
    let species = gb.r8(W_TRADED_ENEMY_MON_SPECIES);
    trade_load_mon_sprite(gb, species).await;
    trade_show_animation(gb, TRADE_BALL_POOF_ANIM).await;
    gb.hram.auto_bg_transfer_enabled = 1;
    play_cry(gb, species).await;
    delay_frames(gb, 100).await;
    clear_screen_area(gb, coord(4, 10), 8, 12);
    print(gb, "_TradeTakeCareText").await?;
    delay_frames(gb, 80).await;
    Ok(())
}

/// Okno z tekstem odjeżdża w prawo poza ekran.
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_SlideTextBoxOffScreen` (50 klatek, `rWX += 2` co klatkę do $A1,
/// `Trade_ClearTileMap`, 10 klatek, `rWX = 7`).
async fn trade_slide_text_box_off_screen(gb: &mut Gb) {
    delay_frames(gb, 50).await;
    loop {
        delay_frame(gb).await;
        gb.io.wx = gb.io.wx.wrapping_add(2);
        if gb.io.wx == 0xA1 {
            break;
        }
    }
    trade_clear_tile_map(gb);
    delay_frames(gb, 10).await;
    gb.io.wx = 7;
}

/// Animacja Poké Balla wymiany (`MoveAnimation` z `wAnimationType = 0`).
///
/// # Źródło asm
/// `engine/movie/trade.asm` → `Trade_ShowAnimation`.
async fn trade_show_animation(gb: &mut Gb, animation: u8) {
    gb.w8(W_ANIMATION_ID, animation);
    gb.w8(W_ANIMATION_TYPE, 0);
    move_animation(gb).await;
}
