//! Silnik RustRed: port procedur Pokémon Red z plików `.asm` pret/pokered.
//!
//! Silnik nie ma okna i nie czyta plików. Dostaje gotowe dane ([`data::GameData`], wczytane przez crate
//! `rustred-asm`) i stan przycisków ([`port::HostPort`]), a sam posiada pamięć gry ([`mem::Gb`]). Działa w stałym
//! kroku klatek Game Boya ([`clock`]: 4 194 304 Hz / 70 224 cykli = 59,7275 kl./s) i jest deterministyczny:
//! źródło losowości ([`mem::DivModel`]) ma jawne ziarno.
//!
//! `DelayFrame` to `delay_frame(gb).await` ([`home::vblank::delay_frame`]); wykonawca ([`exec::Task`]) odpytuje
//! procedurę główną raz na klatkę.
//!
//! Nazwy modułów i funkcji odpowiadają plikom i etykietom asm (`home/joypad2.asm:JoypadLowSensitivity` →
//! [`home::joypad2::joypad_low_sensitivity`]; etykieta z podkreśleniem `_Joypad` → `joypad_`). Rustdoc każdej
//! procedury podaje źródło asm, zgodność ze sprzętem i uproszczenia.

#![forbid(unsafe_code)]

pub mod audio;
pub mod clock;
pub mod data;
pub mod engine;
pub mod exec;
pub mod golden;
pub mod home;
pub mod hw;
pub mod mem;
pub mod porsche;
pub mod port;
pub mod ram;
pub mod render;
pub mod scripts;
pub mod story;
pub mod tools;
pub mod walkthrough;
