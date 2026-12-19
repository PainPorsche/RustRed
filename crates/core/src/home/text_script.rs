//! `home/text_script.asm` i `home/predef_text.asm`: `DisplayTextID` (tabliczki, teksty predef, menu START)
//! i zamknięcie okna tekstu (ETAP R5).

use crate::data::MapText;
use crate::engine::events::pokecenter::{TX_SCRIPT_POKECENTER_NURSE, display_pokemon_center_dialogue_};
use crate::engine::link::cable_club_npc::{TX_SCRIPT_CABLE_CLUB_RECEPTIONIST, cable_club_npc};
use crate::engine::menus::display_text_id_init::display_text_id_init;
use crate::engine::overworld::map_sprites::init_map_sprites;
use crate::engine::overworld::turn_sprite::update_sprite_facing_offset_and_delay_movement;
use crate::exec::GameResult;
use crate::home::fade::load_gb_pal;
use crate::home::joypad::joypad;
use crate::home::overworld::load_current_map_view;
use crate::home::overworld_maps::load_player_sprite_graphics;
use crate::home::start_menu::display_start_menu;
use crate::home::text::{Src, print_text_no_creating_text_box, wait_for_text_scroll_button_press};
use crate::home::vblank::delay_frame;
use crate::hw::{BIT_FLY_WARP, BIT_FONT_LOADED, BIT_TEXT_PREDEF, PAD_A, sprite1, sprite2};
use crate::mem::Gb;

/// `wCurMapTextPtr` wskazuje `TextPredefs` (w ROM-ie adres tabeli; tu znacznik — tabela jest w danych).
pub const TEXT_PREDEFS: u16 = 0xFFFF;

/// `wCurMapTextPtr` wskazuje `<Mapa>_TextPointers2` (znacznik; ETAP R26 — Viridian Mart po paczce, laboratorium po
/// Poké Ballach). Nagłówek mapy ([`crate::home::overworld_maps::load_map_header`]) wpisuje 0 = pierwsza tabela.
pub const TEXT_POINTERS2: u16 = 0xFFFE;

/// `TX_SCRIPT_BILLS_PC` (makro `script_bills_pc`).
pub const TX_SCRIPT_BILLS_PC: u8 = 0xFD;
/// `TX_SCRIPT_PLAYERS_PC` (makro `script_players_pc`).
pub const TX_SCRIPT_PLAYERS_PC: u8 = 0xFC;
/// `TX_SCRIPT_POKECENTER_PC` (makro `script_pokecenter_pc`).
pub const TX_SCRIPT_POKECENTER_PC: u8 = 0xF9;

