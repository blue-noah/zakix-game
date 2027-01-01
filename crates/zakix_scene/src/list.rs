//! La lista di disegno: le uniche forme che ogni macchina deve saper fare (ADR 0005).

use zakix_core::Fingerprint;
use zakix_core::geometry::Dir;

use crate::letters::Letter;
use crate::palette::{Color, Palette};

/// Le forme di un quadro, al più.
pub const SHAPES: usize = 400;
/// I vertici di tutti i poligoni di un quadro, al più.
pub const CORNERS: usize = 384;

/// Un punto dello schermo, in sedicesimi: da sinistra a destra, e dall'alto in basso.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Spot {
    /// Verso destra.
    pub x: i16,
    /// Verso il basso.
    pub y: i16,
}

impl Spot {
    /// Questo punto spostato.
    #[must_use]
    pub const fn moved(self, x: i16, y: i16) -> Self {
        Self { x: self.x.saturating_add(x), y: self.y.saturating_add(y) }
    }
}

/// I vertici di un poligono: si leggono con [`List::corners`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Corners {
    first: usize,
    sides: usize,
}

/// Una forma a tinta piatta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// Un poligono convesso pieno.
    Polygon(Corners, Color),
    /// Una linea con i capi tondi.
    Line {
        /// Da dove.
        from: Spot,
        /// Fin dove.
        to: Spot,
        /// Quanto è spessa, in sedicesimi.
        width: i16,
        /// Il colore.
        color: Color,
    },
    /// Un disco pieno.
    Disc {
        /// Il centro.
        at: Spot,
        /// Il raggio, in sedicesimi.
        radius: i16,
        /// Il colore.
        color: Color,
    },
    /// Una lettera.
    Letter(Letter, Color),
}

/// Le forme di un quadro, dal fondo al davanti, e i suoi colori.
#[derive(Debug, Clone, Copy)]
pub struct List {
    shapes: [Shape; SHAPES],
    count: usize,
    corners: [Spot; CORNERS],
    used: usize,
    /// Che colore è ogni [`Color`] in questo quadro.
    pub palette: Palette,
}

impl Default for List {
    fn default() -> Self {
        Self::new()
    }
}

impl List {
    /// Una lista vuota.
    #[must_use]
    pub const fn new() -> Self {
        let nothing = Shape::Disc { at: Spot { x: 0, y: 0 }, radius: 0, color: Color::Ground };
        Self {
            shapes: [nothing; SHAPES],
            count: 0,
            corners: [Spot { x: 0, y: 0 }; CORNERS],
            used: 0,
            palette: Palette::BLACK,
        }
    }

    /// Le forme, dal fondo al davanti.
    #[must_use]
    pub fn shapes(&self) -> &[Shape] {
        &self.shapes[..self.count]
    }

    /// I vertici di un poligono di questa lista.
    #[must_use]
    pub fn corners(&self, corners: Corners) -> &[Spot] {
        &self.corners[corners.first..corners.first + corners.sides]
    }

    /// Quanti vertici sono occupati, su [`CORNERS`].
    #[must_use]
    pub const fn used(&self) -> usize {
        self.used
    }

    /// L'impronta del quadro: due macchine che disegnano la stessa cosa hanno la stessa.
    #[must_use]
    pub fn fingerprint(&self) -> u32 {
        let mut print = Fingerprint::new();
        for rgb in self.palette.colors() {
            for channel in rgb {
                print.mix_byte(*channel);
            }
        }
        for shape in self.shapes() {
            let (color, numbers) = match *shape {
                Shape::Polygon(corners, color) => {
                    for spot in self.corners(corners) {
                        print.mix(spot.x);
                        print.mix(spot.y);
                    }
                    (color, [0; 5])
                }
                Shape::Line { from, to, width, color } => (color, [from.x, from.y, to.x, to.y, width]),
                Shape::Disc { at, radius, color } => (color, [at.x, at.y, radius, 0, 0]),
                Shape::Letter(Letter { glyph, at, size, turn }, color) => {
                    print.mix_byte(glyph);
                    (color, [at.x, at.y, size, turn.x(), turn.y()])
                }
            };
            print.mix_byte(color as u8);
            for number in numbers {
                print.mix(number);
            }
        }
        print.value()
    }

