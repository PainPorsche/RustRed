//! Format golden trace'ów: skrypt wejść (`.wej`) i trace z emulatora (`.csv`).
//!
//! Golden trace to zapis zmiennych RAM klatka po klatce z prawdziwego ROM-u uruchomionego w emulatorze
//! (narzędzie `rustred-golden`, poza binarką aplikacji). Test portu podaje te same wejścia i porównuje kolumny.
//! Do repozytorium trafiają tylko skrypty wejść i CSV z liczbami — nigdy ROM ani zrzuty ekranu.
//!
//! Ten moduł nie czyta plików: dostaje tekst i zwraca błąd (z numerem linii) zamiast paniki. Limity chronią
//! przed zbyt dużymi danymi (CWE-400, CWE-770).
//!
//! # Skrypt wejść
//! ```text
//! # komentarz
//! A 2, - 18 x 40          przyciski i liczba klatek; segmenty po przecinku; „x N” powtarza całą linię
//! DOWN+B 16               kilka przycisków naraz
//! poke wGrassRate 0       zapis do RAM w emulatorze (przed `start`); po `start walka` (ETAP R24) — zapis
//!                         w emulatorze i w porcie na początku klatki (w VBlank, przy odczycie przycisków)
//! zdarzenie EVENT_X       ustawienie flagi zdarzenia w emulatorze (tylko przed `start`)
//! start                   początek nagrania: emulator czeka na `OverworldLoop` bez ruchu gracza
//! start wlaczenie         nagranie od włączenia konsoli (od `Init`, bez stanu startowego); musi być pierwszym
//!                         poleceniem — po nim tylko przyciski
//! start walka             jak `start`, ale z kolumnami VRAM i walki; stan startowy obejmuje wszystkie kolumny
//!                         i bloki pamięci (`# pamiec`), w tym całą VRAM (ETAP R9a)
//! start pelny              jak `start walka`, a stan startowy to cała WRAM i HRAM; kolumna `#sGameData` — skrót
//!                         danych gry w SRAM (ETAP R29: zapis, CONTINUE po soft resecie)
//! ```
//! Przyciski: `A`, `B`, `SELECT`, `START`, `RIGHT`, `LEFT`, `UP`, `DOWN`; `-` = nic.

use std::fmt::Write as _;

use crate::hw::{PAD_A, PAD_B, PAD_DOWN, PAD_LEFT, PAD_RIGHT, PAD_SELECT, PAD_START, PAD_UP};

/// Największa liczba linii skryptu albo trace'u.
pub const MAX_LINES: usize = 200_000;
/// Największa łączna liczba klatek w skrypcie.
pub const MAX_FRAMES: u64 = 1_000_000;
/// Największa liczba kolumn trace'u.
pub const MAX_COLUMNS: usize = 400;
/// Największa długość linii w bajtach.
pub const MAX_LINE_LEN: usize = 65_536;
/// Największa łączna liczba bajtów pamięci startowej (`# pamiec`).
pub const MAX_START_MEMORY: usize = 65_536;

/// Błąd formatu z numerem linii (od 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatError {
    /// Numer linii (0 = cały plik).
    pub line: usize,
    /// Opis po polsku.
    pub message: String,
}

impl std::fmt::Display for FormatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Treść pochodzi z pliku — znaki sterujące zamieniamy, żeby nie trafiły do terminala (CWE-150).
        let clean: String = self
            .message
            .chars()
            .map(|c| if c.is_control() { '?' } else { c })
            .collect();
        write!(f, "linia {}: {clean}", self.line)
    }
}

impl std::error::Error for FormatError {}

/// Skrót do budowania błędu.
fn err<T>(line: usize, message: impl Into<String>) -> Result<T, FormatError> {
    Err(FormatError {
        line,
        message: message.into(),
    })
}

/// Jedno polecenie skryptu wejść.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Przyciski (bity `PAD_*`) trzymane przez `count` klatek.
    Frames {
        /// Bity przycisków.
        buttons: u8,
        /// Liczba klatek.
        count: u32,
    },
    /// Zapis bajtu do RAM emulatora (`etykieta` albo `etykieta+przesunięcie`).
    Poke {
        /// Etykieta z `pokered.sym` z opcjonalnym przesunięciem.
        target: String,
        /// Wartość.
        value: u8,
    },
    /// Ustawienie flagi zdarzenia (`SetEvent`) w emulatorze.
    SetEvent(String),
    /// Początek nagrania.
    Start,
    /// Początek nagrania od włączenia konsoli (`start wlaczenie`): emulator czeka na `Init`, port startuje od
    /// `Init` na wyzerowanej pamięci (ETAP R7a).
    StartPowerOn,
    /// Początek nagrania walki (`start walka`, ETAP R9a): jak [`Command::Start`], z kolumnami VRAM i walki oraz
    /// pełniejszym stanem startowym.
    StartBattle,
    /// Początek nagrania z pełnym stanem (`start pelny`, ETAP R29): jak [`Command::StartBattle`], a stan startowy
    /// obejmuje całą WRAM ($C000–$DFFF) i HRAM; kolumna SRAM `#sGameData`.
    StartFull,
}

