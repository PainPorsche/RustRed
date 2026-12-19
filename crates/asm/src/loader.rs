//! Składa [`GameData`] dla silnika z plików lokalnej kopii pokered.

use rustred_core::data::{GameData, OverworldData, Tile};

use crate::consts::Constants;
use crate::error::ErrorKind;
use crate::error::{AsmError, AsmResult};
use crate::fs::{FileKind, PokeredDir};
use crate::image::decode_png;
use crate::maps::{load_maps, load_tilesets};
use crate::palettes::{read_fade_palettes, read_normal_palette};
use crate::tables::{
    read_fly_warps, read_label_bytes, read_list_at, read_pointer_table, read_sprite_facing, read_terminated,
    rows,
};

/// Wczytuje stałe jak `includes.asm`: najpierw `constants/hardware.inc`, potem wszystkie `constants/*.asm`.
///
/// # Errors
/// Błąd odczytu albo struktury pliku (np. niezamknięty `IF`) z nazwą pliku.
pub fn load_constants(dir: &PokeredDir) -> AsmResult<Constants> {
    let mut consts = Constants::new();
    let mut files = vec!["hardware.inc".to_owned()];
    files.extend(dir.list_files("constants", "asm")?);
    for name in files {
        let file = format!("constants/{name}");
        consts
            .read(&dir.read_text(&file, FileKind::Asm)?)
            .map_err(|e| e.in_file(&file))?;
    }
    Ok(consts)
}

/// Wczytuje wszystkie dane gry potrzebne silnikowi: palety, mapy i tilesety.
///
/// # Errors
/// Każdy błąd odczytu i parsowania jako [`crate::error::AsmError`] z nazwą pliku.
pub fn load_game_data(dir: &PokeredDir) -> AsmResult<GameData> {
    let consts = load_constants(dir)?;
    let fade = dir.read_text("home/fade.asm", FileKind::Asm)?;
    let palettes = dir.read_text("home/palettes.asm", FileKind::Asm)?;
    let mut maps = load_maps(dir, &consts)?;
    let (text, toggleable) = load_text_data(dir, &consts, &mut maps)?;
    let mut sprites = crate::sprites::load_sprite_data(dir, &consts)?;
    sprites.toggleable = toggleable;
    let story = crate::story::resolve_story(&consts, &maps)?;
    let walkthrough = crate::story::resolve_walkthrough(&consts, &maps)?;
    Ok(GameData {
        fade_palettes: read_fade_palettes(&fade).map_err(|e| e.in_file("home/fade.asm"))?,
        normal_palette: read_normal_palette(&palettes).map_err(|e| e.in_file("home/palettes.asm"))?,
        maps,
        tilesets: load_tilesets(dir, &consts)?,
        overworld: load_overworld_data(dir, &consts)?,
        text,
        sprites,
        intro: crate::intro::load_intro_data(dir, &consts)?,
        oak_speech: crate::oak_speech::load_oak_speech_data(dir, &consts)?,
        pokemon: crate::pokemon::load_pokemon_data(dir, &consts)?,
        battle: crate::battle::load_battle_data(dir, &consts)?,
        town_map: crate::town_map::load_town_map_data(dir, &consts)?,
        trainer_card: crate::trainer_card::load_trainer_card_data(dir)?,
        story,
        walkthrough,
        sgb: crate::sgb::load_sgb_data(dir, &consts)?,
        travel: crate::travel::load_travel_data(dir, &consts)?,
        map_events: crate::map_events::load_map_events_data(dir, &consts)?,
    })
}

/// Kafelki z pliku PNG; `count` = oczekiwana liczba kafelków.
pub(crate) fn read_tiles(dir: &PokeredDir, file: &str, count: usize) -> AsmResult<Vec<Tile>> {
    let tiles = decode_png(&dir.read(file, FileKind::Png)?)
        .map_err(|e| e.in_file(file))?
        .tiles();
    if tiles.len() == count {
        Ok(tiles)
    } else {
        Err(crate::error::AsmError::from(ErrorKind::Invalid(format!(
            "oczekiwano {count} kafelków, jest {}",
            tiles.len()
        )))
        .in_file(file))
    }
}

