//! Il caso: sempre lo stesso, a partire dallo stesso seme.

/// Xorshift a 32 bit, tre scorrimenti e nessuna moltiplicazione: costa poco anche allo Z80.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Random(u32);

impl Random {
    /// Un generatore dal seme dato. Il seme si rimescola, perché due giorni di fila non comincino quasi
    /// uguali; da zero il generatore non uscirebbe mai, e al suo posto si usa un altro numero.
    #[must_use]
    pub const fn new(seed: u32) -> Self {
        let mixed = seed.wrapping_mul(0x9E37_79B1);
        Self(if mixed == 0 { 0x9E37_79B9 } else { mixed })
    }

    /// Il prossimo numero a 32 bit.
    pub fn draw(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    /// Un numero fra zero e `limit`, escluso. Usa i 16 bit alti, i più mescolati; niente divisioni.
    pub fn below(&mut self, limit: u16) -> u16 {
        let [.., low, high] = self.draw().to_le_bytes();
        let scaled = u32::from(u16::from_le_bytes([low, high])) * u32::from(limit);
        let [.., low, high] = scaled.to_le_bytes();
        u16::from_le_bytes([low, high])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_seed_when_drawing_then_the_sequence_is_marsaglias() {
        let mut random = Random(1);

        assert_eq!([random.draw(), random.draw(), random.draw()], [270_369, 67_634_689, 2_647_435_461]);
    }

    #[test]
    fn given_the_zero_seed_when_drawing_then_the_generator_does_not_get_stuck() {
        let mut random = Random::new(0);

        assert_ne!(random.draw(), random.draw());
    }

    #[test]
    fn given_two_days_in_a_row_when_drawing_then_they_do_not_look_alike() {
        let first = |seed| Random::new(seed).below(1_000);

        assert_eq!([first(20_270_101), first(20_270_102), first(20_270_103)], [694, 774, 426]);
    }

    #[test]
    fn given_a_limit_when_drawing_below_it_then_every_value_comes_out_and_none_beyond() {
        let mut random = Random::new(7);
        let mut seen = [0_u16; 6];
        for _ in 0..600 {
            seen[usize::from(random.below(6))] += 1;
        }

        assert!(seen.iter().all(|times| (70..130).contains(times)), "{seen:?}");
    }
}
