//! Il pilota: gioca da solo, con tre caratteri, per bilanciare il gioco con i numeri (ADR 0013).
//!
//! Immagina alcuni tagli a caso, prova ognuno su una copia della partita, e sceglie quello che rende di
//! più fra quelli abbastanza sicuri per il suo carattere. Poi però sbaglia come una persona: il taglio
//! parte un po' dopo, e un po' storto.

use std::fmt::Write;

use zakix_core::Random;
use zakix_core::game::{Cut, Event, Game, Hand, Mode, Rules, Session};
use zakix_core::geometry::{Dir, Offset, Point};

/// Quanto si rischia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Character {
    /// Vuole la lama lontana dall'inquilino: nessun premio per il coraggio.
    Prudent,
    /// Si prende un po' di rischio.
    Average,
    /// Cerca il colpo più ricco, anche a un soffio.
    Reckless,
}

impl Character {
    /// Tutti, dal più calmo.
    pub const ALL: [Self; 3] = [Self::Prudent, Self::Average, Self::Reckless];

    const fn name(self) -> &'static str {
        match self {
            Self::Prudent => "prudente",
            Self::Average => "medio",
            Self::Reckless => "temerario",
        }
    }

    /// Il coraggio più grande che accetta, in 256-esimi: da 1 (256) a 3 (768).
    const fn nerve(self) -> u16 {
        match self {
            Self::Prudent => 256,
            Self::Average => 461,
            Self::Reckless => 700,
        }
    }
}

/// Quanti tagli immagina prima di scegliere.
const IDEAS: u32 = 24;
/// Un taglio immaginato dura al più due secondi.
const PATIENCE: u32 = 120;
/// I passi fra un'occhiata e l'altra: almeno un terzo di secondo, e fino a due terzi.
const GLANCE: (u16, u16) = (20, 21);
/// Di quanti passi può tardare il taglio, rispetto a come l'ha immaginato: fino a 0,15 secondi.
const LATE: u16 = 10;
/// Quanto può storcersi la mira, in 16 384-esimi per asse: circa 2 gradi.
const CROOKED: u16 = 600;

/// Com'è andata una partita.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Outcome {
    /// Quanto è durata, in passi dal primo taglio.
    pub steps: u32,
    /// I tagli riusciti.
    pub cuts: u32,
    /// I punti.
    pub score: u32,
    /// Quanti ZAKUN!
    pub zakun: u32,
    /// I mondi finiti.
    pub worlds: u32,
    /// Se è finita con la lama spezzata, e non con il tempo.
    pub broken: bool,
}

/// Gioca una partita di Tensione.
///
/// # Panics
///
/// Mai: le regole di default stanno insieme, e lo prova un test del core.
#[must_use]
pub fn play(character: Character, seed: u32) -> Outcome {
    let mut session =
        Session::new(Rules::default(), Mode::Tension, seed).expect("le regole di default vanno bene");
    let mut random = Random::new(!seed);
    let mut outcome = Outcome::default();
    let mut wait = GLANCE.0;
    let mut ready = None;
    while !session.over() {
        let mut cut = None;
        if session.game().blade().is_none() {
            wait = wait.saturating_sub(1);
            if wait == 0 {
                cut = ready.take();
                wait = GLANCE.0 + random.below(GLANCE.1);
                if cut.is_none() {
                    ready = choose(session.game(), character, &mut random);
                    if ready.is_some() {
                        wait = 1 + random.below(LATE);
                    }
                }
            }
        }
        let events = session.step(cut, Hand::Pointer);
        outcome.steps += u32::from(session.started());
        outcome.zakun += u32::from(events.has(Event::Zakun));
        outcome.broken = events.has(Event::Broken);
    }
    outcome.cuts = session.cuts().into();
    outcome.score = session.score();
    outcome.worlds = session.game().finished().into();
    outcome
}

