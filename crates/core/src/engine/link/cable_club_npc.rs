//! `engine/link/cable_club_npc.asm`: recepcja klubu kablowego bez podłączonego kabla (ETAP R37).

use crate::engine::movie::oak_speech::oak_speech::far_text;
use crate::exec::GameResult;
use crate::home::delay::delay_frames;
use crate::home::text::print_text;
use crate::home::vblank::delay_frame;
use crate::hw::EVENT_GOT_POKEDEX;
use crate::mem::Gb;
use crate::ram::{
    H_SERIAL_RECEIVE_DATA, H_SERIAL_RECEIVED_NEW_DATA, H_SERIAL_SEND_DATA, W_LINK_TIMEOUT_COUNTER,
    W_UNKNOWN_SERIAL_COUNTER,
};

/// `TX_SCRIPT_CABLE_CLUB_RECEPTIONIST` (makro `script_cable_club_receptionist`).
pub const TX_SCRIPT_CABLE_CLUB_RECEPTIONIST: u8 = 0xF6;
/// `CONNECTION_NOT_ESTABLISHED`; tę samą wartość daje odczyt portu bez kabla.
const CONNECTION_NOT_ESTABLISHED: u8 = 0xFF;
/// `SERIAL_NO_DATA_BYTE`.
const SERIAL_NO_DATA_BYTE: u8 = 0xFE;
/// `BIT_LINK_CONNECTED` w `wStatusFlags4`.
const BIT_LINK_CONNECTED: u8 = 6;
/// Próby połączenia (`wLinkTimeoutCounter`), po jednej na klatkę.
const LINK_TIMEOUT: u8 = 90;

/// Recepcjonistka: bez Pokédexu „We're making preparations.”, z Pokédexem próba połączenia (90 obrotów) i „This area is
/// reserved for 2 friends who are linked by cable.”.
///
/// # Źródło asm
/// `engine/link/cable_club_npc.asm` → `CableClubNPC` (`.receivedPokedex`, `.establishConnectionLoop`,
/// `.failedToEstablishConnection`, `.didNotConnect`); `home/serial.asm` → `Serial` (`.connectionNotYetEstablished`).
///
/// # Zgodność ze sprzętem
/// Bez kabla transfer z zegarem wewnętrznym kończy się po ~1 ms bajtem `$FF`, który przerwanie wpisuje do
/// `hSerialConnectionStatus` — to nadal `CONNECTION_NOT_ESTABLISHED`, więc pętla trwa do końca licznika.
///
/// # Uproszczenia
/// Gra przez kabel (`.establishedConnection`, `LinkMenu`) poza zakresem wersji 1.0. Zerowanie `rDIV` w przerwaniu
/// szeregowym pominięte (w grze zmienia tylko ciąg liczb losowych; w testach losowe z trace'u).
///
/// # Errors
/// Soft reset w tekstach.
pub async fn cable_club_npc(gb: &mut Gb) -> GameResult {
    print_far(gb, "_CableClubNPCWelcomeText").await?;
    if gb.wram.event(EVENT_GOT_POKEDEX) {
        gb.wram.menu_joypad_poll_count = 1;
        let mut counter = LINK_TIMEOUT;
        loop {
            gb.hram.serial_connection_status = CONNECTION_NOT_ESTABLISHED;
            gb.w8(H_SERIAL_RECEIVE_DATA, 0);
            counter -= 1;
            gb.w8(W_LINK_TIMEOUT_COUNTER, counter);
            if counter == 0 {
                break;
            }
            // Przerwanie `Serial` po transferze bez kabla.
            gb.w8(H_SERIAL_RECEIVE_DATA, CONNECTION_NOT_ESTABLISHED);
            gb.w8(H_SERIAL_RECEIVED_NEW_DATA, 1);
            gb.w8(H_SERIAL_SEND_DATA, SERIAL_NO_DATA_BYTE);
            delay_frame(gb).await;
        }
        print_far(gb, "_CableClubNPCAreaReservedFor2FriendsLinkedByCableText").await?;
    } else {
        delay_frames(gb, 60).await;
        print_far(gb, "_CableClubNPCMakingPreparationsText").await?;
    }
    // .didNotConnect
    gb.w8(W_UNKNOWN_SERIAL_COUNTER, 0);
    gb.w8(W_UNKNOWN_SERIAL_COUNTER + 1, 0);
    gb.wram.status_flags4 &= !(1 << BIT_LINK_CONNECTED);
    gb.wram.menu_joypad_poll_count = 0;
    Ok(())
}

/// `PrintText` tekstu `text_far label` + `text_end`.
async fn print_far(gb: &mut Gb, label: &str) -> GameResult {
    let src = far_text(gb, &[label]);
    print_text(gb, src).await
}
