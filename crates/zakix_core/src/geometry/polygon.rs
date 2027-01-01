//! Il poligono convesso: l'arena, e i pezzi che ne cadono.

use super::vector::{Dir, LIMIT, Offset, Point};
use crate::number::{divide, log2, low, narrow, reduce, root, round14, share, wide};

/// Il massimo dei lati di un'arena: il mondo che parte da più lati ne ha 16, e un taglio ne aggiunge al
/// più uno.
pub const MAX_SIDES: usize = 24;
/// Un taglio aggiunge due vertici e ne toglie almeno uno: prima di essere rifiutato, un pezzo può averne
/// uno di troppo.
const CAPACITY: usize = MAX_SIDES + 1;
/// Quanto un taglio deve entrare nell'arena, da una parte e dall'altra: 1, con 14 bit in più.
const DEPTH: i32 = 16 << 14;
/// La larghezza dell'arena dopo la riscalatura: un po' meno di tutto l'intervallo, così gli
/// arrotondamenti non ne escono.
const SPAN: i16 = 2 * (LIMIT - 16);

/// Un poligono convesso, con i vertici in senso antiorario.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Polygon {
    points: [Point; CAPACITY],
    sides: u8,
}

/// Un'arena divisa da un taglio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Split {
    /// Il pezzo a sinistra della direzione del taglio.
    pub left: Polygon,
    /// Il pezzo a destra.
    pub right: Polygon,
    /// Dove la retta entra nell'arena.
    pub entry: Point,
    /// Dove ne esce.
    pub exit: Point,
}

/// Le pareti di un'arena: per ogni lato, la normale che guarda dentro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Walls {
    normals: [Dir; MAX_SIDES],
    sides: u8,
    perimeter: u32,
}

/// Quanto è grande un'arena.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Measure {
    /// La taglia: il minore fra la radice dell'area e 2,6 volte il raggio del cerchio inscritto.
    pub size: u16,
    /// Un raggio che nel cerchio inscritto ci sta sempre: area diviso perimetro.
    pub room: u16,
}

/// La riscalatura che riporta un'arena a riempire l'intervallo delle coordinate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fit {
    center: Point,
    factor: i16,
    /// Quante volte si raddoppia prima di moltiplicare, e la lunghezza più grande che lo sopporta.
    doublings: u8,
    longest: i16,
}

impl Polygon {
    const EMPTY: Self = Self { points: [Point::ORIGIN; CAPACITY], sides: 0 };

    /// Un poligono regolare che riempie l'arena: il primo vertice sta verso `start`, e da un vertice al
    /// successivo ci si gira di `turn`. Il numero dei lati è portato fra 3 e [`MAX_SIDES`].
    #[must_use]
    pub fn regular(sides: u8, start: Dir, turn: Dir) -> Self {
        let mut polygon = Self::EMPTY;
        let mut toward = start;
        for _ in 0..usize::from(sides).clamp(3, MAX_SIDES) {
            polygon.push(Point::ORIGIN + toward.times(LIMIT));
            toward = toward.turned(turn);
        }
        let fit = polygon.fit();
        polygon.fitted(fit)
    }

    /// I vertici, in senso antiorario.
    #[must_use]
    pub fn points(&self) -> &[Point] {
        &self.points[..self.sides()]
    }

    /// Quanti lati ha.
    #[must_use]
    pub fn sides(&self) -> usize {
        usize::from(self.sides)
    }

    /// Il vertice che segue quello dato.
    #[must_use]
    pub fn after(&self, index: usize) -> usize {
        if index + 1 < self.sides() { index + 1 } else { 0 }
    }

    /// Il lato che parte dal vertice dato.
    #[must_use]
    pub fn edge(&self, index: usize) -> Offset {
        self.points[self.after(index)] - self.points[index]
    }

    /// Il doppio dell'area, in sedicesimi al quadrato. Sta sempre in 32 bit.
    #[must_use]
    pub fn double_area(&self) -> i32 {
        let first = self.points[0];
        let mut sum = 0;
        for index in 1..self.sides().saturating_sub(1) {
            sum += (self.points[index] - first).cross(self.points[index + 1] - first);
        }
        sum
    }