    pub(crate) fn clear(&mut self) {
        self.count = 0;
        self.used = 0;
    }

    /// Aggiunge una forma davanti alle altre. Se non ce ne stanno più, quella si perde: una prova controlla
    /// che non succeda.
    fn push(&mut self, shape: Shape) {
        if let Some(place) = self.shapes.get_mut(self.count) {
            *place = shape;
            self.count += 1;
        }
    }

    pub(crate) fn polygon(&mut self, spots: impl Iterator<Item = Spot>, color: Color) {
        let first = self.used;
        for (place, spot) in self.corners[first..].iter_mut().zip(spots) {
            *place = spot;
            self.used += 1;
        }
        self.push(Shape::Polygon(Corners { first, sides: self.used - first }, color));
    }

    pub(crate) fn line(&mut self, from: Spot, to: Spot, width: i16, color: Color) {
        self.push(Shape::Line { from, to, width, color });
    }

    pub(crate) fn disc(&mut self, at: Spot, radius: i16, color: Color) {
        self.push(Shape::Disc { at, radius, color });
    }

    pub(crate) fn letter(&mut self, glyph: u8, at: Spot, size: i16, turn: Dir, color: Color) {
        self.push(Shape::Letter(Letter { glyph, at, size, turn }, color));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_some_shapes_when_reading_then_they_come_in_order_with_their_corners() {
        let mut list = List::default();
        let triangle = [(0, 0), (16, 0), (0, 16)].map(|(x, y)| Spot { x, y });

        list.disc(triangle[1], 8, Color::Ink);
        list.polygon(triangle.into_iter(), Color::Gold);
        list.polygon(triangle.into_iter().rev(), Color::Light);

        let (first, second) = (Corners { first: 0, sides: 3 }, Corners { first: 3, sides: 3 });
        let disc = Shape::Disc { at: triangle[1], radius: 8, color: Color::Ink };
        let polygons = [Shape::Polygon(first, Color::Gold), Shape::Polygon(second, Color::Light)];
        assert_eq!(list.shapes(), [disc, polygons[0], polygons[1]]);
        assert_eq!(list.corners(first), triangle);
        assert_eq!(list.corners(second)[0], triangle[2]);
        assert_eq!(list.used(), 6);
        list.clear();
        assert!(list.shapes().is_empty() && list.used() == 0);
    }

    #[test]
    fn given_a_full_list_when_adding_then_the_rest_is_lost() {
        let mut list = List::new();
        for _ in 0..=SHAPES {
            list.polygon([Spot::default(); 3].into_iter(), Color::Ink);
        }

        assert_eq!((list.shapes().len(), list.used()), (SHAPES, CORNERS));
    }

    #[test]
    fn given_two_lists_when_anything_differs_then_their_fingerprints_differ() {
        let at = Spot { x: 1, y: 2 };
        let make = |draw: fn(&mut List, Spot)| {
            let mut list = List::new();
            draw(&mut list, at);
            list.fingerprint()
        };
        let mut black = List::new();
        black.palette = Palette::BLACK;
        let prints = [
            black.fingerprint(),
            make(|list, at| list.disc(at, 3, Color::Ink)),
            make(|list, at| list.disc(at, 3, Color::Gold)),
            make(|list, at| list.disc(at, 4, Color::Ink)),
            make(|list, at| list.line(at, at, 3, Color::Ink)),
            make(|list, at| list.polygon([at, at].into_iter(), Color::Ink)),
            make(|list, at| list.letter(1, at, 3, Dir::RIGHT, Color::Ink)),
            make(|list, at| list.letter(2, at, 3, Dir::RIGHT, Color::Ink)),
            make(|list, at| list.letter(2, at, 3, Dir::RIGHT.left(), Color::Ink)),
        ];

        for (index, print) in prints.iter().enumerate() {
            assert!(!prints[..index].contains(print), "{index}");
        }
    }
}
