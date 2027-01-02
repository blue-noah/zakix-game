//! Chi somma i suoni che stanno suonando, per le schede audio che chiedono solo campioni.

use std::sync::Arc;

/// Quanti suoni insieme: di più non si distinguono.
const VOICES: usize = 8;

/// I suoni in corso. Non alloca e non libera memoria: gira nel filo dell'audio.
#[derive(Debug, Default)]
pub struct Mixer {
    voices: [Option<(Arc<[f32]>, usize)>; VOICES],
    /// Quale posto si usa dopo: se sono tutti presi, è quello del suono più vecchio.
    next: usize,
}

impl Mixer {
    /// Comincia un suono. Chi lo chiama ne tiene una copia, perché non si liberi qui.
    pub fn play(&mut self, sound: Arc<[f32]>) {
        self.voices[self.next] = Some((sound, 0));
        self.next = (self.next + 1) % VOICES;
    }

    /// Zittisce tutto.
    pub fn hush(&mut self) {
        self.voices = Default::default();
    }

    /// Scrive i prossimi campioni, uguali su tutti i canali.
    pub fn fill(&mut self, out: &mut [f32], channels: usize) {
        for frame in out.chunks_mut(channels.max(1)) {
            let mut sum = 0.0;
            for (sound, at) in self.voices.iter_mut().flatten() {
                sum += sound.get(*at).copied().unwrap_or_default();
                *at += 1;
            }
            frame.fill(sum.clamp(-1.0, 1.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(mixer: &mut Mixer, frames: usize) -> Vec<f32> {
        let mut out = vec![9.0; frames * 2];
        mixer.fill(&mut out, 2);
        assert!(out.chunks(2).all(|frame| frame[0].to_bits() == frame[1].to_bits()));
        out.into_iter().step_by(2).collect()
    }

    #[test]
    fn given_nothing_to_play_then_there_is_silence() {
        assert_eq!(heard(&mut Mixer::default(), 3), [0.0; 3]);
    }

    #[test]
    fn given_two_sounds_then_they_add_up_and_each_ends_on_its_own() {
        let mut mixer = Mixer::default();
        mixer.play([0.25, 0.25, 0.25].into());
        assert_eq!(heard(&mut mixer, 1), [0.25]);
        mixer.play([0.5, 0.75, 0.5].into());

        assert_eq!(heard(&mut mixer, 4), [0.75, 1.0, 0.5, 0.0]);
    }

    #[test]
    fn given_too_many_sounds_then_the_oldest_gives_way_and_the_sum_never_overflows() {
        let mut mixer = Mixer::default();
        mixer.play([1.0; 2].into());
        for _ in 0..VOICES {
            mixer.play([0.0625; 2].into());
        }
        assert_eq!(heard(&mut mixer, 1), [0.5]);
        for _ in 0..3 {
            mixer.play([1.0; 2].into());
        }
        assert_eq!(heard(&mut mixer, 1), [1.0]);
    }

    #[test]
    fn given_some_sounds_when_hushed_then_there_is_silence() {
        let mut mixer = Mixer::default();
        mixer.play([1.0; 4].into());
        mixer.hush();

        assert_eq!(heard(&mut mixer, 2), [0.0; 2]);
    }
}
