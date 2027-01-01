//! La lama in corsa.

use super::world::BladePace;
use crate::geometry::{Dir, Point, Split};
use crate::number::{low, wide};

/// Una lama che attraversa l'arena.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Blade {
    pub(super) split: Split,
    dir: Dir,
    /// Fino alla diagonale dell'arena, che in un `i16` non sta.
    length: u16,
    speed: u16,
    run: u16,
    /// La distanza più piccola dall'inquilino finora, al quadrato.
    pub(super) nearest: u32,
}

/// Com'è andato un passo della lama.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Progress {
    Running,
    Broken,
    Done,
}

impl Blade {
    /// Una lama pronta a partire, con la velocità che avrebbe senza venature.
    pub(super) fn new(split: Split, dir: Dir, speed: u16, pace: BladePace, grain: Dir) -> Self {
        let along = (u32::from(pace.along) * u32::from(dir.cosine(grain).unsigned_abs())) >> 14;
        let pace = u32::from(pace.across) + along;
        Self {
            split,
            dir,
            length: length(&split, dir),
            speed: low((u32::from(speed) * pace) >> 8).max(1),
            run: 0,
            nearest: u32::MAX,
        }
    }

    /// Avanza di un passo, e guarda se ha toccato l'inquilino.
    pub(super) fn advance(&mut self, tenant: Point, radius: i16) -> Progress {
        self.run = self.run.saturating_add(self.speed).min(self.length);
        let along = self.dir.along(tenant - self.split.entry).clamp(0, i32::from(self.run) << 14);
        let closest = self.point_at(low((along >> 14).cast_unsigned()));
        self.nearest = self.nearest.min((tenant - closest).squared());
        if self.nearest < wide(radius, radius).unsigned_abs() {
            Progress::Broken
        } else if self.run == self.length {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    /// Da dove è partita.
    #[must_use]
    pub const fn from(&self) -> Point {
        self.split.entry
    }

    /// Dove arriverà.
    #[must_use]
    pub const fn to(&self) -> Point {
        self.split.exit
    }

    /// Dov'è la punta.
    #[must_use]
    pub fn tip(&self) -> Point {
        self.point_at(self.run)
    }

    /// Il punto a una certa distanza dalla partenza. Ci si arriva in due metà, che stanno in 16 bit.
    fn point_at(&self, distance: u16) -> Point {
        let half = self.dir.times((distance / 2).cast_signed());
        self.split.entry + half + half
    }

    /// Dove va.
    #[must_use]
    pub const fn dir(&self) -> Dir {
        self.dir
    }
}

/// Quanto è lungo un taglio, in sedicesimi.
pub(super) fn length(split: &Split, dir: Dir) -> u16 {
    low((dir.along(split.exit - split.entry) >> 14).cast_unsigned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{Offset, Polygon};

    const STEADY: BladePace = BladePace { across: 256, along: 0 };

    fn upward() -> Dir {
        Dir::RIGHT.left()
    }

    /// Un taglio verticale al centro di un quadrato: dal basso all'alto, lungo 32 704.
    fn blade(speed: u16) -> Blade {
        let (diagonal, _) = Dir::toward(Offset { x: 1, y: 1 });
        let split = Polygon::regular(4, diagonal, upward()).split(Point::ORIGIN, upward()).unwrap();
        Blade::new(split, upward(), speed, STEADY, Dir::RIGHT)
    }

    fn pace(pace: BladePace, grain: Dir) -> u16 {
        Blade::new(blade(1).split, upward(), 1_000, pace, grain).speed
    }

    #[test]
    fn given_a_blade_when_it_runs_then_it_goes_from_edge_to_edge() {
        let mut blade = blade(10_000);
        let far = Point::new(15_000, 0);
        assert_eq!((blade.tip(), blade.from().x(), blade.dir()), (blade.from(), 0, upward()));

        let walked = [(); 4].map(|()| blade.advance(far, 1_000));

        assert_eq!(walked, [Progress::Running, Progress::Running, Progress::Running, Progress::Done]);
        assert!((blade.tip() - blade.to()).squared() <= 8);
    }

    #[test]
    fn given_the_longest_diagonal_when_the_blade_runs_then_it_reaches_the_far_corner() {
        let (diagonal, _) = Dir::toward(Offset { x: 1, y: 1 });
        let split = Polygon::regular(4, diagonal, upward()).split(Point::ORIGIN, diagonal).unwrap();
        let mut blade = Blade::new(split, diagonal, 20_000, STEADY, Dir::RIGHT);

        let walked = [(); 3].map(|()| blade.advance(Point::new(-9_000, 9_000), 1_000));

        assert_eq!(walked[1..], [Progress::Running, Progress::Done]);
        assert!((blade.tip() - blade.to()).squared() <= 32, "{:?}", blade.tip());
    }

    #[test]
    fn given_a_tenant_when_the_blade_passes_then_the_nearest_distance_is_from_the_blade_done_so_far() {
        let mut blade = blade(8_000);
        // Di lato, oltre la punta: finché la lama non arriva, conta la punta.
        let tenant = Point::new(3_000, -4_352);

        blade.advance(tenant, 1_000);
        assert!(blade.nearest.abs_diff(3_000 * 3_000 + 4_000 * 4_000) < 20_000, "{}", blade.nearest);
        blade.advance(tenant, 1_000);
        assert!(blade.nearest.abs_diff(3_000 * 3_000) < 10, "{}", blade.nearest);
        blade.advance(Point::new(9_000, 0), 1_000);
        assert!(blade.nearest.abs_diff(3_000 * 3_000) < 10, "{}", blade.nearest);
    }

    #[test]
    fn given_a_tenant_closer_than_its_radius_then_the_blade_breaks_even_before_the_end() {
        assert_eq!(blade(8_000).advance(Point::new(1_000, -12_000), 1_001), Progress::Broken);
        assert_eq!(blade(8_000).advance(Point::new(1_000, -12_000), 1_000), Progress::Running);
        assert_eq!(blade(40_000).advance(Point::new(999, 0), 1_000), Progress::Broken);
    }

    #[test]
    fn given_a_grain_when_the_blade_starts_then_it_is_fast_along_it_and_slow_across() {
        let grained = BladePace { across: 128, along: 307 };

        assert_eq!(pace(grained, Dir::RIGHT), 500);
        assert_eq!(pace(grained, upward()), 1_699);
        assert_eq!(pace(grained, upward().back()), 1_699);
        assert_eq!(pace(STEADY, upward()), 1_000);
        assert_eq!(pace(BladePace { across: 0, along: 0 }, upward()), 1);
    }
}
