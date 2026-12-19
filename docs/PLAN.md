# RustRed [Hardware] — plan kroków i stan

Stan na 2026-11-27, sprawdzony w kodzie (`git log`, pliki w `crates/`, `cargo test --workspace` z `POKERED_DIR`:
137 testów, 0 nieudanych; `cargo clippy -D warnings` bez uwag). Postęp i zasady pracy: [PROGRESS.md](PROGRESS.md).

Etapy przygotowawcze (przed krokami 1–12):
- [x] **R0a — Rozpoznanie**: przeczytanie PyRed, pokered, repozytoriów MacPeach i strings_finder, `cybersec.md`;
  szkic planu z pomiarami, inwentarzem, uproszczeniami i modelem zagrożeń (sekcje 0–9 niżej).
- [x] **R0b — Przegląd przycisków launchera**: pytania o każdy przycisk; decyzje w [DECYZJE-MENU.md](DECYZJE-MENU.md).

Numeracja (D71): kroki R1, R2, … R(n) — liczby całkowite, bez liter i podnumerów; podział kroku = kolejny numer
i przesunięcie dalszych o jeden. Dawne R7a–R9b1 zostają w historii. Wydania: [WYDANIE.md](WYDANIE.md).

[NIEPEWNE] Numeracja „12 kroków”: kroki 1–3 pochodzą z promptu właściciela (R1–R3), kroki 4–12 to moja propozycja
kolejności z raportu po R3 (R4–R12); właściciel nie zatwierdził jej formalnie, ale polecił „zacznij etap R4”.

## Kroki

1. [x] **R1 — Szkielet repo i bezpieczeństwo (bez logiki gry).** `git init`, `.gitignore` przed pierwszym `git add`
   (pokered/, ROM-y, `*.sav`, `target/`, zrzuty, katalog referencji, `.DS_Store`, `.idea/`), sprawdzenie `git status`
   i gitleaks; workspace, `rust-toolchain.toml`, lints, `deny.toml`, `SECURITY.md`, `LICENSE` (MIT — tylko kod
   właściciela), README PL/ENG, `CHANGELOG.md`, `docs/` (PLAN, DECYZJE, DECYZJE-MENU, bezpieczeństwo), workflowy CI
   i Dependabot (przygotowane, nieuruchomione). Commit `ETAP R1: …` + `ETAP R1 — dokumentacja`.
   — commity `9fe9121`, `1cd5b24`.
2. [x] **R2 — Fundament sprzętowy.** Zegar 59,7275 kl./s i pętla stałego kroku; model `DelayFrame` z testem liczby
   klatek; joypad 1:1 (`home/joypad.asm`, `engine/joypad.asm`, `home/joypad2.asm`) z testami na sekwencjach wejść;
   pamięć gry (WRAM/HRAM), palety `rBGP`/`rOBP0` + fade'y, `wTileMap`; bezpieczny parser pokered + `proptest`; render
   mapy (np. `PalletTown`, `ViridianCity`) headless do PNG i porównanie z renderem starego projektu oraz z emulatorem
   (zrzuty lokalnie, poza repo); pomiar czasu startu i klatki vs Python.
   — commity `d598f34`, `6aa2b8f`, `dc99355`, `33cb870`.
3. [x] **R3 — Chodzenie klatka w klatkę.** `OverworldLoop`, `AdvancePlayerSprite`, obrót w miejscu, kolizje,
   chodzenie w miejscu, `UpdatePlayerSprite`, trawa zasłaniająca nogi, półki (`HandleLedges`); narzędzie golden trace
   + testy: przejście po Pallet Town i Route 1 ze skryptem wejść, porównanie zmiennych RAM klatka po klatce z emulatorem;
   minimalny launcher: okno, gra na środku, sterowanie z klawiatury (strzałki/WASD, Z/J = A, X/K = B, Enter = START,
   Backspace/prawy Shift = SELECT) i tylko przyciski z R0b, które już działają. Po R3 stop i raport.
   — commity `8fe1693`, `6bd7ef9`, `ad8a749`. Uwaga: egui nie odróżnia prawego Shift — SELECT to każdy Shift.
4. [x] **R4 — Drzwi i przejścia między mapami (dom Reda ↔ Pallet ↔ Route 1), razem z LOKACJAMI.** Warpy (schody,
   drzwi, `LAST_MAP`, krok wyjścia z drzwi), połączenia map, `EnterMap`/`LoadMapData`/`LoadMapHeader`; golden trace'y
   dom Reda i Pallet ↔ Route 1; lista LOKACJI z teleportem w launcherze.
   — commity `3c96dce`, `c0a4e9d`. Zakres opisany w [etapy/ETAP-R4.md](etapy/ETAP-R4.md).
5. [x] **R5 — Tekst, tabliczki, podstawy menu START i przełącznik PAIN/PORSCHE.** (po etapie W — niżej)
   Ramki i drukowanie tekstu 1:1 z asm (`TextBoxBorder`, `PrintText`, `PrintLetterDelay` z TEXT SPEED z `wOptions`,
   migające ▼ z `hDownArrowBlinkCount1/2`), tabliczki (A), podstawy menu START (`HandleMenuInput`).
   **Przełącznik PAIN | PORSCHE** w Ustawieniach (nazwy dokładnie takie, w tej kolejności; domyślnie PORSCHE): na tym
   etapie steruje przyspieszaczem **#24 Szybki tekst** (sam domyślnie wyłączony, włączany przez PORSCHE); każdy
   przyspieszacz da się przełączyć osobno; zatrzask klawiszy nie należy do trybu. Decyzja właściciela 2026-11-27.
6. [x] **R6 — NPC (ruch losowy).** `UpdateNPCSprite`, `TryWalking`, kolizje i limit oddalenia (z błędami oryginału),
   obiekty przełączane, rozmowa z NPC; karta stanu gry i LOKACJE bez zmian. Ruch skryptowy przeniesiony do R8 (D45).
7. **R7 — Intro** (podział na R7a/R7b — decyzja właściciela, D48). Start „Odpal grę” od ekranu copyright jak w PyRed.
   - [x] **R7a — Włączenie konsoli, intro, tytuł, menu główne.** `Init`, `LoadSGB` (DMG), copyright, logo Game Freak ze
     spadającą gwiazdą, walka Nidorino z Gengarem, ekran tytułowy, menu główne bez zapisu (NEW GAME / OPTION); golden
     od włączenia konsoli. — commity `d129932` + dokumentacja, raport [etapy/ETAP-R7a.md](etapy/ETAP-R7a.md).
   - [x] **R7b — Przemowa Oaka i imiona.** `StartNewGame`, `OakSpeech`, `FadeInIntroPic`, `MovePicLeft`, wybór imion
     (RED/ASH/JACK, BLUE/GARY/JOHN), ekran wpisywania imienia, zmniejszenie Reda i wejście do pokoju (zastępuje most
     `init_new_game` w launcherze). — commity `cb4b9f4` + dokumentacja, raport [etapy/ETAP-R7b.md](etapy/ETAP-R7b.md).
8. **R8 — Fabuła Pallet i laboratorium Oaka** (podział na R8a/R8b/R8c i stop przed walką z rywalem — decyzja
   właściciela, D59).
   - [x] **R8a — Oak prowadzi do laboratorium.** Skrypt Pallet Town, ruch skryptowy NPC (`MoveSprite`,
     `DoScriptedNPCMovement`, D45), `FindPathToPlayer`, dymek „!”, laboratorium do mowy o wyborze Pokémona. — commity
     `ff3554f` + dokumentacja, raport [etapy/ETAP-R8a.md](etapy/ETAP-R8a.md).
   - [x] **R8b — Wybór startera.** Poké Balle ze stroną Pokédexu, menu YES/NO, przezwisko (ekran `NAME_MON_SCREEN`),
     `AddPartyMon` (statystyki, doświadczenie, ruchy), rywal bierze startera, wyzywa i podchodzi; walka — R24 (D83, D84, D86, D88).
     — commity `4cbb263` + dokumentacja, raport [etapy/ETAP-R8b.md](etapy/ETAP-R8b.md).
   - Dawne **R8c** (paczka, Pokédex, mama) — teraz krok **R26** (D68, D69, D76, D78, D81, D83, D84, D86, D88).
9. **R9 — Dzikie walki: wejście, ucieczka, tura do zwycięstwa** (dawniej R9a, R9m, R9b1; pełny port 1:1 — D65, D68).
   `TryDoWildEncounter`, wzór obrażeń Gen 1; w launcherze **#16 Dzika walka** i **#18 Następny dziki**.
   - [x] **R9a — Spotkanie, wejście do walki, ucieczka.** `NewBattle`, `TryDoWildEncounter`, `LoadWildData`,
     8 przejść, `LoadEnemyMonData`, sylwetki, HUD i paski HP, wypuszczenie Pokémona („poof”), menu walki, RUN, koniec
     walki i powrót na mapę; #16 i #18 w launcherze. — commit `5f82e17` + dokumentacja, raport
     [etapy/ETAP-R9a.md](etapy/ETAP-R9a.md).
   - [x] **R9m — Pomiar czasów 151 gatunków (D66).** Polecenie `rustred-golden` mierzy w emulatorze przerwania VBlank
     dekompresji obrazka z przodu, z tyłu (z `ScaleSpriteByTwo`) i długość krzyku każdego gatunku; wynik — pełne tabele
     `home::pomiary` (D49) z testem zgodności z trace'ami. — commit `08a04db` + dokumentacja, raport
     [etapy/ETAP-R9m.md](etapy/ETAP-R9m.md).
   - [x] **R9b1 — Tura walki: atak i wynik.** `MoveSelectionMenu`, ruch dzikiego Pokémona, kolejność i priorytet,
     `CalculateDamage`, krytyk, celność, typy, teksty, `UpdateHPBar`, efekty zmiany statystyk, animacja trafienia przy
     wyłączonych animacjach, omdlenie przeciwnika, doświadczenie i awans, koniec walki; wyrocznie VBlank (D67).
     Porażka (`HandlePlayerBlackOut`) przeniesiona do R10 (D69). — commit `6d3d241` + dokumentacja, raport
     [etapy/ETAP-R9b1.md](etapy/ETAP-R9b1.md).
   - [ ] **RB — Wersja Red/Blue (zadanie dodatkowe, D62).** Wybór wersji w launcherze: parser z `_RED`/`_BLUE` jako
     parametrem (dziś `_RED` na stałe w `crates/asm/src/consts.rs`, imiona w `oak_speech.rs`); różnice z 47 plików
     pokered (dzikie Pokémony 38 map, tytuł, intro, imiona z listy, Game Corner, SGB, napisy końcowe); zmiana przed
     „Odpal grę” albo od następnego wczytania mapy; golden trace'y Blue (`make blue`, odcisk ROM-u Blue). Razem z
     wczytywaniem dzikich Pokémonów (R9). Miejsce przełącznika (Ustawienia czy okno główne) — do decyzji właściciela.
