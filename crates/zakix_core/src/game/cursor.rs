//! Il cursore sul bordo, per joystick, tastiera e gamepad: dai pulsanti tenuti premuti a un [`Cut`]
//! (ADR 0004, schema A di docs/gioco.md).

use super::{Cut, Event, Events, Game};
use crate::geometry::{Dir, Offset, Point, Polygon};
use crate::number::{fraction, low};

/// I pulsanti tenuti premuti: −1, 0 o 1 per asse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Buttons {
    /// Sposta il cursore: 1 verso destra.
    pub across: i8,
    /// Inclina la mira: 1 verso l'alto.
    pub up: i8,
}

/// La mira ruota di 110° al secondo: questo è un passo.
const LEAN: Dir = Dir::raw(16_376, 524);
/// Il coseno di 80°, l'inclinazione più grande.
const LEAN_MOST: i16 = 2_845;
/// Quanto bordo fa in un passo, in 65 536-esimi di un quarto di giro: da fermo, e quanto cresce a ogni
/// passo fino a 0,3 secondi. Sono 0,1 e 0,52 giri al secondo.
const PACE: u16 = 437;
const QUICKER: u16 = 102;
const RAMP: u16 = 18;
/// Sotto questo coseno il lato è perpendicolare alla leva, e il verso resta quello di prima: 0,15.
const SIDEWAYS: i16 = 2_458;

/// Il cursore.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    at: Point,
    side: usize,
    /// Quanto è avanti sul suo lato.
    along: u16,
    /// Di quanto la mira è girata rispetto al centro.
    lean: Dir,
    /// Se gira in senso antiorario, deciso quando si è premuto.
    forward: bool,
    pressed: i8,
    held: u16,
}

impl Cursor {
    /// Il cursore nel punto del bordo più vicino a quello dato.
    #[must_use]
    pub fn new(arena: &Polygon, near: Point) -> Self {
        let mut cursor =
            Self { at: near, side: 0, along: 0, lean: Dir::RIGHT, forward: true, pressed: 0, held: 0 };
        cursor.seat(arena);
        cursor
    }

    /// Lo sposta e lo inclina secondo i pulsanti. Va chiamato a ogni passo, dopo quello della partita.
    pub fn step(&mut self, game: &Game, events: Events, buttons: Buttons) {
        if events.has(Event::Cut) {
            if let (false, Some(slice)) = (events.has(Event::NewWorld), game.slice()) {
                self.at = slice.fit.apply(self.at);
            }
            self.seat(game.arena());
        }
        self.slide(game.arena(), buttons.across.signum());
        self.tilt(game, buttons.up.signum());
    }

    /// Il taglio che partirebbe adesso. Niente se non si può fare.
    #[must_use]
    pub fn cut(&self, game: &Game) -> Option<Cut> {
        let cut = self.aimed(game.arena(), self.lean);
        game.split(cut).is_some().then_some(cut)
    }

    /// Dov'è.
    #[must_use]
    pub const fn at(&self) -> Point {
        self.at
    }

    /// Dove mira.
    #[must_use]
    pub fn aim(&self, arena: &Polygon) -> Dir {
        self.aimed(arena, self.lean).dir
    }

    /// Una mira girata di `lean` rispetto al centro dell'arena.
    fn aimed(&self, arena: &Polygon, lean: Dir) -> Cut {
        Cut { from: self.at, dir: Dir::toward(arena.middle() - self.at).0.turned(lean) }
    }

    fn slide(&mut self, arena: &Polygon, across: i8) {
        if across == 0 {
            (self.pressed, self.held) = (0, 0);
            return;
        }
        if across != self.pressed {
            let slope = Dir::toward(arena.edge(self.side)).0.x();
            if slope.abs().max(SIDEWAYS) != SIDEWAYS {
                self.forward = slope.is_positive() == across.is_positive();
            }
            (self.pressed, self.held) = (across, 0);
        }
        let mut travel = fraction(quarter(arena), PACE + QUICKER * self.held);
        self.held = (self.held + 1).min(RAMP);
        // Un passo è meno di un centesimo del bordo: non fa mai più lati di quanti ce ne sono.
        for _ in 0..arena.sides() {
            let (_, length) = Dir::toward(arena.edge(self.side));
            let room = if self.forward { length.saturating_sub(self.along) } else { self.along };
            if travel <= room {
                self.along = if self.forward { self.along + travel } else { self.along - travel };
                break;
            }
            travel -= room;
            if self.forward {
                self.side = arena.after(self.side);
                self.along = 0;
            } else {
                self.side = if self.side == 0 { arena.sides() } else { self.side } - 1;
                self.along = Dir::toward(arena.edge(self.side)).1;
            }
        }
        self.place(arena);
    }

