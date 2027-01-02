//! La sonda: un copper, quattro bitplane di 320×256 in due pagine, e il blitter per linee e riempimenti.

use core::panic::PanicInfo;
use core::ptr::{read_volatile, write_volatile};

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
/// I registri del chipset.
const CUSTOM: u32 = 0x00DF_F000;

unsafe extern "C" {
    /// Memoria Chip a zero (`chip.s`).
    fn alloc_chip(size: u32) -> u32;
}

/// Un vertice sullo schermo, in sedicesimi di pixel.
type Dot = (i16, i16);

const SIDES: usize = 6;
/// La stessa lastra, lo stesso taglio e lo stesso zoom della sonda per MSX, spostati al centro di 320×256.
const SLAB: [Dot; SIDES] =
    [(2_838, 478), (4_122, 1_361), (3_850, 2_895), (2_294, 3_560), (1_006, 2_682), (1_278, 1_148)];
const PIECE: [Dot; SIDES] =
    [(2_492, 660), (2_932, 912), (2_722, 3_376), (2_294, 3_560), (1_006, 2_682), (1_278, 1_148)];
const ZOOMED: [Dot; SIDES] =
    [(3_133, 460), (3_614, 736), (3_385, 3_434), (2_916, 3_636), (1_506, 2_674), (1_803, 995)];
const FRAMES: i16 = 16;

const ROWS: u32 = 256;
/// Byte per riga di un bitplane.
const WIDE: u32 = 40;
const PLANE: u32 = WIDE * ROWS;
/// Due pagine di due bitplane, più uno vuoto che le due hanno in comune e che riempie i quattro del gioco.
const PAGE: u32 = 2 * PLANE;

fn custom(register: u32, value: u16) {
    // SAFETY: registri del chipset; la macchina è nostra.
    unsafe { write_volatile((CUSTOM + register) as *mut u16, value) };
}

#[expect(clippy::cast_possible_truncation, reason = "le due metà di un indirizzo")]
fn custom_address(register: u32, address: u32) {
    custom(register, (address >> 16) as u16);
    custom(register + 2, address as u16);
}

/// Aspetta che il blitter abbia finito. La prima lettura a vuoto serve agli Agnus più vecchi.
fn wait() {
    // SAFETY: DMACONR si legge soltanto.
    unsafe {
        let status = (CUSTOM + 2) as *const u16;
        read_volatile(status);
        while read_volatile(status) & 0x4000 != 0 {}
    }
}

/// Pulisce `planes` bitplane di fila.
fn clear(address: u32, planes: u16) {
    for plane in 0..u32::from(planes) {
        wait();
        custom_address(0x054, address + plane * PLANE);
        custom(0x066, 0);
        custom(0x040, 0x0100);
        custom(0x042, 0);
        custom(0x058, (256 << 6) | 20);
    }
}

/// Una linea in un bitplane, con il blitter.
#[expect(clippy::cast_sign_loss, reason = "i registri vogliono il complemento a due")]
fn line(plane: u32, from: Dot, to: Dot) {
    let (x, y) = (from.0 >> 4, from.1 >> 4);
    let (across, down) = ((to.0 >> 4) - x, (to.1 >> 4) - y);
    let (wide, tall) = (across.abs(), down.abs());
    let (long, short) = (wide.max(tall), wide.min(tall));
    // SUD, SUL e AUL: quale asse è il lungo, e da che parte vanno i due.
    let way = if wide >= tall {
        0x10 | (u16::from(down < 0) << 3) | (u16::from(across < 0) << 2)
    } else {
        (u16::from(across < 0) << 3) | (u16::from(down < 0) << 2)
    };
    let sign = 4 * short - 2 * long;
    let place = plane + y as u32 * WIDE + (x as u32 >> 4) * 2;
    wait();
    custom(0x044, 0xFFFF);
    custom(0x046, 0xFFFF);
    custom(0x074, 0x8000);
    custom(0x072, 0xFFFF);
    custom(0x060, 40);
    custom(0x066, 40);
    custom(0x062, (4 * short) as u16);
    custom(0x064, (4 * (short - long)) as u16);
    custom_address(0x050, sign as u16 as u32);
    custom_address(0x048, place);
    custom_address(0x054, place);
    custom(0x040, (x as u16) << 12 | 0x0BCA);
    custom(0x042, way | (u16::from(sign < 0) << 6) | 1);
    custom(0x058, (long as u16 + 1) << 6 | 2);
}

