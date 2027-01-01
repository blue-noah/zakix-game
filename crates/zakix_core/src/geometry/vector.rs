//! Punti, spostamenti e direzioni.

use core::ops::{Add, Sub};

use crate::number::{divide, narrow, root, round14, signed, wide};

/// La coordinata più lontana dal centro: 1 023, in sedicesimi. Con questo limite la differenza fra due
/// coordinate sta in un `i16`, e la somma di due prodotti di differenze in un `i32` (ADR 0003).
pub const LIMIT: i16 = 16_368;

/// Un punto dell'arena, in sedicesimi, mai oltre [`LIMIT`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Point {
    x: i16,
    y: i16,
}

/// Lo spostamento fra due punti, in sedicesimi. È anche la velocità di un passo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Offset {
    /// Verso destra.
    pub x: i16,
    /// Verso l'alto.
    pub y: i16,
}

/// Una direzione lunga 1, con 14 bit dopo la virgola.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dir {
    x: i16,
    y: i16,
}

impl Point {
    /// Il centro dell'arena.
    pub const ORIGIN: Self = Self { x: 0, y: 0 };

    /// Il punto dato, riportato dentro i limiti.
    #[must_use]
    pub fn new(x: i16, y: i16) -> Self {
        Self { x: x.clamp(-LIMIT, LIMIT), y: y.clamp(-LIMIT, LIMIT) }
    }

    /// La coordinata verso destra.
    #[must_use]
    pub const fn x(self) -> i16 {
        self.x
    }

    /// La coordinata verso l'alto.
    #[must_use]
    pub const fn y(self) -> i16 {
        self.y
    }
}

impl Sub for Point {
    type Output = Offset;

    fn sub(self, other: Self) -> Offset {
        Offset { x: self.x - other.x, y: self.y - other.y }
    }
}

impl Add<Offset> for Point {
    type Output = Self;

    fn add(self, offset: Offset) -> Self {
        Self::new(self.x.saturating_add(offset.x), self.y.saturating_add(offset.y))
    }
}

impl Offset {
    /// Il prodotto vettoriale: positivo se `other` sta a sinistra di questo.
    #[must_use]
    pub const fn cross(self, other: Self) -> i32 {
        wide(self.x, other.y) - wide(self.y, other.x)
    }

    /// La lunghezza al quadrato.
    #[must_use]
    pub const fn squared(self) -> u32 {
        wide(self.x, self.x).unsigned_abs() + wide(self.y, self.y).unsigned_abs()
    }
}

impl Dir {
    /// Uno, con 14 bit dopo la virgola.
    pub const ONE: i16 = 16_384;
    /// Verso destra.
    pub const RIGHT: Self = Self { x: Self::ONE, y: 0 };

    /// Una direzione già calcolata, per le tabelle: la lunghezza deve essere 1.
    #[must_use]
    pub(crate) const fn raw(x: i16, y: i16) -> Self {
        Self { x, y }
    }

    /// La direzione di uno spostamento, e la sua lunghezza. Lo spostamento nullo non ha direzione:
    /// vale verso destra.
    #[must_use]
    pub fn toward(offset: Offset) -> (Self, u16) {
        let largest = offset.x.unsigned_abs().max(offset.y.unsigned_abs());
        if largest == 0 {
            return (Self::RIGHT, 0);
        }
        // Si porta il lato più lungo sopra 2^14: così anche uno spostamento corto ha una direzione precisa.
        let shift = largest.leading_zeros().saturating_sub(1);
        let (x, y) = (offset.x << shift, offset.y << shift);
        let length = root(Offset { x, y }.squared());
        let scale =
            |part: i16| signed(divide(u32::from(part.unsigned_abs()) << 14, length), part.is_negative());
        (Self { x: scale(x), y: scale(y) }, length >> shift)
    }

    /// La componente verso destra.
    #[must_use]
    pub const fn x(self) -> i16 {
        self.x
    }

    /// La componente verso l'alto.
    #[must_use]
    pub const fn y(self) -> i16 {
        self.y
    }

