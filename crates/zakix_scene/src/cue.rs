//! Che cosa si sente: un suono solo per passo, il più importante (ADR 0010).

use zakix_core::game::{Event, Events, Session};

/// Un suono. Ogni macchina lo fa con i suoi mezzi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Cue {
    /// La lama corre.
    Launched,
    /// Il taglio chiesto non si può fare.
    Refused,
    /// La lama si è spezzata.
    Broken,
    /// Un taglio, e a che altezza: sale scendendo nel mondo, da 0 a [`Cue::HIGHEST`].
    Cut(u8),
    /// Un taglio di coraggio.
    Zakun,
    /// Comincia un altro mondo.
    NewWorld,
    /// Il tempo è finito.
    Over,
}

impl Cue {
    /// La nota più alta di un taglio.
    pub const HIGHEST: u8 = 14;

    /// Il suono di un passo, se ne ha uno.
    #[must_use]
    pub fn of(session: &Session, events: Events) -> Option<Self> {
        let game = session.game();
        // Un mondo intero fa tutta la scala.
        let whole = u32::from(game.rules().goal.unsigned_abs());
        let height = u32::from(game.zoom().unsigned_abs()) * u32::from(Self::HIGHEST) / whole;
        [
            (Event::Broken, Self::Broken),
            (Event::Over, Self::Over),
            (Event::NewWorld, Self::NewWorld),
            (Event::Zakun, Self::Zakun),
            (Event::Cut, Self::Cut(u8::try_from(height).unwrap_or(Self::HIGHEST).min(Self::HIGHEST))),
            (Event::Launched, Self::Launched),
            (Event::Refused, Self::Refused),
        ]
        .into_iter()
        .find_map(|(event, cue)| events.has(event).then_some(cue))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zakix_core::game::{Cut, Hand, Mode, Rules};
    use zakix_core::geometry::{Dir, Point};

    fn session() -> Session {
        Session::new(Rules::default(), Mode::Flow, 2_027).unwrap()
    }

    fn cue(events: &[Event]) -> Option<Cue> {
        let mut all = Events::NONE;
        for event in events {
            all.add(*event);
        }
        Cue::of(&session(), all)
    }

    #[test]
    fn given_one_event_then_it_has_its_own_sound_or_none() {
        assert_eq!(cue(&[]), None);
        assert_eq!(cue(&[Event::Bounced, Event::Crossed]), None);
        assert_eq!(cue(&[Event::Launched]), Some(Cue::Launched));
        assert_eq!(cue(&[Event::Refused]), Some(Cue::Refused));
        assert_eq!(cue(&[Event::Cut]), Some(Cue::Cut(0)));
    }

    #[test]
    fn given_many_events_then_only_the_most_important_is_heard() {
        assert_eq!(cue(&[Event::Cut, Event::Zakun, Event::Bounced]), Some(Cue::Zakun));
        assert_eq!(cue(&[Event::Cut, Event::Zakun, Event::NewWorld]), Some(Cue::NewWorld));
        assert_eq!(cue(&[Event::Cut, Event::Over]), Some(Cue::Over));
        assert_eq!(cue(&[Event::Broken, Event::Over]), Some(Cue::Broken));
    }

    #[test]
    fn given_cuts_down_a_world_then_the_notes_rise_and_start_again_in_the_next() {
        let mut session = session();
        let mut notes = std::vec![0];
        for step in 0..20_000_u16 {
            // Ogni tanto un taglio fra l'inquilino e il centro: resta il pezzo piccolo.
            let tenant = session.game().tenant().at();
            let beside = |at: i16| if at < 0 { at + 2_500 } else { at - 2_500 };
            let cut = if step % 180 < 90 {
                Cut { from: Point::new(-16_000, beside(tenant.y())), dir: Dir::RIGHT }
            } else {
                Cut { from: Point::new(beside(tenant.x()), -16_000), dir: Dir::RIGHT.left() }
            };
            let cut = (step % 90 == 0).then_some(cut);
            let events = session.step(cut, Hand::Pointer);
            match Cue::of(&session, events) {
                Some(Cue::Cut(note)) => {
                    let game = session.game();
                    let whole = i32::from(game.zoom()) * 14 / i32::from(game.rules().goal);
                    assert_eq!(i32::from(note), whole.min(14));
                    notes.push(note);
                }
                Some(Cue::NewWorld) => break,
                _ => {}
            }
        }

        assert!(notes.is_sorted() && notes.last() > Some(&5), "{notes:?}");
        assert!(session.game().finished() > 0 && session.game().zoom() < 64);
    }
}
