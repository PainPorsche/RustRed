//! Dane walk (ETAP R9a): dzikie Pokémony map, szanse slotów spotkań, przejścia do walki, grafiki HUD walki,
//! Poké Balle drużyny i obrazek gracza z tyłu.
//!
//! Źródła: `data/wild/grass_water.asm` i `data/wild/maps/*.asm` (bloki `IF DEF(_RED)` / `IF DEF(_BLUE)` jak przy
//! `make red`), `data/wild/probabilities.asm` (makro `wild_chance`), `data/maps/dungeon_maps.asm`,
//! `engine/battle/battle_transitions.asm` (tabele kół i palet błysku), `engine/battle/draw_hud_pokeball_gfx.asm`,
//! `gfx/font.asm`, `gfx/pics.asm`.

use crate::consts::Constants;
use crate::error::{AsmError, AsmResult, ErrorKind};
use crate::fs::{FileKind, PokeredDir};
use crate::intro::image;
use crate::tables::{read_label_bytes, read_terminated, rows};
use crate::text::{keyword, split_args, strip_comment};
use rustred_core::data::{BattleData, HalfCircle, ItemData, WildMap};

/// Największa liczba map w `WildDataPointers`.
const MAX_WILD_MAPS: usize = 256;
/// Liczba slotów dzikich Pokémonów (`NUM_WILDMONS`).
const NUM_WILDMONS: usize = 10;

/// Błąd danych z nazwą pliku.
fn invalid(file: &str, what: impl Into<String>) -> AsmError {
    AsmError::from(ErrorKind::Invalid(what.into())).in_file(file)
}

/// Tekst pliku `.asm`.
fn asm(dir: &PokeredDir, file: &str) -> AsmResult<String> {
    dir.read_text(file, FileKind::Asm)
}

/// Bajt z wartości stałej.
fn byte(consts: &Constants, expr: &str, file: &str) -> AsmResult<u8> {
    let value = consts.eval(expr).map_err(|e| e.in_file(file))?;
    u8::try_from(value.rem_euclid(256)).map_err(|_| invalid(file, format!("{expr}: poza bajtem")))
}

/// Linie pliku bez bloków wyłączonych przez `IF DEF(_RED)` / `IF DEF(_BLUE)` / `ELSE` / `ENDC` (wersja RED, jak
/// `make red`); inne warunki nie występują w plikach dzikich Pokémonów i są błędem.
pub(crate) fn active_lines<'a>(text: &'a str, file: &str) -> AsmResult<Vec<&'a str>> {
    let mut out = Vec::new();
    let mut stack: Vec<bool> = Vec::new();
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        let upper = line.to_ascii_uppercase();
        if let Some(cond) = upper.strip_prefix("IF ") {
            let active = match cond.trim() {
                "DEF(_RED)" => true,
                "DEF(_BLUE)" => false,
                other => return Err(invalid(file, format!("nieobsługiwany warunek: {other}"))),
            };
            stack.push(active);
            if stack.len() > 8 {
                return Err(invalid(file, "za głębokie warunki"));
            }
        } else if upper == "ELSE" {
            let top = stack.last_mut().ok_or_else(|| invalid(file, "ELSE bez IF"))?;
            *top = !*top;
        } else if upper == "ENDC" {
            stack.pop().ok_or_else(|| invalid(file, "ENDC bez IF"))?;
        } else if stack.iter().all(|a| *a) {
            out.push(line);
        }
    }
    Ok(out)
}

/// Dane dzikich Pokémonów jednej mapy (`def_grass_wildmons` … `end_water_wildmons`) od etykiety `label`.
///
/// # Errors
/// Brak etykiety, zła liczba slotów (≠ 10 przy niezerowej częstości), nieznana stała.
pub fn read_wild_map(text: &str, label: &str, consts: &Constants, file: &str) -> AsmResult<WildMap> {
    let mut map = WildMap::default();
    let mut found = false;
    // 0 = przed trawą, 1 = trawa, 2 = woda
    let mut section = 0_u8;
    let mut grass: Vec<u8> = Vec::new();
    let mut water: Vec<u8> = Vec::new();
    for line in active_lines(text, file)? {
        if let Some(name) = line.strip_suffix(':') {
            if found {
                break;
            }
            found = name.trim_end_matches(':') == label;
            continue;
        }
        if !found {
            continue;
        }
        let (word, args) = keyword(line);
        match word {
            "def_grass_wildmons" => {
                map.grass_rate = byte(consts, args.trim(), file)?;
                section = 1;
            }
            "def_water_wildmons" => {
                map.water_rate = byte(consts, args.trim(), file)?;
                section = 2;
            }
            "db" => {
                let list = split_args(args);
                let target = match section {
                    1 => &mut grass,
                    2 => &mut water,
                    _ => return Err(invalid(file, "`db` poza blokiem dzikich Pokémonów")),
                };
                for value in list {
                    target.push(byte(consts, value, file)?);
                }
                if target.len() > NUM_WILDMONS * 2 {
                    return Err(invalid(file, format!("{label}: za dużo slotów")));
                }
            }
            "end_water_wildmons" => break,
            _ => {}
        }
    }
    if !found {
        return Err(AsmError::new(ErrorKind::Missing(label.to_owned())).in_file(file));
    }
    for (rate, list, out) in [
        (map.grass_rate, grass, &mut map.grass),
        (map.water_rate, water, &mut map.water),
    ] {
        if rate != 0 {
            *out = <[u8; 20]>::try_from(list.as_slice())
                .map_err(|_| invalid(file, format!("{label}: oczekiwano 10 slotów")))?;
        }
    }
    Ok(map)
}

