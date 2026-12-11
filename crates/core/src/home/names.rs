//! `home/names.asm`: `GetMonName` (ETAP R8b); `home/pokemon.asm` → `GetPartyMonName` (ETAP R16).

use crate::hw::ch;
use crate::mem::Gb;

/// Nazwa gatunku `wNamedObjectIndex` do `wNameBuffer` (10 znaków dopełnionych `@` i `@` na końcu).
///
/// # Źródło asm
/// `home/names.asm` → `GetMonName` (`MonsterNames`, `NAME_LENGTH − 1` bajtów, `wNameBuffer + 10 = '@'`).
pub fn get_mon_name(gb: &mut Gb) {
    let index = usize::from(gb.wram.pokedex_num.wrapping_sub(1)); // wNamedObjectIndex
    let name = gb.data.pokemon.names.get(index).cloned().unwrap_or_default();
    let bytes = gb.data.text.encode(&name).unwrap_or_default();
    for (i, slot) in gb.wram.name_buffer.iter_mut().take(11).enumerate() {
        *slot = bytes.get(i).copied().unwrap_or(ch::TERMINATOR);
    }
}

/// [`get_mon_name`] z możliwym VBlank w `AddNTimes` (szukanie wpisu), w `CopyData` i na końcu (wyrocznie `# pc`
/// w testach, w grze bez; ETAP R27 — lista Pokédexu, R28 — koniec procedury); `allow = false` — bez VBlank (wyrocznia wskazuje inne wywołanie).
///
/// # Źródło asm
/// `home/names.asm` → `GetMonName` (`AddNTimes`, `CopyData` `NAME_LENGTH − 1`, `@` w `wNameBuffer + 10`).
pub async fn get_mon_name_split(gb: &mut Gb, allow: bool) {
    if !allow {
        get_mon_name(gb);
        return;
    }
    let index = usize::from(gb.wram.pokedex_num.wrapping_sub(1)); // wNamedObjectIndex
    let name = gb.data.pokemon.names.get(index).cloned().unwrap_or_default();
    let encoded = gb.data.text.encode(&name).unwrap_or_default();
    let bytes: Vec<u8> = (0..10)
        .map(|i| encoded.get(i).copied().unwrap_or(ch::TERMINATOR))
        .collect();
    crate::home::update_sprites::work_vblank_at(gb, "AddNTimes", false).await;
    let buffer = Gb::address_of("wNameBuffer").unwrap_or(0xCD6D);
    crate::home::update_sprites::copy_data_split(gb, buffer, &bytes).await;
    gb.w8(buffer + 10, ch::TERMINATOR);
    // ETAP R28: VBlank na końcu `GetMonName` (po `ld [hl], '@'`, przesunięcie PC ≥ 40).
    let at_end = crate::home::update_sprites::oracle(gb).is_some_and(|(label, _, regs)| {
        label == "GetMonName" && regs.is_some_and(|(_, _, offset)| offset >= 40)
    });
    if at_end {
        crate::home::update_sprites::work_vblank(gb, false).await;
    }
}

/// `GetPartyMonName` z `wPartyMonNicks`: przezwisko Pokémona `which` do `wNameBuffer` (`NAME_LENGTH` bajtów).
///
/// # Źródło asm
/// `home/pokemon.asm` → `GetPartyMonName` (`SkipFixedLengthTextEntries`, `CopyData`).
pub fn get_party_mon_name(gb: &mut Gb, which: u8) {
    let from = crate::ram::W_PARTY_MON_NICKS.wrapping_add(u16::from(which).wrapping_mul(11));
    gb.copy_mem(from, crate::ram::W_NAME_BUFFER, 11);
}

/// `ITEM_NAME` (`wNameListType` przedmiotów).
const ITEM_NAME: u8 = 4;
/// `wNameListType` ($D0B6).
const W_NAME_LIST_TYPE: u16 = 0xD0B6;
/// `wPredefBank` ($D0B7).
const W_PREDEF_BANK: u16 = 0xD0B7;
/// `wUnusedNamePointer` ($CF8D).
const W_UNUSED_NAME_POINTER: u16 = 0xCF8D;
/// `NAME_BUFFER_LENGTH`.
const NAME_BUFFER_LENGTH: usize = 20;

