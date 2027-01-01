//! L'inquilino: una palla scura, due occhi grandi e un ciuffo solo (docs/gioco.md).

use zakix_core::geometry::Offset;

use crate::list::{List, Spot};
use crate::number::{ONE, part};
use crate::palette::Color;

/// Che faccia fa. Non si fa mai male.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    /// Guarda dove va.
    Calm,
    /// La lama corre: la guarda, a bocca aperta.
    Amazed,
    /// La lama è vicina: si stringe.
    Tight,
    /// Gli hanno tagliato casa.
    Offended,
    /// La lama si è spezzata: se la ride.
    Laughing,
}

/// Un inquilino da disegnare.
#[derive(Debug, Clone, Copy)]
pub struct Portrait {
    pub at: Spot,
    /// Il raggio, in sedicesimi di punto.
    pub radius: i16,
    /// Dove guarda, con 14 bit dopo la virgola e `y` verso il basso.
    pub look: Offset,
    pub mood: Mood,
}

/// Percento, come parte con 14 bit dopo la virgola.
const fn percent(value: i16) -> i16 {
    value * 163
}

impl Portrait {
    /// Un punto della faccia: percentuali del raggio, da sinistra a destra e dall'alto in basso.
    fn spot(&self, x: i16, y: i16) -> Spot {
        self.at.moved(self.long(x), self.long(y))
    }

    fn long(&self, value: i16) -> i16 {
        part(self.radius, percent(value))
    }

    /// L'ombra netta sulla lastra.
    pub fn shade(&self, list: &mut List) {
        list.disc(self.spot(26, 34), self.long(104), Color::Shade);
    }

    pub fn draw(mut self, list: &mut List) {
        if self.mood == Mood::Tight {
            self.radius = self.long(88);
        }
        self.tuft(list);
        list.disc(self.at, self.radius, Color::Dark);
        list.disc(self.spot(-8, -10), self.long(82), Color::Body);
        for side in [-1, 1] {
            self.eye(side, list);
        }
        self.mouth(list);
    }

    /// Il ciuffo resta indietro rispetto a dove guarda.
    fn tuft(&self, list: &mut List) {
        let lean = part(-45, self.look.x);
        let tips = [(-26, -84), (lean, -172), (26, -84)];
        list.polygon(tips.into_iter().map(|(x, y)| self.spot(x, y)), Color::Dark);
    }

    fn eye(&self, side: i16, list: &mut List) {
        let (x, y) = (part(14, self.look.x), part(14, self.look.y));
        let eye = self.spot(side * 37 + x, y - 16);
        let stroke = self.long(15);
        if self.mood == Mood::Laughing {
            // Occhi chiusi dal ridere.
            for end in [-20, 20] {
                let (top, low) = (eye.moved(0, -self.long(16)), eye.moved(self.long(end), self.long(10)));
                list.line(top, low, stroke, Color::Light);
            }
            return;
        }
        let (white, pupil) = match self.mood {
            Mood::Tight => (40, 11),
            _ => (34, 17),
        };
        list.disc(eye, self.long(white), Color::Light);
        list.disc(eye.moved(self.long(x), self.long(y)), self.long(pupil), Color::Ink);
        if self.mood == Mood::Offended {
            // Le sopracciglia scendono verso il centro.
            let brow = |x: i16, y: i16| eye.moved(self.long(side * x), self.long(y));
            list.line(brow(34, -40), brow(-26, -18), self.long(20), Color::Dark);
        }
    }

