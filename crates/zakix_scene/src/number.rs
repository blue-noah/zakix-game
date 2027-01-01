//! I pochi conti della scena. Le coordinate dello schermo sono sedicesimi di punto in un `i16`.

/// Uno, con 14 bit dopo la virgola.
pub const ONE: i16 = 16_384;

/// Il numero riportato in 16 bit.
pub fn narrow(value: i32) -> i16 {
    i16::try_from(value.clamp(i32::from(i16::MIN), i32::from(i16::MAX))).unwrap_or_default()
}

/// Una parte, con 14 bit dopo la virgola, di una lunghezza.
pub fn part(length: i16, part: i16) -> i16 {
    narrow((i32::from(length) * i32::from(part) + (1 << 13)) >> 14)
}

/// A che punto si è fra `from` e `to`, con 14 bit dopo la virgola.
pub fn blend(from: i16, to: i16, at: i16) -> i16 {
    narrow(i32::from(from) + (((i32::from(to) - i32::from(from)) * i32::from(at)) >> 14))
}

/// Quanto fa `part` di `whole`, con 14 bit dopo la virgola: 1 se lo supera.
pub fn ratio(part: u16, whole: u16) -> i16 {
    narrow((i32::from(part.min(whole)) << 14) / i32::from(whole.max(1)))
}

/// Parte in fretta e si ferma piano: 1 − (1 − t)³.
pub fn settle(at: i16) -> i16 {
    let left = ONE - at;
    ONE - part(part(left, left), left)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_part_when_taking_it_then_it_is_rounded_and_never_overflows() {
        assert_eq!((part(100, ONE), part(101, ONE / 2), part(-100, ONE / 4)), (100, 51, -25));
        assert_eq!((part(i16::MAX, i16::MAX), part(i16::MIN, i16::MAX)), (i16::MAX, i16::MIN));
    }

    #[test]
    fn given_two_ends_when_blending_then_it_goes_from_one_to_the_other() {
        assert_eq!([0, ONE / 2, ONE].map(|at| blend(-100, 300, at)), [-100, 100, 300]);
        assert_eq!(blend(i16::MIN, i16::MAX, ONE), i16::MAX);
    }

    #[test]
    fn given_a_whole_when_asking_the_ratio_then_it_stops_at_one() {
        assert_eq!([0, 5, 10, 20].map(|part| ratio(part, 10)), [0, ONE / 2, ONE, ONE]);
        assert_eq!(ratio(3, 0), 0);
    }

    #[test]
    fn given_something_settling_then_it_starts_fast_and_ends_in_place() {
        assert_eq!((settle(0), settle(ONE)), (0, ONE));
        assert_eq!(settle(ONE / 2), ONE - ONE / 8);
    }
}
