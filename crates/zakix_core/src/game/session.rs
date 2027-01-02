//! I modi di gioco: il tempo, i punti, e quando finisce (docs/gioco.md, "Modi").

use super::{Cut, Event, Events, FREE, Game, Rules, RulesError, WORLDS};

/// Un modo di gioco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Contro il tempo; se la lama si spezza se ne perde un po'.
    Tension,
    /// Come [`Mode::Tension`], con la stessa partita per tutti: solo i mondi di ogni edizione.
    Daily,
    /// Senza tempo; se la lama si spezza si perde solo il taglio.
    Flow,
}

/// Con che cosa si è dato un taglio: la sfida del giorno ha due tabelle (ADR 0004).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hand {
    /// Joystick, tastiera o gamepad, con il cursore sul bordo.
    Cursor,
    /// Dito o mouse. Basta un taglio così, e la partita conta qui: si mira meglio.
    Pointer,
}

/// Una partita in un modo di gioco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Session {
    game: Game,
    mode: Mode,
    left: u16,
    score: u32,
    cuts: u16,
    hand: Hand,
    started: bool,
    over: bool,
}

impl Session {
    /// Una partita nuova. Il seme della sfida del giorno è [`Session::day`].
    ///
    /// # Errors
    ///
    /// Le regole non stanno insieme.
    pub fn new(rules: Rules, mode: Mode, seed: u32) -> Result<Self, RulesError> {
        let worlds = if mode == Mode::Daily { FREE } else { WORLDS };
        let game = Game::new(rules, worlds, seed)?;
        Ok(Self {
            game,
            mode,
            left: rules.time,
            score: 0,
            cuts: 0,
            hand: Hand::Cursor,
            started: false,
            over: false,
        })
    }

    /// Il seme di un giorno: la data UTC come numero, anno, mese e giorno.
    #[must_use]
    pub const fn day(year: u16, month: u8, day: u8) -> u32 {
        year as u32 * 10_000 + month as u32 * 100 + day as u32
    }

    /// Avanza di un passo; `hand` dice da dove viene il taglio. A partita finita non succede più niente.
    pub fn step(&mut self, cut: Option<Cut>, hand: Hand) -> Events {
        if self.over {
            return Events::NONE;
        }
        let mut events = self.game.step(cut);
        if events.has(Event::Launched) {
            self.started = true;
            if hand == Hand::Pointer {
                self.hand = hand;
            }
        }
        if let (true, Some(slice)) = (events.has(Event::Cut), self.game.slice()) {
            self.score = self.score.saturating_add(u32::from(slice.points));
            self.cuts = self.cuts.saturating_add(1);
        }
        if self.mode != Mode::Flow {
            if events.has(Event::NewWorld) {
                self.left = self.left.saturating_add(self.game.rules().world_time);
            }
            self.left -= u16::from(self.started);
            if events.has(Event::Broken) {
                self.left = self.left.saturating_sub(self.game.rules().broken_time);
            }
            self.over = self.left == 0;
            if self.over {
                events.add(Event::Over);
            }
        }
        events
    }

    /// L'arena e chi ci sta dentro.
    #[must_use]
    pub const fn game(&self) -> &Game {
        &self.game
    }

    /// Il modo.
    #[must_use]
    pub const fn mode(&self) -> Mode {
        self.mode
    }

    /// I passi che restano. Nel modo senza tempo non cambia mai.
    #[must_use]
    pub const fn left(&self) -> u16 {
        self.left
    }

    /// I secondi che restano, arrotondati per eccesso.
    #[must_use]
    pub const fn seconds(&self) -> u16 {
        self.left.div_ceil(60)
    }

    /// I punti.
    #[must_use]
    pub const fn score(&self) -> u32 {
        self.score
    }

    /// I tagli riusciti.
    #[must_use]
    pub const fn cuts(&self) -> u16 {
        self.cuts
    }

    /// In quale tabella va la partita.
    #[must_use]
    pub const fn hand(&self) -> Hand {
        self.hand
    }

    /// Se il primo taglio è partito, e con lui il tempo.
    #[must_use]
    pub const fn started(&self) -> bool {
        self.started
    }

