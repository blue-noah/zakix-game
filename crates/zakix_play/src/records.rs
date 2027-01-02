//! I record, sul dispositivo: una riga per cosa, con una versione (ADR 0014). Ciò che non si conosce si
//! ignora, così una versione vecchia legge i salvataggi di una nuova.

use std::fmt::Write;

use zakix_core::game::{Hand, Mode};

/// Quanti risultati tiene una tabella della sfida del giorno.
pub const TABLE: usize = 5;
const HEADING: &str = "zakix 1";

/// I record e le scelte che restano.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Records {
    /// Il modo dell'ultima partita.
    pub mode: Mode,
    /// Se il suono è acceso.
    pub sound: bool,
    tension: u32,
    flow: u32,
    /// Il giorno delle due tabelle, come seme, e le tabelle: puntatore e cursore, dal più alto.
    day: u32,
    pointer: Vec<u32>,
    cursor: Vec<u32>,
}

impl Default for Records {
    fn default() -> Self {
        Self {
            mode: Mode::Tension,
            sound: true,
            tension: 0,
            flow: 0,
            day: 0,
            pointer: Vec::new(),
            cursor: Vec::new(),
        }
    }
}

const MODES: [(Mode, &str); 3] = [(Mode::Tension, "tension"), (Mode::Daily, "daily"), (Mode::Flow, "flow")];

impl Records {
    /// Legge un salvataggio. Uno di un altro formato vale come nessuno.
    #[must_use]
    pub fn read(text: &str) -> Self {
        let mut records = Self::default();
        let mut lines = text.lines();
        if lines.next() != Some(HEADING) {
            return records;
        }
        for line in lines {
            let mut words = line.split(' ');
            let name = words.next().unwrap_or_default();
            let values: Vec<&str> = words.collect();
            let numbers: Vec<u32> = values.iter().filter_map(|word| word.parse().ok()).collect();
            match (name, &numbers[..]) {
                ("tension", [score]) => records.tension = *score,
                ("flow", [score]) => records.flow = *score,
                ("sound", [on]) => records.sound = *on != 0,
                ("day", [day]) => records.day = *day,
                ("pointer", scores) => records.pointer = table(scores),
                ("cursor", scores) => records.cursor = table(scores),
                ("mode", []) => {
                    let known = MODES.iter().find(|(_, name)| values == [*name]);
                    records.mode = known.map_or(records.mode, |(mode, _)| *mode);
                }
                _ => {}
            }
        }
        records
    }

    /// Il salvataggio.
    #[must_use]
    pub fn write(&self) -> String {
        let mut text = format!("{HEADING}\n");
        for (mode, name) in MODES {
            if mode == self.mode {
                let _ = writeln!(text, "mode {name}");
            }
        }
        for (name, number) in [
            ("sound", u32::from(self.sound)),
            ("tension", self.tension),
            ("flow", self.flow),
            ("day", self.day),
        ] {
            let _ = writeln!(text, "{name} {number}");
        }
        for (name, scores) in [("pointer", &self.pointer), ("cursor", &self.cursor)] {
            text.push_str(name);
            for score in scores {
                let _ = write!(text, " {score}");
            }
            text.push('\n');
        }
        text
    }

    /// La tabella di un giorno: vuota, se quella salvata è di un altro.
    #[must_use]
    pub fn daily(&self, day: u32, hand: Hand) -> &[u32] {
        match hand {
            _ if day != self.day => &[],
            Hand::Pointer => &self.pointer,
            Hand::Cursor => &self.cursor,
        }
    }

    /// Il record da battere.
    #[must_use]
    pub fn best(&self, mode: Mode, day: u32, hand: Hand) -> u32 {
        match mode {
            Mode::Tension => self.tension,
            Mode::Flow => self.flow,
            Mode::Daily => self.daily(day, hand).first().copied().unwrap_or(0),
        }
    }

    /// Aggiunge un risultato.
    pub fn add(&mut self, mode: Mode, day: u32, hand: Hand, score: u32) {
        match mode {
            Mode::Tension => self.tension = self.tension.max(score),
            Mode::Flow => self.flow = self.flow.max(score),
            Mode::Daily => {
                if day != self.day {
                    self.day = day;
                    self.pointer.clear();
                    self.cursor.clear();
                }
                let scores = match hand {
                    Hand::Pointer => &mut self.pointer,
                    Hand::Cursor => &mut self.cursor,
                };
                scores.push(score);
                *scores = table(scores);
            }
        }
    }
}

/// I primi, dal più alto. Uno zero non è un risultato.
fn table(scores: &[u32]) -> Vec<u32> {
    let mut scores: Vec<u32> = scores.iter().copied().filter(|score| *score != 0).collect();
    scores.sort_unstable_by(|one, other| other.cmp(one));
    scores.truncate(TABLE);
    scores
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_some_records_when_saving_and_reading_then_they_are_the_same() {
        let mut records = Records { mode: Mode::Daily, sound: false, ..Records::default() };
        records.add(Mode::Tension, 1, Hand::Pointer, 900);
        records.add(Mode::Flow, 1, Hand::Pointer, 70);
        for score in [5, 0, 30, 20, 10, 40, 50] {
            records.add(Mode::Daily, 20_270_102, Hand::Cursor, score);
        }
        records.add(Mode::Daily, 20_270_102, Hand::Pointer, 7);

        assert_eq!(Records::read(&records.write()), records);
        assert_eq!(records.daily(20_270_102, Hand::Cursor), [50, 40, 30, 20, 10]);
        assert_eq!(records.daily(20_270_102, Hand::Pointer), [7]);
    }

    #[test]
    fn given_a_lower_score_then_the_record_stays() {
        let mut records = Records::default();
        for mode in [Mode::Tension, Mode::Flow, Mode::Daily] {
            assert_eq!(records.best(mode, 3, Hand::Cursor), 0);
            records.add(mode, 3, Hand::Cursor, 80);
            records.add(mode, 3, Hand::Cursor, 60);
            assert_eq!(records.best(mode, 3, Hand::Cursor), 80);
        }
        assert_eq!(records.best(Mode::Daily, 3, Hand::Pointer), 0);
    }

    #[test]
    fn given_another_day_then_both_tables_start_again_and_the_other_records_stay() {
        let mut records = Records::default();
        records.add(Mode::Tension, 1, Hand::Cursor, 100);
        records.add(Mode::Daily, 1, Hand::Cursor, 9);
        records.add(Mode::Daily, 1, Hand::Pointer, 8);

        assert_eq!(records.daily(2, Hand::Cursor), []);
        records.add(Mode::Daily, 2, Hand::Cursor, 3);

        assert_eq!(records.daily(2, Hand::Cursor), [3]);
        assert_eq!(records.daily(2, Hand::Pointer), []);
        assert_eq!(records.best(Mode::Tension, 2, Hand::Cursor), 100);
    }

    #[test]
    fn given_a_save_from_elsewhere_then_what_is_not_known_is_ignored() {
        assert_eq!(Records::read(""), Records::default());
        assert_eq!(Records::read("altro\ntension 5"), Records::default());
        let text = "zakix 1\ntension 5\nhat red\nmode dance\nflow molto\nsound 0\npointer 1 x 3 2 9 8 7\n";

        let records = Records::read(text);

        assert_eq!(
            (records.tension, records.flow, records.sound, records.mode),
            (5, 0, false, Mode::Tension)
        );
        assert_eq!(records.pointer, [9, 8, 7, 3, 2]);
    }
}