10. [x] **R10 — Omdlenie Pokémona gracza i porażka** (D69, D70). `HandlePlayerMonFainted`, `RemoveFaintedPlayerMon`,
    oba Pokémony omdlałe, `HandlePlayerBlackOut` i `HandleBlackOut` (połowa pieniędzy, leczenie, warp do
    `wLastBlackoutMap`), alarm niskiego HP; wybór następnego Pokémona (`DoUseNextMonDialogue`, `ChooseNextMon`)
    przeniesiony do R19 z menu drużyny (D70, D76, D81). — commit `3ded648` + dokumentacja, raport
    [etapy/ETAP-R10.md](etapy/ETAP-R10.md).
11. [x] **R11 — Statusy** (D69; do D69 część R10). Sen, trucizna, paraliż, oparzenie, zamrożenie, dezorientacja:
    `CheckPlayerStatusConditions`/`CheckEnemyStatusConditions`, efekty nakładające statusy, obrażenia od trucizny,
    oparzenia i Leech Seed (`HandlePoisonBurnLeechSeed`), omdlenie od nich; trace ze statusami. Trucizna poza walką
    przeniesiona do R12 (D73). — commit `b101778` + dokumentacja, raport [etapy/ETAP-R11.md](etapy/ETAP-R11.md).
12. [x] **R12 — Efekty jednoturowe i trucizna poza walką** (D69, D73, D74, D75). Trucizna poza walką
    (`ApplyOutOfBattlePoisonDamage`: co 4 kroki, mignięcie palety, `SFX_POISONED`, omdlenie i porażka na mapie).
    Z `effects.asm` i `move_effects/`: Haze, Reflect/Light Screen, Mist, Focus Energy, leczenie, wysysanie HP,
    odrzut, Pay Day, Conversion, Splash, Disable, Hyper Beam, wzdrygnięcie, Minimize, OHKO, Jump Kick, Explosion,
    Teleport/Roar/Whirlwind; zamiana ruchów w walce (SELECT); długości `SFX_DAMAGE`, `SFX_SUPER_EFFECTIVE`,
    `SFX_NOT_VERY_EFFECTIVE`. Substitute przeniesiony do R14 (D75, D76). — commit `a02890b` + dokumentacja, raport
    [etapy/ETAP-R12.md](etapy/ETAP-R12.md).
13. [x] **R13 — Ruchy wieloturowe** (D74, D76, D77; do D74 część R12). Wrap i ruchy wiążące, Thrash / Petal Dance,
    Bide, Rage, ruchy dwuturowe (Fly, Dig, Solar Beam, Skull Bash, Sky Attack, Razor Wind), ataki wielokrotne
    (Double Kick, Twineedle, 2–5 trafień); gałęzie `CheckPlayerStatusConditions` skaczące do innych miejsc tury.
    — commit `cd62f50` + dokumentacja, raport [etapy/ETAP-R13.md](etapy/ETAP-R13.md).
14. [x] **R14 — Ruchy kopiujące i nieposłuszeństwo** (D76, D78; do D76 część R13). Mirror Move, Metronome
    (powrót do `Check…NeedsToChargeUp`), MIMIC (menu ruchów przeciwnika), nieposłuszeństwo (`CheckForDisobedience`).
    — commit `df893e1` + dokumentacja, raport [etapy/ETAP-R14.md](etapy/ETAP-R14.md).
15. [x] **R15 — Transform i Substitute** (D78, D79; do D78 część R14). `TransformEffect` (kopia gatunku, typów,
    statystyk, ruchów z PP 5, `AnimationTransformMon`/`ChangeMonPic`), Substitute (`SubstituteEffect`,
    `AnimationSubstitute` z `MonsterSprite`, `AttackSubstitute`, `HideSubstituteShowMonAnim`, `ReshowSubstituteAnim`,
    Minimize przy Substitute, D75). — commit `22b1363` + dokumentacja, raport [etapy/ETAP-R15.md](etapy/ETAP-R15.md).
16. [x] **R16 — Nauka ruchu i ewolucja** (D69, D80; do D69 część R10). `LearnMoveFromLevelUp` (z zapomnieniem ruchu),
    `EvolutionAfterBattle`/`EvolveMon` (animacja ewolucji, przerwanie B); trace'y z awansem poziomu. — commit `da93b6d`
    + dokumentacja, raport [etapy/ETAP-R16.md](etapy/ETAP-R16.md).
17. [x] **R17 — Animacje ataków** (D68: R11; dawniej R9c; D81). Animacje przy włączonych animacjach (OPTION „BATTLE
    SCENE ON”): `PlayAnimation` z 39 efektami specjalnymi (`SpecialEffectPointers`) i efektami po blokach klatek
    (`AnimationIdSpecialEffects`), `ShareMoveAnimations`, dźwięki ruchów (`GetMoveSound`, krzyki GROWL/ROAR) liczone
    silnikiem czasu `Audio2` z danych pokered (także krzyki i wszystkie efekty w walce). — commit (ETAP R17) +
    dokumentacja, raport [etapy/ETAP-R17.md](etapy/ETAP-R17.md).
18. [x] **R18 — Przyspieszacze PORSCHE** (D81, D82; część dawnego R17). **#27 Szybkie walki**, **#28 animacje ataków 4×**
    (wł./wył. tylko w OPTION gry), **#29 A pomija** przejście, animacje i pasek HP — tylko w trybie PORSCHE, w PAIN 1:1;
    przyspieszany jest czas, nie liczba klatek. — commit `89291fb` + dokumentacja, raport [etapy/ETAP-R18.md](etapy/ETAP-R18.md).
19. [x] **R19 — Drużyna w walce** (D83; część dawnego R19 „PKMN, ITEM, łapanie”). `PkMn` w menu walki: menu drużyny
    (`DisplayPartyMenu`, `RedrawPartyMenu_`, ikony z animacją, paski HP), podmenu SWITCH / STATS / CANCEL, zmiana
    Pokémona (`SwitchPlayerMon`, `RetreatMon`, `AnimateRetreatingPlayerMon`); po omdleniu „Use next #MON?”
    (`DoUseNextMonDialogue`, NO = ucieczka) i `ChooseNextMon` (D70). — commit `c606ad9` + dokumentacja, raport
    [etapy/ETAP-R19.md](etapy/ETAP-R19.md).
