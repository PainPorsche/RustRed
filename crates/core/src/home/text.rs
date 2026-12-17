//! `home/text.asm`, `home/print_text.asm`, `home/copy2.asm` (część), `home/window.asm` (`PrintText`) i
//! `home/joypad2.asm` (`WaitForTextScrollButtonPress`, `ManualTextScroll`): ramki, drukowanie napisów
//! i polecenia tekstu (ETAP R5).
//!
//! Wskaźniki do `wTileMap` są adresami GB (`hlcoord x, y` = `$C3A0 + 20·y + x`) — jak `hl`/`bc` w asm i jak
//! `wTextDest`/`wMenuCursorLocation` w pamięci. Źródło napisu ([`Src`]) to tekst z danych pokered (zamiast ROM-u),
//! pamięć RAM (`wPlayerName`) albo stały napis z kodu (`"POKé@"`).

use std::rc::Rc;

use crate::exec::GameResult;
use crate::home::audio::{Sfx, play_sound, wait_for_sound_to_finish};
use crate::home::delay::delay_frames;
use crate::home::joypad::joypad;
use crate::home::joypad2::joypad_low_sensitivity;
use crate::home::palettes::delay3;
use crate::home::pokemon::play_cry;
use crate::home::vblank::delay_frame;
use crate::hw::{
    BIT_FAST_TEXT_DELAY, BIT_NO_TEXT_DELAY, BIT_SINGLE_SPACED_LINES, BIT_TEXT_DELAY, LINK_STATE_BATTLING,
    PAD_A, PAD_B, ch,
};
use crate::mem::{Gb, SCREEN_HEIGHT, SCREEN_WIDTH};

/// Adres `wTileMap` (`pokered.sym`).
pub const W_TILE_MAP: u16 = 0xC3A0;
/// `SCREEN_WIDTH` jako przesunięcie adresu.
const ROW: u16 = 20;

/// Ile obrotów pętli oczekiwania (`WaitForTextScrollButtonPress`, `HandleMenuInput.loop2`) mieści się w jednej klatce.
///
/// Pętle w asm nie mają `DelayFrame` — kręcą się, aż VBlank zmieni `hJoyPressed`; `HandleDownArrowBlinkTiming`
/// zmniejsza liczniki migania ▼ w każdym obrocie, więc tempo migania zależy od cykli procesora, których port nie
/// liczy. Wartość z golden trace'u (`hDownArrowBlinkCount1` co klatkę) — patrz `docs/etapy/ETAP-R5.md`.
pub const LOOP_ITERATIONS_PER_FRAME: u8 = 42;

/// Dodatkowe obroty na klatkę, gdy VBlank nie przegląda sprite'ów (`wUpdateSpritesEnabled` ≠ 1: intro, przemowa
/// Oaka) — golden trace'y przemowy zgadzają się dla 2 i 3 (43 obroty już nie), przyjęte 2 (D55).
const NO_SPRITE_UPDATE_BONUS: u8 = 3;

/// Obroty pętli bez `DelayFrame` w bieżącej klatce: [`LOOP_ITERATIONS_PER_FRAME`] minus praca VBlank, której port
/// nie liczy w cyklach — 1 za animację kafelków tilesetu (`UpdateMovingBgTiles`, `hTileAnimations` ≠ 0) i 1 za
/// każdego widocznego NPC (`PrepareOAMData`, `IMAGEINDEX` ≠ $FF) i ⌊n²/16⌋ przy wielu NPC; bez `PrepareOAMData` —
/// `NO_SPRITE_UPDATE_BONUS` (2) więcej. Golden trace'y: pokój Reda 42, parter z mamą 41, Pallet Town 40 (D40),
/// przemowa Oaka 44 (D55), laboratorium Oaka z 10 NPC 26 (D58).
#[must_use]
pub fn loop_iterations_per_frame(gb: &Gb) -> u8 {
    let animated = gb.hram.tile_animations != 0;
    // `PrepareOAMData` przegląda sprite'y tylko przy `wUpdateSpritesEnabled = 1` (intro i tytuł: $FF).
    let visible = if gb.wram.update_sprites_enabled == 1 {
        (1..16_u8)
            .filter(|n| gb.wram.spr1((n << 4) | crate::hw::sprite1::IMAGE_INDEX) != 0xFF)
            .count()
    } else {
        0
    };
    // Koszt NPC rośnie szybciej niż liniowo (VBlank: `PrepareOAMData`, kolizje sprite'ów): n + ⌊n²/16⌋ — golden
    // trace'y z 1 i 2 NPC (D40) i laboratorium Oaka z 10 NPC: 26 obrotów (zgodne 25–26, D58).
    let npc = u8::try_from(visible).unwrap_or(u8::MAX);
    let cost = u8::from(animated)
        .saturating_add(npc)
        .saturating_add(npc.saturating_mul(npc) / 16);
    let bonus = if gb.wram.update_sprites_enabled == 1 {
        0
    } else {
        NO_SPRITE_UPDATE_BONUS
    };
    LOOP_ITERATIONS_PER_FRAME
        .saturating_add(bonus)
        .saturating_sub(cost)
        .max(1)
}

/// `hlcoord x, y`.
#[must_use]
pub const fn coord(x: u8, y: u8) -> u16 {
    W_TILE_MAP + (y as u16) * ROW + x as u16
}

/// Czyta bajt spod adresu GB (szybko dla `wTileMap`).
#[must_use]
pub fn peek(gb: &Gb, address: u16) -> u8 {
    match address.checked_sub(W_TILE_MAP).map(usize::from) {
        Some(i) if i < SCREEN_WIDTH * SCREEN_HEIGHT => gb.wram.tile_map.get(i).copied().unwrap_or(0),
        _ => gb.read_address(address).unwrap_or(0),
    }
}

/// Zapisuje bajt pod adresem GB (szybko dla `wTileMap`); adresy poza modelem są pomijane.
pub fn poke(gb: &mut Gb, address: u16, value: u8) {
    match address.checked_sub(W_TILE_MAP).map(usize::from) {
        Some(i) if i < SCREEN_WIDTH * SCREEN_HEIGHT => {
            if let Some(slot) = gb.wram.tile_map.get_mut(i) {
                *slot = value;
            }
        }
        _ => {
            gb.write_address(address, value);
        }
    }
}

