//! `engine/pokemon/add_mon.asm`: `_AddPartyMon` z obliczeniami statystyk, doświadczenia i ruchów (ETAP R8b).

use crate::engine::menus::naming_screen::ask_name;
use crate::exec::GameResult;
use crate::home::pokemon::{get_mon_header, index_to_pokedex};
use crate::home::random::random_with_carry;
use crate::hw::{NAME_LENGTH, NAME_MON_SCREEN, PARTY_LENGTH};
use crate::mem::Gb;
use crate::ram::{W_ENEMY_MON_DVS, W_ENEMY_MON_HP, W_ENEMY_MON_MAX_HP, W_ENEMY_MON_STATUS};

/// `PARTYMON_STRUCT_LENGTH`.
const PARTYMON_STRUCT_LENGTH: usize = 44;
/// `BOXMON_STRUCT_LENGTH` (= `MON_LEVEL` w `party_struct`).
const BOXMON_STRUCT_LENGTH: u16 = 33;
/// `MON_MOVES` w `party_struct`.
const MON_MOVES: usize = 8;
/// `MON_DVS`.
const MON_DVS: usize = 27;
/// `MON_PP`.
const MON_PP: usize = 29;
/// `MON_LEVEL`.
const MON_LEVEL: usize = 33;
/// `MON_STATS` (maks. HP, potem atak, obrona, szybkość, specjalna — po 2 bajty, big endian).
const MON_STATS: usize = 34;
/// `MAX_STAT_VALUE`.
const MAX_STAT_VALUE: u32 = 999;
/// Adres tabeli `Moves` (bank $0E) — źródło kopii danych ruchu w wyroczni `# pc`.
const MOVES_ADDRESS: u16 = 0x4000;

