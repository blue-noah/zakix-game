//! Le lettere e le scritte.

use zakix_core::geometry::Dir;

use crate::font::{BORDERED, ENDS, OUTLINES, POINTS, SPACE, TEXT, TRIANGLES, UNITS, WORD};
use crate::list::{List, Spot};
use crate::number::{narrow, part};
use crate::palette::Color;

/// Dove stanno, nelle tabelle del font, l'avanzamento e la forma di una lettera.
#[derive(Debug, Clone, Copy)]
pub struct Outline {
    advance: i16,
    points: (u16, u16),
    ends: (u16, u16),
    triangles: (u16, u16),
}

impl Outline {
    #[rustfmt::skip]
    pub(crate) const fn new(advance: i16, point: u16, points: u16, end: u16, ends: u16, triangle: u16, triangles: u16) -> Self {
        Self { advance, points: (point, points), ends: (end, ends), triangles: (triangle, triangles) }
    }
}

/// Una lettera sullo schermo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Letter {
    /// Quale, nelle tabelle del font.
    pub glyph: u8,
    /// Dove comincia, sulla linea di base.
    pub at: Spot,
    /// Quanto è alto un em, in sedicesimi.
    pub size: i16,
    /// Verso dove corre la scritta: `y` verso il basso, come lo schermo.
    pub turn: Dir,
}

impl Letter {
    /// I punti della forma, in unità di [`UNITS`] per em e `y` verso l'alto. [`Letter::place`] li porta
    /// sullo schermo.
    #[must_use]
    pub fn points(&self) -> &'static [[i16; 2]] {
        cut(&POINTS, self.outline().points)
    }

    /// Dove finisce ogni contorno. Un contorno dentro un altro è un buco.
    #[must_use]
    pub fn ends(&self) -> &'static [u8] {
        cut(&ENDS, self.outline().ends)
    }

    /// I triangoli che riempiono la forma, come indici dei punti.
    #[must_use]
    pub fn triangles(&self) -> &'static [[u8; 3]] {
        cut(&TRIANGLES, self.outline().triangles)
    }

    fn outline(&self) -> Outline {
        OUTLINES[usize::from(self.glyph)]
    }

    /// Un punto della forma sullo schermo.
    #[must_use]
    pub fn place(&self, [x, y]: [i16; 2]) -> Spot {
        let scaled = |units: i16| i32::from(units) * i32::from(self.size) / i32::from(UNITS);
        let (x, y) = (narrow(scaled(x)), narrow(scaled(y)));
        let (across, down) = (self.turn.x(), self.turn.y());
        self.at.moved(
            part(x, across).saturating_add(part(y, down)),
            part(x, down).saturating_sub(part(y, across)),
        )
    }
}

fn cut<T>(table: &'static [T], (first, count): (u16, u16)) -> &'static [T] {
    &table[usize::from(first)..usize::from(first + count)]
}

/// Dove sta una scritta rispetto al suo punto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Middle,
    Right,
}

/// Il posto di un carattere in una tabella, che comincia da `first`.
fn find(table: &str, first: usize, letter: char) -> Option<u8> {
    table.chars().position(|known| known == letter).and_then(|index| u8::try_from(first + index).ok())
}

/// Quanto è larga una scritta.
pub fn width(text: impl Iterator<Item = char>, size: i16) -> i16 {
    let units = text
        .map(|letter| find(TEXT, 0, letter).map_or(SPACE, |glyph| OUTLINES[usize::from(glyph)].advance))
        .fold(0, |units, advance| units + i32::from(advance));
    narrow(units * i32::from(size) / i32::from(UNITS))
}

impl List {
    /// Una scritta su una riga. Un carattere che il font non ha è uno spazio.
    pub(crate) fn text(
        &mut self,
        text: impl Iterator<Item = char> + Clone,
        at: Spot,
        size: i16,
        align: Align,
        color: Color,
    ) {
        self.run(TEXT, 0, text, at, size, align, color);
    }

    /// Una scritta di cifre con il bordo scuro: si legge su tutto.
    pub(crate) fn sign(&mut self, text: impl Iterator<Item = char> + Clone, at: Spot, size: i16) {
        self.run(BORDERED, TEXT.chars().count(), text.clone(), at, size, Align::Middle, Color::Ink);
        self.text(text, at, size, Align::Middle, Color::Light);
    }