    /// Quanto uno spostamento va in questa direzione, in sedicesimi con 14 bit dopo la virgola.
    #[must_use]
    pub const fn along(self, offset: Offset) -> i32 {
        wide(self.x, offset.x) + wide(self.y, offset.y)
    }

    /// Quanto uno spostamento va a sinistra di questa direzione, in sedicesimi con 14 bit dopo la virgola.
    #[must_use]
    pub const fn aside(self, offset: Offset) -> i32 {
        wide(self.x, offset.y) - wide(self.y, offset.x)
    }

    /// Il coseno dell'angolo fra due direzioni, con 14 bit dopo la virgola.
    #[must_use]
    pub fn cosine(self, other: Self) -> i16 {
        round14(self.along(Offset { x: other.x, y: other.y }))
    }

    /// Lo spostamento lungo `length` in questa direzione.
    #[must_use]
    pub fn times(self, length: i16) -> Offset {
        Offset { x: round14(wide(self.x, length)), y: round14(wide(self.y, length)) }
    }

    /// La direzione girata di 90° a sinistra.
    #[must_use]
    pub const fn left(self) -> Self {
        Self { x: -self.y, y: self.x }
    }

    /// La direzione opposta.
    #[must_use]
    pub const fn back(self) -> Self {
        Self { x: -self.x, y: -self.y }
    }

    /// La direzione specchiata rispetto all'asse orizzontale: l'angolo cambia segno.
    #[must_use]
    pub const fn mirrored(self) -> Self {
        Self { x: self.x, y: -self.y }
    }

    /// Questa direzione girata dell'angolo di `turn`.
    #[must_use]
    pub fn turned(self, turn: Self) -> Self {
        Self {
            x: round14(wide(self.x, turn.x) - wide(self.y, turn.y)),
            y: round14(wide(self.x, turn.y) + wide(self.y, turn.x)),
        }
        .normalized()
    }

    /// Questa direzione dopo un rimbalzo su una parete con la normale data.
    #[must_use]
    pub fn bounced(self, normal: Self) -> Self {
        let push = normal.times(self.cosine(normal));
        // Si toglie due volte: il doppio, da solo, in un `i16` potrebbe non starci.
        Self { x: self.x - push.x - push.x, y: self.y - push.y - push.y }.normalized()
    }

    /// Questa direzione spostata un po' verso `other`, di un trentaduesimo.
    #[must_use]
    pub fn nudged(self, other: Self) -> Self {
        Self { x: self.x + other.x / 32, y: self.y + other.y / 32 }.normalized()
    }