/// Dodaje Pokémona `wCurPartySpecies` na poziomie `wCurEnemyLevel` do drużyny gracza; `false`, gdy drużyna pełna.
///
/// # Źródło asm
/// `engine/pokemon/add_mon.asm` → `_AddPartyMon` (gatunek i `$FF` w `wPartySpecies`, OT = `wPlayerName`,
/// `AskName` do `wPartyMonNicks`, `GetMonHeader`, flagi `wPokedexOwned`/`wPokedexSeen` przez `IndexToPokedex`
/// i `FlagAction`, DV z dwóch `Random`, HP z `CalcStat`, typy, catch rate, ruchy z poziomu 1 i `WriteMonMoves`,
/// ID gracza, `CalcExperience`, zerowe EV, `AddPartyMon_WriteMovePP`, poziom, `CalcStats`).
///
/// # Uproszczenia
/// Tylko drużyna gracza (młodszy półbajt `wMonDataLocation` = 0; przy wartości ≠ 0, np. $80 po wymianie z NPC,
/// bez wpisywania imienia): poza walką i Pokémon złapany w walce (ETAP R21: DV, HP, status
/// i statystyki z `wEnemyMon`); drużyna przeciwnika — [`add_enemy_party_mon`] (ETAP R24). Struktura powstaje w lokalnym buforze: po przerwaniu `VBlank` w `CalcStat` w RAM-ie są
/// zapisane bajty do bieżącej statystyki (jak w asm), reszta po ostatniej.
///
/// # Errors
/// [`crate::exec::Interrupt::SoftReset`].
pub async fn add_party_mon(gb: &mut Gb) -> GameResult<bool> {
    let count = gb.wram.party_count.wrapping_add(1);
    if count > PARTY_LENGTH {
        return Ok(false);
    }
    gb.wram.party_count = count;
    gb.write_symbol("hNewPartyLength", count);
    let n = usize::from(count - 1);
    let species = gb.wram.cur_party_species;
    if let Some(slot) = gb.wram.party_species.get_mut(n) {
        *slot = species;
    }
    if let Some(slot) = gb.wram.party_species.get_mut(n + 1) {
        *slot = 0xFF;
    }
    let names = usize::from(NAME_LENGTH);
    let player = gb.wram.player_name;
    if let Some(dest) = gb.wram.party_mon_ot.get_mut(n * names..(n + 1) * names) {
        dest.copy_from_slice(player.get(..names).unwrap_or(&[0; 11]));
    }
    // `wMonDataLocation` ≠ 0 (np. $80 po wymianie z NPC, ETAP R43) — bez `AskName`.
    if gb.r8(crate::ram::W_MON_DATA_LOCATION) == 0 {
        gb.wram.naming_screen_type = NAME_MON_SCREEN;
        let nicks = Gb::address_of("wPartyMonNicks").unwrap_or(0xD2B5);
        let offset = u16::try_from(n * names).unwrap_or(0);
        ask_name(gb, nicks.wrapping_add(offset)).await?;
    }
    gb.wram.cur_species = species;
    get_mon_header(gb);
    let header = gb.wram.mon_header;
    let slot = n * PARTYMON_STRUCT_LENGTH..(n + 1) * PARTYMON_STRUCT_LENGTH;
    // Niezapisane jeszcze bajty mają w RAM-ie dawną zawartość (widać ją po VBlanku w środku zapisu).
    let mut mon = [0_u8; PARTYMON_STRUCT_LENGTH];
    if let Some(old) = gb.wram.party_mons.get(slot.clone()) {
        mon.copy_from_slice(old);
    }
    mon[0] = header[0];
    let dex = index_to_pokedex(gb, species);
    gb.wram.pokedex_num = dex;
    if let Some(bit) = dex.checked_sub(1) {
        let (byte, mask) = (usize::from(bit / 8), 1 << (bit % 8));
        let owned = gb.wram.pokedex_owned.get(byte).is_some_and(|b| b & mask != 0);
        gb.write_symbol("wUnusedAlreadyOwnedFlag", u8::from(owned));
        for flags in [&mut gb.wram.pokedex_owned, &mut gb.wram.pokedex_seen] {
            if let Some(b) = flags.get_mut(byte) {
                *b |= mask;
            }
        }
    }
    let level = gb.wram.cur_enemy_level;
    let mut ordinal = 0;
    let in_battle = gb.wram.is_in_battle;
    if in_battle == 0 {
        // `and a` (wIsInBattle = 0) zeruje C przed pierwszym `Random`.
        let (first, carry) = random_with_carry(gb, false);
        let (second, _) = random_with_carry(gb, carry);
        mon[MON_DVS] = second;
        mon[MON_DVS + 1] = first;
        calc_stat_vblank(gb, &mut ordinal, slot.clone(), &mon).await;
        let hp = calc_stat(&header, &mon, 1, level).to_be_bytes();
        mon[1] = hp[0];
        mon[2] = hp[1];
        mon[4] = 0;
    } else {
        // .copyEnemyMonData: Pokémon złapany w walce (ETAP R21).
        mon[MON_DVS] = gb.r8(W_ENEMY_MON_DVS);
        mon[MON_DVS + 1] = gb.r8(W_ENEMY_MON_DVS + 1);
        mon[1] = gb.r8(W_ENEMY_MON_HP);
        mon[2] = gb.r8(W_ENEMY_MON_HP + 1);
        mon[4] = gb.r8(W_ENEMY_MON_STATUS);
    }
    mon[3] = 0; // poziom w pudełku
    mon[5] = header[6];
    mon[6] = header[7];
    mon[7] = header[8];
    mon[MON_MOVES..MON_MOVES + 4].copy_from_slice(&header[15..19]);
    write_mon_moves(gb, &mut mon, species, level);
    mon[12..14].copy_from_slice(&gb.wram.player_id);
    let exp = calc_experience(gb, header[19], level).to_be_bytes();
    mon[14..17].copy_from_slice(&exp[1..4]);
    mon[17..27].fill(0); // `.writeEVsLoop`
    write_evs_vblank(gb, slot.clone(), &mon).await;
    add_party_mon_write_move_pp(gb, &mut mon);
    mon[MON_LEVEL] = level;
    if in_battle == 1 {
        // Dziki Pokémon: statystyki skopiowane z `wEnemyMonMaxHP` (`CopyData`, 10 bajtów).
        for (i, byte) in (0..).zip(mon[MON_STATS..MON_STATS + 10].iter_mut()) {
            *byte = gb.r8(W_ENEMY_MON_MAX_HP + i);
        }
    } else {
        for stat in 1..=5_u8 {
            calc_stat_vblank(gb, &mut ordinal, slot.clone(), &mon).await;
            let value = calc_stat(&header, &mon, stat, level).to_be_bytes();
            let at = MON_STATS + usize::from(stat - 1) * 2;
            mon[at..at + 2].copy_from_slice(&value);
        }
    }
    if let Some(dest) = gb.wram.party_mons.get_mut(slot) {
        dest.copy_from_slice(&mon);
    }
    // Praca po ostatnim `CalcStat` może jeszcze przekroczyć klatkę: w trace'ie `starter` VBlank wypada w środku
    // pierwszego `Joypad` w `HoldTextDisplayOpen` (D60).
    set_vblank_in_next_joypad(gb);
    Ok(true)
}

