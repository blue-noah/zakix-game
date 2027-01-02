//! La partita di chi gioca: i comandi entrano, i quadri escono.

use zakix_core::game::{Buttons, Cursor, Cut, Event, Events, Hand, Mode, Rules, Session};
use zakix_core::geometry::{LIMIT, Point};
use zakix_scene::{Aim, Board, Language, List, Scene, View};

use crate::clock::Clock;
use crate::records::Records;

/// Una data UTC, per la sfida del giorno.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Day {
    /// L'anno.
    pub year: u16,
    /// Il mese, da 1.
    pub month: u8,
    /// Il giorno, da 1.
    pub day: u8,
}

impl Day {
    /// La data di un istante, dai secondi passati dal 1970.
    #[must_use]
    pub fn of(seconds: u64) -> Self {
        // L'algoritmo di Howard Hinnant: gli anni cominciano a marzo, così il giorno in più è l'ultimo.
        let days = seconds / 86_400 + 719_468;
        let (era, day) = (days / 146_097, days % 146_097);
        let year = (day - day / 1_460 + day / 36_524 - day / 146_096) / 365;
        let day = day - (365 * year + year / 4 - year / 100);
        let month = (5 * day + 2) / 153;
        let day = day - (153 * month + 2) / 5 + 1;
        let next = month >= 10;
        let byte = |value: u64| u8::try_from(value).unwrap_or(1);
        Self {
            year: u16::try_from(year + era * 400 + u64::from(next)).unwrap_or(u16::MAX),
            month: byte(if next { month - 9 } else { month + 3 }),
            day: byte(day),
        }
    }

    fn seed(self) -> u32 {
        Session::day(self.year, self.month, self.day)
    }
}

/// Ciò che si sa all'avvio.
#[derive(Debug, Clone, Copy)]
pub struct Setup {
    /// Lo schermo.
    pub view: View,
    /// La lingua dei testi.
    pub language: Language,
    /// Se il sistema chiede meno movimento.
    pub calm: bool,
    /// Il giorno, in UTC.
    pub day: Day,
    /// Un numero sempre diverso: da lì viene il caso delle partite.
    pub seed: u32,
}

/// I pulsanti che si tengono premuti.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// A sinistra.
    Left,
    /// A destra.
    Right,
    /// In alto.
    Up,
    /// In basso.
    Down,
}

/// Una partita giocata da qualcuno.
#[derive(Debug, Clone)]
pub struct Player {
    setup: Setup,
    session: Session,
    scene: Scene,
    cursor: Cursor,
    clock: Clock,
    records: Records,
    /// Il record prima di questa partita.
    best: u32,
    paused: bool,
    held: [bool; 4],
    /// Con che cosa si sta giocando adesso, se si è già capito.
    hand: Option<Hand>,
    drag: Option<[(i16, i16); 2]>,
    cut: Option<Cut>,
    saved: String,
}

impl Player {
    /// Comincia, nel modo dell'ultima volta. `saved` è ciò che ha dato [`Player::save`], o niente.
    ///
    /// # Panics
    ///
    /// Mai: le regole di default stanno insieme, e lo prova un test del core.
    #[must_use]
    pub fn new(setup: Setup, saved: &str) -> Self {
        let records = Records::read(saved);
        let (session, scene, cursor) = start(&setup, records.mode);
        let mut player = Self {
            setup,
            session,
            scene,
            cursor,
            clock: Clock::default(),
            best: 0,
            paused: false,
            held: [false; 4],
            hand: None,
            drag: None,
            cut: None,
            saved: records.write(),
            records,
        };
        player.again();
        player
    }

