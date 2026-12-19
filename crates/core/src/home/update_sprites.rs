//! `home/update_sprites.asm`: `UpdateSprites`.

use crate::engine::overworld::sprite_collisions::update_sprites_;
use crate::mem::Gb;

/// Aktualizuje sprite'y, jeśli są włączone (`wUpdateSpritesEnabled == 1`).
///
/// # Źródło asm
/// `home/update_sprites.asm` → `UpdateSprites` (`dec a` / `ret nz` / `homecall _UpdateSprites`).
///
/// # Zgodność ze sprzętem
/// Bez klatek; wywołuje [`update_sprites_`].
///
/// # Uproszczenia
/// Brak.
pub fn update_sprites(gb: &mut Gb) {
    if gb.wram.update_sprites_enabled == 1 {
        gb.update_sprites_calls = gb.update_sprites_calls.saturating_add(1);
        update_sprites_(gb);
    }
}

/// `UpdateSprites`, które VBlank może przerwać przed nim albo między sprite'ami (wołane tam, gdzie kod może czekać
/// na klatkę).
///
/// # Źródło asm
/// `home/update_sprites.asm` → `UpdateSprites`; `engine/overworld/sprite_collisions.asm` → `_UpdateSprites`.
///
/// # Zgodność ze sprzętem
/// Gdy praca procesora przekroczy klatkę, VBlank wypada przed kolejnym `UpdateSprites` albo w środku pętli
/// sprite'ów — część sprite'ów jest już przeliczona, reszta po VBlank (z tym samym `Random` w innej kolejności).
///
/// # Uproszczenia
/// Port nie liczy cykli (koszt zależy też od silnika dźwięku w VBlank). W testach zgodności miejsce przerwania
/// pochodzi z golden trace'u ([`Gb::sprite_interrupts`]), w grze — przybliżenie: po `CloseTextDisplay`
/// ([`Gb::frame_full`]) całe `UpdateSprites` zaczyna się po VBlank (D57).
pub async fn update_sprites_split(gb: &mut Gb) {
    if gb.wram.update_sprites_enabled != 1 {
        return;
    }
    let row = gb.trace.as_ref().map_or(usize::MAX, |t| t.rows.len());
    let calls = gb.update_sprites_calls;
    let before = match gb.sprite_interrupts.as_mut() {
        // Emulator zdążył zacząć tylko `calls` wywołań przed VBlank — to wywołanie już po nim.
        Some(list) => take(list, |&(r, c, o, _)| r == row && c == calls && o.is_none()).is_some(),
        None => gb.frame_full,
    };
    if before {
        crate::home::vblank::vblank_interrupt(gb).await;
    }
    gb.update_sprites_calls = gb.update_sprites_calls.saturating_add(1);
    for n in 0..16_u8 {
        let row = gb.trace.as_ref().map_or(usize::MAX, |t| t.rows.len());
        let calls = gb.update_sprites_calls;
        let offset = n << 4;
        let inside = gb
            .sprite_interrupts
            .as_mut()
            .and_then(|list| take(list, |&(r, c, o, _)| r == row && c == calls && o == Some(offset)));
        let base = gb.wram.spr2(offset | crate::hw::sprite2::IMAGE_BASE_OFFSET);
        match inside {
            // Przerwanie w `Random` NPC: VBlank w środku `UpdateNPCSprite`, przed losowaniem kierunku.
            Some((_, _, _, true)) if base > 1 => {
                gb.hram.current_sprite_offset = offset;
                crate::engine::overworld::npc_movement::update_non_player_sprite_split(gb, base, true).await;
            }
            // ETAP R24: VBlank dopiero w `UpdateSpriteImage` (koniec aktualizacji tego sprite'a, po odliczeniu
            // opóźnienia ruchu) — wyrocznia `# pc`.
            // ETAP R25: VBlank po `Random`, w `CanWalkOntoTile`/`TryWalking` (stojący NPC losuje kierunek).
            Some(_)
                if base > 1
                    && oracle(gb).is_some_and(|(label, ..)| {
                        label.starts_with("CanWalkOntoTile") || label.starts_with("TryWalking")
                    }) =>
            {
                gb.hram.current_sprite_offset = offset;
                crate::engine::overworld::npc_movement::update_non_player_sprite_split_after_random(gb, base)
                    .await;
            }
            // ETAP R42: `UpdateSpriteImage` wołane już z `CheckSpriteAvailability.spriteVisible`, przed odliczeniem
            // opóźnienia ruchu — w B nie ma jeszcze stanu ruchu NPC (`ld b, a` w `UpdateNPCSprite`); obrazek liczy
            // się po VBlank jeszcze raz, więc cała aktualizacja wypada po przerwaniu.
            Some(_)
                if oracle(gb).is_some_and(|(label, _, regs)| {
                    label == "UpdateSpriteImage"
                        && regs.is_some_and(|(bc, ..)| {
                            bc.to_be_bytes()[0] != gb.wram.spr1(offset | crate::hw::sprite1::MOVEMENT_STATUS)
                        })
                }) =>
            {
                crate::home::vblank::vblank_interrupt(gb).await;
                crate::engine::overworld::sprite_collisions::update_sprite(gb, n);
            }
            // ETAP R38: albo w `NotYetMoving` tuż przed nim.
            Some(_)
                if oracle(gb)
                    .is_some_and(|(label, ..)| matches!(label, "UpdateSpriteImage" | "NotYetMoving")) =>
            {
                crate::engine::overworld::sprite_collisions::update_sprite(gb, n);
                crate::home::vblank::vblank_interrupt(gb).await;
            }
            Some(_) => {
                crate::home::vblank::vblank_interrupt(gb).await;
                crate::engine::overworld::sprite_collisions::update_sprite(gb, n);
            }
            None => crate::engine::overworld::sprite_collisions::update_sprite(gb, n),
        }
    }
    // ETAP R44: VBlank tuż po `_UpdateSprites` (powrót do `UpdateSprites`, przywracanie banku ROM; Viridian Gym
    // z 10 NPC) — wpis bez sprite'a z liczbą wywołań już po tym; tylko z wyroczni testów.
    if oracle(gb).is_some_and(|(label, ..)| label == "UpdateSprites") && take_vblank_before_next_call(gb) {
        crate::home::vblank::vblank_interrupt(gb).await;
    }
}

