# ETAP R17 — animacje ataków

Data: 2026-12-04. Decyzja: D81 (podział: przyspieszacze PORSCHE → R18, dalsze kroki +1).

## Commity

| Hash | Tytuł |
|---|---|
| `7d86145` | ETAP R17: animacje ataków |
| (ten commit) | ETAP R17 — dokumentacja |

## Co zrobiono

- **Animacje przy włączonych animacjach** (OPTION „BATTLE SCENE ON”, `wOptions` bit 7 = 0): `PlayAnimation`
  z efektami specjalnymi (`SpecialEffectPointers` — wszystkie 39 procedur: błyski i palety ekranu, potrząsanie,
  krople wody, długi błysk, przesuwanie, zsuwanie, ściskanie, mruganie i drganie obrazka, kule energii, spirala,
  spadające liście i płatki, potrząsanie HUD-em przeciwnika, falujący ekran i inne), efekty po blokach klatek
  (`AnimationIdSpecialEffects`: nuty Growl, Tail Whip, Blizzard, Hyper Beam, Thunderbolt, Explosion, Rock Slide,
  błysk Mega Punch i innych), `ShareMoveAnimations` (AMNESIA/REST przeciwnika), adres zapisu bloków w `wFBDestAddr`.
- **Dźwięki ruchów** (`GetMoveSound`, `PlaySound`): numer efektu i modyfikatory z `MoveSoundTable`, przy GROWL i ROAR
  krzyk atakującego (`GetCryData`) z dodanymi modyfikatorami.
- **Silnik czasu `Audio2`** (`crates/core/src/audio/engine_2.rs`): polecenia efektów z `audio/sfx/*.asm` składane do
  bajtów (makra `macros/scripts/audio.asm`) i wykonywane jak `Audio2_UpdateMusic` w każdym VBlank — liczniki nut
  z częścią ułamkową, tempo efektów walki i krzyków, pętle, wywołania, pierwszeństwo efektów na kanałach, krzyki.
  Stan w WRAM pod adresami `wChannel…`. W walce zastępuje tabele długości efektów i krzyków (poza walką zostają).
- **Dane** z pokered w czasie działania (crate `asm`, `Result`, limity): nagłówki `SFX_Headers_1/2/3`, efekty
  z sekcji „Sound Effects 2” i „Music 2”, numery z `music_constants.asm`, `MoveSoundTable`, `CryData`, tabele
  efektów z `engine/battle/animations.asm` (makro `dc`), tilemapy `slide_down_7x5/7x3`.

## Jak zweryfikowano

| Kontrola | Wynik | Gdzie sprawdzono |
|---|---|---|
| `cargo test --workspace` z `POKERED_DIR` | **238 testów, 0 nieudanych** | lokalnie |
| `cargo test --workspace` na czystym klonie pokered (`3c81434`, bez `make red`) | 238 testów, 0 nieudanych | lokalnie |
| Test `dzwiek`: silnik wobec pomiarów z emulatora | 151 krzyków (D66) i 6 efektów (`PRESS_AB` 17, `DAMAGE` 23, `SUPER_EFFECTIVE` 22, `NOT_VERY_EFFECTIVE` 34, `LEVEL_UP` 133, `GET_ITEM_2` 181) — co do klatki | lokalnie |
| Golden **dziki_animacje** (nowy) | **2081 klatek**: SCRATCH, TAIL WHIP przeciwnika, EMBER z omdleniem | lokalnie |
| Golden **dziki_animacje_efekty** (nowy) | **3502 klatki**: DOUBLE TEAM, FOCUS ENERGY, GROWL, MIST, TACKLE przeciwnika | lokalnie |
| Golden **dziki_animacje_ekran** (nowy) | **3275 klatek**: SPLASH, ACID ARMOR, AGILITY, NIGHT SHADE (falujący ekran 127 klatek) | lokalnie |
| Golden **dziki_animacje_ataki** (nowy) | **3864 klatki**: RAZOR LEAF, ROCK SLIDE, THUNDERBOLT, SEISMIC TOSS z omdleniem | lokalnie |
| Golden **dziki_animacje_blyski** (nowy) | **3151 klatek**: HAZE, BLIZZARD, HYPER BEAM (z odpoczynkiem), MEGA PUNCH | lokalnie |
| Pozostałe 39 golden (animacje wyłączone, krzyki i efekty już przez silnik) | zgodne | lokalnie |
| clippy (z cechami i bez), rustdoc `-D warnings`, fmt, `cargo deny`, `cargo audit`, gitleaks | bez uwag | lokalnie |
| CI | — | nie uruchomiono (commity lokalne) |

Nie sprawdzono trace'em: efektów bez ruchu w zasięgu prostego trace'u — `AnimationShakeEnemyHUD` (tylko animacja
specjalna `EnemyHUDShakeAnim`), `AnimationShootManyBallsUpward` (nieużywana), `AnimationSlideMonUp` (Dig, Waterfall),
`AnimationSlideMonHalfOff` (Softboiled), `AnimationSquishMonPic`/`ShootBallsUpward` (Teleport, Sky Attack),
`AnimationSlideEnemyMonOff` (Whirlwind), `AnimationPetalsFalling`, Explosion; AMNESIA/REST przeciwnika (dzikie
Pokémony z Route 1 ich nie znają), ruchów przeciwnika innych niż TACKLE i TAIL WHIP, gry w oknie wzrokowo.

## Rozbieżności i uproszczenia

- Muzyka nie jest przeniesiona: silnik liczy tylko kanały efektów 5–8. Banki `Audio1`/`Audio3` (poza walką) — tabele
  długości jak dotąd; bank wybierany przez `wIsInBattle` (jak alarm niskiego HP, D70).
- Falujący ekran: 2 obiegi pętli na klatkę zmierzone w trace'ie (pętla bez `DelayFrame`); przesunięcia linii w obrazie
  jako efekt rastrowy.
- Nowe miejsca VBlank w długiej pracy (D81) działają z wyroczni tylko w testach; w grze bez VBlank w tych miejscach.
- Rzut Poké Ballem i animacje wymiany — R19 i poza zakresem (zapis w konsoli).

## Bezpieczeństwo

| Znalezisko | Ocena | Gdzie sprawdzono |
|---|---|---|
| Parser dźwięku (crate `asm`): `Result`, limity (16 KiB kodu, 400 plików, 256 wierszy tabel, 512 stałych), nieznane polecenie = błąd, brak etykiety = błąd | brak podatności | lokalnie (testy, clippy z `arithmetic_side_effects`) |
| Silnik czasu: odczyt kodu przez `get` (poza danymi — `sound_ret`), limit 1024 poleceń bez nuty na wywołanie, pamięć gry przez `r8`/`w8` | brak podatności, brak zawieszenia przy złych danych | lokalnie (clippy, testy) |
| Nowy kod animacji: indeksy przez `get`, arytmetyka `wrapping`, brak `unwrap`, `unsafe`, I/O, sieci | brak podatności | lokalnie (clippy) |
| Zależności, sieć, I/O | bez zmian | lokalnie (`cargo deny`, `cargo audit`) |