/// Pokazuje tekst `hTextID` (tabliczka, tekst predef) albo menu START (`hTextID = 0`).
///
/// # Źródło asm
/// `home/text_script.asm` → `DisplayTextID` (`DisplayTextIDInit`, `hFrameCounter = 30`, `dict TEXT_START_MENU`,
/// `.spriteHandling`/`.skipSpriteHandling`, `dict TX_SCRIPT_MART`, `PrintText_NoCreatingTextBox`),
/// `AfterDisplayingTextID`, `HoldTextDisplayOpen`.
///
/// # Zgodność ze sprzętem
/// Po tekście czekanie na A/B (`WaitForTextScrollButtonPress`), potem okno trzyma się, dopóki A jest trzymane,
/// i zamyka przez [`close_text_display`].
///
/// # Uproszczenia
/// - Skrypty tekstowe automatów i nagród (`TX_SCRIPT_*`) oraz specjalne ID Safari i Repel — późniejsze etapy
///   (omdlenie i porażka poza walką — ETAP R12; sklep `TX_SCRIPT_MART` — ETAP R27; siostra i recepcja klubu
///   kablowego — ETAP R37; komputery PC — ETAP R38).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn display_text_id(gb: &mut Gb) -> GameResult {
    display_text_id_init(gb).await;
    gb.wram.text_predef_flag &= !(1 << BIT_TEXT_PREDEF);
    gb.hram.frame_counter = 30;
    let text_id = gb.hram.text_id;
    gb.wram.sprite_index = text_id;
    if text_id == 0 {
        return display_start_menu(gb).await;
    }
    if let Some(result) = crate::engine::events::poison::display_predef_text(gb, text_id).await {
        return result;
    }
    let text = if gb.wram.cur_map_text_ptr == TEXT_PREDEFS {
        gb.data
            .text
            .predefs
            .get(usize::from(text_id) - 1)
            .copied()
            .map(MapText::Text)
    } else {
        // .spriteHandling: NPC (hSpriteIndex ≤ wNumSprites) — numer tekstu z wMapSpriteData.
        let id = if text_id <= gb.wram.num_sprites {
            update_sprite_facing_offset_and_delay_movement(gb);
            let at = usize::from(text_id.wrapping_sub(1)) * 2 + 1;
            gb.wram.map_sprite_data.get(at).copied().unwrap_or(0)
        } else {
            text_id
        };
        let second = gb.wram.cur_map_text_ptr == TEXT_POINTERS2;
        gb.data.map(gb.wram.cur_map).and_then(|m| {
            let table = if second { &m.texts2 } else { &m.texts };
            table.get(usize::from(id).wrapping_sub(1)).cloned()
        })
    };
    match text {
        Some(MapText::Text(index)) if gb.data.text.bytes(index).is_some() => {
            let first = gb
                .data
                .text
                .bytes(index)
                .and_then(|b| b.first().copied())
                .unwrap_or(0x50);
            if first == crate::engine::events::pokemart::TX_SCRIPT_MART {
                let script = gb.data.text.bytes(index).map_or_else(Vec::new, <[u8]>::to_vec);
                return crate::engine::events::pokemart::display_pokemart_dialogue(gb, &script).await;
            }
            if first == TX_SCRIPT_POKECENTER_NURSE {
                return display_pokemon_center_dialogue(gb).await;
            }
            if first == TX_SCRIPT_CABLE_CLUB_RECEPTIONIST {
                cable_club_npc(gb).await?;
                return after_displaying_text_id(gb).await;
            }
            if let Some(result) = text_script_pc(gb, first).await {
                result?;
                return hold_text_display_open(gb).await;
            }
            if first >= 0xF5 {
                let name = gb
                    .data
                    .text
                    .names
                    .get(usize::from(index))
                    .cloned()
                    .unwrap_or_default();
                gb.port
                    .log(&format!("[A] {name}: skrypt tekstowy — kolejny etap"));
            } else {
                print_text_no_creating_text_box(gb, Src::Text(index, 0)).await?;
                if gb.wram.do_not_wait_for_button_press_after_displaying_text != 0 {
                    return hold_text_display_open(gb).await;
                }
            }
        }
        Some(MapText::Text(index)) => {
            let name = gb
                .data
                .text
                .names
                .get(usize::from(index))
                .cloned()
                .unwrap_or_default();
            gb.port
                .log(&format!("[A] {name}: tekst niedostępny — kolejny etap"));
        }
        Some(MapText::Missing(label)) => gb
            .port
            .log(&format!("[A] {label}: tekst niedostępny — kolejny etap")),
        None => {}
    }
    after_displaying_text_id(gb).await
}

/// Skrypt komputera PC o pierwszym bajcie tekstu `first` (ETAP R38); `None` = inny tekst. Po skrypcie wywołujący
/// przechodzi do [`hold_text_display_open`] (`BankswitchAndContinue`).
///
/// # Źródło asm
/// `home/map_objects.asm` → `TextScript_ItemStoragePC`, `TextScript_BillsPC` (`SaveScreenTilesToBuffer2`),
/// `TextScript_PokemonCenterPC`.
async fn text_script_pc(gb: &mut Gb, first: u8) -> Option<GameResult> {
    use crate::home::copy2::save_screen_tiles_to_buffer2;
    match first {
        TX_SCRIPT_PLAYERS_PC => {
            save_screen_tiles_to_buffer2(gb);
            Some(Box::pin(crate::engine::menus::players_pc::player_pc(gb)).await)
        }
        TX_SCRIPT_BILLS_PC => {
            save_screen_tiles_to_buffer2(gb);
            Some(Box::pin(crate::engine::pokemon::bills_pc::bills_pc_(gb)).await)
        }
        TX_SCRIPT_POKECENTER_PC => Some(Box::pin(crate::engine::menus::pc::activate_pc(gb)).await),
        _ => None,
    }
}

/// Siostra w Centrum Pokémon, potem zamknięcie okna jak po tekście.
///
/// # Źródło asm
/// `home/text_script.asm` → `DisplayPokemonCenterDialogue` (zerowanie `hItemPrice` bez widocznego skutku,
/// `homecall DisplayPokemonCenterDialogue_`, `jp AfterDisplayingTextID`).
///
/// # Errors
/// Soft reset w menu i tekstach.
pub async fn display_pokemon_center_dialogue(gb: &mut Gb) -> GameResult {
    gb.copy_bytes_to(crate::ram::H_ITEM_PRICE, &[0, 0, 0]);
    display_pokemon_center_dialogue_(gb).await?;
    after_displaying_text_id(gb).await
}

/// Czeka na A/B po tekście, potem trzyma okno przy trzymanym A i zamyka.
///
/// # Źródło asm
/// `home/text_script.asm` → `AfterDisplayingTextID`.
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn after_displaying_text_id(gb: &mut Gb) -> GameResult {
    if gb.wram.entering_cable_club == 0 {
        wait_for_text_scroll_button_press(gb).await?;
    }
    hold_text_display_open(gb).await
}