/// Źródło bajtów napisu lub tekstu (`de` w `PlaceString`, `hl` w `TextCommandProcessor`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Src {
    /// Tekst z danych pokered: numer i przesunięcie.
    Text(u16, usize),
    /// Pamięć RAM pod adresem GB (np. `wPlayerName`).
    Ram(u16),
    /// Stały napis z kodu (np. `PlacePOKeText`), zakodowany przez `charmap`.
    Bytes(Rc<[u8]>, usize),
}

impl Src {
    /// Bajt pod wskaźnikiem (poza tekstem: `@`, czyli koniec).
    #[must_use]
    pub fn byte(&self, gb: &Gb) -> u8 {
        match self {
            Self::Text(index, offset) => gb
                .data
                .text
                .bytes(*index)
                .and_then(|b| b.get(*offset))
                .copied()
                .unwrap_or(ch::TERMINATOR),
            Self::Ram(address) => gb.read_address(*address).unwrap_or(ch::TERMINATOR),
            Self::Bytes(bytes, offset) => bytes.get(*offset).copied().unwrap_or(ch::TERMINATOR),
        }
    }

    /// Wskaźnik przesunięty o `n`.
    #[must_use]
    pub fn add(&self, n: usize) -> Self {
        match self {
            Self::Text(index, offset) => Self::Text(*index, offset.saturating_add(n)),
            Self::Ram(address) => Self::Ram(address.wrapping_add(u16::try_from(n).unwrap_or(u16::MAX))),
            Self::Bytes(bytes, offset) => Self::Bytes(Rc::clone(bytes), offset.saturating_add(n)),
        }
    }

    /// Słowo little endian pod wskaźnikiem (argument polecenia tekstu).
    fn word(&self, gb: &Gb) -> u16 {
        u16::from_le_bytes([self.byte(gb), self.add(1).byte(gb)])
    }
}

/// Stały napis z kodu, np. `"POKé@"` → bajty `charmap`.
fn fixed(gb: &Gb, text: &str) -> Src {
    let bytes = gb.data.text.encode(text).unwrap_or_else(|| vec![ch::TERMINATOR]);
    Src::Bytes(Rc::from(bytes), 0)
}

/// Rysuje ramkę `c`×`b` (wnętrze) z lewym górnym rogiem pod `hl`.
///
/// # Źródło asm
/// `home/text.asm` → `TextBoxBorder` (`.PlaceChars`).
///
/// # Zgodność ze sprzętem
/// Bez klatek. `b = 0` albo `c = 0` w asm oznacza 256 powtórzeń (`dec` bez sprawdzenia przed pętlą) — tak samo tu.
///
/// # Uproszczenia
/// Brak.
pub fn text_box_border(gb: &mut Gb, hl: u16, b: u8, c: u8) {
    text_box_border_top(gb, hl, c);
    text_box_border_rest(gb, hl, b, c);
}

/// [`text_box_border`] z możliwym `VBlank` po górnej krawędzi ([`crate::home::update_sprites::work_vblank`],
/// `default` — w grze; D64).
pub async fn text_box_border_split(gb: &mut Gb, hl: u16, b: u8, c: u8, default: bool) {
    // ETAP R12: gdy wyrocznia `# pc` wskazuje miejsce w samej ramce, VBlank wypada tam (HL).
    let inside = crate::home::update_sprites::oracle(gb).is_some_and(|(label, at, _)| {
        (label == "TextBoxBorder" || label.starts_with("TextBoxBorder."))
            && at > hl.wrapping_add(u16::from(c) + 1)
            && at < hl.wrapping_add((u16::from(b) + 2) * ROW)
    });
    if inside {
        return text_box_border_oracle(gb, hl, b, c).await;
    }
    text_box_border_top(gb, hl, c);
    crate::home::update_sprites::work_vblank(gb, default).await;
    text_box_border_rest(gb, hl, b, c);
}

/// [`text_box_border`] z możliwym `VBlank` w środku (ETAP R12): w testach, gdy wyrocznia `# pc` wskazuje
/// `TextBoxBorder…` z HL = adres następnego kafelka (zapisy w kolejności rosnących adresów — wcześniejsze już są);
/// w grze bez `VBlank`.
pub async fn text_box_border_oracle(gb: &mut Gb, hl: u16, b: u8, c: u8) {
    let split = crate::home::update_sprites::oracle(gb).and_then(|(label, at, _)| {
        // ETAP R38: HL w tej ramce — kilka ramek bywa rysowanych w jednej klatce (menu PC Billa i „What?”).
        let here = (hl..hl.wrapping_add((u16::from(b) + 2) * ROW)).contains(&at);
        (here && (label == "TextBoxBorder" || label.starts_with("TextBoxBorder."))).then_some(at)
    });
    let Some(at) = split else {
        text_box_border(gb, hl, b, c);
        return;
    };
    // Ramka na kopii, potem zapis do `wTileMap` w dwóch częściach: przed `at` i od `at`.
    let rows = u16::from(b) + 2;
    let width = u16::from(c) + 2;
    let saved: Vec<u8> = (0..rows * ROW).map(|i| peek(gb, hl.wrapping_add(i))).collect();
    text_box_border(gb, hl, b, c);
    let drawn: Vec<u8> = (0..rows * ROW).map(|i| peek(gb, hl.wrapping_add(i))).collect();
    for (i, &byte) in saved.iter().enumerate() {
        poke(gb, hl.wrapping_add(u16::try_from(i).unwrap_or(0)), byte);
    }
    let in_box = |i: u16| i % ROW < width;
    for pass in [true, false] {
        if !pass {
            crate::home::update_sprites::work_vblank(gb, false).await;
        }
        for (i, &byte) in drawn.iter().enumerate() {
            let i = u16::try_from(i).unwrap_or(0);
            let address = hl.wrapping_add(i);
            if in_box(i) && (address < at) == pass {
                poke(gb, address, byte);
            }
        }
    }
}

/// Górna krawędź ramki `TextBoxBorder`.
fn text_box_border_top(gb: &mut Gb, hl: u16, c: u8) {
    let count = |n: u8| if n == 0 { 256 } else { u16::from(n) };
    poke(gb, hl, ch::BOX_TOP_LEFT);
    let mut at = hl.wrapping_add(1);
    for _ in 0..count(c) {
        poke(gb, at, ch::BOX_HORIZONTAL);
        at = at.wrapping_add(1);
    }
    poke(gb, at, ch::BOX_TOP_RIGHT);
}