/// Czy VBlank wypada przed następnym `UpdateSprites` w innym miejscu niż samo `UpdateSprites` (np. pod koniec długiej
/// kopii `wTileMap`); zużywa wpis z golden trace'u ([`Gb::sprite_interrupts`]).
///
/// # Uproszczenia
/// Tylko w testach zgodności (w grze port nie liczy cykli — `false`, D57).
pub fn take_vblank_before_next_call(gb: &mut Gb) -> bool {
    let row = gb.trace.as_ref().map_or(usize::MAX, |t| t.rows.len());
    let calls = gb.update_sprites_calls;
    gb.sprite_interrupts
        .as_mut()
        .and_then(|list| take(list, |&(r, c, o, _)| r == row && c == calls && o.is_none()))
        .is_some()
}

/// Wpis przerwania z golden trace'u.
type Interrupt = crate::golden::SpriteInterrupt;

/// Usuwa z listy pierwszy wpis spełniający `matches` i go zwraca.
fn take(list: &mut Vec<Interrupt>, matches: impl Fn(&Interrupt) -> bool) -> Option<Interrupt> {
    list.iter().position(matches).map(|i| list.remove(i))
}

/// VBlank w środku długiej pracy poza `UpdateSprites` (ETAP R9a): w testach zgodności — gdy golden trace ma w tej
/// klatce wpis `# przerwanie K: n` z bieżącą liczbą wywołań `UpdateSprites` (zużywany), w grze — `default`
/// (przybliżenie z trace'u, D63). Miejsce w procedurze wybiera wywołujący (analiza trace'ów).
pub async fn work_vblank(gb: &mut Gb, default: bool) {
    work_vblank_take(gb, default).await;
}

/// [`work_vblank`] w procedurze `label` (etykieta pokered; `X` pasuje też do lokalnych `X.y`): w testach zgodności —
/// tylko gdy trace zapisał w tej klatce VBlank właśnie tam (`# pc K: label`), w grze — `default` (ETAP R9b1, D64).
pub async fn work_vblank_at(gb: &mut Gb, label: &str, default: bool) {
    if label_matches(gb, label, None) {
        work_vblank_take(gb, default).await;
    }
}

