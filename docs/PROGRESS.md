# RustRed — postęp i zasady pracy (przekazanie do nowej sesji)

Stan na 2026-12-19 (po R44, wydanie v0.38.0 z R44; wcześniej v0.37.0 — R43; wcześniej v0.36.0 — R42; wcześniej v0.35.0 — R41; wcześniej v0.34.0 — R40; wcześniej v0.33.0 — R39; wcześniej v0.32.0 — R38; wcześniej v0.31.0 — R37; v0.30.0 — R36; v0.29.0 — R35; v0.28.0 — R34; wcześniej v0.27.0 — R33; v0.26.0 — R32; v0.25.0 — R31; v0.24.0 — R30; v0.23.0 — R29; v0.22.0 — R28; v0.21.0 — R27; v0.20.0 — R26; v0.19.0 — R25; v0.18.0 — R24; v0.17.0 — R23, v0.16.0 — R22, v0.15.0 — R21, v0.14.0 — R20, v0.13.0 — R19, v0.12.0 — R18, v0.11.0 — R17, v0.10.0 — R16, v0.9.0 — R15, v0.8.0 — R14, v0.7.0 — R13,
v0.6.0 — R12, v0.5.0 — R11, v0.4.x — R9, R10, procesy D71 i D72). Plan kroków ze statusami: [PLAN.md](PLAN.md).
Sprawdzone: `cargo test --workspace` z `POKERED_DIR` i na czystym klonie pokered → 519 testów, 0 nieudanych; clippy
(z cechami i bez), rustdoc, fmt, `cargo deny`, `cargo audit`, gitleaks bez uwag.

## Stan

**ETAP R44 (pozostałe wspólne zdarzenia map) jest UKOŃCZONY** bez podziału (D110): kod `70b53e0`, raport
[etapy/ETAP-R44.md](etapy/ETAP-R44.md); pomocnicy Oaka w bramach Route 2, 11 i 15, strona Pokédexu z mapy
(`DisplayPokedex`), strzałki obracające (`LoadSpinnerArrowTiles`, skrypt Viridian Gym), lornetki, PC Billa, skamieliny,
zeszyt i tablice (`hidden_text_predef`); 6 nowych golden trace'ów (`pomocnik`, `lornetka`, `pokedex_tablica`,
`strzalki`, `szkola`, `pc_billa` — razem 109), dawne zgodne. UI bez zmian. Kolejka kroków i Walkthrough bez zmian.
Następny krok: **R45** (nagrania i powtórki, D101). Wydane jako v0.38.0 (przegląd różnicy od v0.37.0 bez znalezisk, PoC parsera strzałek i zapisu RLE).

**ETAP R43 (wspólne zdarzenia map) jest UKOŃCZONY** z podziałem D71 (D109): kod `3caec5c`, raport
[etapy/ETAP-R43.md](etapy/ETAP-R43.md); wymiany z NPC z pełną animacją wymiany (`InternalClockTradeAnim`), ukryte
teksty z logiką (posągi sal, ławki z błędem oryginału, czasopisma, plakat Oaka, mapa na ścianie, posągi Indigo
Plateau), winda w Celadon Mart, `ReplaceTileBlock` z przełącznikiem Pokémon Mansion 1F, wszystkie rodzaje
`DisplayTwoOptionMenu`; 5 nowych golden trace'ów (`wymiana`, `winda`, `przelacznik`, `lawka`, `mapa_sciana` — razem
103), dawne zgodne. UI bez zmian. Kolejka kroków i Walkthrough bez zmian. D109: **R44** pozostałe wspólne zdarzenia
(pomocnicy Oaka, `display_pokedex`, kafelki obracające, część ukrytych zdarzeń), dawne R44–R66 to R45–R67. Następny
krok: **R44**. Wydane jako v0.37.0 (przegląd różnicy od v0.36.0 bez znalezisk, PoC parsera `map_events`).

**ETAP R42 (rower, Surf, Fly i wędki) jest UKOŃCZONY** bez podziału (D108): kod `5b1d520`, raport
[etapy/ETAP-R42.md](etapy/ETAP-R42.md); rower z torby (`IsBikeRidingAllowed`, grafika roweru, `CheckForceBikeOrSurf`),
SURF z menu drużyny (wejście, `CollisionCheckOnWater`, zejście), FLY (mapa lotu, ptak w `_LeaveMapAnim`/`EnterMapAnim`),
wędki OLD / GOOD / SUPER ROD (`FishingAnim`, walka z rybą); 4 nowe golden trace'y (`rower`, `surf`, `lot`, `wedka` —
razem 98), dawne zgodne. UI bez zmian. Kolejka kroków i Walkthrough bez zmian. Następny krok: **R43** (wspólne
zdarzenia map). Wydane jako v0.36.0 (przegląd
różnicy od v0.35.0 bez znalezisk).

**ETAP R41 (ruchy pola) jest UKOŃCZONY** bez podziału (D107): kod `cc7d168`, raport
[etapy/ETAP-R41.md](etapy/ETAP-R41.md); z menu drużyny CUT (drzewo, trawa, `RedrawMapView`), STRENGTH (krzyk, głaz
z kurzem), FLASH, DIG, TELEPORT, sprawdzenie odznak; warpy lochów (`IsPlayerOnDungeonWarp`, `DungeonWarpList`,
`LeaveMapThroughHoleAnim`) ze skryptami Seafoam Islands 1F, B1F, B2F; 4 nowe golden trace'y (`ciecie`, `teleport`,
`flash_dig`, `sila_dziura` — razem 94), dawne zgodne. UI bez zmian. Kolejka kroków i Walkthrough bez zmian (kroki
„jeszcze nie działa” czekają na skrypty map). Następny krok: **R42** (rower, Surf, Fly, wędki). Wydane jako v0.35.0 (przegląd
różnicy od v0.34.0 bez znalezisk).

**ETAP R40 (karta trenera i TOWN MAP z torby) jest UKOŃCZONY** bez podziału (D106): kod `ad99ff6`, raport
[etapy/ETAP-R40.md](etapy/ETAP-R40.md); karta trenera w menu START (`StartMenu_TrainerInfo`, `DrawTrainerInfo`,
`DrawBadges`; grafika z `rustred_asm::trainer_card`), przedmiot TOWN MAP (`DisplayTownMap`, `TownMapOrder`); 2 nowe
golden trace'y (`karta_trenera`, `town_map` — razem 90), dawne zgodne. UI bez zmian. Kolejka kroków i Walkthrough bez
zmian („mapa_od_daisy” czeka na skrypt Daisy — R46). Następny krok: **R41** (ruchy pola). Wydane jako v0.34.0 (przegląd
różnicy od v0.33.0 bez znalezisk).

**ETAP R39 (pozostałe przedmioty) jest UKOŃCZONY** z podziałem D71 (D105): kod `a375682`, raport
[etapy/ETAP-R39.md](etapy/ETAP-R39.md); Escape Rope z animacją wyjścia i wejścia (`HandleFlyWarpOrDungeonWarp`,
`_LeaveMapAnim`, `EnterMapAnim`), Repel z wygaśnięciem, X… / GUARD SPEC. / DIRE HIT w walce, POKé DOLL, POKé FLUTE,
PP UP / ETHER / ELIXER, COIN CASE, EXP. ALL, lek bez drużyny; 5 nowych golden trace'ów (`repel`, `przedmioty_walka`,
`pp_przedmioty`, `lina`, `exp_all` — razem 88), dawne zgodne. UI bez zmian. Kolejka kroków i Walkthrough bez zmian
(„flet” i „snorlax” czekają na skrypty map R54/R55). D105: **R40** karta trenera i TOWN MAP z torby, dawne R40–R65
to R41–R66. Następny krok: **R40**. Wydane jako v0.33.0 (przegląd różnicy od v0.32.0 bez znalezisk).

**ETAP R38 (komputery PC) jest UKOŃCZONY** bez podziału (D104): kod `a4a317e`, raport
[etapy/ETAP-R38.md](etapy/ETAP-R38.md); menu komputera w Centrum, PC Billa z 12 pudełkami w SRAM, PC gracza, PC Oaka,
statystyki MEW, kasowanie zapisu z ekranu tytułowego; 4 nowe golden trace'y (`pc_gracz`, `pc_bill`, `pc_pudelko`,
`kasowanie_zapisu` — razem 83), dawne zgodne. UI bez zmian. Kolejka kroków i Walkthrough bez zmian. Następny krok:
**R39** (pozostałe przedmioty i karta trenera). Wydane jako v0.32.0 (przegląd różnicy od v0.31.0 bez znalezisk).

**ETAP R37 (Centrum Pokémon i przedmioty na mapie) jest UKOŃCZONY** bez podziału (D103): kod `e0592d9`, raport
[etapy/ETAP-R37.md](etapy/ETAP-R37.md); siostra z maszyną leczącą w 11 Centrach, `PickUpItem`, ukryte przedmioty
i monety, Itemfinder, recepcja klubu bez kabla, `GivePokemon` (MAGIKARP); parser `rustred_asm::events`; 4 nowe golden
trace'y (`centrum`, `przedmiot_mapa`, `ukryty_przedmiot`, `monety` — razem 79), dawne zgodne. UI bez zmian. Kolejka
kroków i Walkthrough bez zmian (żaden krok „jeszcze nie działa” nie zależał od R37). Wydane jako v0.31.0 (przegląd różnicy od v0.30.0 bez znalezisk).