fn outline(plane: u32, dots: &[Dot; SIDES]) {
    let mut before = dots[SIDES - 1];
    for &dot in dots {
        line(plane, before, dot);
        before = dot;
    }
}

/// Segna su ogni riga dove la lastra comincia e dove finisce: un punto per lato. Dice la prima riga e quante
/// sono.
#[expect(clippy::cast_sign_loss, reason = "righe e colonne dello schermo")]
fn edges(plane: u32, dots: &[Dot; SIDES]) -> (u32, u32) {
    let (mut first, mut last) = (ROWS, 0);
    let mut from = dots[SIDES - 1];
    for &to in dots {
        let (high, low) = if to.1 > from.1 { (from, to) } else { (to, from) };
        // Conta il centro di ogni riga.
        let (top, bottom) = ((high.1 + 7) >> 4, (low.1 + 7) >> 4);
        if bottom > top {
            // In 65 536-esimi di pixel.
            let slope = i32::from(low.0 - high.0) * 0x1_0000 / i32::from(low.1 - high.1);
            let mut x = (i32::from(high.0) << 12) + (slope >> 4) * i32::from(top * 16 + 8 - high.1);
            let mut row = plane + top as u32 * WIDE;
            for _ in top..bottom {
                let column = (x >> 16) as u32;
                let byte = (row + (column >> 3)) as *mut u8;
                // SAFETY: la lastra sta dentro il bitplane, che è nostro. In XOR: se i due lati si toccano,
                // la riga resta vuota invece di riempirsi fino al bordo.
                unsafe { write_volatile(byte, read_volatile(byte) ^ (0x80 >> (column & 7))) };
                x += slope;
                row += WIDE;
            }
            first = first.min(top as u32);
            last = last.max(bottom as u32);
        }
        from = to;
    }
    (first, last - first)
}

/// Riempie fra i due punti di ogni riga, con il blitter, all'indietro.
#[expect(clippy::cast_possible_truncation, reason = "al più 256 righe")]
fn fill(plane: u32, (first, count): (u32, u32)) {
    let last = plane + (first + count) * WIDE - 2;
    wait();
    custom(0x044, 0xFFFF);
    custom(0x046, 0xFFFF);
    custom(0x064, 0);
    custom(0x066, 0);
    custom_address(0x050, last);
    custom_address(0x054, last);
    custom(0x040, 0x09F0);
    custom(0x042, 0x000A);
    custom(0x058, (count as u16) << 6 | 20);
}

/// Il copper: uno schermo di 320×256 con quattro bitplane e la tavolozza del mondo di Carta.
struct Copper {
    list: u32,
    empty: u32,
}

impl Copper {
    fn show(&self, page: u32) {
        let mut at = self.list as *mut u16;
        let mut put = |register: u16, value: u16| {
            // SAFETY: la lista è nostra, e ci sta tutta.
            unsafe {
                write_volatile(at, register);
                write_volatile(at.add(1), value);
                at = at.add(2);
            }
        };
        for (register, value) in [
            (0x1FC, 0),
            (0x08E, 0x2C81),
            (0x090, 0x2CC1),
            (0x092, 0x0038),
            (0x094, 0x00D0),
            (0x100, 0x4200),
            (0x102, 0),
            (0x104, 0),
            (0x106, 0x0C00),
            (0x108, 0),
            (0x10A, 0),
            (0x10C, 0x0011),
            (0x180, 0x0213),
            (0x182, 0x0F64),
            (0x184, 0x0FED),
            (0x186, 0x0FED),
        ] {
            put(register, value);
        }
        let mut register = 0x0E0;
        for address in [page, page + PLANE, self.empty, self.empty] {
            #[expect(clippy::cast_possible_truncation, reason = "le due metà di un indirizzo")]
            let (high, low) = ((address >> 16) as u16, address as u16);
            put(register, high);
            put(register + 2, low);
            register += 4;
        }
        put(0xFFFF, 0xFFFE);
    }
}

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

