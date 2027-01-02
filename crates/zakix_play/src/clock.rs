//! Il tempo: da quadri di durata qualunque a passi di un sessantesimo di secondo.

/// Un passo, in microsecondi, moltiplicato per 60: così è un numero intero.
const STEP: u32 = 1_000_000;
/// Un quadro più lungo, per esempio dopo una pausa del sistema, non si recupera.
const LONGEST: u32 = 100_000;
/// Un quadro che dura quasi un passo ne vale uno: su uno schermo a 60 Hz ogni quadro ne mostra uno, senza
/// scatti.
const STEPLIKE: std::ops::RangeInclusive<u32> = 15_600..=17_700;

/// Il tempo avanzato dall'ultimo passo.
#[derive(Debug, Clone, Copy, Default)]
pub struct Clock {
    rest: u32,
}

impl Clock {
    /// Passano tanti microsecondi: quanti passi sono.
    pub fn pass(&mut self, micros: u32) -> u32 {
        let time = if STEPLIKE.contains(&micros) { STEP } else { micros.min(LONGEST) * 60 };
        self.rest += time;
        let steps = self.rest / STEP;
        self.rest %= STEP;
        steps
    }

    /// A che punto si è fra un passo e il prossimo, con 14 bit dopo la virgola.
    pub fn moment(self) -> i16 {
        i16::try_from((self.rest / 1_000) * 16_384 / 1_000).unwrap_or(16_384)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_second_when_it_passes_in_any_way_then_it_is_sixty_steps() {
        for (frames, micros) in [(60, 16_667), (120, 8_333), (30, 33_333), (144, 6_944)] {
            let mut clock = Clock::default();
            let steps: u32 = (0..frames).map(|_| clock.pass(micros)).sum();

            assert!((59..=60).contains(&steps), "{frames}: {steps}");
        }
    }

    #[test]
    fn given_an_unsteady_screen_at_sixty_then_every_picture_is_one_step() {
        let mut clock = Clock::default();

        assert!([16_000, 17_300, 16_667, 15_800].into_iter().all(|micros| clock.pass(micros) == 1));
    }

    #[test]
    fn given_a_long_stop_then_it_is_not_made_up_for() {
        assert_eq!(Clock::default().pass(5_000_000), 6);
    }

    #[test]
    fn given_half_a_step_then_the_moment_is_half_way() {
        let mut clock = Clock::default();
        assert_eq!((clock.pass(8_334), clock.moment()), (0, 8_192));
    }
}