/// Skrypt wejść: polecenia przed `start` (przygotowanie, tylko emulator) i wejścia nagrywane.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Script {
    /// Wszystkie polecenia w kolejności.
    pub commands: Vec<Command>,
}

/// Zamienia nazwę przycisku na bit `PAD_*`.
fn button(name: &str) -> Option<u8> {
    Some(match name {
        "A" => PAD_A,
        "B" => PAD_B,
        "SELECT" => PAD_SELECT,
        "START" => PAD_START,
        "RIGHT" => PAD_RIGHT,
        "LEFT" => PAD_LEFT,
        "UP" => PAD_UP,
        "DOWN" => PAD_DOWN,
        _ => return None,
    })
}

/// Nazwa przycisków w zapisie skryptu (np. `A+UP`); `-` dla pustego stanu.
#[must_use]
pub fn buttons_name(buttons: u8) -> String {
    let names = [
        (PAD_A, "A"),
        (PAD_B, "B"),
        (PAD_SELECT, "SELECT"),
        (PAD_START, "START"),
        (PAD_RIGHT, "RIGHT"),
        (PAD_LEFT, "LEFT"),
        (PAD_UP, "UP"),
        (PAD_DOWN, "DOWN"),
    ];
    let parts: Vec<&str> = names
        .iter()
        .filter(|(bit, _)| buttons & bit != 0)
        .map(|(_, n)| *n)
        .collect();
    if parts.is_empty() {
        "-".to_owned()
    } else {
        parts.join("+")
    }
}

/// Czy napis jest bezpieczną etykietą (litery, cyfry, `_`, opcjonalnie `+liczba`).
fn is_label(text: &str) -> bool {
    let (name, offset) = text.split_once('+').unwrap_or((text, "0"));
    !name.is_empty()
        && name.len() <= 64
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && offset.len() <= 4
        && offset.parse::<u16>().is_ok()
}

/// Liczba dziesiętna albo `$hex`.
fn parse_number(text: &str) -> Option<u32> {
    match text.strip_prefix('$') {
        Some(hex) => u32::from_str_radix(hex, 16).ok(),
        None => text.parse().ok(),
    }
}

impl Script {
    /// Parsuje skrypt wejść.
    ///
    /// # Errors
    /// Nieznane polecenie albo przycisk, zła liczba, `poke`/`zdarzenie` po `start`, drugi `start`, brak `start`,
    /// przekroczone limity ([`MAX_LINES`], [`MAX_FRAMES`], [`MAX_LINE_LEN`]).
    pub fn parse(text: &str) -> Result<Self, FormatError> {
        let mut commands = Vec::new();
        let mut started = false;
        let mut total: u64 = 0;
        for (index, raw) in text.lines().enumerate() {
            let line_no = index.saturating_add(1);
            if index >= MAX_LINES {
                return err(line_no, "za dużo linii");
            }
            if raw.len() > MAX_LINE_LEN {
                return err(line_no, "za długa linia");
            }
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let words: Vec<&str> = line.split_whitespace().collect();
            match words.as_slice() {
                ["start"] => {
                    if started {
                        return err(line_no, "drugi `start`");
                    }
                    started = true;
                    commands.push(Command::Start);
                }
                ["start", "walka"] => {
                    if started {
                        return err(line_no, "drugi `start`");
                    }
                    started = true;
                    commands.push(Command::StartBattle);
                }
                ["start", "pelny"] => {
                    if started {
                        return err(line_no, "drugi `start`");
                    }
                    started = true;
                    commands.push(Command::StartFull);
                }
                ["start", "wlaczenie"] => {
                    if started || !commands.is_empty() {
                        return err(line_no, "`start wlaczenie` musi być pierwszym poleceniem");
                    }
                    started = true;
                    commands.push(Command::StartPowerOn);
                }
                ["poke", target, value] => {
                    if started
                        && !commands.contains(&Command::StartBattle)
                        && !commands.contains(&Command::StartFull)
                    {
                        return err(
                            line_no,
                            "`poke` po `start` tylko w nagraniu `start walka` albo `start pelny`",
                        );
                    }
                    if !is_label(target) {
                        return err(line_no, format!("zła etykieta: {target}"));
                    }
                    let Some(value) = parse_number(value).and_then(|v| u8::try_from(v).ok()) else {
                        return err(line_no, format!("zła wartość bajtu: {value}"));
                    };
                    commands.push(Command::Poke {
                        target: (*target).to_owned(),
                        value,
                    });
                }
                ["zdarzenie", name] => {
                    if started {
                        return err(line_no, "`zdarzenie` tylko przed `start`");
                    }
                    if !is_label(name) || name.contains('+') {
                        return err(line_no, format!("zła nazwa zdarzenia: {name}"));
                    }
                    commands.push(Command::SetEvent((*name).to_owned()));
                }
                _ => {
                    let added = Self::parse_frames(line, line_no, &mut commands)?;
                    total = total.saturating_add(added);
                    if total > MAX_FRAMES {
                        return err(line_no, "za dużo klatek");
                    }
                }
            }
        }
        if !started {
            return err(0, "brak `start`");
        }
        Ok(Self { commands })
    }

