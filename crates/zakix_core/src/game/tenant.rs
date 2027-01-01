//! L'inquilino: dove sta, dove va, e quanto manca a ogni parete.

use crate::geometry::{Dir, MAX_SIDES, Offset, Point, Polygon, Walls};
use crate::number::{divide, low, narrow, reduce, share, wide};

/// Sotto questo coseno, un trentaduesimo, dopo un rimbalzo la direzione si scosta dalla parete: altrimenti,
/// con la velocità arrotondata all'intero, potrebbe continuare a strisciarci contro.
const GRAZING: i16 = Dir::ONE / 32;

/// Il conto più lungo di passi liberi: poi si riguarda.
const MOST_CLEAR_STEPS: u16 = 1_000;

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
    /// Quanto cambia a ogni passo la distanza del centro da ogni parete, con 14 bit dopo la virgola.
    drifts: [i32; MAX_SIDES],
    /// Per quanti passi nessuna parete è raggiungibile: fino ad allora basta spostarsi (ADR 0003).
    clear_steps: u16,
}

impl Tenant {
    pub(super) const fn new(heading: Dir) -> Self {
        Self {
            at: Point::ORIGIN,
            heading,
            radius: 0,
            speed: 0,
            velocity: Offset { x: 0, y: 0 },
            drifts: [0; MAX_SIDES],
            clear_steps: 0,
        }
    }

    /// Lo mette in un'arena nuova, o nella stessa dopo un taglio. Il raggio non supera lo spazio che ha
    /// intorno.
    pub(super) fn settle(&mut self, arena: &Polygon, walls: &Walls, radius: i16, speed: i16) {
        let clearances = self.clearances(arena, walls);
        let mut nearest = i32::from(radius) << 14;
        for clearance in &clearances[..arena.sides()] {
            nearest = nearest.min(*clearance);
        }
        self.radius = narrow(nearest >> 14);
        self.speed = speed;
        self.head(walls, &clearances);
    }

    /// Avanza di un passo; dice se è rimbalzato.
    ///
    /// Se una parete è più vicina del passo, arriva fino a toccarla e lì cambia direzione: il resto del
    /// passo va perso. Così non esce mai, nemmeno da un angolo stretto.
    pub(super) fn advance(&mut self, arena: &Polygon, walls: &Walls) -> bool {
        if self.clear_steps > 0 {
            self.clear_steps -= 1;
            self.at = self.at + self.velocity;
            return false;
        }
        let clearances = self.clearances(arena, walls);
        let Some((wall, travel)) = self.first_wall(&clearances[..arena.sides()]) else {
            self.at = self.at + self.velocity;
            // Le distanze sono di prima del passo: uno di quelli liberi è già andato.
            self.clear_steps = self.count_clear_steps(&clearances[..arena.sides()]).saturating_sub(1);
            return false;
        };
        let partial = |part: i16| narrow(wide(part, travel) / (1 << 14));
        self.at = self.at + Offset { x: partial(self.velocity.x), y: partial(self.velocity.y) };
        self.bounce(walls.normals()[wall]);
        self.head(walls, &self.clearances(arena, walls));
        true
    }

    /// La parete che tocca per prima in questo passo, e quale parte del passo ci arriva, con 14 bit dopo la
    /// virgola.
    fn first_wall(&self, clearances: &[i32]) -> Option<(usize, i16)> {
        let limit = i32::from(self.radius) << 14;
        let mut first = None;
        let mut shortest = i16::MAX;
        for (index, (clearance, drift)) in clearances.iter().zip(&self.drifts).enumerate() {
            let room = clearance - limit;
            if *drift < 0 && room + drift < 0 {
                let (part, whole) = reduce(room.max(0), -drift);
                let travel = share(Dir::ONE, part, whole);
                if travel < shortest {
                    shortest = travel;
                    first = Some((index, travel));
                }
            }
        }
        first
    }

    /// Per quanti passi di sicuro non tocca niente. Conta per difetto, con un bit dopo la virgola, che
    /// basta a tenere in 16 bit qualunque velocità: se ne manca qualcuno, ci si riprova arrivati lì.
    fn count_clear_steps(&self, clearances: &[i32]) -> u16 {
        let limit = i32::from(self.radius) << 14;
        let mut fewest = MOST_CLEAR_STEPS;
        for (clearance, drift) in clearances.iter().zip(&self.drifts) {
            let room = ((clearance - limit).max(0) >> 13).unsigned_abs();
            // Da una parete che si allontana, zero. Uno scorrimento arrotonda verso il basso: di un numero
            // negativo, il valore assoluto cresce.
            let pace = low((drift.min(&0) >> 13).unsigned_abs());
            // Dividere costa: solo se questa parete è più vicina di quelle già viste.
            if room.max(u32::from(fewest) * u32::from(pace)) != room {
                fewest = divide(room, pace);
            }
        }
        fewest
    }

