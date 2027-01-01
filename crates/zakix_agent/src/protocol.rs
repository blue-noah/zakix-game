//! Il protocollo: una richiesta per riga, una risposta per riga.
//!
//! ```text
//! {"cmd":"reset","mode":"tension","seed":7}     partita nuova; mode è tension, daily o flow
//! {"cmd":"step","steps":30}                     avanza, al più di un minuto
//! {"cmd":"cut","x":0,"y":0,"dx":1,"dy":0}       dà un taglio, e avanza di un passo
//! {"cmd":"observe"}                             com'è adesso, senza avanzare
//! ```
//!
//! Le coordinate sono quelle del core: sedicesimi, fino a ±16 368, y verso l'alto. Ogni risposta riporta
//! `protocol`; un errore ha solo `protocol` ed `error`.

use std::fmt::Write;

use zakix_core::game::{Cut, Event, Events, Hand, Mode, Rules, Session};
use zakix_core::geometry::{Dir, Offset, Point};

use crate::json::Object;

/// La versione del protocollo: cambia se una richiesta o una risposta cambia forma.
pub const PROTOCOL: u32 = 1;
/// I passi di una richiesta: al più un minuto, perché chi gioca deve guardare e decidere.
pub const MOST_STEPS: u16 = 3_600;

const EVENTS: [(Event, &str); 9] = [
    (Event::Launched, "launched"),
    (Event::Refused, "refused"),
    (Event::Bounced, "bounced"),
    (Event::Broken, "broken"),
    (Event::Cut, "cut"),
    (Event::Zakun, "zakun"),
    (Event::NewWorld, "new_world"),
    (Event::Over, "over"),
    (Event::Crossed, "crossed"),
];

/// Una partita guidata da un agente.
#[derive(Debug)]
pub struct Table {
    session: Session,
    steps: u32,
}

impl Default for Table {
    fn default() -> Self {
        Self::new(Mode::Tension, 1)
    }
}

impl Table {
    fn new(mode: Mode, seed: u32) -> Self {
        let session = Session::new(Rules::default(), mode, seed).expect("le regole di default vanno bene");
        Self { session, steps: 0 }
    }

