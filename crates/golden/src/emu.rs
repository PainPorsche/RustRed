//! Emulator `boytacean` sterowany skryptem wejść: klatka = jedno przerwanie VBlank.

use boytacean::gb::{GameBoy, GameBoyMode};
use boytacean::pad::PadKey;
use rustred_core::golden::{Command, Script, TraceFile, bg_window_hash, fnv1a, name_bytes};
use rustred_core::hw::{PAD_A, PAD_B, PAD_DOWN, PAD_LEFT, PAD_RIGHT, PAD_SELECT, PAD_START, PAD_UP};

/// Adres wektora przerwania VBlank — wejście do `VBlank` = początek klatki gry.
const VBLANK_VECTOR: u16 = 0x0040;
/// Ile cykli wolno czekać na następny VBlank (ładowanie mapy przy wyłączonym LCD trwa kilka klatek).
const MAX_CYCLES_PER_FRAME: u64 = 70_224 * 600;
/// Adres `vBGMap0`.
const V_BG_MAP0: u16 = 0x9800;

/// Skąd wziąć wartość kolumny.
#[derive(Debug, Clone, Copy)]
pub enum Source {
    /// Jeden bajt pod adresem.
    Byte(u16),
    /// Skrót FNV-1a z `n` bajtów od adresu.
    Hash(u16, u16),
    /// Skrót widocznego okna `vBGMap0` przy bieżącym `rSCX`/`rSCY`.
    BgWindow,
    /// Skrót widocznej części mapy okna `vBGMap1` (20×18 od lewego górnego rogu).
    WindowMap,
    /// Skrót imienia (11 bajtów od adresu) do pierwszego `@` ($50) włącznie — dalsze bajty po `CopyDebugName` to kod
    /// ROM-u (D50).
    Name(u16),
}

/// Co nagrywać: kolumny na klatkę, stan startowy i adresy potrzebne do wykrycia `start`.
#[derive(Debug, Clone, Default)]
pub struct RecordPlan {
    /// Kolumny (nazwa, źródło).
    pub columns: Vec<(String, Source)>,
    /// Stan startowy (nazwa, adres).
    pub start_state: Vec<(String, u16)>,
    /// Adres `Init` (początek nagrania od włączenia konsoli).
    pub init: u16,
    /// Adres `hLoadedROMBank` (diagnostyka PC).
    pub loaded_rom_bank: u16,
    /// Adres `OverworldLoop`.
    pub overworld_loop: u16,
    /// Adres `wWalkCounter`.
    pub walk_counter: u16,
    /// Adres `wMovementFlags`.
    pub movement_flags: u16,
    /// Adres instrukcji w `Random` zaraz po `farcall Random_` (`ldh a, [hRandomAdd]`): tu nowe wartości są gotowe.
    pub random_done: u16,
    /// Adresy `hRandomAdd` i `hRandomSub`.
    pub random_vars: (u16, u16),
}

/// Gdzie dopisywać wyniki `Random`: lista (numer wiersza, `hRandomAdd`, `hRandomSub`) i bieżący numer wiersza.
type RandomLog<'a> = (&'a mut Vec<(usize, u8, u8)>, usize);

/// Emulator z ROM-em pokered.
pub struct Emulator {
    /// Stan emulatora.
    gb: GameBoy,
    /// Przyciski trzymane teraz (bity `PAD_*`).
    held: u8,
}

/// Przyciski `PAD_*` i odpowiadające im klawisze emulatora.
const KEYS: [(u8, PadKey); 8] = [
    (PAD_A, PadKey::A),
    (PAD_B, PadKey::B),
    (PAD_SELECT, PadKey::Select),
    (PAD_START, PadKey::Start),
    (PAD_RIGHT, PadKey::Right),
    (PAD_LEFT, PadKey::Left),
    (PAD_UP, PadKey::Up),
    (PAD_DOWN, PadKey::Down),
];

impl Emulator {
    /// Tryb DMG, otwarty boot ROM `bootix` dołączony do `boytacean` (bez boot ROM-u Nintendo), ROM bez SRAM.
    pub fn new(rom: &[u8]) -> Result<Self, String> {
        let mut gb = GameBoy::new(Some(GameBoyMode::Dmg));
        gb.load(true).map_err(|e| format!("emulator: {e:?}"))?;
        gb.load_rom(rom, None).map_err(|e| format!("ROM: {e:?}"))?;
        Ok(Self { gb, held: 0 })
    }

    /// Ustawia przyciski na następną klatkę.
    fn set_buttons(&mut self, buttons: u8) {
        for (bit, key) in KEYS {
            match (self.held & bit != 0, buttons & bit != 0) {
                (false, true) => self.gb.key_press(key),
                (true, false) => self.gb.key_lift(key),
                _ => {}
            }
        }
        self.held = buttons;
    }

    /// Wykonuje kod do wejścia w następne przerwanie VBlank; przy `randoms` zapisuje wynik każdego `Random`.
    fn next_vblank(&mut self, plan: &RecordPlan, mut randoms: Option<RandomLog<'_>>) -> Result<(), String> {
        let mut cycles: u64 = 0;
        loop {
            cycles += u64::from(self.gb.clock());
            let pc = self.gb.cpu_i().pc();
            if pc == VBLANK_VECTOR {
                return Ok(());
            }
            if pc == plan.random_done
                && let Some((list, key)) = randoms.as_mut()
            {
                list.push((*key, self.read(plan.random_vars.0), self.read(plan.random_vars.1)));
            }
            if cycles > MAX_CYCLES_PER_FRAME {
                return Err("brak przerwania VBlank przez 600 klatek".into());
            }
        }
    }