/// Wczytuje tabele i grafikę chodzenia po mapie (ETAP R3).
///
/// # Errors
/// Błąd odczytu albo parsowania z nazwą pliku; zła liczba kafelków albo bajtów tabeli.
#[allow(clippy::too_many_lines)] // kolejne tabele i grafiki jednej struktury
pub fn load_overworld_data(dir: &PokeredDir, consts: &Constants) -> AsmResult<OverworldData> {
    let pair_file = "data/tilesets/pair_collision_tile_ids.asm";
    let pairs = read_terminated(
        &dir.read_text(pair_file, FileKind::Asm)?,
        "TilePairCollisionsLand",
        consts,
    )
    .and_then(|b| rows::<3>(&b, "TilePairCollisionsLand"))
    .map_err(|e| e.in_file(pair_file))?;
    let ledge_file = "data/tilesets/ledge_tiles.asm";
    let ledges = read_terminated(&dir.read_text(ledge_file, FileKind::Asm)?, "LedgeTiles", consts)
        .and_then(|b| rows::<4>(&b, "LedgeTiles"))
        .map_err(|e| e.in_file(ledge_file))?;
    let jump_file = "engine/overworld/player_animations.asm";
    let jump = read_label_bytes(
        &dir.read_text(jump_file, FileKind::Asm)?,
        "PlayerJumpingYScreenCoords",
        consts,
    )
    .map_err(|e| e.in_file(jump_file))?;
    let facing_file = "data/sprites/facings.asm";
    let facing = read_sprite_facing(&dir.read_text(facing_file, FileKind::Asm)?, consts)
        .map_err(|e| e.in_file(facing_file))?;
    let shadow = read_tiles(dir, "gfx/overworld/shadow.png", 1)?;
    let shadow_file = "engine/overworld/ledges.asm";
    let shadow_oam = read_label_bytes(
        &dir.read_text(shadow_file, FileKind::Asm)?,
        "LedgeHoppingShadowOAMBlock",
        consts,
    )
    .and_then(|b| rows::<2>(&b, "LedgeHoppingShadowOAMBlock"))
    .map_err(|e| e.in_file(shadow_file))?;
    let carpet_file = "data/tilesets/warp_carpet_tile_ids.asm";
    let carpet_text = dir.read_text(carpet_file, FileKind::Asm)?;
    let warp_carpet_tiles = read_pointer_table(&carpet_text, "WarpTileListPointers", consts)
        .and_then(|table| {
            table
                .iter()
                .map(|(_, target)| read_list_at(&carpet_text, target, 0xFF, consts))
                .collect::<AsmResult<Vec<_>>>()
        })
        .map_err(|e| e.in_file(carpet_file))?;
    let dungeon_file = "data/tilesets/dungeon_tilesets.asm";
    let dungeon_tilesets = read_terminated(
        &dir.read_text(dungeon_file, FileKind::Asm)?,
        "DungeonTilesets",
        consts,
    )
    .map_err(|e| e.in_file(dungeon_file))?;
    let pad_file = "data/tilesets/warp_pad_hole_tile_ids.asm";
    let warp_pad_hole = read_terminated(
        &dir.read_text(pad_file, FileKind::Asm)?,
        "WarpPadAndHoleData",
        consts,
    )
    .and_then(|b| rows::<3>(&b, "WarpPadAndHoleData"))
    .map_err(|e| e.in_file(pad_file))?;
    let fly_file = "data/maps/special_warps.asm";
    let fly_text = dir.read_text(fly_file, FileKind::Asm)?;
    let fly_warps = read_fly_warps(&fly_text, consts).map_err(|e| e.in_file(fly_file))?;
    // ETAP R41: warpy lochów, bloki ściętych drzew, kafelek kurzu spod głazu.
    let dungeon_warps =
        crate::tables::read_dungeon_warps(&fly_text, consts).map_err(|e| e.in_file(fly_file))?;
    let cut_file = "data/tilesets/cut_tree_blocks.asm";
    let cut_tree_block_swaps = read_terminated(
        &dir.read_text(cut_file, FileKind::Asm)?,
        "CutTreeBlockSwaps",
        consts,
    )
    .and_then(|b| rows::<2>(&b, "CutTreeBlockSwaps"))
    .map_err(|e| e.in_file(cut_file))?;
    let smoke = read_tiles(dir, "gfx/overworld/smoke.png", 1)?;
    // ETAP R37: maszyna lecząca, ukryte przedmioty i monety, domy Safari Zone bez powrotu po porażce.
    let machine_file = "engine/overworld/healing_machine.asm";
    let heal_machine_oam = read_label_bytes(
        &dir.read_text(machine_file, FileKind::Asm)?,
        "PokeCenterOAMData",
        consts,
    )
    .and_then(|b| rows::<4>(&b, "PokeCenterOAMData"))
    .map_err(|e| e.in_file(machine_file))?;
    let heal_machine_tiles = crate::events::heal_machine_tiles(
        read_tiles(dir, "gfx/overworld/heal_machine.png", 2)?,
        &heal_machine_oam,
        machine_file,
    )?;
    let items_file = "data/events/hidden_item_coords.asm";
    let hidden_item_coords = crate::events::read_hidden_coords(
        &dir.read_text(items_file, FileKind::Asm)?,
        "hidden_item",
        crate::events::MAX_HIDDEN_ITEMS,
        consts,
        items_file,
    )?;
    let coins_file = "data/events/hidden_coins.asm";
    let hidden_coin_coords = crate::events::read_hidden_coords(
        &dir.read_text(coins_file, FileKind::Asm)?,
        "hidden_coin",
        crate::events::MAX_HIDDEN_COINS,
        consts,
        coins_file,
    )?;
    let rest_file = "data/maps/rest_house_maps.asm";
    let safari_zone_rest_houses = read_terminated(
        &dir.read_text(rest_file, FileKind::Asm)?,
        "SafariZoneRestHouses",
        consts,
    )
    .map_err(|e| e.in_file(rest_file))?;
    Ok(OverworldData {
        heal_machine_tiles,
        heal_machine_oam,
        hidden_item_coords,
        hidden_coin_coords,
        safari_zone_rest_houses,
        player_sprite: read_tiles(dir, "gfx/sprites/red.png", 24)?,
        ledge_shadow: shadow.first().copied().unwrap_or([0; 64]),
        ledge_shadow_oam: shadow_oam,
        tile_pair_collisions_land: pairs,
        ledge_tiles: ledges,
        player_jumping_y_screen_coords: jump,
        sprite_facing: facing,
        warp_carpet_tiles,
        dungeon_tilesets,
        warp_pad_hole,
        fly_warps,
        dungeon_warps,
        cut_tree_block_swaps,
        smoke_tile: smoke.first().copied().unwrap_or([0; 64]),
        flower_tiles: flower_tiles(dir)?,
        emotion_bubbles: emotion_bubbles(dir)?,
        emotion_bubble_oam: {
            let file = "engine/overworld/emotion_bubbles.asm";
            let bytes = read_label_bytes(
                &dir.read_text(file, FileKind::Asm)?,
                "EmotionBubblesOAMBlock",
                consts,
            )
            .map_err(|e| e.in_file(file))?;
            bytes.as_chunks::<2>().0.to_vec()
        },
    })
}