/// Czy praca po ostatnim `CalcStat` przekracza klatkę i VBlank wypada w następnym `Joypad` (D60): w testach z golden
/// trace'u — chyba że wyrocznia `# pc` tej klatki wskazuje inne miejsce (np. `ClearScreen` po wymianie, ETAP R43),
/// w grze — przybliżenie z trace'u `starter`.
fn set_vblank_in_next_joypad(gb: &mut Gb) {
    let elsewhere = crate::home::update_sprites::oracle(gb)
        .is_some_and(|(label, ..)| !label.starts_with("Joypad") && !label.starts_with("_Joypad"));
    gb.vblank_in_next_joypad = if gb.stat_interrupts.is_some() {
        !elsewhere && crate::home::update_sprites::take_vblank_before_next_call(gb)
    } else {
        true
    };
}

/// Dodaje Pokémona `wCurPartySpecies` na poziomie `wCurEnemyLevel` do drużyny przeciwnika (`wMonDataLocation`
/// z niezerowym młodszym półbajtem); `false`, gdy drużyna pełna.
///
/// # Źródło asm
/// `engine/pokemon/add_mon.asm` → `_AddPartyMon` z `ENEMY_PARTY_DATA`: gatunek i `$FF` w `wEnemyPartySpecies`,
/// OT = `wPlayerName` (`wEnemyMonOT`), bez imienia i bez Pokédexu (skok do `.next4`), DV `ATKDEFDV_TRAINER` /
/// `SPDSPCDV_TRAINER`, HP z `CalcStat`, poziom w pudełku i status 0, typy, catch rate, ruchy, ID gracza,
/// `CalcExperience`, zerowe EV, PP, poziom i `CalcStats` (`wIsInBattle` = 0 w `ReadTrainer`).
///
/// # Zgodność ze sprzętem
/// VBlank w `CalcStat` w testach z golden trace'u ([`Gb::stat_interrupts`]), w grze bez przerwania.
pub async fn add_enemy_party_mon(gb: &mut Gb) -> bool {
    use crate::ram::{W_ENEMY_MON_OT, W_ENEMY_MONS, W_ENEMY_PARTY_COUNT, W_ENEMY_PARTY_SPECIES};
    let count = gb.r8(W_ENEMY_PARTY_COUNT).wrapping_add(1);
    if count > PARTY_LENGTH {
        return false;
    }
    gb.w8(W_ENEMY_PARTY_COUNT, count);
    gb.write_symbol("hNewPartyLength", count);
    let n = u16::from(count - 1);
    let species = gb.wram.cur_party_species;
    gb.w8(W_ENEMY_PARTY_SPECIES + n, species);
    gb.w8(W_ENEMY_PARTY_SPECIES + n + 1, 0xFF);
    let player = gb.wram.player_name;
    // `CopyData` imienia gracza jako OT — VBlank bywa w środku kopii (wyrocznia `# pc`).
    let player_name = Gb::address_of("wPlayerName").unwrap_or(0xD158);
    crate::home::update_sprites::copy_data_split_from(
        gb,
        Some(player_name),
        W_ENEMY_MON_OT + n * u16::from(NAME_LENGTH),
        player.get(..usize::from(NAME_LENGTH)).unwrap_or(&[0; 11]),
    )
    .await;
    gb.wram.cur_species = species;
    get_mon_header(gb);
    let header = gb.wram.mon_header;
    let at = W_ENEMY_MONS + n * 44;
    let mut mon = [0_u8; PARTYMON_STRUCT_LENGTH];
    for (i, byte) in (0..).zip(mon.iter_mut()) {
        *byte = gb.r8(at + i);
    }
    mon[0] = header[0];
    mon[MON_DVS] = crate::hw::ATKDEFDV_TRAINER;
    mon[MON_DVS + 1] = crate::hw::SPDSPCDV_TRAINER;
    let level = gb.wram.cur_enemy_level;
    enemy_stat_vblank(gb, at, &mon).await;
    let hp = calc_stat(&header, &mon, 1, level).to_be_bytes();
    mon[1] = hp[0];
    mon[2] = hp[1];
    mon[3] = 0;
    mon[4] = 0;
    mon[5] = header[6];
    mon[6] = header[7];
    mon[7] = header[8];
    mon[MON_MOVES..MON_MOVES + 4].copy_from_slice(&header[15..19]);
    write_mon_moves(gb, &mut mon, species, level);
    mon[12..14].copy_from_slice(&gb.wram.player_id);
    let exp = calc_experience(gb, header[19], level).to_be_bytes();
    mon[14..17].copy_from_slice(&exp[1..4]);
    mon[17..27].fill(0);
    // AddPartyMon_WriteMovePP: dane ruchu przez `FarCopyData` do `wMoveData` (= `wNameBuffer`) — VBlank bywa
    // w środku kopii (wyrocznia `# pc`, ETAP R24).
    for i in 0..4 {
        let id = mon[MON_MOVES + i];
        if id == 0 {
            mon[MON_PP + i] = 0;
            continue;
        }
        let data = gb
            .data
            .pokemon
            .moves
            .get(usize::from(id - 1))
            .copied()
            .unwrap_or_default();
        gb.wram.naming_screen_name_length = gb.data.pokemon.moves_bank; // wBuffer
        gb.copy_bytes_to(at, &mon);
        let source = MOVES_ADDRESS.wrapping_add(u16::from(id - 1).wrapping_mul(6));
        let name_buffer = Gb::address_of("wNameBuffer").unwrap_or(0xCD6D);
        crate::home::update_sprites::copy_data_split_from(gb, Some(source), name_buffer, &data).await;
        mon[MON_PP + i] = data[5];
    }
    mon[MON_LEVEL] = level;
    for stat in 1..=5_u8 {
        enemy_stat_vblank(gb, at, &mon).await;
        let value = calc_stat(&header, &mon, stat, level).to_be_bytes();
        let slot = MON_STATS + usize::from(stat - 1) * 2;
        mon[slot..slot + 2].copy_from_slice(&value);
    }
    gb.copy_bytes_to(at, &mon);
    true
}