    /// Parsuje linię z segmentami `przyciski klatki` i opcjonalnym `x N`; zwraca liczbę dodanych klatek.
    fn parse_frames(line: &str, line_no: usize, out: &mut Vec<Command>) -> Result<u64, FormatError> {
        let (body, repeat) = match line.rsplit_once(" x ") {
            Some((body, n)) => match n.trim().parse::<u32>() {
                Ok(n) if (1..=100_000).contains(&n) => (body, n),
                _ => return err(line_no, format!("złe powtórzenie: {n}")),
            },
            None => (line, 1),
        };
        let mut segments = Vec::new();
        for segment in body.split(',') {
            let words: Vec<&str> = segment.split_whitespace().collect();
            let [names, count] = words.as_slice() else {
                return err(line_no, format!("oczekiwano `przyciski klatki`: {segment}"));
            };
            let mut buttons = 0_u8;
            if *names != "-" {
                for name in names.split('+') {
                    let Some(bit) = button(name) else {
                        return err(line_no, format!("nieznany przycisk: {name}"));
                    };
                    buttons |= bit;
                }
            }
            let Some(count) = count.parse::<u32>().ok().filter(|c| (1..=100_000).contains(c)) else {
                return err(line_no, format!("zła liczba klatek: {count}"));
            };
            segments.push((buttons, count));
        }
        let mut added: u64 = 0;
        for _ in 0..repeat {
            for &(buttons, count) in &segments {
                out.push(Command::Frames { buttons, count });
                added = added.saturating_add(u64::from(count));
                if added > MAX_FRAMES {
                    return err(line_no, "za dużo klatek");
                }
            }
        }
        Ok(added)
    }

    /// Czy nagranie zaczyna się od włączenia konsoli (`start wlaczenie`).
    #[must_use]
    pub fn power_on(&self) -> bool {
        self.commands.first() == Some(&Command::StartPowerOn)
    }

    /// Czy to nagranie walki (`start walka`).
    #[must_use]
    pub fn battle(&self) -> bool {
        self.commands.contains(&Command::StartBattle) || self.full()
    }

    /// Czy to nagranie z pełnym stanem (`start pelny`, ETAP R29).
    #[must_use]
    pub fn full(&self) -> bool {
        self.commands.contains(&Command::StartFull)
    }

    /// Zapisy `poke` nagrywanej części (po `start walka`, ETAP R24): numer klatki (wiersza trace'u), w której VBlank
    /// je wykonuje, etykieta i bajt.
    #[must_use]
    pub fn recorded_pokes(&self) -> Vec<(usize, String, u8)> {
        let mut pokes = Vec::new();
        let mut started = false;
        let mut frame: usize = 0;
        for command in &self.commands {
            match command {
                Command::Start | Command::StartPowerOn | Command::StartBattle | Command::StartFull => {
                    started = true;
                }
                Command::Frames { count, .. } if started => {
                    frame = frame.saturating_add(usize::try_from(*count).unwrap_or(0));
                }
                Command::Poke { target, value } if started => {
                    pokes.push((frame.saturating_sub(1), target.clone(), *value));
                }
                _ => {}
            }
        }
        pokes
    }

    /// Wejścia nagrywanej części (po `start`): stan przycisków na każdą klatkę.
    #[must_use]
    pub fn recorded_inputs(&self) -> Vec<u8> {
        let mut inputs = Vec::new();
        let mut started = false;
        for command in &self.commands {
            match command {
                Command::Start | Command::StartPowerOn | Command::StartBattle | Command::StartFull => {
                    started = true;
                }
                Command::Frames { buttons, count } if started => {
                    inputs.extend(std::iter::repeat_n(
                        *buttons,
                        usize::try_from(*count).unwrap_or(0),
                    ));
                }
                _ => {}
            }
        }
        inputs
    }
}

