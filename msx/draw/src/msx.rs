//! La sonda: SCREEN 5, due pagine, comandi del V9968 in modo veloce.

use core::arch::asm;
use core::panic::PanicInfo;
use core::ptr::addr_of_mut;

/// I lavori che si misurano. `_mark` li riceve all'inizio, e con il bit 7 alla fine.
mod marks {
    pub const CLEAR: u8 = 1;
    pub const EDGES: u8 = 2;
    pub const FILL: u8 = 3;
    pub const OUTLINE: u8 = 4;
    pub const BLADE: u8 = 5;
    /// Un quadro intero dello zoom: pagina pulita, lastra e contorno.
    pub const WHOLE: u8 = 6;
    /// Un quadro dello zoom con il solo contorno.
    pub const BARE: u8 = 7;
    /// Le pendenze dei lati, una volta per taglio.
    pub const SLOPES: u8 = 9;
    pub const END: u8 = 99;
    pub const PANIC: u8 = 0x6E;
}

/// Un vertice sullo schermo, in sedicesimi di pixel.
type Dot = (i16, i16);

const SIDES: usize = 6;
/// La lastra intera: un esagono di raggio 100.
const SLAB: [Dot; SIDES] =
    [(2_326, 126), (3_610, 1_009), (3_338, 2_543), (1_782, 3_208), (494, 2_330), (766, 796)];
/// Il pezzo che resta dopo il taglio, e dove lo porta lo zoom: la stessa forma, più grande.
const PIECE: [Dot; SIDES] =
    [(1_980, 308), (2_420, 560), (2_210, 3_024), (1_782, 3_208), (494, 2_330), (766, 796)];
const ZOOMED: [Dot; SIDES] =
    [(2_621, 108), (3_102, 384), (2_873, 3_082), (2_404, 3_284), (994, 2_322), (1_291, 643)];
/// In quanti quadri.
const FRAMES: i16 = 16;

const DARK: u8 = 1;
const CORAL: u8 = 2;
const LIGHT: u8 = 3;

/// Le righe da riempire: dove cominciano e dove finiscono, e poi pagina e colore (`vdp.s` le legge).
#[unsafe(no_mangle)]
pub static mut LEFT: [u8; 256] = [0; 256];
#[unsafe(no_mangle)]
pub static mut RIGHT: [u8; 256] = [0; 256];
#[unsafe(no_mangle)]
pub static mut PAGE: u8 = 0;
#[unsafe(no_mangle)]
pub static mut COLOR: u8 = 0;

fn call_mark(what: u8) {
    // SAFETY: le routine di `start.s` cambiano solo questi registri.
    unsafe { asm!("call _mark", inlateout("a") what => _, out("bc") _, out("de") _, out("hl") _) };
}

/// Misura un lavoro, comandi del VDP compresi.
fn measure(what: u8, work: impl FnOnce()) {
    call_mark(what);
    work();
    wait();
    call_mark(what | 0x80);
}

/// Aspetta che il motore dei comandi abbia finito.
fn wait() {
    // SAFETY: legge soltanto lo stato del VDP.
    unsafe { asm!("call _vdp_wait", out("a") _) };
}

fn register(number: u8, value: u8) {
    // SAFETY: scrive un registro del VDP; le interruzioni sono spente.
    unsafe { asm!("call _vdp_register", inlateout("a") value => _, inlateout("l") number | 0x80 => _) };
}

/// Un comando: DX, DY, NX, NY, CLR, ARG e CMD, come stanno nei registri da 36 a 46.
fn command(block: &[u8; 11]) {
    // SAFETY: `vdp.s` legge undici byte da HL.
    unsafe {
        asm!("call _vdp_command", inlateout("hl") block.as_ptr() as u16 => _, out("a") _, out("bc") _);
    };
}

fn clear(page: u8) {
    command(&[0, 0, 0, page, 0, 1, 212, 0, DARK * 0x11, 0, 0xC0]);
}

fn line(page: u8, from: Dot, to: Dot, color: u8) {
    let (x, y) = ((from.0 >> 4) as u8, (from.1 >> 4) as u8);
    let (across, down) = ((to.0 >> 4) - (from.0 >> 4), (to.1 >> 4) - (from.1 >> 4));
    let (wide, tall) = (across.unsigned_abs() as u8, down.unsigned_abs() as u8);
    let (long, short, major) = if wide >= tall { (wide, tall, 0) } else { (tall, wide, 1) };
    let way = major | if across < 0 { 4 } else { 0 } | if down < 0 { 8 } else { 0 };
    command(&[x, 0, y, page, long, 0, short, 0, color, way, 0x70]);
}

fn outline(page: u8, dots: &[Dot; SIDES]) {
    let mut before = dots[SIDES - 1];
    for &dot in dots {
        line(page, before, dot, LIGHT);
        before = dot;
    }
}

/// Di quanto cambia la x a ogni riga di un lato, in 256-esimi di pixel e in complemento a due. Lo zoom non
/// la cambia: basta calcolarla una volta per taglio. Un lato più basso di una riga non ne ha bisogno.
fn slope(from: Dot, to: Dot) -> u16 {
    let (across, down) = (from.0.abs_diff(to.0), from.1.abs_diff(to.1));
    if down < 16 {
        return 0;
    }
    let whole = across * 16 / down;
    let rest = across * 16 - whole * down;
    let slope = whole * 16 + rest * 16 / down;
    if (to.0 < from.0) == (to.1 < from.1) { slope } else { slope.wrapping_neg() }
}