/// `EmotionBubbles`: grafiki z `INCBIN` w `engine/overworld/emotion_bubbles.asm` w kolejności z pliku.
fn emotion_bubbles(dir: &PokeredDir) -> AsmResult<Vec<Tile>> {
    let file = "engine/overworld/emotion_bubbles.asm";
    let text = dir.read_text(file, FileKind::Asm)?;
    let mut out = Vec::new();
    for (_, path) in crate::maps::read_incbins(&text) {
        let png = path
            .strip_suffix(".2bpp")
            .map(|p| format!("{p}.png"))
            .unwrap_or(path);
        out.extend(read_tiles(dir, &png, 4)?);
    }
    if out.is_empty() {
        return Err(AsmError::from(ErrorKind::Missing("EmotionBubbles".into())).in_file(file));
    }
    Ok(out)
}

/// `FlowerTile1–3`: grafiki z `INCBIN` w `home/vcopy.asm` (po jednym kafelku).
fn flower_tiles(dir: &PokeredDir) -> AsmResult<Vec<Tile>> {
    let file = "home/vcopy.asm";
    let text = dir.read_text(file, FileKind::Asm)?;
    let mut out = Vec::new();
    for n in 1..=3 {
        let label = format!("FlowerTile{n}");
        let path = crate::maps::read_incbins(&text)
            .into_iter()
            .find(|(labels, _)| labels.contains(&label))
            .map(|(_, path)| path)
            .ok_or_else(|| AsmError::from(ErrorKind::Missing(label.clone())).in_file(file))?;
        let png = path
            .strip_suffix(".2bpp")
            .map(|p| format!("{p}.png"))
            .unwrap_or(path);
        out.extend(read_tiles(dir, &png, 1)?);
    }
    Ok(out)
}