    /// Una partita nuova, nello stesso modo.
    pub fn again(&mut self) {
        self.setup.seed = self.setup.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.session, self.scene, self.cursor) = start(&self.setup, self.records.mode);
        (self.paused, self.drag, self.cut) = (false, None, None);
        self.best = self.record();
    }

    /// Cambia modo, e ricomincia.
    pub fn play(&mut self, mode: Mode) {
        self.records.mode = mode;
        self.again();
    }

    fn record(&self) -> u32 {
        let hand = self.hand.unwrap_or(Hand::Pointer);
        self.records.best(self.session.mode(), self.setup.day.seed(), hand)
    }

    /// Il giorno è cambiato: vale dalla prossima sfida.
    pub fn today(&mut self, day: Day) {
        self.setup.day = day;
    }

    /// Lo schermo ha cambiato misura.
    pub fn resize(&mut self, view: View) {
        if view != self.setup.view {
            self.setup.view = view;
            self.scene.resize(&self.session, view);
        }
    }

    /// Ferma la partita, o la fa continuare. I pulsanti premuti si dimenticano.
    pub fn pause(&mut self, paused: bool) {
        self.paused = paused && !self.session.over();
        (self.held, self.drag) = ([false; 4], None);
    }

    /// Accende o spegne il suono.
    pub fn sound(&mut self, on: bool) {
        self.records.sound = on;
    }

    /// Un dito o il mouse si appoggia, in punti dello schermo.
    pub fn press(&mut self, x: i16, y: i16) {
        self.hand = Some(Hand::Pointer);
        if !self.resume() {
            self.drag = Some([(x, y); 2]);
        }
    }

    /// Si sposta.
    pub fn slide(&mut self, x: i16, y: i16) {
        if let Some([_, to]) = &mut self.drag {
            *to = (x, y);
        }
    }

    /// Si alza: se ha fatto abbastanza strada è un taglio.
    pub fn release(&mut self) {
        if let Some([from, to]) = self.drag.take() {
            self.cut = self.scene.drag(&self.session, from, to);
        }
    }

    /// Il gesto è stato interrotto dal sistema.
    pub fn cancel(&mut self) {
        self.drag = None;
    }

    /// Un pulsante si preme o si lascia.
    pub fn hold(&mut self, button: Button, down: bool) {
        self.held[button as usize] = down;
        if down {
            self.hand = Some(Hand::Cursor);
        }
    }

    /// Il pulsante del taglio, con il cursore.
    pub fn strike(&mut self) {
        // Il primo tocco fa vedere il cursore: nessuno taglia senza aver visto dove.
        let seen = self.hand.replace(Hand::Cursor) == Some(Hand::Cursor);
        if !self.resume() && seen {
            self.cut = self.cursor.cut(self.session.game());
        }
    }

    /// Un comando a partita ferma o finita la fa continuare o ricominciare, e non fa altro.
    fn resume(&mut self) -> bool {
        let asleep = self.paused;
        self.paused = false;
        let ready = self.scene.card(&self.session);
        if ready {
            self.again();
        }
        asleep || self.session.over() || ready
    }

    /// Passano tanti microsecondi. Di ogni passo in cui succede qualcosa si avverte `heard`.
    pub fn advance(&mut self, micros: u32, heard: &mut dyn FnMut(&Session, Events)) {
        if self.paused {
            return;
        }
        for _ in 0..self.clock.pass(micros) {
            let hand = self.hand.unwrap_or(Hand::Pointer);
            let events = self.session.step(self.cut.take(), hand);
            self.scene.step(&self.session, events);
            let axis = |back: Button, ahead: Button| {
                i8::from(self.held[ahead as usize]) - i8::from(self.held[back as usize])
            };
            let buttons =
                Buttons { across: axis(Button::Left, Button::Right), up: axis(Button::Down, Button::Up) };
            self.cursor.step(self.session.game(), events, buttons);
            if events != Events::NONE {
                heard(&self.session, events);
            }
            let flowing = self.session.mode() == Mode::Flow && events.has(Event::Cut);
            if flowing || events.has(Event::Over) {
                if self.session.mode() == Mode::Daily {
                    // Il record da battere è quello della mano con cui si è giocato.
                    let day = self.setup.day.seed();
                    self.best = self.records.best(Mode::Daily, day, self.session.hand());
                }
                let (mode, hand, score) = (self.session.mode(), self.session.hand(), self.session.score());
                self.records.add(mode, self.setup.day.seed(), hand, score);
            }
        }
    }

    /// Scrive il quadro di questo momento.
    pub fn draw(&self, list: &mut List) {
        let aim = match (self.hand, self.drag) {
            (_, Some([from, to])) => {
                self.scene.drag(&self.session, from, to).map_or(Aim::Nothing, Aim::Pointer)
            }
            (Some(Hand::Cursor), None) => {
                self.cursor.cut(self.session.game()).map_or(Aim::Nothing, Aim::Cursor)
            }
            _ => Aim::Nothing,
        };
        let board = Board { language: self.setup.language, best: self.best, paused: self.paused };
        self.scene.draw(&self.session, board, aim, self.clock.moment(), list);
    }

    /// Ciò che c'è da salvare, se è cambiato dall'ultima volta.
    pub fn save(&mut self) -> Option<&str> {
        let text = self.records.write();
        if text == self.saved {
            return None;
        }
        self.saved = text;
        Some(&self.saved)
    }

    /// Dov'è il cursore, se si gioca con quello.
    #[must_use]
    pub fn cursor(&self) -> Option<Point> {
        (self.hand == Some(Hand::Cursor)).then(|| self.cursor.at())
    }

    /// La partita.
    #[must_use]
    pub const fn session(&self) -> &Session {
        &self.session
    }

    /// I record e le scelte.
    #[must_use]
    pub const fn records(&self) -> &Records {
        &self.records
    }

    /// Se è ferma.
    #[must_use]
    pub const fn paused(&self) -> bool {
        self.paused
    }
}

