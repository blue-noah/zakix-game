//! L'ingresso della sonda e i segnali per lo script di openMSX (tools/core.tcl).

use core::arch::asm;
use core::panic::PanicInfo;

use zakix_core::game::{Event, FREE};
use zakix_core::reference::{Reference, SHORT_STEPS};

/// I segnali, in A quando si chiama `_mark`.
mod marks {
    /// La partita comincia.
    pub const GAME: u8 = 1;
    /// La verifica è finita, e il risultato è scritto.
    pub const END: u8 = 2;
    /// Un passo comincia.
    pub const STEP: u8 = 3;
    /// Un passo finisce: senza eventi, con un rimbalzo, con la lama che parte, con il taglio riuscito.
    pub const PLAIN: u8 = 4;
    pub const BOUNCE: u8 = 5;
    pub const LAUNCH: u8 = 6;
    pub const CUT: u8 = 7;
    /// Un panico.
    pub const PANIC: u8 = 0xEE;
}

/// L'impronta, che lo script di openMSX legge alla fine.
#[unsafe(no_mangle)]
pub static mut RESULT: u32 = 0;

/// Chiama una routine di `start.s` con un argomento a 8 bit.
///
/// L'assembly in linea dice al compilatore che la routine non richiama Rust: con `extern "C"` dovrebbe
/// tenere sulla pila le variabili di mezzo core.
macro_rules! call {
    ($symbol:literal, $value:expr) => {
        // SAFETY: le routine di `start.s` cambiano solo questi registri, e conservano IX.
        unsafe {
            asm!(concat!("call ", $symbol), inlateout("a") $value => _, out("bc") _, out("de") _, out("hl") _);
        }
    };
}

fn mark(what: u8) {
    call!("_mark", what);
}

fn write(text: &[u8]) {
    for &character in text {
        call!("_text_put", character);
    }
}

/// L'ingresso, chiamato da `start.s` con le interruzioni spente e le variabili a zero.
#[unsafe(no_mangle)]
pub extern "C" fn main() -> ! {
    call!("_text_screen", 0_u8);
    write(b"Zakix, core check: ");
    mark(marks::GAME);
    let Some(mut reference) = Reference::new(FREE) else { loop {} };
    for _ in 0..SHORT_STEPS {
        let asked = reference.cut();
        mark(marks::STEP);
        let events = reference.step(asked);
        mark(if events.has(Event::Cut) {
            marks::CUT
        } else if asked.is_some() {
            marks::LAUNCH
        } else if events.has(Event::Bounced) {
            marks::BOUNCE
        } else {
            marks::PLAIN
        });
        reference.record(events);
    }
    let value = reference.fingerprint();
    for byte in value.to_be_bytes() {
        for digit in [byte >> 4, byte & 15] {
            write(&[if digit < 10 { b'0' + digit } else { b'a' - 10 + digit }]);
        }
    }
    // SAFETY: scritto una volta, letto solo da openMSX.
    unsafe { core::ptr::addr_of_mut!(RESULT).write_volatile(value) };
    mark(marks::END);
    loop {}
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    mark(marks::PANIC);
    loop {}
}
