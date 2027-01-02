//! Le prove della scena. Che cosa si vede lo fissa un'impronta: se cambia, si guardano le istantanee
//! (`make snapshot`) e la si aggiorna nello stesso commit.

use std::vec::Vec;

use zakix_core::Fingerprint;
use zakix_core::game::{Cursor, FREE, Hand, Mode, Rules};

use super::*;
use crate::font::{BORDERED, TEXT};
use crate::letters::Letter;
use crate::list::{CORNERS, SHAPES, Shape};
use crate::words::Language;

const BOARD: Board = Board { language: Language::Italian, best: 50, paused: false };
const PHONE: (u16, u16) = (375, 740);

/// Una partita che si gioca da sola, con la sua scena.
struct Show {
    session: Session,
    scene: Scene,
    list: List,
    wait: u16,
}

impl Show {
    fn new(mode: Mode, (width, height): (u16, u16), calm: bool) -> Self {
        let session = Session::new(Rules::default(), mode, 7).unwrap();
        let scene = Scene::new(&session, View::new(width, height), calm);
        Self { session, scene, list: List::new(), wait: 40 }
    }

    /// Un taglio accanto all'inquilino, a tanti quarti del suo raggio.
    fn cut(&self, quarters: i16) -> Cut {
        let tenant = self.session.game().tenant();
        let from = tenant.at() + tenant.heading().left().times(tenant.radius() / 4 * quarters);
        Cut { from, dir: tenant.heading().turned(Dir::toward(Offset { x: 8, y: 1 }).0) }
    }

    fn step(&mut self, cut: Option<Cut>) -> Events {
        let events = self.session.step(cut, Hand::Cursor);
        self.scene.step(&self.session, events);
        events
    }

    /// Un passo di chi taglia spesso e rischia.
    fn play(&mut self) -> Events {
        let ready = self.session.game().blade().is_none() && self.wait == 0;
        self.wait = if ready { 30 } else { self.wait.saturating_sub(1) };
        self.step(ready.then(|| self.cut(7)))
    }

    fn until(&mut self, wanted: Event) -> Events {
        (0..20_000).map(|_| self.play()).find(|events| events.has(wanted)).expect("prima o poi succede")
    }

    fn draw(&mut self, aim: Aim, moment: i16) -> &List {
        self.scene.draw(&self.session, BOARD, aim, moment, &mut self.list);
        &self.list
    }

    fn lens(&self) -> Lens {
        self.scene.lens(&self.session)
    }
}

/// Le posizioni, nella lista, delle forme che piacciono a `wanted`.
fn places(list: &List, wanted: impl Fn(&Shape) -> bool) -> Vec<usize> {
    list.shapes().iter().enumerate().filter(|(_, shape)| wanted(shape)).map(|(index, _)| index).collect()
}

fn is_zakun(shape: &Shape) -> bool {
    let halves = TEXT.chars().count() + BORDERED.len();
    matches!(shape, Shape::Letter(Letter { glyph, .. }, _) if usize::from(*glyph) >= halves)
}

/// L'impronta di tanti quadri, fino a quando sono finiti `worlds` mondi, e quante forme e vertici ha avuto al più uno di loro.
fn film(show: &mut Show, worlds: u16) -> (u32, usize, usize) {
    let mut print = Fingerprint::new();
    let (mut shapes, mut corners) = (0, 0);
    for step in 0..10_000 {
        show.play();
        if show.session.game().finished() == worlds {
            break;
        }
        let game = show.session.game();
        let cut = Cursor::new(game.arena(), game.arena().points()[0]).cut(game);
        let aim = match step % 3 {
            0 => cut.map_or(Aim::Nothing, Aim::Cursor),
            1 => Aim::Pointer(show.cut(9)),
            _ => Aim::Nothing,
        };
        let list = show.draw(aim, ONE / 2);
        for byte in list.fingerprint().to_le_bytes() {
            print.mix_byte(byte);
        }
        shapes = shapes.max(list.shapes().len());
        corners = corners.max(list.used());
    }
    (print.value(), shapes, corners)
}