/// Jak [`work_vblank_at`], ale w testach także z wartością rejestru HL przerwanego kodu (np. kafelek w pętli).
pub async fn work_vblank_at_hl(gb: &mut Gb, label: &str, hl: u16, default: bool) {
    if label_matches(gb, label, Some(hl)) {
        work_vblank_take(gb, default).await;
    }
}

/// Jak [`work_vblank_at`], ale w testach z HL przerwanego kodu w zakresie `hl` (np. wskaźnik do tabeli w ROM-ie,
/// trzymany przez całą procedurę).
pub async fn work_vblank_at_hl_in(gb: &mut Gb, label: &str, hl: std::ops::Range<u16>, default: bool) {
    let ok = gb.vblank_labels.as_ref().is_none_or(|labels| {
        let key = usize::try_from(gb.frame).unwrap_or(usize::MAX);
        labels.get(&key).is_some_and(|(name, at)| {
            (name == label || name.strip_prefix(label).is_some_and(|rest| rest.starts_with('.')))
                && hl.contains(at)
        })
    });
    if ok {
        work_vblank_take(gb, default).await;
    }
}

/// VBlank przed znakiem `PlaceString` pod `hl` (ETAP R11): w testach, gdy wyrocznia `# pc` wskazuje `PlaceNextChar…`
/// albo `NextChar` z HL = `hl` (przed `ld [hli], a` tego znaku albo po poprzednim), a przy tekście bez opóźnienia
/// (`no_delay`) także `PrintLetterDelay…`; w grze — bez VBlank.
pub async fn work_vblank_at_place_char(gb: &mut Gb, hl: u16, no_delay: bool) {
    let hit = oracle(gb).is_some_and(|(label, at, _)| {
        at == hl
            && (label == "PlaceNextChar"
                || label.starts_with("PlaceNextChar.")
                || label == "NextChar"
                || (no_delay && (label == "PrintLetterDelay" || label.starts_with("PrintLetterDelay."))))
    });
    if hit {
        work_vblank_take(gb, false).await;
    }
}

/// `CopyData` `bytes` pod `dest` z możliwym VBlank przed bajtem (ETAP R11): w testach, gdy wyrocznia `# pc` wskazuje
/// `CopyData` — liczba skopiowanych bajtów z rejestru DE i przesunięcia PC (`+2` = po `ld [de], a`, przed `inc de`:
/// bajt pod DE już zapisany); w grze — kopia bez VBlank.
pub async fn copy_data_split(gb: &mut Gb, dest: u16, bytes: &[u8]) {
    copy_data_split_from(gb, None, dest, bytes).await;
}

/// [`copy_data_split`] ze źródłem `src` w ROM-ie (ETAP R12): VBlank tylko, gdy HL przerwanego kodu − skopiowane bajty
/// = `src` (kilka kopii o tym samym celu w jednej klatce, np. nazwy kolejnych ruchów do `wNameBuffer`).
pub async fn copy_data_split_from(gb: &mut Gb, src: Option<u16>, dest: u16, bytes: &[u8]) {
    let written = oracle(gb).and_then(|(label, hl, regs)| {
        let (_, de, offset) = regs?;
        let written = de.wrapping_sub(dest).wrapping_add(u16::from(offset == 2));
        // `+1` = po `ld a, [hli]`, przed `ld [de], a`: HL już o bajt dalej niż zapisane.
        let read = written.wrapping_add(u16::from(offset == 1));
        let src_ok = src.is_none_or(|src| hl.wrapping_sub(read) == src);
        (label == "CopyData" && src_ok).then_some(usize::from(written))
    });
    for (i, &byte) in bytes.iter().enumerate() {
        if written == Some(i) {
            work_vblank_take(gb, false).await;
        }
        gb.w8(dest.wrapping_add(u16::try_from(i).unwrap_or(u16::MAX)), byte);
    }
    // ETAP R12: VBlank także po ostatnim bajcie (DE za kopią, przed `ret`).
    if written == Some(bytes.len()) {
        work_vblank_take(gb, false).await;
    }
}