    /// La media dei vertici.
    #[must_use]
    pub fn middle(&self) -> Point {
        let (mut x, mut y) = (0_i32, 0_i32);
        for point in self.points() {
            x += i32::from(point.x());
            y += i32::from(point.y());
        }
        let sides = i32::from(self.sides).max(1);
        Point::new(narrow(x / sides), narrow(y / sides))
    }

    /// Divide il poligono con la retta che passa per `from` nella direzione `dir`.
    ///
    /// Niente se la retta non lo attraversa, se ne sfiora appena un lato o un vertice, o se uno dei due
    /// pezzi avrebbe troppi lati.
    #[must_use]
    pub fn split(&self, from: Point, dir: Dir) -> Option<Split> {
        let mut asides = [0_i32; MAX_SIDES];
        let (mut most, mut least) = (0, 0);
        for (aside, point) in asides.iter_mut().zip(self.points()) {
            *aside = dir.aside(*point - from);
            most = most.max(*aside);
            least = least.min(*aside);
        }
        if most < DEPTH || least > -DEPTH {
            return None;
        }
        let (mut left, mut right) = (Self::EMPTY, Self::EMPTY);
        let (mut entry, mut exit) = (from, from);
        for index in 0..self.sides() {
            let (here, there) = (asides[index], asides[self.after(index)]);
            if here >= 0 {
                left.push(self.points[index]);
            } else {
                right.push(self.points[index]);
            }
            if (here >= 0) != (there >= 0) {
                let (part, whole) = reduce(here.abs(), here.abs() + there.abs());
                let edge = self.edge(index);
                let step = Offset { x: share(edge.x, part, whole), y: share(edge.y, part, whole) };
                let crossing = self.points[index] + step;
                left.push(crossing);
                right.push(crossing);
                // In senso antiorario si passa da sinistra a destra in fondo, dove la retta entra.
                if here >= 0 {
                    entry = crossing;
                } else {
                    exit = crossing;
                }
            }
        }
        left.tidy();
        right.tidy();
        let fits = left.sides() <= MAX_SIDES && right.sides() <= MAX_SIDES;
        fits.then_some(Split { left, right, entry, exit })
    }

    fn push(&mut self, point: Point) {
        self.points[self.sides()] = point;
        self.sides += 1;
    }

    /// Toglie i vertici doppi, allineati o rientranti: li fanno gli arrotondamenti, mai un taglio.
    fn tidy(&mut self) {
        for _ in 0..CAPACITY {
            let Some(flat) = self.flat_vertex() else { return };
            self.points.copy_within(flat + 1.., flat);
            self.sides -= 1;
        }
    }

    fn flat_vertex(&self) -> Option<usize> {
        (0..self.sides()).map(|index| (index, self.after(index))).find_map(|(index, next)| {
            let flat = self.edge(index).cross(self.edge(next)) <= 0;
            flat.then_some(next)
        })
    }

    /// Le pareti, con le normali che guardano dentro.
    #[must_use]
    pub fn walls(&self) -> Walls {
        let mut walls = Walls { normals: [Dir::RIGHT; MAX_SIDES], sides: self.sides, perimeter: 0 };
        for index in 0..self.sides() {
            let (dir, length) = Dir::toward(self.edge(index));
            walls.normals[index] = dir.left();
            walls.perimeter += u32::from(length);
        }
        walls
    }

    /// Quanto è grande, date le sue pareti.
    ///
    /// Il raggio del cerchio inscritto non si cerca. Non supera mai né metà della larghezza minima né
    /// l'area doppia diviso il perimetro, e in un triangolo, un rettangolo o un poligono regolare è
    /// proprio il minore dei due: quello vale per la taglia.
    #[must_use]
    pub fn measure(&self, walls: &Walls) -> Measure {
        let double = self.double_area().unsigned_abs();
        let ratio = low((double / walls.perimeter.max(1)).min(0xFFFF));
        let inscribed = ratio.min(self.width(walls) / 2);
        let wide_enough = low((u32::from(inscribed) * 26 / 10).min(0xFFFF));
        Measure { size: root(double / 2).min(wide_enough), room: ratio / 2 }
    }

