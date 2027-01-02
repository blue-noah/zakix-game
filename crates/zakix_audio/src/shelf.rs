//! I suoni già calcolati.

use std::collections::HashMap;
use std::sync::Arc;

use zakix_scene::Cue;

use crate::synth::render;

/// Ogni suono si calcola la prima volta che serve, e resta qui: così il filo dell'audio non ne libera mai
/// uno.
#[derive(Debug)]
pub struct Shelf {
    rate: u32,
    known: HashMap<(Cue, usize), Arc<[f32]>>,
}

impl Shelf {
    /// Per una scheda da `rate` campioni al secondo.
    #[must_use]
    pub fn new(rate: u32) -> Self {
        Self { rate, known: HashMap::new() }
    }

    /// Un suono nel mondo dato.
    pub fn take(&mut self, cue: Cue, world: usize) -> Arc<[f32]> {
        let rate = self.rate;
        Arc::clone(self.known.entry((cue, world)).or_insert_with(|| render(cue, world, rate).into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_sound_taken_twice_then_it_was_computed_once() {
        let mut shelf = Shelf::new(24_000);
        let first = shelf.take(Cue::Zakun, 1);

        assert!(Arc::ptr_eq(&first, &shelf.take(Cue::Zakun, 1)));
        assert_eq!(*first, *render(Cue::Zakun, 1, 24_000));
        assert_ne!(first, shelf.take(Cue::Zakun, 0));
    }
}