/// `WildMonEncounterSlotChances` z makr `wild_chance n`: (suma narastająca − 1, numer slotu × 2).
///
/// # Errors
/// Suma różna od 256 albo zła liczba slotów.
pub fn read_slot_chances(text: &str, file: &str) -> AsmResult<Vec<[u8; 2]>> {
    let mut out = Vec::new();
    let mut total: u16 = 0;
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        if word != "wild_chance" {
            continue;
        }
        let n: u16 = args
            .trim()
            .parse()
            .map_err(|_| invalid(file, "wild_chance: liczba"))?;
        total = total.saturating_add(n);
        let slot = u8::try_from(out.len().saturating_mul(2)).map_err(|_| invalid(file, "za dużo slotów"))?;
        let cumulative = u8::try_from(total.saturating_sub(1)).map_err(|_| invalid(file, "suma > 256"))?;
        out.push([cumulative, slot]);
    }
    if total != 256 || out.len() != NUM_WILDMONS {
        return Err(invalid(
            file,
            "WildMonEncounterSlotChances: suma ≠ 256 albo ≠ 10 slotów",
        ));
    }
    Ok(out)
}

/// Bajty z linii `Etykieta: db a, b, …` (etykieta i dane w jednej linii, jak `BattleTransition_CircleData1`).
fn read_inline_db(text: &str, label: &str, consts: &Constants, file: &str) -> AsmResult<Vec<u8>> {
    for raw in text.lines() {
        let line = strip_comment(raw);
        let Some(rest) = line.strip_prefix(label).and_then(|r| r.strip_prefix(':')) else {
            continue;
        };
        let (word, args) = keyword(rest.trim_start_matches(':').trim());
        if word != "db" {
            return Err(invalid(file, format!("{label}: oczekiwano `db`")));
        }
        return split_args(args)
            .into_iter()
            .map(|v| byte(consts, v, file))
            .collect();
    }
    Err(AsmError::new(ErrorKind::Missing(label.to_owned())).in_file(file))
}

/// Linie `half_circle CIRCLE_X, BattleTransition_CircleDataN, x, y` po etykiecie.
fn read_half_circles(text: &str, label: &str, consts: &Constants, file: &str) -> AsmResult<Vec<HalfCircle>> {
    let mut found = false;
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = strip_comment(raw);
        let (word, args) = keyword(line);
        if word.ends_with(':') {
            if found {
                break;
            }
            found = word.trim_end_matches(':') == label;
            continue;
        }
        if !found || word != "half_circle" {
            continue;
        }
        let list = split_args(args);
        let [quadrant, data, x, y] = list.as_slice() else {
            return Err(invalid(file, "half_circle: 4 argumenty"));
        };
        let index = data
            .strip_prefix("BattleTransition_CircleData")
            .and_then(|n| n.parse::<u8>().ok())
            .and_then(|n| n.checked_sub(1))
            .ok_or_else(|| invalid(file, format!("half_circle: {data}")))?;
        out.push(HalfCircle {
            right: byte(consts, quadrant, file)? != 0,
            data: index,
            x: byte(consts, x, file)?,
            y: byte(consts, y, file)?,
        });
        if out.len() > 32 {
            return Err(invalid(file, "za dużo połówek koła"));
        }
    }
    if out.is_empty() {
        return Err(AsmError::new(ErrorKind::Missing(label.to_owned())).in_file(file));
    }
    Ok(out)
}

/// `BattleTransition_FlashScreenPalettes`: linie `dc a, b, c, d` (paleta `rBGP`), koniec `db 1`.
fn read_flash_palettes(text: &str, file: &str) -> AsmResult<Vec<u8>> {
    let mut found = false;
    let mut out = Vec::new();
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        if word == "BattleTransition_FlashScreenPalettes:" {
            found = true;
            continue;
        }
        if !found {
            continue;
        }
        match word {
            "dc" => {
                let mut value = 0_u8;
                for part in split_args(args) {
                    let c: u8 = part.parse().map_err(|_| invalid(file, "dc: liczba"))?;
                    value = value.checked_shl(2).unwrap_or(0) | (c & 3);
                }
                out.push(value);
            }
            "db" => break,
            _ => {}
        }
        if out.len() > 64 {
            return Err(invalid(file, "za dużo palet"));
        }
    }
    if out.is_empty() {
        return Err(invalid(file, "brak BattleTransition_FlashScreenPalettes"));
    }
    Ok(out)
}

/// Kafelki HUD-u walki, paska HP, Poké Balli i pogrubionego „P” (`gfx/battle/*.png`, `gfx/font/*.png`).
///
/// # Errors
/// Brak pliku albo zła liczba kafelków „P”.
fn load_hud_graphics(dir: &PokeredDir, data: &mut BattleData) -> AsmResult<()> {
    data.hud_tiles1 = image(dir, "gfx/battle/battle_hud_1.png")?.tiles();
    data.hud_tiles2 = image(dir, "gfx/battle/battle_hud_2.png")?.tiles();
    data.hud_tiles2
        .extend(image(dir, "gfx/battle/battle_hud_3.png")?.tiles());
    data.hp_bar_status = image(dir, "gfx/font/font_battle_extra.png")?.tiles();
    data.p_tile = image(dir, "gfx/font/P.png")?.tiles();
    if data.p_tile.len() != 1 {
        return Err(invalid("gfx/font/P.png", "oczekiwano 1 kafelka"));
    }
    data.pokeball_tiles = image(dir, "gfx/battle/balls.png")?.tiles();
    Ok(())
}