fn slopes(dots: &[Dot; SIDES]) -> [u16; SIDES] {
    let mut before = dots[SIDES - 1];
    dots.map(|dot| slope(core::mem::replace(&mut before, dot), dot))
}

/// Calcola dove comincia e dove finisce ogni riga; dice la prima e quante sono. I vertici sono in senso
/// orario: a destra i lati scendono, a sinistra salgono.
fn edges(dots: &[Dot; SIDES], slopes: &[u16; SIDES]) -> (u8, u8) {
    let (mut first, mut last) = (255, 0);
    let mut from = dots[SIDES - 1];
    for (&to, &slope) in dots.iter().zip(slopes) {
        let down = to.1 > from.1;
        let (high, low) = if down { (from, to) } else { (to, from) };
        // Conta il centro di ogni riga.
        let (top, bottom) = ((high.1 + 7) >> 4, (low.1 + 7) >> 4);
        if bottom > top {
            // La x al centro della prima riga, che è al più un pixel sotto il vertice.
            let shift = ((slope as i16) >> 4) * (top * 16 + 8 - high.1);
            let start = (high.0 << 4).wrapping_add(shift);
            // SAFETY: nessun altro usa le due tabelle mentre si scrivono, e le righe sono meno di 256.
            unsafe {
                let side = if down { addr_of_mut!(RIGHT) } else { addr_of_mut!(LEFT) };
                let place = side.cast::<u8>() as u16 + top as u16;
                asm!("call _edge", inlateout("a") (bottom - top) as u8 => _, inlateout("hl") start as u16 => _,
                    inlateout("bc") place => _, in("de") slope);
            }
            first = first.min(top as u8);
            last = last.max(bottom as u8);
        }
        from = to;
    }
    (first, last - first)
}

fn fill(page: u8, color: u8, (first, count): (u8, u8)) {
    // SAFETY: `vdp.s` legge le tabelle, la pagina e il colore appena scritti.
    unsafe {
        addr_of_mut!(PAGE).write_volatile(page);
        addr_of_mut!(COLOR).write_volatile(color);
        asm!("call _vdp_rows", inlateout("b") count => _, inlateout("c") first => _, out("a") _,
            out("de") _, out("hl") _);
    }
}

fn show(page: u8) {
    register(2, 0x1F | page << 5);
}

/// Lo zoom, un quadro per volta su due pagine. Resta a metà strada, per la schermata.
fn zoom(mark: u8, whole: bool) {
    let mut dots = PIECE;
    let slopes = slopes(&dots);
    for frame in 1..=FRAMES {
        let page = (frame & 1) as u8;
        measure(mark, || {
            for (dot, (start, end)) in dots.iter_mut().zip(PIECE.iter().zip(&ZOOMED)) {
                dot.0 += (end.0 - start.0) / FRAMES;
                dot.1 += (end.1 - start.1) / FRAMES;
            }
            clear(page);
            if whole {
                let rows = edges(&dots, &slopes);
                fill(page, CORAL, rows);
            }
            outline(page, &dots);
        });
        show(page);
    }
}

/// L'ingresso, chiamato da `start.s` con le interruzioni spente e le variabili a zero.
#[unsafe(no_mangle)]
pub extern "C" fn main() -> ! {
    // SAFETY: come `call_mark`.
    unsafe { asm!("call _screen", inlateout("a") 5_u8 => _, out("bc") _, out("de") _, out("hl") _) };
    // I comandi estesi e il modo veloce del V9968, poi lo stato 2, che dice se il motore lavora.
    // SAFETY: la porta 9Ch sblocca i registri che il V9958 non ha.
    unsafe { asm!("out (0x9C), a", in("a") 0_u8) };
    register(21, 0);
    register(20, 1);
    register(15, 2);
    // La tavolozza del mondo di Carta: viola, corallo e quasi bianco. 3 bit per canale.
    register(16, DARK);
    for [red_blue, green] in [[0x12_u8, 0], [0x72, 3], [0x76, 7]] {
        // SAFETY: la porta della tavolozza.
        unsafe { asm!("out (0x9A), a", in("a") red_blue) };
        unsafe { asm!("out (0x9A), a", in("a") green) };
    }
    register(7, DARK);

    measure(marks::CLEAR, || clear(0));
    let mut slants = [0; SIDES];
    measure(marks::SLOPES, || slants = slopes(&SLAB));
    let mut rows = (0, 0);
    measure(marks::EDGES, || rows = edges(&SLAB, &slants));
    measure(marks::FILL, || fill(0, CORAL, rows));
    measure(marks::OUTLINE, || outline(0, &SLAB));
    measure(marks::BLADE, || line(0, (2_500, 3_300), (2_080, 130), LIGHT));
    call_mark(8);
    // Due secondi, per la schermata.
    for _ in 0..30_000_u16 {
        wait();
        register(7, DARK);
    }
    zoom(marks::BARE, false);
    zoom(marks::WHOLE, true);
    call_mark(marks::END);
    loop {}
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    call_mark(marks::PANIC);
    loop {}
}
