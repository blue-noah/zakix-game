//! Ciò che il browser e il Mac hanno in comune: quando passa un passo, che cosa fa ogni comando, la pausa,
//! i modi e i record. Chi lo usa porta solo gli eventi del sistema e uno schermo (ADR 0016).

mod clock;
mod player;
mod records;

pub use player::{Button, Day, Player, Setup};
pub use records::{Records, TABLE};