/// Wczytuje dane walk.
///
/// # Errors
/// Błąd odczytu albo parsowania z nazwą pliku.
pub fn load_battle_data(dir: &PokeredDir, consts: &Constants) -> AsmResult<BattleData> {
    let mut data = BattleData {
        sfx: crate::audio::load_sfx_data(dir, consts)?,
        ..BattleData::default()
    };
    // Dzikie Pokémony: wskaźniki map → etykiety w plikach `data/wild/maps/*.asm`.
    let pointers_file = "data/wild/grass_water.asm";
    let pointers = crate::tables::read_pointer_table(&asm(dir, pointers_file)?, "WildDataPointers", consts)
        .map_err(|e| e.in_file(pointers_file))?;
    let mut files = Vec::new();
    for name in dir.list_files("data/wild/maps", "asm")? {
        let file = format!("data/wild/maps/{name}");
        let text = asm(dir, &file)?;
        files.push((file, text));
    }
    for (_, label) in pointers.iter().take(MAX_WILD_MAPS) {
        let (file, text) = files
            .iter()
            .find(|(_, text)| {
                text.lines()
                    .any(|l| strip_comment(l).trim() == format!("{label}:"))
            })
            .ok_or_else(|| invalid(pointers_file, format!("brak {label}")))?;
        data.wild.push(read_wild_map(text, label, consts, file)?);
    }
    let chances_file = "data/wild/probabilities.asm";
    data.slot_chances = read_slot_chances(&asm(dir, chances_file)?, chances_file)?;

    let dungeon_file = "data/maps/dungeon_maps.asm";
    let dungeon = asm(dir, dungeon_file)?;
    data.dungeon_maps1 =
        read_terminated(&dungeon, "DungeonMaps1", consts).map_err(|e| e.in_file(dungeon_file))?;
    data.dungeon_maps2 = read_terminated(&dungeon, "DungeonMaps2", consts)
        .and_then(|b| rows::<2>(&b, "DungeonMaps2"))
        .map_err(|e| e.in_file(dungeon_file))?;

    let trans_file = "engine/battle/battle_transitions.asm";
    let trans = asm(dir, trans_file)?;
    for n in 1..=5 {
        let label = format!("BattleTransition_CircleData{n}");
        data.circle_data
            .push(read_inline_db(&trans, &label, consts, trans_file)?);
    }
    // `const_def` / `const CIRCLE_LEFT` / `const CIRCLE_RIGHT` zdefiniowane w samym pliku.
    let mut local = consts.clone();
    let mut defs = String::new();
    for line in trans.lines().filter(|l| {
        let t = l.trim_start();
        t.starts_with("const_def") || t.starts_with("const CIRCLE_")
    }) {
        defs.push_str(line);
        defs.push('\n');
    }
    local.read(&defs).map_err(|e| e.in_file(trans_file))?;
    data.half_circle1 = read_half_circles(&trans, "BattleTransition_HalfCircle1", &local, trans_file)?;
    data.half_circle2 = read_half_circles(&trans, "BattleTransition_HalfCircle2", &local, trans_file)?;
    data.flash_palettes = read_flash_palettes(&trans, trans_file)?;
    data.transition_tile = image(dir, "gfx/overworld/battle_transition.png")?.tiles();
    if data.transition_tile.len() != 1 {
        return Err(invalid(
            "gfx/overworld/battle_transition.png",
            "oczekiwano 1 kafelka",
        ));
    }

    load_hud_graphics(dir, &mut data)?;
    let hud_file = "engine/battle/draw_hud_pokeball_gfx.asm";
    let hud = asm(dir, hud_file)?;
    for (label, out) in [
        ("PlayerBattleHUDGraphicsTiles", &mut data.player_hud_tiles),
        ("EnemyBattleHUDGraphicsTiles", &mut data.enemy_hud_tiles),
    ] {
        let bytes = read_label_bytes(&hud, label, consts).map_err(|e| e.in_file(hud_file))?;
        *out = <[u8; 3]>::try_from(bytes.as_slice())
            .map_err(|_| invalid(hud_file, format!("{label}: 3 bajty")))?;
    }
    let pics = asm(dir, "gfx/pics.asm")?;
    data.red_back = crate::intro::read_pic(dir, &pics, "RedPicBack", 0, "RED")?;
    data.old_man_back = crate::intro::read_pic(dir, &pics, "OldManPicBack", 0, "OLD_MAN")?;
    data.ghost = crate::intro::read_pic(dir, &pics, "GhostPic", 0, "GHOST")?;
    data.anims = load_anim_data(dir, consts)?;
    load_turn_data(dir, consts, &mut data)?;
    for (file, len, out) in [
        ("gfx/pokemon/downscaled_5x5.tilemap", 25, &mut data.downscaled_5x5),
        ("gfx/pokemon/downscaled_3x3.tilemap", 9, &mut data.downscaled_3x3),
    ] {
        *out = dir.read(file, FileKind::Blocks)?;
        if out.len() != len {
            return Err(invalid(file, format!("oczekiwano {len} bajtów")));
        }
    }
    for (what, len) in [
        ("hud_tiles1", data.hud_tiles1.len()),
        ("hp_bar_status", data.hp_bar_status.len()),
        ("pokeball_tiles", data.pokeball_tiles.len()),
    ] {
        if len == 0 || len > 64 {
            return Err(invalid("gfx", format!("{what}: zła liczba kafelków")));
        }
    }
    Ok(data)
}