/// I battiti di un lavoro, blitter compreso.
fn measure(work: impl FnOnce()) -> u32 {
    let before = clock();
    work();
    wait();
    u32::from(clock().wrapping_sub(before))
}

/// Lo zoom su due pagine: il quadro medio e il peggiore, in microsecondi.
fn zoom(copper: &Copper, pages: [u32; 2], whole: bool) -> (u32, u32) {
    let (mut total, mut worst) = (0, 0);
    let mut dots = PIECE;
    for frame in 0..FRAMES {
        let page = pages[usize::from(frame % 2 == 0)];
        let ticks = measure(|| {
            for (dot, (start, end)) in dots.iter_mut().zip(PIECE.iter().zip(&ZOOMED)) {
                dot.0 += (end.0 - start.0) / FRAMES;
                dot.1 += (end.1 - start.1) / FRAMES;
            }
            clear(page, 2);
            if whole {
                wait();
                let rows = edges(page, &dots);
                fill(page, rows);
            }
            outline(page + PLANE, &dots);
        });
        copper.show(page);
        total += ticks;
        worst = worst.max(ticks);
    }
    (micros(total / 16), micros(worst))
}

/// L'ingresso, chiamato da `AmigaDOS` come una funzione C.
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> i32 {
    // SAFETY: exec è sempre aperta.
    let memory = unsafe { alloc_chip(2 * PAGE + PLANE + 256) };
    if memory == 0 {
        print(b"zakix: manca la memoria Chip\n\0", 0, 0);
        return 20;
    }
    let pages = [memory, memory + PAGE];
    let copper = Copper { empty: memory + 2 * PAGE, list: memory + 2 * PAGE + PLANE };
    // Interrupt e DMA del sistema spenti; poi bitplane, copper e blitter.
    custom(0x09A, 0x7FFF);
    custom(0x096, 0x7FFF);
    copper.show(pages[0]);
    custom_address(0x080, copper.list);
    custom(0x088, 0);
    custom(0x096, 0x83C0);
    start_clock();

    let cleaned = measure(|| clear(pages[0], 2));
    let mut rows = (0, 0);
    let marked = measure(|| rows = edges(pages[0], &SLAB));
    let filled = measure(|| fill(pages[0], rows));
    let lined = measure(|| outline(pages[0] + PLANE, &SLAB));
    let cut = measure(|| line(pages[0] + PLANE, (3_012, 3_652), (2_592, 482)));
    let bare = zoom(&copper, pages, false);
    let whole = zoom(&copper, pages, true);

    print(
        b"zakix: due bitplane puliti %ld us, bordi di 192 righe %ld us\n\0",
        micros(cleaned),
        micros(marked),
    );
    print(b"zakix: riempimento %ld us, contorno %ld us\n\0", micros(filled), micros(lined));
    print(b"zakix: lama %ld us\n\0", micros(cut), 0);
    print(b"zakix: zoom, solo contorno: medio %ld us, peggiore %ld us\n\0", bare.0, bare.1);
    print(b"zakix: zoom, quadro intero: medio %ld us, peggiore %ld us\n\0", whole.0, whole.1);
    print(b"zakix: finito\n\0", 0, 0);
    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    print(b"zakix: panico\n\0", 0, 0);
    loop {
        core::hint::spin_loop();
    }
}