/// Środkowe wiersze i dolna krawędź ramki `TextBoxBorder`.
fn text_box_border_rest(gb: &mut Gb, hl: u16, b: u8, c: u8) {
    let count = |n: u8| if n == 0 { 256 } else { u16::from(n) };
    let place = |gb: &mut Gb, mut at: u16, tile: u8| {
        for _ in 0..count(c) {
            poke(gb, at, tile);
            at = at.wrapping_add(1);
        }
        at
    };
    let mut row = hl;
    for _ in 0..count(b) {
        row = row.wrapping_add(ROW);
        poke(gb, row, ch::BOX_VERTICAL);
        let end = place(gb, row.wrapping_add(1), ch::SPACE);
        poke(gb, end, ch::BOX_VERTICAL);
    }
    row = row.wrapping_add(ROW);
    poke(gb, row, ch::BOX_BOTTOM_LEFT);
    let end = place(gb, row.wrapping_add(1), ch::BOX_HORIZONTAL);
    poke(gb, end, ch::BOX_BOTTOM_RIGHT);
}

/// Wypełnia spacjami obszar `c`×`b` od `hl`.
///
/// # Źródło asm
/// `home/copy2.asm` → `ClearScreenArea`.
///
/// # Uproszczenia
/// Brak.
pub fn clear_screen_area(gb: &mut Gb, hl: u16, b: u8, c: u8) {
    let mut row = hl;
    for _ in 0..b.max(1) {
        for i in 0..u16::from(c.max(1)) {
            poke(gb, row.wrapping_add(i), ch::SPACE);
        }
        row = row.wrapping_add(ROW);
    }
}

/// Czeka po literze, chyba że opóźnienie jest wyłączone albo gracz trzyma A lub B.
///
/// # Źródło asm
/// `home/print_text.asm` → `PrintLetterDelay` (`.waitOneFrame`, `.checkButtons`, `.endWait`, `.buttonsNotPressed`).
///
/// # Zgodność ze sprzętem
/// `hFrameCounter` = TEXT SPEED (`wOptions & $F`) przy `BIT_FAST_TEXT_DELAY`, inaczej 1; pętla czyta `Joypad`
/// i kończy się, gdy VBlank wyzeruje licznik (tyle klatek, ile wynosi licznik). Trzymane A albo B kończy
/// czekanie po jednym `DelayFrame`. `BIT_NO_TEXT_DELAY` i brak `BIT_TEXT_DELAY` — bez klatek.
///
/// # Uproszczenia
/// Pętla bez `DelayFrame` w asm kręci się do VBlank — tu jeden obrót i drugi odczyt `Joypad` na klatkę (kolejne
/// odczyty w tej samej klatce zerują `hJoyPressed`/`hJoyReleased`, jak w oryginale). Gdy A albo B przychodzi
/// w klatce, w której licznik doszedł do zera, wynik zależy od miejsca przerwania w pętli (cykle procesora) —
/// golden trace'y omijają takie klatki (D54). Przyspieszacz PORSCHE „Szybki tekst” (`HostPort::porsche`) działa jak
/// `BIT_NO_TEXT_DELAY`, „Szybkie walki” tak samo, ale tylko w walce (`wIsInBattle` ≠ 0, D82); w trybie PAIN oba
/// są wyłączone.
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn print_letter_delay(gb: &mut Gb) -> GameResult {
    let porsche = gb.port.porsche();
    if porsche.szybki_tekst
        || (porsche.szybkie_walki && gb.wram.is_in_battle != 0)
        || gb.wram.status_flags5 & (1 << BIT_NO_TEXT_DELAY) != 0
        || gb.wram.letter_printing_delay_flags & (1 << BIT_TEXT_DELAY) == 0
    {
        return Ok(());
    }
    gb.hram.frame_counter = if gb.wram.letter_printing_delay_flags & (1 << BIT_FAST_TEXT_DELAY) != 0 {
        gb.wram.options & 0x0F
    } else {
        1
    };
    loop {
        joypad(gb).await?;
        if gb.hram.joy_held & (PAD_A | PAD_B) != 0 {
            delay_frame(gb).await;
            return Ok(());
        }
        if gb.hram.frame_counter == 0 {
            return Ok(());
        }
        joypad(gb).await?; // pętla bez DelayFrame czyta Joypad dalej w tej samej klatce
        delay_frame(gb).await;
        // Pętla bez `DelayFrame`: gdy VBlank wypadł po odczycie `hJoyInput` w `Joypad`, obrót kończy się ze starymi
        // przyciskami i sprawdzeniem licznika (nowe A/B widać dopiero w następnym obrocie). W testach — wyrocznia
        // z trace'u (`# przerwanie przycisków`), w grze — odczyt od nowa (ETAP R9b1).
        let key = usize::try_from(gb.frame.saturating_sub(1)).unwrap_or(usize::MAX);
        let fresh = gb
            .joypad_interrupts
            .as_ref()
            .is_none_or(|list| list.contains(&key));
        if !fresh && gb.hram.frame_counter == 0 {
            return Ok(());
        }
    }
}

/// Co zrobić po `PlaceString` (dla `TextCommand_START`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum After {
    /// Napis skończył się na `@` pod tym wskaźnikiem — tekst biegnie od następnego bajtu.
    At(Src),
    /// `<DONE>`/`<PROMPT>`: koniec przetwarzania tekstu (następne polecenie to `TX_END`).
    Stop,
    /// Dalsze polecenia z innego miejsca (`<NULL>` → `TextIDErrorText`).
    Jump(Src),
}

/// Wynik `PlaceString`: `bc` (pozycja za ostatnim znakiem) i dalszy ciąg.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    /// `bc` po powrocie.
    pub bc: u16,
    /// Gdzie biegnie tekst.
    pub after: After,
}

