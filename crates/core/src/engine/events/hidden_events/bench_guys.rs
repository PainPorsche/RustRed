//! `engine/events/hidden_events/bench_guys.asm`: rozmowa z siedzącym na ławce w Centrum (ETAP R43).

use crate::exec::GameResult;
use crate::home::text_script::print_predef_text_id;
use crate::home::window::enable_auto_text_box_drawing;
use crate::hw::sprite1;
use crate::mem::Gb;

/// Tekst ławki: wpis `BenchGuyTextPointers` z bieżącą mapą i kierunkiem gracza.
///
/// # Źródło asm
/// `engine/events/hidden_events/bench_guys.asm` → `PrintBenchGuyText` (`.loop`, `.match`, `jp PrintPredefTextID`).
///
/// # Zgodność ze sprzętem
/// Błąd oryginału odtworzony: po złym kierunku brakuje `inc hl`, więc pętla czyta tabelę przesuniętą o bajt
/// (numer tekstu jako mapę, mapę jako kierunek…) i omija bajt końca `$FF`.
///
/// # Uproszczenia
/// Gdy przesunięta pętla wyjdzie poza tabelę (w grze czyta dalsze bajty ROM-u, w końcu VRAM), procedura wraca bez
/// tekstu i pisze komunikat w konsoli.
///
/// # Errors
/// Soft reset z `Joypad`.
pub async fn print_bench_guy_text(gb: &mut Gb) -> GameResult {
    enable_auto_text_box_drawing(gb);
    // Bajty tabeli w układzie ROM-u: mapa, kierunek, numer tekstu predef (`db_tx_pre`), na końcu `$FF`.
    let mut table = Vec::new();
    for guy in &gb.data.map_events.bench_guys {
        let id = gb.data.text.predef_id(&guy.text).unwrap_or(0);
        table.extend([guy.map, guy.facing, id]);
    }
    table.push(0xFF);
    let (map, facing) = (gb.wram.cur_map, gb.wram.spr1(sprite1::FACING_DIRECTION));
    match bench_guy_text_id(&table, map, facing) {
        Bench::Text(id) => return print_predef_text_id(gb, id).await,
        Bench::End => return Ok(()),
        Bench::OutOfTable => {}
    }
    gb.port
        .log("[A] ławka: odczyt poza BenchGuyTextPointers (błąd oryginału) — tekst pominięty");
    Ok(())
}

/// Wynik pętli `PrintBenchGuyText`.
#[derive(Debug, PartialEq, Eq)]
enum Bench {
    /// Numer tekstu predef.
    Text(u8),
    /// Bajt `$FF` bez dopasowania.
    End,
    /// Odczyt poza tabelą (po błędzie przesunięcia).
    OutOfTable,
}

/// Pętla `PrintBenchGuyText` po bajtach tabeli.
fn bench_guy_text_id(table: &[u8], map: u8, facing: u8) -> Bench {
    let mut hl = 0;
    loop {
        let Some(&a) = table.get(hl) else {
            return Bench::OutOfTable;
        };
        hl += 1;
        if a == 0xFF {
            return Bench::End;
        }
        if a != map {
            hl += 2;
            continue;
        }
        let Some(&b) = table.get(hl) else {
            return Bench::OutOfTable;
        };
        hl += 1;
        if facing != b {
            continue; // brak `inc hl` (błąd oryginału)
        }
        return table.get(hl).map_or(Bench::OutOfTable, |id| Bench::Text(*id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tekst_lawki_i_przesuniecie_po_zlym_kierunku() {
        // Dwie ławki: mapa $29 (w lewo $08, tekst 5) i $3A (w lewo, tekst 6).
        let table = [0x29, 0x08, 5, 0x3A, 0x08, 6, 0xFF];
        assert_eq!(bench_guy_text_id(&table, 0x29, 0x08), Bench::Text(5));
        assert_eq!(bench_guy_text_id(&table, 0x3A, 0x08), Bench::Text(6));
        assert_eq!(bench_guy_text_id(&table, 0x10, 0x08), Bench::End);
        // Zły kierunek: dalej czyta numer tekstu jako mapę (5, potem 0x08 …) i wychodzi poza tabelę.
        assert_eq!(bench_guy_text_id(&table, 0x29, 0x04), Bench::OutOfTable);
        // Przesunięty odczyt może trafić na „mapę” równą numerowi tekstu: 5 → kierunek $3A.
        assert_eq!(bench_guy_text_id(&table, 0x29, 0x3A), Bench::OutOfTable);
        let table = [0x29, 0x08, 0x29, 0x04, 7, 0xFF];
        assert_eq!(bench_guy_text_id(&table, 0x29, 0x04), Bench::Text(7));
    }
}