fn start(setup: &Setup, mode: Mode) -> (Session, Scene, Cursor) {
    let seed = if mode == Mode::Daily { setup.day.seed() } else { setup.seed };
    let session = Session::new(Rules::default(), mode, seed).expect("le regole di default vanno bene");
    let scene = Scene::new(&session, setup.view, setup.calm);
    let arena = session.game().arena();
    // Il cursore comincia in basso, dove sono le mani.
    let low = Point::new(0, -LIMIT);
    (session, scene, Cursor::new(arena, low))
}

#[cfg(test)]
mod tests {
    use super::*;
    use zakix_scene::Shape;

    const DAY: Day = Day { year: 2027, month: 1, day: 2 };

    fn player(saved: &str) -> Player {
        let view = View::new(375, 740);
        Player::new(Setup { view, language: Language::Italian, calm: false, day: DAY, seed: 5 }, saved)
    }

    /// Fa passare dei passi, e dice che cosa è successo.
    fn pass(player: &mut Player, steps: u32) -> Vec<Events> {
        let mut heard = Vec::new();
        for _ in 0..steps {
            player.advance(16_667, &mut |_, events| heard.push(events));
        }
        heard
    }

    fn shapes(player: &Player) -> Vec<Shape> {
        let mut list = List::new();
        player.draw(&mut list);
        list.shapes().to_vec()
    }

    /// Un trascinamento verticale sulla sinistra dell'arena.
    fn drag(player: &mut Player) {
        player.press(60, 600);
        player.slide(60, 200);
        player.release();
    }

    /// Gioca male finché la partita non finisce e la scheda appare.
    fn lose(player: &mut Player) {
        for _ in 0..400 {
            if player.session().over() {
                break;
            }
            drag(player);
            pass(player, 20);
        }
        assert!(player.session().over());
        pass(player, 70);
    }

    #[test]
    fn given_some_instants_then_their_days_are_right() {
        for (seconds, year, month, day) in [
            (0, 1970, 1, 1),
            (951_782_400, 2000, 2, 29),
            (951_868_800, 2000, 3, 1),
            (1_798_848_000 - 1, 2027, 1, 1),
            (1_798_848_000, 2027, 1, 2),
            (1_830_211_200, 2027, 12, 31),
        ] {
            assert_eq!(Day::of(seconds), Day { year, month, day }, "{seconds}");
        }
    }

    #[test]
    fn given_a_drag_then_it_is_a_cut_and_a_short_one_is_not() {
        let mut player = player("");
        pass(&mut player, 30);
        player.press(60, 600);
        player.slide(66, 606);
        player.release();
        assert_eq!(pass(&mut player, 2), []);

        drag(&mut player);
        assert!(pass(&mut player, 1)[0].has(Event::Launched));
        assert_eq!(player.session().hand(), Hand::Pointer);
    }

    #[test]
    fn given_a_drag_when_it_is_interrupted_then_nothing_happens() {
        let mut player = player("");
        pass(&mut player, 30);
        player.press(60, 600);
        player.slide(60, 200);
        let aiming = shapes(&player).len();
        player.cancel();
        player.slide(60, 100);
        player.release();

        assert!(shapes(&player).len() < aiming, "la mira si vedeva");
        assert_eq!(pass(&mut player, 2), []);
    }