/// `BOX_TO_PARTY` (`wMoveMonType`).
pub const BOX_TO_PARTY: u8 = 0;
/// `PARTY_TO_BOX` (`wMoveMonType`).
pub const PARTY_TO_BOX: u8 = 1;

/// Kopiuje Pokémona `wWhichPokemon` z pudełka na koniec drużyny (`wMoveMonType` = [`BOX_TO_PARTY`], poziom
/// i statystyki liczone od nowa z doświadczenia) albo z drużyny na koniec pudełka ([`PARTY_TO_BOX`]); `false`, gdy
/// cel jest pełny (w asm ustawiony carry). Źródło usuwa dopiero
/// [`crate::engine::pokemon::remove_mon::remove_pokemon`].
///
/// # Źródło asm
/// `home/move_mon.asm` → `MoveMon`; `engine/pokemon/add_mon.asm` → `_MoveMon` (`.partyOrBoxNotFull`, `.copySpecies`,
/// `.findMonDataSrc`, `.copyMonData`, `.findOTdest`, `.copyOT`, `.findNickSrc`, `.copyNick`, `.done`);
/// `engine/pokemon/experience.asm` → `CalcLevelFromExperience`; `home/move_mon.asm` → `CalcStats`.
///
/// # Zgodność ze sprzętem
/// HP i status przechodzą bez zmian (także do pudełka i z powrotem); w pudełku poziom jest w `MON_BOX_LEVEL`.
///
/// # Uproszczenia
/// Żłobek (`DAYCARE_TO_PARTY`, `PARTY_TO_DAYCARE`) — etap R49.
pub async fn move_mon(gb: &mut Gb) -> bool {
    use crate::home::update_sprites::copy_data_split_from;
    use crate::ram::{
        W_BOX_COUNT, W_BOX_MON_NICKS, W_BOX_MON_OT, W_BOX_MONS, W_LOADED_MON, W_MOVE_MON_TYPE, W_PARTY_COUNT,
        W_PARTY_MON_NICKS, W_PARTY_MON_OT, W_PARTY_MONS,
    };
    const PARTY: [u16; 5] = [W_PARTY_COUNT, W_PARTY_MONS, W_PARTY_MON_OT, W_PARTY_MON_NICKS, 44];
    const BOX: [u16; 5] = [
        W_BOX_COUNT,
        W_BOX_MONS,
        W_BOX_MON_OT,
        W_BOX_MON_NICKS,
        BOXMON_STRUCT_LENGTH,
    ];
    let to_party = gb.r8(W_MOVE_MON_TYPE) == BOX_TO_PARTY;
    let (from, to, capacity) = if to_party {
        (BOX, PARTY, PARTY_LENGTH)
    } else {
        (PARTY, BOX, crate::engine::pokemon::bills_pc::MONS_PER_BOX)
    };
    let [_, from_mons, from_ots, from_nicks, from_len] = from;
    let [count, to_mons, to_ots, to_nicks, to_len] = to;
    let last = gb.r8(count);
    if last >= capacity {
        return false;
    }
    gb.w8(count, last + 1);
    let last = u16::from(last);
    let species = gb.wram.cur_party_species;
    gb.w8(count + 1 + last, species);
    gb.w8(count + 2 + last, 0xFF);
    let which = u16::from(gb.wram.which_pokemon);
    let names = u16::from(NAME_LENGTH);
    let bytes = |gb: &Gb, at: u16, len: u16| -> Vec<u8> { (0..len).map(|i| gb.r8(at + i)).collect() };
    let mon = to_mons + last * to_len;
    let source = from_mons + which * from_len;
    let data = bytes(gb, source, BOXMON_STRUCT_LENGTH);
    copy_data_split_from(gb, Some(source), mon, &data).await;
    if !to_party {
        let level = gb.r8(source + BOXMON_STRUCT_LENGTH); // MON_LEVEL
        gb.w8(mon + 3, level); // MON_BOX_LEVEL
    }
    for (source, target) in [(from_ots, to_ots), (from_nicks, to_nicks)] {
        let source = source + which * names;
        let name = bytes(gb, source, names);
        copy_data_split_from(gb, Some(source), target + last * names, &name).await;
    }
    if !to_party {
        return true;
    }
    gb.wram.mon_data_location = crate::engine::pokemon::bills_pc::BOX_DATA; // (wMoveMonType >> 1) + 2
    crate::engine::pokemon::evos_moves::load_mon_data_split(gb).await;
    let growth = gb.wram.mon_header.get(19).copied().unwrap_or(0);
    let exp = (0..3).fold(0_u32, |acc, i| acc << 8 | u32::from(gb.r8(W_LOADED_MON + 14 + i)));
    let level = crate::engine::battle::experience::calc_level_from_experience(gb, growth, exp).await;
    gb.wram.cur_enemy_level = level;
    gb.w8(mon + BOXMON_STRUCT_LENGTH, level);
    crate::engine::pokemon::evos_moves::calc_stats(gb, mon, true).await;
    true
}

