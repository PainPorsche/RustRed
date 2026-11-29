# Pobiera dane gry: dekompilację pret/pokered na commicie, z którym zgodny jest RustRed.
# Downloads the game data: the pret/pokered disassembly at the commit RustRed is built against.
#
# Użycie / usage:  powershell -ExecutionPolicy Bypass -File scripts\pobierz-pokered.ps1 [katalog]
#   domyślnie / default: %APPDATA%\RustRed\pokered (jak przycisk „Pobierz dane gry” / like the “Download game data” button)
#
# Skrypt uruchamia tylko `git` (sieć: github.com). To samo robi przycisk „Pobierz dane gry” w programie (D61).
# The script runs only `git` (network: github.com). The program's “Download game data” button does the same (D61).
param([string]$Dir = (Join-Path $env:APPDATA "RustRed\pokered"))
$ErrorActionPreference = "Stop"

$Repo = "https://github.com/pret/pokered.git"
$Commit = "3c814341c81307b3193a9ea890ff3a197b09b4e3"

if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    Write-Error "Brak programu git / git not found."
}

if (Test-Path -LiteralPath $Dir) {
    $head = ""
    if (Test-Path -LiteralPath (Join-Path $Dir ".git")) {
        $head = (& git -C $Dir rev-parse HEAD 2>$null)
    }
    if ($head -eq $Commit) {
        Write-Output "${Dir}: pokered jest już na commicie $Commit / already at the right commit."
        exit 0
    }
    Write-Error "$Dir już istnieje i nie jest pokered na commicie $Commit / already exists and is not pokered at $Commit."
}

& git clone --quiet --no-checkout -- $Repo $Dir
if ($LASTEXITCODE -ne 0) { Write-Error "git clone nie powiódł się / failed." }
& git -C $Dir -c advice.detachedHead=false checkout --quiet $Commit
if ($LASTEXITCODE -ne 0) { Write-Error "git checkout nie powiódł się / failed." }

if ((& git -C $Dir rev-parse HEAD) -ne $Commit) {
    Write-Error "Nieoczekiwany commit w $Dir / unexpected commit in $Dir."
}

Write-Output "Gotowe / done: $Dir ($Commit)."
Write-Output "Uruchom / run:  cargo run --release --bin rustred"