/// Bajty imienia do pierwszego `@` ($50) włącznie (całe, gdy go nie ma) — kolumny `#wPlayerName`/`#wRivalName`
/// (D50: za `@` po `CopyDebugName` leżą bajty kodu ROM-u).
#[must_use]
pub fn name_bytes(bytes: &[u8]) -> &[u8] {
    match bytes.iter().position(|b| *b == 0x50) {
        Some(end) => bytes.get(..=end).unwrap_or(bytes),
        None => bytes,
    }
}

/// Klatka z pracą przekraczającą klatkę (D57): wiersz, wywołania `UpdateSprites` przed VBlank, sprite przerwanego
/// wywołania (`hCurrentSpriteOffset`) i czy przerwanie wypadło w jego `Random`.
pub type SpriteInterrupt = (usize, u8, Option<u8>, bool);

/// Golden trace: stan startowy i wiersze kolumn na klatkę.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TraceFile {
    /// Opis pochodzenia (linia `# rustred-golden: …`).
    pub origin: String,
    /// Stan w chwili `start` (etykieta → bajt), z którego test buduje stan portu.
    pub start_state: Vec<(String, u8)>,
    /// Bloki pamięci w chwili `start walka` (adres, bajty) — linie `# pamiec $XXXX: hex` (ETAP R9a).
    pub start_memory: Vec<(u16, Vec<u8>)>,
    /// Nazwy kolumn (bez pierwszej kolumny `klatka`).
    pub columns: Vec<String>,
    /// Wartości kolumn; wiersz `i` = początek `i`-tego VBlank po `start`.
    pub rows: Vec<Vec<u32>>,
    /// Wynik każdego wywołania `Random` po `start` (`hRandomAdd`, `hRandomSub`) z numerem wiersza, przed którego
    /// zapisem padło (linie `# losowe K: a/b …`, ETAP R6) — port wstrzykuje je wywołanie po wywołaniu (D11).
    pub randoms: Vec<(usize, u8, u8)>,
    /// Klatki, w których VBlank przerwał kod poza `DelayFrame` (praca przekroczyła klatkę): ile wywołań
    /// `UpdateSprites` zaczęło się od poprzedniego VBlank i — gdy przerwanie wypadło w ostatnim z nich — przed
    /// którym sprite'em (`hCurrentSpriteOffset`), z `r`, gdy w jego `Random`; linie `# przerwanie K: n [$xx [r]]`
    /// (ETAP R8a, D57).
    pub sprite_interrupts: Vec<SpriteInterrupt>,
    /// Klatki, w których VBlank przerwał `LoadCurrentMapView` (klatka „lag” kroku, D32), z liczbą wejść w nią od
    /// poprzedniego VBlank (0 = to samo wywołanie co w poprzedniej klatce) — linie `# przerwanie widoku K: n`
    /// (ETAP R8a, D57).
    pub view_interrupts: Vec<(usize, u8)>,
    /// Klatki, w których VBlank przerwał `CalcStat` (wolne mnożenie i dzielenie w `AddPartyMon`), z liczbą wejść
    /// w nią od poprzedniego VBlank — linie `# przerwanie statystyki K: n` (ETAP R8b, D60).
    pub stat_interrupts: Vec<(usize, u8)>,
    /// Klatki, w których VBlank przerwał `Random` po zapisie nowych `hRandomAdd`/`hRandomSub`, z tą parą (nie
    /// trafia na listę `losowe`, bo przerwane wywołanie zwraca wynik `Random` z VBlank) — linie
    /// `# przerwane losowanie K: a/b` (ETAP R9b1).
    pub random_interrupts: Vec<(usize, u8, u8)>,
    /// Klatki, w których VBlank przerwał pętlę `PrintLetterDelay` przed odczytem `hJoyInput` (po VBlank pętla widzi
    /// nowe przyciski) — linie `# przerwanie przycisków K` (ETAP R9b1).
    pub joypad_interrupts: Vec<usize>,
    /// Etykieta z `pokered.sym` (także lokalna, np. `DrawHPBar.fill`) i rejestr HL kodu, który VBlank przerwał poza
    /// `DelayFrame` — linie `# pc K: Etykieta $HL` (ETAP R9b1; wyrocznia
    /// [`crate::home::update_sprites::work_vblank_at`]).
    pub vblank_labels: Vec<(usize, String, u16)>,
    /// Rejestry BC i DE oraz przesunięcie PC od etykiety kodu przerwanego w klatkach z [`TraceFile::vblank_labels`] —
    /// opcjonalne pola linii `# pc K: Etykieta $HL $BC $DE +N` (ETAP R11; starsze trace'y ich nie mają).
    pub vblank_regs: Vec<(usize, u16, u16, u16)>,
}

