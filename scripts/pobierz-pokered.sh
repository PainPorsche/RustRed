#!/usr/bin/env bash
# Pobiera dane gry: dekompilację pret/pokered na commicie, z którym zgodny jest RustRed.
# Downloads the game data: the pret/pokered disassembly at the commit RustRed is built against.
#
# Użycie / usage:  scripts/pobierz-pokered.sh [katalog]
#   domyślnie / default: katalog danych RustRed (jak przycisk „Pobierz dane gry” / like the “Download game data” button):
#   macOS ~/Library/Application Support/RustRed/pokered, Linux ${XDG_DATA_HOME:-~/.local/share}/RustRed/pokered
#
# Skrypt uruchamia tylko `git` (sieć: github.com). To samo robi przycisk „Pobierz dane gry” w programie (D61).
# The script runs only `git` (network: github.com). The program's “Download game data” button does the same (D61).
set -euo pipefail

readonly REPO="https://github.com/pret/pokered.git"
readonly COMMIT="3c814341c81307b3193a9ea890ff3a197b09b4e3"
if [ "$(uname -s)" = "Darwin" ]; then
    readonly DOMYSLNY="$HOME/Library/Application Support/RustRed/pokered"
else
    readonly DOMYSLNY="${XDG_DATA_HOME:-$HOME/.local/share}/RustRed/pokered"
fi
readonly DIR="${1:-$DOMYSLNY}"
mkdir -p -- "$(dirname -- "$DIR")"

if ! command -v git >/dev/null 2>&1; then
    echo "Brak programu git / git not found." >&2
    exit 1
fi

if [ -e "$DIR" ]; then
    if [ -d "$DIR/.git" ] && [ "$(git -C "$DIR" rev-parse HEAD 2>/dev/null)" = "$COMMIT" ]; then
        echo "$DIR: pokered jest już na commicie $COMMIT / already at the right commit."
        exit 0
    fi
    echo "$DIR już istnieje i nie jest pokered na commicie $COMMIT — usuń go albo podaj inny katalog." >&2
    echo "$DIR already exists and is not pokered at $COMMIT — remove it or pass another directory." >&2
    exit 1
fi

git clone --quiet --no-checkout -- "$REPO" "$DIR"
git -C "$DIR" -c advice.detachedHead=false checkout --quiet "$COMMIT"

# git sprawdza skróty obiektów; tu jeszcze, czy jesteśmy dokładnie na przypiętym commicie.
# git verifies object hashes; here we also check that HEAD is exactly the pinned commit.
if [ "$(git -C "$DIR" rev-parse HEAD)" != "$COMMIT" ]; then
    echo "Nieoczekiwany commit w $DIR / unexpected commit in $DIR." >&2
    exit 1
fi

echo "Gotowe / done: $DIR ($COMMIT)."
echo "Uruchom / run:  cargo run --release --bin rustred"