/// Wypisuje napis od `de` do `@` pod `hl` (znaki sterujące jak w oryginale), z opóźnieniem po każdej literze.
///
/// # Źródło asm
/// `home/text.asm` → `PlaceString`, `PlaceNextChar`, `NextChar`, `NullChar`, `PrintPlayerName`, `PrintRivalName`,
/// `TrainerChar`…`PlacePKMN`, `PlaceCommandCharacter`, `ContText`, `PlaceDexEnd`, `PromptText`, `DoneText`,
/// `Paragraph`, `PageChar`, `_ContText`, `_ContTextNoPause`.
///
/// # Zgodność ze sprzętem
/// `<NEXT>` przesuwa początek wiersza o 2 wiersze (1 przy `BIT_SINGLE_SPACED_LINES`), `<LINE>` → (1, 16);
/// `<PARA>`: ▼, `ProtectedDelay3`, `ManualTextScroll`, czyszczenie, 20 klatek; `<CONT>` przez `_ContCharText`
/// (`<_CONT>`: ▼, czekanie, dwa `ScrollTextUpOneLine` po 5 klatek); `<PROMPT>`: ▼, czekanie, koniec.
///
/// # Uproszczenia
/// `<TARGET>` i `<USER>` (imiona w walce) — etap walk; tu pomijane.
///
/// # Errors
/// Soft reset z `Joypad`.
#[allow(clippy::too_many_lines)] // jedna tablica znaków sterujących `PlaceNextChar`
pub async fn place_string(gb: &mut Gb, src: Src, hl: u16) -> GameResult<Placed> {
    let mut start = hl; // `push hl` na wejściu
    let mut hl = hl;
    let mut de = src;
    loop {
        // Długi napis bez opóźnienia liter (np. menu ruchów) może przekroczyć klatkę: w testach VBlank przed znakiem
        // (albo tuż po `ld [hli], a` poprzedniego) z wyroczni `# pc K: PlaceNextChar… $HL` (ETAP R11), w grze bez.
        let no_delay = gb.wram.status_flags5 & (1 << BIT_NO_TEXT_DELAY) != 0
            || gb.wram.letter_printing_delay_flags & (1 << BIT_TEXT_DELAY) == 0;
        crate::home::update_sprites::work_vblank_at_place_char(gb, hl, no_delay).await;
        let a = de.byte(gb);
        match a {
            ch::TERMINATOR => {
                return Ok(Placed {
                    bc: hl,
                    after: After::At(de),
                });
            }
            ch::NEXT => {
                let step = if gb.hram.ui_layout_flags & (1 << BIT_SINGLE_SPACED_LINES) != 0 {
                    ROW
                } else {
                    2 * ROW
                };
                start = start.wrapping_add(step);
                hl = start;
            }
            ch::LINE => {
                start = coord(1, 16);
                hl = start;
            }
            ch::NULL => {
                let after = gb
                    .data
                    .text
                    .index("_TextIDErrorText")
                    .map_or(After::Stop, |i| After::Jump(far_then_end(i)));
                return Ok(Placed { bc: hl, after });
            }
            ch::SCROLL => {
                cont_text_no_pause(gb).await;
                hl = coord(1, 16);
            }
            ch::UNDERSCORE_CONT => {
                cont_text(gb).await?;
                hl = coord(1, 16);
            }
            ch::PARA => {
                poke(gb, coord(18, 16), ch::DOWN_ARROW);
                delay3(gb).await;
                manual_text_scroll(gb).await?;
                clear_screen_area(gb, coord(1, 13), 4, 18);
                delay_frames(gb, 20).await;
                hl = coord(1, 14);
            }
            ch::PAGE => {
                poke(gb, coord(18, 16), ch::DOWN_ARROW);
                delay3(gb).await;
                manual_text_scroll(gb).await?;
                clear_screen_area(gb, coord(1, 10), 7, 18);
                delay_frames(gb, 20).await;
                start = coord(1, 11);
                hl = start;
            }
            ch::PLAYER
            | ch::RIVAL
            | ch::POKE
            | ch::PC
            | ch::ROCKET
            | ch::TM
            | ch::TRAINER
            | ch::SIX_DOTS
            | ch::PKMN => {
                let name = match a {
                    ch::PLAYER => Src::Ram(0xD158), // wPlayerName
                    ch::RIVAL => Src::Ram(0xD34A),  // wRivalName
                    ch::POKE => fixed(gb, "POKé@"),
                    ch::PC => fixed(gb, "PC@"),
                    ch::ROCKET => fixed(gb, "ROCKET@"),
                    ch::TM => fixed(gb, "TM@"),
                    ch::TRAINER => fixed(gb, "TRAINER@"),
                    ch::SIX_DOTS => fixed(gb, "……@"),
                    _ => fixed(gb, "<PK><MN>@"),
                };
                hl = Box::pin(place_string(gb, name, hl)).await?.bc;
            }
            ch::CONT => {
                let text = gb.data.text.index("_ContCharText");
                if let Some(index) = text {
                    hl = Box::pin(text_command_processor(gb, Src::Text(index, 0), hl)).await?;
                }
            }
            ch::DEXEND => {
                poke(gb, hl, ch::DOT);
                return Ok(Placed {
                    bc: hl,
                    after: After::At(de),
                });
            }
            ch::PROMPT => {
                if gb.wram.link_state != LINK_STATE_BATTLING {
                    poke(gb, coord(18, 16), ch::DOWN_ARROW);
                }
                delay3(gb).await;
                manual_text_scroll(gb).await?;
                poke(gb, coord(18, 16), ch::SPACE);
                return Ok(Placed {
                    bc: hl,
                    after: After::Stop,
                });
            }
            ch::DONE => {
                return Ok(Placed {
                    bc: hl,
                    after: After::Stop,
                });
            }
            ch::TARGET | ch::USER => {
                // PlaceMoveTargetsName / PlaceMoveUsersName: Pokémon gracza albo „Enemy ” + przeciwnik.
                let turn = gb.r8(crate::ram::H_WHOSE_TURN);
                let side = if a == ch::TARGET { turn ^ 1 } else { turn };
                if side == 0 {
                    hl = Box::pin(place_string(gb, Src::Ram(crate::ram::W_BATTLE_MON_NICK), hl))
                        .await?
                        .bc;
                } else {
                    let enemy = fixed(gb, "Enemy @");
                    hl = Box::pin(place_string(gb, enemy, hl)).await?.bc;
                    hl = Box::pin(place_string(gb, Src::Ram(crate::ram::W_ENEMY_MON_NICK), hl))
                        .await?
                        .bc;
                }
            }
            _ => {
                poke(gb, hl, a);
                hl = hl.wrapping_add(1);
                print_letter_delay(gb).await?;
            }
        }
        de = de.add(1); // NextChar
    }
}

/// `text_far` + `text_end` do tekstu `index` (np. zamiast `TextIDErrorText`).
fn far_then_end(index: u16) -> Src {
    let [lo, hi] = index.to_le_bytes();
    Src::Bytes(Rc::from(vec![0x17, lo, hi, 0x00, 0x50]), 0)
}