    /// Wykonuje kod, aż gra wejdzie do `OverworldLoop` z graczem w spoczynku (bez kroku i skoku).
    fn wait_for_overworld_loop(&mut self, plan: &RecordPlan) -> Result<(), String> {
        let mut cycles: u64 = 0;
        loop {
            cycles += u64::from(self.gb.clock());
            let mmu = self.gb.mmu_i();
            if self.gb.cpu_i().pc() == plan.overworld_loop
                && mmu.read(plan.walk_counter) == 0
                && mmu.read(plan.movement_flags) & (1 << 6) == 0
            {
                return Ok(());
            }
            if cycles > MAX_CYCLES_PER_FRAME {
                return Err(
                    "gra nie wróciła do OverworldLoop — czy skrypt kończy przygotowanie na mapie?".into(),
                );
            }
        }
    }

    /// Wykonuje kod (boot ROM i `Start`) do wejścia w `Init`.
    fn wait_for_init(&mut self, plan: &RecordPlan) -> Result<(), String> {
        let mut cycles: u64 = 0;
        while self.gb.cpu_i().pc() != plan.init {
            cycles += u64::from(self.gb.clock());
            if cycles > MAX_CYCLES_PER_FRAME {
                return Err("gra nie doszła do Init".into());
            }
        }
        Ok(())
    }

    /// Bank ROM i adres powrotu ze stosu (kod przerwany przez VBlank) — tylko na wejściu do wektora VBlank.
    fn interrupted_pc(&self, plan: &RecordPlan) -> (u8, u16) {
        let sp = self.gb.cpu_i().sp();
        let pc = u16::from_le_bytes([self.read(sp), self.read(sp.wrapping_add(1))]);
        (self.read(plan.loaded_rom_bank), pc)
    }

    /// Bajt pamięci.
    fn read(&self, address: u16) -> u8 {
        self.gb.mmu_i().read(address)
    }

    /// Wartość kolumny w bieżącej chwili.
    fn sample(&self, source: Source) -> u32 {
        match source {
            Source::Byte(address) => u32::from(self.read(address)),
            Source::Hash(address, len) => fnv1a((0..len).map(|i| self.read(address.wrapping_add(i)))),
            Source::BgWindow => {
                let mut map = [0_u8; 1024];
                for (i, byte) in (0_u16..).zip(map.iter_mut()) {
                    *byte = self.read(V_BG_MAP0 + i);
                }
                bg_window_hash(&map, self.read(0xFF43), self.read(0xFF42))
            }
            Source::Name(address) => {
                let bytes: Vec<u8> = (0..11).map(|i| self.read(address.wrapping_add(i))).collect();
                fnv1a(name_bytes(&bytes).iter().copied())
            }
            Source::WindowMap => {
                let mut map = [0_u8; 1024];
                for (i, byte) in (0_u16..).zip(map.iter_mut()) {
                    *byte = self.read(0x9C00 + i);
                }
                bg_window_hash(&map, 0, 0)
            }
        }
    }

    /// Wykonuje skrypt: przygotowanie bez zapisu, `start`, potem zapis kolumn na początku każdego VBlank.
    pub fn run(
        &mut self,
        script: &Script,
        plan: &RecordPlan,
        resolve: impl Fn(&str) -> Result<u16, String>,
        event: impl Fn(&str) -> Result<(u16, u8), String>,
        pcs: &mut Vec<(u8, u16)>,
    ) -> Result<TraceFile, String> {
        let mut trace = TraceFile {
            columns: plan.columns.iter().map(|(name, _)| name.clone()).collect(),
            ..TraceFile::default()
        };
        // `ldh a, [hRandomAdd]` pod `random_done` — inaczej układ `Random` w ROM-ie jest inny niż zakładany.
        if self.read(plan.random_done) != 0xF0
            || u16::from(self.read(plan.random_done.wrapping_add(1))) != plan.random_vars.0 & 0xFF
        {
            return Err("w ROM-ie pod Random+11 nie ma `ldh a, [hRandomAdd]`".into());
        }
        let mut recording = false;
        for command in &script.commands {
            match command {
                Command::Frames { buttons, count } => {
                    // Klatka i: wejście w VBlank i (zapis wiersza = stan przed przerwaniem), potem przyciski
                    // klatki i — czyta je `ReadJoypad` w tym samym VBlank, tak jak w teście portu.
                    for _ in 0..*count {
                        let key = trace.rows.len();
                        let randoms = recording.then_some((&mut trace.randoms, key));
                        self.next_vblank(plan, randoms)?;
                        if recording {
                            trace
                                .rows
                                .push(plan.columns.iter().map(|(_, s)| self.sample(*s)).collect());
                            pcs.push(self.interrupted_pc(plan));
                        }
                        self.set_buttons(*buttons);
                    }
                }
                Command::Poke { target, value } => {
                    let address = resolve(target)?;
                    self.gb.mmu().write(address, *value);
                }
                Command::SetEvent(name) => {
                    let (address, bit) = event(name)?;
                    let value = self.read(address) | bit;
                    self.gb.mmu().write(address, value);
                }
                Command::Start => {
                    self.set_buttons(0);
                    self.wait_for_overworld_loop(plan)?;
                    trace.start_state = plan
                        .start_state
                        .iter()
                        .map(|(name, address)| (name.clone(), self.read(*address)))
                        .collect();
                    recording = true;
                }
                Command::StartPowerOn => {
                    self.wait_for_init(plan)?;
                    recording = true;
                }
            }
        }
        Ok(trace)
    }
}