impl TraceFile {
    /// Parsuje plik CSV trace'u.
    ///
    /// # Errors
    /// Brak nagłówka, zła liczba kolumn, wartość nie jest liczbą, numer klatki nie po kolei, przekroczone limity.
    #[allow(clippy::too_many_lines)] // jeden parser formatu: nagłówek, stan, losowe, przerwania, wiersze
    pub fn parse(text: &str) -> Result<Self, FormatError> {
        let mut trace = Self::default();
        let mut header_seen = false;
        for (index, line) in text.lines().enumerate() {
            let line_no = index.saturating_add(1);
            if index >= MAX_LINES {
                return err(line_no, "za dużo linii");
            }
            if line.len() > MAX_LINE_LEN {
                return err(line_no, "za długa linia");
            }
            if let Some(origin) = line.strip_prefix("# rustred-golden:") {
                origin.trim().clone_into(&mut trace.origin);
            } else if let Some(state) = line.strip_prefix("# stan:") {
                for pair in state.split_whitespace() {
                    let Some((name, value)) = pair.split_once('=') else {
                        return err(line_no, format!("zły wpis stanu: {pair}"));
                    };
                    let Some(value) = parse_number(value).and_then(|v| u8::try_from(v).ok()) else {
                        return err(line_no, format!("zła wartość stanu: {pair}"));
                    };
                    if !is_label(name) {
                        return err(line_no, format!("zła etykieta stanu: {name}"));
                    }
                    trace.start_state.push((name.to_owned(), value));
                }
            } else if let Some(rest) = line.strip_prefix("# pamiec ") {
                let parsed = rest.split_once(':').and_then(|(address, hex)| {
                    let address = u16::try_from(parse_number(address.trim())?).ok()?;
                    let hex = hex.trim();
                    if hex.len() % 2 != 0 {
                        return None;
                    }
                    let bytes = (0..hex.len())
                        .step_by(2)
                        .map(|i| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok())
                        .collect::<Option<Vec<u8>>>()?;
                    Some((address, bytes))
                });
                let Some(block) = parsed else {
                    return err(line_no, "zła linia pamięci");
                };
                let total: usize = trace.start_memory.iter().map(|(_, b)| b.len()).sum();
                if total.saturating_add(block.1.len()) > MAX_START_MEMORY {
                    return err(line_no, "za dużo bajtów pamięci startowej");
                }
                trace.start_memory.push(block);
            } else if let Some(rest) = line.strip_prefix("# losowe ") {
                let Some((key, values)) = rest.split_once(':') else {
                    return err(line_no, "zła linia losowych");
                };
                let Ok(key) = key.trim().parse::<usize>() else {
                    return err(line_no, "zły numer wiersza losowych");
                };
                for pair in values.split_whitespace() {
                    let parsed = pair.split_once('/').and_then(|(a, b)| {
                        Some((
                            u8::try_from(parse_number(a)?).ok()?,
                            u8::try_from(parse_number(b)?).ok()?,
                        ))
                    });
                    let Some((add, sub)) = parsed else {
                        return err(line_no, format!("zła para losowych: {pair}"));
                    };
                    if trace.randoms.len() >= MAX_LINES {
                        return err(line_no, "za dużo wartości losowych");
                    }
                    trace.randoms.push((key, add, sub));
                }
            } else if let Some(rest) = line.strip_prefix("# pc ") {
                let mut extra = None;
                let parsed = rest.split_once(':').and_then(|(k, v)| {
                    let (label, regs) = v.trim().split_once(' ')?;
                    let (hl, rest) = regs.trim().split_once(' ').unwrap_or((regs, ""));
                    if !rest.trim().is_empty() {
                        let mut fields = rest.split_whitespace();
                        let bc = u16::try_from(parse_number(fields.next()?)?).ok()?;
                        let de = u16::try_from(parse_number(fields.next()?)?).ok()?;
                        let offset = fields.next()?.strip_prefix('+')?.parse::<u16>().ok()?;
                        if fields.next().is_some() {
                            return None;
                        }
                        extra = Some((bc, de, offset));
                    }
                    let ok = !label.is_empty()
                        && label.len() <= 64
                        && label
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
                    let hl = u16::try_from(parse_number(hl.trim())?).ok()?;
                    ok.then(|| Some((k.trim().parse::<usize>().ok()?, label.to_owned(), hl)))?
                });
                let Some(entry) = parsed else {
                    return err(line_no, "zła linia pc");
                };
                if trace.vblank_labels.len() >= MAX_LINES {
                    return err(line_no, "za dużo przerwań");
                }
                if let Some((bc, de, offset)) = extra {
                    trace.vblank_regs.push((entry.0, bc, de, offset));
                }
                trace.vblank_labels.push(entry);
            } else if let Some(rest) = line.strip_prefix("# przerwanie przycisków ") {
                let Ok(key) = rest.trim().parse::<usize>() else {
                    return err(line_no, "zła linia przerwania przycisków");
                };
                if trace.joypad_interrupts.len() >= MAX_LINES {
                    return err(line_no, "za dużo przerwań");
                }
                trace.joypad_interrupts.push(key);
            } else if let Some(rest) = line.strip_prefix("# przerwane losowanie ") {
                let parsed = rest.split_once(':').and_then(|(k, v)| {
                    let (add, sub) = v.trim().split_once('/')?;
                    Some((
                        k.trim().parse::<usize>().ok()?,
                        add.parse::<u8>().ok()?,
                        sub.parse::<u8>().ok()?,
                    ))
                });
                let Some(entry) = parsed else {
                    return err(line_no, "zła linia przerwanego losowania");
                };
                if trace.random_interrupts.len() >= MAX_LINES {
                    return err(line_no, "za dużo przerwań");
                }
                trace.random_interrupts.push(entry);
            } else if let Some(rest) = line.strip_prefix("# przerwanie statystyki ") {
                let parsed = rest
                    .split_once(':')
                    .and_then(|(k, n)| Some((k.trim().parse::<usize>().ok()?, n.trim().parse::<u8>().ok()?)));
                let Some(key) = parsed else {
                    return err(line_no, "zła linia przerwania statystyki");
                };
                if trace.stat_interrupts.len() >= MAX_LINES {
                    return err(line_no, "za dużo przerwań");
                }
                trace.stat_interrupts.push(key);
            } else if let Some(rest) = line.strip_prefix("# przerwanie widoku ") {
                let parsed = rest
                    .split_once(':')
                    .and_then(|(k, n)| Some((k.trim().parse::<usize>().ok()?, n.trim().parse::<u8>().ok()?)));
                let Some(key) = parsed else {
                    return err(line_no, "zła linia przerwania widoku");
                };
                if trace.view_interrupts.len() >= MAX_LINES {
                    return err(line_no, "za dużo przerwań");
                }
                trace.view_interrupts.push(key);
            } else if let Some(rest) = line.strip_prefix("# przerwanie ") {
                let parsed = rest.split_once(':').and_then(|(key, values)| {
                    let mut values = values.split_whitespace();
                    let calls = values.next()?.parse::<u8>().ok()?;
                    let offset = match values.next() {
                        Some(v) => Some(u8::try_from(parse_number(v)?).ok()?),
                        None => None,
                    };
                    let in_random = match values.next() {
                        Some("r") => true,
                        None => false,
                        Some(_) => return None,
                    };
                    Some((key.trim().parse::<usize>().ok()?, calls, offset, in_random))
                });
                let Some(entry) = parsed else {
                    return err(line_no, "zła linia przerwania");
                };
                if trace.sprite_interrupts.len() >= MAX_LINES {
                    return err(line_no, "za dużo przerwań");
                }
                trace.sprite_interrupts.push(entry);
            } else if line.starts_with('#') || line.trim().is_empty() {
            } else if !header_seen {
                let mut names = line.split(',');
                if names.next() != Some("klatka") {
                    return err(line_no, "pierwsza kolumna musi być `klatka`");
                }
                trace.columns = names.map(str::to_owned).collect();
                if trace.columns.len() > MAX_COLUMNS {
                    return err(line_no, "za dużo kolumn");
                }
                header_seen = true;
            } else {
                let mut values = line.split(',');
                let frame = values.next().and_then(|v| v.parse::<usize>().ok());
                if frame != Some(trace.rows.len()) {
                    return err(line_no, "numer klatki nie po kolei");
                }
                let row = values
                    .map(|v| v.parse::<u32>().ok())
                    .collect::<Option<Vec<u32>>>()
                    .filter(|row| row.len() == trace.columns.len());
                let Some(row) = row else {
                    return err(line_no, "zła liczba kolumn albo wartość");
                };
                trace.rows.push(row);
            }
        }
        if !header_seen {
            return err(0, "brak nagłówka kolumn");
        }
        Ok(trace)
    }

