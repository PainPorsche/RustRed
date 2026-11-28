//! `home/joypad.asm`: odczyt przycisków (`ReadJoypad`) i `Joypad`.

use crate::engine::joypad::joypad_;
use crate::exec::GameResult;
use crate::mem::Gb;

/// Odczytuje matrycę przycisków do `hJoyInput` (1 = wciśnięty).
///
/// # Źródło asm
/// `home/joypad.asm` → `ReadJoypad` (wybór kierunków, 6 odczytów `rJOYP`, wybór przycisków, 10 odczytów,
/// `cpl`, złożenie bajtu: kierunki w bitach 7–4, przyciski w bitach 3–0).
///
/// # Zgodność ze sprzętem
/// Wołane z VBlank raz na klatkę. Wynik ma ten sam układ bitów co w oryginale. Stan matrycy pochodzi z
/// [`crate::port::HostPort::read_matrix`].
///
/// # Uproszczenia
/// Wielokrotne odczyty `rJOYP` (stabilizacja sygnału) nie mają odpowiednika — host podaje stan od razu.
pub fn read_joypad(gb: &mut Gb) {
    gb.hram.joy_input = gb.port.read_matrix();
}

/// Aktualizuje `hJoyHeld`, `hJoyPressed`, `hJoyReleased` z `hJoyInput`.
///
/// # Źródło asm
/// `home/joypad.asm` → `Joypad` (`homecall _Joypad`).
///
/// # Zgodność ze sprzętem
/// Patrz [`joypad_`]: gdy trzymane są A+B+START+SELECT, procedura czeka klatkę i próbuje od nowa.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`] po 16 klatkach trzymania A+B+START+SELECT (licząc od `Init`).
pub async fn joypad(gb: &mut Gb) -> GameResult {
    joypad_(gb).await
}
