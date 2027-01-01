//! I conti fra interi che servono alla geometria e alle regole: radice, logaritmo, potenza, rapporto.
//!
//! Nessun `i64`: sul 68020 e sullo Z80 costerebbe troppo (ADR 0003).

/// Il prodotto di due numeri a 16 bit, che in 32 bit ci sta sempre.
#[must_use]
pub(crate) const fn wide(a: i16, b: i16) -> i32 {
    a as i32 * b as i32
}

/// La radice quadrata, arrotondata per difetto. Bit per bit, senza moltiplicazioni né divisioni.
#[must_use]
pub(crate) fn root(value: u32) -> u16 {
    let mut rest = value;
    let mut found = 0_u32;
    for step in (0..16).rev() {
        let bit = 1_u32 << (2 * step);
        let tried = found + bit;
        found >>= 1;
        if rest >= tried {
            rest -= tried;
            found += bit;
        }
    }
    low(found)
}

/// I 16 bit bassi.
#[must_use]
pub(crate) const fn low(value: u32) -> u16 {
    let [low, high, ..] = value.to_le_bytes();
    u16::from_le_bytes([low, high])
}

/// Un numero con segno in 16 bit, fermato ai limiti se non ci sta.
#[must_use]
pub(crate) fn narrow(value: i32) -> i16 {
    low(value.clamp(-0x8000, 0x7FFF).cast_unsigned()).cast_signed()
}

/// `part` e `whole` ridotti insieme finché `whole` non sta in 15 bit: di loro conta solo il rapporto.
/// Chiede `0 <= part <= whole`.
#[must_use]
pub(crate) fn reduce(part: i32, whole: i32) -> (i16, i16) {
    let shift = 17_u32.saturating_sub(whole.leading_zeros());
    (narrow(part >> shift), narrow(whole >> shift))
}

/// `length · part / whole`, arrotondato al più vicino, con `whole` maggiore di zero.
#[must_use]
pub(crate) fn share(length: i16, part: i16, whole: i16) -> i16 {
    let product = wide(length, part);
    let half = i32::from(whole / 2) * product.signum();
    narrow((product + half) / i32::from(whole))
}

/// Un prodotto con 14 bit dopo la virgola, arrotondato all'intero più vicino.
#[must_use]
pub(crate) fn round14(value: i32) -> i16 {
    narrow((value + (1 << 13)) >> 14)
}

/// Il logaritmo in base 2, in 256-esimi. Di zero dà zero.
#[must_use]
pub(crate) fn log2(value: u16) -> i16 {
    let zeros = value.leading_zeros();
    if zeros == 16 {
        return 0;
    }
    let [fraction, _] = ((value << zeros) >> 7).to_le_bytes();
    let [whole, ..] = (15 - zeros).to_le_bytes();
    i16::from_le_bytes([LOG2[usize::from(fraction)], whole])
}

/// 256 · log₂(1 + (i + ½) / 256).
#[rustfmt::skip]
static LOG2: [u8; 256] = [
    1, 2, 4, 5, 6, 8, 9, 11, 12, 13, 15, 16, 18, 19, 20, 22, 23, 24, 26, 27,
    28, 30, 31, 32, 34, 35, 36, 38, 39, 40, 42, 43, 44, 45, 47, 48, 49, 50, 52, 53,
    54, 55, 57, 58, 59, 60, 62, 63, 64, 65, 66, 68, 69, 70, 71, 72, 74, 75, 76, 77,
    78, 80, 81, 82, 83, 84, 85, 86, 88, 89, 90, 91, 92, 93, 94, 95, 97, 98, 99, 100,
    101, 102, 103, 104, 105, 106, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121,
    122, 123, 124, 125, 126, 127, 128, 129, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 140, 141,
    142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161,
    162, 163, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 173, 174, 175, 176, 177, 178, 179,
    180, 181, 182, 182, 183, 184, 185, 186, 187, 188, 189, 189, 190, 191, 192, 193, 194, 195, 195, 196,
    197, 198, 199, 200, 200, 201, 202, 203, 204, 205, 205, 206, 207, 208, 209, 210, 210, 211, 212, 213,
    214, 214, 215, 216, 217, 218, 218, 219, 220, 221, 222, 222, 223, 224, 225, 226, 226, 227, 228, 229,
    229, 230, 231, 232, 233, 233, 234, 235, 236, 236, 237, 238, 239, 239, 240, 241, 242, 242, 243, 244,
    245, 245, 246, 247, 248, 248, 249, 250, 251, 251, 252, 253, 253, 254, 255, 255,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_number_when_taking_its_root_then_it_is_the_largest_that_fits() {
        for value in (0..70_000).chain((0..60_000).map(|step| u32::MAX - step * 71_000)) {
            assert_eq!(u32::from(root(value)), value.isqrt(), "radice di {value}");
        }
    }

    #[test]
    fn given_a_value_beyond_16_bits_when_narrowing_it_then_it_stops_at_the_limit() {
        assert_eq!([narrow(-40_000), narrow(-5), narrow(7), narrow(40_000)], [-32_768, -5, 7, 32_767]);
    }

    #[test]
    fn given_a_part_of_a_whole_when_reducing_them_then_the_whole_fits_15_bits_and_the_ratio_stays() {
        assert_eq!(reduce(5, 32_767), (5, 32_767));
        assert_eq!(reduce(16_384, 32_768), (8_192, 16_384));
        assert_eq!(reduce(0x1000_0000, 0x4000_0000), (4_096, 16_384));
    }

    #[test]
    fn given_a_length_when_taking_a_share_then_it_rounds_to_the_nearest_on_both_sides_of_zero() {
        assert_eq!([share(100, 1, 3), share(100, 2, 3), share(-100, 2, 3)], [33, 67, -67]);
        assert_eq!([share(1, 1, 2), share(-1, 1, 2), share(0, 1, 2)], [1, -1, 0]);
    }

    #[test]
    fn given_a_product_with_14_fraction_bits_when_rounding_then_it_goes_to_the_nearest() {
        assert_eq!([round14(8_191), round14(8_192), round14(-8_193), round14(3 << 14)], [0, 1, -1, 3]);
    }

    #[test]
    fn given_any_16_bit_number_when_taking_its_logarithm_then_it_is_right_within_a_256th_and_a_half() {
        assert_eq!(log2(0), 0);
        for value in 1..=u16::MAX {
            let exact = f64::from(value).log2() * 256.0;
            let error = (f64::from(log2(value)) - exact).abs();
            assert!(error < 1.5, "log2 di {value}: errore {error}");
        }
    }
}