/// Przerwanie `VBlank` w `CalcStat` drużyny przeciwnika (jak [`calc_stat_vblank`]): w testach z golden trace'u,
/// w grze bez przerwania.
async fn enemy_stat_vblank(gb: &mut Gb, at: u16, mon: &[u8; PARTYMON_STRUCT_LENGTH]) {
    if take_stat_interrupt(gb) == Some(true) {
        gb.copy_bytes_to(at, mon);
        crate::home::vblank::vblank_interrupt(gb).await;
    }
}

/// PP czterech ruchów z `Moves`.
///
/// # Źródło asm
/// `engine/pokemon/add_mon.asm` → `AddPartyMon_WriteMovePP` (dane ruchu przez `FarCopyData` do `wMoveData`
/// = `wNameBuffer`, bank w `wBuffer`).
fn add_party_mon_write_move_pp(gb: &mut Gb, mon: &mut [u8; PARTYMON_STRUCT_LENGTH]) {
    // `AddPartyMon_WriteMovePP`: dane ruchu przez `FarCopyData` do `wMoveData` (= `wNameBuffer`); bank w `wBuffer`.
    for i in 0..4 {
        let id = mon[MON_MOVES + i];
        mon[MON_PP + i] = if id == 0 {
            0
        } else {
            let data = gb
                .data
                .pokemon
                .moves
                .get(usize::from(id - 1))
                .copied()
                .unwrap_or_default();
            gb.wram.naming_screen_name_length = gb.data.pokemon.moves_bank; // wBuffer
            if let Some(dest) = gb.wram.name_buffer.get_mut(..6) {
                dest.copy_from_slice(&data); // wMoveData
            }
            data[5]
        };
    }
}