/// Polecenia animacji od etykiety (`battle_anim dźwięk, podanimacja, tileset, opóźnienie` → 3 bajty,
/// `battle_anim dźwięk, efekt` → 2 bajty) do `db -1` (bez niego).
fn read_animation(text: &str, label: &str, consts: &Constants, file: &str) -> AsmResult<Vec<u8>> {
    let mut found = false;
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = strip_comment(raw);
        let (word, args) = keyword(line);
        if word.ends_with(':') && !line.starts_with(char::is_whitespace) {
            found = found || word.trim_end_matches(':') == label;
            continue;
        }
        if !found {
            continue;
        }
        let list = split_args(args);
        match (word, list.as_slice()) {
            ("battle_anim", [sound, sub, tileset, delay]) => {
                let t = byte(consts, tileset, file)?;
                let d = byte(consts, delay, file)?;
                out.push(t.checked_shl(6).unwrap_or(0) | (d & 0x3F));
                out.push(byte(consts, sound, file)?.wrapping_sub(1));
                out.push(byte(consts, sub, file)?);
            }
            ("battle_anim", [sound, effect]) => {
                out.push(byte(consts, effect, file)?);
                out.push(byte(consts, sound, file)?.wrapping_sub(1));
            }
            ("db", ["-1"]) => return Ok(out),
            _ => return Err(invalid(file, format!("{label}: nieznane polecenie {word}"))),
        }
        if out.len() > 256 {
            return Err(invalid(file, format!("{label}: za długa animacja")));
        }
    }
    Err(invalid(file, format!("{label}: brak końca animacji")))
}

/// Podanimacja od etykiety: bajt `subanim typ, n` ((typ << 5) | n) i n wpisów po 3 bajty.
fn read_subanimation(text: &str, label: &str, consts: &Constants, file: &str) -> AsmResult<Vec<u8>> {
    let mut found = false;
    let mut out = Vec::new();
    let mut left = 0_usize;
    for raw in text.lines() {
        let line = strip_comment(raw);
        let (word, args) = keyword(line);
        if word.ends_with(':') && !line.starts_with(char::is_whitespace) {
            found = found || word.trim_end_matches(':') == label;
            continue;
        }
        if !found {
            continue;
        }
        let list = split_args(args);
        match (word, list.as_slice()) {
            ("subanim", [kind, count]) if out.is_empty() => {
                let k = byte(consts, kind, file)?;
                let n = byte(consts, count, file)?;
                out.push(k.checked_shl(5).unwrap_or(0) | (n & 0x1F));
                left = usize::from(n);
            }
            ("db", [a, b, c]) if !out.is_empty() && left > 0 => {
                for v in [a, b, c] {
                    out.push(byte(consts, v, file)?);
                }
                left = left.saturating_sub(1);
            }
            ("", _) => {}
            _ => return Err(invalid(file, format!("{label}: nieznane polecenie {word}"))),
        }
        if !out.is_empty() && left == 0 {
            return Ok(out);
        }
    }
    Err(invalid(file, format!("{label}: niepełna podanimacja")))
}

/// Pary (id, procedura) z linii `makro STAŁA, Procedura` od etykiety.
fn read_effect_table(
    text: &str,
    label: &str,
    macro_name: &str,
    consts: &Constants,
    file: &str,
) -> AsmResult<Vec<(u8, String)>> {
    let mut found = false;
    let mut out = Vec::new();
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        if word == format!("{label}:") {
            found = true;
            continue;
        }
        if !found {
            continue;
        }
        if word == "db" {
            break;
        }
        if word != macro_name {
            continue;
        }
        let list = split_args(args);
        let [id, routine] = list.as_slice() else {
            return Err(invalid(file, format!("{label}: 2 argumenty")));
        };
        out.push((byte(consts, id, file)?, (*routine).to_owned()));
        if out.len() > 256 {
            return Err(invalid(file, "za dużo efektów"));
        }
    }
    if out.is_empty() {
        return Err(invalid(file, format!("brak {label}")));
    }
    Ok(out)
}