20. [x] **R20 — Torba i leki w walce** (D83, D84; część dawnego R20 „torba i łapanie”). `ITEM` w walce
    (`BagWasSelected`, `DisplayListMenuID` z przewijaniem, CANCEL i zamianą SELECT, `UseBagItem`, `UseItem_`),
    `ItemUseMedicine` (mikstury, napoje, `FULL_RESTORE`, leki na statusy, `REVIVE`/`MAX_REVIVE`; „Use item on which
    #MON?”, pasek HP w menu drużyny — `BIT_PARTY_MENU_HP_BAR`, komunikaty `PartyMenuItemUseMessagePointers`), „It won't
    have any effect.”, „This isn't the time…”. — commit `617be95` + dokumentacja, raport
    [etapy/ETAP-R20.md](etapy/ETAP-R20.md).
21. [x] **R21 — Poké Ball i łapanie** (D84, D85; część dawnego R20). Poké Ball (`ItemUseBall`: wzór łapania Gen 1,
    potrząśnięcia, `TossBallAnimation`, `DoBallTossSpecialEffects`, `DoBallShakeSpecialEffects`), „All right! X was
    caught!”, strona Pokédexu przy nowym gatunku, przezwisko złapanego, `AddPartyMon` albo PC (`SendNewMonToBox`). —
    commit 03e0a6f + dokumentacja, raport [etapy/ETAP-R21.md](etapy/ETAP-R21.md).
22. [x] **R22 — Ekran statusu i menu drużyny z menu START** (D83, D84, D86: było R21; torba z START → R23). STATS
    w walce i z menu START (`StatusScreen`, `StatusScreen2`, odświeżenie obrazka przeciwnika w walce), `POKéMON`
    z menu START (podmenu z ruchami pola, STATS / SWITCH / CANCEL, zamiana kolejności — `SwitchPartyMon`, „No! A new
    BADGE is required.”). — commit `473099b` + dokumentacja, raport [etapy/ETAP-R22.md](etapy/ETAP-R22.md).
23. [x] **R23 — Torba z menu START** (D86, D87: część dawnego R22). `ITEM` z menu START (`StartMenu_Item`: lista
    torby, USE / TOSS — `TossItem_` z wyborem ilości i YES/NO), leki poza walką (`ItemUseMedicine` z `ReloadMapData`),
    witaminy i Rare Candy (`ItemUseVitamin`, „grew to level N!”, ramka statystyk, nauka ruchu, `TryEvolvingMon`),
    Softboiled z podmenu Pokémona; pętla `HandleMenuInput_` poza walką ≈ 69 obrotów na klatkę. — commit `ff12d8c` +
    dokumentacja, raport [etapy/ETAP-R23.md](etapy/ETAP-R23.md).
24. [x] **R24 — Walka z trenerem i rywal w laboratorium** (D88: część dawnego R24 „trenerzy i rywal”). Walka
    z trenerem (`InitBattle` z `wCurOpponent` ≥ `OPP_ID_OFFSET`, `GetTrainerInformation`, `ReadTrainer`,
    `_LoadTrainerPic`, „X wants to fight!”, `EnemySendOut` z pytaniem przy stylu SHIFT, AI z `trainer_ai.asm`,
    `TrainerBattleVictory` z nagrodą i tekstem po walce, brak ucieczki, Poké Ball zablokowany), walka z rywalem
    w laboratorium (`OaksLabRivalStartBattleScript` … `OaksLabPlayerWatchRivalExitScript`, porażka bez „blacked out”).
    — commit `d9201a5` + dokumentacja, raport [etapy/ETAP-R24.md](etapy/ETAP-R24.md).
25. [x] **R25 — Trenerzy na mapie** (D88: część dawnego R24; D89). `CheckFightingMapTrainers` (wzrok trenera,
    wykrzyknik, podejście `TrainerWalkUpToPlayer`), `TalkToTrainer`, teksty przed i po walce z nagłówków, flagi
    pokonanych trenerów, `EndTrainerBattle`; ogólny skrypt dla 25 map z samymi krokami trenerów; w launcherze
    **„Następny przeciwnik”**. — commit `4698eeb` + dokumentacja, raport [etapy/ETAP-R25.md](etapy/ETAP-R25.md).
26. [x] **R26 — Paczka, Pokédex, mama** (D68: R14; dawniej R8c; D83: było R21; D84: było R23; D86: było R24; D88: było R25;
    D90: podział — sklep i Pokédex z menu START → R27). Viridian City (śpiący starzec zawraca gracza, zamknięta sala),
    Viridian Mart (sprzedawca zatrzymuje gracza, `GiveItem` paczki, druga tabela tekstów), laboratorium (oddanie
    paczki, rywal „Gramps!”, Pokédex, starzec wstaje, rywal na Route 22, Daisy), leczenie u mamy (melodia jako czas).
    — commit `452ccbf` + dokumentacja, raport [etapy/ETAP-R26.md](etapy/ETAP-R26.md).
27. [x] **R27 — Sklep i Pokédex z menu START** (D90: część dawnego R26; D91: podział — AREA → R28). Sklep
    (`DisplayPokemartDialogue`: BUY / SELL / QUIT, lista z cenami `PRICEDITEMLISTMENU`, ilość z ceną, pieniądze BCD,
    „Thank you!”, za mało pieniędzy, pełna torba, pół ceny, przedmioty kluczowe nie do sprzedania; sprzedawca
    w Viridian Mart po paczce), `POKéDEX` z menu START (`ShowPokedexMenu`: lista, SEEN/OWN, DATA, CRY, QUIT) i ocena
    Oaka (`DisplayDexRating`). — commit `3df441d` + dokumentacja, raport [etapy/ETAP-R27.md](etapy/ETAP-R27.md).
28. [x] **R28 — AREA w Pokédexie** (D91: część dawnego R27; D92: bez podziału). `LoadTownMap_Nest`
    (`engine/items/town_map.asm`: mapa regionu z RLE, gniazda gatunku z danych dzikich Pokémonów, migające ikony,
    gracz, „AREA UNKNOWN”), powrót do menu Pokédexu. — commit `bf17ecc` + dokumentacja, raport
    [etapy/ETAP-R28.md](etapy/ETAP-R28.md).
29. [x] **R29 — Prawdziwe `.sav` (Zapisz, Wczytaj, CONTINUE)** (D68: R15; dawniej R11; D83: było R22; D84: było R24; D86: było R25; D88: było R26; D90: było R27; D91: było R28; D93: bez ustawień launchera). SAVE z menu START (`SaveMenu`, `SaveGameData`, `CalcCheckSum`, „older file will be erased”), CONTINUE w menu głównym (`TryLoadSaveFile`, `DisplayContinueGameInfo`, „The file data is destroyed!”), soft reset z zachowanym SRAM, **#2 Zapisz grę** i **#3 Wczytaj grę** (plik `RustRed.sav`, zapis atomowy 0600, walidacja sumy i zakresów). — commit `3636a9a` + dokumentacja, raport [etapy/ETAP-R29.md](etapy/ETAP-R29.md).
30. [x] **R30 — Zapamiętywanie ustawień launchera** (D93: część dawnego R29; D94: bez podziału). `ustawienia.txt`
    (`klucz=wartość`) w katalogu danych: motyw, język, prędkość, powiększenie, PAIN/PORSCHE, przyspieszacze #24,
    #27–#29; zapis atomowy po każdej zmianie, walidacja przy odczycie (wartości spoza zakresu → domyślne); `validate_sav`
    dla `RustRed.sav` przy starcie (przegląd v0.23.0). Wydane jako v0.24.0. — commit `755f493` + dokumentacja, raport
    [etapy/ETAP-R30.md](etapy/ETAP-R30.md).
31. [x] **R31 — Edytor save'ów #19** (D95: część dawnego R31 „pełny launcher”). E1 źródła „Gra na żywo” / „Plik .sav…”,
    E2 Wczytaj do gry (walidacja), E3 Zapisz (atomowo, 0600, `CalcCheckSum`), E4 Zastosuj / Dodaj, E5 Ulecz, E6 Usuń,
    E7 gatunki według Pokédexu, E8 pola z walidacją, E9 listy z wyszukiwarką. Wydane jako v0.25.0. — commit `9e66569` + dokumentacja, raport
    [etapy/ETAP-R31.md](etapy/ETAP-R31.md).
32. [x] **R32 — Kolejka „Następne kroki gry”** (D95: część dawnego R31; D96: bez podziału). **#11 + #17 + #20**:
    61 kroków (lista zatwierdzona przez właściciela 2026-12-15) — etapy intro, potem fabuła do Hall of Fame; klik =
    teleport + „stan po” wcześniejszych krokach (flagi `EVENT_*`, `TOGGLE_*`, skrypty map, odznaki, paczka, starter);
    kliknięty krok do „Wykonane” (`kroki.txt`), „od nowa”; 35 kroków „jeszcze nie działa”; **„Następna interakcja”**. Wydane jako v0.26.0.
    — commit `63b0e42` + dokumentacja, raport [etapy/ETAP-R32.md](etapy/ETAP-R32.md).
33. [x] **R33 — Walkthrough #4** (D95, D97: bez podziału). 40 kroków, 12 rozdziałów, warunki z flag gry i map,
    teleport przez kolejkę kroków, odhaczanie, siatka „contributions”, okno niemodalne; do tego na polecenie
    właściciela (D98) zapisy z numerem `RustRed-NNNN.sav` i okno wyboru zapisu. Wydane jako v0.27.0. — commit `7f21837` + dokumentacja,
    raport [etapy/ETAP-R33.md](etapy/ETAP-R33.md).
34. [x] **R34 — Nakładka F1, jakość PAIN / BEST, LOKACJE, zapisy** (D95, podział D99). **#13 nakładka debugowania
    F1** (warstwy pól i obiektów, legenda, HUD), **#25 Jakość PAIN / BEST** (palety SGB `SetPal_Overworld`),
    sprawdzenie LOKACJI 220 vs 221 (numer mapy `UndergroundPathRoute7Copy` → 221 jak PyRed), poprawka z przeglądu
    v0.27.0 (`nastepna_sciezka` ze wszystkich nazw, zapis bez nadpisania). Raport:
    [etapy/ETAP-R34.md](etapy/ETAP-R34.md). Wydane jako v0.28.0. — commit `00cee7a` + dokumentacja.
35. [x] **R35 — Osobne okno (#10)** (D99, D100: bez podziału). Ta sama działająca gra przeniesiona do osobnego okna
    systemowego w tym samym procesie (viewport egui, klawiatura z tego okna, F1 i BEST jak w oknie głównym), powrót
    jednym kliknięciem albo przez zamknięcie okna; bez procesów potomnych. Raport:
    [etapy/ETAP-R35.md](etapy/ETAP-R35.md). Wydane jako v0.29.0. — commit `c419b60` + dokumentacja.
### Do wersji v1.0.0 (R36–R67)

**Wersja 1.0 = całą grę Red da się przejść** od intro do Hall of Fame i dalej (Cerulean Cave), bez teleportów
i komunikatów „kolejny etap”, z dźwiękiem, na macOS, Linuksie i Windowsie. Lista powstała 2026-12-16 z porównania
pokered (`scripts/`, `engine/`, `audio/`) z kodem: każdy plik `scripts/*.asm` jest przypisany do kroku albo już
przeniesiony; `engine/` i `home/` sprawdzone po etykietach (poza planem tylko kabel, port szeregowy, menu debugowania
i nieużywany kod). Zakres może się podzielić według D71 — wtedy dalsze numery rosną. Kolejność: najpierw mechaniki, potem
fabuła w kolejności przechodzenia gry, na końcu dźwięk i sprawdzenie całości.

**Każdy krok fabuły obejmuje** skrypty map, rozmowy (`text_asm`), ukryte zdarzenia, trenerów ze skryptem innym niż
ogólny (R25), golden trace klatka w klatkę dla walk z liderami i głównych scen (zwykłe rozmowy: zgodne teksty,
flagi i przedmioty — D101), dłuższe nagranie głównej drogi (R45), zmianę „jeszcze nie działa” na działające w kolejce #11/#20 i Walkthrough.

**A. Mechaniki potrzebne do przejścia gry**

36. [x] **R36 — TM/HM i kamienie ewolucyjne** (D102). `GetMachineName`, `ItemUseTMHM`, `CanLearnTM`, ABLE / NOT ABLE
    w menu drużyny, `ItemUseEvoStone`, ceny TM w sklepie (`tms`, `tmhm`, `tm_prices`); dawne znaczniki `[R36]` mają
    numery R37–R55. Raport: [etapy/ETAP-R36.md](etapy/ETAP-R36.md). Wydane jako v0.30.0. — commit `a5674d2` + dokumentacja.
37. [x] **R37 — Centrum Pokémon i przedmioty na mapie** (D103). Siostra (leczenie, `healing_machine`,
    `SetLastBlackoutMap`), `PickUpItem`, `hidden_items` i `hidden_coins`, Itemfinder, recepcja klubu kablowego bez kabla;
    11 map Centrów z rozmowami, w tym MAGIKARP (`GivePokemon`) i JIGGLYPUFF. Raport:
    [etapy/ETAP-R37.md](etapy/ETAP-R37.md). Wydane jako v0.31.0. — commit `e0592d9` + dokumentacja.
38. [x] **R38 — Komputery PC** (D104). Menu komputera, PC Billa (12 pudełek w SRAM, `MoveMon`, `RemovePokemon`, ekran
    statusu z pudełka), PC gracza, PC Oaka, `MewBaseStats`, kasowanie zapisu z ekranu tytułowego (`clear_save`); PC ligi
    z Hall of Fame w R64. Raport: [etapy/ETAP-R38.md](etapy/ETAP-R38.md). Wydane jako v0.32.0. — commit `a4a317e` + dokumentacja.
39. [x] **R39 — Pozostałe przedmioty** (D105, podział D71). Escape Rope (z animacją wyjścia i wejścia na mapę
    `LeaveMapAnim`/`EnterMapAnim` i `HandleFlyWarpOrDungeonWarp`), REPEL / SUPER / MAX REPEL z „REPEL's effect wore off.”,
    X ATTACK / DEFEND / SPEED / SPECIAL, X ACCURACY, GUARD SPEC. i DIRE HIT w walce, POKé DOLL, POKé FLUTE (walka
    z melodią; Snorlax — zdarzenie, walka ze skryptem Route 12/16 w R56), PP UP, ETHER, MAX ETHER, ELIXER,
    MAX ELIXER, COIN CASE, CARD KEY (błąd oryginału), Pokédex z torby, EXP. ALL, lek bez drużyny. Raport:
    [etapy/ETAP-R39.md](etapy/ETAP-R39.md). Wydane jako v0.33.0. — commit `a375682` + dokumentacja.
40. [x] **R40 — Karta trenera i TOWN MAP z torby** (wydzielone z R39, D105; D106). `StartMenu_TrainerInfo`,
    `DrawTrainerInfo` (zdjęcie `RedPicFront`, imię, pieniądze, czas gry), `DrawBadges` (twarze liderów i odznaki),
    przedmiot TOWN MAP (`DisplayTownMap`, kursor po `TownMapOrder`, `ItemUseTownMap`); FLY — R42, Daisy — R47.
    Raport: [etapy/ETAP-R40.md](etapy/ETAP-R40.md). Wydane jako v0.34.0. — commit `ad99ff6` + dokumentacja.
41. [x] **R41 — Ruchy pola: Cut, Strength, Flash, Dig, Teleport** (D107). `cut`, `cut2`, `push_boulder`,
    `dust_smoke`, `PrintStrengthText`, FLASH (`wMapPalOffset`), DIG i TELEPORT (warp ucieczki), sprawdzenie odznak,
    warpy lochów (`DungeonWarpList`, `IsPlayerOnDungeonWarp`, `LeaveMapThroughHoleAnim`) ze skryptami Seafoam Islands
    1F, B1F, B2F; dziury Victory Road 3F i Pokémon Mansion 3F — R62, R61; prądy B3F/B4F — R60. Raport:
    [etapy/ETAP-R41.md](etapy/ETAP-R41.md). Wydane jako v0.35.0. — commit `cc7d168` + dokumentacja.
42. [x] **R42 — Rower, Surf, Fly i wędki** (D108). `ItemUseBicycle`, `IsBikeRidingAllowed`, `CheckForceBikeOrSurf`,
    SURF (`IsSurfingAllowed`, `ItemUseSurfboard`, `CollisionCheckOnWater`, `TilePairCollisionsWater`), FLY
    (`LoadTownMap_Fly`, `DoFlyAnimation`), wędki (`FishingInit`, `RodResponse`, `ReadSuperRodData`, `FishingAnim`),
    grafika roweru, Surfa i ptaka; skrypty prądów Seafoam B3F/B4F — R60. Raport: [etapy/ETAP-R42.md](etapy/ETAP-R42.md).
    Wydane jako v0.36.0. — commit `5b1d520` + dokumentacja.
43. [x] **R43 — Wspólne zdarzenia map** (D109, podział D71). Wymiany z NPC z animacją (`DoInGameTradeDialogue`,
    `InternalClockTradeAnim`, `trade2`, `InGameTrade_CheckForTradeEvo`; 6 NPC o prostym tekście), ukryte teksty
    z logiką (posągi sal, ławki z błędem oryginału, czasopisma, prawy plakat Oaka, mapa regionu na ścianie, posągi
    Indigo Plateau), winda w Celadon Mart (`DisplayElevatorFloorMenu`, `ShakeElevator`), podmiana bloków
    (`ReplaceTileBlock`) z przełącznikiem Pokémon Mansion 1F, wszystkie rodzaje `DisplayTwoOptionMenu`. Raport:
    [etapy/ETAP-R43.md](etapy/ETAP-R43.md). Wydane jako v0.37.0. — commit `3caec5c` + dokumentacja.
44. [x] **R44 — Pozostałe wspólne zdarzenia map** (wydzielone z R43, D109; bez podziału, D110). Pomocnicy Oaka
    w bramach Route 2, 11 i 15 (`OaksAideScript`, nagroda po liczbie złapanych), strona Pokédexu z mapy
    (`DisplayPokedex`: tabliczki Fuchsia City, lista PC Billa), strzałki obracające (`LoadSpinnerArrowTiles`
    w pętli mapy, `DecodeArrowMovementRLE`, skrypt Viridian Gym bez Giovanniego), lornetki w bramach, PC Billa
    (Cell Separator, lista EEVEE), skamieliny w muzeum (`DisplayMonFrontSpriteInBox`), zeszyt i tablica w szkole
    w Viridian oraz tablica o kablu i notes TM na dachu Celadon Mansion (`hidden_text_predef`). Skrypty Rocket
    Hideout B2F/B3F, Giovanni i kasa muzeum — w krokach fabuły. Raport: [etapy/ETAP-R44.md](etapy/ETAP-R44.md). Wydane jako
    v0.38.0. —
    commit `70b53e0` + dokumentacja.
45. [ ] **R45 — Nagrania i powtórki** (D101). Nagranie = stan początkowy (SRAM albo nowa gra), ustawienia, ziarno
    losowości i przyciski klatka po klatce; odtworzenie w `headless` w turbo z sumami kontrolnymi pamięci co N klatek
    i wskazaniem pierwszego rozjazdu. Nagranie głównej drogi rośnie z każdym krokiem fabuły. Plik nagrania to dane
    niezaufane (limity, `proptest`). Do tego **mała próba** porównania na żywo w `crates/golden`: spacer po Pallet Town
    z emulatorem obok, porównanie pamięci co klatkę; wynik próby = decyzja właściciela, czy rozwijać.
46. [ ] **R46 — PORSCHE: chodzenie, przejścia, sceny, profile** (D101). Tylko tempo, zasady i pamięć gry jak w PAIN (testy
    `porsche_*`). Szybsze chodzenie (domyślnie w PORSCHE **1,3×**), szybsze przejścia map, menu, leczenie i zapis, szybsze
    sceny, w których gracz tylko patrzy; w Ustawieniach osobna prędkość chodzenia, tekstu, walk, przejść i scen,
    zapamiętywana w `ustawienia.txt`. Kolejne kroki fabuły oznaczają swoje sceny do przyspieszenia.

**B. Fabuła w kolejności przechodzenia**

47. [ ] **R47 — Od Pallet Town do Brocka.** Mapa od Daisy, pokaz łapania starca, rywal na Route 22, przewodnicy
    w Pewter, muzeum, Brock (pierwszy lider: odznaka, TM). Mapy: BluesHouse, Route1, ViridianCity (reszta),
    ViridianSchoolHouse, ViridianNicknameHouse, Route2, Route2Gate, Route2TradeHouse, ViridianForestSouthGate,
    ViridianForestNorthGate, DiglettsCave, DiglettsCaveRoute2, DiglettsCaveRoute11, Route22, PewterCity, PewterGym, PewterMart,
    PewterNidoranHouse, PewterSpeechHouse, Museum1F, Museum2F.
48. [ ] **R48 — Mt. Moon i Cerulean.** Skamielina, rywal w Cerulean, złodziej TM28, Misty, sklep z rowerami. Mapy:
    Route3, Route4, MtMoon1F, MtMoonB1F, MtMoonB2F, CeruleanCity, CeruleanCity_2, CeruleanGym, CeruleanMart,
    CeruleanBadgeHouse, CeruleanTrashedHouse, CeruleanTradeHouse, BikeShop.
49. [ ] **R49 — Nugget Bridge, Bill i droga do Vermilion.** Rakieta na moście, Bill i bilet, żłobek (`daycare_exp`).
    Mapy: Route24, Route25, BillsHouse, Route5, Route5Gate, Route6, Route6Gate, UndergroundPathRoute5,
    UndergroundPathRoute6, UndergroundPathNorthSouth, Daycare.
50. [ ] **R50 — Vermilion, S.S. Anne i Lt. Surge.** Rywal na statku, kapitan (HM01), odpłynięcie statku, zagadka
    koszy, Surge. Mapy: VermilionCity, VermilionDock, VermilionGym, VermilionMart, VermilionPidgeyHouse,
    VermilionTradeHouse, VermilionOldRodHouse, PokemonFanClub, SSAnne1F, SSAnne1FRooms, SSAnne2F, SSAnne2FRooms, SSAnne3F,
    SSAnneB1F, SSAnneB1FRooms, SSAnneBow, SSAnneKitchen, SSAnneCaptainsRoom.
51. [ ] **R51 — Rock Tunnel, Lavender i przejścia do Celadon.** Mapy: Route7, Route8, Route9, Route10, Route11,
    RockTunnel1F, RockTunnelB1F, Route7Gate, Route8Gate (strażnicy `saffron_guards`), Route11Gate1F, Route11Gate2F,
    UndergroundPathRoute7, UndergroundPathRoute7Copy, UndergroundPathRoute8, UndergroundPathWestEast, LavenderTown,
    LavenderMart, LavenderCuboneHouse, NameRatersHouse (zmiana przezwiska).
52. [ ] **R52 — Celadon i Erika.** Dom towarowy (winda — R43) z automatami (`vending_machine`), Eevee, herbaciarnia, Erika.
    Mapy: CeladonCity, CeladonGym, CeladonMart1F, CeladonMart2F, CeladonMart3F, CeladonMart4F, CeladonMart5F,
    CeladonMartRoof, CeladonMartElevator, CeladonMansion1F, CeladonMansion2F, CeladonMansion3F (dyplom),
    CeladonMansionRoof, CeladonMansionRoofHouse, CeladonDiner, CeladonChiefHouse, CeladonHotel.
53. [ ] **R53 — Game Corner.** Automaty do gry (`engine/slots/`), monety, nagrody (`prize_menu`), wejście do kryjówki.
    Mapy: GameCorner, GameCornerPrizeRoom.
54. [ ] **R54 — Rocket Hideout.** Kafelki obracające, klucz do windy, Giovanni, Silph Scope. Mapy: RocketHideoutB1F,
    RocketHideoutB2F, RocketHideoutB3F, RocketHideoutB4F, RocketHideoutElevator.
55. [ ] **R55 — Pokémon Tower.** Walka z duchem, rywal, Marowak (`ghost_marowak_anim`), Pan Fuji i Poké Flute. Mapy:
    PokemonTower1F, PokemonTower2F, PokemonTower3F, PokemonTower4F, PokemonTower5F, PokemonTower6F, PokemonTower7F,
    MrFujisHouse.
56. [ ] **R56 — Snorlax, Cycling Road i Koga.** Niewidzialne ściany sali. Mapy: Route12, Route12Gate1F, Route12Gate2F,
    Route12SuperRodHouse, Route13, Route14, Route15, Route15Gate1F, Route15Gate2F, Route16, Route16Gate1F, Route16Gate2F,
    Route16FlyHouse (HM02), Route17, Route18, Route18Gate1F, Route18Gate2F, FuchsiaCity, FuchsiaGym, FuchsiaMart,
    FuchsiaMeetingRoom, FuchsiaBillsGrandpasHouse, FuchsiaGoodRodHouse.
57. [ ] **R57 — Safari Zone.** Limit kroków i kul, walka z przynętą i kamieniem (`safari_zone`), HM03, złote zęby
    i HM04. Mapy: SafariZoneGate, SafariZoneCenter, SafariZoneEast, SafariZoneNorth, SafariZoneWest,
    SafariZoneCenterRestHouse, SafariZoneEastRestHouse, SafariZoneNorthRestHouse, SafariZoneWestRestHouse,
    SafariZoneSecretHouse, WardensHouse.
58. [ ] **R58 — Saffron i Sabrina.** Napój dla strażników, dojo (Hitmonlee / Hitmonchan), teleporty sali. Mapy:
    SaffronCity, SaffronGym, FightingDojo, SaffronMart, SaffronPidgeyHouse, MrPsychicsHouse, CopycatsHouse1F,
    CopycatsHouse2F.
59. [ ] **R59 — Silph Co.** Drzwi na kartę (`card_key`), teleporty, winda, rywal, Lapras, Giovanni, Master Ball. Mapy:
    SilphCo1F, SilphCo2F, SilphCo3F, SilphCo4F, SilphCo5F, SilphCo6F, SilphCo7F, SilphCo8F, SilphCo9F, SilphCo10F,
    SilphCo11F, SilphCoElevator.
60. [ ] **R60 — Morze, Seafoam Islands i Power Plant.** Głazy i prądy wody, Articuno, Zapdos, Voltorby-przedmioty.
    Mapy: Route19, Route20, Route21, SeafoamIslands1F, SeafoamIslandsB1F, SeafoamIslandsB2F, SeafoamIslandsB3F,
    SeafoamIslandsB4F, PowerPlant.
61. [ ] **R61 — Cinnabar i Blaine.** Przełączniki w rezydencji (1F — R43), sekretny klucz, quizy sali, wskrzeszanie skamielin
    (`cinnabar_lab`). Mapy: CinnabarIsland, CinnabarGym, CinnabarMart, CinnabarLab, CinnabarLabTradeRoom,
    CinnabarLabMetronomeRoom, CinnabarLabFossilRoom, PokemonMansion1F, PokemonMansion2F, PokemonMansion3F,
    PokemonMansionB1F.
62. [ ] **R62 — Giovanni, drugi rywal i Victory Road.** Kontrola odznak, głazy na przyciskach, Moltres. Mapy:
    ViridianGym, Route22Gate, Route23, VictoryRoad1F, VictoryRoad2F, VictoryRoad3F, IndigoPlateau, IndigoPlateauLobby.
63. [ ] **R63 — Elite Four i mistrz.** Mapy: LoreleisRoom, BrunosRoom, AgathasRoom, LancesRoom, ChampionsRoom.
64. [ ] **R64 — Hall of Fame i gra po lidze.** Zapis drużyny w SRAM, napisy końcowe (`credits`), powrót do Pallet Town,
    PC ligi (`league_pc`), dyplom za 151, Cerulean Cave z Mewtwo. Mapy: HallOfFame, CeruleanCave1F, CeruleanCave2F,
    CeruleanCaveB1F.

**C. Dźwięk**

65. [ ] **R65 — Efekty, krzyki i wyjście dźwięku.** Cztery kanały Game Boya (APU) w Ruście, pełne `engine_1–3`,
    efekty i krzyki poza walką, głośność w Ustawieniach. Dźwięk należy do 1.0 (D101); wybór biblioteki
    wyjścia dźwięku wymaga osobnej zgody właściciela.
66. [ ] **R66 — Muzyka.** Wszystkie utwory z `audio/music/`, zmiany na mapach, w walkach i scenach, wyciszanie. Czasy
    efektów z tabel (D49) zastępuje prawdziwy silnik; golden trace'y muszą zostać zgodne.

**D. Zamknięcie**

67. [ ] **R67 — Przejście całej gry i wydanie v1.0.0.** Przejście od NEW GAME do Hall of Fame bez teleportów; znane
    różnice czasu z `PROGRESS.md` (VBlank w długiej pracy, czas przy wyłączonym LCD) poprawione albo opisane; brak
    „kolejny etap” w kodzie; `.sav` wymienny z emulatorem; trace'y albo testy gałęzi
    „bez trace'u” z `PROGRESS.md` (m.in. AI liderów z przedmiotami, ruchy wieloturowe przeciwnika); ręczne próby na Linuksie, Windowsie i ekranie 60 Hz; przegląd
    bezpieczeństwa całości; README i instrukcja gracza.

**Tuż po 1.0** (D101): czytnik ROM-u jako drugie źródło danych obok pokered (tylko znana suma kontrolna, test zgodności
danych z obu źródeł).

**Poza 1.0** (osobna decyzja właściciela): randomizer, mody, szeroki ekran i poprawki błędów oryginału (odłożone — gra
ma być najpierw jak najwierniejsza, D101); **RB** — wersja Blue (D62); gra przez kabel (TradeCenter, Colosseum,
`engine/link/`); pełne palety Super Game Boya poza mapą; systemowe okno wyboru pliku (`rfd`).

Każdy element launchera z `DECYZJE-MENU.md`, którego jeszcze nie ma, jest przypisany do kroku powyżej (stan w
[PROGRESS.md](PROGRESS.md) → „Decyzje R0b w kodzie”). Szczegółowy zakres powstaje na początku każdego kroku.

## Etap W — Przywrócenie wyglądu Strings Finder/MacPeach

Wstawiony przed R5 na polecenie właściciela (2026-11-27): obecny wygląd launchera (domyślne style egui) jest błędny.
Zmieniamy **wyłącznie wygląd**; funkcje przycisków (`DECYZJE-MENU.md`) i logika gry bez zmian. Wartości:
[DESIGN_SPEC.md](DESIGN_SPEC.md), zrzuty: [design/](design/README.md). Każdy krok: zrzut okna jasny/ciemny × PL/EN,
porównanie ze wzorcem, różnice do `PROGRESS.md`, potem commity `ETAP Wn: …` + `ETAP Wn — dokumentacja`.

0. [x] **W0 — Specyfikacja wyglądu (bez zmian kodu).** `DESIGN_SPEC.md`, `docs/design/` (8 zrzutów + opis),
   ten plan. Odpowiedzi P1–P8 przyszły 2026-11-27 (§12). Raport: [etapy/ETAP-W0.md](etapy/ETAP-W0.md).
   — commity `0f1f105` + dokumentacja.
1. [x] **W1 — `motyw.rs` i narzędzie zrzutów.** Paleta jasna/ciemna 1:1 z §2, stałe §3, czcionki §4 (wg P2),
   funkcje `zmieszaj`, zaokrąglony prostokąt, gradient poziomy/pionowy, cień 5-warstwowy, Bézier fal, logo (P3),
   ikony §9 jako funkcje `Painter`; tryb zrzutów (P8). Test jednostkowy: każdy kolor palety = hex z §2 (bajt w bajt),
   `zmieszaj` = wynik Pythona dla kilku par. Akceptacja: test palety przechodzi; zrzut arkusza ikon i próbki kolorów.
2. [x] **W2 — Panel boczny.** 300 px, nagłówek 202 px z gradientem i falami, logo, nazwa, wersja; karta stanu gry
   (Status/Pozycja/wLastMap/Mapy, odczyt z wątku gry); pozycje „Odpal grę” (aktywna) i „Zatrzymaj grę”; separator;
   pozycje dolne (P6); przewijanie. Akceptacja: zrzut zgodny z `docs/design/strings_finder_pl.png` (panel) i
   `strings_finder_en.png` (ciemny) — wymiary w px logicznych jak §3.4, kolory jak §2.
3. [x] **W3 — Obszar główny.** Okno bez paska tytułu (macOS), rozmiar R1, tło `tlo`, PL|EN i księżyc/słońce w prawym
   górnym rogu (przełączanie bez restartu), tytuł z drugim słowem w akcencie i podtytuł (P7), przewijanie pionowe.
   Akceptacja: zrzut zgodny z górą `docs/design/strings_finder_pl.png` i `strings_finder_en.png`.
4. [x] **W4 — Karty i kontrolki.** `Karta` (promień 16, cień 8/3), nagłówki sekcji, karta gry (ramka ekranu,
   etykietki Pauza/Graj dalej, licznik klatek, podpowiedź sterowania), karta LOKACJE z `PoleTekstowe` i listą,
   pusty stan; Licznik, PoleWyboru, Etykietka, pasek przewijania. Akceptacja: zrzut zgodny z kartą „Parametry”
   i etykietkami w `docs/design/strings_finder_*.png`.
5. [x] **W5 — Konsola.** Karta pod grą (wysokość 200, `odstep=6`), nagłówek „KONSOLA GRY” + „Wyczyść”, tło wg P4,
   monospace `kod`, wyróżnienia `akcent`/`tekst_drugi`, pusta konsola. Akceptacja: zrzut zgodny z kartą „WYNIKI”
   w `docs/design/strings_finder_*.png`.
6. [x] **W6 — Ustawienia i „O projekcie”.** Wg P5: karta z Licznikiem/etykietkami prędkości i powiększenia (bez
   języka i motywu — są w rogu), „O projekcie” w stylu karty. Akceptacja: zrzut zgodny ze stylem kart
   `docs/design/macpeach_*.png` (przyciski, odznaki) i `strings_finder_*.png` (kontrolki).
7. [x] **W7 — Porównanie zrzutów i poprawki.** Komplet 4 zrzutów (jasny/ciemny × PL/EN) w `zrzuty/` obok wzorców,
   lista różnic w `PROGRESS.md`, poprawki do zera różnic poza celowymi (opisanymi w `DESIGN_SPEC.md` §12).
   Akceptacja: właściciel ogląda i zatwierdza.

   W1–W7 — commit `72ebb25` + dokumentacja; decyzje P1–P8 w `DESIGN_SPEC.md` §12, porównanie zrzutów w
   [etapy/ETAP-W.md](etapy/ETAP-W.md). Zrzuty: funkcja `zrzuty` (wdrożona wg propozycji; okna pomocnicze osadzane).

**Zrzuty okna** (do ustalenia w P8; propozycja): funkcja Cargo `zrzuty` w `rustred-launcher` (tylko dev), zmienne
`RUSTRED_ZRZUT=<plik.png>`, `RUSTRED_MOTYW=jasny|ciemny`, `RUSTRED_JEZYK=pl|en`; po pierwszych klatkach
`ViewportCommand::Screenshot` → zapis PNG (`png` jest już w workspace) do `zrzuty/` i zamknięcie okna. Bez
`screencapture` (wymaga zgody TCC) i bez nowych zależności.

---

# Szkic z ETAPU R0a (historyczny)

> Status: **szkic do akceptacji**. Powstał w ETAPIE R0a (tylko czytanie i pomiary). Repozytorium git
> jeszcze nie istnieje. Decyzje oznaczone „→ DECYZJE.md” trafią do `docs/DECYZJE.md` w ETAPIE R1.

## 0. Źródła, z których powstał plan

| Co | Gdzie / wersja |
|---|---|
| Stary projekt (specyfikacja, tylko odczyt) | `PyRed [Hardware]` (osobny katalog poza repo), HEAD `50f323e` (ETAP 5); lokalna kopia poza gitem jest identyczna |
| pret/pokered (źródło prawdy, tylko odczyt) | `pokered/` w repozytorium (w `.gitignore`; w R0a czytany z kopii w PyRed), commit `3c814341c81307b3193a9ea890ff3a197b09b4e3`; lokalnie zbudowane `pokered.gbc` i `pokered.sym` |
| Wzorce repozytoriów | MacPeach `4ad7aaa`, strings_finder `8facce9` (sklonowane tylko do odczytu w katalogu tymczasowym) |
| Zasady bezpieczeństwa | prywatne wytyczne właściciela (`cybersec.md`, poza repo) |
| Narzędzia lokalnie | Rust 1.100.0 (Homebrew, **bez rustup**), clippy 0.1.100, rustfmt 1.11.0, gitleaks, rgbasm; PyBoy 2.9.0 w `.venv` starego projektu; **brak** cargo-deny, cargo-audit, cargo-fuzz |

Przeczytane: cały `pyred/` (~9,8 tys. linii, bez `legacy/` — pierwszy prototyp spoza zakresu), `tools/reference.py`,
README i prompt ETAPU 5; w pokered: struktura `home/ engine/ data/ maps/ ram/ macros/ constants/` oraz procedury
`VBlank`, `DelayFrame`, `Random`/`Random_`, `GBFadeOutToBlack`, etykiety `home/overworld.asm`.

---

## 1. Obecna architektura PyRed (skrót)

```
launcher (tkinter, jeden proces)                       osobne okno (pygame, drugi proces)
  AplikacjaLauncher ── WbudowanaGra.petla()  after(12 ms)     Game.run()  clock.tick(60)
        │                    │  redirect_stdout → konsola           │
        │                    ▼                                      ▼
        │              Engine.step()  = VBlank + next(generator)  ← to samo
        │              Engine.draw()  → pygame.Surface 160×144
        │                    │  tobytes → PPM → tk.PhotoImage → copy -zoom N
        ▼
  .pyred/{zapis,stan,postep,launcher}.json   (zapis bezpośrednio, 0644)

Engine ─ Intro (generator) ─► Overworld.loop() (generator, OverworldLoop)
           │                     ├─ LedgesMixin, WarpsMixin, MapObjects (NPC)
           │                     ├─ TextPrinter (generator), StartMenu, WildBattle/TrainerBattle
           │                     └─ story_scripts (Oak, rywal, paczka)
           └─ asm.py: parsery pokered (regex + eval), lru_cache, ładowanie leniwe
```

`DelayFrame` = `yield`; `Engine.step()` = `vblank()` + `next(main)`. Dane pokered są parsowane leniwie
przy pierwszym użyciu (stąd skoki czasu klatki — niżej).

---

## 2. Dlaczego Python „nie jest płynny” — pomiary (nie zgadywanie)

Pomiar na **kopii** kodu w katalogu tymczasowym poza repo (stary projekt i jego `.pyred/` nietknięte — sprawdzone `git status`
i `ls -la .pyred` przed i po), Python 3.14.7, pygame-ce 2.5.8, `SDL_VIDEODRIVER=dummy`, chodzenie po Pallet Town,
1200 klatek. Skrypty pomiarowe (`pomiar.py`, `pomiar2.py`) leżały w katalogu tymczasowym, poza repo.

| Pomiar | Wynik |
|---|---|
| `import pygame` + `pygame.init()` | 385 ms |
| `import pyred.engine` (parsuje joypad, palety, charmap) | 118 ms |
| `import pyred.launcher.app` | 270–296 ms |
| `read_locations()` (lista 221 lokacji) | 130–337 ms |
| `Engine(PalletTown)` + 1. klatka + 1. render | 48 ms |
| **Logika klatki** `Engine.step()` | śr. **0,060 ms**, mediana 0,009 ms, p95 0,069 ms, **max 36,3 ms** (pierwsze ładowanie) |
| **Render klatki** `Engine.draw()` | śr. **0,075 ms**, p95 0,112 ms |
| Konwersja do PPM | śr. 0,18 ms |
| **Tk: PhotoImage(PPM) + `copy -zoom 3`** | śr. **3,39 ms**, p95 4,27 ms (bez wyświetlania na ekranie) |
| `redirect_stdout` (pusty) | 0,001 ms — **pomijalne** |
| Pierwsze `read_texts()` (pierwsza tabliczka/rozmowa) | **226 ms** jednorazowo |
| Pierwsze wejście na nową mapę/tileset (PNG czytany piksel po pikselu `get_at`) | 7–12 ms; z pamięci podręcznej 0,6 ms |
| `save_state()` — zapis `stan.json` **po każdym kroku** gracza | 0,22 ms (operacja dyskowa w pętli gry) |
| **Rytm `after(12 ms)`** | 392 ticki / 5 s, odstęp mediana 12,7 ms; **24% ticków bez żadnej klatki gry, 76% z jedną** |

**Wnioski:**
1. **Główna przyczyna zacięć to taktowanie, nie CPU.** Tick Tk co ~12,7 ms nie zgadza się z klatką GB (16,74 ms),
   więc nowa klatka pojawia się na ekranie raz po 12,7 ms, raz po 25,4 ms (nierówny rytm, „judder”).
   Pętla nie jest zsynchronizowana z odświeżaniem monitora (brak vsync).
2. **Skoki jednorazowe**: 226 ms przy pierwszym tekście, 36 ms przy pierwszym ładowaniu, 7–12 ms przy każdej nowej mapie.
   Wynikają z leniwego parsowania (regex po wszystkich `text/*.asm`, `scripts/*.asm`) i z dekodowania PNG piksel po pikselu.
3. **Przenoszenie obrazu do Tk** kosztuje ~3,4 ms na każde narysowanie (~20% budżetu klatki) i działa w tym samym wątku co UI.
4. Hipoteza „`redirect_stdout` co klatkę” — **odrzucona** (1 µs). Hipoteza „PPM → Tk co klatkę” — **potwierdzona jako koszt**, ale nie jako główna przyczyna.
5. Gra jest w tym samym wątku co Tk: każde okno, które łapie zdarzenia (np. `ttk.Combobox` z globalnym „grab” w edytorze
   save'ów), zatrzymuje albo zakłóca pętlę gry.

**Nie zmierzono:** czasu budowy okna launchera, kosztu rysowania na widocznym ekranie (z kompozytorem macOS),
kosztu `odswiez_hud()` i dopisywania linii do konsoli Tk. Zmierzę to razem z Rustem w R2/R3 tą samą metodą.

**Konsekwencje dla Rusta:** dane parsowane raz przy starcie (zero leniwego I/O w pętli), PNG dekodowane biblioteką,
pętla gry w stałym kroku z akumulatorem, obraz jako tekstura GPU 160×144 skalowana „nearest”, gra w osobnym wątku
niezależnym od okien. Uwaga: monitor 60 Hz i gra 59,7275 kl./s dają nieuniknione powtórzenie jednej klatki co ~3,7 s
(dotyczy każdego emulatora bez VRR). To opiszę w dokumentacji.

---

## 3. Inwentarz: procedura asm ↔ Python ↔ planowany moduł Rust

Konwencja: `core::home::<plik>` dla `home/<plik>.asm`, `core::engine::<ścieżka>` dla `engine/…`. Etap = kiedy przenoszę.

| Plik:etykieta asm | Python (PyRed) | Rust (plan) | Etap |
|---|---|---|---|
| `home/vblank.asm:VBlank` (część: `Random`, `hFrameCounter`, `ReadJoypad`) | `Engine.vblank`, `Joypad.vblank` | `core::home::vblank::vblank` | R2 |
| `home/vblank.asm:DelayFrame`, `home/delay.asm:DelayFrames` | `yield`, `delay_frames` | `core::exec::delay_frame(s)` | R2 |
| `home/random.asm:Random`, `engine/math/random.asm:Random_` | **brak** (moduł `random` Pythona) | `core::home::random` | R2 |
| `home/joypad.asm:ReadJoypad` | `Joypad.read_joypad` | `core::home::joypad::read_joypad` | R2 |
| `engine/joypad.asm:_Joypad` (+ soft reset) | `Joypad.update` | `core::engine::joypad::joypad` | R2 |
| `home/joypad2.asm:JoypadLowSensitivity` | `Joypad.low_sensitivity` | `core::home::joypad2::joypad_low_sensitivity` | R2 |
| `home/palettes.asm:GBPalNormal`, `home/fade.asm:LoadGBPal`, `GBFadeOutToBlack`, `GBFadeIn/OutToWhite`, `FadePal1–8` | `Lcd`, `play_map_change_sound`, `Intro.fade*` | `core::home::{palettes,fade}` | R2 |
| `engine/play_time.asm:CountDownIgnoreInputBitReset` | `count_down_ignore_input` | `core::engine::play_time` | R2 |
| `home/overworld.asm:OverworldLoop`, `OverworldLoopLessDelay` | `Overworld.loop` | `core::home::overworld::overworld_loop` | R3 |
| `home/overworld.asm:AdvancePlayerSprite` | `advance_player_sprite` + `scroll_offset` | `core::home::overworld::advance_player_sprite` | R3 |
| `home/overworld.asm:CollisionCheckOnLand`, `CheckTilePassable` | `collision_check_on_land`, `check_tile_passable` | `core::home::overworld` | R3 |
| `home/overworld.asm:JoypadOverworld` | `joypad_overworld` | `core::home::overworld::joypad_overworld` | R3 |
| `engine/overworld/player_state.asm:_GetTileAndCoordsInFrontOfPlayer` (+ `IsPlayerFacingEdgeOfMap`, `IsWarpTileInFrontOfPlayer`, `IsPlayerStandingOnDoorTileOrWarpTile`) | `Overworld`/`WarpsMixin` | `core::engine::overworld::player_state` | R3 / warpy |
| `engine/overworld/movement.asm:UpdatePlayerSprite` | `Player.update_sprite` | `core::engine::overworld::movement::update_player_sprite` | R3 |
| `data/sprites/facings.asm:SpriteFacingAndAnimationTable` | `read_facing_table` | `asm::sprites` (parser) + `core::gfx` | R3 |
| `engine/overworld/ledges.asm:HandleLedges`, `engine/overworld/player_animations.asm:_HandleMidJump`, `PlayerJumpingYScreenCoords`, `LoadHoppingShadowOAM` | `LedgesMixin` | `core::engine::overworld::{ledges,player_animations}` | R3 |
| `home/overworld.asm:CheckWarpsNoCollision`, `CheckWarpsCollision`, `WarpFound1/2`, `ExtraWarpCheck`, `PlayMapChangeSound`, `IgnoreInputForHalfSecond`, `EnterMap`, `LoadMapData` | `WarpsMixin` | `core::home::overworld` (warpy) | po R3 |
| `engine/overworld/doors.asm:IsPlayerStandingOnDoorTile`, `engine/overworld/auto_movement.asm:PlayerStepOutFromDoor` | `WarpsMixin` | `core::engine::overworld::{doors,auto_movement}` | po R3 |
| `engine/overworld/movement.asm:UpdateNPCSprite`, `TryWalking`, `CanWalkOntoTile`, `UpdateSpriteInWalkingAnimation`, `MakeNPCFacePlayer` | `MapObjects` | `core::engine::overworld::movement` | po R3 |
| `home/text.asm` (`TextBoxBorder`, `PlaceString`, `TextCommandProcessor`, `<LINE>/<PARA>/<CONT>/<PROMPT>/<DONE>`), `home/print_text.asm:PrintLetterDelay`, `home/joypad2.asm:WaitForTextScrollButtonPress` | `text.py` | `core::home::{text,print_text,joypad2}` | po R3 |
| `home/window.asm:HandleMenuInput` | `handle_menu_input` (uproszczone) | `core::home::window` | po R3 |
| `engine/movie/title.asm`, `engine/movie/oak_speech/*.asm`, `engine/menus/naming_screen.asm`, `engine/menus/main_menu.asm` | `intro.py` | `core::engine::movie`, `core::engine::menus` | po R3 |
| `engine/menus/start_menu.asm` i podmenu, `engine/menus/pokedex.asm` | `menus.py`, `pokedex.py` | `core::engine::menus` | po R3 |
| `engine/battle/core.asm` (`CalculateDamage`, `CriticalHitTest`, `TryRunningFromBattle`…), `engine/battle/wild_encounters.asm:TryDoWildEncounter` | `battle.py` | `core::engine::battle` | po R3 |
| `engine/pokemon/*` (`CalcStat`, EXP) | `pokemon.py` | `core::engine::pokemon` | po R3 |
| `engine/overworld/trainer_sight.asm`, `home/trainers.asm` | `trainers.py`, `check_trainer_sight` | `core::engine::overworld::trainer_sight` | po R3 |
| `engine/menus/save.asm:SaveMainData`, `CalcCheckSum` | `savfile.py` | `core::sav` (+ `asm::sym`) | po R3 |
| `scripts/PalletTown.asm`, `scripts/OaksLab.asm`, `scripts/ViridianMart.asm` | `story_scripts.py` | `core::scripts::*` | po R3 |
| `engine/gfx/palettes.asm:SetPal_Overworld`, `data/sgb/sgb_palettes.asm` | `sgb.py` (opcja BEST) | `core::engine::gfx::palettes` | po R0b |
| Parsery: `macros/const.asm`, `constants/*`, `data/maps/headers|objects/*`, `maps.asm` + `.blk`, `gfx/tilesets.asm`, `data/tilesets/*`, `data/sprites/*`, `data/maps/toggleable_objects.asm`, `data/events/hidden_events.asm`, `constants/charmap.asm`, `pokered.sym` | `asm.py` + parsery w modułach | crate `asm` | R2 (+ dopisywane w kolejnych) |
| — (tylko PyRed): walkthrough, „następny trener/dziki”, lokacje, teleport, launcher | `walkthrough.py`, `story.py`, `locations.py`, `launcher/*` | crate `launcher` — **po decyzjach R0b** | R3+ |

---

## 4. Uproszczenia Pythona względem asm — co naprawić przy porcie

Źródło: docstringi i komentarze w `pyred/` plus moja lektura asm. „Naprawić” = Rust zrobi to jak asm; „zostaje” = świadomie
poza zakresem (to nowa funkcja z planu ETAPU 6+ albo narzędzie testowe).

| # | Uproszczenie (plik:linia) | Wpływ na wierność | Decyzja |
|---|---|---|---|
| U1 | **RNG**: moduł `random` Pythona zamiast `Random`/`Random_` (`hRandomAdd`, `hRandomSub` mieszane z `rDIV` w każdym VBlank) — `objects.py:59,122,134,186`, `battle.py:340–526`, `pokemon.py:153`, `intro.py:298` | rozkład i sekwencje losowe inne niż w grze; brak powtarzalności | **naprawić w R2**: `Random_` 1:1 z jawnym źródłem `rDIV` i ziarnem. Uwaga: `rDIV` zależy od cykli CPU, więc w porcie wysokiego poziomu **nie da się** odtworzyć tej samej sekwencji co na GB bez emulacji procesora. Do porównań z emulatorem: wstrzykiwanie `hRandomAdd/Sub` z golden trace'u (§7) |
| U2 | `TrySoftReset`: zamiast „czekaj klatkę i czytaj ponownie” zerowane przyciski (`hardware/joypad.py:99`) | możliwa różnica w liczbie klatek przy A+B+START+SELECT | naprawić w R2 (sprawdzę asm) |
| U3 | `rOBP1` ignorowane w fade'ach (`palette.py:44`) | brak przy sprite'ach z OBP1 | naprawić w R2 (tanie) |
| U4 | Ekran budowany z współrzędnych zamiast `wTileMap`/vBGMap 32×32 + `hSCX/hSCY` + `RedrawRowOrColumn` (`overworld.py:227,628`) | możliwe różnice pikseli w trakcie kroku | naprawić w R3: model BG map + SCX/SCY, porównanie zrzutów z PyBoy |
| U5 | Brak `wOverworldMap` z ramką `MAP_BORDER` — zwracany border block poza mapą (`map.py:87–97`) | dla odczytu kafelków poza mapą zgodne tylko bez połączeń | R3: model jak w asm (ramka 3 bloki); **połączenia map poza zakresem** |
| U6 | `JoypadOverworld`: pominięte skrypty map, Cycling Road, `wOverrideSimulatedJoypadStatesMask` (`overworld.py:132`) | mask wpływa na wyjście z drzwi/skoki | R3: mask; reszta poza zakresem |
| U7 | `CollisionCheckOnLand`: brak `TilePairCollisionsLand`, brak SFX (`overworld.py:186`) | kolizje par kafelków (np. jaskinie) | R3: `TilePairCollisionsLand`; dźwięk poza zakresem |
| U8 | Obrót przez kierunek pośredni (`holdIntermediateDirectionLoop`) pominięty jako „niewidoczny” (`overworld.py:311`) | do sprawdzenia, czy zmienia liczbę klatek | R3: zweryfikować golden trace'em |
| U9 | NPC: „nieruchomość” zgadywana z liczby kafelków arkusza (`objects.py:49`), kolizje i limit oddalenia odtworzone ręcznie | zachowanie NPC | po R3 (etap NPC), 1:1 z `movement.asm` |
| U10 | `HandleMenuInput` uproszczone, miganie ▼ „co 32 klatki” zamiast liczników `hDownArrowBlinkCount1/2` (`text.py:315,446`) | rytm migania, kursor | etap tekstu |
| U11 | Teksty z regexów; `text_asm`, `sound_*`, `text_decimal`, `text_bcd` pomijane (`text.py:246`) | część tekstów nie działa | etap tekstu: parser poleceń tekstu bez regexów; `text_asm` tylko tam, gdzie PyRed już ma skrypt |
| U12 | Warpy: bez wyjątku `SS_ANNE_BOW`, bez warp padów, `enter_map` bez klatek „lag” z `LoadMapData` (`DisableLCD`…`EnableLCD`, `DelayFrame` w `home/overworld.asm:2297–2398`) (`warps.py:74,136`) | liczba klatek przejścia | etap warpów: liczba klatek z golden trace'u; warp pady poza zakresem |
| U13 | Fabuła: marsz Oaka zastąpiony przejściem ekranu, rywal nie wraca (`story_scripts.py:1,32`) | widoczne | przenieść tak, jak jest (bez nowych funkcji); naprawa = osobna prośba |
| U14 | Walka: uproszczone animacje i przejście, brak `BattleRandom`, efekty ruchów (`battle.py:1,145,206`) | widoczne | przenieść tak, jak jest; `BattleRandom` przy porcie walki |
| U15 | Intro bez animacji Game Freak i OPTION w menu głównym (`intro.py:13`) | widoczne | poza zakresem (nowa funkcja) |
| U16 | Zapasowa pozycja startowa `passable_step_near_center` (`map.py:115`) | tylko narzędzie | zostaje jako narzędzie testowe |
| U17 | **Zatrzask klawiszy** w launcherze: każde stuknięcie trzymane ≥ 3 odczyty joypada (`game_view.py:57,87`) | **zmienia semantykę wejścia**: stuknięcie krótsze niż klatka na GB ginie, a tu trwa 3 klatki — może zamienić „obrót w miejscu” w krok | **pytanie w R0b** |
| U18 | Pętla gry: maks. 4 klatki nadrabiania, nadmiar czasu wyrzucany, prędkość 2×/4× (`game_view.py:159–175`) | OK jako narzędzie | R2: ten sam model w Ruście (limit nadrabiania) |

---

## 5. Model zagrożeń (Krok 1 z `cybersec.md`)

**Typ aplikacji:** aplikacja desktopowa (Rust, jeden proces, okno), dystrybucja: źródła + binarki z GitHub Releases
(macOS/Linux/Windows; workflow przygotowany, nieuruchamiany). Bez sieci, bez uprawnień administratora, bez powłoki,
bez procesów potomnych. Dane Nintendo **nie** są w binarce — czytane z lokalnej kopii pokered.

**Zasoby:** pliki użytkownika (zapisy `.sav`/JSON, ustawienia, postęp), dostępność aplikacji (CPU, RAM, brak zawieszeń),
treść pokazywana w UI/konsoli, integralność wydań (binarka nie jest podmieniona).

**Granice zaufania (dane niezaufane):**
1. katalog pokered (`POKERED_DIR` albo wybór w UI) — ktoś może podsunąć zmodyfikowany klon,
2. pliki `.sav` (mogą pochodzić z internetu),
3. JSON z ustawieniami/postępem/zapisem w katalogu danych aplikacji,
4. zmienne środowiskowe, ścieżki z okien wyboru pliku,
5. łańcuch dostaw: crates.io, GitHub Actions, narzędzie golden trace (PyBoy — tylko u dewelopera, nie w binarce).

**Atakujący:** autor złośliwego forka pokered; autor złośliwego `.sav`; przejęta zależność (crate, akcja GitHuba);
podrobiona binarka. Inny proces na tym samym koncie ma i tak dostęp do plików użytkownika, więc nie jest realnym
wektorem — ale JSON-y i tak walidujemy (uszkodzenie ≠ panika).

**macOS:** pokered w `~/Documents` może wywołać zapytanie TCC o dostęp do folderu Dokumenty przy uruchomieniu z Findera.
To normalne zachowanie systemu, opiszę je w README.

### 5.1. Znaleziska w starym kodzie (Python) — powód wymagań dla Rusta

Tylko potwierdzone albo wprost oznaczone. PoC w katalogu tymczasowym, na kopii kodu, z limitem czasu.

| # | Waga | Plik:linia | Problem + CWE | Scenariusz ataku | Jak potwierdzono | Poprawka w Ruście |
|---|---|---|---|---|---|---|
| PY-1 | średnia | `pyred/asm.py:40-46` | `eval` z białą listą znaków przepuszcza `**` i `<<` bez limitu — CWE-400 (wykonanie kodu zablokowane, CWE-95 nie występuje) | Ktoś publikuje fork pokered z `DEF X EQU 9**9**9**9` w `constants/hardware.inc`; użytkownik go klonuje → PyRed zawiesza się przy imporcie; `1<<10**11` → ok. 12,5 GB RAM | `evaluate('9**9**9')` i `'9**9**9**9'`: brak wyniku w 10 s, proces zabity (kod 142); `'1<<10**9'`: 0,07 s, 141 MB (pamięć rośnie liniowo z wykładnikiem); regex akceptuje `9**9**9**9` | własny parser wyrażeń: `checked_*` na `i64`, limit długości i głębokości, przesunięcie ≤ 63, brak potęgowania (RGBDS używa `**` rzadko — obsłużę z limitem, jeśli wystąpi w pokered), błąd zamiast paniki |
| PY-2 | niska | `pyred/savfile.py:82-84` (wołane z `launcher/save_editor.py:242-248`) | odczyt całego pliku bez sprawdzenia typu i rozmiaru — CWE-400, CWE-20 | użytkownik wskaże w oknie wyboru FIFO, urządzenie albo ogromny plik → zawieszenie lub wyczerpanie pamięci | FIFO bez pisarza: `SavFile.load` zawieszone, zabite po 5 s (kod 142). `/dev/zero` nie testowane celowo (wyczerpałoby pamięć) | tylko zwykły plik (`metadata().is_file()` przed otwarciem i `File::metadata` po), rozmiar dokładnie 32 KiB, odczyt `take(limit)` |
| PY-3 | niska | `pyred/savfile.py:75-79`, `87-95`; `launcher/save_editor.py:361-364` | brak walidacji sumy kontrolnej i zakresów przy odczycie `.sav` — CWE-20 | `.sav` z internetu z losowymi bajtami jest pokazywany jako poprawny; „Wczytaj do gry” teleportuje na `(x, y)` z pliku bez sprawdzenia zakresu | plik 40 000 B losowych bajtów przyjęty, `checksum_ok() = False`, imię gracza `'Xぞぷヅ?ぉU9ぱ??'` | `CalcCheckSum` przy odczycie, zakresy gatunków/ruchów/poziomów/długości imion/pozycji, czytelny błąd w UI |
| PY-4 | niska | `engine.py:256`, `overworld/warps.py:241`, `launcher/app.py:1153,1345`, `launcher/walkthrough_window.py:31`, `launcher/save_editor.py:344`, `savfile.py:219` | zapis plików bez pliku tymczasowego i `rename`, uprawnienia 0644 — CWE-732 (+ utrata danych przy przerwanym zapisie) | przerwanie zapisu (awaria, zabicie procesu, pełny dysk) zostawia ucięty `zapis.json` → przy odczycie „brak zapisu” | uprawnienia 0644 potwierdzone (`ls -la .pyred`); ucięcia nie odtwarzałem | zapis atomowy (temp w tym samym katalogu + `fsync` + `rename`), `0600` |
| PY-5 | niska, **do weryfikacji** | `overworld/map.py:26` → `asm.py:276,295` | etykieta mapy z `stan.json`/`zapis.json` trafia do ścieżki bez walidacji — CWE-22 | zmieniony `stan.json` z `"map": "../../../x"` → odczyt pliku `.asm` spoza pokered; skutek ograniczony do odczytu i błędu parsowania | tylko analiza kodu | etykiety tylko z `MapHeaderPointers` (biała lista); ścieżki `canonicalize` + sprawdzenie prefiksu |

Nie dotyczy / dobrze w starym kodzie: brak sieci, brak `shell=True` (`Popen` z listą argumentów, `app.py:1384`),
brak `pickle`/`yaml`, brak sekretów. `Popen` dziedziczy całe środowisko, ale bez granicy uprawnień (ten sam użytkownik)
to nie jest podatność. W Ruście procesów potomnych nie będzie wcale (decyzja R0b o „Osobnym oknie”).

---

## 6. Propozycja architektury Rust

### 6.1. Workspace

| Crate | Zawartość | Zależności (plan, każda → DECYZJE.md) |
|---|---|---|
| `crates/asm` | bezpieczne parsery pokered: wyrażenia RGBDS, `DEF/EQU`, `const_def`, makra map, `object_event`, `INCBIN`, `.blk`, PNG 2-bit, `pokered.sym`; bezpieczny odczyt plików (typ, rozmiar, `canonicalize`, prefiks) | `png` (dekoder z limitami) |
| `crates/core` | silnik bez okna i bez I/O: zegar, wykonawca `DelayFrame`, joypad, `Wram`/`Hram`, palety, `wTileMap` 20×18 + BG map 32×32, overworld; deterministyczny (ziarno `rDIV` jawnie) | brak (tylko `std`) |
| `crates/launcher` | okno: launcher + gra na środku, jeden proces | `eframe`/`egui` |
| `crates/headless` | N klatek ze skryptem wejść, zrzut PNG, eksport trace'u CSV, porównanie z golden CSV | `png` (koder) |
| dev | testy | `proptest`, `tempfile` |

Bez `clap`, `rand`, `serde` na start (argumenty i CSV ręcznie; JSON dopiero przy zapisach — wtedy `serde_json`
z limitem rozmiaru wejścia). `cargo tree` w R1 potwierdzi brak zależności sieciowych.

### 6.2. `DelayFrame` — propozycja: `async fn` + własny wykonawca (droga a)

- `async fn overworld_loop(g: &Game)` … `delay_frame().await` — kod czyta się 1:1 jak asm (`call DelayFrame`),
  zagnieżdżone procedury (`PrintText` → `PrintLetterDelay`) to zwykłe `.await`, jak `yield from` w Pythonie.
- Wykonawca: jedna przyszłość, `poll` raz na klatkę po `vblank()`; `Waker` z `std::task::Wake` (bez `unsafe`, bez tokio).
  `delay_frame()` zwraca `Pending` raz, potem `Ready`.
- Stan gry poza przyszłością (`Rc<RefCell<…>>` albo uchwyt `Ctx` z krótkimi pożyczkami); lint
  `clippy::await_holding_refcell_ref` jako `deny` pilnuje, żeby żadna pożyczka nie przetrwała `await`. Render czyta stan
  między klatkami.
- Teleport, soft reset, „Pomiń do” = porzucenie przyszłości i utworzenie nowej (jak `self.main = …` w Pythonie).
- Wada: przyszłości nie da się serializować (save-state w środku procedury) — PyRed też tego nie robi.
- **PoC w R2**: `overworld_loop` w wersji minimalnej + test „krok = 16 klatek, iteracja = 2 `DelayFrame`”; jeśli
  pożyczki okażą się nieczytelne, fallback (b) jawne maszyny stanów. Wybór z uzasadnieniem → DECYZJE.md.

### 6.3. Zegar i pętla

`CPU_HZ = 4_194_304`, `CYCLES_PER_FRAME = 70_224` → 59,7275 kl./s, akumulator w `u64` nanosekund (bez dryfu float),
limit nadrabiania (np. 4 klatki), opcje 1×/2×/4× i „PŁYNNE 60” tylko jeśli przetrwają R0b. **Gra w osobnym wątku**
(`std::thread`): wejście jako atomowy bajt przycisków, gotowa klatka 160×144 przez podwójny bufor; UI tylko rysuje
ostatnią klatkę. Dzięki temu żadne okno ani dialog nie zatrzyma gry (problem z `ttk.Combobox`).

### 6.4. Pamięć gry

`struct Wram` / `struct Hram` z polami nazwanymi jak etykiety (`wXCoord` → `x_coord: u8`), w rustdoc pełna nazwa
i adres z `pokered.sym` (commit `3c81434`), plus tabela `pole → symbol` dla trace'ów i `.sav`. Test sprawdza adresy
z lokalnym `pokered.sym`, jeśli jest (inaczej pomijany z komunikatem). Arytmetyka `u8`/`u16`, `wrapping_*` tylko tam,
gdzie asm się przekręca (z komentarzem), `overflow-checks = true` w dev/test. Błędy oryginału zachowane.

### 6.5. GUI

`eframe/egui`: tekstura 160×144 z filtrem „nearest”, skala całkowita 1–4×, motyw jak launcher (akcent `#ed458c`,
panel boczny z falami, karty, PL/EN, tryb ciemny). Bez modalnych blokad; wybór pliku (później) asynchronicznie.

### 6.6. Bezpieczeństwo w kodzie (wymagania od pierwszego commita)

`#![forbid(unsafe_code)]` w każdym crate; `#![deny(missing_docs)]` + `clippy::missing_docs_in_private_items`;
clippy `-D warnings`, `unwrap_used`, `expect_used`, `panic`, a w parserach dodatkowo `indexing_slicing`
i `arithmetic_side_effects` (poza testami). Limity rozmiaru: `.asm` ≤ 2 MiB, `.png` ≤ 1 MiB, `.blk` ≤ 64 KiB,
`.sav` = 32 KiB, `pokered.sym` ≤ 4 MiB (lokalny ma 692 KiB). `proptest` dla parserów. Napisy z `.sav`/JSON czyszczone
ze znaków sterujących przed wypisaniem (CWE-150).

---

## 7. Golden trace (dowód „jak na Game Boyu”)

1. Skrypt wejść: tekst `klatka;przyciski` (np. `0-15;RIGHT`, `16;—`).
2. Emulator w Ruście (`crates/golden`, kandydat `mizu-core`, §9) + `pokered.gbc` z lokalnej kompilacji → CSV z RAM
   na klatkę: `wXCoord`, `wYCoord`, `wWalkCounter`, `wPlayerDirection`, `wPlayerMovingDirection`, `hJoyHeld`,
   `wCurMap`, `hRandomAdd`, `hRandomSub`, … (adresy z `pokered.sym`).
3. Punkt startu: emulator dochodzi skryptem do pokoju Reda / Pallet Town; Rust startuje z tym samym stanem
   (mapa, pozycja, kierunek). Fazy wyrównuję po pierwszej klatce z `wWalkCounter = 7` (OverworldLoop co 2 klatki).
4. Losowość: Rust w trybie testu przyjmuje `hRandomAdd/Sub` z CSV w każdym VBlank (U1).
5. Do repo trafiają tylko skrypty wejść i CSV z liczbami; ROM i zrzuty — nigdy (`.gitignore`).
6. Pallet Town i Route 1 łączy **połączenie map** (poza zakresem) — więc w R3 dwa osobne trace'y (start na każdej mapie),
   bez przechodzenia przez krawędź.

---

## 8. Plan etapów (z promptu, z doprecyzowaniem)

- **R0b** — pytania o każdy przycisk launchera (29 pozycji + osobno przyciski edytora save'ów i okna walkthrough)
  + zatrzask klawiszy (U17). Lista z kodem się zgadza (numery linii z `app.py` sprawdzone); poza listą jest jeszcze
  przycisk „⚙ Ustawienia” (`app.py:874`, czysto interfejs) i opcja „Pokaż przycisk prędkości” (część #9).
- **R1** — repo, `.gitignore` przed pierwszym `git add`, workspace, lints, `deny.toml`, `SECURITY.md`, LICENSE MIT,
  README/CHANGELOG PL+ENG, `docs/`, workflowy CI/Release/CodeQL/Scorecard/Dependabot (nieuruchomione).
- **R2** — zegar + PoC `DelayFrame`, joypad 1:1, `Wram/Hram`, palety + fade'y, `Random_`, parser pokered + `proptest`,
  render PalletTown/ViridianCity do PNG i porównanie z PyRed i PyBoy (lokalnie), pomiary Python vs Rust.
- **R3** — chodzenie klatka w klatkę + golden trace + minimalny launcher. **Stop i raport.**

## 9. Odpowiedzi właściciela (2026-11-27)

1. **Repo:** osobny katalog projektu, kod od zera; PyRed służy wyłącznie jako przykład.
   Stary projekt i `pokered/` są wykluczone z gita (przed pierwszym `git add`).
2. **pokered:** świeży klon pret/pokered w `pokered/` (ten sam commit `3c81434` co w PyRed), zbudowany lokalnie
   `make red` (rgbds 1.0.4) — SHA1 `pokered.gbc` = `ea9bcae6…`, zgodny z `roms.sha1`. Poza gitem.
3. **Golden trace bez Pythona:** narzędzie w Ruście. Kandydat: crate `mizu-core` 1.3.0 (MIT, dokładny emulator DMG/CGB)
   jako zależność **tylko narzędzia** `crates/golden` (nie trafia do binarki aplikacji). API (odczyt RAM, wejścia na klatkę)
   sprawdzę PoC-iem w R3; jeśli się nie nada — inny crate albo własny minimalny emulator SM83 do śledzenia RAM
   (decyzja → DECYZJE.md). PyBoy nie jest używany.
4. **Narzędzia zainstalowane:** rustup 1.29.3 (Homebrew, keg-only, `/usr/local/opt/rustup/bin`), Rust 1.100.0
   z clippy i rustfmt jako domyślny toolchain, `cargo-deny` i `cargo-audit` w `~/.cargo/bin`. `rust-toolchain.toml`
   przypina `1.100.0`. Żeby `cargo` z rustup był domyślny w terminalu, trzeba dopisać do `~/.zprofile`:
   `export PATH="/usr/local/opt/rustup/bin:$HOME/.cargo/bin:$PATH"` (nie zmieniałem tego pliku).
5. **Dokumentacja:** README i CHANGELOG dwujęzycznie (PL, potem ENG); układ i ton jak w MacPeach/strings_finder
   (sekcje „Wersja PL / Wersja ENG”, `SECURITY.md` dwujęzyczny, `docs/bezpieczenstwo/`, testy regresji po jednym na
   znalezisko, akcje przypięte do SHA, `permissions` minimalne, Dependabot, gitleaks, CodeQL, Scorecard, wydania
   z `SHA256SUMS` i atestacją). Commity lokalnie po każdym kroku; **bez** pushowania i bez repo na GitHubie.
6. **Przyciski launchera:** `docs/DECYZJE-MENU.md` (ETAP R0b), m.in. tryb **PAIN/PORSCHE**.