/// Katalogi z etykietami tekstów (teksty map, teksty wspólne, skrypty map, procedury ukrytych obiektów).
const TEXT_DIRS: &[&str] = &["text", "data/text", "scripts", "engine/events/hidden_events"];

/// Wczytuje teksty, czcionkę i tabele tekstów oraz dopisuje do map wskaźniki tekstów, tabliczki, ukryte obiekty
/// i obiekty (`object_event`); zwraca też obiekty przełączane (`ToggleableObjectStates`).
///
/// # Errors
/// Błąd odczytu albo parsowania z nazwą pliku. Teksty, których nie da się zakodować, nie są błędem —
/// trafiają do danych jako [`rustred_core::data::TextBody::Unsupported`].
#[allow(clippy::too_many_lines)] // jedna pętla po mapach: teksty, tabliczki, obiekty, trenerzy
pub fn load_text_data(
    dir: &PokeredDir,
    consts: &Constants,
    maps: &mut [rustred_core::data::MapData],
) -> AsmResult<(
    rustred_core::data::TextData,
    Vec<rustred_core::data::ToggleableObject>,
)> {
    use crate::texts::{
        TextEncoder, collect_labels, hidden_events, map_texts, predef_text_functions, read_bg_events,
        read_bookshelves, read_charmap, read_hidden_events, read_text_pointers, read_text_pointers2,
        read_text_predefs, signs,
    };
    let charmap_file = "constants/charmap.asm";
    let charmap = read_charmap(&dir.read_text(charmap_file, FileKind::Asm)?, consts)
        .map_err(|e| e.in_file(charmap_file))?;
    let mut files = Vec::new();
    for folder in TEXT_DIRS {
        for name in dir.list_files(folder, "asm")? {
            files.push(dir.read_text(&format!("{folder}/{name}"), FileKind::Asm)?);
        }
    }
    // Asortyment sklepów (`script_mart`, ETAP R27).
    files.push(dir.read_text("data/items/marts.asm", FileKind::Asm)?);
    // Opisy Pokédexu (ETAP R8b, `ShowPokedexData`).
    files.push(dir.read_text("data/pokemon/dex_text.asm", FileKind::Asm)?);
    // Napisy ramek `DisplayTextBoxID` (ETAP R9a, np. `BattleMenuText`).
    let boxes_file = "data/text_boxes.asm";
    let boxes_text = dir.read_text(boxes_file, FileKind::Asm)?;
    files.push(boxes_text.clone());
    // `PickUpItemText`, tabliczki sklepu i Centrum Pokémon, ukryte przedmioty i monety (ETAP R37).
    files.push(dir.read_text("home/overworld_text.asm", FileKind::Asm)?);
    files.push(dir.read_text("engine/events/hidden_items.asm", FileKind::Asm)?);
    // Pomocnicy Oaka (ETAP R44, `OaksAideScript`).
    files.push(dir.read_text("engine/events/oaks_aide.asm", FileKind::Asm)?);
    let (labels, index) = collect_labels(files)?;
    // Adresy dla `text_ram`/`text_decimal`/`text_bcd` i banki procedur ukrytych obiektów z tabeli dla przypiętego
    // commita ([`crate::symbole`]) — działa bez zbudowanego pokered (bez `pokered.sym`).
    let sym: Option<std::collections::HashMap<String, u16>> = Some(
        crate::symbole::RAM
            .iter()
            .map(|(n, a)| ((*n).to_owned(), *a))
            .collect(),
    );
    let banks: std::collections::HashMap<String, u8> = crate::symbole::BANKS
        .iter()
        .map(|(n, b)| ((*n).to_owned(), *b))
        .collect();
    let encoder = TextEncoder {
        charmap: &charmap,
        consts,
        sym: sym.as_ref(),
        index: &index,
    };
    let bodies = labels
        .iter()
        .map(|(_, commands)| encoder.encode(commands))
        .collect();
    let names = labels.iter().map(|(n, _)| n.clone()).collect();
    let predef = predef_text_functions(&labels);
    let predef_file = "data/text_predef_pointers.asm";
    let predef_ids = read_text_predefs(&dir.read_text(predef_file, FileKind::Asm)?);
    let hidden_file = "data/events/hidden_events.asm";
    let hidden = read_hidden_events(&dir.read_text(hidden_file, FileKind::Asm)?, consts)
        .map_err(|e| e.in_file(hidden_file))?;
    let mut object_consts: Vec<(u8, Vec<String>)> = Vec::with_capacity(maps.len());
    for map in maps.iter_mut() {
        let script_file = format!("scripts/{}.asm", map.label);
        let script = dir.read_text(&script_file, FileKind::Asm)?;
        let pointers = read_text_pointers(&script, &map.label);
        let local = crate::objects::text_constants(&script, consts).map_err(|e| e.in_file(&script_file))?;
        let objects_file = format!("data/maps/objects/{}.asm", map.label);
        let objects_text = dir.read_text(&objects_file, FileKind::Asm)?;
        let bg = read_bg_events(&objects_text, consts).map_err(|e| e.in_file(&objects_file))?;
        map.objects = crate::objects::read_object_events(&objects_text, &local)
            .map_err(|e| e.in_file(&objects_file))?;
        object_consts.push((map.id, crate::objects::read_object_consts(&objects_text)));
        map.signs = signs(&bg, &pointers);
        map.texts = map_texts(&pointers, &index);
        // ETAP R26: druga tabela tekstów (`wCurMapTextPtr` ze skryptu mapy).
        map.texts2 = map_texts(&read_text_pointers2(&script, &map.label), &index);
        // ETAP R25: trenerzy mapy (nagłówki, rozmowa, prosty skrypt).
        map.trainers = crate::trainers::read_map_trainers(
            &crate::texts::read_labels(&script),
            &map.label,
            consts,
            &index,
            &script_file,
        )?;
        map.hidden_events = hidden
            .get(&map.const_name)
            .map_or_else(Vec::new, |raw| hidden_events(raw, &predef, &predef_ids, &banks));
    }
    let toggle_file = "data/maps/toggleable_objects.asm";
    let toggleable = crate::objects::read_toggleable_objects(
        &dir.read_text(toggle_file, FileKind::Asm)?,
        consts,
        |map, name| {
            let (_, names) = object_consts.iter().find(|(id, _)| *id == map)?;
            u8::try_from(names.iter().position(|n| n == name)?.checked_add(1)?).ok()
        },
    )
    .map_err(|e| e.in_file(toggle_file))?;
    let shelf_file = "data/tilesets/bookshelf_tile_ids.asm";
    let bookshelves = read_bookshelves(&dir.read_text(shelf_file, FileKind::Asm)?, consts, &predef_ids)
        .map_err(|e| e.in_file(shelf_file))?;
    let card_file = "data/events/card_key_maps.asm";
    let card_key_maps = read_terminated(
        &dir.read_text(card_file, FileKind::Asm)?,
        "SilphCoMapList",
        consts,
    )
    .map_err(|e| e.in_file(card_file))?;
    let text_boxes =
        crate::texts::read_text_boxes(&boxes_text, consts, &index).map_err(|e| e.in_file(boxes_file))?;
    let text = rustred_core::data::TextData {
        text_boxes,
        names,
        bodies,
        charmap,
        font: read_tiles(dir, "gfx/font/font.png", 128)?,
        text_box_tiles: read_tiles(dir, "gfx/font/font_extra.png", 32)?,
        bookshelves,
        card_key_maps,
        predefs: predef_ids
            .iter()
            .map(|l| index.get(l).copied().unwrap_or(u16::MAX))
            .collect(),
    };
    Ok((text, toggleable))
}
