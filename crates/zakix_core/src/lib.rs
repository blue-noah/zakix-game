//! Le regole di Zakix.
//!
//! Lo stesso codice gira su macOS, nel browser, sul 68020 e sullo Z80, e dà gli stessi bit: solo
//! interi, niente allocazioni, niente `std`, niente dipendenze (ADR 0002).

#![no_std]
#![deny(clippy::float_arithmetic)]

#[cfg(test)]
extern crate std;

mod fingerprint;
pub mod geometry;
mod number;
mod random;

pub use fingerprint::Fingerprint;
pub use random::Random;