    #[expect(clippy::too_many_arguments, reason = "sono i tratti di una scritta, usati solo qui sopra")]
    fn run(
        &mut self,
        table: &str,
        first: usize,
        text: impl Iterator<Item = char> + Clone,
        mut at: Spot,
        size: i16,
        align: Align,
        color: Color,
    ) {
        at.x -= match align {
            Align::Left => 0,
            Align::Middle => width(text.clone(), size) / 2,
            Align::Right => width(text.clone(), size),
        };
        for letter in text {
            if let Some(glyph) = find(table, first, letter) {
                self.letter(glyph, at, size, Dir::RIGHT, color);
            }
            at.x = at.x.saturating_add(width(core::iter::once(letter), size));
        }
    }

    /// ZAKUN!, già tagliata: la metà di sopra e quella di sotto hanno ognuna il suo posto. La scritta è
    /// centrata su quel posto e corre verso `turn`.
    pub(crate) fn zakun(&mut self, upper: Spot, lower: Spot, size: i16, turn: Dir) {
        let halves = TEXT.chars().count() + BORDERED.len();
        let (upper_border, lower_border) = (halves + 2 * WORD.len(), halves + 3 * WORD.len());
        // A metà dell'altezza delle maiuscole.
        let middle = [-width_units() / 2, -UNITS / 3];
        for (first, center, color) in [
            (lower_border, lower, Color::Ink),
            (upper_border, upper, Color::Ink),
            (halves + WORD.len(), lower, Color::Gold),
            (halves, upper, Color::Light),
        ] {
            let mut pen = middle;
            for (index, outline) in OUTLINES[first..first + WORD.len()].iter().enumerate() {
                let at = Letter { glyph: 0, at: center, size, turn }.place(pen);
                self.letter(u8::try_from(first + index).unwrap_or_default(), at, size, turn, color);
                pen[0] += outline.advance;
            }
        }
    }
}

fn width_units() -> i16 {
    width(WORD.chars(), UNITS)
}

/// Le cifre di un numero.
pub fn digits(value: u32) -> impl Iterator<Item = char> + Clone {
    (0..10)
        .rev()
        .map(|place| 10_u32.pow(place))
        .filter(move |unit| *unit == 1 || value / unit != 0)
        .filter_map(move |unit| char::from_digit(value / unit % 10, 10))
}

#[cfg(test)]
mod tests {
    use std::string::String;
    use std::vec::Vec;

    use super::*;
    use crate::list::Shape;

    fn letters(list: &List) -> Vec<(Letter, Color)> {
        let letter = |shape: &Shape| match *shape {
            Shape::Letter(letter, color) => Some((letter, color)),
            _ => None,
        };
        list.shapes().iter().filter_map(letter).collect()
    }

    #[test]
    fn given_a_number_when_writing_it_then_its_digits_come_out() {
        for value in [0, 7, 10, 905, 1_000, u32::MAX] {
            assert_eq!(digits(value).collect::<String>(), std::format!("{value}"));
        }
    }

    #[test]
    fn given_an_outline_then_it_says_where_its_tables_are() {
        let Outline { advance, points, ends, triangles } = Outline::new(1, 2, 3, 4, 5, 6, 7);

        assert_eq!((advance, points, ends, triangles), (1, (2, 3), (4, 5), (6, 7)));
    }

    /// Se cambia, è cambiato il font: si guardano le istantanee, e la si aggiorna.
    #[test]
    fn given_the_font_then_its_points_are_the_usual_ones() {
        let mut print = zakix_core::Fingerprint::new();
        for number in POINTS.iter().flatten() {
            print.mix(*number);
        }

        assert_eq!(print.value(), 0xFD5D_25C3, "{:#X}", print.value());
    }

