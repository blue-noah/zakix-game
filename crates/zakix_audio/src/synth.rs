//! Dal suono ai campioni: note e fruscii, sommati.

use std::f32::consts::TAU;

use zakix_scene::Cue;

/// Una scala pentatonica: qualunque nota sta bene con qualunque altra.
const SCALE: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];
/// La nota più bassa, un do.
const LOWEST: f32 = 261.63;
/// Il picco di un suono: ne restano tre sovrapposti senza distorcere.
const PEAK: f32 = 0.32;
/// In quanto tempo un suono comincia e finisce, in secondi: senza, si sente uno scatto.
const EDGE: f32 = 0.004;

/// Il timbro di un materiale.
struct Timbre {
    /// Le voci di una nota: quante volte la frequenza, e quanto forte.
    partials: [(f32, f32); 3],
    /// Quanto dura una nota, in secondi: in quel tempo scende a un millesimo.
    length: f32,
    /// Quanto fruscio c'è in un taglio, e a quale altezza.
    rustle: (f32, f32),
}

/// Un timbro per mondo, nell'ordine in cui si incontrano.
const TIMBRES: &[Timbre] = &[
    // Carta: una nota corta e molto fruscio.
    Timbre { partials: [(1.0, 1.0), (2.0, 0.25), (3.0, 0.1)], length: 0.35, rustle: (0.5, 5_200.0) },
    // Legno: una marimba, con la quarta armonica.
    Timbre { partials: [(1.0, 1.0), (4.0, 0.45), (9.2, 0.12)], length: 0.55, rustle: (0.3, 1_400.0) },
    // Erba: un flauto, con un po' d'aria.
    #[cfg(feature = "full")]
    Timbre { partials: [(1.0, 1.0), (2.0, 0.5), (1.006, 0.6)], length: 0.7, rustle: (0.25, 3_000.0) },
    // Vuoto: una campana, con voci che non sono armoniche.
    #[cfg(feature = "full")]
    Timbre { partials: [(1.0, 1.0), (2.76, 0.5), (5.4, 0.25)], length: 1.3, rustle: (0.06, 8_000.0) },
];

/// Un suono che si sta componendo.
struct Sheet {
    rate: f32,
    samples: Vec<f32>,
    noise: u32,
}

impl Sheet {
    fn new(rate: f32) -> Self {
        Self { rate, samples: Vec::new(), noise: 0x2027_0102 }
    }

    /// Somma `length` secondi a partire da `start`. `wave` riceve i secondi dall'inizio.
    fn add(&mut self, start: f32, length: f32, mut wave: impl FnMut(&mut u32, f32) -> f32) {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "secondi, pochi e positivi"
        )]
        let samples = |seconds: f32| (seconds * self.rate) as usize;
        let (first, count) = (samples(start), samples(length));
        self.samples.resize(self.samples.len().max(first + count), 0.0);
        let mut time = 0.0;
        for sample in &mut self.samples[first..first + count] {
            *sample += wave(&mut self.noise, time);
            time += 1.0 / self.rate;
        }
    }

    /// Una nota, con il timbro dato, che in `length` secondi si spegne. `bend` è di quanti semitoni scivola.
    fn note(&mut self, timbre: &Timbre, start: f32, semitones: f32, bend: f32) {
        let length = timbre.length;
        let mut turns = 0.0;
        let step = 1.0 / self.rate;
        self.add(start, length, |_, time| {
            turns += pitch(semitones + bend * time / length) * step;
            let voices = timbre.partials.iter().map(|(times, level)| {
                // Le voci alte si spengono prima, come in ogni cosa che si percuote.
                level * (turns * times * TAU).sin() * fade(time * times.sqrt(), length)
            });
            voices.sum()
        });
    }

    /// Un fruscio intorno a una frequenza, che va da `from` a `to`.
    fn rustle(&mut self, length: f32, level: f32, (from, to): (f32, f32)) {
        let (mut low, mut band) = (0.0, 0.0);
        let rate = self.rate;
        self.add(0.0, length, |noise, time| {
            let center = from + (to - from) * time / length;
            let speed = 2.0 * (std::f32::consts::PI * center.min(rate / 6.5) / rate).sin();
            low += speed * band;
            band += speed * (white(noise) - low - 0.7 * band);
            level * band * fade(time, length)
        });
    }

    /// Porta il suono al suo picco, e ne smussa l'inizio e la fine.
    fn finish(mut self, loud: f32) -> Vec<f32> {
        let peak = self.samples.iter().fold(f32::MIN_POSITIVE, |peak, sample| peak.max(sample.abs()));
        let step = 1.0 / (EDGE * self.rate);
        let smooth = |ramp: &mut f32, sample: &mut f32| {
            *sample *= ramp.min(1.0);
            *ramp += step;
        };
        self.samples.iter_mut().for_each(|sample| *sample *= loud * PEAK / peak);
        self.samples.iter_mut().fold(0.0, |mut ramp, sample| {
            smooth(&mut ramp, sample);
            ramp
        });
        self.samples.iter_mut().rev().fold(0.0, |mut ramp, sample| {
            smooth(&mut ramp, sample);
            ramp
        });
        self.samples
    }
}

fn pitch(semitones: f32) -> f32 {
    LOWEST * (semitones / 12.0).exp2()
}

/// Da 1 a un millesimo in `length` secondi.
fn fade(time: f32, length: f32) -> f32 {
    (-6.9 * time / length).exp()
}