/// Carta e Legno: gli stessi quadri nelle due edizioni.
#[test]
fn given_the_free_worlds_then_every_picture_is_the_usual_one() {
    let (print, shapes, corners) = film(&mut Show::new(Mode::Flow, PHONE, false), 2);

    assert_eq!(print, 0xDEED_E8F1, "{print:#X}");
    assert!(shapes < SHAPES && corners < CORNERS, "{shapes} {corners}");
}

#[test]
fn given_who_wants_less_motion_then_every_picture_is_the_usual_one() {
    let (print, ..) = film(&mut Show::new(Mode::Flow, (1_280, 800), true), 2);

    assert_eq!(print, 0x477D_CCEA, "{print:#X}");
}

#[test]
fn given_a_tiny_screen_then_every_picture_is_the_usual_one() {
    let (print, ..) = film(&mut Show::new(Mode::Flow, (200, 200), false), 2);

    assert_eq!(print, 0x3A9F_4022, "{print:#X}");
}

#[cfg(feature = "full")]
#[test]
fn given_every_world_then_every_picture_is_the_usual_one_and_fits_the_list() {
    let (print, shapes, corners) = film(&mut Show::new(Mode::Flow, (800, 600), false), 5);

    assert_eq!(print, 0x72C3_0FC5, "{print:#X}");
    assert!(shapes < SHAPES * 3 / 4 && corners < CORNERS * 3 / 4, "{shapes} {corners}");
}

#[test]
fn given_zakun_then_it_is_over_the_slab_and_under_the_blade_and_the_tenant() {
    let mut show = Show::new(Mode::Flow, PHONE, false);
    show.until(Event::Zakun);
    (0..60).find(|_| show.play().has(Event::Launched)).expect("un altro taglio, con la scritta ancora lì");
    show.scene.since_zakun = 20;

    let list = show.draw(Aim::Nothing, ONE);

    let word = places(list, is_zakun);
    let slab = places(list, |shape| matches!(shape, Shape::Polygon(_, Color::Slab)));
    let points = places(list, |shape| {
        matches!(shape, Shape::Letter(Letter { glyph, .. }, Color::Ink) if usize::from(*glyph) >= TEXT.chars().count())
            && !is_zakun(shape)
    });
    let blade = places(list, |shape| matches!(shape, Shape::Line { width: 144, .. }));
    let tenant = places(list, |shape| matches!(shape, Shape::Disc { color: Color::Dark | Color::Body, .. }));
    assert_eq!((word.len(), slab.len(), blade.len(), tenant.len()), (24, 1, 1, 2));
    assert!(slab[0] < word[0] && word[23] < blade[0] && blade[0] < tenant[0]);
    assert!(points.iter().all(|points| *points < blade[0]));
}

#[test]
fn given_less_motion_when_zakun_then_the_word_does_not_move_and_nothing_shakes() {
    let mut show = Show::new(Mode::Flow, PHONE, true);
    show.until(Event::Zakun);
    let word = |show: &mut Show| {
        let list = *show.draw(Aim::Nothing, ONE);
        list.shapes().iter().copied().filter(is_zakun).collect::<Vec<_>>()
    };
    let first = word(&mut show);

    for _ in 0..20 {
        show.step(None);
        assert_eq!(word(&mut show), first);
    }
    for _ in 0..ZAKUN {
        show.step(None);
    }
    assert_eq!(word(&mut show), []);
}