**ETAP R36 (TM/HM i kamienie ewolucyjne) jest UKOŃCZONY** (D102): kod `a5674d2`, raport
[etapy/ETAP-R36.md](etapy/ETAP-R36.md); `ItemUseTMHM`, `ItemUseEvoStone`, ABLE / NOT ABLE, nazwy i ceny TM, parser
`rustred_asm::machines`; 4 nowe golden trace'y (`tm_nauka`, `hm_lista`, `kamien`, `sklep_tm` — razem 75), dawne zgodne.
Znaczniki `[R36]` odłożonych części przepisane na R37–R55. UI bez zmian. Wydane jako v0.30.0 (przegląd różnicy od v0.29.0 bez znalezisk).

**ETAP R35 (osobne okno #10) jest UKOŃCZONY** bez podziału (D100): kod `c419b60`, raport
[etapy/ETAP-R35.md](etapy/ETAP-R35.md); viewport egui tego samego procesu (`okno_gry.rs`), klawiatura tylko z okna
z ekranem gry, F1 i BEST jak w oknie głównym, powrót etykietką albo zamknięciem okna. 416 testów, golden bez zmian.
Zrzuty `zrzuty/r35_*` (główne z grą w osobnym oknie, okno gry; jasny/ciemny × PL/EN, do tego 1×) — zgodne ze stylem
`docs/design/` (etykietki, paleta z `motyw.rs`); okno gry na zrzutach osadzone (ramka egui zamiast systemowej). Następny
krok: **R36** (plan do v1.0.0: D101). Wydane jako v0.29.0 (przegląd różnicy od v0.28.0 bez znalezisk).

**ETAP R34 (nakładka F1, jakość PAIN / BEST, LOKACJE, zapisy) jest UKOŃCZONY** z podziałem D99: kod `00cee7a`,
raport [etapy/ETAP-R34.md](etapy/ETAP-R34.md); nakładka debugowania F1 (warstwy, legenda, HUD; dane z gry na końcu
VBlank, tylko odczyt), Ustawienia → „Jakość obrazu” BEST (paleta SGB mapy z `SetPal_Overworld`), LOKACJE 221 jak
PyRed (numer `UndergroundPathRoute7Copy` z `MapHeaderPointers`), zapis bez nadpisania przy > 1000 plikach. 411 testów,
golden bez zmian. Zrzuty `zrzuty/r34_*` (główne z F1 + BEST, HUD, Ustawienia; jasny/ciemny × PL/EN). D99: **R35**
osobne okno (#10), **R36** dalsza gra ze znaczników `[R36]`. Wydane jako v0.28.0 (przegląd różnicy od v0.27.0 bez znalezisk).

**ETAP R33 (Walkthrough #4) jest UKOŃCZONY** bez podziału (D97): kod `7f21837`, raport
[etapy/ETAP-R33.md](etapy/ETAP-R33.md); pozycja „Walkthrough” w panelu, okno niemodalne z 40 krokami w 12
rozdziałach (`rustred_core::walkthrough`, klucze kolejki `STORY_STEPS`), warunki z `wEventFlags`/`wTownVisitedFlag`
(port, VBlank) i odwiedzonych map, ręczne odhaczanie, teleport przez kolejkę, pasek postępu i siatka; stan
w `walkthrough.txt`. Na polecenie właściciela (D98): każdy zapis to nowy `RustRed-NNNN.sav`, start z najnowszego,
„Wczytaj grę” = okno wyboru zapisu. 394 testy, golden bez zmian. Zrzuty okien: `zrzuty/r33_*` (jasny/ciemny × PL/EN:
główne, walkthrough, wczytaj) — zgodne ze stylem `docs/design/` (karty, etykietki, paleta z `motyw.rs`); znaki ▾ ▸ ✓
rysowane wektorowo. Wydane jako v0.27.0 (przegląd: znalezisko niskie `nastepna_sciezka` > 1000 wpisów → R34).

**ETAP R32 (kolejka „Następne kroki gry”) jest UKOŃCZONY** bez podziału (D96): kod `63b0e42`, raport
[etapy/ETAP-R32.md](etapy/ETAP-R32.md); 61 kroków (intro 1–6 + fabuła do Hall of Fame, 26 działa, 35 „jeszcze nie
działa”), teleport ze „stanem po” wcześniejszych krokach w działającej grze (`HostRequest::StoryStep`) albo nowa gra
od kroku, etapy intro od tytułu/menu/Oaka/imion, „Wykonane” w `kroki.txt`, „Następna interakcja”. 373 testy, golden
bez zmian. Zrzuty okna: kolejka bez zmian w `docs/design/` (nowa karta jak karta teleportów PyRed, motyw z
`motyw.rs`; znaki ⚑ ↺ ✓ z PyRed pominięte — brak w SF). Wydane jako v0.26.0.

**ETAP R31 (edytor save'ów #19) jest UKOŃCZONY** z podziałem D95: kod `9e66569`, raport
[etapy/ETAP-R31.md](etapy/ETAP-R31.md); okno niemodalne „Podgląd save'ów” (E1–E9): „Gra na żywo” (migawka WRAM,
`HostRequest::{EditorRead, EditorWrite}`) i „Plik .sav…” (pole ścieżki), imiona, pieniądze, drużyna (zastosuj, dodaj,
ulecz, usuń), listy z wyszukiwarką, walidacja przed wczytaniem do gry. Golden bez zmian. D95: **R32** kolejka kroków,
**R33** Walkthrough, **R34** F1, osobne okno, PAIN/BEST, LOKACJE. Wydane jako v0.25.0.

**ETAP R30 (zapamiętywanie ustawień launchera) jest UKOŃCZONY** bez podziału (D94): kod `755f493`, raport
[etapy/ETAP-R30.md](etapy/ETAP-R30.md); `ustawienia.txt` (`klucz=wartość`, bez nowych zależności) w katalogu danych —
motyw, język, #9, #12, PAIN/PORSCHE, #24, #27–#29; zapis atomowy po każdej zmianie (`pliki.rs`, wspólny z `.sav`);
`RustRed.sav` przy starcie przez `validate_sav` (zakresy → pusty SRAM). Golden bez zmian. Następny krok: **R31 —
pełny launcher**. Wydane jako v0.24.0.

**ETAP R29 (zapis i wczytanie gry) jest UKOŃCZONY** z podziałem D93: kod `3636a9a`, raport
[etapy/ETAP-R29.md](etapy/ETAP-R29.md); nowe golden `zapis` (1246 klatek) i `wczytaj` (1777); SAVE z menu START (także
„older file will be erased”), SRAM 32 KiB w `Gb::sram`, CONTINUE po soft resecie, przyciski #2 „Zapisz grę” i #3
„Wczytaj grę” (`RustRed.sav` w katalogu danych, zapis atomowy 0600, walidacja). D93: **R30** zapamiętywanie ustawień
launchera, **R31** pełny launcher. Wydane jako v0.23.0.

**ETAP R28 (AREA w Pokédexie) jest UKOŃCZONY** bez podziału (D92): kod `bf17ecc`, raport
[etapy/ETAP-R28.md](etapy/ETAP-R28.md); nowe golden `area_nieznany` (389 klatek) i `area_gniazda` (599); mapa regionu
z RLE, gniazda gatunku z danych dzikich Pokémonów migające co 25 klatek, gracz, „AREA UNKNOWN”; VBlank w długiej
pracy z zegara cykli (w testach z wyroczni). Wydane jako v0.22.0. Następny krok: **R29 — prawdziwe `.sav`**.

**ETAP R27 (sklep i Pokédex z menu START) jest UKOŃCZONY** z podziałem D91: kod `3df441d`, raport
[etapy/ETAP-R27.md](etapy/ETAP-R27.md); nowe golden `sklep` (1554 klatki), `pokedex_menu` (716), `ocena` (962); sklep
(BUY / SELL / QUIT, ceny, pół ceny, za mało pieniędzy), Pokédex z menu START (lista, DATA, CRY, QUIT), ocena Oaka. D91:
R28 AREA (mapa gniazd), R29 `.sav`, R30 pełny launcher. Wydane jako v0.21.0.

**ETAP R26 (paczka, Pokédex, mama) jest UKOŃCZONY** z podziałem D90: kod `452ccbf`, raport [etapy/ETAP-R26.md](etapy/ETAP-R26.md);
nowe golden `paczka` (2100 klatek), `pokedex` (4694 klatki), `mama` (819); Viridian City (starzec), Viridian Mart
(paczka, druga tabela tekstów), kroki 15–17 laboratorium, leczenie u mamy (melodia 136 klatek). D90: R27 sklep
i Pokédex z menu START, R28 `.sav`, R29 pełny launcher. Wydane jako v0.20.0.

**ETAP R25 (trenerzy na mapie) jest UKOŃCZONY** bez podziału (D89): kod `4698eeb`, raport [etapy/ETAP-R25.md](etapy/ETAP-R25.md);
nowe golden `trener_wzrok` (6882 klatki) i `trener_rozmowa` (10 904); ogólny skrypt trenerów dla 25 map, „Następny
przeciwnik” w launcherze, poprawka `rDIV` w grze. Wydane jako v0.19.0.

**ETAP R24 (walka z trenerem i rywal w laboratorium) jest UKOŃCZONY** z podziałem D88: kod `d9201a5`, raport
[etapy/ETAP-R24.md](etapy/ETAP-R24.md); 292 testy, 60 golden (nowe `rywal_wygrana` 4625, `rywal_porazka` 5765,
`trener_zmiana` 4588 klatek); D88 (R25 trenerzy na mapie i „Następny przeciwnik”, R26 paczka, R27 `.sav`, R28
launcher; `poke` po `start walka`). Wydane jako v0.18.0.

**ETAP R23 (torba z menu START) jest UKOŃCZONY** bez podziału: kod `ff12d8c`, raport
[etapy/ETAP-R23.md](etapy/ETAP-R23.md); 282 testy, 57 golden (nowe `torba_start` 2426, `torba_witaminy` 1657,
`torba_ewolucja` 2262 klatki); D87 (pętla menu poza walką ≈ 69 obrotów na klatkę z wyrocznią liczników migania,
`SFX_GET_ITEM_1` 73 klatki, drugie przerwanie `CalcStat`). Wydane jako v0.17.0.

**ETAP R22 (ekran statusu i menu drużyny z menu START) jest UKOŃCZONY**: kod `473099b`, raport
[etapy/ETAP-R22.md](etapy/ETAP-R22.md); 275 testów, 54 golden (nowe `druzyna_start` 1086, `dziki_statystyki` 1679 klatek);
D86 (podział: R23 torba z menu START, R24 trenerzy, R25 paczka, R26 `.sav`, R27 launcher; `WaitForSoundToFinish`
czeka też na perkusję muzyki). Wydane jako v0.16.0.

**ETAP R21 (Poké Ball i łapanie) jest UKOŃCZONY**: kod `03e0a6f`, raport [etapy/ETAP-R21.md](etapy/ETAP-R21.md);
269 testów, 52 golden (nowe `dziki_lapanie` 4894, `dziki_przezwisko` 3905, `dziki_pc` 3530 klatek); D85 (bez
podziału; nowe miejsca VBlank po złapaniu, kolumny pudełka PC w trace'ach). Wydane jako v0.15.0.

**ETAP R20 (torba i leki w walce) jest UKOŃCZONY**: kod `617be95`, raport [etapy/ETAP-R20.md](etapy/ETAP-R20.md);
259 testów, 49 golden (nowe `dziki_torba` 2015, `dziki_torba_leki` 2439 klatek); D84 (podział: R21 Poké Ball
i łapanie, R22 ekran statusu, drużyna i torba z menu START, R23–R26 dalsze kroki; pętla menu w walce 76 obrotów na
klatkę). Wydane jako v0.14.0.

**ETAP R19 (drużyna w walce) jest UKOŃCZONY**: kod `c606ad9`, raport [etapy/ETAP-R19.md](etapy/ETAP-R19.md);
253 testy, 47 golden (nowe `dziki_druzyna` 4695, `dziki_nastepny` 3840, `dziki_nastepny_ucieczka` 2418 klatek); D83
(podział: R20 torba i łapanie, R21 ekran statusu i drużyna z menu START, R22–R25 dalsze kroki). Wydane jako v0.13.0.

**ETAP R18 (przyspieszacze PORSCHE) jest UKOŃCZONY**: kod `89291fb`, raport [etapy/ETAP-R18.md](etapy/ETAP-R18.md);
250 testów, 44 golden bez zmian; D82 (przyspieszacz zmienia czas rzeczywisty, nie liczbę klatek: silnik oznacza
odcinki w `HostPort`, host `porsche::Przyspieszacz` liczy 2×/4×/64× i podaje przyciski). Wydane jako v0.12.0.

**ETAP R17 (animacje ataków) jest UKOŃCZONY**: kod `7d86145`, raport [etapy/ETAP-R17.md](etapy/ETAP-R17.md);
238 testów, 44 golden (nowe `dziki_animacje` 2081, `dziki_animacje_efekty` 3502, `dziki_animacje_ekran` 3275,
`dziki_animacje_ataki` 3864, `dziki_animacje_blyski` 3151 klatek); D81 (przyspieszacze PORSCHE → R18, dalsze kroki +1;
silnik czasu `Audio2` dla efektów i krzyków w walce; falujący ekran; nowe miejsca VBlank). Wydane jako v0.11.0. Następny krok:
R18.

**ETAP R16 (nauka ruchu i ewolucja) jest UKOŃCZONY**: kod `da93b6d`, raport [etapy/ETAP-R16.md](etapy/ETAP-R16.md);
231 testów, 39 golden (nowe `dziki_nauka` 4133, `dziki_ewolucja` 2884, `dziki_ewolucja_stop` 2408 klatek); D80
(VBlank w `CalcLevelFromExperience` rozwiązany — D78, `CalculateModifiedStats` dla 4 statystyk, `SFX_LEVEL_UP` 133,
`SFX_GET_ITEM_2` 181). Wydane jako v0.10.0.

**ETAP R15 (Transform i Substitute) jest UKOŃCZONY**: kod `22b1363`, raport [etapy/ETAP-R15.md](etapy/ETAP-R15.md);
228 testów, 36 golden (nowe `dziki_substytut` 8729, `dziki_transform` 4356 klatek); D79 (`wTempPic` w unii
z `wOverworldMap`, czas dekompresji obrazka z wyroczni, nowe miejsca VBlank). Wydane jako v0.9.0.

**ETAP R14 (ruchy kopiujące i nieposłuszeństwo) jest UKOŃCZONY**: kod `df893e1`, raport
[etapy/ETAP-R14.md](etapy/ETAP-R14.md); 223 testy, 34 golden (nowe `dziki_kopiujace` 9211, `dziki_nieposluszenstwo` 8557
klatek); D78 (Transform i Substitute → R15, dalsze kroki +1).

**ETAP R13 (ruchy wieloturowe) jest UKOŃCZONY**: kod `cd62f50`, raport [etapy/ETAP-R13.md](etapy/ETAP-R13.md);
221 testów, 32 golden (nowe `dziki_wiazanie` 9159, `dziki_dwuturowe` 4819, `dziki_wielokrotne` 9831 klatek); D77
(punkt wznowienia tury, `ExecuteEnemyMoveDone`, wyrocznie z `hWhoseTurn`).

**ETAP R12 (efekty jednoturowe i trucizna poza walką) jest UKOŃCZONY**: kod `a02890b`, raport
[etapy/ETAP-R12.md](etapy/ETAP-R12.md); 218 testów, 29 golden (nowe `trucizna_mapa`, `dziki_ochrona`, `dziki_haze`,
`dziki_leczenie`, `dziki_pay_day`, `dziki_wybuch`, `dziki_jump_kick`); D75 (Substitute → R14, wyrocznia stanu kolumn,
długości dźwięków trafienia).

**ETAP R11 (statusy) jest UKOŃCZONY**: kod `b101778`, raport [etapy/ETAP-R11.md](etapy/ETAP-R11.md); 210 testów,
22 golden (nowe `dziki_statusy` 7741, `dziki_sen` 5137, `dziki_paraliz` 5385 klatek); D73 (wyrocznia `# pc` z BC, DE
i `+N`, trucizna poza walką → R12).

**ETAP R10 (omdlenie Pokémona gracza i porażka) jest UKOŃCZONY**: kod `3ded648`, raport
[etapy/ETAP-R10.md](etapy/ETAP-R10.md); 204 testy, 19 golden (nowy `dziki_porazka`, 3577 klatek); D69 (podział
dawnego R10 na R10–R13), D70.

**ETAP R9 (dzikie walki do zwycięstwa) jest UKOŃCZONY** (nowa numeracja D68: R9 = dawne R9a + R9m + R9b1). R9a
(spotkanie, wejście do walki, ucieczka): kod `5f82e17` + dokumentacja,
raport [etapy/ETAP-R9a.md](etapy/ETAP-R9a.md); 199 testów, 16 golden trace'ów zgodnych. **R9m (pomiar czasów 151
gatunków) UKOŃCZONY**: kod `08a04db`, raport [etapy/ETAP-R9m.md](etapy/ETAP-R9m.md); 200 testów. **R9b1 (tura
walki do zwycięstwa) UKOŃCZONY**: kod `6d3d241`, raport [etapy/ETAP-R9b1.md](etapy/ETAP-R9b1.md); 202 testy,
18 golden (nowy `dziki_wygrana`, 2977 klatek), wyrocznie VBlank D67. Krok 8b (R8b): kod `4cbb263`. Krok 8a (R8a): kod `ff3554f`. Krok 7b (R7b): kod `cb4b9f4`. Krok 7a (R7a): kod `d129932`. Krok 6 (R6): kod `a042d75`. Krok 5 (R5): kod `74d43dd`, przełącznik w oknie
głównym `31ed074`. Krok 4 (R4): kod `3c96dce`, dokumentacja `c0a4e9d`.

**Etap W (wygląd jak PyRed [Hardware] / Strings Finder) — UKOŃCZONY**: W0 `0f1f105`, W1–W7 `72ebb25` + dokumentacja,
raport [etapy/ETAP-W.md](etapy/ETAP-W.md). Właściciel odpowiedział na P1–P8 (`DESIGN_SPEC.md` §12).

Różnice zrzutów ze wzorcem (W7): brak niezamierzonych; celowe — logo konsoli zamiast flagi, „Zakończ” na dole panelu,
tytuł „RustRed” bez spacji, układ obszaru głównego jak PyRed, ikony zamiast znaków „⚙/⏸/▶”. Nie sprawdzono wzrokowo:
osobnych okien Ustawień/„O projekcie” jako okien systemowych (zrzut tylko w wersji osadzonej), kliknięć myszą,
Windows/Linux.

## Decyzje R0b w kodzie (sprawdzone 2026-11-27, po etapie W)

Źródło: odpowiedzi właściciela z okna pytań w sesji `4d52f5af` (17 odpowiedzi, zgodne z `DECYZJE-MENU.md`) i kod
`crates/launcher`, `crates/core/src/port.rs`.

| # | Decyzja | Stan w kodzie | Krok |
|---|---|---|---|
| 1 | jeden „Odpal grę”, tylko w panelu bocznym | ✅ pozycja menu, bez skrótu; start od ekranu copyright (R7a) | — |
| 2, 3 | Zapisz / Wczytaj jako prawdziwy `.sav` | ✅ SRAM 32 KiB, zapis atomowy, walidacja; od R33 (D98) nowy `RustRed-NNNN.sav` przy każdym zapisie, okno wyboru zapisu | R29, R33 |
| 4 | Walkthrough (okno niemodalne) | ✅ 40 kroków, 12 rozdziałów, warunki z flag i map, teleport, siatka | R33 |
| 5 | jeden „Zatrzymaj grę” w panelu | ✅ | — |
| 6 | „Pauza” / „Graj dalej” | ✅ etykietka pod ekranem | — |
| 7, 8, 14, 15, 22, 26 | Usuń (Klatka, Wznów/`stan.json`, startery, Ulecz, miasta w menu, PŁYNNE 60) | ✅ nie ma ich; nic nie jest zapisywane po krokach | — |
| 9 | prędkość ukryta w Ustawieniach, trzymana spacja = 4× | ✅ `Wspolne::predkosc`, `Wspolne::porsche` | — |
| 10 | osobne okno z tą samą grą | ✅ etykietka pod ekranem, viewport tego samego procesu, powrót jednym kliknięciem (`okno_gry.rs`) | R35 |
| 11, 17, 20 | kolejka „Następne kroki gry” + „Następna interakcja” | ✅ karta między konsolą a LOKACJAMI, 61 kroków (`core::story`, `launcher::kroki`, `kroki.txt`), etykietka „Następna interakcja” | R32 |
| 12 | powiększenie domyślnie 3×, zmiana w Ustawieniach | ✅ | — |
| 13 | nakładka debugowania F1 | ✅ warstwy (zablokowane, drzewa, warpy, tabliczki, NPC, ukryte), legenda, HUD; F1 i pole wyboru pod ekranem (`nakladka.rs`, `tools::debug_overlay`) | R34 |
| 16 | Dzika walka przez `TryDoWildEncounter` | ✅ etykietka pod ekranem (`tools::force_wild_encounter`; tura do zwycięstwa — R9; statusy — R11; efekty jednoturowe — R12; wieloturowe — R13; kopiujące i nieposłuszeństwo — R14; Transform, Substitute — R15; nauka ruchu i ewolucja — R16) | — |
| 17+ | „Następny przeciwnik” (trenerzy w lokacji) | ✅ R25 (25 map z przeniesionym skryptem trenerów; reszta — komunikat) | R25 |
| 18 | Następny dziki — trawy bieżącej mapy w kółko | ✅ etykietka pod ekranem (`tools::next_grass`) | — |
| 19, E1–E9 | edytor save'ów | ✅ okno niemodalne „Podgląd save'ów”: Gra na żywo / Plik .sav…, imiona, pieniądze, drużyna, listy z wyszukiwarką | R31 |
| 21 | LOKACJE z wyszukiwarką i teleportem | ✅ 221 pozycji, cała lista zgodna z PyRed (`tests/lokacje.rs`) | R34 |
| 23 | konsola + Wyczyść, limit linii, czyszczenie znaków sterujących | ✅ limit 500, CWE-150 | — |
| 24 | Szybki tekst (sam wył., włączany przez PORSCHE) | ✅ Ustawienia → Szybki tekst (`HostPort::set_porsche`) | — |
| 25 | Jakość PAIN / BEST (dawniej OG / BEST) | ✅ Ustawienia → „Jakość obrazu”; BEST = paleta SGB mapy (`SetPal_Overworld`) | R34 |
| 27, 28, 29 | Szybkie walki, animacje 4×, A pomija — część PORSCHE | ✅ Ustawienia: Szybkie walki, przyspieszenie animacji 1×/2×/4×, A pomija (`porsche::Przyspieszacz`, D82) | — |
| 30 | Wersja Red / Blue (D62, zadanie dodatkowe) | ❌ brak (dziś tylko Red) | RB (przy R9) |
| — | **przełącznik PAIN \| PORSCHE** (domyślnie PORSCHE) | ✅ okno główne pod opisem (D44); ustawia #24, #27–#29 naraz, przy mieszanych żaden segment (R18) | — |
| — | zatrzask klawiszy: stuknięcie krótsze niż klatka = jedna klatka | ✅ `HostPort::tapped` | — |
| — | tryb ciemny, PL/EN, O projekcie, Zakończ | ✅ (etap W) | — |
| — | zapamiętywanie ustawień | ✅ `ustawienia.txt` w katalogu danych (motyw, język, #9, #12, PAIN/PORSCHE, #24, #27–#29) | R30 |

Repozytorium: `github.com/PainPorsche/RustRed` (publiczne od 2026-11-28, wydania v0.1.0–v0.4.2, D52; proces wydań — D71; pobieranie danych gry — D61).

## Decyzje techniczne i architektoniczne (nie zmieniać)

Pełna lista z uzasadnieniami: [DECYZJE.md](DECYZJE.md) (D1–D51) i [DECYZJE-MENU.md](DECYZJE-MENU.md). Najważniejsze:

| Decyzja | Uzasadnienie |
|---|---|
| Port **wysokiego poziomu procedur asm** z pret/pokered (commit `3c81434`), nie emulator; pokered = źródło prawdy, PyRed tylko przykład | prompt właściciela |
| `DelayFrame` = `delay_frame(gb).await`; własny wykonawca `exec::Task` z `Waker::noop`, bez `unsafe` i tokio (D12, D18) | kod najbliższy `call DelayFrame`; liczba klatek jak w asm |
| Procedury mają `&mut Gb` na wyłączność; host rozmawia przez `port::HostPort` (`Cell`), obraz oddawany z VBlank (`present`/`take_frame`, D34) | brak pożyczek kolidujących, brak paniki |
| Pamięć gry: pola nazwane jak etykiety + tabela `mem::SYMBOLS` (adres, długość) + `ALIASES`; dostęp po adresie GB (`read_address`, `write_symbol`) | porównania z emulatorem 1:1, później `.sav` |
| Zegar 59,7275 kl./s liczony całkowitoliczbowo (`clock::FrameClock`), gra w osobnym wątku launchera (D13) | brak dryfu, okno nie zatrzymuje gry |
| Losowość z `Random_` i modelu `rDIV` (D22); w testach `hRandomAdd/Sub` wstrzykiwane z golden trace'u (D11) | HLE nie zna cykli procesora |
| Golden trace: narzędzie `rustred-golden` (emulator `boytacean`, D29), skrypty `.wej` + CSV w repo, ROM nigdy; przyciski klatki *i* czyta VBlank *i* (D31) | dowód „jak na Game Boyu” w Ruście, bez Pythona (prośba właściciela) |
| Klatki „lag” modelowane przerwaniem `vblank_interrupt` w miejscach potwierdzonych trace'ami (D32, D36) | port nie liczy cykli |
| `$FF8B` = jeden bajt (unia HRAM, D37); brzeg mapy bez połączenia = ściana (D33/D38) | wierność / bezpieczeństwo |
| Okno: `eframe`/`egui` 0.37 (glow, default_fonts, x11, wayland; bez schowka, linków, persistence) (D30) | czysty Rust, brak zapisu plików i sieci |
| Tryby nazywają się **PAIN** (najwierniej) i **PORSCHE** (domyślny, wszystkie przyspieszacze) — nigdy „OG/TURBO/fast” | decyzja właściciela (R0b) |
| Rust 1.100.0 przypięty w `rust-toolchain.toml`, edycja 2024, `Cargo.lock` w repo, `deny.toml` (D4, D9) | łańcuch dostaw |

## Kluczowe pliki

| Plik / katalog | Odpowiedzialność |
|---|---|
| `crates/asm/` (`rustred-asm`) | bezpieczne parsery pokered: `fs.rs` (limity, kanonizacja ścieżek), `expr.rs` (wyrażenia RGBDS bez `eval`), `consts.rs`, `maps.rs` (mapy, warpy, połączenia, tilesety), `tables.rs` (tabele `db`, listy, wskaźniki), `image.rs` (PNG), `sym.rs`, `loader.rs` (`load_game_data`) |
| `crates/asm/tests/pokered.rs`, `bezpieczenstwo.rs` | zgodność stałych i adresów z pokered; regresje bezpieczeństwa |
| `crates/core/src/mem.rs` | model WRAM/HRAM/IO/VRAM, `SYMBOLS`, trace, `RandomScript` |
| `crates/core/src/exec.rs`, `clock.rs`, `port.rs`, `hw.rs` | wykonawca klatek, zegar, port hosta, stałe sprzętu i gry |
| `crates/core/src/home/*.rs` | procedury z `home/*.asm` (nazwy modułów = pliki asm); `overworld.rs` (pętla, kolizje, `AdvancePlayerSprite`), `overworld_maps.rs` (warpy, połączenia, wczytanie mapy), `vblank.rs` |
| `crates/core/src/engine/**` | procedury z `engine/*.asm` (joypad, losowość, OAM, ruch gracza, półki, drzwi, tilesety) |
| `crates/core/src/render.rs` | obraz LCD (tło z przewinięciem + sprite'y) |
| `crates/core/src/golden.rs` | format skryptów wejść i trace'ów (parsery z limitami) |
| `crates/core/src/engine/battle/`, `crates/core/src/ram.rs`, `crates/asm/src/battle.rs` | walki (R9a): `core.rs` (InitBattle … ucieczka), przejścia, animacje, HUD; adresy zmiennych walki (D63); dane walk i animacji |
| `crates/core/src/tools.rs` | narzędzia hosta spoza ROM-u: `place_player`, `place_player_on_warp`, `locations`, `outdoor_start` |
| `crates/core/tests/golden.rs` + `tests/golden/*.wej|*.csv` | 16 golden trace'ów (R9a: `start walka`, diagnostyka `RUSTRED_KOLUMNY`, `RUSTRED_KLATKA`); (R3–R6 od `OverworldLoop`; `wlaczenie`, `menu_glowne` od włączenia konsoli — `start wlaczenie`) |
| `crates/core/src/engine/movie/`, `home/init.rs`, `home/pics.rs`, `home/pokemon.rs` | intro, ekran tytułowy, `Init`, obrazki Pokémonów (czasy z tabel D49) |
| `crates/golden/` (`rustred-golden`) | narzędzie deweloperskie: emulator, SHA-1 ROM-u, nagrywanie CSV (nie trafia do wydań) |
| `crates/headless/` (`rustred-headless`) | `render` (PNG) i `pomiar` |
| `crates/launcher/` (`rustred`) | `main.rs` (okno), `okno.rs` (UI), `motyw.rs` (paleta, wymiary, fonty), `rysunek.rs` (cienie, gradienty, fale, logo, ikony), `kontrolki.rs`, `gra.rs` (wątek gry, LOKACJE, teleport, stan mapy), `teksty.rs` (PL/EN), `zrzuty.rs` (dev) |
| `docs/DECYZJE.md`, `DECYZJE-MENU.md`, `asm-do-rust.md`, `etapy/ETAP-*.md`, `bezpieczenstwo/model-zagrozen.md` | decyzje, mapa asm→Rust, raporty etapów, model zagrożeń |
| `docs/DESIGN_SPEC.md`, `docs/design/` | specyfikacja wyglądu, zrzuty wzorców |
| `.github/workflows/*.yml`, `deny.toml`, `rust-toolchain.toml`, `clippy.toml`, `rustfmt.toml` | CI (testy na Linuksie, Windowsie i macOS Intel `macos-15-intel`, CodeQL, Scorecard), wydania (paczki, SHA256SUMS, atestacja), łańcuch dostaw, linty |

## Wzorce stylu (pliki do naśladowania)

- **UI launchera**: wzorcem jest [DESIGN_SPEC.md](DESIGN_SPEC.md) i [design/](design/README.md) (Strings Finder
  v1.0.3, MacPeach v1.0.1). Obecny `crates/launcher/src/okno.rs` (panel 170 px, domyślne style egui, tryb ciemny)
  **nie jest wzorcem** — decyzja właściciela z 2026-11-27, różnice w `DESIGN_SPEC.md` §11. Napisy PL/EN:
  `crates/launcher/src/teksty.rs`; obraz gry `SZAROSCI = [255, 170, 85, 0]` bez zmian.
- **Kod procedur**: dowolny moduł `crates/core/src/home/*.rs`, np. `home/overworld_maps.rs` — szablon rustdoc (jedno
  zdanie, `# Źródło asm`, `# Zgodność ze sprzętem`, `# Uproszczenia`, `# Errors`), nazwy jak etykiety asm.
- **Parsery**: `crates/asm/src/tables.rs` — `Result` zamiast paniki, limity, test `proptest`.
- **Repozytorium i dokumenty** (README, SECURITY, CHANGELOG, CI): wzorowane na `github.com/PainPorsche/MacPeach`
  i `github.com/PainPorsche/strings_finder`; w repo: `README.md`, `SECURITY.md`, `CHANGELOG.md`.
- **Raport etapu**: `docs/etapy/ETAP-R3.md` (pełny), `docs/etapy/ETAP-R6.md` (zwięzły).

## Wymagania i zakazy właściciela

- Kod od zera; PyRed tylko przykład. **Starego projektu nie modyfikować** (żadnych zapisów, commitów, `cargo`,
  także `__pycache__` — dlatego PyRed uruchamia się tylko na kopii w katalogu tymczasowym).
- Źródło prawdy: pret/pokered `.asm`. Zakres: tylko to, co PyRed miał po ETAPIE 5; bez nowych funkcji i pustych zaślepek.
- „Dokładnie jak Game Boy”: 59,7275 kl./s, `DelayFrame` = 1 klatka, zmienne WRAM/HRAM, błędy oryginału.
- Golden trace w Ruście, bez Pythona/PyBoy („wolałbym, żeby to był Rust”).
- Każda funkcja opisana (szablon rustdoc); `cargo doc` z `RUSTDOCFLAGS="-D warnings"`.
- Język: czat, commity, komentarze, docs po polsku; README i CHANGELOG dwujęzycznie (PL, potem ENG).
- **Commity lokalnie** po każdym zamkniętym kroku (gdy fmt, clippy, testy, doc przechodzą): `ETAP Rn: …` + osobny
  `ETAP Rn — dokumentacja`. **Bez push, repo na GitHubie, tagów i wydań bez wyraźnej zgody.**
- **Wydania (D71, [WYDANIE.md](WYDANIE.md))**: raport po etapie kończy się rekomendacją wydania; przed wydaniem
  właściciel podaje zasady bezpieczeństwa i publikacji; „wyślij” = całe wydanie po jednym podglądzie; w trakcie
  wydania żadnego nowego etapu; CI pilnowane po każdym pushu. Numeracja kroków tylko R(n).
- **Push przez gałąź (D72)**: `main` przyjmuje tylko commity z zielonym CI — push na `zmiany/<opis>`, CI, potem
  `git push origin HEAD:main` (fast-forward tym samym commitem).
- **Nigdy nie commitować**: `pokered/`, ROM-ów (`*.gb`, `*.gbc`), `*.sav`, wyciągniętej grafiki/dźwięków, zrzutów
  ekranu gry, plików użytkownika. Binarka bez danych Nintendo.
- Testy i narzędzia nie piszą do katalogu danych użytkownika, `~/.pyred/` ani starego projektu; testy używają `tempfile`.
- **Zapytać przed**: `cargo install`, `brew`, `pip install`, `sudo`, zmianą ustawień systemu, innym ruchem sieciowym
  (zgoda była na cargo-deny/cargo-audit i „zainstaluj co trzeba” w R0a).
- Aplikacja: bez sieci, uprawnień admina, powłoki, `unsafe`; zasady z `cybersec.md` (limity plików, `get()`, walidacja
  `.sav`, czyszczenie znaków sterujących, zapis atomowy 0600, `proptest`, `deny.toml`, `cargo audit`, CI z akcjami
  przypiętymi do SHA). README nie może podpowiadać `xattr -d com.apple.quarantine`.
- Prywatność: nie umieszczać e-maila, imienia ani lokalnych ścieżek z nazwą użytkownika w repo.
- **Zatrzymać się po każdym etapie** i pokazać raport (format: co zrobiono + hashe, weryfikacja i czego nie sprawdzono,
  rozbieżności i decyzje, tabela znalezisk bezpieczeństwa, pytania).
- Tryb PAIN/PORSCHE (nazwy wszędzie takie); decyzje o przyciskach z R0b w `DECYZJE-MENU.md` (np. jeden „Odpal grę”
  w panelu bocznym, prędkość ukryta w Ustawieniach + spacja = 4×, powiększenie domyślnie 3×, usunięte: Klatka,
  Wznów/stan.json, startery, Ulecz, Tempo PŁYNNE 60, menu miast).
- Styl repozytoriów jak MacPeach i strings_finder.
- **Wygląd launchera DOKŁADNIE jak Strings Finder i MacPeach** (2026-11-27); obecny wygląd egui jest błędny.
  Przy przebudowie zmieniać tylko wygląd — funkcje przycisków i logika gry bez zmian.
- Właściciel pilnuje kosztu tokenów — dokumentacja zwięźle (prośba o szacunek kosztu przed R4).

## Znane błędy, ryzyka, niedokończone rzeczy

- Model klatek „lag” (D32, D36) jest heurystyką potwierdzoną na 4 mapach; mapy z wieloma NPC/skryptami mogą wymagać
  korekty (sprawdzi etap NPC).
- Losowość nie jest sekwencją GB bit w bit (model `rDIV`, D22) — w grze poza testami.
- R7a/R7b: czas dekompresji obrazków i krzyków z tabel (D49; R7b: Oak, Nidorino, Red, rywal, 2 obrazki zmniejszania,
  krzyk Nidoriny) — R9 dopisze kolejne; losowa zmiana Pokémona na tytule ±1 klatka (muzyka), bez golden.
- R7b: A/B w klatce, w której licznik liter dochodzi do zera — wynik zależy od cykli (D54), golden trace'y to omijają;
  przerwania VBlank w `FillMemory` przemowy z czasu pętli (D53); 44 obroty pętli oczekiwania bez `PrepareOAMData` (D55).
- R8a: miejsca przerwań VBlank w `UpdateSprites`/`LoadCurrentMapView` w testach pochodzą z emulatora (D57); w grze
  przybliżenie (pełna klatka po `CloseTextDisplay`, heurystyka D32) — może się mylić o klatkę przy wielu NPC.
- R8b: VBlanki w `AddPartyMon` (`CalcStat`), w `_Joypad` po nim i zerowanie `wSpriteFlipped` w dekompresji z emulatora
  (D60); w grze przybliżenie z trace'u `starter`. Czas dekompresji odbitego obrazka zmierzony tylko dla CHARMANDERA,
  dźwięk `get_key_item` 121 klatek. Walka z rywalem — R24 (zrobione).
- R9a: VBlanki w długiej pracy walki (`work_vblank`, D64) w testach z trace'u, w grze w stałych miejscach — mogą się
  mylić o klatkę dla innych gatunków i sytuacji; czasy obrazków i krzyków w walce dla 151 gatunków z pomiaru (R9m,
  D66; zmierzone w dzikiej walce — w walce z trenerem inna faza, w testach wyrocznia, R24); `SFX_RUN`
  i `SFX_BALL_POOF` bez zmierzonej długości. Sprawdzone tylko przejście „podwójne koło”; w trace'ie walki 18 klatek
  z kopią ekranu przerwaną przez VBlank (tolerancja z R8a). FIGHT prowadzi turę do zwycięstwa (R9b1); PkMn i ITEM
  zapisywały `[R19]` (od R19 drużyna działa, od R20 torba); porażka działa (R10), wybór następnego Pokémona — R19 (D70), statusy — R11,
  efekty i ucieczka nieudana — R12.
- R10: `StopMusic` zmierzone tylko dla `$08` (72 klatki); alarm niskiego HP w VBlank tylko w walce (D70); omdlenie
  obu Pokémonów naraz i `wLastBlackoutMap` ≠ Pallet Town bez trace'u.
- R11: VBlanki w długiej pracy walki ze statusami (menu ruchów z dalekimi ruchami, HUD-y, `CalculateDamage`,
  `CalcHitChance`) w testach z wyroczni `# pc` (D73), w grze bez VBlank w tych miejscach — przy ruchach o wysokich
  numerach gra może być o klatkę szybsza niż Game Boy. Bez trace'u: zamrożenie (tylko efekt uboczny 10%/30%),
  oparzenie i paraliż jako efekty uboczne, rozmrażanie ogniem, trucizna gracza w walce, omdlenie gracza od statusu,
  Hyper Beam, Disable, wzdrygnięcie (od R12 sprawdzone trace'ami).
- R12: nowe miejsca VBlank w długiej pracy walki i wyrocznia stanu kolumn (D75) działają tylko w testach — w grze
  bez VBlank w tych miejscach (gra może być o klatkę szybsza niż Game Boy przy dalekich ruchach, dwóch mnożnikach
  typu, awansie). Bez trace'u: Light Screen, Recover/Softboiled (wspólny kod z Reflect i Rest), Struggle, OHKO
  wolniejszego atakującego („is unaffected!”), Roar/Whirlwind, Teleport nieudany i w walce z trenerem, Explosion
  (wspólny kod z Selfdestruct), Disable przez przeciwnika, Pay Day przeciwnika, żłobek przy truciźnie. `SFX_POISONED`
  bez długości (nic na niego nie czeka). Substitute — R15 (D75, D76, D78).
- R13: nowe miejsca VBlank (D77) i rozstrzyganie przez `hWhoseTurn` działają tylko w testach — w grze bez VBlank
  w tych miejscach. Bez trace'u: ruchy wieloturowe przeciwnika (dzikie Pokémony z Route 1 ich nie znają; trenerzy —
  R25), Sky Attack i Razor Wind (wspólny kod ze Skull Bash, inny tylko tekst), Petal Dance (kod Thrash), Bind, Clamp,
  Fire Spin, Double Kick do końca bez omdlenia (pierwsze nagranie: omdlenie w trakcie), trucizna od Twineedle
  (nie wylosowała się), pełny paraliż lub rana w siebie w turze ładowania (Fly/Dig nietykalne do końca walki — błąd
  oryginału, odtworzony bez trace'u), Bide przerwany pełnym paraliżem.
- R14: nowe miejsca VBlank (D78) działają tylko w testach. Bez trace'u: drzemka z nieposłuszeństwa („began to
  nap!”), Mirror Move i Metronome przeciwnika (dzikie Pokémony z Route 1 ich nie znają), MIMIC przeciwnika i w walce
  przez kabel, Metronome losujący Mirror Move, Transform albo Substitute (te dwa — R15, zapis w konsoli), awans
  poziomu po walce z ruchem kopiującym (trace kończy się na tekście EXP, D78; awans sprawdzony w R16).
- R15: nowe miejsca VBlank (D79) i czas dekompresji obrazka z wyroczni działają tylko w testach; w grze czas
  z tabeli pomiaru (obrazek narysowany od nowa po zastępcy bywa o klatkę krótszy niż przy wypuszczeniu). Bez
  trace'u: Transform i Substitute przeciwnika (dzikie Pokémony z Route 1 ich nie znają; trenerzy na mapie — R25), Transform
  na zastępcę przeciwnika, Transform przy włączonych animacjach (efekty specjalne animacji — R17), zastępca
  z 0 HP (HP równe ćwiartce), odświeżenie obrazka przeciwnika z zastępcą po ekranie statusu w menu drużyny (R22),
  koniec walki z zastępcą albo po Transform (trace `dziki_transform` kończy się na tekście EXP).
- R16: nowe miejsca VBlank (ramka `PrintText`, `GetPartyMonName`, `EndOfBattle.resetVariables`, dzielenia
  w `CalculateModifiedStats`) i czas dekompresji odbitego obrazka w ewolucji działają z wyroczni tylko w testach;
  w grze VBlank w `CalcStats` w 2. i 4. statystyce, czasy z tabel (D80). Bez trace'u: nauka do wolnego slotu, „did not
  learn”, HM w liście, nauka ruchu nowego gatunku po ewolucji, ewolucja przedmiotem/wymianą, kilka Pokémonów
  w drużynie, ewolucja poza walką (`TryEvolvingMon` — R23, zrobione). `SFX_SWAP`, `SFX_TINK` poza walką bez długości
  (`SFX_GET_ITEM_1` — 73 klatki, R23); muzyka ewolucji pominięta.
- R17: dźwięk w walce przez silnik czasu `Audio2` (D81) — muzyka nie jest przeniesiona, poza walką tabele długości
  (D49); bank wybierany przez `wIsInBattle`. Nowe miejsca VBlank (menu ruchów, HUD przeciwnika, `GetMaxPP`) działają
  z wyroczni tylko w testach. Falujący ekran: 2 obiegi pętli na klatkę z trace'u. Bez trace'u: `AnimationShakeEnemyHUD`,
  `AnimationSlideMonUp`, `AnimationSlideMonHalfOff`, `AnimationSquishMonPic`, `AnimationShootBallsUpward`,
  `AnimationSlideEnemyMonOff`, `AnimationPetalsFalling`, Explosion, AMNESIA/REST przeciwnika.
- R18: przyspieszacze PORSCHE działają w launcherze przez tempo zegara (D82) — obraz przy 4× i 64× pokazuje co
  któryś klatkę; launcher z przyspieszaczami nie był oglądany wzrokowo w walce (tylko testy i zrzuty Ustawień).
  „Sam przechodzi dalej” (#27) naciska A tylko w `WaitForTextScrollButtonPress` w walce — menu YES/NO i nauka
  ruchu dalej czekają na gracza; pauza 14 klatek jak w PyRed. Litery w walce przy #27 skracają klatki (jak #24).
- R19: drugi Pokémon w trace'ach z `poke` (D83). Nowe miejsca VBlank (rysowanie menu drużyny, EXP przy dwóch
  Pokémonach, `CalcLevelFromExperience`, `.noFaintCheck`) z wyroczni tylko w testach; w grze VBlank w menu drużyny
  przy dzieleniu paska drugiego wpisu — przy innej drużynie gra może się różnić o klatkę. Bez trace'u: drużyna
  3–6 Pokémonów, B w menu „Bring out which #MON?”, nieudana ucieczka po omdleniu, zmiana na Pokémona ze statusem,
  zmiana przy wiązaniu (Wrap). STATS (`[R22]`) zapisuje w konsoli (Poké Ball — R21).
- R20: nowe miejsca VBlank (`IsKeyItem`, kopie nazw i flag, `PrintNumber` ilości, wejście `Divide` w `DrawHP2`,
  HUD-y po powrocie z torby, `AddNTimes` przy drugim ruchu w `LoadMovePPs`) z wyroczni tylko w testach; pętla menu
  w walce 76 obrotów na klatkę (D84) zmierzona tylko na liście torby. `GetItemPrice` poza sklepem nie zapisuje
  `hItemPrice` (asm czyta bajty ROM-u spod wskaźnika zero). Bez trace'u: FULL RESTORE, MAX POTION, HYPER POTION,
  napoje, BURN HEAL, ICE HEAL, AWAKENING, PARLYZ HEAL, FULL HEAL, MAX REVIVE, „This isn't the time…” (witaminy),
  łączenie pozycji ponad 99, lek przy wiązaniu (Wrap). Torba z menu START, Softboiled, witaminy i Rare Candy — R23
  (zrobione); Poké Ball — R21 (zrobione); TM/HM i kamienie — R36 (zrobione); Itemfinder — R37 (zrobione); pozostałe
  przedmioty — R39 (zrobione; TOWN MAP — R40, zrobione; rower i wędki — R42, zrobione; przynęta i kamień Safari `[R57]`).
- R21: nowe miejsca VBlank (`AddNTimes` w `GetMonName` po złapaniu, `CenterMonName` w HUD-zie przeciwnika) z wyroczni
  tylko w testach; w grze bez — przy innym gatunku gra może się różnić o klatkę. Wszystkie trace'y łapią RATTATĘ;
  bez trace'u: „You missed” i jedno potrząśnięcie (testy jednostkowe), MASTER BALL, status przeciwnika przy rzucie,
  „The #MON BOX is full!”, Safari Ball, pokaz starca, duch MAROWAKA, `ThrowBallAtTrainerMon` (trace od R24),
  złapanie Pokémona po Transform (DITTO), BILL's PC (`EVENT_MET_BILL`). STATS (`[R22]`) zapisuje w konsoli.
- R22: nowe miejsca VBlank na ekranie statusu (`CalcExperience`, `PrintNumber`; wcześniej znane `PlaceNextChar`,
  `AddBonusPP`) i czas odbitego obrazka z wyroczni tylko w testach — w grze ekran statusu bywa o klatkę szybszy.
  `WaitForSoundToFinish` poza walką czeka też na perkusję muzyki (D86) — w grze tabela efektów, więc czekania mogą
  się różnić o klatkę lub kilka. Bez trace'u: zastępca albo Minimize przeciwnika po STATS w walce (błąd oryginału
  odtworzony), Pokémon z 0 HP lub statusem na ekranie statusu, poziom 100, `SWITCH` przy jednym Pokémonie, ruchy pola
  z odznakami (R41 i R42, zrobione: CUT, STRENGTH, FLASH, DIG, TELEPORT, FLY, SURF; SOFTBOILED — R23), ekran statusu ze żłobka (z pudełka — R38, zrobione).
- R23: pętla `HandleMenuInput_` poza walką ≈ 68,9 obrotu na klatkę (D87) — w grze stała 69, więc ▼ na długiej liście
  może migać o klatkę wcześniej lub później niż na Game Boyu; w testach wyrocznia liczników migania. Poza walką
  emulator nie czekał na `SFX_PRESS_AB` przed `SFX_HEAL_HP` (przyczyna nieustalona; w grze tabela — leki z menu START
  mogą być o kilkanaście klatek wolniejsze). Nowe miejsca VBlank (drugie przerwanie `CalcStat`, `_Multiply`
  w `DrawHP2`, `CopyData` OAM ikon) tylko w testach. Bez trace'u: TOSS przedmiotu do zera, Softboiled „Not healthy
  enough.” i wybór samego siebie, witamina bez efektu i Rare Candy na poziomie 100, lek bez efektu poza walką,
  „You can't use items here” (kabel), rower i wędki (R42, zrobione; Escape Rope i Poké Flute — R39, zrobione; Itemfinder — R37,
  zrobiony), X… poza walką, ewolucja przerwana B po Rare Candy.
- R24: obrazki trenerów w grze z tabeli `TRAINER_UNCOMPRESS_FRAMES` (Rival1Pic 31, BugCatcherPic 32 klatki; po walce
  emulator mierzy o 2 więcej, w grze ta sama wartość), inne klasy bez pomiaru (0 klatek — gra szybsza). Obrazek
  Pokémona w walce z trenerem, przeplatanie obrazka z tyłu i nowe miejsca VBlank (D88) tylko z wyroczni w testach.
  `wTrainerPicPointer` i wskaźniki tekstów po walce zawierają numery, nie adresy ROM-u. Bez trace'u: AI z przedmiotami
  (`BrockAI` … `LanceAI`, `AISwitchIfEnoughMons`), `LoneMoves`/`TeamMoves`, trener z `$FF` (poziom per Pokémon),
  zmiana Pokémona gracza po omdleniu obu Pokémonów, NO w pytaniu „Will … change #MON?”, ruchy wieloturowe, Transform
  i Substitute przeciwnika (trenerzy na mapie — R25). Muzyka trenerów pominięta.
- R25: nowe miejsca VBlank (D89: `CheckForTilePairCollisions`, `DelayFrame` przed `halt`, `CanWalkOntoTile` po
  `Random`, `BattleTransition_CopyTiles2`, `SlideTrainerPicOffScreen` w ostatnim wierszu, `TextBoxBorder` w „Go!”,
  `_Divide`/`Multiply` w `CalcExperience`, `PrintLetterDelay` w HUD-zie, `ClearScreenArea` na końcu wiersza,
  `SaveScreenTilesToBuffer1` w `LearnMove`) tylko w testach — w grze na mapach z trenerami krok bywa o klatkę krótszy
  niż na GB. Trenerzy tylko na 25 mapach o prostym skrypcie; 43 mapy (sale, rywal na Route 22/24, Rocket Hideout,
  Silph Co., Pokémon Mansion — skrypty z drzwiami) czekają na swoje skrypty. Muzyka spotkania trenera pominięta.
  Bez trace'u: trener patrzący w górę/dół i z zasięgiem > 1 pola w pionie, trener na najwyższym polu (Y = $FC),
  porażka z trenerem na mapie (`EndTrainerBattle` z `wIsInBattle` = $FF), Voltorby-przedmioty w Power Plant, walka
  przy „Następny przeciwnik” w oknie launchera (sprawdzona testem bez wyroczni).
- R26: melodia leczenia u mamy w grze ze stałej (136 klatek), w testach z wyroczni; sprzedawca po paczce
  i `DisplayDexRating` — od R27 działają; pokaz łapania starca w Viridian (kroki 1–2) i TM42 rybaka — bez portu.
  Bez trace'u: zamknięta sala w Viridian (32, 8), otwarcie sali siedmioma odznakami, droga rywala przy graczu nad
  Oakiem albo z boku (`OaksLabCalcRivalMovementScript` — trace tylko pod Oakiem), `OaksLabOak1Text` z Poké Ballami
  (Route 22), krok Daisy po Pokédexie (Pallet Town, port z R8a).
- R27: VBlank w pętli ceny × ilość (`.addLoop`), w `UpdateSprites` ramek sklepu i w rysowaniu listy Pokédexu
  (`FlagAction`, `PokedexToIndex`, `AddNTimes`, `CopyData`) w testach z wyroczni, w grze przybliżenia (D91: co 73
  obroty pętli, dwa VBlanki na 7 wierszy listy) — sklep i lista mogą różnić się o klatkę. `SFX_PURCHASE` 19 klatek;
  krzyk w CRY i dźwięk oceny nie grają. AREA — od R28. Bez trace'u: pełna torba w sklepie, NO w YES/NO, B w wyborze
  ilości i w menu bocznym, gatunek niewidziany, ocena po Hall of Fame, pusta
  torba przy SELL.
- R28: VBlank w `DisplayWildLocations` w grze z zegara cykli M (D92, kalibracja z PIDGEYA i BULBASAURA) — dla
  gatunków o bardzo długiej liście gniazd albo innej fazie przerwania przed pracą (inna muzyka, sprite'y) gra może
  różnić się o klatkę; nowe miejsca VBlank listy Pokédexu (`GetMonName`, `.skipGettingName`, `Predef`) tylko
  w testach. Czekanie na linię `LY` = 145 w `DisableLCD` bez czasu (jak dotąd). Bez trace'u: gniazda w wodzie
  (`def_water_wildmons`), pominięcie Cerulean Cave, AREA z mapy wewnętrznej poza Pallet Town, 64 gniazda (zawinięcie
  wskaźnika OAM). TOWN MAP z torby (`DisplayTownMap`) — R40 (zrobione); FLY (`LoadTownMap_Fly`) — R42.
- Nieprzeniesione: skrypty map poza pokojem Reda, parterem domu Reda, Pallet Town, laboratorium, Viridian City,
  Viridian Mart, 25 mapami trenerów, Centrami, Seafoam Islands 1F–B2F, windą Celadon Mart, Pokémon Mansion 1F i domami
  wymian, dźwięk, czas pracy przy wyłączonym LCD.
- Tylko wersja Red: `_RED` na stałe w parserze; wybór Red/Blue — zadanie dodatkowe RB (D62, z R9).
- R36: VBlank w menu z ABLE / NOT ABLE w grze w stałych miejscach (pomiar z sześcioma Pokémonami); `SFX_HEAL_AILMENT`
  poza walką 26 klatek. Statystyki MEW — R38 (zrobione).
  Bez trace'u: rezygnacja z nauki z TM, kamień Eevee, MOON STONE, TM w walce, pełna torba przy kupnie TM.
- R37: VBlanki w `HealParty` przy dużej drużynie z liczby cykli (D103) i po całej pracy, nie w jej środku; po porażce
  (`ResetStatusAndHalveMoneyOnBlackout`) leczenie nadal bez nich. Dźwięki Itemfindera w grze z tabeli (do kilku klatek
  różnicy: `SFX_PURCHASE` 19 ze sklepu, w tym trace'ie 17). VBlank w kopii wiersza mapy (`ScheduleNorthRowRedraw`, las)
  tylko z wyroczni w testach. Bez trace'u: recepcja klubu z Pokédexem, MAGIKARP i JIGGLYPUFF (testy stanu), przedmiot
  na mapie z walką (Voltorby — R60), 6 Poké Balli w maszynie. Ławki w Centrach — R43 (zrobione).
- R38: VBlanki przy pudełkach w grze z liczby cykli (D104; koniec zapisu ±1 klatka), w kopiach i przesunięciach list
  tylko z wyroczni w testach; krzyk przy DEPOSIT, WITHDRAW i RELEASE z tabeli. Bez trace'u: pełne pudełko, drużyna,
  plecak i PC, odmowa odłożenia ostatniego, NO przy RELEASE, BILL's PC, MEW (test stanu). PKMN LEAGUE pisze w konsoli
  (R64). Kasowanie zapisu nie usuwa plików `.sav` — launcher przy następnym starcie wczyta najnowszy.
- R39: VBlanki z wyroczni tylko w testach (D105: początek `IsKeyItem_`, kopia ekranu we flecie, kopia widoku w
  `LoadCurrentMapView`, dzielenie w `DivideExpDataByNumMonsGainingExp`) — w grze bez nich, przy innej torbie, mapie
  albo drużynie gra może różnić się o klatkę. Melodia fletu na mapie (Snorlax) 576 klatek z sumy nut, bez pomiaru;
  `SFX_TELEPORT_ENTER_2` (kanał 8) nie nadpisuje czasu końca `ENTER_1` (port liczy jeden czas efektu). Bez trace'u:
  X DEFEND / SPEED / SPECIAL, GUARD SPEC., DIRE HIT (testy stanu), POKé FLUTE w walce z trenerem, Snorlax (skrypty
  R56), MAX ELIXER, ETHER bez efektu, Escape Rope na padzie teleportu, COIN CASE, CARD KEY, Pokédex z torby, EXP. ALL
  z awansem poziomu i przy omdlałym Pokémonie.
- R40: dekompresja zdjęcia na karcie w grze ze stałej 36 klatek (D106; w testach wyrocznia), ▼ na krawędzi karty
  migające z pętli 69 obrotów na klatkę (D87); VBlank w `UpdateSprites` listy torby przy wielu NPC tylko z trace'u
  w testach — w grze lista bywa o klatkę szybsza. Bez trace'u: TOWN MAP z mapy zewnętrznej i w lochu, z pełną torbą,
  w walce („This isn't the time…”), karta z 8 odznakami i czasem ≥ 100 godzin, palety SGB karty i mapy (pominięte).
- R41: VBlank w `CopyData` po `LoadCurrentMapView` w CUT w grze zawsze (D107; w testach wyrocznia); `SFX_CUT` 24
  i `SFX_PUSH_BOULDER` 51 klatek z sumy nut, bez pomiaru. Bez trace'u: drzewo w sali ($50), kolizje za głazem (schody,
  wysokość, sprite), głaz przy dolnej krawędzi (błąd `AdjustOAMBlockYPos2`), DIG z budynku i odmowa, TELEPORT na
  Indigo Plateau. Dziury Victory Road 3F i Pokémon Mansion 3F — R62, R61; prądy Seafoam B3F/B4F — R60.
- R42: muzyka roweru i Surfa nie gra (`PlayDefaultMusic` = czekanie na efekt), `SFX_FLY` 32 klatki z sumy nut;
  VBlank w `UpdateSpriteImage` z `CheckSpriteAvailability` rozpoznany po rejestrze B (D108). Bez trace'u: Cycling Road
  (wymuszony rower, „Cycling is fun!”), prądy Seafoam, zejście ponownym SURF, trap S.S. Anne, mapa bez ryb, branie
  z GOOD/SUPER ROD, walka na wodzie w trakcie Surfa, wędka w górę, zawinięcie listy lotu w dół.
- R43: VBlanki w `_AddPartyMon.writeEVsLoop` i `ClearScreen.loop` po wymianie tylko z wyroczni w testach (D109) —
  w grze bez nich, więc po animacji wymiany gra może być o klatkę lub dwie szybsza; `SFX_HEAL_HP` poza walką ma teraz
  33 klatki (wcześniej 0 — nic na niego nie czekało). Błąd `PrintBenchGuyText` poza tabelą: komunikat w konsoli zamiast
  odczytu ROM. Bez trace'u: odmowa i zły gatunek przy wymianie, posągi sal, czasopisma, prawy plakat Oaka, posągi
  Indigo Plateau, B w menu pięter. Odłożone: R44 — zrobione (pomocnicy Oaka, `display_pokedex`, kafelki obracające, lornetka,
  PC Billa, skamieliny, szkoła).
- R44: nowe miejsca VBlank na mapach z wieloma NPC (Viridian Gym: `checkForMoveToNorthBlock`, `spriteShiftLoop`,
  `HandleLedges`, `predef` w kolizji i `TrainerEngage`, powrót z `_UpdateSprites`; brama Route 15:
  `CopyToRedrawRowOrColumnSrcTiles`) tylko z wyroczni w testach (D110) — w grze heurystyka D32 może się mylić o klatkę;
  krzyk i dekompresja obrazka w okienku lornetki poza walką w grze z tabel walki / bez przerwań. Bez trace'u: Route 2
  i 11, odmowa u pomocnika, skamieliny, Cell Separator, tablica o kablu, notes TM, tabliczka skamieliny. Kasa muzeum,
  skrypty Rocket Hideout B2F/B3F i Giovanni — kroki fabuły.
- Osobne okno (#10, R35): płynność zmierzona tylko na ekranie 120 Hz (59–60 kl./s; przy zminimalizowanym launcherze
  54–58, bo `eframe` usypia wtedy wątek okna na 10 ms); ekran 60 Hz (dwa okna z vsync), Linux i Windows niesprawdzone;
  klawisze w prawdziwym oknie gry nienaciskane (fokus zmierzony, odczyt klawiszy w testach). Gra liczy klatki w swoim
  wątku, więc jej czasu to nie zmienia.
- Nakładka F1 (R34): zaznaczenia nad sprite'ami (PyRed: pod nimi), ukryta w walce i przy
  oknie tekstu/menu (`rWY` < 144); NPC na polu z `MAPX/MAPY` (bez przesunięcia w trakcie kroku NPC). BEST (R34): jedna
  paleta mapy na cały ekran także w walce i menu (jak PyRed), bez pakietów SGB innych ekranów. Walkthrough (R33): kroki „mapa” zaliczają się tylko przy
  działającej grze (mapa z karty stanu) albo z `wTownVisitedFlag` (miasta); flagi kroków z niedokończonymi skryptami
  map (35 kroków kolejki „jeszcze nie działa”) ustawia tylko teleport. Okno wyboru zapisu: bez systemowego okna
  dialogowego (`rfd` — nowa zależność, do decyzji właściciela), czas zmiany pliku słowami („N min temu”), bez imienia
  gracza i mapy w opisie (wymagałyby danych pokered w wątku okna).
- Edytor save'ów (R31, D95): wybór pliku przez pole ścieżki (bez systemowego okna — brak zależności `rfd`); w slotach
  bez obrazków gatunków; nowy Pokémon ma DV trenera `$98/$88` zamiast losowych, PP bez PP Up; komunikaty walidacji
  pliku (`sprawdz_do_gry`, `validate_sav`) tylko po polsku. „Gra na żywo” odświeża migawkę co 0,5 s, a zmiany
  wykonuje gra, gdy gracz stoi na mapie — inny przycisk launchera (#2, #16…) może zastąpić prośbę edytora w jedynym
  miejscu na prośbę (edytor ponawia zapis przy następnym odczycie). Klikanie w prawdziwym oknie (listy, pola, zapis
  pliku, gra na żywo) nie uruchomione — logika w testach (`edytor_na_zywo`, model, ścieżki w `tempfile`), wygląd
  w zrzutach `zrzuty/r31_*` (poza gitem).
- Ustawienia launchera (R30): wczytanie ciemnego motywu/EN z pliku sprawdzone tylko testami i próbą dymną okna
  (bez zrzutu — tryb zrzutów celowo używa ustawień domyślnych); położenie i rozmiar okna nie są zapamiętywane.
- R29: VBlank w pracy zapisu i wczytania w grze z zegara cykli (`save::WorkClock`; zapis 14 przerwań, wczytanie 13,
  zgodne z emulatorem w `zapis_bez_wyroczni`/`wczytaj_bez_wyroczni`) — przy innej fazie klatki (#2 z launchera,
  inne miejsce na mapie) może się różnić o klatkę; `SFX_SAVE` 42 klatki (w trace'ach 44 i 40 — perkusja muzyki).
  Bez trace'u: „The file data is destroyed!”, CONTINUE w Hall of Fame, NO w pytaniach SAVE, B na ekranie CONTINUE,
  `.sav` z prawdziwego Game Boya (układ zgodny z `ram/sram.asm`, paski połączeń liczone z danych mapy). Rejestry MBC
  (`rRAMG`/`rBMODE`/`rRAMB`) nie są modelowane, pudełka 2–12 w SRAM nie są używane (zmiana pudełka — R38).
- R29 UI: panel boczny ma dwie nowe pozycje (#2, #3, ikony `zapis`/`folder` jak SF:379/385); przy domyślnej
  wysokości okna „Zakończ” jest tuż przy dolnej krawędzi (zrzuty `zrzuty/r29_*`: jasny/ciemny × PL/EN, poza gitem).
- egui nie odróżnia prawego Shift — SELECT to każdy Shift.
- LOKACJE: 221 pozycji jak PyRed (R34); teleport nie przetestowany na wszystkich mapach.
- Launcher sprawdzony automatycznie (start 5–6 s, test wątku gry) i zrzutami okna.
- CI działa od v0.1.0 (Linux, Windows, macOS); od 2026-12-01 macOS na runnerze Intel `macos-15-intel`, bo pula arm64
  (`macos-latest`) trzy razy nie przydzieliła maszyny. Okna na Linuksie/Windowsie nikt nie uruchamiał ręcznie;
  w CI golden trace'y pomijają się bez kopii pokered.
- `release.yml` (od v0.4.1, D71): `build` bez prawa zapisu, publikacja w osobnym jobie; próba na sucho przez
  `workflow_dispatch` przed każdym wydaniem.
- `$FF8B`: zapisy numeru banku ROM (`hROMBankTemp`) nie są modelowane (D37).
- Zależność narzędzia golden `boytacean`: `chrono` bez opiekuna (wyjątek w `deny.toml`), build script, `unsafe` (D29).
- Opcja #25 nazywa się „Jakość PAIN / BEST” (właściciel 2026-11-27: OG → PAIN).
- `docs/PLAN.md` w części historycznej (R0a) opisuje stan narzędzi sprzed instalacji rustup — nieaktualne, ale celowo
  zostawione jako zapis.

## Komendy

Rust z rustup (Homebrew, keg-only): w nowym terminalu działa dzięki `~/.zprofile`; w razie potrzeby
`export PATH="/usr/local/opt/rustup/bin:$HOME/.cargo/bin:$PATH"`. Komendy z katalogu repozytorium (jest w nim
`pokered/` z commitem `3c81434` i zbudowanym `pokered.gbc`).

```
cargo run --release --bin rustred                      # launcher (dane: POKERED_DIR albo ./pokered)
cargo run --release -p rustred-headless -- render --map PalletTown --x 5 --y 6 --out zrzuty/pallet.png --scale 2
cargo run --release -p rustred-headless -- pomiar --klatki 2400
cargo build --release                                  # cały workspace
POKERED_DIR=$PWD/pokered cargo test --workspace        # testy (bez pokered testy danych i golden się pomijają)
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo deny check && cargo audit
gitleaks protect --staged --no-banner                  # przed commitem
cargo run --release -p rustred-golden -- nagraj --skrypt crates/core/tests/golden/route1.wej --out crates/core/tests/golden/route1.csv
```

Commit tylko po przejściu kontroli połączonych `&&` (raz poszedł mimo błędu przez `;` — poprawione w R2).