/// Il taglio che rende di più fra quelli immaginati, un po' storto. Niente se nessuno gli va bene.
fn choose(game: &Game, character: Character, random: &mut Random) -> Option<Cut> {
    let mut best = None;
    let mut most = 0;
    for _ in 0..IDEAS {
        let mut part = |most: u16| random.below(2 * most + 1).cast_signed() - most.cast_signed();
        let from = Point::new(part(14_000), part(14_000));
        let way = Offset { x: part(14_000), y: part(14_000) };
        let crooked = Offset { x: part(CROOKED), y: part(CROOKED) };
        let dir = Dir::toward(way).0;
        if let Some((points, bravery)) = imagine(game, Cut { from, dir })
            && bravery <= character.nerve()
            && points > most
        {
            most = points;
            let dir = Dir::toward(Offset { x: dir.x() + crooked.x, y: dir.y() + crooked.y }).0;
            best = Some(Cut { from, dir });
        }
    }
    best
}

/// I punti e il coraggio che darebbe un taglio, se riuscisse.
fn imagine(game: &Game, cut: Cut) -> Option<(u16, u16)> {
    let mut game = *game;
    let mut events = game.step(Some(cut));
    for _ in 0..PATIENCE {
        if events.has(Event::Cut) {
            return game.slice().map(|slice| (slice.points, slice.bravery));
        }
        if game.blade().is_none() {
            break;
        }
        events = game.step(None);
    }
    None
}

/// Gioca tante partite per carattere, e ne fa una tabella.
#[must_use]
pub fn table(games: u32) -> String {
    let mut text = String::from(
        "| Carattere | Durata | Tagli | Punti | Punti, mediana | ZAKUN! | Mondi | Lama spezzata |\n\
         | --- | --- | --- | --- | --- | --- | --- | --- |\n",
    );
    for character in Character::ALL {
        let outcomes: Vec<Outcome> = (0..games).map(|seed| play(character, seed)).collect();
        let mean = |part: fn(&Outcome) -> u32| {
            outcomes.iter().map(|outcome| f64::from(part(outcome))).sum::<f64>() / f64::from(games)
        };
        let mut scores: Vec<u32> = outcomes.iter().map(|outcome| outcome.score).collect();
        scores.sort_unstable();
        writeln!(
            text,
            "| {} | {:.0} s | {:.1} | {:.0} | {} | {:.1} | {:.1} | {:.0}% |",
            character.name(),
            mean(|outcome| outcome.steps) / 60.0,
            mean(|outcome| outcome.cuts),
            mean(|outcome| outcome.score),
            scores.get(scores.len() / 2).copied().unwrap_or_default(),
            mean(|outcome| outcome.zakun),
            mean(|outcome| outcome.worlds),
            mean(|outcome| u32::from(outcome.broken)) * 100.0,
        )
        .expect("un testo si allunga sempre");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_seed_when_playing_twice_then_the_game_is_the_same() {
        assert_eq!(play(Character::Average, 3), play(Character::Average, 3));
        assert_ne!(play(Character::Average, 3), play(Character::Average, 4));
    }

    #[test]
    fn given_the_three_characters_when_playing_then_the_braver_gets_more_zakun_and_breaks_more_blades() {
        let [prudent, _, reckless] = Character::ALL.map(|character| {
            (0..12).map(|seed| play(character, seed)).fold((0, 0, 0), |sum, outcome| {
                (sum.0 + outcome.zakun, sum.1 + u32::from(outcome.broken), sum.2 + outcome.cuts)
            })
        });

        assert!(reckless.0 > prudent.0, "{prudent:?} {reckless:?}");
        assert!(reckless.1 >= prudent.1, "{prudent:?} {reckless:?}");
        assert!(prudent.2 > 12, "{prudent:?}");
    }

    #[test]
    fn given_some_games_then_the_table_has_a_row_for_each_character() {
        let text = table(2);

        assert_eq!(text.lines().count(), 5);
        for name in ["prudente", "medio", "temerario"] {
            assert!(text.contains(&format!("| {name} | ")), "{text}");
        }
    }

    #[test]
    fn given_an_impossible_cut_when_imagining_then_it_gives_nothing() {
        let game = *Session::new(Rules::default(), Mode::Flow, 1).unwrap().game();
        let tenant = game.tenant();

        assert_eq!(imagine(&game, Cut { from: tenant.at(), dir: tenant.heading() }), None);
        assert_eq!(imagine(&game, Cut { from: Point::new(16_000, 16_000), dir: Dir::RIGHT }), None);
    }
}
