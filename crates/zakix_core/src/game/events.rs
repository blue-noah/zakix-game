//! Che cosa è successo in un passo.

/// Una cosa che può succedere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum Event {
    /// La lama è partita.
    Launched = 1,
    /// Il taglio chiesto non si può fare: fuori dall'arena, o troppo corto.
    Refused = 1 << 1,
    /// L'inquilino è rimbalzato su una parete.
    Bounced = 1 << 2,
    /// L'inquilino ha toccato la lama: il taglio è perso.
    Broken = 1 << 3,
    /// Il taglio è riuscito, e un pezzo cade.
    Cut = 1 << 4,
    /// Il taglio è riuscito con molto coraggio.
    Zakun = 1 << 5,
    /// Il mondo è finito, e ne comincia un altro.
    NewWorld = 1 << 6,
    /// La partita è finita.
    Over = 1 << 7,
    /// L'inquilino è uscito, ed è rientrato dall'altra parte.
    Crossed = 1 << 8,
}

/// Le cose successe in un passo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Events(u16);

impl Events {
    /// Niente.
    pub const NONE: Self = Self(0);

    /// Se è successa la cosa data.
    #[must_use]
    pub const fn has(self, event: Event) -> bool {
        self.0 & event as u16 != 0
    }

    /// Aggiunge una cosa successa.
    pub fn add(&mut self, event: Event) {
        self.0 |= event as u16;
    }

    /// Tutte le cose successe, un bit ciascuna.
    #[must_use]
    pub const fn bits(self) -> u16 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_some_events_when_asking_then_only_those_are_there() {
        let mut events = Events::NONE;
        events.add(Event::Cut);
        events.add(Event::Cut);
        events.add(Event::Zakun);

        assert!(events.has(Event::Cut) && events.has(Event::Zakun) && !events.has(Event::Broken));
        assert_eq!(events.bits(), 0b11_0000);
    }
}
