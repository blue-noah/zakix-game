//! L'inquilino: dove sta, dove va, e quanto manca a ogni parete.

use crate::geometry::{Dir, MAX_SIDES, Offset, Point, Polygon, Walls};
use crate::number::{narrow, reduce, share, wide};

/// Sotto questo coseno, un trentaduesimo, dopo un rimbalzo la direzione si scosta dalla parete: altrimenti,
/// con la velocità arrotondata all'intero, potrebbe continuare a strisciarci contro.
const GRAZING: i16 = Dir::ONE / 32;

/// L'inquilino dell'arena.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tenant {
    /// Dov'è.
    pub(super) at: Point,
    /// Dove va.
    pub(super) heading: Dir,
    /// Quanto è grande.
    pub(super) radius: i16,
    /// Quanto avanza in un passo.
    speed: i16,
    velocity: Offset,
    /// La distanza del centro da ogni parete, con 14 bit dopo la virgola, e quanto cambia a ogni passo.
    /// La velocità è intera, quindi la somma è esatta finché la direzione non cambia (ADR 0003).
    clearances: [i32; MAX_SIDES],
    drifts: [i32; MAX_SIDES],
}

impl Tenant {
    pub(super) const fn new(heading: Dir) -> Self {
        Self {
            at: Point::ORIGIN,
            heading,
            radius: 0,
            speed: 0,
            velocity: Offset { x: 0, y: 0 },
            clearances: [0; MAX_SIDES],
            drifts: [0; MAX_SIDES],
        }
    }

    /// Lo mette in un'arena nuova, o nella stessa dopo un taglio. Il raggio non supera lo spazio che ha
    /// intorno.
    pub(super) fn settle(&mut self, arena: &Polygon, walls: &Walls, radius: i16, speed: i16) {
        self.locate(arena, walls);
        let mut nearest = i32::from(radius) << 14;
        for clearance in &self.clearances[..arena.sides()] {
            nearest = nearest.min(*clearance);
        }
        self.radius = narrow(nearest >> 14);
        self.speed = speed;
        self.head(walls);
    }

    /// Avanza di un passo; dice se è rimbalzato.
    ///
    /// Se una parete è più vicina del passo, arriva fino a toccarla e lì cambia direzione: il resto del
    /// passo va perso. Così non esce mai, nemmeno da un angolo stretto.
    pub(super) fn advance(&mut self, arena: &Polygon, walls: &Walls) -> bool {
        let sides = arena.sides();
        let limit = i32::from(self.radius) << 14;
        let mut touched = false;
        for (clearance, drift) in self.clearances[..sides].iter_mut().zip(&self.drifts) {
            *clearance += drift;
            touched |= hits(*clearance, *drift, limit);
        }
        if !touched {
            self.at = self.at + self.velocity;
            return false;
        }
        let (wall, travel) = self.first_wall(sides, limit);
        let partial = |part: i16| narrow(wide(part, travel) / (1 << 14));
        self.at = self.at + Offset { x: partial(self.velocity.x), y: partial(self.velocity.y) };
        self.bounce(walls.normals()[wall]);
        self.locate(arena, walls);
        self.head(walls);
        true
    }

    /// La parete che tocca per prima, e quale parte del passo ci arriva, con 14 bit dopo la virgola. Le
    /// distanze sono già quelle di fine passo.
    fn first_wall(&self, sides: usize, limit: i32) -> (usize, i16) {
        let (mut wall, mut shortest) = (0, i16::MAX);
        for index in 0..sides {
            let (clearance, drift) = (self.clearances[index], self.drifts[index]);
            if hits(clearance, drift, limit) {
                let room = (clearance - drift - limit).max(0);
                let (part, whole) = reduce(room, -drift);
                let travel = share(Dir::ONE, part, whole);
                if travel < shortest {
                    (wall, shortest) = (index, travel);
                }
            }
        }
        (wall, shortest)
    }

    fn bounce(&mut self, normal: Dir) {
        if self.heading.cosine(normal).is_negative() {
            self.heading = self.heading.bounced(normal);
        }
        if self.heading.cosine(normal) < GRAZING {
            self.heading = self.heading.nudged(normal);
        }
    }

    /// Misura la distanza da ogni parete.
    fn locate(&mut self, arena: &Polygon, walls: &Walls) {
        for (index, normal) in walls.normals().iter().enumerate() {
            self.clearances[index] = normal.along(self.at - arena.points()[index]);
        }
    }

    /// La velocità, e quanto cambiano le distanze a ogni passo.
    fn head(&mut self, walls: &Walls) {
        self.velocity = self.heading.times(self.speed);
        for (drift, normal) in self.drifts.iter_mut().zip(walls.normals()) {
            *drift = normal.along(self.velocity);
        }
    }

    /// Dov'è.
    #[must_use]
    pub const fn at(&self) -> Point {
        self.at
    }

    /// Dove va.
    #[must_use]
    pub const fn heading(&self) -> Dir {
        self.heading
    }

    /// Il raggio, in sedicesimi.
    #[must_use]
    pub const fn radius(&self) -> i16 {
        self.radius
    }

    /// Quanto avanza in un passo, in sedicesimi.
    #[must_use]
    pub const fn speed(&self) -> i16 {
        self.speed
    }
}