#[test]
fn given_a_cut_then_the_arena_does_not_jump_and_then_fills_the_screen() {
    let mut show = Show::new(Mode::Flow, PHONE, false);
    for _ in 0..40 {
        show.step(None);
    }
    show.step(Some(Cut { from: Point::new(-11_000, 0), dir: Dir::RIGHT.left() }));
    let mut before = show.scene.seen.place(show.session.game().tenant().at());
    for _ in 0..200 {
        let events = show.step(None);
        let after = show.scene.seen.place(show.session.game().tenant().at());
        // Lo zoom e l'inquilino insieme non lo spostano mai di più di 14 punti in un passo.
        let moved = (after.x - before.x).abs().max((after.y - before.y).abs());
        assert!(moved < 14 * DOT, "{before:?} {after:?}");
        before = after;
        if events.has(Event::Cut) {
            assert_ne!(show.lens(), Lens::new(show.scene.view, show.session.game().arena()));
        }
    }
    assert_eq!(show.session.cuts(), 1);
    assert_eq!(show.lens(), Lens::new(show.scene.view, show.session.game().arena()));
}

#[test]
fn given_a_picture_between_two_steps_then_the_tenant_is_in_between() {
    let mut show = Show::new(Mode::Flow, PHONE, false);
    for _ in 0..60 {
        show.step(None);
    }
    let mut at = |moment| {
        let list = show.draw(Aim::Nothing, moment);
        let ball = places(list, |shape| matches!(shape, Shape::Disc { color: Color::Dark, .. }))[0];
        let Shape::Disc { at, .. } = list.shapes()[ball] else { unreachable!() };
        at
    };
    let [before, between, after] = [0, ONE / 2, ONE].map(&mut at);

    assert_ne!(before, after);
    assert!((before.x + after.x - 2 * between.x).abs() <= 2, "{before:?} {between:?} {after:?}");
    assert!((before.y + after.y - 2 * between.y).abs() <= 2, "{before:?} {between:?} {after:?}");
}

#[test]
fn given_the_moods_then_they_follow_the_game() {
    let mut show = Show::new(Mode::Flow, PHONE, false);
    let mood = |show: &Show| show.scene.mood(&show.session);
    assert_eq!(mood(&show), Mood::Calm);

    show.step(Some(Cut { from: Point::new(11_000, 0), dir: Dir::RIGHT.left() }));
    assert_eq!(mood(&show), Mood::Amazed);
    (0..200).find(|_| show.step(None).has(Event::Cut)).expect("un taglio");
    assert_eq!(mood(&show), Mood::Offended);
    for _ in 0..OFFENDED {
        show.step(None);
    }
    assert_eq!(mood(&show), Mood::Calm);

    let cut = show.cut(0);
    show.step(Some(cut));
    let mut tight = false;
    (0..200)
        .find(|_| {
            tight |= mood(&show) == Mood::Tight;
            show.step(None).has(Event::Broken)
        })
        .expect("la lama si spezza");
    assert!(tight, "prima si stringe");
    assert_eq!(mood(&show), Mood::Laughing);
    for _ in 0..LAUGH {
        show.step(None);
    }
    assert_eq!(mood(&show), Mood::Calm);
}

/// Una partita di Tensione in cui la lama si è spezzata, e il tempo è finito tanti passi fa.
fn lost(steps: u8) -> Show {
    let mut show = Show::new(Mode::Tension, PHONE, false);
    let cut = show.cut(0);
    show.step(Some(cut));
    (0..200).find(|_| show.step(None).has(Event::Broken)).expect("la lama si spezza");
    (0..4_000).find(|_| show.step(None).has(Event::Over)).expect("il tempo finisce");
    for _ in 0..steps {
        show.step(None);
    }
    show
}

#[test]
fn given_a_lost_game_then_the_card_comes_after_a_pause_and_nobody_aims() {
    let card = |list: &List| places(list, |shape| matches!(shape, Shape::Polygon(_, Color::Ink))).len();

    assert_eq!(card(lost(PAUSE - 1).draw(Aim::Nothing, ONE)), 0);
    let mut show = lost(PAUSE);
    let without = show.draw(Aim::Nothing, ONE).fingerprint();
    assert_eq!(card(&show.list), 1);
    let aim = Aim::Cursor(show.cut(9));
    assert_eq!(show.draw(aim, ONE).fingerprint(), without);
}