    #[test]
    fn given_the_keys_then_the_cursor_appears_moves_and_cuts() {
        let mut player = player("");
        pass(&mut player, 30);
        let without = shapes(&player).len();
        assert_eq!(player.cursor(), None);
        player.strike();
        assert_eq!(pass(&mut player, 1), [], "il primo lo fa solo vedere");
        assert!(shapes(&player).len() > without);

        let before = player.cursor().unwrap();
        player.hold(Button::Right, true);
        pass(&mut player, 20);
        player.hold(Button::Right, false);
        assert_ne!(player.cursor(), Some(before));
        player.hold(Button::Up, true);
        let aim = player.cursor.aim(player.session().game().arena());
        pass(&mut player, 10);
        assert_ne!(player.cursor.aim(player.session().game().arena()), aim);

        player.strike();
        assert!(pass(&mut player, 1)[0].has(Event::Launched));
        assert_eq!(player.session().hand(), Hand::Cursor);
    }

    #[test]
    fn given_a_pause_then_time_stops_and_any_command_only_ends_it() {
        for resume in [|player: &mut Player| player.press(60, 600), Player::strike] {
            let mut player = player("");
            player.hold(Button::Left, true);
            player.pause(true);
            let before = *player.session();
            pass(&mut player, 30);
            assert!(player.paused() && *player.session() == before);

            resume(&mut player);
            player.slide(60, 200);
            player.release();

            assert!(!player.paused() && player.held == [false; 4]);
            assert_eq!(pass(&mut player, 1), []);
            assert_ne!(*player.session(), before);
        }
    }

    #[test]
    fn given_a_lost_game_then_a_touch_starts_another_but_only_when_the_card_is_there() {
        let mut player = player("");
        for _ in 0..400 {
            drag(&mut player);
            if pass(&mut player, 20).iter().any(|events| events.has(Event::Over)) {
                break;
            }
        }
        player.pause(true);
        assert!(!player.paused(), "una partita finita non si ferma");
        player.press(1, 1);
        assert!(player.session().over());
        pass(&mut player, 70);
        player.strike();

        assert!(!player.session().over() && !player.session().started());
        assert_eq!(pass(&mut player, 1), [], "il tocco non è anche un taglio");
    }

    #[test]
    fn given_a_finished_game_then_its_score_is_saved_once_and_comes_back() {
        let mut first = player("");
        assert_eq!(first.save(), None);
        lose(&mut first);
        let score = first.session().score();
        assert!(score > 0);
        let saved = first.save().unwrap().to_owned();
        assert_eq!(first.save(), None);

        let second = player(&saved);
        assert_eq!(second.best, score);
        assert_eq!(second.records().best(Mode::Tension, 0, Hand::Pointer), score);
    }

    #[test]
    fn given_the_daily_challenge_then_it_is_the_same_for_everybody_and_has_two_tables() {
        let mut one = player("");
        one.play(Mode::Daily);
        let mut other = player(one.save().unwrap());
        assert_eq!((one.session(), other.session().mode()), (other.session(), Mode::Daily));

        lose(&mut other);
        let day = Session::day(2027, 1, 2);
        let score = other.session().score();
        assert_eq!(other.records().daily(day, Hand::Pointer), [score]);
        assert_eq!(other.records().daily(day, Hand::Cursor), []);

        other.today(Day { day: 3, ..DAY });
        other.again();
        assert_ne!(one.session(), other.session());
        assert_eq!(other.best, 0);
    }

    #[test]
    fn given_flow_then_the_record_grows_with_every_cut() {
        let mut player = player("");
        player.play(Mode::Flow);
        pass(&mut player, 30);
        for _ in 0..40 {
            drag(&mut player);
            pass(&mut player, 40);
        }

        assert!(player.session().cuts() > 0);
        assert_eq!(player.records().best(Mode::Flow, 0, Hand::Pointer), player.session().score());
    }

    #[test]
    fn given_two_games_in_a_row_then_they_are_different() {
        let mut player = player("");
        let first = *player.session();
        player.again();

        assert_ne!(*player.session(), first);
    }

    #[test]
    fn given_the_sound_and_the_screen_when_they_change_then_the_choice_stays_and_the_picture_follows() {
        let mut player = player("");
        player.sound(false);
        assert!(!Records::read(player.save().unwrap()).sound);

        let before = shapes(&player);
        player.resize(View::new(375, 740));
        assert_eq!(shapes(&player), before);
        player.resize(View::new(1_280, 800));
        assert_ne!(shapes(&player), before);
    }
}
