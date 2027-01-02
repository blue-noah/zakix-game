//! Zakix sul Mac. Qui sta ciò che si prova senza finestra: i triangoli per la GPU, le misure, i tasti e i
//! salvataggi. La finestra e la scheda audio sono in `main.rs`,
//! la GPU in `gpu.rs`: i due file fuori dalla copertura (docs/architettura.md, punto 5).

#[cfg(target_os = "macos")]
pub mod gpu;
#[cfg(target_os = "macos")]
pub mod keys;
pub mod mesh;
pub mod place;