    /// Inclina la mira, se il taglio resta possibile. Se spostandosi non lo è più, la riporta verso il
    /// centro.
    fn tilt(&mut self, game: &Game, up: i8) {
        if self.cut(game).is_none() {
            let back = if self.lean.y().is_negative() { LEAN } else { LEAN.mirrored() };
            self.lean = self.lean.turned(back);
            return;
        }
        if up == 0 {
            return;
        }
        // In alto vuol dire in alto: se si mira verso sinistra, la rotazione è quella opposta.
        let leftward = self.aimed(game.arena(), Dir::RIGHT).dir.x().is_negative();
        let lean = self.lean.turned(if up.is_positive() == leftward { LEAN.mirrored() } else { LEAN });
        if lean.x() >= LEAN_MOST && game.split(self.aimed(game.arena(), lean)).is_some() {
            self.lean = lean;
        }
    }

    /// Va nel punto del bordo più vicino a dov'era, e torna a mirare al centro.
    fn seat(&mut self, arena: &Polygon) {
        let was = self.at;
        let mut nearest = u32::MAX;
        for side in 0..arena.sides() {
            let (dir, length) = Dir::toward(arena.edge(side));
            let reach = dir.along(was - arena.points()[side]).clamp(0, i32::from(length) << 14);
            let along = low((reach >> 14).cast_unsigned());
            let distance = (was - point(arena, side, dir, along)).squared();
            if distance < nearest {
                nearest = distance;
                (self.side, self.along) = (side, along);
            }
        }
        self.lean = Dir::RIGHT;
        self.place(arena);
    }

    fn place(&mut self, arena: &Polygon) {
        self.at = point(arena, self.side, Dir::toward(arena.edge(self.side)).0, self.along);
    }
}

/// Un punto di un lato. Ci si arriva in due metà, che stanno in 16 bit.
fn point(arena: &Polygon, side: usize, dir: Dir, along: u16) -> Point {
    let half: Offset = dir.times((along / 2).cast_signed());
    arena.points()[side] + half + half
}

