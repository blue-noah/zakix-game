//! Una lastra disegnata dal blitter, con la CPU che ne calcola i bordi (ADR 0011).
//!
//! Prende la macchina e non la restituisce: scrive i tempi sulla console dell'emulatore e lascia ferma
//! l'ultima immagine.

#![no_std]

#[cfg(target_arch = "m68k")]
mod amiga;
