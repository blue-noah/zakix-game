//! Dall'arena allo schermo.

use zakix_core::geometry::{Dir, Fit, Offset, Point, Polygon};

use crate::list::Spot;
use crate::number::{ONE, blend, part};

/// Un punto di schermo, in sedicesimi.
pub const DOT: i16 = 16;
/// Lo spazio sopra l'arena, per i numeri, sotto e di lato: in punti.
const TOP: i16 = 64;
const BOTTOM: i16 = 40;
const SIDE: i16 = 18;
/// Lo schermo più piccolo e più grande, in punti: oltre, chi disegna ingrandisce.
const LEAST: i16 = 200;
const MOST: i16 = 2_000;

/// Lo schermo, in punti.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View {
    width: i16,
    height: i16,
}

impl View {
    /// Uno schermo di queste misure, portate fra 200 e 2 000 punti.
    #[must_use]
    pub fn new(width: u16, height: u16) -> Self {
        let side = |side: u16| i16::try_from(side).unwrap_or(MOST).clamp(LEAST, MOST);
        Self { width: side(width), height: side(height) }
    }

    /// La larghezza, in sedicesimi.
    pub(crate) const fn width(self) -> i16 {
        self.width * DOT
    }

    /// L'altezza, in sedicesimi.
    pub(crate) const fn height(self) -> i16 {
        self.height * DOT
    }

    /// Il centro dell'arena, che è anche il punto più lontano in profondità.
    pub(crate) const fn center(self) -> Spot {
        Spot { x: self.width() / 2, y: (self.height + TOP - BOTTOM) * DOT / 2 }
    }

    /// Un punto portato in profondità: a 0 è nel centro, a 1 resta dov'è.
    pub(crate) fn deep(self, spot: Spot, near: i16) -> Spot {
        let center = self.center();
        Spot { x: blend(center.x, spot.x, near), y: blend(center.y, spot.y, near) }
    }

    /// Da un punto dello schermo, in punti interi, a uno dell'arena: la partita ci ragiona così.
    #[must_use]
    pub fn arena(self, lens: Lens, x: i16, y: i16) -> Point {
        let back = |length: i32| {
            let length = length * i32::from(DOT) * i32::from(ONE) / i32::from(lens.scale.max(1));
            crate::number::narrow(length)
        };
        let (x, y) = (i32::from(x) - i32::from(lens.at.x / DOT), i32::from(lens.at.y / DOT) - i32::from(y));
        Point::new(back(x), back(y))
    }
}

/// Dove va a finire l'arena sullo schermo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lens {
    /// Quanti sedicesimi di schermo fa un'unità dell'arena, con 14 bit dopo la virgola: al più 1.
    scale: i16,
    /// Dove sta il centro dell'arena.
    at: Spot,
}

impl Lens {
    /// L'arena più grande che sta nello schermo.
    pub fn new(view: View, arena: &Polygon) -> Self {
        let farthest = |along: fn(Point) -> i16| {
            let (mut least, mut most) = (0, 0);
            for point in arena.points() {
                least = along(*point).min(least);
                most = along(*point).max(most);
            }
            most.abs_diff(least)
        };
        let fill = |room: i16, span: u16| (i32::from(room * DOT) << 14) / i32::from(span.max(1));
        let scale = fill(view.width - 2 * SIDE, farthest(Point::x))
            .min(fill(view.height - TOP - BOTTOM, farthest(Point::y)));
        Self { scale: crate::number::narrow(scale.min(ONE.into())), at: view.center() }
    }

    /// Un punto dell'arena sullo schermo.
    pub fn place(self, point: Point) -> Spot {
        self.at.moved(part(point.x(), self.scale), -part(point.y(), self.scale))
    }

    /// Una lunghezza dell'arena sullo schermo.
    pub fn length(self, length: i16) -> i16 {
        part(length, self.scale)
    }

    /// Dove si vedeva, con questa lente, l'arena che il taglio ha riscalato.
    pub fn before(self, fit: Fit) -> Self {
        let (center, shrink) = fit.undo();
        Self { scale: part(self.scale, shrink), at: self.place(center) }
    }

    /// La stessa arena molto più piccola: una lastra nuova arriva dal fondo.
    pub fn far(self) -> Self {
        Self { scale: self.scale / 7, at: self.at }
    }

    /// A metà strada fra due lenti.
    pub fn toward(self, other: Self, at: i16) -> Self {
        Self {
            scale: blend(self.scale, other.scale, at),
            at: Spot { x: blend(self.at.x, other.at.x, at), y: blend(self.at.y, other.at.y, at) },
        }
    }

    /// La stessa, spostata sullo schermo.
    pub fn moved(self, x: i16, y: i16) -> Self {
        Self { at: self.at.moved(x, y), ..self }
    }
}

