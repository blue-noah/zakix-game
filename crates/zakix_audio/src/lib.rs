//! I suoni del gioco: ognuno si calcola una volta, intero, e poi si suona quante volte serve (ADR 0010).
//! Nessun file e nessuna dipendenza. Chi li suona sta nei programmi: qui non c'è una scheda audio.

mod mixer;
mod shelf;
mod synth;

pub use mixer::Mixer;
pub use shelf::Shelf;
pub use synth::render;
pub use zakix_scene::Cue;
