//! I disegni sulla lastra: seguono lo zoom, e non nascondono mai l'inquilino.

#[cfg(feature = "full")]
use zakix_core::Random;
use zakix_core::game::{Event, Events, Game};
#[cfg(feature = "full")]
use zakix_core::geometry::Point;

use crate::list::List;
#[cfg(feature = "full")]
use crate::number::{ONE, ratio};
use crate::palette::Color;
#[cfg(feature = "full")]
use crate::view::DOT;
use crate::view::{Lens, chord};

/// La distanza fra due venature, nell'arena: la prima, e quella oltre cui se ne aggiungono.
const VEINS: i16 = 3_400;
const VEINS_MOST: i16 = 5_200;
/// Al più quante venature per parte del centro.
const VEINS_SIDE: i16 = 12;
/// Quanti ciuffi o stelle.
#[cfg(feature = "full")]
const MARKS: usize = 18;
/// Quanto stanno lontani dal bordo.
#[cfg(feature = "full")]
const MARGIN: i32 = 700;
/// In quanti passi crescono quelli nuovi.
#[cfg(feature = "full")]
const GROWTH: u8 = 24;

/// Un ciuffo d'erba o una stella.
#[cfg(feature = "full")]
#[derive(Debug, Clone, Copy)]
struct Mark {
    at: Point,
    age: u8,
}

/// La superficie della lastra.
#[derive(Debug, Clone, Copy)]
pub struct Surface {
    /// Una venatura passa a questa distanza dal centro, e le altre ogni `gap`.
    vein: i16,
    gap: i16,
    #[cfg(feature = "full")]
    marks: [Mark; MARKS],
    #[cfg(feature = "full")]
    random: Random,
}

#[cfg_attr(
    not(feature = "full"),
    expect(clippy::trivially_copy_pass_by_ref, reason = "nell'edizione completa è grande")
)]
impl Surface {
    pub fn new(game: &Game) -> Self {
        let mut surface = Self {
            vein: 0,
            gap: VEINS,
            #[cfg(feature = "full")]
            marks: [Mark { at: Point::ORIGIN, age: GROWTH }; MARKS],
            #[cfg(feature = "full")]
            random: Random::new(1),
        };
        surface.renew(game);
        surface
    }

    /// Una lastra nuova.
    #[cfg_attr(
        not(feature = "full"),
        expect(unused_variables, reason = "solo i mondi a pagamento hanno punti")
    )]
    fn renew(&mut self, game: &Game) {
        (self.vein, self.gap) = (0, VEINS);
        #[cfg(feature = "full")]
        for index in 0..MARKS {
            self.marks[index] = Mark { at: self.scatter(game), age: GROWTH };
        }
    }

    /// Segue la partita di un passo.
    pub fn step(&mut self, game: &Game, events: Events) {
        #[cfg(feature = "full")]
        for mark in &mut self.marks {
            mark.age = GROWTH.min(mark.age + 1);
        }
        if events.has(Event::NewWorld) {
            self.renew(game);
        } else if let (true, Some(slice)) = (events.has(Event::Cut), game.slice()) {
            let (center, _) = slice.fit.undo();
            let aside = game.grain().aside(center - zakix_core::geometry::Point::ORIGIN) >> 14;
            self.vein = slice.fit.scale(self.vein - crate::number::narrow(aside));
            self.gap = slice.fit.scale(self.gap);
            // Nemmeno lo zoom più grande chiede di più di tre metà.
            for _ in 0..3 {
                self.gap /= if self.gap.max(VEINS_MOST) == VEINS_MOST { 1 } else { 2 };
            }
            // Ne basta una vicina al centro: le altre si contano da lì.
            self.vein %= self.gap;
            #[cfg(feature = "full")]
            for index in 0..MARKS {
                let at = slice.fit.apply(self.marks[index].at);
                self.marks[index].at = at;
                if !inside(game, at) {
                    self.marks[index] = Mark { at: self.scatter(game), age: 0 };
                }
            }
        }
    }

    /// Un punto a caso dentro l'arena.
    #[cfg(feature = "full")]
    fn scatter(&mut self, game: &Game) -> Point {
        for _ in 0..16 {
            let mut any = || self.random.below(32_001).cast_signed() - 16_000;
            let at = Point::new(any(), any());
            if inside(game, at) {
                return at;
            }
        }
        game.arena().middle()
    }

    pub fn draw(&self, game: &Game, lens: Lens, list: &mut List) {
        match game.world_index() {
            1 => self.veins(game, lens, list),
            #[cfg(feature = "full")]
            2 => self.tufts(lens, list),
            #[cfg(feature = "full")]
            3 => self.stars(lens, list),
            _ => {}
        }
    }

    fn veins(&self, game: &Game, lens: Lens, list: &mut List) {
        for index in -VEINS_SIDE..=VEINS_SIDE {
            let offset = self.vein.saturating_add(self.gap.saturating_mul(index));
            if let Some((from, to)) = chord(game.arena(), game.grain(), offset) {
                let width = if index % 3 == 0 { 5 } else { 2 };
                list.line(lens.place(from), lens.place(to), width * 16, Color::Detail);
            }
        }
    }

    #[cfg(feature = "full")]
    fn tufts(&self, lens: Lens, list: &mut List) {
        for mark in &self.marks {
            let (foot, tall) = (lens.place(mark.at), grown(mark.age, lens.length(1_500)));
            for (x, height, color) in [(-5, 6, Color::Detail), (5, 7, Color::Detail), (0, 10, Color::Bright)]
            {
                let at = |across: i16, up: i16| foot.moved(tall / 10 * across, -(tall / 10 * up));
                let blade = [at(x / 2 - 2, 0), at(x / 2 + 2, 0), at(x, height)];
                list.polygon(blade.into_iter(), color);
            }
        }
    }

    #[cfg(feature = "full")]
    fn stars(&self, lens: Lens, list: &mut List) {
        for (index, mark) in self.marks.iter().enumerate() {
            let (size, color) = match index % 6 {
                0 => (4, Color::Bright),
                1 | 2 => (3, Color::Detail),
                _ => (2, Color::Detail),
            };
            list.disc(lens.place(mark.at), grown(mark.age, size * DOT), color);
        }
    }
}

#[cfg(feature = "full")]
fn grown(age: u8, size: i16) -> i16 {
    crate::number::part(size, ratio(age.into(), GROWTH.into()).min(ONE))
}

/// Se un punto è dentro l'arena, e non troppo vicino al bordo.
#[cfg(feature = "full")]
fn inside(game: &Game, at: Point) -> bool {
    let arena = game.arena();
    let walls = arena.walls();
    walls
        .normals()
        .iter()
        .zip(arena.points())
        .all(|(normal, corner)| (normal.along(at - *corner) >> 14).max(MARGIN) != MARGIN)
}