    /// Zapis do CSV (odwrotność [`TraceFile::parse`]).
    #[must_use]
    pub fn to_csv(&self) -> String {
        let mut out = format!("# rustred-golden: {}\n# stan:", self.origin);
        for (name, value) in &self.start_state {
            let _ = write!(out, " {name}={value}");
        }
        out.push('\n');
        // Po 1024 bajty w linii (limit długości linii).
        for (address, bytes) in &self.start_memory {
            for (i, chunk) in bytes.chunks(1024).enumerate() {
                let at = usize::from(*address).saturating_add(i * 1024);
                let _ = write!(out, "# pamiec ${at:04X}:");
                out.push(' ');
                for byte in chunk {
                    let _ = write!(out, "{byte:02X}");
                }
                out.push('\n');
            }
        }
        // Po 64 pary w linii (limit długości linii).
        let mut groups: Vec<(usize, Vec<(u8, u8)>)> = Vec::new();
        for &(key, add, sub) in &self.randoms {
            match groups.last_mut() {
                Some((k, list)) if *k == key && list.len() < 64 => list.push((add, sub)),
                _ => groups.push((key, vec![(add, sub)])),
            }
        }
        for (key, list) in groups {
            let _ = write!(out, "# losowe {key}:");
            for (add, sub) in list {
                let _ = write!(out, " {add}/{sub}");
            }
            out.push('\n');
        }
        for (key, calls, offset, in_random) in &self.sprite_interrupts {
            match offset {
                Some(offset) => {
                    let r = if *in_random { " r" } else { "" };
                    let _ = writeln!(out, "# przerwanie {key}: {calls} ${offset:02X}{r}");
                }
                None => {
                    let _ = writeln!(out, "# przerwanie {key}: {calls}");
                }
            }
        }
        for (key, calls) in &self.view_interrupts {
            let _ = writeln!(out, "# przerwanie widoku {key}: {calls}");
        }
        for (key, calls) in &self.stat_interrupts {
            let _ = writeln!(out, "# przerwanie statystyki {key}: {calls}");
        }
        for (key, add, sub) in &self.random_interrupts {
            let _ = writeln!(out, "# przerwane losowanie {key}: {add}/{sub}");
        }
        for key in &self.joypad_interrupts {
            let _ = writeln!(out, "# przerwanie przycisków {key}");
        }
        for (key, label, hl) in &self.vblank_labels {
            match self.vblank_regs.iter().find(|(k, _, _, _)| k == key) {
                Some((_, bc, de, offset)) => {
                    let _ = writeln!(out, "# pc {key}: {label} ${hl:04X} ${bc:04X} ${de:04X} +{offset}");
                }
                None => {
                    let _ = writeln!(out, "# pc {key}: {label} ${hl:04X}");
                }
            }
        }
        out.push_str("klatka");
        for column in &self.columns {
            out.push(',');
            out.push_str(column);
        }
        out.push('\n');
        for (frame, row) in self.rows.iter().enumerate() {
            out.push_str(&frame.to_string());
            for value in row {
                out.push(',');
                out.push_str(&value.to_string());
            }
            out.push('\n');
        }
        out
    }