/// Nazwa przedmiotu `wNamedObjectIndex` do `wNameBuffer`: 20 bajtów listy `ItemNames` od tej nazwy (z kolejnymi).
///
/// # Źródło asm
/// `home/names.asm` → `GetItemName` (`wNameListIndex`, `ITEM_NAME`, `BANK(ItemNames)`); `home/names2.asm` →
/// `GetName` (`.otherEntries`, `.nextName`, `CopyData` `NAME_BUFFER_LENGTH`, `.gotPtr`).
///
/// # Uproszczenia
/// Nazwy TM/HM (`GetMachineName`, numer ≥ `HM01`) — kolejne etapy (sklepy, TM): pusty napis. `hSwapTemp`
/// (wskaźnik listy w `GetName`) nie jest zapisywany.
pub fn get_item_name(gb: &mut Gb) {
    let id = gb.r8(crate::ram::W_NAMED_OBJECT_INDEX);
    if id >= crate::engine::items::item_effects::HM01 {
        gb.port.log("[R30] nazwa TM/HM — kolejny etap");
        gb.w8(crate::ram::W_NAME_BUFFER, ch::TERMINATOR);
        return;
    }
    get_item_name_start(gb, id);
    let bytes = item_name_bytes(gb, id);
    gb.copy_bytes_to(crate::ram::W_NAME_BUFFER, &bytes);
    get_item_name_end(gb);
}

/// Początek [`get_item_name`]: zmienne listy nazw (przed przeszukaniem listy).
fn get_item_name_start(gb: &mut Gb, id: u8) {
    gb.w8(crate::ram::W_NAME_LIST_INDEX, id);
    gb.w8(W_NAME_LIST_TYPE, ITEM_NAME);
    let bank = gb.data.battle.items.names_bank;
    gb.w8(W_PREDEF_BANK, bank);
    gb.w8(crate::ram::W_NAMED_OBJECT_INDEX, id); // `GetName`: wNamedObjectIndex = wNameListIndex
}

/// Koniec [`get_item_name`]: `wUnusedNamePointer` (`.gotPtr`).
fn get_item_name_end(gb: &mut Gb) {
    let [lo, hi] = (crate::ram::W_NAME_BUFFER + 20).to_le_bytes();
    gb.w8(W_UNUSED_NAME_POINTER, lo);
    gb.w8(W_UNUSED_NAME_POINTER + 1, hi);
}

/// Adres `ItemNames` w ROM-ie (`$01:472B`, `pokered.sym`) — do rozpoznania kopii nazwy w wyroczni `# pc`.
const ITEM_NAMES_ADDRESS: u16 = 0x472B;

/// [`get_item_name`] z możliwym VBlank (tylko w testach, z wyroczni `# pc`, gdy `allow`): w przeszukiwaniu listy
/// (`GetName.…`, B = numer przedmiotu) albo w `CopyData` nazwy (DE i HL = źródło w `ItemNames`).
///
/// # Źródło asm
/// Jak [`get_item_name`].
pub async fn get_item_name_split(gb: &mut Gb, allow: bool) {
    let id = gb.r8(crate::ram::W_NAMED_OBJECT_INDEX);
    if id >= crate::engine::items::item_effects::HM01 || !allow {
        get_item_name(gb);
        return;
    }
    get_item_name_start(gb, id);
    let searching = crate::home::update_sprites::oracle(gb).is_some_and(|(label, _, regs)| {
        label.starts_with("GetName.") && regs.is_none_or(|(bc, _, _)| bc.to_be_bytes()[0] == id)
    });
    if searching {
        crate::home::update_sprites::work_vblank(gb, false).await;
    }
    let bytes = item_name_bytes(gb, id);
    let before: usize = gb
        .data
        .battle
        .items
        .names
        .iter()
        .take(usize::from(id.wrapping_sub(1)))
        .map(|name| gb.data.text.encode(name).map_or(0, |b| b.len()) + 1)
        .sum();
    let src = ITEM_NAMES_ADDRESS.wrapping_add(u16::try_from(before).unwrap_or(0));
    crate::home::update_sprites::copy_data_split_from(gb, Some(src), crate::ram::W_NAME_BUFFER, &bytes).await;
    get_item_name_end(gb);
}

/// 20 bajtów listy `ItemNames` od nazwy przedmiotu `id` (jak `CopyData` `NAME_BUFFER_LENGTH`).
fn item_name_bytes(gb: &Gb, id: u8) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(NAME_BUFFER_LENGTH);
    let mut index = usize::from(id.wrapping_sub(1));
    while bytes.len() < NAME_BUFFER_LENGTH {
        let Some(name) = gb.data.battle.items.names.get(index) else {
            bytes.push(ch::TERMINATOR);
            continue;
        };
        bytes.extend(gb.data.text.encode(name).unwrap_or_default());
        bytes.push(ch::TERMINATOR);
        index += 1;
    }
    bytes.truncate(NAME_BUFFER_LENGTH);
    bytes
}