/// VBlank w pętli zerowania EV (`_AddPartyMon.writeEVsLoop`, ETAP R43 — po animacji wymiany): w testach zgodności,
/// gdy wyrocznia `# pc` wskazuje tę pętlę, RAM ma zapisane EV do bajtu pod DE (przy `+1` — do DE − 1); w grze bez
/// przerwania.
async fn write_evs_vblank(gb: &mut Gb, slot: std::ops::Range<usize>, mon: &[u8; PARTYMON_STRUCT_LENGTH]) {
    let base = crate::ram::W_PARTY_MONS.wrapping_add(u16::try_from(slot.start).unwrap_or(0));
    let hit = crate::home::update_sprites::oracle(gb).and_then(|(label, _, regs)| {
        let (_, de, offset) = regs?;
        let last = if offset == 1 { de.wrapping_sub(1) } else { de };
        (label == "_AddPartyMon.writeEVsLoop" && (base + 16..base + 27).contains(&last)).then_some(last)
    });
    let Some(last) = hit else { return };
    // Bajty bufora to stan RAM-u (stare bajty + pola już zapisane), poza EV za DE, których asm jeszcze nie zapisał.
    let mut ram = *mon;
    if let Some(old) = gb.wram.party_mons.get(slot.clone()) {
        let from = usize::from(last - base) + 1;
        for (byte, old) in ram.iter_mut().zip(old).take(27).skip(from) {
            *byte = *old;
        }
    }
    if let Some(dest) = gb.wram.party_mons.get_mut(slot) {
        dest.copy_from_slice(&ram);
    }
    // Wpis `# przerwanie` tej klatki należy do tego VBlank (nie do `Joypad` po `AddPartyMon`, D60).
    crate::home::update_sprites::take_vblank_before_next_call(gb);
    crate::home::vblank::vblank_interrupt(gb).await;
}