    fn bounce(&mut self, normal: Dir) {
        if self.heading.cosine(normal).is_negative() {
            self.heading = self.heading.bounced(normal);
        }
        if self.heading.cosine(normal) < GRAZING {
            self.heading = self.heading.nudged(normal);
        }
    }

    /// La distanza del centro da ogni parete, con 14 bit dopo la virgola.
    fn clearances(&self, arena: &Polygon, walls: &Walls) -> [i32; MAX_SIDES] {
        let mut clearances = [0; MAX_SIDES];
        for ((clearance, normal), corner) in clearances.iter_mut().zip(walls.normals()).zip(arena.points()) {
            *clearance = normal.along(self.at - *corner);
        }
        clearances
    }

    /// La velocità, quanto cambiano le distanze a ogni passo, e per quanti passi non si tocca niente.
    fn head(&mut self, walls: &Walls, clearances: &[i32; MAX_SIDES]) {
        self.velocity = self.heading.times(self.speed);
        for (drift, normal) in self.drifts.iter_mut().zip(walls.normals()) {
            *drift = normal.along(self.velocity);
        }
        self.clear_steps = self.count_clear_steps(&clearances[..walls.normals().len()]);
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
        alongside.clear_steps = 0;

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
    fn given_a_long_walk_then_counting_the_clear_steps_changes_nothing() {
        let (square, walls) = arena();
        let mut random = Random::new(5);
        for speed in [90, 700, 2_700] {
            for _ in 0..20 {
                let heading = (random.below(200).cast_signed() - 100, random.below(200).cast_signed() + 1);
                let mut tenant = tenant(0, 0, heading, speed);
                let mut watchful = tenant;
                for _ in 0..1_000 {
                    // Questo guarda le pareti a ogni passo.
                    watchful.clear_steps = 0;

                    assert_eq!(tenant.advance(&square, &walls), watchful.advance(&square, &walls));

                    assert_eq!((tenant.at, tenant.heading), (watchful.at, watchful.heading));
                    let nearest = tenant.clearances(&square, &walls)[..4].iter().min().unwrap() >> 14;
                    assert!(nearest >= i32::from(tenant.radius()) - 2, "{tenant:?}");
                }
            }
        }
    }

    #[test]
    fn given_a_far_wall_when_counting_then_most_of_the_way_is_clear() {
        let edge = arena().0.points().iter().map(|corner| corner.x()).max().unwrap();
        let tenant = tenant(0, 0, (1, 0), 100);

        let way = u16::try_from((edge - 2_000) / 100).unwrap();
        assert!((way - 1..=way).contains(&tenant.clear_steps), "{} {way}", tenant.clear_steps);
    }

    #[test]
    fn given_clear_steps_when_advancing_then_one_is_spent() {
        let (square, walls) = arena();
        let mut tenant = tenant(0, 0, (1, 0), 100);
        tenant.clear_steps = 3;

        tenant.advance(&square, &walls);

        // Non ha guardato le pareti: sarebbero molti di più.
        assert_eq!(tenant.clear_steps, 2);
    }

    #[test]
    fn given_a_wall_alongside_when_counting_then_it_does_not_matter() {
        let edge = arena().0.points().iter().map(|corner| corner.x()).max().unwrap();

        // Gli sta addosso, ma va parallelo.
        assert!(tenant(edge - 2_000, 0, (0, 1), 100).clear_steps > 100);
    }

    #[test]
    fn given_any_speed_when_counting_then_no_wall_is_within_those_steps() {
        let (square, walls) = arena();
        let mut random = Random::new(8);
        for speed in [1, 3, 50, 272, 9_000] {
            for _ in 0..200 {
                let heading = (random.below(200).cast_signed() - 100, random.below(200).cast_signed() + 1);
                let tenant = tenant(0, 0, heading, speed);
                let clearances = tenant.clearances(&square, &walls);
                for (clearance, drift) in clearances[..4].iter().zip(&tenant.drifts) {
                    let left = clearance + drift * i32::from(tenant.clear_steps);
                    assert!(*drift >= 0 || left >= i32::from(tenant.radius) << 14, "{tenant:?}");
                }
            }
        }
    }
}
