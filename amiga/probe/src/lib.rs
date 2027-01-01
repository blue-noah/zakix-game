//! La partita di riferimento del core, giocata su un Amiga (ADR 0011).
//!
//! Risponde a due domande: l'impronta è quella del Mac? Quanto dura un passo? Il risultato esce dal codice
//! di uscita, 0 se l'impronta coincide e 10 se no, e in righe sulla console dell'emulatore.

#![no_std]

#[cfg(target_arch = "m68k")]
mod amiga;
