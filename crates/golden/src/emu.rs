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
    /// Skrót FNV-1a z `n` bajtów SRAM kartridża od przesunięcia w pliku `.sav` (bank × $2000 + adres − $A000; ETAP
    /// R29) — bez względu na włączenie SRAM przez MBC.
    Sram(usize, usize),
}

/// Co nagrywać: kolumny na klatkę, stan startowy i adresy potrzebne do wykrycia `start`.
#[derive(Debug, Clone, Default)]
pub struct RecordPlan {
    /// Kolumny (nazwa, źródło).
    pub columns: Vec<(String, Source)>,
    /// Stan startowy (nazwa, adres).
    pub start_state: Vec<(String, u16)>,
    /// Bloki pamięci stanu startowego walki (adres, długość; ETAP R9a).
    pub start_memory: Vec<(u16, u16)>,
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
    /// `_UpdateSprites` (bank 1): początek pętli sprite'ów.
    pub update_sprites: u16,
    /// `_UpdateSprites.skipSprite`: za powrotem z `call .updateCurrentSprite` (adres powrotu = −3).
    pub update_sprites_skip: u16,
    /// `hCurrentSpriteOffset`.
    pub current_sprite_offset: u16,
    /// `DelayFrame` (VBlank w jej `halt` = zwykła klatka).
    pub delay_frame: u16,
    /// Adres powrotu za `call DrawTileBlock` w `LoadCurrentMapView.rowInnerLoop`.
    pub draw_tile_block_return: u16,
    /// `LoadCurrentMapView` i `AdvancePlayerSprite` (koniec jej kodu) — zakres adresów (bank 0).
    pub load_current_map_view: (u16, u16),
    /// `CalcStat` i `AddEnemyMonToPlayerParty` (koniec jej kodu) — zakres adresów (bank 0, ETAP R8b).
    pub calc_stat: (u16, u16),
    /// `Joypad` (bank 0: `homecall _Joypad`, `call` pod +$0A), `_Joypad` (bank 3: pierwsza instrukcja czyta
    /// `hJoyInput`), `PrintLetterDelay.checkButtons` i `PrintLetterDelay.buttonsNotPressed` (ETAP R9b1).
    pub joypad: (u16, u16, u16, u16),
}

/// Gdzie dopisywać wyniki `Random`: lista (numer wiersza, `hRandomAdd`, `hRandomSub`) i bieżący numer wiersza.
type RandomLog<'a> = (&'a mut Vec<(usize, u8, u8)>, usize);

/// Emulator z ROM-em pokered.
pub struct Emulator {
    /// Stan emulatora.
    gb: GameBoy,
    /// Przyciski trzymane teraz (bity `PAD_*`).
    held: u8,
    /// Wejścia w `_UpdateSprites` od ostatniego VBlank (D57).
    update_sprites_calls: u8,
    /// Wejścia w `LoadCurrentMapView` od ostatniego VBlank (D57).
    view_calls: u8,
    /// Wejścia w `CalcStat` od ostatniego VBlank (D60).
    stat_calls: u8,
    /// Co ile klatek (licząc od włączenia, z przygotowaniem) zapisać obraz LCD; 0 = wcale (diagnostyka `--zrzuty`).
    pub shot_every: u64,
    /// Numer klatki od włączenia konsoli.
    frame_no: u64,
    /// Zapisane obrazy: (numer klatki, 160×144 odcieni szarości).
    pub shots: Vec<(u64, Vec<u8>)>,
    /// Numer klatki od włączenia, w której zaczęło się nagranie (`start`).
    pub start_frame: u64,
    /// Diagnostyka `--ram K1-K2:ADRES:DŁUGOŚĆ`: bajty RAM w nagranych klatkach K1–K2 (wypisywane na stderr).
    pub ram_dump: Option<(usize, usize, u16, u16)>,
}

/// Miejsca pomiaru czasów obrazków i krzyków (ETAP R9m, D66): adresy procedur i `DelayFrame`.
#[derive(Debug, Clone, Copy)]
pub struct MeasurePoints {
    /// `LoadMonFrontSprite` (bank 0).
    pub front: u16,
    /// `PlayCry` (bank 0).
    pub cry: u16,
    /// `LoadMonBackPic` (bank i adres).
    pub back: (u8, u16),
    /// `DelayFrame`.
    pub delay_frame: u16,
    /// `hLoadedROMBank`.
    pub loaded_rom_bank: u16,
}