/// Dove una retta entra in un poligono e dove ne esce: `offset` è la sua distanza dal centro, a sinistra di
/// `dir`.
pub fn chord(arena: &Polygon, dir: Dir, offset: i16) -> Option<(Point, Point)> {
    let side = |point: Point| (dir.aside(point - Point::ORIGIN) >> 14) - i32::from(offset);
    let (mut entry, mut exit) = (None, None);
    for (index, point) in arena.points().iter().enumerate() {
        let next = arena.points()[arena.after(index)];
        let (here, there) = (side(*point), side(next));
        if here.is_negative() == there.is_negative() {
            continue;
        }
        // In 16 384-esimi di lato: le distanze stanno in 16 bit e mezzo.
        let at = crate::number::narrow((here.abs() << 13) / ((here.abs() + there.abs()).max(2) / 2));
        let Offset { x, y } = next - *point;
        let crossing = *point + Offset { x: part(x, at), y: part(y, at) };
        // In senso antiorario si passa da destra a sinistra dove la retta esce.
        *(if here.is_negative() { &mut exit } else { &mut entry }) = Some(crossing);
    }
    entry.zip(exit)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> Polygon {
        Polygon::regular(4, Dir::toward(Offset { x: 1, y: 1 }).0, Dir::RIGHT.left())
    }

    #[test]
    fn given_a_screen_out_of_bounds_then_it_is_brought_back() {
        assert_eq!(View::new(0, 65_535), View { width: LEAST, height: MOST });
        assert_eq!((View::new(300, 200).width(), View::new(300, 200).height()), (4_800, 3_200));
    }

    #[test]
    fn given_a_phone_and_a_desktop_then_the_arena_fits_and_leaves_room_for_the_numbers() {
        for (width, height, side) in [(375, 740, 339), (1_280, 800, 696)] {
            let view = View::new(width, height);
            let lens = Lens::new(view, &square());
            let corners = [0, 1, 2, 3].map(|index| lens.place(square().points()[index]));

            let right = corners.iter().map(|spot| spot.x).max().unwrap();
            let left = corners.iter().map(|spot| spot.x).min().unwrap();
            let top = corners.iter().map(|spot| spot.y).min().unwrap();
            assert!((right - left - side * DOT).abs() < 32, "{corners:?}");
            assert!((right + left - view.width()).abs() < 8, "{corners:?}");
            assert!(top >= TOP * DOT - 8);
        }
    }

    #[test]
    fn given_a_point_of_the_screen_when_going_back_then_it_is_the_same_point_of_the_arena() {
        let view = View::new(375, 740);
        let lens = Lens::new(view, &square()).moved(32, -16);
        for point in [Point::new(5_000, -9_000), Point::ORIGIN, Point::new(-12_000, 3_000)] {
            let spot = lens.place(point);

            let back = view.arena(lens, spot.x / DOT, spot.y / DOT);

            assert!((back - point).squared() < 100 * 100, "{point:?} {back:?}");
        }
    }

    #[test]
    fn given_a_cut_then_the_lens_before_shows_the_new_arena_where_the_old_one_was() {
        let lens = Lens::new(View::new(800, 600), &square());
        let split = square().split(Point::new(4_000, 0), Dir::RIGHT.left()).unwrap();
        let fit = split.right.fit();
        let fitted = split.right.fitted(fit);

        for (old, new) in split.right.points().iter().zip(fitted.points()) {
            let (old, new) = (lens.place(*old), lens.before(fit).place(*new));
            assert!(old.x.abs_diff(new.x) <= 3 && old.y.abs_diff(new.y) <= 3, "{old:?} {new:?}");
        }
    }

    #[test]
    fn given_two_lenses_then_one_goes_toward_the_other() {
        let to = Lens::new(View::new(800, 600), &square()).moved(160, 0);
        let from = to.far().moved(-160, 320);

        assert_eq!((from.toward(to, 0), from.toward(to, ONE)), (from, to));
        assert!(from.length(7_000).abs_diff(to.length(1_000)) <= 1);
        let half = from.toward(to, ONE / 2).place(Point::ORIGIN);
        assert_eq!(half, to.place(Point::ORIGIN).moved(-80, 160));
    }

    #[test]
    fn given_something_deep_then_it_goes_to_the_centre() {
        let view = View::new(400, 400);
        let spot = Spot { x: 0, y: 0 };

        assert_eq!(view.center(), Spot { x: 200 * DOT, y: 212 * DOT });
        assert_eq!((view.deep(spot, ONE), view.deep(spot, 0)), (spot, view.center()));
        assert_eq!(view.deep(spot, ONE / 2), Spot { x: 100 * DOT, y: 106 * DOT });
    }

    #[test]
    fn given_a_line_when_it_crosses_then_it_enters_behind_and_leaves_ahead() {
        let edge = 16_352;
        let (from, to) = chord(&square(), Dir::RIGHT, 8_000).unwrap();
        assert!(from.x().abs_diff(-edge) < 9 && to.x().abs_diff(edge) < 9, "{from:?} {to:?}");
        assert!(from.y().abs_diff(8_000) < 9 && to.y().abs_diff(8_000) < 9, "{from:?} {to:?}");

        let (from, to) = chord(&square(), Dir::RIGHT.left(), 8_000).unwrap();
        assert!(from.y() < 0 && to.y() > 0 && from.x().abs_diff(-8_000) < 9, "{from:?} {to:?}");
        assert_eq!(chord(&square(), Dir::RIGHT, 17_000), None);
    }
}
