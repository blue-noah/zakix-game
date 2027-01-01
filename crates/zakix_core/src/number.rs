//! I conti fra interi che servono alla geometria e alle regole: radice, logaritmo, potenza, rapporto.
//!
//! Nessun `i64`: sul 68020 e sullo Z80 costerebbe troppo (ADR 0003).

/// Il prodotto di due numeri a 16 bit, che in 32 bit ci sta sempre.
#[must_use]
pub(crate) const fn wide(a: i16, b: i16) -> i32 {
    a as i32 * b as i32
}

/// La radice quadrata, arrotondata per difetto. Bit per bit, senza moltiplicazioni né divisioni.
///
/// I primi otto bit del risultato vengono dai 16 alti del numero, e fin lì bastano conti a 16 bit: sullo
/// Z80 costano meno della metà.
#[must_use]
pub(crate) fn root(value: u32) -> u16 {
    let (mut ahead, mut behind) = halves(value);
    let (mut rest, mut found) = (0_u16, 0_u16);
    for _ in 0..8 {
        rest = (rest << 2) + (ahead >> 14);
        ahead <<= 2;
        found <<= 1;
        let tried = (found << 1) + 1;
        if rest >= tried {
            rest -= tried;
            found |= 1;
        }
    }
    let mut rest = u32::from(rest);
    for _ in 0..8 {
        rest = (rest << 2) + u32::from(behind >> 14);
        behind <<= 2;
        found <<= 1;
        let tried = (u32::from(found) << 1) + 1;
        if rest >= tried {
            rest -= tried;
            found |= 1;
        }
    }
    found
}

/// `value / divisor`, quando il quoziente sta in 16 bit: un bit alla volta, con il resto in 16 bit.
#[must_use]
pub(crate) fn divide(value: u32, divisor: u16) -> u16 {
    let (mut rest, mut bits) = halves(value);
    for _ in 0..16 {
        let (doubled, carry) = rest.overflowing_add(rest);
        rest = doubled + (bits >> 15);
        bits <<= 1;
        if carry || rest >= divisor {
            rest = rest.wrapping_sub(divisor);
            bits |= 1;
        }
    }
    bits
}

/// I 16 bit alti e i 16 bassi.
const fn halves(value: u32) -> (u16, u16) {
    let [lowest, lower, higher, highest] = value.to_le_bytes();
    (u16::from_le_bytes([higher, highest]), u16::from_le_bytes([lowest, lower]))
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
    let (mut part, mut whole) = (part, whole);
    // Otto posti in un colpo sono solo byte che cambiano posto.
    if whole >= 1 << 23 {
        (part, whole) = (part >> 8, whole >> 8);
    }
    while whole > 0x7FFF {
        (part, whole) = (part >> 1, whole >> 1);
    }
    (low(part.cast_unsigned()).cast_signed(), low(whole.cast_unsigned()).cast_signed())
}

/// `length · part / whole`, arrotondato al più vicino, con `whole` maggiore di zero.
#[must_use]
pub(crate) fn share(length: i16, part: i16, whole: i16) -> i16 {
    let product = wide(length, part);
    let whole = whole.unsigned_abs();
    signed(divide(product.unsigned_abs() + u32::from(whole / 2), whole), product.is_negative())
}

/// Un numero con il segno a parte. Il valore sta in 15 bit.
#[must_use]
pub(crate) const fn signed(value: u16, negative: bool) -> i16 {
    let value = value.cast_signed();
    if negative { -value } else { value }
}