    /// Esegue una richiesta, e dà la risposta: tutte e due su una riga.
    pub fn handle(&mut self, line: &str) -> String {
        self.answer(line).unwrap_or_else(|error| {
            // Nei messaggi può finire un pezzo della richiesta.
            let error = error.replace(['"', '\\'], "'");
            format!(r#"{{"protocol":{PROTOCOL},"error":"{error}"}}"#)
        })
    }

    fn answer(&mut self, line: &str) -> Result<String, String> {
        let request = Object::read(line)?;
        let mut happened = Vec::new();
        match request.text("cmd") {
            Some("reset") => {
                let mode = match request.text("mode").unwrap_or("tension") {
                    "tension" => Mode::Tension,
                    "daily" => Mode::Daily,
                    "flow" => Mode::Flow,
                    other => return Err(format!("modo sconosciuto: {other}")),
                };
                *self = Self::new(mode, request.number("seed", 1)?);
            }
            Some("step") => {
                let steps: u16 = request.number("steps", 1)?;
                if !(1..=MOST_STEPS).contains(&steps) {
                    return Err(format!("steps va da 1 a {MOST_STEPS}"));
                }
                for _ in 0..steps {
                    self.step(None, &mut happened);
                }
            }
            Some("cut") => {
                let from = Point::new(request.number("x", 0)?, request.number("y", 0)?);
                let way = Offset { x: request.number("dx", 0)?, y: request.number("dy", 0)? };
                if way == (Offset { x: 0, y: 0 }) {
                    return Err("dx e dy non possono essere tutti e due zero".to_owned());
                }
                self.step(Some(Cut { from, dir: Dir::toward(way).0 }), &mut happened);
            }
            Some("observe") => {}
            _ => return Err("cmd è reset, step, cut o observe".to_owned()),
        }
        Ok(self.observe(&happened))
    }

    fn step(&mut self, cut: Option<Cut>, happened: &mut Vec<(u32, Events)>) {
        self.steps += 1;
        let events = self.session.step(cut, Hand::Pointer);
        if events != Events::NONE {
            happened.push((self.steps, events));
        }
    }

    fn observe(&self, happened: &[(u32, Events)]) -> String {
        let game = self.session.game();
        let tenant = game.tenant();
        let point = |point: Point| format!("[{},{}]", point.x(), point.y());
        let list = |parts: Vec<String>| format!("[{}]", parts.join(","));
        let mut line = format!(
            r#"{{"protocol":{PROTOCOL},"step":{},"left":{},"score":{},"cuts":{},"over":{}"#,
            self.steps,
            self.session.left(),
            self.session.score(),
            self.session.cuts(),
            self.session.over(),
        );
        let arena = list(game.arena().points().iter().map(|corner| point(*corner)).collect());
        let blade = game.blade().map_or_else(
            || "null".to_owned(),
            |blade| {
                let (from, tip, to) = (point(blade.from()), point(blade.tip()), point(blade.to()));
                format!(r#"{{"from":{from},"tip":{tip},"to":{to}}}"#)
            },
        );
        let named = happened.iter().flat_map(|(step, events)| {
            let there = EVENTS.iter().filter(|(event, _)| events.has(*event));
            there.map(move |(_, name)| format!(r#"{{"step":{step},"event":"{name}"}}"#))
        });
        write!(
            line,
            r#","world":{},"zoom":{},"size":{},"arena":{arena},"tenant":{{"at":{},"heading":[{},{}],"speed":{},"radius":{}}},"blade":{blade},"events":{}}}"#,
            game.world_index(),
            game.zoom(),
            game.size(),
            point(tenant.at()),
            tenant.heading().x(),
            tenant.heading().y(),
            tenant.speed(),
            tenant.radius(),
            list(named.collect()),
        )
        .expect("un testo si allunga sempre");
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Table {
        let mut table = Table::default();
        table.handle(r#"{"cmd":"reset","mode":"tension","seed":2027}"#);
        table
    }

    #[test]
    fn given_a_new_game_when_observing_then_everything_is_there_and_nothing_moves() {
        let mut table = table();

        let line = table.handle(r#"{"cmd":"observe"}"#);

        assert!(
            line.starts_with(r#"{"protocol":1,"step":0,"left":3600,"score":0,"cuts":0,"over":false,"#),
            "{line}"
        );
        assert!(
            line.contains(r#""world":0,"zoom":0,"#) && line.contains(r#""tenant":{"at":[0,0],"#),
            "{line}"
        );
        assert!(line.ends_with(r#""blade":null,"events":[]}"#), "{line}");
        assert_eq!(line.matches("],[").count(), 5, "sei vertici: {line}");
        assert_eq!(table.handle(r#"{"cmd":"observe"}"#), line);
    }

    #[test]
    fn given_a_cut_when_stepping_then_the_blade_runs_and_the_events_say_when() {
        let mut table = table();

        let line = table.handle(r#"{"cmd":"cut","x":11000,"y":0,"dx":0,"dy":1}"#);
        assert!(line.contains(r#""events":[{"step":1,"event":"launched"}]"#), "{line}");
        assert!(line.contains(r#""blade":{"from":["#) && line.contains(r#""left":3599"#), "{line}");

        let line = table.handle(r#"{"cmd":"step","steps":120}"#);
        assert!(line.contains(r#""event":"cut""#) && line.contains(r#""cuts":1"#), "{line}");
        assert!(line.contains(r#""step":121"#), "{line}");
    }

    #[test]
    fn given_a_mode_and_a_seed_when_resetting_then_the_game_is_that_one() {
        let mut table = Table::default();
        let first = table.handle(r#"{"cmd":"observe"}"#);

        assert_eq!(table.handle(r#"{"cmd":"reset"}"#), first);
        assert_ne!(table.handle(r#"{"cmd":"reset","seed":9}"#), first);
        assert!(table.handle(r#"{"cmd":"reset","mode":"daily"}"#).contains(r#""step":0"#));
        assert_eq!(table.session.mode(), Mode::Daily);
        table.handle(r#"{"cmd":"reset","mode":"flow"}"#);
        assert_eq!(table.session.mode(), Mode::Flow);
    }

    #[test]
    fn given_a_wrong_request_then_the_answer_is_an_error_and_the_game_goes_on() {
        let mut table = table();
        let before = table.handle(r#"{"cmd":"observe"}"#);
        for (line, error) in [
            ("ciao", "manca {"),
            ("{}", "cmd è reset, step, cut o observe"),
            (r#"{"cmd":"jump"}"#, "cmd è reset, step, cut o observe"),
            (r#"{"cmd":"reset","mode":"x"}"#, "modo sconosciuto: x"),
            (r#"{"cmd":"reset","seed":-1}"#, "seed è fuori dai limiti"),
            (r#"{"cmd":"step","steps":0}"#, "steps va da 1 a 3600"),
            (r#"{"cmd":"step","steps":"a"}"#, "steps deve essere un intero"),
            (r#"{"cmd":"cut","x":99999}"#, "x è fuori dai limiti"),
            (r#"{"cmd":"cut","y":99999}"#, "y è fuori dai limiti"),
            (r#"{"cmd":"cut","dx":99999}"#, "dx è fuori dai limiti"),
            (r#"{"cmd":"cut","dy":99999}"#, "dy è fuori dai limiti"),
            (r#"{"cmd":"cut"}"#, "dx e dy non possono essere tutti e due zero"),
            ("{1}", "manca '"),
        ] {
            assert_eq!(table.handle(line), format!(r#"{{"protocol":1,"error":"{error}"}}"#));
        }
        assert_eq!(table.handle(r#"{"cmd":"observe"}"#), before);
    }
}