/// Dane animacji walki (`data/moves/animations.asm`, `data/battle_anims/*.asm`, `gfx/battle/move_anim_*.png`).
///
/// # Errors
/// Błąd odczytu albo parsowania z nazwą pliku.
pub fn load_anim_data(dir: &PokeredDir, consts: &Constants) -> AsmResult<rustred_core::data::AnimData> {
    let mut data = rustred_core::data::AnimData::default();
    let anim_file = "data/moves/animations.asm";
    let anims = asm(dir, anim_file)?;
    for (_, label) in crate::tables::read_pointer_table(&anims, "AttackAnimationPointers", consts)
        .map_err(|e| e.in_file(anim_file))?
    {
        data.animations
            .push(read_animation(&anims, &label, consts, anim_file)?);
    }
    let sub_file = "data/battle_anims/subanimations.asm";
    let subs = asm(dir, sub_file)?;
    for (_, label) in crate::tables::read_pointer_table(&subs, "SubanimationPointers", consts)
        .map_err(|e| e.in_file(sub_file))?
    {
        data.subanimations
            .push(read_subanimation(&subs, &label, consts, sub_file)?);
    }
    let fb_file = "data/battle_anims/frame_blocks.asm";
    let fbs = asm(dir, fb_file)?;
    for (_, label) in crate::tables::read_pointer_table(&fbs, "FrameBlockPointers", consts)
        .map_err(|e| e.in_file(fb_file))?
    {
        data.frame_blocks
            .push(read_label_bytes(&fbs, &label, consts).map_err(|e| e.in_file(fb_file))?);
    }
    let bc_file = "data/battle_anims/base_coords.asm";
    data.base_coords = read_label_bytes(&asm(dir, bc_file)?, "FrameBlockBaseCoords", consts)
        .and_then(|b| rows::<2>(&b, "FrameBlockBaseCoords"))
        .map_err(|e| e.in_file(bc_file))?;
    let se_file = "data/battle_anims/special_effects.asm";
    data.anim_special_effects = read_effect_table(
        &asm(dir, se_file)?,
        "AnimationIdSpecialEffects",
        "anim_special_effect",
        consts,
        se_file,
    )?;
    let pointers_se_file = "data/battle_anims/special_effect_pointers.asm";
    data.special_effects = read_effect_table(
        &asm(dir, pointers_se_file)?,
        "SpecialEffectPointers",
        "special_effect",
        consts,
        pointers_se_file,
    )?;
    data.tiles0 = image(dir, "gfx/battle/move_anim_0.png")?.tiles();
    data.tiles1 = image(dir, "gfx/battle/move_anim_1.png")?.tiles();
    let monster_file = "gfx/sprites/monster.png";
    data.monster_sprite = image(dir, monster_file)?.tiles();
    if data.monster_sprite.len() < 8 {
        return Err(invalid(monster_file, "oczekiwano co najmniej 8 kafelków"));
    }
    let minimized_file = "engine/battle/animations.asm";
    let anim_text = asm(dir, minimized_file)?;
    data.minimized_mon_sprite = read_bit_rows(
        &anim_text,
        "MinimizedMonSprite",
        "MinimizedMonSpriteEnd",
        minimized_file,
    )?;
    // ETAP R17: tabele efektów specjalnych z `engine/battle/animations.asm` i tilemapy zsuwania obrazka.
    let table =
        |label: &str| read_label_bytes(&anim_text, label, consts).map_err(|e| e.in_file(minimized_file));
    data.spiral_ball_coords = table("SpiralBallAnimationCoordinates")?;
    data.falling_delta_xs = table("FallingObjects_DeltaXs")?;
    data.falling_initial_x = table("FallingObjects_InitialXCoords")?;
    data.falling_initial_movement = table("FallingObjects_InitialMovementData")?;
    data.upward_balls_player = table("UpwardBallsAnimXCoordinatesPlayerTurn")?;
    data.upward_balls_enemy = table("UpwardBallsAnimXCoordinatesEnemyTurn")?;
    data.wavy_offsets = table("WavyScreenLineOffsets")?;
    data.flash_screen_long = table("FlashScreenLongMonochrome")?;
    if data.falling_delta_xs.len() != 9
        || data.falling_initial_x.len() < 20
        || data.falling_initial_movement.len() < 20
    {
        return Err(invalid(minimized_file, "złe tabele spadających obiektów"));
    }
    for (file, out) in [
        ("gfx/pokemon/slide_down_7x5.tilemap", &mut data.slide_down_7x5),
        ("gfx/pokemon/slide_down_7x3.tilemap", &mut data.slide_down_7x3),
    ] {
        *out = dir.read(file, FileKind::Blocks)?;
        if out.len() != 35 && out.len() != 21 {
            return Err(invalid(file, "zła długość tilemapy"));
        }
    }
    Ok(data)
}

/// Najwięcej bajtów w [`read_bit_rows`].
const MAX_BIT_ROWS: usize = 16;

/// Bajty `db %…` między `label:` a `end:`, z opcją RGBDS `pusho b<0><1>` (np. `pusho b.X`: `.` = 0, `X` = 1) i `popo`.
///
/// # Errors
/// Brak etykiet, nieznana linia, zła opcja `b`, wartość inna niż 8 cyfr albo więcej niż [`MAX_BIT_ROWS`] bajtów.
fn read_bit_rows(text: &str, label: &str, end: &str, file: &str) -> AsmResult<Vec<u8>> {
    let (start, stop) = (format!("{label}:"), format!("{end}:"));
    let mut inside = false;
    let mut digits = ['0', '1'];
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if !inside {
            inside = line == start;
            continue;
        }
        if line == stop {
            return Ok(out);
        }
        let (word, args) = keyword(line);
        if word.eq_ignore_ascii_case("pusho") {
            let chars: Vec<char> = args.trim().strip_prefix('b').unwrap_or("").chars().collect();
            digits = match chars.as_slice() {
                [zero, one] if zero != one => [*zero, *one],
                _ => return Err(invalid(file, format!("zła opcja pusho w {label}"))),
            };
        } else if word.eq_ignore_ascii_case("popo") {
            digits = ['0', '1'];
        } else if word == "db" {
            let value = args.trim().strip_prefix('%').unwrap_or("");
            if value.chars().count() != 8 {
                return Err(invalid(file, format!("zły wiersz bitów w {label}")));
            }
            let mut byte = 0_u8;
            for c in value.chars() {
                let bit = if c == digits[1] {
                    1
                } else if c == digits[0] {
                    0
                } else {
                    return Err(invalid(file, format!("zła cyfra w {label}")));
                };
                byte = byte.wrapping_shl(1) | bit;
            }
            out.push(byte);
            if out.len() > MAX_BIT_ROWS {
                return Err(invalid(file, format!("za długie {label}")));
            }
        } else if !line.is_empty() {
            return Err(invalid(file, format!("nieznana linia w {label}")));
        }
    }
    Err(invalid(file, format!("brak {end}")))
}

/// Napisy z linii `li "NAPIS"` (np. `MoveNames`), w kolejności.
fn read_li_strings(text: &str, file: &str) -> AsmResult<Vec<String>> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        if word == "li" {
            let name = args.trim().trim_matches('"').to_owned();
            out.push(name);
            if out.len() > 256 {
                return Err(invalid(file, "za dużo napisów"));
            }
        }
    }
    Ok(out)
}