/// `_ContText`: ▼, `ProtectedDelay3`, `ManualTextScroll`, spacja, potem `_ContTextNoPause`.
async fn cont_text(gb: &mut Gb) -> GameResult {
    poke(gb, coord(18, 16), ch::DOWN_ARROW);
    delay3(gb).await;
    manual_text_scroll(gb).await?;
    poke(gb, coord(18, 16), ch::SPACE);
    cont_text_no_pause(gb).await;
    Ok(())
}

/// `_ContTextNoPause`: dwa `ScrollTextUpOneLine`.
async fn cont_text_no_pause(gb: &mut Gb) {
    scroll_text_up_one_line(gb).await;
    scroll_text_up_one_line(gb).await;
}

/// Przesuwa dwa wiersze tekstu w ramce o jeden w górę i czyści dolny wiersz; 5 klatek.
///
/// # Źródło asm
/// `home/text.asm` → `ScrollTextUpOneLine` (`.copyText`, `.clearText`, `.WaitFrame`).
///
/// # Uproszczenia
/// Brak.
pub async fn scroll_text_up_one_line(gb: &mut Gb) {
    let (from, to) = (coord(0, 14), coord(0, 13));
    for i in 0..3 * ROW {
        let byte = peek(gb, from.wrapping_add(i));
        poke(gb, to.wrapping_add(i), byte);
    }
    for i in 0..ROW - 2 {
        poke(gb, coord(1, 16).wrapping_add(i), ch::SPACE);
    }
    delay_frames(gb, 5).await;
}

/// Wykonuje polecenia tekstu od `hl`, pisząc pod `bc`; zwraca końcowe `bc`.
///
/// # Źródło asm
/// `home/text.asm` → `TextCommandProcessor`, `NextTextCommand`, `TextCommand_START`, `_RAM`, `_BCD`, `_MOVE`, `_BOX`,
/// `_LOW`, `_PROMPT_BUTTON`, `_SCROLL`, `_START_ASM`, `_PAUSE`, `_SOUND`, `_DOTS`, `_WAIT_BUTTON`, `_FAR`.
///
/// # Zgodność ze sprzętem
/// `wLetterPrintingDelayFlags` = (stare | `BIT_TEXT_DELAY`) xor `hClearLetterPrintingDelayFlags`, przywracane
/// przy `TX_END`; `wTextDest` = `bc` na wejściu.
///
/// # Uproszczenia
/// - Dźwięki (`TX_SOUND_*`) bez dźwięku i bez czekania na koniec (`WaitForSoundToFinish`) — etap dźwięku; krzyk
///   `TX_SOUND_CRY_NIDORINA` czeka tyle klatek, ile krzyk na sprzęcie (D49), pozostałe krzyki — etap dźwięku.
/// - `TX_START_ASM`: kod asm wykonuje procedura Rust przypisana do nazwy tekstu ([`crate::engine::text_asm`]).
///
/// # Errors
/// Soft reset z `Joypad`.
#[allow(clippy::too_many_lines)] // jedna tablica `TextCommandJumpTable`
pub async fn text_command_processor(gb: &mut Gb, src: Src, bc: u16) -> GameResult<u16> {
    let saved = gb.wram.letter_printing_delay_flags;
    gb.wram.letter_printing_delay_flags =
        (saved | (1 << BIT_TEXT_DELAY)) ^ gb.hram.clear_letter_printing_delay_flags;
    gb.wram.text_dest = bc;
    let mut bc = bc;
    let mut hl = src;
    loop {
        let command = hl.byte(gb);
        let args = hl.add(1);
        match command {
            0x50 => break,
            0x17 => {
                let index = args.word(gb);
                hl = args.add(3);
                bc = Box::pin(text_command_processor(gb, Src::Text(index, 0), bc)).await?;
            }
            0x00 => {
                let placed = Box::pin(place_string(gb, args, bc)).await?;
                bc = placed.bc;
                hl = match placed.after {
                    After::At(de) => de.add(1),
                    After::Stop => break,
                    After::Jump(next) => next,
                };
            }
            0x01 => {
                let address = args.word(gb);
                hl = args.add(2);
                bc = Box::pin(place_string(gb, Src::Ram(address), bc)).await?.bc;
            }
            0x02 => {
                // `TX_BCD` (`text_bcd`): `PrintBCDNumber` (ETAP R12: pieniądze z Pay Day).
                let address = args.word(gb);
                let flags = args.add(2).byte(gb);
                bc = Box::pin(crate::home::print_bcd::print_bcd_number(gb, address, bc, flags)).await?;
                hl = args.add(3);
            }
            0x03 => {
                bc = args.word(gb);
                gb.wram.text_dest = bc;
                hl = args.add(2);
            }
            0x04 => {
                let corner = args.word(gb);
                let (b, c) = (args.add(2).byte(gb), args.add(3).byte(gb));
                text_box_border(gb, corner, b, c);
                hl = args.add(4);
            }
            0x05 => {
                bc = coord(1, 16);
                hl = args;
            }
            0x06 => {
                if gb.wram.link_state != LINK_STATE_BATTLING {
                    poke(gb, coord(18, 16), ch::DOWN_ARROW);
                }
                manual_text_scroll(gb).await?;
                if gb.wram.link_state != LINK_STATE_BATTLING {
                    poke(gb, coord(18, 16), ch::SPACE);
                }
                hl = args;
            }
            0x07 => {
                poke(gb, coord(18, 16), ch::SPACE);
                cont_text_no_pause(gb).await;
                bc = coord(1, 16);
                hl = args;
            }
            0x08 => {
                let Src::Text(index, _) = hl else { break };
                if !crate::engine::text_asm::run(gb, index).await? {
                    log_unsupported(gb, index, "text_asm");
                }
                break; // `jp TextScriptEnd` → `TextScriptEndingText` (`TX_END`)
            }
            0x09 => {
                // `TX_NUM` (`text_decimal`): liczba big-endian z RAM-u, `PrintNumber` z `LEFT_ALIGN` (ETAP R9b1).
                let address = args.word(gb);
                let spec = args.add(2).byte(gb);
                let bytes = u16::from(spec >> 4).clamp(1, 3);
                let digits = spec & 0x0F;
                let value = (0..bytes).fold(0_u32, |v, i| v << 8 | u32::from(gb.r8(address.wrapping_add(i))));
                bc = crate::home::print_num::print_number(
                    gb,
                    bc,
                    value,
                    digits,
                    crate::home::print_num::LEFT_ALIGN,
                );
                hl = args.add(3);
            }
            0x0A => {
                joypad(gb).await?;
                if gb.hram.joy_held & (PAD_A | PAD_B) == 0 {
                    delay_frames(gb, 30).await;
                }
                hl = args;
            }
            0x0C => {
                let count = args.byte(gb);
                for _ in 0..count.max(1) {
                    poke(gb, bc, ch::ELLIPSIS);
                    bc = bc.wrapping_add(1);
                    joypad(gb).await?;
                    if gb.hram.joy_held & (PAD_A | PAD_B) == 0 {
                        delay_frames(gb, 10).await;
                    }
                }
                hl = args.add(1);
            }
            0x0D => {
                manual_text_scroll(gb).await?;
                hl = args;
            }
            0x14 => {
                // `TX_SOUND_CRY_NIDORINA` (przemowa Oaka): `PlayCry` czeka na koniec krzyku.
                let species = gb.data.oak_speech.nidorina;
                play_cry(gb, species).await;
                hl = args;
            }
            0x11 => {
                // `TX_SOUND_GET_KEY_ITEM`: `PlaySound` + `WaitForSoundToFinish` (pętla bez `DelayFrame`).
                for _ in 0..SOUND_GET_KEY_ITEM_FRAMES {
                    crate::home::vblank::vblank_interrupt(gb).await;
                }
                hl = args;
            }
            0x0B => {
                // `TX_SOUND_GET_ITEM_1` (= `TX_SOUND_LEVEL_UP`): `PlaySound` + `WaitForSoundToFinish`; przy silniku
                // dźwięku walki gra `SFX_LEVEL_UP` (ETAP R16: awans i nauka ruchu w walce).
                // Poza walką (ETAP R23: Rare Candy, nauka ruchu) czas w testach z wyroczni `# pc` — perkusja muzyki
                // wydłuża czekanie (D86).
                if gb.r8(crate::ram::W_IS_IN_BATTLE) != 0 {
                    play_sound(gb, Sfx::LevelUp);
                    wait_for_sound_to_finish(gb).await;
                } else {
                    play_sound(gb, Sfx::GetItem1);
                    crate::home::audio::wait_for_sound_to_finish_oracle(gb).await;
                }
                hl = args;
            }
            0x10 => {
                // `TX_SOUND_GET_ITEM_2`: `PlaySound` + `WaitForSoundToFinish` (ETAP R16).
                play_sound(gb, Sfx::GetItem2);
                wait_for_sound_to_finish(gb).await;
                hl = args;
            }
            0x12 | 0x13 => {
                // `TX_SOUND_CAUGHT_MON`, `TX_SOUND_DEX_PAGE_ADDED`: `PlaySound` + `WaitForSoundToFinish` (ETAP R21).
                let sfx = if command == 0x12 {
                    Sfx::CaughtMon
                } else {
                    Sfx::DexPageAdded
                };
                play_sound(gb, sfx);
                wait_for_sound_to_finish(gb).await;
                hl = args;
            }
            0x0E | 0x0F | 0x15 | 0x16 => hl = args, // dźwięk bez dźwięku
            _ => {
                if let Src::Text(index, _) = hl {
                    log_unsupported(gb, index, &format!("polecenie ${command:02X}"));
                }
                break;
            }
        }
    }
    gb.wram.letter_printing_delay_flags = saved;
    Ok(bc)
}