    /// La larghezza minima, in sedicesimi. Girando intorno al poligono il vertice più lontano da un lato
    /// va solo avanti: bastano due giri.
    fn width(&self, walls: &Walls) -> u16 {
        let mut far = 1;
        let mut narrowest = i32::MAX;
        for (index, normal) in walls.normals().iter().enumerate() {
            let corner = self.points[index];
            let mut reach = normal.along(self.points[far] - corner);
            for _ in 0..self.sides() {
                let next = self.after(far);
                let further = normal.along(self.points[next] - corner);
                if further.max(reach) != further {
                    break;
                }
                (far, reach) = (next, further);
            }
            narrowest = narrowest.min(reach);
        }
        low((narrowest >> 14).unsigned_abs())
    }

    /// La riscalatura che lo farebbe riempire l'intervallo delle coordinate.
    #[must_use]
    pub fn fit(&self) -> Fit {
        let (mut least, mut most) = (self.points[0], self.points[0]);
        for point in self.points() {
            least = Point::new(least.x().min(point.x()), least.y().min(point.y()));
            most = Point::new(most.x().max(point.x()), most.y().max(point.y()));
        }
        let across = most - least;
        let span = across.x.max(across.y).max(1);
        // Il fattore ha 15 bit utili: si ingrandisce sempre, o si rimpicciolisce di un soffio.
        let doublings = span.leading_zeros() - 1;
        let factor = divide(u32::from(SPAN.unsigned_abs()) << 14, (span << doublings).unsigned_abs());
        let center = Point::new(middle(least.x(), most.x()), middle(least.y(), most.y()));
        let [doublings, ..] = doublings.to_le_bytes();
        Fit { center, factor: factor.cast_signed(), doublings, longest: i16::MAX >> doublings }
    }

    /// Il poligono dopo la riscalatura data.
    #[must_use]
    pub fn fitted(mut self, fit: Fit) -> Self {
        for point in &mut self.points[..usize::from(self.sides)] {
            *point = fit.apply(*point);
        }
        self
    }
}

/// La metà strada fra due coordinate.
fn middle(a: i16, b: i16) -> i16 {
    narrow(i32::midpoint(i32::from(a), i32::from(b)))
}

impl Walls {
    /// Le normali, nell'ordine dei lati.
    #[must_use]
    pub fn normals(&self) -> &[Dir] {
        &self.normals[..usize::from(self.sides)]
    }
}

impl Fit {
    /// Il punto dopo la riscalatura.
    #[must_use]
    pub fn apply(self, point: Point) -> Point {
        let from_center = point - self.center;
        Point::new(self.scale(from_center.x), self.scale(from_center.y))
    }

    /// Una lunghezza dopo la riscalatura. Una che finirebbe fuori dall'arena si ferma al limite.
    #[must_use]
    pub fn scale(self, length: i16) -> i16 {
        let longest = length.clamp(-self.longest, self.longest);
        if longest != length {
            return longest.signum() * i16::MAX;
        }
        // Raddoppiare prima, a 16 bit, costa molto meno che scorrere il prodotto dopo.
        round14(wide(length << self.doublings, self.factor))
    }

    /// Come tornare indietro, per far vedere lo zoom: il punto che è finito al centro, e quanto misurava
    /// prima ciò che adesso misura 1, con 14 bit dopo la virgola.
    #[must_use]
    pub fn undo(self) -> (Point, i16) {
        (self.center, divide(1 << (28 - u32::from(self.doublings)), self.factor.unsigned_abs()).cast_signed())
    }

