//! Le proprietà della geometria su migliaia di tagli con seme (ADR 0007). In debug un overflow si ferma.

use zakix_core::Random;
use zakix_core::geometry::{Dir, LIMIT, MAX_SIDES, Offset, Point, Polygon, Split};

/// Quanti tagli riusciti si controllano.
const CUTS: usize = 4_000;
/// Quanto si sposta un vertice nuovo per gli arrotondamenti, in sedicesimi.
const SLACK: i32 = 3;

fn part(random: &mut Random, reach: i16) -> i16 {
    let reach = reach.unsigned_abs();
    random.below(2 * reach + 1).cast_signed().wrapping_sub(reach.cast_signed())
}

fn direction(random: &mut Random) -> Dir {
    Dir::toward(Offset { x: part(random, 16_000), y: part(random, 16_000) }).0
}

fn fresh(random: &mut Random) -> Polygon {
    // Un giro fra 360/24 e 360/3 gradi: coseno e seno di 2π/n.
    let angle = core::f64::consts::TAU / f64::from(3 + random.below(20));
    #[expect(clippy::cast_possible_truncation, reason = "stanno in 14 bit")]
    let turn = Offset { x: (angle.cos() * 16_384.0) as i16, y: (angle.sin() * 16_384.0) as i16 };
    let sides = (core::f64::consts::TAU / angle).round();
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "fra 3 e 22")]
    Polygon::regular(sides as u8, direction(random), Dir::toward(turn).0)
}

/// Gioca tagli a caso, tiene un pezzo a caso e lo riscala, e fa vedere ogni taglio riuscito.
fn cuts(seed: u32, mut look: impl FnMut(&Polygon, Point, Dir, &Split)) {
    let mut random = Random::new(seed);
    let mut arena = fresh(&mut random);
    let mut done = 0;
    while done < CUTS {
        let from = Point::new(part(&mut random, LIMIT), part(&mut random, LIMIT));
        let dir = direction(&mut random);
        let Some(split) = arena.split(from, dir) else { continue };
        look(&arena, from, dir, &split);
        done += 1;
        let kept = if random.below(2) == 0 { split.left } else { split.right };
        let measure = kept.measure(&kept.walls());
        arena =
            if measure.size < 600 || done % 40 == 0 { fresh(&mut random) } else { kept.fitted(kept.fit()) };
    }
}

fn is_convex(polygon: &Polygon) -> bool {
    polygon.sides() >= 3
        && (0..polygon.sides()).all(|index| polygon.edge(index).cross(polygon.edge(polygon.after(index))) > 0)
}

#[test]
fn given_thousands_of_cuts_then_the_two_pieces_make_the_whole_again() {
    cuts(1, |arena, _, _, split| {
        let pieces = split.left.double_area() + split.right.double_area();
        // I due vertici nuovi si spostano di poco: l'area cambia al più di questo spostamento per i lati vicini.
        let slack = SLACK * 2 * 32_736;
        assert!(pieces.abs_diff(arena.double_area()) <= slack.unsigned_abs(), "{arena:?} in {split:?}");
    });
}

#[test]
fn given_thousands_of_cuts_then_every_piece_is_convex_and_has_no_more_sides_than_allowed() {
    cuts(2, |_, _, _, split| {
        for piece in [&split.left, &split.right] {
            assert!(is_convex(piece), "{piece:?}");
            assert!(piece.sides() <= MAX_SIDES);
        }
    });
}

#[test]
fn given_thousands_of_cuts_then_every_piece_is_on_its_own_side() {
    cuts(3, |_, from, dir, split| {
        let slack = SLACK << 14;
        assert!(split.left.points().iter().all(|point| dir.aside(*point - from) >= -slack), "{split:?}");
        assert!(split.right.points().iter().all(|point| dir.aside(*point - from) <= slack), "{split:?}");
    });
}

#[test]
fn given_thousands_of_cuts_then_the_blade_goes_from_the_entry_to_the_exit() {
    cuts(4, |_, _, dir, split| {
        let run = split.exit - split.entry;
        assert!(dir.along(run) > 0, "{split:?}");
        assert!(dir.aside(run).abs() <= (2 * SLACK) << 14, "{split:?}");
    });
}

#[test]
fn given_thousands_of_pieces_when_fitting_them_then_they_fill_the_range_and_stay_convex() {
    cuts(5, |_, _, _, split| {
        let large = split.left.fitted(split.left.fit());
        let reach =
            |get: fn(&Point) -> i16| large.points().iter().map(|point| get(point).abs()).max().unwrap();
        let widest = reach(|point| point.x()).max(reach(|point| point.y()));
        // Un pezzo sottilissimo si ingrandisce di centinaia di volte, e con lui l'arrotondamento del centro.
        let grown = i32::from(split.left.fit().scale(1));
        assert!((16_350 - grown..=i32::from(LIMIT)).contains(&i32::from(widest)), "{large:?}");
        assert!(large.double_area() > 0);
    });
}

/// Il raggio del cerchio inscritto, esatto: tocca tre pareti, e fra tutte le terne è quella il cui cerchio
/// sta dentro tutte le altre.
fn inscribed(polygon: &Polygon) -> f64 {
    let walls: Vec<[f64; 3]> = (0..polygon.sides())
        .map(|index| {
            let (corner, edge) = (polygon.points()[index], polygon.edge(index));
            let (x, y) = (f64::from(edge.x), f64::from(edge.y));
            let (nx, ny) = (-y / x.hypot(y), x / x.hypot(y));
            [nx, ny, nx * f64::from(corner.x()) + ny * f64::from(corner.y())]
        })
        .collect();
    let mut best = 0.0_f64;
    for (i, a) in walls.iter().enumerate() {
        for (j, b) in walls.iter().enumerate().skip(i + 1) {
            for c in walls.iter().skip(j + 1) {
                // n·p − r = d per ognuna delle tre: si toglie r e restano due equazioni.
                let [ax, ay, ad] = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
                let [cx, cy, cd] = [a[0] - c[0], a[1] - c[1], a[2] - c[2]];
                let bottom = ax * cy - ay * cx;
                if bottom.abs() < 1e-9 {
                    continue;
                }
                let (x, y) = ((ad * cy - ay * cd) / bottom, (ax * cd - ad * cx) / bottom);
                let radius = a[0] * x + a[1] * y - a[2];
                if walls.iter().all(|[nx, ny, d]| nx * x + ny * y - d >= radius - 1e-3) {
                    best = best.max(radius);
                }
            }
        }
    }
    best
}

#[test]
fn given_thousands_of_arenas_when_measuring_them_then_the_room_is_never_larger_than_the_inscribed_circle() {
    let mut worst = 1.0_f64;
    cuts(6, |arena, _, _, _| {
        let measure = arena.measure(&arena.walls());
        let radius = inscribed(arena);
        assert!(f64::from(measure.room) <= radius + 4.0, "{arena:?}: {measure:?}, raggio {radius}");
        let size = f64::from(measure.size);
        let exact = (f64::from(arena.double_area()) / 2.0).sqrt().min(2.6 * radius);
        assert!(size >= exact - 16.0, "{arena:?}: {measure:?}, taglia {exact}");
        worst = worst.max(size / exact);
    });
    println!("la taglia è al più {worst:.3} volte quella esatta");
    assert!(worst < 1.15, "{worst}");
}
