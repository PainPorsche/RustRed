# ETAP R9a — dzikie walki: spotkanie, wejście do walki, ucieczka

Data: 2026-11-29. Decyzje: D63–D65.

## Commity

| Hash | Tytuł |
|---|---|
| `5f82e17` | ETAP R9a: dzikie walki — spotkanie, przejście, wejście do walki i ucieczka |
| (ten commit) | ETAP R9a — dokumentacja |

## Co zrobiono

- **Spotkanie**: `NewBattle` po kroku i po obrocie, `TryDoWildEncounter` (częstość, sloty
  `WildMonEncounterSlotChances`, Repel, budynki), `LoadWildData` przy wczytaniu mapy (z błędem MissingNo. — sloty
  zostają przy częstości 0), `.battleOccurred` i `MapEntryAfterBattle` (rozjaśnienie z bieli).
- **Wejście do walki**: `InitBattle`, `InitBattleVariables`, `LoadEnemyMonData` (DV, statystyki, ruchy z poziomu, PP,
  Pokédex „widziany”), 8 przejść `BattleTransition` (sprawdzone „podwójne koło” z błyskami), kafelki HUD, obrazek
  przeciwnika, wsunięcie sylwetek (efekt rastrowy `rSCX`, głowa gracza ze sprite'ów), obrazek gracza z tyłu
  (`ScaleSpriteByTwo`), krzyk, „Wild X appeared!”, Poké Balle drużyny.
- **Wypuszczenie Pokémona**: zejście gracza, `LoadBattleMonFromParty` (kary za status, premie z odznak), „Go! X!”,
  HUD z paskami HP i liczbami, obrazek z tyłu, animacja „poof” przez ogólny silnik animacji (`PlayAnimation`,
  podanimacje, bloki klatek), wyrastanie z Poké Balla (3×3, 5×5, 7×7), krzyk.
- **Menu walki** FIGHT / PkMn / ITEM / RUN (dwie kolumny, zamiana ITEM ↔ PkMn jak w oryginale), **ucieczka**
  (`TryRunningFromBattle`), `EndOfBattle`, powrót na mapę. FIGHT, PkMn i ITEM — R9b/R9d (zapis w konsoli).
- **Launcher**: etykietki **Dzika walka** (#16) i **Następny dziki** (#18) pod ekranem; prośba przez
  `HostPort::request`, wykonywana przez grę, gdy gracz stoi.
- **Infrastruktura**: adresy zmiennych walki i pamięć zapasowa WRAM/HRAM (D63), czas efektów dźwiękowych
  (`home::audio`), `work_vblank` (D64), `DisplayTextBoxID` z tabel `data/text_boxes.asm`, obrazki wszystkich gatunków
  (przód i tył, Mew z `data/pokemon/mew.asm`).
- **Narzędzia**: `start walka` w skryptach trace'ów (stan startowy z VRAM), `rustred-golden --zrzuty N` (obrazy
  emulatora do `zrzuty/emu/`, poza gitem) i `--ram K1-K2:$ADRES:N`; w teście `RUSTRED_KOLUMNY`/`RUSTRED_KLATKA`.
  Test golden z ustawionym `POKERED_DIR` nie pomija się już po błędzie danych.

## Jak zweryfikowano

| Kontrola | Wynik |
|---|---|
| `cargo test --workspace` (z `POKERED_DIR`, też na czystym klonie pokered) | **199 testów, 0 nieudanych** |
| Golden **dziki_ucieczka** | **1503 klatki**: kroki w trawie, spotkanie (RATTATA 3), przejście, sylwetki, tekst, „Go! CHARMANDER!”, „poof”, menu, RUN, „Got away safely!”, powrót na Route 1 |
| Pozostałe 15 trace'ów | zgodne (`route1` nagrany od nowa: `wGrassRate` w stanie startowym — dane klatek bez zmian) |
| Test narzędzi #16/#18 | „Następny dziki” stawia gracza na trawie, „Dzika walka” prowadzi do menu walki z CHARMANDEREM |
| Okno: zrzuty jasny/ciemny × PL/EN | etykietki w stylu „Pauza”/„Ustawienia”; różnic ze wzorcem brak |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag |

Nie sprawdzono: pozostałych 7 przejść (silniejszy przeciwnik, lochy, trenerzy), wody, Repel, ducha, innych gatunków
niż RATTATA (czasy dekompresji i krzyków), gry w oknie wzrokowo poza zrzutem startowym, Windows/Linux.

## Rozbieżności i uproszczenia

- VBlank w długiej pracy (`work_vblank`): w testach z trace'u, w grze stałe miejsca — może się mylić o klatkę (D64).
- Pętle bez `DelayFrame` bez `PrepareOAMData`: 45 obrotów na klatkę (wcześniej 44; trace'y intro zgodne dla obu).
  W walce emulator ma średnio ok. 44,8 — skrypty wciskają A przed pierwszym zgaszeniem ▼.
- Dźwięk tylko jako czas: `SFX_PRESS_AB` 17 klatek; `SFX_RUN`, `SFX_BALL_POOF` niezmierzone (0).
- Efekty specjalne animacji, dźwięki podanimacji, animacja trafienia — R9c; rzut Poké Ballem — R9d.
- Tolerancja kopii ekranu przerwanej przez VBlank (z R8a) obejmuje też rysowanie w walce (18 klatek trace'u).

## Bezpieczeństwo

Nowych znalezisk nie ma. Nowe parsery (`rustred_asm::battle`, tabele ramek, `# pamiec` w trace'ach) zwracają `Result`,
mają limity (liczba map, slotów, połówek koła, bajtów pamięci startowej 64 KiB) i test `proptest`. Narzędzia
diagnostyczne piszą tylko do `zrzuty/` (poza gitem) i na stderr.