/// Wynik pomiaru jednego gatunku: przerwania VBlank w obrazku z przodu, krzyku przeciwnika, obrazku z tyłu i krzyku
/// Pokémona gracza (od wejścia w procedurę do pierwszego `DelayFrame`).
pub type Measured = [Option<u8>; 4];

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
        Ok(Self {
            gb,
            held: 0,
            update_sprites_calls: 0,
            view_calls: 0,
            stat_calls: 0,
            shot_every: 0,
            frame_no: 0,
            shots: Vec::new(),
            start_frame: 0,
            ram_dump: None,
        })
    }

    /// Zapis stanu emulatora (`boytacean` BOSC).
    pub fn save_state(&mut self) -> Result<Vec<u8>, String> {
        boytacean::state::StateManager::save(&mut self.gb, None, None).map_err(|e| format!("stan: {e:?}"))
    }

    /// Odczyt stanu emulatora i zwolnienie przycisków.
    pub fn load_state(&mut self, data: &[u8]) -> Result<(), String> {
        boytacean::state::StateManager::load(data, &mut self.gb, None, None)
            .map_err(|e| format!("stan: {e:?}"))?;
        self.set_buttons(0);
        Ok(())
    }

    /// Zapis bajtu RAM.
    pub fn poke(&mut self, address: u16, value: u8) {
        self.gb.mmu().write(address, value);
    }

    /// Pomiar czasów (ETAP R9m): krok w górę, potem A co 32 klatki; liczy przerwania VBlank poza `DelayFrame`
    /// w kolejnych oknach — obrazek z przodu, krzyk przeciwnika, obrazek z tyłu, krzyk gracza — od wejścia w procedurę
    /// do pierwszego wejścia w `DelayFrame`.
    pub fn measure(&mut self, points: &MeasurePoints, max_frames: u32) -> Result<Measured, String> {
        let mut out: Measured = [None; 4];
        let mut window: Option<(usize, u8)> = None;
        let mut next = 0_usize;
        let mut frame: u32 = 0;
        let mut last_pc = 0;
        let mut cycles: u64 = 0;
        while frame < max_frames && next < 4 {
            cycles += u64::from(self.gb.clock());
            let pc = self.gb.cpu_i().pc();
            if pc == VBLANK_VECTOR && last_pc != pc {
                frame += 1;
                cycles = 0;
                let buttons = match frame {
                    1..=16 => PAD_UP,
                    f if f > 120 && f % 32 < 2 => PAD_A,
                    _ => 0,
                };
                self.set_buttons(buttons);
                if let Some((_, count)) = window.as_mut() {
                    let sp = self.gb.cpu_i().sp();
                    let ret = u16::from_le_bytes([self.read(sp), self.read(sp.wrapping_add(1))]);
                    if !(points.delay_frame..points.delay_frame.wrapping_add(16)).contains(&ret) {
                        *count = count.saturating_add(1);
                    }
                }
            } else if pc != last_pc {
                let bank = self.read(points.loaded_rom_bank);
                let start = match next {
                    0 => pc == points.front,
                    1 | 3 => pc == points.cry,
                    _ => pc == points.back.1 && bank == points.back.0,
                };
                if window.is_none() && start {
                    window = Some((next, 0));
                } else if pc == points.delay_frame
                    && let Some((which, count)) = window.take()
                {
                    if let Some(slot) = out.get_mut(which) {
                        *slot = Some(count);
                    }
                    next += 1;
                }
            }
            last_pc = pc;
            if cycles > MAX_CYCLES_PER_FRAME {
                return Err("pomiar: brak VBlank".into());
            }
        }
        Ok(out)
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
        self.update_sprites_calls = 0;
        self.view_calls = 0;
        self.stat_calls = 0;
        let mut last_pc = 0;
        loop {
            cycles += u64::from(self.gb.clock());
            let pc = self.gb.cpu_i().pc();
            if pc == VBLANK_VECTOR {
                return Ok(());
            }
            if pc == plan.update_sprites && last_pc != pc && plan.update_sprites != 0 {
                self.update_sprites_calls = self.update_sprites_calls.saturating_add(1);
            }
            if pc == plan.load_current_map_view.0 && last_pc != pc && pc != 0 {
                self.view_calls = self.view_calls.saturating_add(1);
            }
            if pc == plan.calc_stat.0 && last_pc != pc && pc != 0 {
                self.stat_calls = self.stat_calls.saturating_add(1);
            }
            last_pc = pc;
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

    /// VBlank w pętli `PrintLetterDelay` przed odczytem `hJoyInput` (przed `call Joypad`, w `Joypad` przed
    /// `call _Joypad`, na pierwszej instrukcji `_Joypad` albo po odczycie licznika w `.buttonsNotPressed`, przed
    /// skokiem do `.checkButtons`): po VBlank pętla widzi nowe przyciski (ETAP R9b1).
    fn interrupted_before_joypad_read(&self, plan: &RecordPlan) -> bool {
        const JOYPAD_BANK: u8 = 3;
        let (joypad, read, check, not_pressed) = plan.joypad;
        if joypad == 0 {
            return false;
        }
        let (bank, pc) = self.interrupted_pc(plan);
        (joypad..=joypad.wrapping_add(0x0A)).contains(&pc)
            || (pc == read && bank == JOYPAD_BANK)
            || pc == check
            || (not_pressed.wrapping_add(2)..not_pressed.wrapping_add(5)).contains(&pc)
    }

    /// VBlank w środku `Random` (PC w `Random` albo adres powrotu do niego na stosie) po zapisie nowej pary
    /// `hRandomAdd`/`hRandomSub` — ta para (ETAP R9b1); `None`, gdy para równa ostatnio zwróconej.
    fn interrupted_random(&self, plan: &RecordPlan, last: Option<&(usize, u8, u8)>) -> Option<(u8, u8)> {
        let (_, pc) = self.interrupted_pc(plan);
        let sp = self.gb.cpu_i().sp();
        let word = |at: u16| u16::from_le_bytes([self.read(at), self.read(at.wrapping_add(1))]);
        let random = plan.random_done.wrapping_sub(11);
        let in_random = (random..plan.random_done).contains(&pc)
            || (0..8_u16).any(|i| word(sp.wrapping_add(i * 2)) == plan.random_done);
        let pair = (self.read(plan.random_vars.0), self.read(plan.random_vars.1));
        let changed = last.is_none_or(|&(_, add, sub)| (add, sub) != pair);
        (in_random && changed).then_some(pair)
    }

    /// Klatka, w której VBlank przerwał kod poza `DelayFrame`: liczba wejść w `_UpdateSprites` od poprzedniego
    /// VBlank i — gdy przerwane jest ostatnie z nich — sprite (`hCurrentSpriteOffset`), przed którym wypadło
    /// przerwanie; `None` dla zwykłej klatki (ETAP R8a, D57).
    fn interrupted_update_sprites(&self, plan: &RecordPlan) -> Option<(u8, Option<u8>, bool)> {
        const UPDATE_SPRITES_BANK: u8 = 1;
        if plan.update_sprites == 0 {
            return None;
        }
        let (_, pc) = self.interrupted_pc(plan);
        // Zwykła klatka: VBlank w `halt` z `DelayFrame`.
        if (plan.delay_frame..plan.delay_frame.wrapping_add(16)).contains(&pc) {
            return None;
        }
        let calls = self.update_sprites_calls;
        let sp = self.gb.cpu_i().sp();
        let word = |at: u16| u16::from_le_bytes([self.read(at), self.read(at.wrapping_add(1))]);
        let offset = self.read(plan.current_sprite_offset);
        let ret = plan.update_sprites_skip.wrapping_sub(3);
        let in_bank = self.read(plan.loaded_rom_bank) == UPDATE_SPRITES_BANK;
        // W środku sprite'a: adres powrotu do pętli na stosie (głębokość wywołań w pokered ≤ kilkanaście słów; bank
        // bieżący może być inny — `farcall` z `UpdateNPCSprite`, np. `IsObjectHidden`).
        if (1..24_u16).any(|i| word(sp.wrapping_add(i * 2)) == ret) {
            // W `Random` (albo w jego `farcall`): adres powrotu z `Bankswitch` do `Random` na stosie albo PC w `Random`.
            let random = plan.random_done.wrapping_sub(11);
            let in_random = (random..plan.random_done.wrapping_add(6)).contains(&pc)
                || (0..8_u16).any(|i| word(sp.wrapping_add(i * 2)) == plan.random_done);
            return Some((calls, Some(offset), in_random));
        }
        // W samej pętli: przed wywołaniem — bieżący sprite, po powrocie — następny (koniec przy zawinięciu).
        if in_bank && (plan.update_sprites..plan.update_sprites_skip.wrapping_add(8)).contains(&pc) {
            if pc < ret {
                return Some((calls, Some(offset), false));
            }
            let next = offset.wrapping_add(0x10) & 0xF0;
            return Some((calls, (next != 0).then_some(next), false));
        }
        Some((calls, None, false))
    }

    /// Czy VBlank przerwał `LoadCurrentMapView` (w niej albo w `DrawTileBlock` — adres powrotu na stosie).
    fn interrupted_load_current_map_view(&self, plan: &RecordPlan) -> bool {
        let (view, view_end) = plan.load_current_map_view;
        if view == 0 {
            return false;
        }
        let sp = self.gb.cpu_i().sp();
        let word = |at: u16| u16::from_le_bytes([self.read(at), self.read(at.wrapping_add(1))]);
        let (_, pc) = self.interrupted_pc(plan);
        // W samej procedurze albo w `DrawTileBlock` — wtedy na stosie adres powrotu za `call DrawTileBlock`
        // (`push bc/de/hl`, `ld a, [de]`, `ld c, a`: 5 bajtów od `.rowInnerLoop`, call — 3).
        (view..view_end).contains(&pc)
            || (1..8_u16).any(|i| word(sp.wrapping_add(i * 2)) == plan.draw_tile_block_return)
    }

    /// Czy VBlank przerwał `CalcStat` (w niej albo w `Multiply`/`Divide` — adres powrotu do niej na stosie).
    fn interrupted_calc_stat(&self, plan: &RecordPlan) -> bool {
        let (start, end) = plan.calc_stat;
        // Bez wejścia w `CalcStat` od poprzedniego VBlank słowa na stosie z tego zakresu to przypadkowe dane.
        if start == 0 || self.stat_calls == 0 {
            return false;
        }
        let sp = self.gb.cpu_i().sp();
        let word = |at: u16| u16::from_le_bytes([self.read(at), self.read(at.wrapping_add(1))]);
        let (_, pc) = self.interrupted_pc(plan);
        (start..end).contains(&pc)
            || (1..16_u16).any(|i| (start..end).contains(&word(sp.wrapping_add(i * 2))))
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
            Source::Sram(offset, len) => {
                let ram = self.gb.rom_i().ram_data();
                fnv1a((offset..offset + len).map(|i| ram.get(i).copied().unwrap_or(0)))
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
        pcs: &mut Vec<(u8, u16, u16, u16, u16)>,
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
                        self.frame_no += 1;
                        if self.shot_every != 0 && self.frame_no.is_multiple_of(self.shot_every) {
                            let rgb = self.gb.ppu().frame_buffer();
                            let gray = rgb.as_chunks::<3>().0.iter().map(|p| p[0]).collect();
                            self.shots.push((self.frame_no, gray));
                        }
                        if recording {
                            trace
                                .rows
                                .push(plan.columns.iter().map(|(_, s)| self.sample(*s)).collect());
                            let (bank, pc) = self.interrupted_pc(plan);
                            let cpu = self.gb.cpu_i();
                            pcs.push((bank, pc, cpu.hl(), cpu.bc(), cpu.de()));
                            if let Some((from, to, address, len)) = self.ram_dump
                                && (from..=to).contains(&(trace.rows.len() - 1))
                            {
                                let frame = trace.rows.len() - 1;
                                let bytes: Vec<String> = (0..len)
                                    .map(|i| format!("{:02X}", self.read(address.wrapping_add(i))))
                                    .collect();
                                #[allow(clippy::print_stderr)] // diagnostyka na żądanie
                                {
                                    eprintln!("ram {frame} ${address:04X}: {}", bytes.join(" "));
                                }
                            }
                            if let Some((calls, offset, in_random)) = self.interrupted_update_sprites(plan) {
                                trace.sprite_interrupts.push((key, calls, offset, in_random));
                            }
                            if self.interrupted_load_current_map_view(plan) {
                                trace.view_interrupts.push((key, self.view_calls));
                            }
                            if self.interrupted_calc_stat(plan) {
                                trace.stat_interrupts.push((key, self.stat_calls));
                            }
                            if self.interrupted_before_joypad_read(plan) {
                                trace.joypad_interrupts.push(key);
                            }
                            if let Some((add, sub)) = self.interrupted_random(plan, trace.randoms.last()) {
                                trace.random_interrupts.push((key, add, sub));
                            }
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
                Command::Start | Command::StartBattle | Command::StartFull => {
                    self.set_buttons(0);
                    self.wait_for_overworld_loop(plan)?;
                    trace.start_state = plan
                        .start_state
                        .iter()
                        .map(|(name, address)| (name.clone(), self.read(*address)))
                        .collect();
                    self.start_frame = self.frame_no;
                    trace.start_memory = plan
                        .start_memory
                        .iter()
                        .map(|&(address, len)| {
                            let bytes = (0..len).map(|i| self.read(address.wrapping_add(i))).collect();
                            (address, bytes)
                        })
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