    /// Wartość stanu startowego po etykiecie.
    #[must_use]
    pub fn state(&self, name: &str) -> Option<u8> {
        self.start_state.iter().find(|(n, _)| n == name).map(|(_, v)| *v)
    }
}

/// Skrót FNV-1a (32 bity) — kolumny `#…` porównują całe bufory jedną liczbą.
#[must_use]
pub fn fnv1a(bytes: impl IntoIterator<Item = u8>) -> u32 {
    let mut hash: u32 = 0x811C_9DC5;
    for byte in bytes {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

/// Skrót widocznej części mapy tła (`vBGMap0`, 32×32 kafelki) przy przewinięciu `scx`, `scy`.
///
/// Liczone są tylko kafelki, które przecinają ekran 160×144 (20×18, a przy przesunięciu niepodzielnym przez 8
/// — 21×19), z zawinięciem na brzegach mapy jak w sprzęcie. Reszta `vBGMap0` zawiera pozostałości wcześniejszych
/// ekranów i nie jest porównywana.
#[must_use]
pub fn bg_window_hash(bg_map: &[u8; 1024], scx: u8, scy: u8) -> u32 {
    let first_col = usize::from(scx / 8);
    let first_row = usize::from(scy / 8);
    let cols = if scx.is_multiple_of(8) { 20 } else { 21 };
    let rows = if scy.is_multiple_of(8) { 18 } else { 19 };
    let tiles = (0..rows).flat_map(move |r| {
        (0..cols).map(move |c| {
            let row = (first_row + r) % 32;
            let col = (first_col + c) % 32;
            bg_map.get(row * 32 + col).copied().unwrap_or(0)
        })
    });
    fnv1a(tiles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skrypt_z_powtorzeniami_i_startem() {
        let script = Script::parse(
            "# intro\nA 2, - 3 x 2\npoke wGrassRate 0\nzdarzenie EVENT_FOLLOWED_OAK_INTO_LAB\nstart\nDOWN+B 2\n- 1\n",
        )
        .unwrap();
        assert_eq!(script.commands.len(), 9);
        assert_eq!(
            script.recorded_inputs(),
            vec![PAD_DOWN | PAD_B, PAD_DOWN | PAD_B, 0]
        );
    }

    #[test]
    fn bledy_skryptu() {
        assert!(Script::parse("A 2\n").is_err()); // brak start
        assert!(Script::parse("start\nstart\n").is_err());
        assert!(Script::parse("A 1\nstart wlaczenie\n").is_err());
        assert!(Script::parse("start wlaczenie\npoke wX 1\n").is_err());
        let on = Script::parse("start wlaczenie\nA 2\n").unwrap();
        assert!(on.power_on());
        assert_eq!(on.recorded_inputs(), vec![PAD_A, PAD_A]);
        assert!(Script::parse("start\npoke wX 1\n").is_err());
        assert!(Script::parse("start\nC 1\n").is_err());
        assert!(Script::parse("start\nA 0\n").is_err());
        assert!(Script::parse("start\nA 100000 x 100000\n").is_err());
        assert!(Script::parse("poke w\x1b[31m 1\nstart\n").is_err());
        assert!(Script::parse("poke wX 256\nstart\n").is_err());
        let battle = Script::parse("A 2\nstart walka\nB 1\n").unwrap();
        assert!(battle.battle());
        assert_eq!(battle.recorded_inputs(), vec![PAD_B]);
        assert!(Script::parse("start walka\nstart\n").is_err());
        let full = Script::parse("A 2\nstart pelny\npoke wPlayerID 1\nB 1\n").unwrap();
        assert!(full.full() && full.battle() && !full.power_on());
        assert_eq!(full.recorded_inputs(), vec![PAD_B]);
    }

    #[test]
    fn trace_w_obie_strony() {
        let trace = TraceFile {
            start_memory: vec![(0x8000, vec![1, 0xAB])],
            origin: "test".into(),
            start_state: vec![("wXCoord".into(), 5), ("wYCoord".into(), 6)],
            columns: vec!["hJoyHeld".into(), "#tlo".into()],
            rows: vec![vec![0, 123], vec![128, 4_000_000_000]],
            randoms: vec![(0, 1, 2), (1, 255, 0), (1, 7, 8)],
            sprite_interrupts: vec![(1, 2, Some(0x20), true), (2, 0, None, false)],
            view_interrupts: vec![(0, 1), (1, 0)],
            stat_interrupts: vec![(1, 2)],
            random_interrupts: vec![(2, 88, 244)],
            joypad_interrupts: vec![0, 1],
            vblank_labels: vec![
                (1, "DrawHPBar.fill".into(), 0xC4D5),
                (2, "GetName.nextChar".into(), 0x4075),
            ],
            vblank_regs: vec![(2, 0x4901, 0xCCF6, 3)],
        };
        let parsed = TraceFile::parse(&trace.to_csv()).unwrap();
        assert_eq!(parsed, trace);
        assert_eq!(parsed.state("wYCoord"), Some(6));
    }

    #[test]
    fn bledy_trace() {
        assert!(TraceFile::parse("").is_err());
        assert!(TraceFile::parse("klatka,a\n1,0\n").is_err());
        assert!(TraceFile::parse("klatka,a\n0,0,0\n").is_err());
        assert!(TraceFile::parse("klatka,a\n0,x\n").is_err());
        assert!(TraceFile::parse("# stan: a=300\nklatka\n").is_err());
    }

    #[test]
    fn nazwy_przyciskow() {
        assert_eq!(buttons_name(0), "-");
        assert_eq!(buttons_name(PAD_UP | PAD_A), "A+UP");
        let script = Script::parse(&format!("start\n{} 1\n", buttons_name(PAD_UP | PAD_A))).unwrap();
        assert_eq!(script.recorded_inputs(), vec![PAD_UP | PAD_A]);
    }

    #[test]
    fn skrot_okna_tla_zawija_sie() {
        let mut map = [0_u8; 1024];
        map[0] = 1;
        let base = bg_window_hash(&map, 0, 0);
        assert_ne!(base, bg_window_hash(&[0; 1024], 0, 0));
        // Kafelek (0,0) widoczny też po przewinięciu o 31 kolumn w prawo (zawinięcie).
        assert_ne!(bg_window_hash(&map, 248, 0), bg_window_hash(&[0; 1024], 248, 0));
        // Poza oknem: przewinięcie o 1 kafelek w prawo i w dół ukrywa (0,0).
        assert_eq!(bg_window_hash(&map, 8, 8), bg_window_hash(&[0; 1024], 8, 8));
    }

    mod prop {
        use super::super::*;
        use proptest::prelude::*;

        proptest! {
            #[test]
            fn parser_skryptu_nie_panikuje(text in ".{0,400}") {
                let _ = Script::parse(&text);
            }

            #[test]
            fn parser_trace_nie_panikuje(text in ".{0,400}") {
                let _ = TraceFile::parse(&text);
            }
        }
    }
}
