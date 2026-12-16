# ETAP R37 — Centrum Pokémon i przedmioty na mapie

Data: 2026-12-16. Decyzja: D103 (bez podziału; `GivePokemon` przeniesione z R42).

## Commity

| Hash | Tytuł |
|---|---|
| `e0592d9` | ETAP R37: Centrum Pokémon i przedmioty na mapie |
| (ten commit) | ETAP R37 — dokumentacja |

## Co zrobiono

- **Siostra** w 11 Centrach Pokémon: powitanie, „Shall we heal your #MON?” (tylko za pierwszym razem), HEAL / CANCEL,
  `HealParty`, maszyna z Poké Ballami drużyny i miganiem, ukłon, pożegnanie. Zgoda na leczenie zmienia miejsce powrotu
  po porażce (`SetLastBlackoutMap`).
- **Rozmowy w Centrach**: wszystkie teksty, w tym MAGIKARP za 500 ¥ przy Mt. Moon (`GivePokemon`: drużyna albo
  pudełko) i śpiewający, obracający się JIGGLYPUFF w Pewter.
- **Recepcja klubu kablowego** jak bez kabla: przed Pokédexem „We're making preparations.”, potem 90 prób połączenia
  i „This area is reserved for 2 friends who are linked by cable.”.
- **Przedmioty na mapach** (`PickUpItem`): „found X!”, obiekt znika; przy pełnym plecaku „No more room for items!”.
- **Ukryte przedmioty i monety** (54 i 12 miejsc): każde raz; monety tylko z COIN CASE, przy 9999 „Oops! Dropped some
  coins!”.
- **Itemfinder** z torby: „Yes!” z ośmioma dźwiękami albo „Nope!”.
- Tabliczki sklepów i Centrów (`MartSignText`, `PokeCenterSignText`) oraz opis głazu (`BoulderText`) mają teraz teksty
  (ten sam plik co `PickUpItemText`).

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `centrum` (2569 klatek): leczenie dwóch Pokémonów (trucizna, 0 PP, PP Up), druga rozmowa — CANCEL, recepcja bez Pokédexu | zgodny klatka w klatkę | lokalnie |
| `przedmiot_mapa` (1674): pełny plecak — ukryty przedmiot i POKé BALL zostają; po zwolnieniu miejsca kula trafia do plecaka i znika | zgodny | lokalnie |
| `ukryty_przedmiot` (1612): Itemfinder „Nope!”, „Yes!”, ukryty przedmiot, drugi raz nic, „Nope!” | zgodny | lokalnie |
| `monety` (1136): 10 monet, drugi raz nic, 9995 + 10 → 9999 i „Dropped” | zgodny | lokalnie |
| 75 dotychczasowych golden trace'ów i 3 testy `porsche_*` | zgodne bez zmian | lokalnie |
| `centrum_i_przedmioty_bez_wyroczni`: te same przyciski w grze bez wyroczni — drużyna, torba, flagi, monety i pozycja jak w emulatorze | przechodzi | lokalnie |
| `magikarp_za_500`, `jigglypuff_spiewa_i_sie_obraca`, `recepcja_bez_kabla` (stan gry, bez porównania z emulatorem) | przechodzą | lokalnie |
| Dane: teksty 11 Centrów, każdy przedmiot na mapie jest obiektem przełączanym, każde ukryte miejsce ma numer flagi, kafelki maszyny bajt w bajt z `.2bpp` | zgodne | lokalnie |
| `cargo test --workspace` (release) z `POKERED_DIR` i na czystym klonie pokered (`3c81434`) | **446 testów, 0 nieudanych** | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| Centrum i przedmioty w oknie launchera, PORSCHE | — | nie uruchomiono (UI bez zmian) |
| CI | — | nie uruchomiono (commity lokalne) |

## Rozbieżności i uproszczenia

- `HealParty` przy sześciu Pokémonach trwa w emulatorze trzy klatki dłużej; port liczy je z numerów ruchów i czeka po
  całej pracy. Leczenie po porażce nadal bez tych klatek.
- Muzyka nie gra: wyciszanie, melodia leczenia i piosenka JIGGLYPUFFA to tylko czas (D103). Piosenka z sumy nut, bez
  trace'u.
- Dźwięki Itemfindera w grze z tabeli długości — „Yes!” może pojawić się kilka klatek później niż na Game Boyu.
- Błędy oryginału odtworzone: 40 ukrytych monet daje 20, trzeci kafelek maszyny to śmieci z ROM-u, Itemfinder nie widzi
  przedmiotów w wierszu i kolumnie 0.
- Kolejka #11/#20 i Walkthrough bez zmian: żaden krok „jeszcze nie działa” nie czekał na ten etap.
- Poza etapem: ławki w Centrach (R42) i PC (R38) nadal zapisują komunikat w konsoli; gra przez kabel poza 1.0.

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Nowy parser (`events.rs`): pliki przez `PokeredDir`, limity liczby wpisów, wartości w bajcie, stała liczba kafelków i wpisów OAM; `proptest` | brak podatności | lokalnie (testy, clippy z `arithmetic_side_effects`) |
| Numery z gry i z `.sav` (sprite, przedmiot, liczba Pokémonów, numer flagi, pudełko): tabele przez `get()`, liczba Pokémonów w liczeniu VBlanków najwyżej 6, numer flagi `$FF` mieści się w WRAM | brak podatności | lokalnie (testy, clippy) |
| Bez `unsafe`, I/O, sieci, procesów i nowych zależności | brak podatności | lokalnie (`cargo deny`, `cargo audit`) |
