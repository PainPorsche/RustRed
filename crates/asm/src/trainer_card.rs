//! Grafika karty trenera (ETAP R40): `gfx/trainer_card.asm` (`TrainerInfoTextBoxTileGraphics`, `BlankLeaderNames`,
//! `CircleTile`, `BadgeNumbersTileGraphics`) i `engine/menus/draw_badges.asm` (`GymLeaderFaceAndBadgeTileGraphics`).

use rustred_core::data::TrainerCardData;

use crate::error::AsmResult;
use crate::fs::PokeredDir;
use crate::loader::read_tiles;

/// Kafelki `trainer_info.png` (24 × 24): 8 kafelków ramki i tło.
const TEXT_BOX_TILES: usize = 9;
/// Kafelki `blank_leader_names.png` (16 × 88).
const LEADER_NAME_TILES: usize = 22;
/// Kafelki `badge_numbers.png` (16 × 32).
const BADGE_NUMBER_TILES: usize = 8;
/// Kafelki `badges.png` (16 × 256): 8 liderów po 8 kafelków.
const FACE_AND_BADGE_TILES: usize = 64;

/// Wczytuje grafikę karty trenera; `BlankLeaderNames` i `CircleTile` łączy w jedną listę, bo `DrawTrainerInfo`
/// kopiuje $17 kafelków od `BlankLeaderNames`, czyli razem z kółkiem leżącym za nimi w ROM-ie.
///
/// # Errors
/// Błąd odczytu PNG albo zła liczba kafelków (z nazwą pliku).
pub fn load_trainer_card_data(dir: &PokeredDir) -> AsmResult<TrainerCardData> {
    let mut leader_names = read_tiles(dir, "gfx/trainer_card/blank_leader_names.png", LEADER_NAME_TILES)?;
    leader_names.extend(read_tiles(dir, "gfx/trainer_card/circle_tile.png", 1)?);
    Ok(TrainerCardData {
        text_box: read_tiles(dir, "gfx/trainer_card/trainer_info.png", TEXT_BOX_TILES)?,
        leader_names,
        badge_numbers: read_tiles(dir, "gfx/trainer_card/badge_numbers.png", BADGE_NUMBER_TILES)?,
        faces_and_badges: read_tiles(dir, "gfx/trainer_card/badges.png", FACE_AND_BADGE_TILES)?,
    })
}