/// Un numero a caso fra -1 e 1, sempre lo stesso a ogni suono.
fn white(noise: &mut u32) -> f32 {
    *noise ^= *noise << 13;
    *noise ^= *noise >> 17;
    *noise ^= *noise << 5;
    #[expect(clippy::cast_precision_loss, reason = "è rumore")]
    let value = *noise as f32;
    value / 2_147_483_648.0 - 1.0
}

/// I gradi della scala, da 0 in su.
fn degree(step: u8) -> f32 {
    12.0 * f32::from(step / 5) + SCALE[usize::from(step % 5)]
}

/// I campioni di un suono nel mondo dato, uno per canale, fra -1 e 1, a `rate` campioni al secondo.
#[must_use]
pub fn render(cue: Cue, world: usize, rate: u32) -> Vec<f32> {
    let timbre = &TIMBRES[world % TIMBRES.len()];
    #[expect(clippy::cast_precision_loss, reason = "le frequenze delle schede audio stanno in un f32")]
    let mut sheet = Sheet::new(rate as f32);
    let (level, height) = timbre.rustle;
    let loud = match cue {
        Cue::Launched => {
            sheet.rustle(0.6, 1.0, (height * 0.4, height));
            0.45
        }
        Cue::Refused => {
            sheet.note(&TIMBRES[1], 0.0, -12.0, -2.0);
            0.4
        }
        Cue::Broken => {
            sheet.rustle(0.4, 1.5, (height, 200.0));
            sheet.note(timbre, 0.0, 6.0, -14.0);
            sheet.note(timbre, 0.03, 0.0, -14.0);
            1.0
        }
        Cue::Cut(step) => {
            sheet.rustle(0.12, level, (height, height * 0.5));
            sheet.note(timbre, 0.0, degree(step.min(Cue::HIGHEST)), 0.0);
            0.7
        }
        Cue::Zakun => {
            sheet.rustle(0.2, level, (height * 0.5, height));
            for (start, step) in [(0.0, 5), (0.07, 8), (0.14, 10), (0.14, 12)] {
                sheet.note(timbre, start, degree(step), 0.0);
            }
            1.0
        }
        Cue::NewWorld => {
            for (start, step) in [(0.0, 0), (0.09, 2), (0.18, 3), (0.27, 5), (0.36, 7)] {
                sheet.note(timbre, start, degree(step), 0.0);
            }
            0.9
        }
        Cue::Over => {
            for (start, step) in [(0.0, 7), (0.16, 5), (0.32, 2)] {
                sheet.note(timbre, start, degree(step), 0.0);
            }
            0.9
        }
    };
    sheet.finish(loud)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 24_000;

    fn every() -> impl Iterator<Item = (Cue, usize)> {
        let cues = [Cue::Launched, Cue::Refused, Cue::Broken, Cue::Zakun, Cue::NewWorld, Cue::Over];
        let cues = cues.into_iter().chain((0..=Cue::HIGHEST).map(Cue::Cut));
        cues.flat_map(|cue| (0..TIMBRES.len()).map(move |world| (cue, world)))
    }

    fn peak(samples: &[f32]) -> f32 {
        samples.iter().fold(0.0, |peak, sample| peak.max(sample.abs()))
    }

    /// Quanto è forte una frequenza in un suono (Goertzel).
    fn power(samples: &[f32], hertz: f32) -> f32 {
        let turn = 2.0 * (TAU * hertz / 24_000.0).cos();
        let (mut one, mut two) = (0.0, 0.0);
        for sample in samples {
            (one, two) = (sample + turn * one - two, one);
        }
        one * one + two * two - turn * one * two
    }

    #[test]
    fn given_any_sound_then_it_is_short_audible_and_leaves_room_for_others() {
        for (cue, world) in every() {
            let samples = render(cue, world, RATE);

            assert!((0.1..=PEAK + 0.001).contains(&peak(&samples)), "{cue:?} {world}: {}", peak(&samples));
            assert!(samples.len() < 2 * 24_000, "{cue:?} {world}");
        }
    }

    #[test]
    fn given_any_sound_then_it_starts_and_ends_without_a_click() {
        for (cue, world) in every() {
            let samples = render(cue, world, RATE);

            assert!(samples[0].abs() < 0.01 && samples[samples.len() - 1].abs() < 0.01, "{cue:?} {world}");
        }
    }

    #[test]
    fn given_a_deeper_cut_then_its_note_is_the_next_of_the_scale() {
        for step in 1..=Cue::HIGHEST {
            let samples = render(Cue::Cut(step), 1, RATE);
            let (own, before) = (pitch(degree(step)), pitch(degree(step - 1)));

            assert!(own > before);
            assert!(power(&samples, own) > 2.0 * power(&samples, before), "{step}");
        }
        assert_eq!(render(Cue::Cut(200), 0, RATE), render(Cue::Cut(Cue::HIGHEST), 0, RATE));
    }

    #[test]
    fn given_two_materials_then_the_same_cut_sounds_different_and_always_the_same() {
        for world in 1..TIMBRES.len() {
            assert_ne!(render(Cue::Cut(3), world, RATE), render(Cue::Cut(3), world - 1, RATE));
        }
        assert_eq!(render(Cue::Broken, 0, RATE), render(Cue::Broken, 0, RATE));
        assert_eq!(render(Cue::Cut(3), TIMBRES.len(), RATE), render(Cue::Cut(3), 0, RATE));
    }

    #[test]
    fn given_any_card_then_a_sound_lasts_the_same_time() {
        for (rate, samples) in [(8_000, 2_800), (48_000, 16_800), (96_000, 33_600)] {
            let found = render(Cue::Cut(0), 0, rate).len();

            assert!(found.abs_diff(samples) < 3, "{rate}: {found}");
        }
    }
}