/// Un quarto del bordo, che sta in 16 bit.
fn quarter(arena: &Polygon) -> u16 {
    let around: u32 = (0..arena.sides()).map(|side| u32::from(Dir::toward(arena.edge(side)).1)).sum();
    low(around / 4)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{FREE, Rules, WORLDS};
    use crate::{Random, reference::Reference};

    const RIGHT: Buttons = Buttons { across: 1, up: 0 };
    const LEFT: Buttons = Buttons { across: -1, up: 0 };
    const UP: Buttons = Buttons { across: 0, up: 1 };
    const DOWN: Buttons = Buttons { across: 0, up: -1 };
    const NONE: Buttons = Buttons { across: 0, up: 0 };

    fn game() -> Game {
        Game::new(Rules::default(), FREE, 2_027).unwrap()
    }

    fn bottom(game: &Game) -> Cursor {
        Cursor::new(game.arena(), Point::new(0, -16_000))
    }

    /// Quanto è lontano dal bordo.
    fn off_the_edge(cursor: &Cursor, arena: &Polygon) -> i32 {
        let walls = arena.walls();
        (walls.normals().iter().zip(arena.points()))
            .map(|(normal, corner)| normal.along(cursor.at() - *corner) >> 14)
            .min()
            .unwrap()
            .abs()
    }

    #[test]
    fn given_a_new_cursor_then_it_is_on_the_edge_and_aims_at_the_middle() {
        let game = game();
        let cursor = bottom(&game);

        assert!(off_the_edge(&cursor, game.arena()) <= 2);
        assert!(cursor.at().y() < -10_000);
        assert!(cursor.aim(game.arena()).cosine(Dir::RIGHT.left()) > 14_000);
        assert_eq!(cursor.cut(&game).unwrap(), Cut { from: cursor.at(), dir: cursor.aim(game.arena()) });
    }

    #[test]
    fn given_right_or_left_held_then_it_moves_that_way_on_the_screen() {
        let game = game();
        for near in [Point::new(0, -16_000), Point::new(0, 16_000)] {
            for (buttons, sign) in [(RIGHT, 1), (LEFT, -1)] {
                let mut cursor = Cursor::new(game.arena(), near);
                let before = cursor.at().x();

                for _ in 0..10 {
                    cursor.step(&game, Events::NONE, buttons);
                }

                assert!((cursor.at().x() - before) * sign > 800, "{near:?} {buttons:?} {cursor:?}");
                assert!(off_the_edge(&cursor, game.arena()) <= 2);
            }
        }
    }

    #[test]
    fn given_a_direction_held_then_it_goes_all_the_way_round_without_turning_back() {
        let game = game();
        for (buttons, forward) in [(RIGHT, true), (LEFT, false)] {
            let mut cursor = bottom(&game);
            let start = cursor.side;
            let mut visited = std::vec![start];
            for _ in 0..150 {
                cursor.step(&game, Events::NONE, buttons);
                if *visited.last().unwrap() != cursor.side {
                    visited.push(cursor.side);
                }
            }

            let sides = game.arena().sides();
            let step = if forward { 1 } else { sides - 1 };
            for (count, side) in visited.iter().enumerate() {
                assert_eq!(*side, (start + count * step) % sides);
            }
            assert!(visited.len() > sides, "{visited:?}");
        }
    }

    #[test]
    fn given_a_direction_held_then_it_speeds_up_from_a_tenth_to_half_a_turn_a_second() {
        let game = game();
        let whole = f64::from(quarter(game.arena())) * 4.0;
        let mut cursor = bottom(&game);
        // Quanto bordo ha fatto dal primo vertice.
        let around = |cursor: &Cursor| {
            let before = (0..cursor.side).map(|side| f64::from(Dir::toward(game.arena().edge(side)).1));
            before.sum::<f64>() + f64::from(cursor.along)
        };
        let paces: std::vec::Vec<f64> = (0..200)
            .map(|_| {
                let before = around(&cursor);
                cursor.step(&game, Events::NONE, RIGHT);
                (around(&cursor) - before).rem_euclid(whole) * 60.0 / whole
            })
            .collect();

        assert!((paces[0] - 0.1).abs() < 0.005, "{paces:?}");
        assert!(paces[..19].windows(2).all(|two| two[1] > two[0]), "{paces:?}");
        // Anche girando gli angoli.
        assert!(paces[18..].iter().all(|pace| (pace - 0.52).abs() < 0.005), "{paces:?}");
    }

    #[test]
    fn given_two_sides_at_the_same_distance_then_it_sits_on_the_first() {
        let square = Polygon::regular(4, Dir::toward(Offset { x: 1, y: 1 }).0, Dir::RIGHT.left());

        assert_eq!(Cursor::new(&square, Point::ORIGIN).side, 0);
    }

    #[test]
    fn given_a_pause_then_it_starts_slowly_again() {
        let game = game();
        let mut cursor = bottom(&game);
        for _ in 0..10 {
            cursor.step(&game, Events::NONE, RIGHT);
        }
        cursor.step(&game, Events::NONE, NONE);
        let before = cursor;

        cursor.step(&game, Events::NONE, RIGHT);

        let mut fresh = Cursor::new(game.arena(), before.at());
        fresh.step(&game, Events::NONE, RIGHT);
        assert_eq!(cursor.held, 1);
        assert!(cursor.at().x().abs_diff(fresh.at().x()) <= 2);
    }

    #[test]
    fn given_an_upright_side_when_pressing_across_then_it_keeps_the_way_it_had() {
        let square = Polygon::regular(4, Dir::toward(Offset { x: 1, y: 1 }).0, Dir::RIGHT.left());
        for forward in [true, false] {
            let mut cursor = Cursor::new(&square, Point::new(16_000, 0));
            cursor.forward = forward;
            let before = cursor.at().y();

            cursor.slide(&square, 1);

            assert_eq!(cursor.at().y() > before, forward);
        }
    }

    #[test]
    fn given_up_or_down_held_then_the_aim_turns_that_way_from_both_sides() {
        let game = game();
        for near in [Point::new(-16_000, 0), Point::new(16_000, 0)] {
            for (buttons, sign) in [(UP, 1), (DOWN, -1)] {
                let mut cursor = Cursor::new(game.arena(), near);
                let before = cursor.aim(game.arena());

                for _ in 0..30 {
                    cursor.step(&game, Events::NONE, buttons);
                }

                let after = cursor.aim(game.arena());
                assert!((after.y() - before.y()) * sign > 5_000, "{near:?} {buttons:?}");
                // Mezzo secondo: 55 gradi.
                let turned = f64::from(before.cosine(after)) / 16_384.0;
                assert!((turned.acos().to_degrees() - 55.0).abs() < 1.0, "{}", turned.acos().to_degrees());
            }
        }
    }

    #[test]
    fn given_up_held_for_long_then_the_aim_stops_at_eighty_degrees_or_before_leaving_the_arena() {
        let game = game();
        for x in -15..=15 {
            let mut cursor = Cursor::new(game.arena(), Point::new(x * 1_000, -16_000));
            for _ in 0..80 {
                cursor.step(&game, Events::NONE, UP);
                assert!(cursor.cut(&game).is_some());
            }
            assert!(cursor.lean.x() >= LEAN_MOST && cursor.lean.x() < 15_000, "{cursor:?}");
        }
    }

    #[test]
    fn given_a_leaning_aim_when_moving_makes_it_impossible_then_it_goes_back_toward_the_middle() {
        let game = game();
        for (buttons, across) in [(UP, 1), (UP, -1), (DOWN, 1), (DOWN, -1)] {
            let mut cursor = bottom(&game);
            for _ in 0..80 {
                cursor.step(&game, Events::NONE, buttons);
            }
            let (mut missing, mut longest) = (0, 0);
            for _ in 0..300 {
                cursor.step(&game, Events::NONE, Buttons { across, up: 0 });
                missing = if cursor.cut(&game).is_some() { 0 } else { missing + 1 };
                longest = longest.max(missing);
            }
            assert!(longest < 25, "{longest}");
        }
    }

    #[test]
    fn given_any_arena_met_in_twenty_thousand_steps_then_the_cut_is_possible_or_there_is_none() {
        let mut game = Game::new(Rules::default(), WORLDS, 77).unwrap();
        let mut player = Reference::new(WORLDS).unwrap();
        let mut random = Random::new(4);
        let mut cursor = bottom(&game);
        let (mut buttons, mut possible, mut cuts) = (NONE, 0, 0);
        for step in 0..20_000 {
            let asked = if step % 90 == 0 { cursor.cut(&game) } else { player.cut() };
            let events = game.step(asked);
            cuts += u32::from(events.has(Event::Cut));
            if step % 15 == 0 {
                let mut lever = || [-1, 0, 1][usize::from(random.below(3))];
                buttons = Buttons { across: lever(), up: lever() };
            }
            cursor.step(&game, events, buttons);

            assert!(off_the_edge(&cursor, game.arena()) <= 3, "passo {step}: {cursor:?}");
            assert!(cursor.lean.x() >= LEAN_MOST - 1);
            if let Some(cut) = cursor.cut(&game) {
                possible += 1;
                assert!(game.split(cut).is_some());
            }
            if events.has(Event::Cut) {
                let centred = Cursor::new(game.arena(), cursor.at());
                assert!(centred.cut(&game).is_some(), "passo {step}: {centred:?} {:?}", game.arena());
            }
        }
        assert!(possible > 19_000 && cuts > 100, "{possible} {cuts}");
    }

    #[test]
    fn given_a_finished_cut_then_it_sits_where_it_was_and_aims_at_the_middle() {
        let mut game = game();
        let mut cursor = bottom(&game);
        for _ in 0..10 {
            cursor.step(&game, Events::NONE, UP);
        }
        let aside = Cut { from: Point::new(11_000, 0), dir: Dir::RIGHT.left() };
        game.step(Some(aside));
        let events = (0..4_000).map(|_| game.step(None)).find(|events| events.has(Event::Cut)).unwrap();
        let expected = game.slice().unwrap().fit.apply(cursor.at());

        cursor.step(&game, events, NONE);

        assert!((cursor.at() - expected).squared() <= 9, "{cursor:?} {expected:?}");
        assert_eq!(cursor.lean, Dir::RIGHT);
    }

    #[test]
    fn given_a_new_world_then_it_sits_on_the_new_edge() {
        let mut game = Game::new(Rules { goal: 1, ..Rules::default() }, FREE, 2_027).unwrap();
        let mut cursor = bottom(&game);
        game.step(Some(Cut { from: Point::new(11_000, 0), dir: Dir::RIGHT.left() }));
        let events = (0..4_000).map(|_| game.step(None)).find(|events| events.has(Event::NewWorld)).unwrap();
        let expected = Cursor::new(game.arena(), cursor.at());

        cursor.step(&game, events, NONE);

        assert_eq!(cursor.at(), expected.at());
    }
}