/// Zapisuje do konsoli hosta informację o niewspieranym poleceniu (bez przerywania gry).
fn log_unsupported(gb: &Gb, index: u16, what: &str) {
    let name = gb
        .data
        .text
        .names
        .get(usize::from(index))
        .map_or("?", String::as_str);
    gb.port.log(&format!("[TEKST] {name}: {what} — kolejny etap"));
}

/// Przerwania `VBlank` w czekaniu na koniec `SFX_GET_KEY_ITEM` (`WaitForSoundToFinish`), z golden trace'u `starter`
/// (ETAP R8b, jak tabela krzyków D49).
const SOUND_GET_KEY_ITEM_FRAMES: u8 = 121;

/// Rysuje standardową ramkę dialogu i wypisuje tekst `src` od (1, 14).
///
/// # Źródło asm
/// `home/window.asm` → `PrintText` (`wTextBoxID = MESSAGE_BOX`, `DisplayTextBoxID`, `UpdateSprites`, `Delay3`),
/// `PrintText_NoCreatingTextBox`; `engine/menus/text_box.asm` → `DisplayTextBoxID_` dla `MESSAGE_BOX`
/// (`TextBoxCoordTable`: (0, 12)–(19, 17) → `TextBoxBorder` 18×4).
///
/// # Uproszczenia
/// Brak.
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn print_text(gb: &mut Gb, src: Src) -> GameResult {
    print_text_bc(gb, src).await?;
    Ok(())
}

/// [`print_text`] zwracające kursor BC po tekście (dla tekstów, które po `text_asm` wracają do
/// `NextTextCommand` z nowym HL — ETAP R16: `OneTwoAndText` → `PoofText`).
///
/// # Źródło asm
/// Jak [`print_text`].
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn print_text_bc(gb: &mut Gb, src: Src) -> GameResult<u16> {
    gb.wram.text_box_id = 1; // MESSAGE_BOX
    // ETAP R19: VBlank bywa też w `GetTextBoxIDCoords` przed ramką (menu drużyny; wyrocznia `# pc`, w grze bez).
    crate::home::update_sprites::work_vblank_at(gb, "GetTextBoxIDCoords", false).await;
    // ETAP R38: także w `GetAddressOfScreenCoords` (menu PC Billa, „What?”).
    crate::home::update_sprites::work_vblank_at(gb, "GetAddressOfScreenCoords", false).await;
    // ETAP R16: VBlank bywa w rysowaniu ramki (wyrocznia `# pc` `TextBoxBorder…`; w grze bez).
    text_box_border_oracle(gb, coord(0, 12), 4, 18).await;
    crate::home::update_sprites::update_sprites_split(gb).await;
    delay3(gb).await;
    text_command_processor(gb, src, coord(1, 14)).await
}