    fn mouth(&self, list: &mut List) {
        let stroke = self.long(13);
        let (x, y) = (part(10, self.look.x), part(8, self.look.y));
        let spot = |across: i16, down: i16| self.spot(x + across, y + down);
        match self.mood {
            Mood::Calm => list.line(spot(-17, 46), spot(17, 46), stroke, Color::Light),
            Mood::Tight => list.line(spot(-8, 50), spot(8, 50), stroke, Color::Light),
            Mood::Amazed => {
                list.disc(spot(0, 50), self.long(21), Color::Light);
                list.disc(spot(0, 51), self.long(13), Color::Ink);
            }
            Mood::Offended => {
                for end in [-20, 20] {
                    list.line(spot(0, 42), spot(end, 54), stroke, Color::Light);
                }
            }
            Mood::Laughing => {
                let smile = [(-38, 26), (38, 26), (30, 48), (14, 61), (-14, 61), (-30, 48)];
                list.polygon(smile.into_iter().map(|(x, y)| spot(x, y)), Color::Light);
            }
        }
    }
}

/// Dove guarda chi guarda dritto davanti a sé.
pub const AHEAD: Offset = Offset { x: 0, y: 0 };

/// Lo sguardo un po' più vicino a dove vuole guardare.
pub fn turn(look: Offset, x: i16, y: i16) -> Offset {
    let quarter = |from: i16, to: i16| crate::number::blend(from, to, ONE / 4);
    Offset { x: quarter(look.x, x), y: quarter(look.y, y) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::list::Shape;

    fn draw(mood: Mood, look: Offset) -> List {
        let mut list = List::new();
        Portrait { at: Spot { x: 8_000, y: 8_000 }, radius: 480, look, mood }.draw(&mut list);
        list
    }

    fn discs(list: &List, wanted: Color) -> std::vec::Vec<(Spot, i16)> {
        let disc = |shape: &Shape| match *shape {
            Shape::Disc { at, radius, color } if color == wanted => Some((at, radius)),
            _ => None,
        };
        list.shapes().iter().filter_map(disc).collect()
    }

    const MOODS: [Mood; 5] = [Mood::Calm, Mood::Amazed, Mood::Tight, Mood::Offended, Mood::Laughing];

    #[test]
    fn given_every_mood_then_the_faces_are_all_different() {
        let prints = MOODS.map(|mood| draw(mood, AHEAD).fingerprint());

        for (index, print) in prints.iter().enumerate() {
            assert!(!prints[..index].contains(print), "{:?}", MOODS[index]);
        }
    }

    #[test]
    fn given_every_mood_then_he_stays_within_the_ball_that_loses_the_game() {
        for mood in MOODS {
            for (at, radius) in discs(&draw(mood, AHEAD), Color::Dark) {
                assert!(at == Spot { x: 8_000, y: 8_000 } && radius <= 480, "{mood:?}");
            }
        }
    }

    #[test]
    fn given_something_to_look_at_then_the_pupils_go_there_and_the_tuft_stays_behind() {
        let right = draw(Mood::Amazed, Offset { x: ONE, y: 0 });
        let down = draw(Mood::Amazed, Offset { x: 0, y: ONE });
        let ahead = draw(Mood::Amazed, AHEAD);
        let pupil = |list: &List| discs(list, Color::Ink)[0].0;
        let tip = |list: &List| {
            let corner = |shape: &Shape| match *shape {
                Shape::Polygon(corners, _) => Some(list.corners(corners)[1]),
                _ => None,
            };
            list.shapes().iter().filter_map(corner).collect::<std::vec::Vec<_>>()[0]
        };

        assert!(pupil(&right).x > pupil(&ahead).x + 100 && pupil(&right).y == pupil(&ahead).y);
        assert!(pupil(&down).y > pupil(&ahead).y + 100);
        assert!(tip(&right).x < tip(&ahead).x - 100);
    }

    #[test]
    fn given_a_new_thing_to_look_at_then_the_eyes_take_some_steps() {
        let first = turn(AHEAD, ONE, -ONE);
        assert_eq!(first, Offset { x: ONE / 4, y: -ONE / 4 });

        let last = (0..40).fold(first, |look, _| turn(look, ONE, -ONE));
        assert!(last.x > ONE - 8 && last.y < 8 - ONE, "{last:?}");
    }
}