/// Se una parete è più vicina del raggio, e ci si va contro.
fn hits(clearance: i32, drift: i32, limit: i32) -> bool {
    clearance < limit && drift < 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Random;

    fn arena() -> (Polygon, Walls) {
        let (diagonal, _) = Dir::toward(Offset { x: 1, y: 1 });
        let square = Polygon::regular(4, diagonal, Dir::RIGHT.left());
        (square, square.walls())
    }

    fn tenant(x: i16, y: i16, heading: (i16, i16), speed: i16) -> Tenant {
        let (square, walls) = arena();
        let mut tenant = Tenant::new(Dir::toward(Offset { x: heading.0, y: heading.1 }).0);
        tenant.at = Point::new(x, y);
        tenant.settle(&square, &walls, 2_000, speed);
        tenant
    }

    #[test]
    fn given_free_space_when_advancing_then_it_goes_straight_by_its_speed() {
        let (square, walls) = arena();
        let mut tenant = tenant(0, 0, (3, 4), 300);

        assert!(!tenant.advance(&square, &walls));

        assert_eq!(tenant.at(), Point::new(180, 240));
        assert_eq!((tenant.radius(), tenant.speed()), (2_000, 300));
    }

    #[test]
    fn given_a_wall_closer_than_a_step_when_advancing_then_it_touches_it_and_turns_back() {
        let (square, walls) = arena();
        let right = square.points().iter().map(|corner| corner.x()).max().unwrap();
        let mut tenant = tenant(right - 2_100, 0, (1, 0), 300);

        assert!(tenant.advance(&square, &walls));

        assert!((right - 2_002..=right - 2_000).contains(&tenant.at().x()), "{:?}", tenant.at());
        assert!(tenant.heading().x() < -16_380);
        assert!(!tenant.advance(&square, &walls));
    }

    #[test]
    fn given_a_corner_when_both_walls_are_close_then_the_nearest_comes_first() {
        let (square, walls) = arena();
        let edge = square.points().iter().map(|corner| corner.x()).max().unwrap();
        for (x, y, turned) in [(50, 200, (-1, 1)), (200, 50, (1, -1))] {
            let mut tenant = tenant(edge - 2_000 - x, edge - 2_000 - y, (1, 1), 400);

            assert!(tenant.advance(&square, &walls));

            let heading = tenant.heading();
            assert_eq!((heading.x().signum(), heading.y().signum()), turned);
        }
    }

    #[test]
    fn given_a_wall_exactly_a_step_away_or_alongside_when_advancing_then_it_is_not_a_bounce() {
        let (square, walls) = arena();
        let edge = square.points().iter().map(|corner| corner.x()).max().unwrap();
        let mut arriving = tenant(edge - 2_300, 0, (1, 0), 300);
        let mut alongside = tenant(edge - 1_500, 0, (0, 1), 300);
        alongside.radius = 2_000;

        assert!(!arriving.advance(&square, &walls));
        assert_eq!(arriving.at(), Point::new(edge - 2_000, 0));
        assert!(!alongside.advance(&square, &walls));
        assert!(arriving.advance(&square, &walls));
    }

    #[test]
    fn given_two_walls_at_the_same_distance_then_the_first_in_order_wins() {
        let (square, walls) = arena();
        let edge = square.points().iter().map(|corner| corner.x()).max().unwrap();
        let mut tenant = tenant(edge - 2_100, edge - 2_100, (1, 1), 400);

        assert!(tenant.advance(&square, &walls));

        let first = walls.normals().iter().find(|wall| wall.x() < -16_000 || wall.y() < -16_000).unwrap();
        assert!(first.cosine(tenant.heading()) > 0, "{first:?} {:?}", tenant.heading());
        assert_ne!(tenant.heading().x().signum(), tenant.heading().y().signum());
    }

    #[test]
    fn given_a_grazing_hit_when_bouncing_then_it_leaves_the_wall() {
        let wall = Dir::RIGHT;
        for across in [-3, 3, -400] {
            let mut tenant = tenant(0, 0, (across, 16_000), 300);

            tenant.bounce(wall);

            assert!((505..940).contains(&tenant.heading().cosine(wall)), "{across}: {:?}", tenant.heading());
        }
        let mut leaving = tenant(0, 0, (600, 16_000), 300);
        let before = leaving;
        leaving.bounce(wall);
        assert_eq!(leaving, before);
        // Proprio sulla soglia non si tocca.
        leaving.heading = Dir::raw(GRAZING, 16_376);
        leaving.bounce(wall);
        assert_eq!(leaving.heading, Dir::raw(GRAZING, 16_376));
    }

    #[test]
    fn given_less_room_than_its_body_when_settling_then_it_shrinks() {
        let edge = arena().0.points().iter().map(|corner| corner.x()).max().unwrap();
        let tenant = tenant(edge - 900, 0, (1, 0), 300);

        assert!(tenant.radius().abs_diff(900) <= 1, "{}", tenant.radius());
    }

    #[test]
    fn given_a_long_walk_then_the_running_distances_are_the_measured_ones() {
        let (square, walls) = arena();
        let mut random = Random::new(5);
        for _ in 0..20 {
            let heading = (random.below(200).cast_signed() - 100, random.below(200).cast_signed() + 1);
            let mut tenant = tenant(0, 0, heading, 2_700);
            for _ in 0..1_000 {
                tenant.advance(&square, &walls);

                let mut measured = tenant;
                measured.locate(&square, &walls);
                measured.head(&walls);
                assert_eq!(tenant, measured);
                let nearest = tenant.clearances[..4].iter().min().unwrap() >> 14;
                assert!(nearest >= i32::from(tenant.radius()) - 2, "{tenant:?}");
            }
        }
    }
}