/// Wypisuje tekst od (1, 14) bez rysowania ramki.
///
/// # Źródło asm
/// `home/window.asm` → `PrintText_NoCreatingTextBox` (`bccoord 1, 14` / `jp TextCommandProcessor`).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn print_text_no_creating_text_box(gb: &mut Gb, src: Src) -> GameResult {
    text_command_processor(gb, src, coord(1, 14)).await?;
    Ok(())
}

/// Przełącza migającą ▼ pod `hl` według liczników `hDownArrowBlinkCount1/2`.
///
/// # Źródło asm
/// `home/window.asm` → `HandleDownArrowBlinkTiming` (`.downArrowOn`, `.downArrowOff`).
///
/// # Uproszczenia
/// Brak (tempo wywołań — patrz [`LOOP_ITERATIONS_PER_FRAME`]).
pub fn handle_down_arrow_blink_timing(gb: &mut Gb, hl: u16) {
    if peek(gb, hl) == ch::DOWN_ARROW {
        let c1 = gb.hram.down_arrow_blink_count1();
        *c1 = c1.wrapping_sub(1);
        if *c1 != 0 {
            return;
        }
        let c2 = gb.hram.down_arrow_blink_count2();
        *c2 = c2.wrapping_sub(1);
        if *c2 != 0 {
            return;
        }
        poke(gb, hl, ch::SPACE);
        *gb.hram.down_arrow_blink_count1() = 0xFF;
        *gb.hram.down_arrow_blink_count2() = 0x06;
    } else {
        let c1 = gb.hram.down_arrow_blink_count1();
        if *c1 == 0 {
            return;
        }
        *c1 = c1.wrapping_sub(1);
        if *c1 != 0 {
            return;
        }
        *c1 = c1.wrapping_sub(1);
        let c2 = gb.hram.down_arrow_blink_count2();
        *c2 = c2.wrapping_sub(1);
        if *c2 != 0 {
            return;
        }
        *c2 = 0x06;
        poke(gb, hl, ch::DOWN_ARROW);
    }
}

/// Pozostałe obroty pętli oczekiwania w bieżącej klatce (po pierwszym): [`handle_down_arrow_blink_timing`] dla `hl`
/// `default − 1` razy, a w testach z kolumnami `hDownArrowBlinkCount1/2` (ETAP R23) — tyle, by liczniki migania
/// w przerwaniu `VBlank` zgadzały się z emulatorem (najwyżej 400; bez dopasowania `default − 1`).
///
/// # Zgodność ze sprzętem
/// Pętle `HandleMenuInput_.loop2` i `WaitForTextScrollButtonPress.loop` nie mają `DelayFrame`: liczba obrotów
/// w klatce zależy od długości przerwania `VBlank` (muzyka, sprite'y), której port nie liczy w cyklach — na liście torby poza
/// walką waha się wokół 69.
pub fn blink_loop_rest(gb: &mut Gb, hl: u16, default: u8) {
    let want = (
        crate::home::update_sprites::expected_column(gb, "hDownArrowBlinkCount1"),
        crate::home::update_sprites::expected_column(gb, "hDownArrowBlinkCount2"),
    );
    let count = match want {
        (Some(c1), Some(c2)) => {
            let mut state = (
                *gb.hram.down_arrow_blink_count1(),
                *gb.hram.down_arrow_blink_count2(),
                peek(gb, hl) == ch::DOWN_ARROW,
            );
            (0..=400_u16).find(|_| {
                let hit = u32::from(state.0) == c1 && u32::from(state.1) == c2;
                state = blink_step(state);
                hit
            })
        }
        _ => None,
    };
    let count = count.unwrap_or_else(|| u16::from(default.saturating_sub(1)));
    for _ in 0..count {
        handle_down_arrow_blink_timing(gb, hl);
    }
}

/// Jeden obrót [`handle_down_arrow_blink_timing`] na stanie (licznik 1, licznik 2, ▼ widoczna).
const fn blink_step((c1, c2, arrow): (u8, u8, bool)) -> (u8, u8, bool) {
    if arrow {
        let c1 = c1.wrapping_sub(1);
        if c1 != 0 {
            return (c1, c2, true);
        }
        let c2 = c2.wrapping_sub(1);
        if c2 != 0 {
            return (c1, c2, true);
        }
        (0xFF, 0x06, false)
    } else {
        if c1 == 0 {
            return (c1, c2, false);
        }
        let c1 = c1.wrapping_sub(1);
        if c1 != 0 {
            return (c1, c2, false);
        }
        let c1 = c1.wrapping_sub(1);
        let c2 = c2.wrapping_sub(1);
        if c2 != 0 {
            return (c1, c2, false);
        }
        (c1, 0x06, true)
    }
}

/// Czeka na A lub B, migając ▼ w (18, 16).
///
/// # Źródło asm
/// `home/joypad2.asm` → `WaitForTextScrollButtonPress` (liczniki migania zapisane i przywrócone, `.loop`:
/// `HandleDownArrowBlinkTiming`, `JoypadLowSensitivity`, `CableClub_Run`).
///
/// # Zgodność ze sprzętem
/// Pętla bez `DelayFrame`: w każdej klatce pierwszy obrót widzi nowe przyciski, pozostałe (do
/// [`LOOP_ITERATIONS_PER_FRAME`]) tylko odliczają miganie. Przy `wTownMapSpriteBlinkingEnabled` (mapa regionu,
/// ETAP R28) obrót zaczyna `TownMapSpriteBlinkingAnimation` z `DelayFrame` — jeden obrót na klatkę.
///
/// # Uproszczenia
/// `CableClub_Run` (kabel) — poza zakresem.
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn wait_for_text_scroll_button_press(gb: &mut Gb) -> GameResult {
    let saved = (
        *gb.hram.down_arrow_blink_count1(),
        *gb.hram.down_arrow_blink_count2(),
    );
    *gb.hram.down_arrow_blink_count1() = 0;
    *gb.hram.down_arrow_blink_count2() = 6;
    // PORSCHE #27 (D82): w walce znacznik dla przyspieszacza hosta, który po pauzie naciska A — pamięci nie zmienia.
    let poprzedni = (gb.wram.is_in_battle != 0)
        .then(|| gb.port.zacznij_odcinek(crate::port::Odcinek::CzekanieNaPrzycisk));
    let town_map = crate::engine::items::town_map::W_TOWN_MAP_SPRITE_BLINKING_ENABLED;
    // ETAP R28: przy migającej mapie regionu każdy obrót kończy `DelayFrame` z `TownMapSpriteBlinkingAnimation`.
    while gb.r8(town_map) != 0 {
        crate::engine::items::town_map::town_map_sprite_blinking_animation(gb).await;
        handle_down_arrow_blink_timing(gb, coord(18, 16));
        joypad_low_sensitivity(gb).await?;
        if gb.hram.joy5 & (PAD_A | PAD_B) != 0 {
            *gb.hram.down_arrow_blink_count2() = saved.1;
            *gb.hram.down_arrow_blink_count1() = saved.0;
            if let Some(poprzedni) = poprzedni {
                gb.port.zakoncz_odcinek(poprzedni);
            }
            return Ok(());
        }
    }
    loop {
        handle_down_arrow_blink_timing(gb, coord(18, 16));
        joypad_low_sensitivity(gb).await?;
        if gb.hram.joy5 & (PAD_A | PAD_B) != 0 {
            break;
        }
        let per_frame = loop_iterations_per_frame(gb);
        blink_loop_rest(gb, coord(18, 16), per_frame);
        joypad_low_sensitivity(gb).await?; // kolejne obroty w tej samej klatce
        delay_frame(gb).await;
    }
    if let Some(poprzedni) = poprzedni {
        gb.port.zakoncz_odcinek(poprzedni);
    }
    *gb.hram.down_arrow_blink_count2() = saved.1;
    *gb.hram.down_arrow_blink_count1() = saved.0;
    Ok(())
}