    #[test]
    fn given_every_letter_then_its_triangles_fill_its_outline() {
        for glyph in 0..OUTLINES.len() {
            let glyph = u8::try_from(glyph).unwrap();
            let letter = Letter { glyph, at: Spot::default(), size: UNITS, turn: Dir::RIGHT };
            let points = letter.points();
            assert_eq!(usize::from(*letter.ends().last().unwrap()), points.len(), "{glyph}");
            let cross = |a: [i16; 2], b: [i16; 2]| {
                i32::from(a[0]) * i32::from(b[1]) - i32::from(a[1]) * i32::from(b[0])
            };
            let mut first = 0;
            let mut outline = 0;
            for end in letter.ends() {
                let ring = &points[first..usize::from(*end)];
                outline +=
                    (0..ring.len()).map(|side| cross(ring[side], ring[(side + 1) % ring.len()])).sum::<i32>();
                first = usize::from(*end);
            }
            let filled: i32 = letter
                .triangles()
                .iter()
                .map(|corners| {
                    let [a, b, c] = corners.map(|corner| points[usize::from(corner)]);
                    (cross(a, b) + cross(b, c) + cross(c, a)).abs()
                })
                .sum();
            assert!((filled - outline.abs()).abs() < 200, "{glyph}: {filled} {outline}");
        }
    }

    #[test]
    fn given_a_letter_when_placing_a_point_then_it_grows_goes_up_and_turns() {
        let at = Spot { x: 100, y: 200 };
        let letter = |turn| Letter { glyph: 0, at, size: UNITS / 2, turn };

        assert_eq!(letter(Dir::RIGHT).place([20, 40]), Spot { x: 110, y: 180 });
        // Girata di un quarto verso il basso: ciò che era a destra è sotto, e ciò che era sopra è a destra.
        assert_eq!(letter(Dir::RIGHT.left()).place([20, 40]), Spot { x: 120, y: 210 });
    }

    #[test]
    fn given_a_text_when_aligning_then_it_starts_ends_or_is_centred_there() {
        let size = UNITS;
        let whole = width("Zakix 10".chars(), size);
        assert_eq!(whole, width("Zakix".chars(), size) + SPACE + width("10".chars(), size));
        let starts = [Align::Left, Align::Middle, Align::Right].map(|align| {
            let mut list = List::new();
            list.text("Zakix 10".chars(), Spot { x: 5_000, y: 9 }, size, align, Color::Gold);
            let letters = letters(&list);
            assert_eq!(letters.len(), 7, "lo spazio non si disegna");
            assert!(letters.iter().all(|(letter, color)| letter.at.y == 9 && *color == Color::Gold));
            assert!(letters.windows(2).all(|two| two[0].0.at.x < two[1].0.at.x));
            letters[0].0.at.x
        });

        assert_eq!(starts, [5_000, 5_000 - whole / 2, 5_000 - whole]);
    }

    #[test]
    fn given_a_sign_then_the_border_is_under_the_digits() {
        let mut list = List::new();
        list.disc(Spot::default(), 1, Color::Gold);
        list.sign("+42".chars(), Spot { x: 800, y: 800 }, 320);

        let letters = letters(&list);

        assert!(letters[..3].iter().all(|(_, color)| *color == Color::Ink));
        assert_eq!(letters.len(), 6);
        assert!(letters[3..].iter().all(|(_, color)| *color == Color::Light));
        assert_eq!(letters[0].0.at, letters[3].0.at);
    }

    #[test]
    fn given_zakun_then_the_two_halves_make_the_word_and_their_borders_are_under() {
        let mut list = List::new();
        let (upper, lower) = (Spot { x: 8_000, y: 4_000 }, Spot { x: 8_000, y: 5_000 });
        list.zakun(upper, lower, 1_600, Dir::RIGHT);

        let letters = letters(&list);
        let (borders, fills) = letters.split_at(12);

        assert_eq!(fills.len(), 12);
        assert!(borders.iter().all(|(_, color)| *color == Color::Ink));
        for index in 0..6 {
            let (low, high) = (fills[index].0, fills[index + 6].0);
            assert_eq!((low.at.x, low.at.y - high.at.y), (high.at.x, 1_000));
            assert_eq!((borders[index].0.at, borders[index + 6].0.at), (low.at, high.at));
            // Il taglio sta fra le due metà: quella di sotto non va mai sopra quella di sopra.
            let top = low.points().iter().map(|point| point[1]).max();
            assert!(top <= high.points().iter().map(|point| point[1]).min());
        }
        let (head, tail) = (fills[0].0, fills[5].0);
        let end = tail.at.x + width("!".chars(), 1_600);
        assert!((i32::from(head.at.x) + i32::from(end) - 16_000).abs() < 40, "{head:?} {end}");
    }
}
