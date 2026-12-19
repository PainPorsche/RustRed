//! Bezpieczne parsery plików dekompilacji [pret/pokered](https://github.com/pret/pokered).
//!
//! Crate czyta dane gry (stałe `DEF … EQU`, `const_def`, palety, `pokered.sym`, a w kolejnych etapach makra map,
//! `object_event`, `INCBIN`, pliki `.blk`, grafiki PNG) z lokalnej kopii pokered wskazanej przez użytkownika
//! i składa z nich [`rustred_core::data::GameData`]. Dane Nintendo nie są częścią programu.
//!
//! # Bezpieczeństwo
//!
//! Wszystkie pliki pokered są **danymi niezaufanymi** (ktoś może podsunąć zmodyfikowany klon):
//! - bez `eval` — wyrażenia RGBDS liczy [`expr`] z arytmetyką `checked_*` i limitami długości i głębokości,
//! - tylko zwykłe pliki z limitem rozmiaru na typ, ścieżka nie wychodzi poza katalog pokered ([`fs`]),
//! - złe dane kończą się błędem ([`error::AsmError`]), nigdy paniką; indeksowanie i arytmetyka bez kontroli
//!   są w tym crate zabronione lintami.

#![forbid(unsafe_code)]
#![deny(clippy::indexing_slicing, clippy::arithmetic_side_effects)]
// W testach arytmetyka bez kontroli jest dozwolona — liczy oczekiwane wyniki, nie dane z pokered.
#![cfg_attr(test, allow(clippy::arithmetic_side_effects))]

pub mod audio;
pub mod battle;
pub mod consts;
pub mod error;
pub mod events;
pub mod expr;
pub mod fs;
pub mod image;
pub mod intro;
pub mod loader;
pub mod machines;
pub mod map_events;
pub mod maps;
pub mod oak_speech;
pub mod objects;
pub mod palettes;
pub mod pokemon;
pub mod sgb;
pub mod sprites;
pub mod story;
pub mod sym;
pub mod symbole;
pub mod tables;
pub mod text;
pub mod texts;
pub mod town_map;
pub mod trainer_card;
pub mod trainers;
pub mod travel;
