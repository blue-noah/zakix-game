//! Una lastra disegnata dal V9968, con lo Z80 che ne calcola i bordi (ADR 0011).
//!
//! La ROM segnala l'inizio e la fine di ogni lavoro allo script di openMSX, che ne legge l'ora.

#![no_std]
#![cfg_attr(target_arch = "z80", feature(asm_experimental_arch))]

#[cfg(target_arch = "z80")]
mod msx;