    /// Se la partita è finita.
    #[must_use]
    pub const fn over(&self) -> bool {
        self.over
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{Dir, Point};
    use crate::reference::Reference;

    fn session(mode: Mode) -> Session {
        Session::new(Rules::default(), mode, 2_027).unwrap()
    }

    /// Un taglio lontano dall'inquilino, che è ancora al centro.
    fn safe() -> Cut {
        Cut { from: Point::new(11_000, 0), dir: Dir::RIGHT.left() }
    }

    /// Un taglio addosso all'inquilino.
    fn reckless(session: &Session) -> Cut {
        let tenant = session.game().tenant();
        Cut { from: tenant.at(), dir: tenant.heading() }
    }

    fn until(session: &mut Session, wanted: Event) -> Events {
        (0..4_000)
            .map(|_| session.step(None, Hand::Cursor))
            .find(|events| events.has(wanted))
            .expect("prima o poi succede")
    }

    #[test]
    fn given_impossible_rules_when_starting_then_there_is_no_session() {
        let rules = Rules { time: 0, ..Rules::default() };

        assert_eq!(Session::new(rules, Mode::Flow, 1).unwrap_err(), RulesError::Time);
    }

    #[test]
    fn given_tension_then_the_time_starts_with_the_first_cut() {
        let mut session = session(Mode::Tension);
        for _ in 0..100 {
            session.step(None, Hand::Cursor);
        }
        assert_eq!((session.left(), session.seconds(), session.started()), (3_600, 60, false));
        assert_eq!((session.mode(), session.score(), session.cuts()), (Mode::Tension, 0, 0));

        session = self::session(Mode::Tension);
        session.step(Some(safe()), Hand::Cursor);
        assert_eq!((session.left(), session.seconds(), session.started()), (3_599, 60, true));
        for _ in 0..59 {
            session.step(None, Hand::Cursor);
        }
        assert_eq!((session.left(), session.seconds()), (3_540, 59));
    }

    #[test]
    fn given_a_finished_cut_then_its_points_and_the_cut_are_counted() {
        let mut session = session(Mode::Tension);
        session.step(Some(safe()), Hand::Cursor);

        until(&mut session, Event::Cut);

        let points = session.game().slice().unwrap().points;
        assert!(points > 0);
        assert_eq!((session.score(), session.cuts()), (u32::from(points), 1));
        session.step(None, Hand::Cursor);
        assert_eq!((session.score(), session.cuts()), (u32::from(points), 1));
    }

    #[test]
    fn given_tension_when_the_time_runs_out_then_the_game_is_over_and_nothing_happens_any_more() {
        for mode in [Mode::Tension, Mode::Daily] {
            let mut session = session(mode);
            session.step(Some(safe()), Hand::Cursor);

            until(&mut session, Event::Over);

            assert!(session.over() && session.left() == 0);
            let end = session;
            assert_eq!(session.step(Some(safe()), Hand::Cursor), Events::NONE);
            assert_eq!(session, end);
        }
    }

    #[test]
    fn given_tension_when_the_blade_breaks_then_it_costs_five_seconds_and_the_game_goes_on() {
        for mode in [Mode::Tension, Mode::Daily] {
            let mut session = session(mode);
            let cut = reckless(&session);
            session.step(Some(cut), Hand::Cursor);
            let steps = (2..200).find(|_| session.step(None, Hand::Cursor).has(Event::Broken)).unwrap();

            assert_eq!((session.left(), session.cuts()), (3_600 - steps - 300, 0));
            assert!(!session.over());
            session.step(None, Hand::Cursor);
            assert_eq!(session.left(), 3_600 - steps - 301);
        }
    }

    #[test]
    fn given_less_than_five_seconds_when_the_blade_breaks_then_the_game_is_over() {
        let rules = Rules { time: 250, ..Rules::default() };
        let mut session = Session::new(rules, Mode::Tension, 2_027).unwrap();
        let cut = reckless(&session);
        session.step(Some(cut), Hand::Cursor);

        let events = until(&mut session, Event::Broken);

        assert!(events.has(Event::Over) && session.over());
        assert_eq!(session.left(), 0);
    }

    #[test]
    fn given_flow_when_the_blade_breaks_then_only_the_cut_is_lost_and_time_does_not_pass() {
        let mut session = session(Mode::Flow);
        let cut = reckless(&session);
        session.step(Some(cut), Hand::Cursor);

        let events = until(&mut session, Event::Broken);

        assert!(!events.has(Event::Over) && !session.over());
        assert_eq!((session.left(), session.cuts()), (3_600, 0));
    }

    #[test]
    fn given_a_finished_world_then_tension_gives_five_seconds_and_flow_nothing() {
        for (mode, left) in [(Mode::Tension, 300), (Mode::Flow, 0)] {
            let rules = Rules { goal: 1, ..Rules::default() };
            let mut session = Session::new(rules, mode, 2_027).unwrap();
            session.step(Some(safe()), Hand::Cursor);
            let steps = (2..3_000).find(|_| session.step(None, Hand::Cursor).has(Event::NewWorld)).unwrap();

            let passed = if mode == Mode::Flow { 0 } else { steps };
            assert_eq!(session.left(), 3_600 + left - passed);
        }
    }

    #[test]
    fn given_one_cut_with_the_pointer_then_the_game_counts_as_a_pointer_one() {
        let mut session = session(Mode::Daily);
        // Non basta toccare lo schermo: il taglio deve partire.
        session.step(None, Hand::Pointer);
        session.step(Some(safe()), Hand::Cursor);
        assert_eq!(session.hand(), Hand::Cursor);
        until(&mut session, Event::Cut);

        session.step(Some(safe()), Hand::Pointer);
        assert_eq!(session.hand(), Hand::Pointer);
        until(&mut session, Event::Cut);
        session.step(Some(safe()), Hand::Cursor);

        assert_eq!(session.hand(), Hand::Pointer);
    }

    #[test]
    fn given_a_date_then_the_seed_of_the_day_is_its_digits() {
        assert_eq!(Session::day(2_027, 1, 2), 20_270_102);
    }

    #[test]
    fn given_the_daily_challenge_then_it_stays_in_the_worlds_of_every_edition() {
        let daily = Session::new(Rules::default(), Mode::Daily, Session::day(2_027, 1, 1)).unwrap();
        let flow = Session::new(Rules::default(), Mode::Flow, Session::day(2_027, 1, 1)).unwrap();

        assert_eq!(daily.game().world(), flow.game().world());
        assert_eq!(daily.game(), &Game::new(Rules::default(), FREE, 20_270_101).unwrap());
    }

    #[test]
    fn given_ten_seeds_when_playing_twenty_thousand_steps_then_score_and_cuts_are_the_sums() {
        for seed in 0..10 {
            let mut session = Session::new(Rules::default(), Mode::Flow, seed).unwrap();
            let mut player = Reference::new(FREE).unwrap();
            let (mut score, mut cuts) = (0, 0);
            for _ in 0..20_000 {
                if session.step(player.cut(), Hand::Cursor).has(Event::Cut) {
                    score += u32::from(session.game().slice().unwrap().points);
                    cuts += 1;
                }
            }
            assert_eq!((session.score(), session.cuts()), (score, cuts));
            assert!(cuts > 50);
        }
    }
}
