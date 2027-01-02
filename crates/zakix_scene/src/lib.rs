//! Che cosa si vede di una partita.
//!
//! [`Scene`] segue la partita passo per passo, e scrive in una [`List`] poche forme a tinta piatta, dal
//! fondo al davanti (ADR 0005). Ogni macchina ha un disegnatore che la percorre. Come il core: solo
//! interi, niente allocazioni, niente `std`.

#![no_std]
#![deny(clippy::float_arithmetic)]

#[cfg(test)]
extern crate std;

mod board;
mod cue;
pub mod font;
mod letters;
mod list;
mod number;
mod palette;
mod scene;
mod surface;
mod tenant;
mod view;
mod words;

pub use board::Board;
pub use cue::Cue;
pub use letters::{Letter, Outline};
pub use list::{CORNERS, Corners, List, SHAPES, Shape, Spot};
pub use palette::{Color, Palette, Rgb};
pub use scene::{Aim, Scene};
pub use view::View;
pub use words::Language;
