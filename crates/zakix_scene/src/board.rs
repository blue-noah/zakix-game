//! I numeri in alto, e la scheda di fine partita.

use zakix_core::game::{Mode, Session};

use crate::font::UNITS;
use crate::letters::{Align, digits, width};
use crate::list::{List, Spot};
use crate::number::{ONE, blend, part, ratio};
use crate::palette::Color;
use crate::tenant::{AHEAD, Mood, Portrait};
use crate::view::{DOT, View};
use crate::words::{Language, Word, tip};

/// Ciò che la partita non sa: lo dà chi la mostra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Board {
    /// La lingua dei testi.
    pub language: Language,
    /// Il record di questo modo, prima di questa partita.
    pub best: u32,
    /// Se la partita è in pausa.
    pub paused: bool,
}

/// Sotto questi secondi il tempo diventa rosso.
const HURRY: u16 = 10;
/// Quanti passi passano prima della scheda: il tempo di vedere l'inquilino che ride.
pub const PAUSE: u8 = 45;

const fn dots(value: i16) -> i16 {
    value * DOT
}

impl Board {
    /// I numeri in alto e, prima del primo taglio, la regola del mondo.
    pub(crate) fn header(self, session: &Session, view: View, list: &mut List) {
        let (left, right) = (dots(18), view.width() - dots(18));
        let mut number = |value: u32, word: Word, x: i16, align: Align, color: Color| {
            list.text(digits(value), Spot { x, y: dots(32) }, dots(30), align, color);
            list.text(
                word.text(self.language).chars(),
                Spot { x, y: dots(47) },
                dots(13),
                align,
                Color::Light,
            );
        };
        number(session.score(), Word::Points, left, Align::Left, Color::Light);
        if session.mode() == Mode::Flow {
            number(session.cuts().into(), Word::Cuts, right, Align::Right, Color::Light);
        } else {
            let color = if session.seconds() <= HURRY { Color::Alarm } else { Color::Light };
            number(session.seconds().into(), Word::Seconds, right, Align::Right, color);
        }
        // Quanto manca alla fine del mondo.
        let (from, to) = (view.width() / 3, view.width() - view.width() / 3);
        let game = session.game();
        let done = ratio(game.zoom().max(0).unsigned_abs(), game.rules().goal.unsigned_abs());
        let at = |x| Spot { x, y: dots(26) };
        list.line(at(from), at(to), dots(8), Color::Shadow);
        list.line(at(from), at(blend(from, to, done)), dots(8), Color::Gold);

        let center = view.center().x;
        let low = Spot { x: center, y: view.height() - dots(14) };
        if self.paused {
            list.text(Word::Paused.text(self.language).chars(), low, dots(22), Align::Middle, Color::Gold);
        } else if !session.started() {
            let text = tip(game.world_index(), self.language).chars();
            list.text(text.clone(), low, fitting(text, view, dots(17)), Align::Middle, Color::Light);
        }
    }

    /// La scheda di fine partita, con l'inquilino che si affaccia sopra.
    pub(crate) fn card(self, session: &Session, view: View, list: &mut List) {
        let center = view.center();
        let (half, tall) = (dots(140).min(view.width() / 2 - dots(6)), dots(106));
        let corner = |x: i16, y: i16| center.moved(x, y);
        let card = |grow: i16| {
            [(-1, -1), (1, -1), (1, 1), (-1, 1)].map(|(x, y)| corner(x * (half + grow), y * (tall + grow)))
        };
        let broken = session.left() > 0;
        let mood = if broken { Mood::Laughing } else { Mood::Calm };
        let tenant = Portrait { at: corner(0, -tall - dots(20)), radius: dots(38), look: AHEAD, mood };
        tenant.draw(list);
        list.polygon(card(dots(4)).into_iter(), Color::Light);
        list.polygon(card(0).into_iter(), Color::Ink);

        let mut row = |word: Word, y: i16, size: i16, color: Color| {
            let text = word.text(self.language).chars();
            let size = fitting(text.clone(), view, dots(size));
            list.text(text, corner(0, dots(y)), size, Align::Middle, color);
        };
        row(if broken { Word::Caught } else { Word::TimeUp }, -62, 38, Color::Gold);
        #[cfg(not(feature = "full"))]
        row(Word::Full, 94, 13, Color::Light);
        row(Word::Again, 68, 26, Color::Gold);
        let record = session.score() > self.best;
        if record {
            row(Word::Record, 30, 20, Color::Alarm);
        } else {
            let text = Word::Best.text(self.language).chars().chain(": ".chars()).chain(digits(self.best));
            list.text(text, corner(0, dots(30)), dots(20), Align::Middle, Color::Light);
        }
        list.text(digits(session.score()), corner(0, 0), dots(52), Align::Middle, Color::Light);
    }
}

/// Una misura che fa stare la scritta nello schermo.
fn fitting(text: impl Iterator<Item = char>, view: View, size: i16) -> i16 {
    let units = width(text, UNITS);
    let room = view.width() - dots(24);
    let most = i32::from(room) * i32::from(UNITS) / i32::from(units.max(1));
    size.min(crate::number::narrow(most))
}

/// Quanto è grande ZAKUN! su questo schermo.
pub fn zakun_size(view: View) -> i16 {
    part(view.width(), ONE / 4).min(part(view.height(), ONE / 4)).min(dots(190))
}