/// Trzyma okno, dopóki gracz trzyma A, potem je zamyka.
///
/// # Źródło asm
/// `home/text_script.asm` → `HoldTextDisplayOpen` (pętla `Joypad` bez `DelayFrame` — tu jeden obrót na klatkę).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn hold_text_display_open(gb: &mut Gb) -> GameResult {
    loop {
        joypad(gb).await?;
        if gb.hram.joy_held & PAD_A == 0 {
            break;
        }
        joypad(gb).await?; // kolejne obroty w tej samej klatce
        delay_frame(gb).await;
    }
    close_text_display(gb).await;
    Ok(())
}

/// Zamyka okno tekstu: chowa okno, przywraca kierunki sprite'ów i ich grafiki, widok mapy.
///
/// # Źródło asm
/// `home/text_script.asm` → `CloseTextDisplay` (`hWY = $90`, `DelayFrame`, `LoadGBPal`,
/// `hAutoBGTransferEnabled = 0`, `.restoreSpriteFacingDirectionLoop`, `InitMapSprites`, `res BIT_FONT_LOADED`,
/// `LoadPlayerSpriteGraphics` bez `BIT_FLY_WARP`, `LoadCurrentMapView`, `UpdateSprites`).
///
/// # Uproszczenia
/// Brak poza tymi z [`init_map_sprites`].
pub async fn close_text_display(gb: &mut Gb) {
    gb.hram.wy = 0x90;
    delay_frame(gb).await;
    load_gb_pal(gb);
    gb.hram.auto_bg_transfer_enabled = 0;
    for slot in 1..16_u8 {
        let offset = slot << 4;
        let original = gb.wram.spr2(offset | sprite2::ORIG_FACING_DIRECTION);
        gb.wram.set_spr1(offset | sprite1::FACING_DIRECTION, original);
    }
    init_map_sprites(gb).await;
    gb.wram.font_loaded &= !(1 << BIT_FONT_LOADED);
    if gb.wram.status_flags6 & (1 << BIT_FLY_WARP) == 0 {
        load_player_sprite_graphics(gb).await;
    }
    load_current_map_view(gb);
    // `LoadCurrentMapView` (45 tys. cykli) po ostatniej kopii grafiki prawie wypełnia klatkę (D57).
    crate::home::update_sprites::update_sprites_split(gb).await;
    gb.frame_full = true;
}

/// Pokazuje tekst predef `id` (`TextPredefs`) przez `DisplayTextID` i przywraca wskaźnik tekstów mapy.
///
/// # Źródło asm
/// `home/predef_text.asm` → `PrintPredefTextID`, `SetMapTextPointer`, `RestoreMapTextPointer`.
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn print_predef_text_id(gb: &mut Gb, id: u8) -> GameResult {
    gb.hram.text_id = id;
    gb.hram.saved_map_text_ptr = gb.wram.cur_map_text_ptr;
    gb.wram.cur_map_text_ptr = TEXT_PREDEFS;
    gb.wram.text_predef_flag |= 1 << BIT_TEXT_PREDEF;
    display_text_id(gb).await?;
    // RestoreMapTextPointer; ETAP R38: VBlank bywa na jego początku (wyjście z PC, wyrocznia `# pc`; w grze bez).
    crate::home::update_sprites::work_vblank_at(gb, "RestoreMapTextPointer", false).await;
    gb.wram.cur_map_text_ptr = gb.hram.saved_map_text_ptr;
    Ok(())
}

/// Kopiuje listę przedmiotów (do bajtu `$FF` włącznie) do `wItemList` i włącza `UpdateSprites`.
///
/// # Źródło asm
/// `home/text_script.asm` → `LoadItemList` (`wUpdateSpritesEnabled = 1`, `wItemListPointer`, `.loop`).
///
/// # Uproszczenia
/// `wItemListPointer` dostaje adres `wItemList` (lista ROM-u jest w danych); lista dłuższa niż 16 bajtów jest
/// obcinana.
pub fn load_item_list(gb: &mut Gb, list: &[u8]) {
    gb.wram.update_sprites_enabled = 1;
    // `ld a, h` / `ld [wItemListPointer], a` — starszy bajt pierwszy.
    let [first, second] = crate::ram::W_ITEM_LIST.to_be_bytes();
    gb.w8(crate::ram::W_ITEM_LIST_POINTER, first);
    gb.w8(crate::ram::W_ITEM_LIST_POINTER + 1, second);
    let end = list
        .iter()
        .position(|b| *b == 0xFF)
        .map_or(list.len(), |i| i + 1)
        .min(16);
    gb.copy_bytes_to(crate::ram::W_ITEM_LIST, list.get(..end).unwrap_or_default());
}