/// `TypeNames`: tabela `dw .Etykieta` (indeks = numer typu; blok `REPT n … ENDR` powtarzany `n` razy, `n` liczone
/// stałymi z `consts`) i linie `.Etykieta: db "NAZWA@"`.
///
/// # Errors
/// Brak etykiety nazwy, więcej niż 64 typy, zła liczba powtórzeń albo zagnieżdżony / niezamknięty `REPT`.
fn read_type_names(text: &str, file: &str, consts: &Constants) -> AsmResult<Vec<String>> {
    let mut labels = Vec::new();
    let mut names = std::collections::HashMap::new();
    // ETAP R11: `REPT UNUSED_TYPES_END - UNUSED_TYPES` — wcześniej wpis liczony raz (typy od FIRE z przesunięciem).
    let mut repeat: Option<(usize, Vec<String>)> = None;
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        let (word, args) = keyword(line);
        if word.eq_ignore_ascii_case("REPT") {
            if repeat.is_some() {
                return Err(invalid(file, "zagnieżdżony REPT"));
            }
            let count = usize::try_from(consts.eval(args.trim())?)
                .ok()
                .filter(|&n| n <= 64)
                .ok_or_else(|| invalid(file, "zła liczba powtórzeń"))?;
            repeat = Some((count, Vec::new()));
        } else if word.eq_ignore_ascii_case("ENDR") {
            let Some((count, body)) = repeat.take() else {
                return Err(invalid(file, "ENDR bez REPT"));
            };
            for _ in 0..count {
                labels.extend(body.iter().cloned());
                if labels.len() > 64 {
                    return Err(invalid(file, "za dużo typów"));
                }
            }
        } else if word == "dw" {
            match repeat.as_mut() {
                Some((_, body)) if body.len() < 64 => body.push(args.trim().to_owned()),
                Some(_) => return Err(invalid(file, "za długi REPT")),
                None => labels.push(args.trim().to_owned()),
            }
        } else if let Some(label) = word.strip_suffix(':') {
            let (db, value) = keyword(args.trim());
            if db == "db" {
                names.insert(
                    label.to_owned(),
                    value.trim().trim_matches('"').trim_end_matches('@').to_owned(),
                );
            }
        }
        if labels.len() > 64 {
            return Err(invalid(file, "za dużo typów"));
        }
    }
    if repeat.is_some() {
        return Err(invalid(file, "REPT bez ENDR"));
    }
    labels
        .iter()
        .map(|l| {
            names
                .get(l)
                .cloned()
                .ok_or_else(|| invalid(file, format!("brak {l}")))
        })
        .collect()
}

/// Liczba przedmiotów (`NUM_ITEMS`, `constants/item_constants.asm`).
const NUM_ITEMS: usize = 83;

/// Dane przedmiotów (ETAP R20): `ItemNames` (`data/items/names.asm`), `KeyItemFlags` (`data/items/key_items.asm`,
/// `dbit` jak makro `bit_array`), `ItemPrices` (`data/items/prices.asm`, `bcd3` jako 3 bajty BCD), a od ETAPU R36
/// `TechnicalMachines` i ceny TM ([`crate::machines`]).
///
/// # Errors
/// Błąd odczytu, wartość spoza zakresu albo mniej wpisów niż `NUM_ITEMS`.
pub fn load_item_data(dir: &PokeredDir, consts: &Constants) -> AsmResult<ItemData> {
    let names_file = "data/items/names.asm";
    let names = read_li_strings(&asm(dir, names_file)?, names_file)?;
    let key_file = "data/items/key_items.asm";
    let (key_item_flags, bits) = read_key_item_flags(&asm(dir, key_file)?, key_file)?;
    let prices_file = "data/items/prices.asm";
    let prices = read_item_prices(&asm(dir, prices_file)?, prices_file)?;
    if names.len() < NUM_ITEMS || bits != NUM_ITEMS || prices.len() < NUM_ITEMS {
        return Err(invalid(names_file, "za mało przedmiotów"));
    }
    let machines_file = "constants/item_constants.asm";
    let machines = crate::machines::read_machine_names(&asm(dir, machines_file)?, machines_file)?;
    let tm_prices_file = "data/items/tm_prices.asm";
    Ok(ItemData {
        names,
        names_bank: crate::symbole::bank("ItemNames").unwrap_or(0),
        key_item_flags,
        prices,
        machine_moves: crate::machines::machine_moves(&machines, consts, machines_file)?,
        tm_prices: crate::machines::read_tm_prices(&asm(dir, tm_prices_file)?, tm_prices_file)?,
    })
}

/// `KeyItemFlags`: linie `dbit TRUE|FALSE` jako tablica bitów (bit `n % 8` bajtu `n / 8`) i liczba bitów.
///
/// # Errors
/// Wartość inna niż `TRUE`/`FALSE`/`1`/`0` albo więcej niż 256 bitów.
fn read_key_item_flags(text: &str, file: &str) -> AsmResult<(Vec<u8>, usize)> {
    let mut flags = Vec::new();
    let mut bits = 0_usize;
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        if word != "dbit" {
            continue;
        }
        let bit = match args.trim() {
            "TRUE" | "1" => 1_u8,
            "FALSE" | "0" => 0,
            other => return Err(invalid(file, format!("dbit {other}"))),
        };
        if bits >= 256 {
            return Err(invalid(file, "za dużo bitów"));
        }
        let shift = bits & 7;
        if shift == 0 {
            flags.push(0);
        }
        if let Some(byte) = flags.last_mut() {
            *byte |= bit << shift;
        }
        bits = bits.wrapping_add(1);
    }
    Ok((flags, bits))
}