    /// Ritoglie l'errore di arrotondamento dalla lunghezza, che è già vicina a 1. Con `|d|² = 1 − e`, la
    /// correzione è `d · e / 2`: due prodotti, niente radici né divisioni.
    fn normalized(self) -> Self {
        let error = (1 << 28) - wide(self.x, self.x) - wide(self.y, self.y);
        let half = narrow((error + (1 << 14)) >> 15);
        Self { x: self.x + round14(wide(self.x, half)), y: self.y + round14(wide(self.y, half)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Random;

    /// Quanto la lunghezza di una direzione dista da 1, in 16 384-esimi.
    fn drift(dir: Dir) -> u16 {
        let length = root((wide(dir.x, dir.x) + wide(dir.y, dir.y)).unsigned_abs());
        length.abs_diff(Dir::ONE.unsigned_abs())
    }

    fn dir(x: i16, y: i16) -> Dir {
        Dir::toward(Offset { x, y }).0
    }

    #[test]
    fn given_coordinates_beyond_the_limit_when_making_a_point_then_they_stop_there() {
        let point = Point::new(i16::MAX, i16::MIN);

        assert_eq!((point.x(), point.y()), (LIMIT, -LIMIT));
        assert_eq!(point + Offset { x: i16::MAX, y: i16::MIN }, point);
    }

    #[test]
    fn given_two_opposite_corners_when_measuring_then_nothing_overflows() {
        let across = Point::new(LIMIT, LIMIT) - Point::new(-LIMIT, -LIMIT);

        assert_eq!(across, Offset { x: 32_736, y: 32_736 });
        assert_eq!(across.squared(), 2_143_291_392);
        assert_eq!(across.cross(Offset { x: -32_736, y: 32_736 }), 2_143_291_392);
    }

    #[test]
    fn given_an_offset_when_taking_its_direction_then_it_is_one_long_and_keeps_the_length() {
        assert_eq!(Dir::toward(Offset { x: 300, y: -400 }), (Dir { x: 9_830, y: -13_107 }, 500));
        let (slanted, _) = Dir::toward(Offset { x: 300, y: -400 });
        assert_eq!((slanted.x(), slanted.y()), (9_830, -13_107));
        assert_eq!(Dir::toward(Offset { x: 0, y: 3 }), (Dir { x: 0, y: 16_384 }, 3));
        assert_eq!(Dir::toward(Offset::default()), (Dir::RIGHT, 0));
    }

    #[test]
    fn given_any_offset_even_a_short_one_when_taking_its_direction_then_its_length_is_one() {
        let mut random = Random::new(3);
        for _ in 0..2_000 {
            let reach = 2 << random.below(14);
            let mut part = || narrow(i32::from(random.below(2 * reach)) - i32::from(reach));
            let offset = Offset { x: part(), y: part() };

            let (found, _) = Dir::toward(offset);

            assert!(drift(found) <= 2, "{offset:?}: {found:?}");
        }
    }

    #[test]
    fn given_a_direction_when_measuring_an_offset_then_it_splits_it_along_and_aside() {
        let up = Dir { x: 0, y: Dir::ONE };
        let offset = Offset { x: 3, y: 5 };

        assert_eq!((up.along(offset), up.aside(offset)), (5 << 14, -3 << 14));
        assert_eq!((Dir::RIGHT.along(offset), Dir::RIGHT.aside(offset)), (3 << 14, 5 << 14));
    }

    #[test]
    fn given_a_direction_when_turning_it_then_left_back_and_mirror_are_where_they_should() {
        let start = Dir { x: 9_830, y: 13_107 };

        assert_eq!(Dir::raw(9_830, 13_107), start);
        assert_eq!(start.left(), Dir { x: -13_107, y: 9_830 });
        assert_eq!(start.back(), Dir { x: -9_830, y: -13_107 });
        assert_eq!(start.mirrored(), Dir { x: 9_830, y: -13_107 });
        assert_eq!(Dir::RIGHT.turned(start), start);
        assert_eq!(start.turned(start.mirrored()), Dir::RIGHT);
        assert_eq!(start.turned(Dir::RIGHT.left()), start.left());
        assert_eq!(start.times(100), Offset { x: 60, y: 80 });
        assert_eq!((start.cosine(start), start.cosine(start.left())), (Dir::ONE - 1, 0));
    }

    #[test]
    fn given_a_wall_when_bouncing_then_only_the_part_against_it_changes_sign() {
        let down = Dir { x: 9_830, y: -13_107 };
        let floor = Dir { x: 0, y: Dir::ONE };

        let up = down.bounced(floor);

        assert!(up.x.abs_diff(9_830) <= 1 && up.y.abs_diff(13_107) <= 1, "{up:?}");
    }

    #[test]
    fn given_a_direction_when_nudging_it_then_it_leans_by_a_thirty_second() {
        let leaning = Dir::RIGHT.nudged(Dir { x: 0, y: -Dir::ONE });

        assert!(leaning.y.abs_diff(-512) <= 1 && leaning.x.abs_diff(16_376) <= 1, "{leaning:?}");
        let straight = dir(0, 5).nudged(Dir::RIGHT);
        assert!(straight.x.abs_diff(512) <= 1, "{straight:?}");
    }

    #[test]
    fn given_ten_thousand_bounces_when_they_follow_one_another_then_the_direction_stays_one_long() {
        let mut random = Random::new(2027);
        let mut heading = dir(5, 3);
        for bounce in 0..10_000 {
            let mut part = || narrow(i32::from(random.below(32_000)) - 16_000);
            let normal = dir(part(), part());

            heading = heading.bounced(normal);

            assert!(drift(heading) <= 3, "rimbalzo {bounce}: {heading:?}");
        }
    }
}