    /// Di quanto ingrandisce: log₂, in 256-esimi.
    #[must_use]
    pub fn zoom(self) -> i16 {
        log2(self.factor.unsigned_abs()) - (14 - i16::from(self.doublings)) * 256
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_fit_when_undoing_it_then_every_point_goes_back_where_it_was() {
        for (side, corner) in [(16_000, 100), (5_000, -3_000), (900, 7_000)] {
            let small = polygon(&[(corner, 50), (corner + side / 4, 50), (corner, 50 + side / 2)]);
            let (center, shrink) = small.fit().undo();

            for (old, new) in small.points().iter().zip(small.fitted(small.fit()).points()) {
                let length = |length: i16| round14(wide(length, shrink));
                let back = center + Offset { x: length(new.x()), y: length(new.y()) };
                assert!((back - *old).squared() <= 2 * 2 * 2, "{old:?} {back:?}");
            }
        }
    }

    fn polygon(corners: &[(i16, i16)]) -> Polygon {
        let mut polygon = Polygon::EMPTY;
        for &(x, y) in corners {
            polygon.push(Point::new(x, y));
        }
        polygon
    }

    fn square() -> Polygon {
        polygon(&[(-8_000, -8_000), (8_000, -8_000), (8_000, 8_000), (-8_000, 8_000)])
    }

    fn up() -> Dir {
        Dir::RIGHT.left()
    }

    /// Un giro di 360° diviso per il numero dei lati, e mezzo giro di lato per partire.
    fn eighth() -> Dir {
        Dir::toward(Offset { x: 100, y: 100 }).0
    }

    #[test]
    fn given_a_square_when_cutting_it_in_half_upwards_then_left_and_right_are_the_two_halves() {
        let split = square().split(Point::new(1_000, 300), up()).unwrap();

        assert_eq!(
            split.left,
            polygon(&[(-8_000, -8_000), (1_000, -8_000), (1_000, 8_000), (-8_000, 8_000)])
        );
        assert_eq!(split.right.points().len(), 4);
        assert_eq!(split.right.double_area(), 2 * 7_000 * 16_000);
        assert_eq!((split.entry, split.exit), (Point::new(1_000, -8_000), Point::new(1_000, 8_000)));
    }

    #[test]
    fn given_a_square_when_cutting_it_downwards_then_entry_and_exit_swap() {
        let split = square().split(Point::new(1_000, 300), up().back()).unwrap();

        assert_eq!((split.entry, split.exit), (Point::new(1_000, 8_000), Point::new(1_000, -8_000)));
        assert_eq!(split.left.double_area(), 2 * 7_000 * 16_000);
    }

    #[test]
    fn given_a_cut_through_two_vertices_then_both_pieces_are_triangles() {
        let split = square().split(Point::new(0, 0), eighth()).unwrap();

        assert_eq!((split.left.sides(), split.right.sides()), (3, 3));
        assert_eq!(split.left.double_area() + split.right.double_area(), square().double_area());
        assert_eq!((split.entry, split.exit), (Point::new(-8_000, -8_000), Point::new(8_000, 8_000)));
    }

    #[test]
    fn given_a_cut_along_a_side_or_outside_then_there_is_no_cut() {
        for x in [8_000, -8_000, 9_000, -9_000] {
            for dir in [up(), up().back()] {
                assert_eq!(square().split(Point::new(x, 0), dir), None, "a x = {x}");
            }
        }
    }

    #[test]
    fn given_a_cut_that_only_grazes_then_it_needs_to_go_in_by_one() {
        for dir in [up(), up().back()] {
            assert_eq!(square().split(Point::new(7_985, 0), dir), None);
            assert!(square().split(Point::new(7_984, 0), dir).is_some());
        }
    }

    #[test]
    fn given_an_arena_with_all_its_sides_when_cutting_off_a_corner_then_the_cut_is_refused() {
        let (turn, _) = Dir::toward(Offset { x: 15_826, y: 4_240 });
        let full = Polygon::regular(24, Dir::RIGHT, turn);
        let corner = full.points()[0];

        assert_eq!(full.sides(), MAX_SIDES);
        assert_eq!(full.split(Point::new(corner.x() - 60, 0), up()), None);
        assert_eq!(full.split(Point::new(corner.x() - 60, 0), up().back()), None);
        assert!(full.split(Point::new(0, 0), up()).is_some());
        let fewer = Polygon::regular(23, Dir::RIGHT, turn);
        let split = fewer.split(Point::new(corner.x() - 60, 0), up()).unwrap();
        assert_eq!((split.left.sides(), split.right.sides()), (24, 3));
    }

    #[test]
    fn given_too_few_or_too_many_sides_when_making_a_regular_polygon_then_they_stop_at_the_limits() {
        assert_eq!(Polygon::regular(0, up(), up()).sides(), 3);
        assert_eq!(Polygon::regular(200, up(), up()).sides(), 24);
    }

    #[test]
    fn given_rounding_leftovers_when_tidying_then_double_flat_and_sunken_vertices_go() {
        let mut messy =
            polygon(&[(0, 0), (50, 0), (100, 0), (100, 0), (100, 100), (50, 99), (0, 100), (0, 50)]);

        messy.tidy();

        let clean = [(0, 0), (100, 0), (100, 100), (0, 100)].map(|(x, y)| Point::new(x, y));
        assert!(
            messy.sides() == 4 && clean.iter().all(|corner| messy.points().contains(corner)),
            "{messy:?}"
        );
    }

    #[test]
    fn given_a_square_when_looking_at_its_walls_then_the_normals_look_inside() {
        let walls = square().walls();

        assert_eq!(walls.normals(), [up(), Dir::RIGHT.back(), up().back(), Dir::RIGHT]);
        assert_eq!(walls.perimeter, 64_000);
    }

    #[test]
    fn given_known_shapes_when_measuring_them_then_size_and_room_are_the_expected_ones() {
        let measure = |shape: Polygon| shape.measure(&shape.walls());

        assert_eq!(measure(square()), Measure { size: 16_000, room: 4_000 });
        // Un corridoio: la radice dell'area sarebbe 8 000, ma il cerchio inscritto ha raggio 1 000.
        let corridor = polygon(&[(-16_000, -1_000), (16_000, -1_000), (16_000, 1_000), (-16_000, 1_000)]);
        assert_eq!(measure(corridor), Measure { size: 2_600, room: 941 });
        // Un triangolo 3-4-5: il raggio è (3 + 4 − 5) / 2.
        let triangle = polygon(&[(0, 0), (12_000, 0), (0, 9_000)]);
        assert_eq!(measure(triangle), Measure { size: 7_348, room: 1_500 });
    }

    #[test]
    fn given_shapes_when_finding_their_width_then_it_is_the_smallest_one() {
        let width = |shape: Polygon| shape.width(&shape.walls());

        assert_eq!(width(square()), 16_000);
        assert_eq!(width(polygon(&[(0, 0), (12_000, 0), (0, 9_000)])), 7_199);
        assert_eq!(width(polygon(&[(0, 0), (900, 0), (1_000, 5_000), (0, 9_000)])), 1_000);
    }

    #[test]
    fn given_a_small_shape_off_center_when_fitting_it_then_it_fills_the_range() {
        let small = polygon(&[(1_000, 500), (3_000, 500), (3_000, 1_500), (1_000, 1_500)]);

        let fit = small.fit();

        let large = small.fitted(fit);
        assert_eq!(large, polygon(&[(-16_352, -8_176), (16_352, -8_176), (16_352, 8_176), (-16_352, 8_176)]));
        assert_eq!((fit.scale(2_000), fit.scale(-1_000), fit.scale(0)), (32_703, -16_352, 0));
        // 16,352 volte: log₂ = 4,0314, cioè 1 032 in 256-esimi.
        assert!((1_031..=1_033).contains(&fit.zoom()), "{}", fit.zoom());
    }

    #[test]
    fn given_a_shape_as_large_as_possible_when_fitting_it_then_it_shrinks_by_a_breath() {
        let full = polygon(&[(-LIMIT, -LIMIT), (LIMIT, -LIMIT), (LIMIT, LIMIT), (-LIMIT, LIMIT)]);

        let fit = full.fit();

        assert_eq!(fit.apply(Point::new(LIMIT, -LIMIT)), Point::new(16_351, -16_351));
        assert!((-1..=0).contains(&fit.zoom()), "{}", fit.zoom());
        assert_eq!(full.double_area(), 2_143_291_392);
        assert_eq!(full.measure(&full.walls()).size, 32_736);
    }

    #[test]
    fn given_a_shape_when_taking_its_middle_then_it_is_the_mean_of_its_vertices() {
        assert_eq!(polygon(&[(0, 0), (900, 30), (300, 600)]).middle(), Point::new(400, 210));
        assert_eq!(Polygon::EMPTY.middle(), Point::ORIGIN);
    }

    #[test]
    fn given_a_length_that_would_leave_the_arena_when_scaling_then_it_stops_at_the_limit() {
        let tiny = Polygon::regular(4, Dir::RIGHT, Dir::RIGHT.left()).fit();
        let fit = Fit { doublings: 4, longest: i16::MAX >> 4, ..tiny };

        assert_eq!((fit.scale(2_048), fit.scale(-2_048)), (i16::MAX, -i16::MAX));
        assert_eq!((fit.scale(2_047), fit.scale(-2_047)), (-fit.scale(-2_047), -fit.scale(2_047)));
        assert!(fit.scale(2_047) > 32_000);
    }
}
