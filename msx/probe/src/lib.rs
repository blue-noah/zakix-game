//! La partita di riferimento del core, giocata su uno Z80 (ADR 0011).
//!
//! La ROM segnala l'inizio e la fine di ogni passo allo script di openMSX, che ne legge l'ora; alla fine
//! lascia l'impronta in `RESULT` e la mostra.

#![no_std]
#![cfg_attr(target_arch = "z80", feature(asm_experimental_arch))]

#[cfg(target_arch = "z80")]
mod msx;