/// Un prodotto con 14 bit dopo la virgola, arrotondato all'intero più vicino. Il risultato sta in 16 bit,
/// perché uno dei due fattori è al più 1.
#[must_use]
pub(crate) fn round14(value: i32) -> i16 {
    // Due raddoppi e si prendono i 16 bit alti: uno scorrimento di 14 allo Z80 costa sette volte tanto.
    let [.., low, high] = ((value + (1 << 13)) << 2).to_le_bytes();
    i16::from_le_bytes([low, high])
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

/// `value · 2^(exponent / 256)`, fermato a 65 535. L'esponente non è mai negativo.
#[must_use]
pub(crate) fn grow(value: u16, exponent: u16) -> u16 {
    let [fraction, whole] = exponent.to_le_bytes();
    let scaled = (u32::from(value) * u32::from(EXP2[usize::from(fraction)])) >> 15;
    low((scaled << whole.min(14)).min(0xFFFF))
}

/// Una parte di una lunghezza, data in 65 536-esimi.
#[must_use]
pub(crate) fn fraction(length: u16, part: u16) -> u16 {
    let [.., low, high] = (u32::from(length) * u32::from(part)).to_le_bytes();
    u16::from_le_bytes([low, high])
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

/// 32 768 · 2^(i / 256).
#[rustfmt::skip]
static EXP2: [u16; 256] = [
    32_768, 32_857, 32_946, 33_035, 33_125, 33_215, 33_305, 33_395, 33_486, 33_576, 33_667, 33_759,
    33_850, 33_942, 34_034, 34_126, 34_219, 34_312, 34_405, 34_498, 34_591, 34_685, 34_779, 34_874,
    34_968, 35_063, 35_158, 35_253, 35_349, 35_445, 35_541, 35_637, 35_734, 35_831, 35_928, 36_025,
    36_123, 36_221, 36_319, 36_417, 36_516, 36_615, 36_715, 36_814, 36_914, 37_014, 37_114, 37_215,
    37_316, 37_417, 37_518, 37_620, 37_722, 37_824, 37_927, 38_030, 38_133, 38_236, 38_340, 38_444,
    38_548, 38_653, 38_757, 38_863, 38_968, 39_074, 39_180, 39_286, 39_392, 39_499, 39_606, 39_714,
    39_821, 39_929, 40_037, 40_146, 40_255, 40_364, 40_473, 40_583, 40_693, 40_804, 40_914, 41_025,
    41_136, 41_248, 41_360, 41_472, 41_584, 41_697, 41_810, 41_923, 42_037, 42_151, 42_265, 42_380,
    42_495, 42_610, 42_726, 42_841, 42_958, 43_074, 43_191, 43_308, 43_425, 43_543, 43_661, 43_780,
    43_898, 44_017, 44_137, 44_256, 44_376, 44_497, 44_617, 44_738, 44_859, 44_981, 45_103, 45_225,
    45_348, 45_471, 45_594, 45_718, 45_842, 45_966, 46_091, 46_216, 46_341, 46_467, 46_593, 46_719,
    46_846, 46_973, 47_100, 47_228, 47_356, 47_484, 47_613, 47_742, 47_871, 48_001, 48_131, 48_262,
    48_393, 48_524, 48_655, 48_787, 48_920, 49_052, 49_185, 49_319, 49_452, 49_586, 49_721, 49_856,
    49_991, 50_126, 50_262, 50_399, 50_535, 50_672, 50_810, 50_947, 51_085, 51_224, 51_363, 51_502,
    51_642, 51_782, 51_922, 52_063, 52_204, 52_346, 52_488, 52_630, 52_773, 52_916, 53_059, 53_203,
    53_347, 53_492, 53_637, 53_782, 53_928, 54_074, 54_221, 54_368, 54_515, 54_663, 54_811, 54_960,
    55_109, 55_258, 55_408, 55_558, 55_709, 55_860, 56_012, 56_163, 56_316, 56_468, 56_622, 56_775,
    56_929, 57_083, 57_238, 57_393, 57_549, 57_705, 57_861, 58_018, 58_176, 58_333, 58_491, 58_650,
    58_809, 58_968, 59_128, 59_289, 59_449, 59_611, 59_772, 59_934, 60_097, 60_260, 60_423, 60_587,
    60_751, 60_916, 61_081, 61_247, 61_413, 61_579, 61_746, 61_914, 62_081, 62_250, 62_419, 62_588,
    62_757, 62_928, 63_098, 63_269, 63_441, 63_613, 63_785, 63_958, 64_132, 64_306, 64_480, 64_655,
    64_830, 65_006, 65_182, 65_359,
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
    fn given_a_quotient_that_fits_when_dividing_then_it_is_the_exact_one() {
        let mut random = crate::Random::new(9);
        for _ in 0..50_000 {
            let divisor = random.below(0xFFFF) + 1;
            let value = random.draw() % (u32::from(divisor) << 16);
            assert_eq!(u32::from(divide(value, divisor)), value / u32::from(divisor), "{value} / {divisor}");
        }
        assert_eq!(divide(0xFFFE_FFFF, 0xFFFF), 0xFFFF);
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

    #[test]
    fn given_an_exponent_when_growing_a_value_then_it_follows_the_power_of_two() {
        for exponent in 0..1_024_u16 {
            let exact = 1_000.0 * (f64::from(exponent) / 256.0).exp2();
            let error = (f64::from(grow(1_000, exponent)) - exact).abs();
            assert!(error <= 17.0, "2^({exponent}/256): errore {error}");
        }
    }

    #[test]
    fn given_a_growth_beyond_16_bits_when_growing_then_it_stops_at_the_limit() {
        assert_eq!(grow(65_535, 255), 65_535);
        assert_eq!(grow(1, 0xFFFF), 0x4000);
        assert_eq!(grow(0, 0xFFFF), 0);
    }

    #[test]
    fn given_a_length_when_taking_a_fraction_then_it_is_in_65536ths() {
        assert_eq!(
            [fraction(32_704, 0x8000), fraction(1_000, 6_554), fraction(65_535, 65_535)],
            [16_352, 100, 65_534]
        );
    }
}