#[test]
fn given_the_boards_then_every_one_is_the_usual_one() {
    let mut show = lost(PAUSE);
    let mut timeless = Show::new(Mode::Tension, (200, 300), false);
    let start = timeless.draw(Aim::Nothing, ONE).fingerprint();
    timeless.step(Some(Cut { from: Point::new(11_000, 0), dir: Dir::RIGHT.left() }));
    let mut print = Fingerprint::new();
    for byte in start.to_le_bytes() {
        print.mix_byte(byte);
    }
    let mut add = |show: &mut Show, board: Board| {
        show.scene.draw(&show.session, board, Aim::Nothing, ONE, &mut show.list);
        for byte in show.list.fingerprint().to_le_bytes() {
            print.mix_byte(byte);
        }
    };
    for language in [Language::Italian, Language::English] {
        for best in [0, 50] {
            for paused in [false, true] {
                add(&mut show, Board { language, best, paused });
            }
        }
    }
    (0..8_000).find(|_| timeless.step(None).has(Event::Over)).expect("il tempo finisce");
    for _ in 0..PAUSE {
        timeless.step(None);
    }
    add(&mut timeless, Board { best: 0, ..BOARD });

    // Quella gratuita ha una riga in più, che nomina l'altra.
    let usual = if cfg!(feature = "full") { 0x5A58_66B6 } else { 0xB9CD_E07F };
    assert_eq!(print.value(), usual, "{:#X}", print.value());
}

#[test]
fn given_a_new_screen_then_everything_is_already_in_its_place() {
    let mut show = Show::new(Mode::Flow, PHONE, false);
    show.until(Event::Cut);

    let view = View::new(1_280, 800);
    show.scene.resize(&show.session, view);

    let lens = Lens::new(view, show.session.game().arena());
    assert_eq!((show.lens(), show.scene.seen), (lens, lens));
    assert!(show.scene.fall.is_none());
}

#[test]
fn given_a_drag_then_the_cut_passes_through_both_points_unless_they_are_too_close() {
    let mut show = Show::new(Mode::Flow, PHONE, false);
    for _ in 0..ZOOM {
        show.step(None);
    }
    let cut = show.scene.drag(&show.session, (100, 500), (200, 300)).unwrap();

    let spot = show.lens().place(cut.from);
    assert!((spot.x / DOT - 100).abs() <= 1 && (spot.y / DOT - 500).abs() <= 1, "{spot:?}");
    assert!(cut.dir.x() > 0 && (cut.dir.y() - 2 * cut.dir.x()).abs() < 4, "{cut:?}");
    assert_eq!(show.scene.drag(&show.session, (100, 100), (121, 100)), None);
    assert!(show.scene.drag(&show.session, (100, 100), (122, 100)).is_some());
}

#[test]
fn given_the_free_worlds_then_the_scene_knows_at_least_those() {
    assert!(PAINTS.len() >= FREE.len());
}

#[test]
fn given_a_piece_that_falls_beyond_a_corner_then_its_points_stay_in_the_screen() {
    let mut show = Show::new(Mode::Flow, PHONE, true);
    show.until(Event::Cut);
    show.scene.since_zakun = ZAKUN;
    let fall = show.scene.fall.unwrap();
    for (away, x, y) in [(20_000, 375 - 60, 740 - 60), (-20_000, 60, 110)] {
        show.scene.fall = Some(Fall { lens: fall.lens.moved(away, away), ..fall });
        let (mut points, mut usual) = (List::new(), List::new());
        show.scene.points(&mut points);
        let text = "+".chars().chain(digits(fall.points.into()));
        usual.sign(text, Spot { x: x * DOT, y: y * DOT }, 30 * DOT);

        assert_eq!(points.shapes(), usual.shapes());
    }
}