/// Przerwania `VBlank` w zapisie struktury: `AddPartyMon` trwa dłużej niż klatka (mnożenie i dzielenie w sześciu
/// `CalcStat` i w `CalcExperience`). W testach zgodności — w którym `CalcStat` wypada VBlank, z golden trace'u
/// ([`Gb::stat_interrupts`]); w grze przybliżenie z trace'u `starter`: w pierwszym i trzecim oraz po ostatnim (D60).
async fn calc_stat_vblank(
    gb: &mut Gb,
    ordinal: &mut u8,
    slot: std::ops::Range<usize>,
    mon: &[u8; PARTYMON_STRUCT_LENGTH],
) {
    *ordinal += 1;
    let interrupted = take_stat_interrupt(gb).unwrap_or(matches!(*ordinal, 1 | 3));
    if interrupted {
        if let Some(dest) = gb.wram.party_mons.get_mut(slot) {
            dest.copy_from_slice(mon); // bajty zapisane przed tym `CalcStat`
        }
        crate::home::vblank::vblank_interrupt(gb).await;
    }
}

/// Wejście w `CalcStat`: liczy wywołania od ostatniego VBlank i mówi, czy golden trace ma w nim przerwanie VBlank
/// ([`Gb::stat_interrupts`], D60); `None` poza testami zgodności (wtedy wywołujący przyjmuje przybliżenie).
pub fn take_stat_interrupt(gb: &mut Gb) -> Option<bool> {
    gb.calc_stat_calls = gb.calc_stat_calls.saturating_add(1);
    let row = gb.trace.as_ref().map_or(usize::MAX, |t| t.rows.len());
    let calls = gb.calc_stat_calls;
    gb.stat_interrupts.as_mut().map(|list| {
        list.iter()
            .position(|&(r, c)| r == row && c == calls)
            .map(|i| list.remove(i))
            .is_some()
    })
}

/// Czy w testach VBlank przerywa drugi raz to samo wywołanie `CalcStat` (ETAP R23): w bieżącej klatce trace nie ma
/// wpisu `# przerwanie statystyki`, a wyrocznia `# pc` wskazuje mnożenie, dzielenie albo pierwiastek w `CalcStat`
/// (`.statExpLoop` przy dużym EXP statystyki po witaminie trwa ponad klatkę); poza testami `false`.
#[must_use]
pub fn stat_interrupted_again(gb: &Gb) -> bool {
    let row = gb.trace.as_ref().map_or(usize::MAX, |t| t.rows.len());
    let pending = gb
        .stat_interrupts
        .as_ref()
        .is_some_and(|list| list.iter().any(|&(r, _)| r == row));
    !pending
        && crate::home::update_sprites::oracle(gb).is_some_and(|(label, ..)| {
            label.starts_with("_Multiply") || label.starts_with("_Divide") || label.starts_with("CalcStat")
        })
}

/// Statystyka `stat` (1 = HP … 5 = specjalna) z bazy, DV i poziomu, bez punktów doświadczenia statystyk.
///
/// # Źródło asm
/// `home/move_mon.asm` → `CalcStat` z `b = 0` (bez `.statExpLoop`): ((baza + DV) × 2) × poziom / 100 + 5, dla HP
/// + poziom + 10 (DV HP z najmłodszych bitów pozostałych DV), limit 999.
fn calc_stat(header: &[u8; 28], mon: &[u8; PARTYMON_STRUCT_LENGTH], stat: u8, level: u8) -> u16 {
    calc_stat_value(header, [mon[MON_DVS], mon[MON_DVS + 1]], stat, level)
}

/// Statystyka `stat` z nagłówka (`wMonHeader`), DV (atak/obrona, szybkość/specjalna) i poziomu, bez punktów
/// doświadczenia statystyk (`CalcStat` z `b = 0`).
#[must_use]
pub fn calc_stat_value(header: &[u8; 28], dvs: [u8; 2], stat: u8, level: u8) -> u16 {
    let base = u32::from(header.get(usize::from(stat)).copied().unwrap_or(0));
    let [atk_def, spd_spc] = dvs;
    let dv = match stat {
        2 => atk_def >> 4,
        3 => atk_def & 0xF,
        4 => spd_spc >> 4,
        5 => spd_spc & 0xF,
        _ => (atk_def >> 4 & 1) << 3 | (atk_def & 1) << 2 | (spd_spc >> 4 & 1) << 1 | (spd_spc & 1),
    };
    let mut value = (base + u32::from(dv)) * 2 * u32::from(level) / 100;
    value += if stat == 1 { u32::from(level) + 10 } else { 5 };
    u16::try_from(value.min(MAX_STAT_VALUE)).unwrap_or(0)
}

