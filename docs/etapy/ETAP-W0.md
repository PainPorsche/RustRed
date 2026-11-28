# ETAP W0 — specyfikacja wyglądu launchera

Data: 2026-11-27. Etap wstawiony przed R5: przywrócenie wyglądu Strings Finder/MacPeach (pierwotna specyfikacja).
Kod aplikacji **bez zmian**.

## Commity

| Hash | Tytuł |
|---|---|
| `0f1f105` | ETAP W0: specyfikacja wyglądu launchera i wzorce graficzne |
| (ten commit) | ETAP W0 — dokumentacja |

## Co zrobiono

- Wyciągnięcie wiadomości właściciela z transkryptu sesji `4d52f5af` skryptem (11 wiadomości + odpowiedzi
  z narzędzia pytań) do prywatnej notatki (poza gitem). O wyglądzie mówi tylko §5 promptu
  startowego („akcent `#ed458c`, panel boczny z falami, karty, PL/EN, tryb ciemny”) i polecenie z tej sesji.
- `docs/design/`: 8 zrzutów wzorców pod czytelnymi nazwami + opis każdego (`README.md`).
- `docs/DESIGN_SPEC.md` (13 sekcji): wartości dosłownie z kodu, z plikiem i numerem linii.
- Etap W (W0–W7) w `docs/PLAN.md`.
- Prywatne notatki i lokalne archiwa wzorców wykluczone z gita.

## Jak zweryfikowano

| Kontrola | Wynik |
|---|---|
| Palety SF ↔ MP | 11 kolorów i 6 krycia identyczne co do bajtu (`round(x·255)` z `Theme.swift`) |
| `konsola` PY ↔ `terminal` MP | **różne** (`#f7f7fa`/`#212024` vs `#f7f5f7`/`#1f1c21`) → pytanie P4 |
| Numery linii w `DESIGN_SPEC.md` | sprawdzone `grep -n` w źródłach (10 poprawek po sprawdzeniu) |
| Prywatność nowych plików | brak nazwy użytkownika, e-maila i ścieżek bezwzględnych |
| gitleaks (staged) | bez uwag |
| fmt / clippy / test / doc | nie uruchamiane — kod bez zmian |

Nie sprawdzono: wyglądu obecnego launchera na ekranie (opis §11 z kodu), możliwości egui na żywo (gradienty,
cienie, fonty) — to krok W1.

## Rozbieżności i decyzje

Rozstrzygnięte regułą „wyższe źródło wygrywa” (R1–R7) i pytania (P1–P8): `DESIGN_SPEC.md` §12.

## Bezpieczeństwo

Nowych znalezisk nie ma. Ograniczenia dla przebudowy (fonty bez sieci, zrzuty tylko w buildach dev do `zrzuty/`,
bez TCC, CWE-150): `DESIGN_SPEC.md` §13.
