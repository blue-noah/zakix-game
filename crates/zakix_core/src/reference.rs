//! La partita di riferimento: la stessa su ogni macchina, con la stessa impronta (ADR 0002).
//!
//! Se un'impronta cambia, è cambiata una regola: si aggiorna nello stesso commit, con il motivo.

use crate::game::{Cut, Events, Game, World};
use crate::geometry::{Dir, Offset, Point};
use crate::{Fingerprint, Random};

/// Il seme della partita.
pub const SEED: u32 = 2_027;
/// I passi di quella breve: 20 secondi.
pub const SHORT_STEPS: u16 = 1_200;
/// L'impronta di quella breve, nei mondi che ci sono in ogni edizione.
pub const SHORT: u32 = 0x83E1_3A66;
/// I passi di quella lunga, che gira tutti i mondi: poco più di cinque minuti.
#[cfg(feature = "full")]
pub const LONG_STEPS: u16 = 20_000;
/// L'impronta di quella lunga.
#[cfg(feature = "full")]
pub const LONG: u32 = 0x80A4_1CDB;
/// Ogni quanti passi il giocatore finto chiede un taglio.
pub const PAUSE: u16 = 40;

/// Una partita di riferimento in corso. Chi la misura fa i passi uno per uno.
#[derive(Debug, Clone, Copy)]
pub struct Reference {
    game: Game,
    player: Random,
    fingerprint: Fingerprint,
    wait: u16,
}

impl Reference {
    /// Una partita nei mondi dati, con le regole di default. Niente se i mondi non ci sono.
    #[must_use]
    pub fn new(worlds: &'static [World]) -> Option<Self> {
        let game = Game::new(crate::game::Rules::default(), worlds, SEED).ok()?;
        Some(Self { game, player: Random::new(SEED + 1), fingerprint: Fingerprint::new(), wait: 0 })
    }

    /// Il taglio da chiedere in questo passo: uno a caso ogni [`PAUSE`].
    pub fn cut(&mut self) -> Option<Cut> {
        if self.wait > 0 {
            self.wait -= 1;
            return None;
        }
        self.wait = PAUSE - 1;
        let mut part = || self.player.below(24_001).cast_signed() - 12_000;
        let from = Point::new(part(), part());
        let (dir, _) = Dir::toward(Offset { x: part(), y: part() });
        Some(Cut { from, dir })
    }

    /// Un passo della partita.
    pub fn step(&mut self, cut: Option<Cut>) -> Events {
        self.game.step(cut)
    }

    /// Mette nell'impronta ciò che si vede dopo un passo: dov'è l'inquilino, dove va, che cosa è successo.
    pub fn record(&mut self, events: Events) {
        let tenant = self.game.tenant();
        for value in [tenant.at().x(), tenant.at().y(), tenant.heading().x(), tenant.heading().y()] {
            self.fingerprint.mix(value);
        }
        self.fingerprint.mix(events.bits().cast_signed());
    }

    /// Gioca i passi dati, tutti di fila.
    pub fn play(&mut self, steps: u16) {
        for _ in 0..steps {
            let cut = self.cut();
            let events = self.step(cut);
            self.record(events);
        }
    }

    /// La partita.
    #[must_use]
    pub const fn game(&self) -> &Game {
        &self.game
    }

    /// L'impronta fin qui.
    #[must_use]
    pub const fn fingerprint(&self) -> u32 {
        self.fingerprint.value()
    }
}