/// Czeka na A lub B (poza walką przez kabel: 65 klatek).
///
/// # Źródło asm
/// `home/joypad2.asm` → `ManualTextScroll` (`WaitForTextScrollButtonPress`, `SFX_PRESS_AB`).
///
/// # Uproszczenia
/// Dźwięk tylko jako czas ([`crate::home::audio`]).
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn manual_text_scroll(gb: &mut Gb) -> GameResult {
    if gb.wram.link_state == LINK_STATE_BATTLING {
        delay_frames(gb, 65).await;
        return Ok(());
    }
    wait_for_text_scroll_button_press(gb).await?;
    crate::home::audio::play_sound(gb, crate::home::audio::Sfx::PressAb);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec::{Step, Task};
    use crate::mem::tests::test_gb;

    /// Wyrocznia migania (ETAP R23) liczy na kopii stanu dokładnie tak, jak `HandleDownArrowBlinkTiming` w pamięci.
    #[test]
    fn krok_migania_jak_handle_down_arrow_blink_timing() {
        let mut gb = test_gb();
        let hl = coord(18, 11);
        poke(&mut gb, hl, ch::DOWN_ARROW);
        *gb.hram.down_arrow_blink_count1() = 0;
        *gb.hram.down_arrow_blink_count2() = 6;
        let mut state = (0_u8, 6_u8, true);
        let mut toggles = 0;
        for _ in 0..10_000 {
            handle_down_arrow_blink_timing(&mut gb, hl);
            let next = blink_step(state);
            toggles += usize::from(next.2 != state.2);
            state = next;
            let memory = (
                *gb.hram.down_arrow_blink_count1(),
                *gb.hram.down_arrow_blink_count2(),
                peek(&gb, hl) == ch::DOWN_ARROW,
            );
            assert_eq!(memory, state);
        }
        assert!(toggles >= 6);
    }

    /// Bez kolumn trace'u pętla wykonuje `default − 1` obrotów (pierwszy jest przed odczytem przycisków).
    #[test]
    fn reszta_obrotow_bez_wyroczni() {
        let mut gb = test_gb();
        let hl = coord(18, 11);
        poke(&mut gb, hl, ch::DOWN_ARROW);
        *gb.hram.down_arrow_blink_count1() = 0;
        *gb.hram.down_arrow_blink_count2() = 6;
        blink_loop_rest(&mut gb, hl, 69);
        assert_eq!(*gb.hram.down_arrow_blink_count1(), 0_u8.wrapping_sub(68));
        assert_eq!(*gb.hram.down_arrow_blink_count2(), 6);
    }

    #[test]
    fn ramka_jak_textboxborder() {
        let mut gb = test_gb();
        text_box_border(&mut gb, coord(0, 12), 4, 18);
        assert_eq!(gb.wram.tile(0, 12), Some(ch::BOX_TOP_LEFT));
        assert_eq!(gb.wram.tile(19, 12), Some(ch::BOX_TOP_RIGHT));
        assert_eq!(gb.wram.tile(0, 13), Some(ch::BOX_VERTICAL));
        assert_eq!(gb.wram.tile(5, 14), Some(ch::SPACE));
        assert_eq!(gb.wram.tile(19, 17), Some(ch::BOX_BOTTOM_RIGHT));
        assert_eq!(gb.wram.tile(7, 17), Some(ch::BOX_HORIZONTAL));
    }

    #[test]
    fn opoznienie_litery_trwa_tyle_klatek_ile_text_speed() {
        let mut gb = test_gb();
        gb.wram.letter_printing_delay_flags = 1 << BIT_FAST_TEXT_DELAY | 1 << BIT_TEXT_DELAY;
        gb.wram.options = 3;
        let mut frames = 0;
        {
            let mut task = Task::new(async {
                print_letter_delay(&mut gb).await?;
                Ok(())
            });
            while task.step() == Step::Running {
                frames += 1;
            }
        }
        assert_eq!(frames, 3);
        gb.port.set_porsche(crate::port::Porsche {
            szybki_tekst: true,
            ..crate::port::Porsche::PAIN
        });
        let mut task = Task::new(async { print_letter_delay(&mut gb).await });
        assert!(matches!(task.step(), Step::Finished(Ok(()))));
    }

    #[test]
    fn miganie_strzalki_przelacza_po_licznikach() {
        let mut gb = test_gb();
        poke(&mut gb, coord(18, 16), ch::DOWN_ARROW);
        *gb.hram.down_arrow_blink_count1() = 0;
        *gb.hram.down_arrow_blink_count2() = 6;
        // włączona: 256 × 6 obrotów do zgaszenia (licznik 2 maleje przy każdym zejściu licznika 1 do zera)
        let mut n = 0;
        while gb.wram.tile(18, 16) == Some(ch::DOWN_ARROW) {
            handle_down_arrow_blink_timing(&mut gb, coord(18, 16));
            n += 1;
        }
        assert_eq!(n, 256 * 6);
    }
}