/// `ItemPrices`: linie `bcd3 N` jako 3 bajty BCD.
///
/// # Errors
/// Liczba spoza 0–999999, zły zapis albo więcej niż 256 cen.
fn read_item_prices(text: &str, file: &str) -> AsmResult<Vec<[u8; 3]>> {
    let mut prices = Vec::new();
    for raw in text.lines() {
        let (word, args) = keyword(strip_comment(raw));
        if word != "bcd3" {
            continue;
        }
        let value: u32 = args
            .trim()
            .parse()
            .map_err(|_| invalid(file, format!("bcd3 {}", args.trim())))?;
        if value > 999_999 || prices.len() >= 256 {
            return Err(invalid(file, "cena albo liczba cen poza zakresem"));
        }
        let digits: Vec<u8> = format!("{value:06}")
            .chars()
            .map(|c| c.to_digit(10).and_then(|d| u8::try_from(d).ok()).unwrap_or(0))
            .collect();
        let mut bcd = [0_u8; 3];
        for (byte, pair) in bcd.iter_mut().zip(digits.chunks(2)) {
            let hi = pair.first().copied().unwrap_or(0);
            let lo = pair.get(1).copied().unwrap_or(0);
            *byte = hi << 4 | lo;
        }
        prices.push(bcd);
    }
    Ok(prices)
}