/// Wartość kolumny `name` golden trace'u w VBlank bieżącej klatki (ETAP R12); poza testami `None`.
#[must_use]
pub fn expected_column(gb: &Gb, name: &str) -> Option<u32> {
    let (columns, rows) = gb.vblank_expected.as_ref()?;
    let column = columns.iter().position(|c| c == name)?;
    let key = usize::try_from(gb.frame).ok()?;
    rows.get(key)?.get(column).copied()
}

/// Czy w testach `hWhoseTurn` portu jest taki, jaki emulator miał w VBlank bieżącej klatki (ETAP R13: ta sama praca
/// — HUD-y, liczba HP — wykonuje się w obu turach); bez trace'u albo kolumny `true`.
#[must_use]
pub fn whose_turn_matches(gb: &Gb) -> bool {
    expected_column(gb, "hWhoseTurn").is_none_or(|want| want == u32::from(gb.r8(crate::ram::H_WHOSE_TURN)))
}

/// Kolumny HUD-u walki porównywane przez [`hud_state_oracle`].
const HUD_COLUMNS: [&str; 7] = [
    "#wTileMap",
    // ETAP R13: HUD-y rysowane dwa razy z rzędu (wiązanie, Bide) różnią się tylko turą.
    "hWhoseTurn",
    "hAutoBGTransferEnabled",
    "wHPBarType",
    "wPlayerHPBarColor",
    "wEnemyHPBarColor",
    "wLowHealthAlarm",
];

/// Czy w testach stan HUD-u portu (`wTileMap`, tura, transfer tła, typ i kolory pasków, alarm) jest teraz dokładnie taki,
/// jaki emulator miał w VBlank bieżącej klatki (ETAP R12); poza testami `false`. Kolumn brakujących w trace'ie nie
/// sprawdza, ale wymaga `#wTileMap`.
#[must_use]
pub fn hud_state_oracle(gb: &Gb) -> bool {
    expected_column(gb, "#wTileMap").is_some()
        && HUD_COLUMNS
            .iter()
            .all(|name| expected_column(gb, name).is_none_or(|want| gb.read_column(name) == Some(want)))
}

/// Rejestry BC i DE oraz przesunięcie PC od etykiety z wyroczni `# pc` (ETAP R11).
pub type OracleRegs = (u16, u16, u16);

/// Wyrocznia `# pc` bieżącej klatki w testach zgodności: etykieta, HL oraz BC, DE i przesunięcie PC od etykiety (od
/// ETAPU R11); poza testami `None`.
#[must_use]
pub fn oracle(gb: &Gb) -> Option<(&str, u16, Option<OracleRegs>)> {
    let key = usize::try_from(gb.frame).unwrap_or(usize::MAX);
    let (label, hl) = gb.vblank_labels.as_ref()?.get(&key)?;
    let regs = gb.vblank_regs.as_ref().and_then(|map| map.get(&key)).copied();
    Some((label.as_str(), *hl, regs))
}

/// Czy wyrocznia `# pc` pozwala na VBlank w `label` (poza testami — zawsze).
fn label_matches(gb: &Gb, label: &str, hl: Option<u16>) -> bool {
    let Some(labels) = gb.vblank_labels.as_ref() else {
        return true;
    };
    let key = usize::try_from(gb.frame).unwrap_or(usize::MAX);
    labels.get(&key).is_some_and(|(name, at)| {
        let name_ok = name == label || name.strip_prefix(label).is_some_and(|rest| rest.starts_with('.'));
        name_ok && hl.is_none_or(|hl| hl == *at)
    })
}

/// VBlank wskazany przez wywołującego z wyroczni (ETAP R44): zużywa wpis „# przerwanie” tej klatki (jak
/// [`work_vblank_at`]), a bez wpisów przerwań — VBlank od razu.
pub async fn work_vblank_take_now(gb: &mut Gb) {
    work_vblank_take(gb, true).await;
}

/// Wspólna część [`work_vblank`] i [`work_vblank_at`].
async fn work_vblank_take(gb: &mut Gb, default: bool) {
    let take = if gb.sprite_interrupts.is_some() {
        take_vblank_before_next_call(gb)
    } else {
        default
    };
    if take {
        crate::home::vblank::vblank_interrupt(gb).await;
    }
}
