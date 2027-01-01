//! L'ingresso della sonda, la console degli emulatori e l'orologio dei CIA.

use core::panic::PanicInfo;
use core::ptr::{read_volatile, write_volatile};

use zakix_core::game::{Event, FREE};
use zakix_core::reference::{Reference, SHORT, SHORT_STEPS};

/// La trappola uaelib: esiste solo negli emulatori, dove a `$F0FF60` c'è un `JSR` o la A-line.
const UAELIB: *const u16 = 0x00F0_FF60 as *const u16;
/// La porta di debug di `WinUAE` e Copperline: argomenti a `$BFFF00`, formato a `$BFFF04`. Su un Amiga vero
/// sono registri del CIA-B, quindi si scrivono solo se c'è la trappola.
const DEBUG_ARGUMENT: *mut u32 = 0x00BF_FF00 as *mut u32;
const DEBUG_FORMAT: *mut u32 = 0x00BF_FF04 as *mut u32;
/// Il timer B del CIA-B: conta all'indietro a 709 379 Hz su un Amiga PAL.
const TIMER_LOW: *mut u8 = 0x00BF_D600 as *mut u8;
const TIMER_HIGH: *mut u8 = 0x00BF_D700 as *mut u8;
const TIMER_CONTROL: *mut u8 = 0x00BF_DF00 as *mut u8;
/// Gli interrupt: durante le misure sono spenti.
const INTENA_READ: *const u16 = 0x00DF_F01C as *const u16;
const INTENA: *mut u16 = 0x00DF_F09A as *mut u16;

/// Scrive una riga sulla console dell'emulatore; il formato è quello di `printf` e finisce con zero.
fn print(format: &'static [u8], first: u32, second: u32) {
    // SAFETY: $F0FF60 sta nello spazio della ROM estesa, leggibile su ogni Amiga; la porta di debug si
    // scrive solo se c'è la trappola che la annuncia.
    unsafe {
        if matches!(read_volatile(UAELIB), 0x4EB9 | 0xA00E) {
            write_volatile(DEBUG_ARGUMENT, first);
            write_volatile(DEBUG_ARGUMENT, second);
            write_volatile(DEBUG_FORMAT, format.as_ptr() as u32);
        }
    }
}

/// Fa partire il timer, a giro continuo.
fn start_clock() {
    // SAFETY: registri del CIA-B; con gli interrupt spenti nessun altro usa il timer.
    unsafe {
        write_volatile(TIMER_LOW, 0xFF);
        write_volatile(TIMER_HIGH, 0xFF);
        write_volatile(TIMER_CONTROL, 0x11);
    }
}

/// I battiti contati dal timer, modulo 65 536.
fn clock() -> u16 {
    // SAFETY: registri del CIA-B, leggibili su ogni Amiga. Se il byte alto cambia fra le due letture, si
    // rilegge.
    unsafe {
        loop {
            let high = read_volatile(TIMER_HIGH);
            let low = read_volatile(TIMER_LOW);
            if high == read_volatile(TIMER_HIGH) {
                return !u16::from_be_bytes([high, low]);
            }
        }
    }
}

/// Battiti del CIA in microsecondi.
const fn micros(ticks: u32) -> u32 {
    ticks * 1_410 / 1_000
}

/// Quanto costano i passi di un tipo.
#[derive(Clone, Copy)]
struct Cost {
    steps: u32,
    total: u32,
    worst: u32,
}

impl Cost {
    const NONE: Self = Self { steps: 0, total: 0, worst: 0 };

    fn add(&mut self, ticks: u32) {
        self.steps += 1;
        self.total += ticks;
        self.worst = self.worst.max(ticks);
    }

    fn mean(self) -> u32 {
        micros(self.total / self.steps.max(1))
    }
}

/// L'ingresso, chiamato da `AmigaDOS` come una funzione C.
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> i32 {
    let Some(mut reference) = Reference::new(FREE) else { return 20 };
    // SAFETY: INTENA si legge e si riscrive com'era, alla fine.
    let interrupts = unsafe { read_volatile(INTENA_READ) };
    // SAFETY: come sopra; il bit 14 spegne tutti gli interrupt.
    unsafe { write_volatile(INTENA, 0x4000) };
    start_clock();
    let (mut all, mut plain, mut bounce) = (Cost::NONE, Cost::NONE, Cost::NONE);
    let (mut launch, mut cut) = (Cost::NONE, Cost::NONE);
    for _ in 0..SHORT_STEPS {
        let asked = reference.cut();
        let before = clock();
        let events = reference.step(asked);
        let ticks = u32::from(clock().wrapping_sub(before));
        reference.record(events);
        all.add(ticks);
        let kind = if events.has(Event::Cut) {
            &mut cut
        } else if asked.is_some() {
            &mut launch
        } else if events.has(Event::Bounced) {
            &mut bounce
        } else {
            &mut plain
        };
        kind.add(ticks);
    }
    // SAFETY: si riaccende ciò che era acceso; il bit 15 dice di accendere.
    unsafe { write_volatile(INTENA, interrupts | 0x8000) };
    print(b"zakix: impronta %08lx, attesa %08lx\n\0", reference.fingerprint(), SHORT);
    print(b"zakix: passo medio %ld us, su %ld passi\n\0", all.mean(), all.steps);
    print(b"zakix: senza eventi, medio %ld us, peggiore %ld us\n\0", plain.mean(), micros(plain.worst));
    print(b"zakix: con un rimbalzo, medio %ld us, peggiore %ld us\n\0", bounce.mean(), micros(bounce.worst));
    print(
        b"zakix: con la lama che parte, medio %ld us, peggiore %ld us\n\0",
        launch.mean(),
        micros(launch.worst),
    );
    print(b"zakix: con il taglio, medio %ld us, peggiore %ld us\n\0", cut.mean(), micros(cut.worst));
    if reference.fingerprint() == SHORT { 0 } else { 10 }
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    print(b"zakix: panico\n\0", 0, 0);
    loop {
        core::hint::spin_loop();
    }
}