/// Dane tury walki (ETAP R9b1): nazwy ruchów i typów, skuteczność typów, modyfikatory statystyk, ruchy z wysokim
/// krytykiem, gramatyka „used”, tilemapa obrazka, listy efektów.
///
/// # Errors
/// Błąd odczytu albo parsowania z nazwą pliku.
pub fn load_turn_data(dir: &PokeredDir, consts: &Constants, data: &mut BattleData) -> AsmResult<()> {
    data.items = load_item_data(dir, consts)?;
    data.trainers = crate::trainers::load_trainer_data(dir, consts)?;
    data.move_names_bank = crate::symbole::bank("MoveNames").unwrap_or(0);
    let names_file = "data/moves/names.asm";
    data.move_names = read_li_strings(&asm(dir, names_file)?, names_file)?;
    let types_file = "data/types/names.asm";
    data.type_names = read_type_names(&asm(dir, types_file)?, types_file, consts)?;
    let tm_file = "data/types/type_matchups.asm";
    data.type_effects = read_terminated(&asm(dir, tm_file)?, "TypeEffects", consts)
        .and_then(|b| rows::<3>(&b, "TypeEffects"))
        .map_err(|e| e.in_file(tm_file))?;
    let sm_file = "data/battle/stat_modifiers.asm";
    data.stat_mod_ratios = read_label_bytes(&asm(dir, sm_file)?, "StatModifierRatios", consts)
        .and_then(|b| rows::<2>(&b, "StatModifierRatios"))
        .map_err(|e| e.in_file(sm_file))?;
    let hc_file = "data/battle/critical_hit_moves.asm";
    data.high_crit_moves =
        read_terminated(&asm(dir, hc_file)?, "HighCriticalMoves", consts).map_err(|e| e.in_file(hc_file))?;
    let gr_file = "data/moves/grammar.asm";
    let grammar =
        read_label_bytes(&asm(dir, gr_file)?, "MoveGrammar", consts).map_err(|e| e.in_file(gr_file))?;
    data.move_grammar = grammar
        .split(|b| *b == 0)
        .take_while(|set| set.first() != Some(&0xFF))
        .map(<[u8]>::to_vec)
        .collect();
    data.front_tilemap = dir.read("gfx/pokemon/front.tilemap", FileKind::Blocks)?;
    if data.front_tilemap.len() != 49 {
        return Err(invalid("gfx/pokemon/front.tilemap", "oczekiwano 49 bajtów"));
    }
    let lists = [
        ("data/battle/residual_effects_1.asm", "ResidualEffects1"),
        ("data/battle/residual_effects_2.asm", "ResidualEffects2"),
        ("data/battle/always_happen_effects.asm", "AlwaysHappenSideEffects"),
        ("data/battle/set_damage_effects.asm", "SetDamageEffects"),
        ("data/battle/special_effects.asm", "SpecialEffectsCont"),
    ];
    let mut out = Vec::new();
    for (file, label) in lists {
        out.push(read_terminated(&asm(dir, file)?, label, consts).map_err(|e| e.in_file(file))?);
    }
    let special_file = "data/battle/special_effects.asm";
    let mut special = read_label_bytes(&asm(dir, special_file)?, "SpecialEffects", consts)
        .map_err(|e| e.in_file(special_file))?;
    special.extend(out.get(4).cloned().unwrap_or_default());
    data.effect_lists = rustred_core::data::EffectLists {
        residual1: out.first().cloned().unwrap_or_default(),
        residual2: out.get(1).cloned().unwrap_or_default(),
        always_happen: out.get(2).cloned().unwrap_or_default(),
        set_damage: out.get(3).cloned().unwrap_or_default(),
        special_cont: out.get(4).cloned().unwrap_or_default(),
        special,
    };
    if data.move_names.len() < 165 || data.stat_mod_ratios.len() != 13 {
        return Err(invalid(names_file, "za mało ruchów albo modyfikatorów"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn flagi_przedmiotow_kluczowych_jak_bit_array() {
        let text = "KeyItemFlags:\n\tbit_array\n\tdbit FALSE ; A\n\tdbit TRUE ; B\n".to_owned()
            + &"\tdbit FALSE\n".repeat(6)
            + "\tdbit TRUE\n\tend_bit_array 9\n";
        let (flags, bits) = read_key_item_flags(&text, "t").unwrap();
        assert_eq!((flags, bits), (vec![0b10, 0b1], 9));
        assert!(read_key_item_flags("\tdbit 2\n", "t").is_err());
    }

    #[test]
    fn ceny_jako_bcd() {
        let text = "ItemPrices::\n\ttable_width 3\n\tbcd3 0 ; X\n\tbcd3 1200\n\tbcd3 999999\n";
        assert_eq!(
            read_item_prices(text, "t").unwrap(),
            vec![[0, 0, 0], [0, 0x12, 0], [0x99, 0x99, 0x99]]
        );
        assert!(read_item_prices("\tbcd3 1000000\n", "t").is_err());
        assert!(read_item_prices("\tbcd3 -1\n", "t").is_err());
    }

    proptest! {
        #[test]
        fn parsery_przedmiotow_bez_paniki(text in "(\\tdbit [A-Z01]{0,6}\n|\\tbcd3 [0-9-]{0,8}\n|.{0,20}\n){0,40}") {
            let _ = read_key_item_flags(&text, "t");
            let _ = read_item_prices(&text, "t");
        }
    }

    #[test]
    fn wiersze_bitow_z_opcja_pusho() {
        let text = "X:\nMinimizedMonSprite:\npusho b.X ; . = 0\n\tdb %...XX...\n\tdb %XXXXXXXX\npopo\n\tdb %00000011\nMinimizedMonSpriteEnd:\n";
        let rows = read_bit_rows(text, "MinimizedMonSprite", "MinimizedMonSpriteEnd", "x").unwrap();
        assert_eq!(rows, [0x18, 0xFF, 0x03]);
        assert!(read_bit_rows("A:\n\tdb %...X\nB:\n", "A", "B", "x").is_err());
        assert!(read_bit_rows("A:\n\tdb %0000000\n", "A", "B", "x").is_err());
    }

    proptest! {
        #[test]
        fn wiersze_bitow_bez_paniki(lines in proptest::collection::vec("(pusho|popo|db|nop) [b.X01%]{0,12}", 0..40)) {
            let text = format!("A:\n{}\nB:\n", lines.join("\n"));
            let _ = read_bit_rows(&text, "A", "B", "x");
        }
    }

    fn consts() -> Constants {
        let mut c = Constants::new();
        c.read("DEF PIDGEY EQU $24\nDEF RATTATA EQU $A5\n").unwrap();
        c
    }

    #[test]
    fn trawa_z_warunkiem_wersji_red() {
        let text = "Route2WildMons:\n\tdef_grass_wildmons 25\n\tdb 3, RATTATA\n\tdb 3, RATTATA\n\tdb 3, RATTATA\n\t\
                    db 3, RATTATA\n\tdb 3, RATTATA\n\tdb 3, RATTATA\n\tdb 3, RATTATA\n\tdb 3, RATTATA\nIF DEF(_RED)\n\t\
                    db 4, PIDGEY\n\tdb 5, PIDGEY\nENDC\nIF DEF(_BLUE)\n\tdb 9, RATTATA\n\tdb 9, RATTATA\nENDC\n\t\
                    end_grass_wildmons\n\tdef_water_wildmons 0\n\tend_water_wildmons\n";
        let map = read_wild_map(text, "Route2WildMons", &consts(), "x").unwrap();
        assert_eq!(map.grass_rate, 25);
        assert_eq!(map.grass[16..], [4, 0x24, 5, 0x24]);
        assert_eq!(map.water_rate, 0);
        assert_eq!(map.water, [0; 20]);
    }

    #[test]
    fn nazwy_typow_z_rept() {
        let mut c = consts();
        c.read("DEF UNUSED_TYPES EQU $02\nDEF UNUSED_TYPES_END EQU $05\n")
            .unwrap();
        let text = "TypeNames:\n\tdw .Normal\n\tdw .Bird\nREPT UNUSED_TYPES_END - UNUSED_TYPES\n\tdw .Normal\nENDR\n\t\
                    dw .Fire\n.Normal: db \"NORMAL@\"\n.Bird: db \"BIRD@\"\n.Fire: db \"FIRE@\"\n";
        let names = read_type_names(text, "x", &c).unwrap();
        assert_eq!(names, ["NORMAL", "BIRD", "NORMAL", "NORMAL", "NORMAL", "FIRE"]);
        assert!(read_type_names("REPT 2\n\tdw .A\n", "x", &c).is_err());
        assert!(read_type_names("ENDR\n", "x", &c).is_err());
        assert!(read_type_names("REPT 999\n\tdw .A\nENDR\n", "x", &c).is_err());
    }

    #[test]
    fn za_malo_slotow_to_blad() {
        let text = "XWildMons:\n\tdef_grass_wildmons 25\n\tdb 3, RATTATA\n\tend_grass_wildmons\n";
        assert!(read_wild_map(text, "XWildMons", &consts(), "x").is_err());
    }

    #[test]
    fn szanse_slotow() {
        let text = "\twild_chance 51\n\twild_chance 51\n\twild_chance 39\n\twild_chance 25\n\twild_chance 25\n\t\
                    wild_chance 25\n\twild_chance 13\n\twild_chance 13\n\twild_chance 11\n\twild_chance 3\n";
        let chances = read_slot_chances(text, "x").unwrap();
        assert_eq!(chances[0], [50, 0]);
        assert_eq!(chances[9], [255, 18]);
    }

    proptest::proptest! {
        #[test]
        fn dowolny_tekst_bez_paniki(text in ".{0,300}") {
            let _ = read_wild_map(&text, "XWildMons", &consts(), "x");
            let _ = read_slot_chances(&text, "x");
            let _ = active_lines(&text, "x");
        }
    }
}