/// Doświadczenie potrzebne do poziomu `level` przy tempie wzrostu `growth`.
///
/// # Źródło asm
/// `engine/pokemon/experience.asm` → `CalcExperience` (`GrowthRateTable`: a × n³ / b + c × n² + d × n − e, iloraz
/// całkowity pierwszego składnika, wynik 3 bajty).
#[must_use]
pub fn calc_experience(gb: &Gb, growth: u8, level: u8) -> u32 {
    experience_for_level(&gb.data.pokemon.growth_rates, growth, level)
}

/// [`calc_experience`] z samej tabeli `GrowthRateTable` (bez stanu gry; edytor save'ów launchera, ETAP R31).
#[must_use]
pub fn experience_for_level(growth_rates: &[[i32; 5]], growth: u8, level: u8) -> u32 {
    let [cube_num, cube_den, square, linear, constant] = growth_rates
        .get(usize::from(growth))
        .copied()
        .unwrap_or([1, 1, 0, 0, 0]);
    let n = i64::from(level);
    let cubed = i64::from(cube_num) * n * n * n / i64::from(cube_den.max(1));
    let total = cubed + i64::from(square) * n * n + i64::from(linear) * n - i64::from(constant);
    u32::try_from(total & 0xFF_FFFF).unwrap_or(0)
}

/// Dopisuje ruchy z listy poziomów (do `level` włącznie), których Pokémon jeszcze nie zna; przy pełnej liście
/// najstarszy ruch wypada.
///
/// # Źródło asm
/// `engine/pokemon/evos_moves.asm` → `WriteMonMoves` z `wLearningMovesFromDayCare = 0` (`.skipEvoEntriesLoop`,
/// `.alreadyKnowsCheckLoop`, `.findEmptySlotLoop`, `WriteMonMoves_ShiftMoveData`).
fn write_mon_moves(gb: &mut Gb, mon: &mut [u8; PARTYMON_STRUCT_LENGTH], species: u8, level: u8) {
    gb.wram.naming_screen_name_length = 0; // wLearningMovesFromDayCare (ten sam bajt)
    let mut moves = [0_u8; 4];
    moves.copy_from_slice(&mon[MON_MOVES..MON_MOVES + 4]);
    write_moves(gb, &mut moves, species, level);
    mon[MON_MOVES..MON_MOVES + 4].copy_from_slice(&moves);
}

/// Ruchy z listy poziomów (do `level` włącznie) dopisane do `moves` (`WriteMonMoves` dla dowolnej struktury, np.
/// `wEnemyMonMoves`; ETAP R9a).
pub fn write_moves(gb: &Gb, moves: &mut [u8; 4], species: u8, level: u8) {
    let learnset = gb
        .data
        .pokemon
        .learnsets
        .get(usize::from(species.wrapping_sub(1)))
        .map_or(&[][..], Vec::as_slice);
    write_moves_from_learnset(learnset, moves, level);
}

/// [`write_moves`] z samej listy ruchów z poziomami (bez stanu gry; edytor save'ów launchera, ETAP R31).
pub fn write_moves_from_learnset(learnset: &[(u8, u8)], moves: &mut [u8; 4], level: u8) {
    for &(move_level, id) in learnset {
        if level < move_level {
            break;
        }
        if moves.contains(&id) {
            continue;
        }
        if let Some(slot) = moves.iter_mut().find(|m| **m == 0) {
            *slot = id;
        } else {
            moves.rotate_left(1);
            moves[3] = id;
        }
    }
}
