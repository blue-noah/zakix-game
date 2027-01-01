//! La partita, senza tempo né punteggio: l'arena, l'inquilino, la lama, i mondi (ADR 0002).

mod blade;
mod cursor;
mod events;
mod rules;
mod session;
mod tenant;
mod world;

pub use blade::Blade;
pub use cursor::{Buttons, Cursor};
pub use events::{Event, Events};
pub use rules::{Rules, RulesError};
pub use session::{Hand, Mode, Session};
pub use tenant::Tenant;
pub use world::{BladePace, FREE, WORLDS, World};

use crate::Random;
use crate::geometry::{Dir, Fit, Measure, Offset, Point, Polygon, Split, Walls};
use crate::number::{fraction, grow, log2, low, narrow, reduce, root};
use blade::{Progress, length};

/// Il comando del giocatore: dove passa il taglio, e in che direzione corre la lama (ADR 0004).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cut {
    /// Un punto della retta.
    pub from: Point,
    /// La direzione.
    pub dir: Dir,
}

/// L'ultimo taglio riuscito: serve a far vedere il pezzo che cade e lo zoom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slice {
    /// Il pezzo caduto, nelle coordinate di prima del taglio.
    pub piece: Polygon,
    /// Dove sono finiti i punti dell'arena dopo il taglio. Se il mondo è finito, l'arena è un'altra.
    pub fit: Fit,
    /// I punti guadagnati.
    pub points: u16,
    /// Il coraggio, in 256-esimi.
    pub bravery: u16,
}

/// Un passo di rotazione della lastra nuova: un trentaduesimo di radiante.
const TILT: Dir = Dir::raw(16_376, 512);
/// Quanti passi di rotazione può fare: fino a mezzo radiante in tutto.
const TILTS: u16 = 17;
/// L'angolo delle venature dal primo vertice: 0,9 radianti.
const GRAIN: Dir = Dir::raw(10_184, 12_834);

/// Il giro dell'erba, in passi: l'attesa, e tutto.
#[cfg(feature = "full")]
const WAIT: u8 = 66;
#[cfg(feature = "full")]
const CYCLE: u8 = 114;
/// Per quanti passi trema prima di scattare.
#[cfg(feature = "full")]
const TREMBLE: u8 = 21;
/// La velocità nell'attesa e nello scatto, in 256-esimi.
#[cfg(feature = "full")]
const STILL: u32 = 46;
#[cfg(feature = "full")]
const DASH: u32 = 512;
/// Di quanto può girarsi rientrando nel vuoto, da una parte o dall'altra: da 15° a 40°, di 5° in 5°.
#[cfg(feature = "full")]
const TURNS: [Dir; 6] = [
    Dir::raw(15_826, 4_240),
    Dir::raw(15_396, 5_604),
    Dir::raw(14_849, 6_924),
    Dir::raw(14_189, 8_192),
    Dir::raw(13_421, 9_397),
    Dir::raw(12_551, 10_531),
];

/// Una partita: lo stato si legge, e cambia solo con [`Game::step`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Game {
    rules: Rules,
    worlds: &'static [World],
    world: usize,
    finished: u16,
    /// log₂ dello zoom dei mondi finiti, sommati.
    deep: u16,
    random: Random,
    arena: Polygon,
    walls: Walls,
    size: u16,
    /// log₂ della taglia all'inizio del mondo, e quanto si è ingrandito da allora.
    first_size: i16,
    grown: i16,
    zoom: i16,
    grain: Dir,
    /// La velocità dell'inquilino, senza attese né scatti.
    speed: u16,
    /// A che punto è il giro di attesa e scatto.
    #[cfg(feature = "full")]
    clock: u8,
    tenant: Tenant,
    blade: Option<Blade>,
    slice: Option<Slice>,
}

impl Game {
    /// Una partita che comincia dal primo dei mondi dati.
    ///
    /// # Errors
    ///
    /// Le regole non stanno insieme, o non c'è nemmeno un mondo.
    pub fn new(rules: Rules, worlds: &'static [World], seed: u32) -> Result<Self, RulesError> {
        rules.check()?;
        if worlds.is_empty() {
            return Err(RulesError::Worlds);
        }
        let mut random = Random::new(seed);
        let any = Offset {
            x: random.below(2_001).cast_signed() - 1_000,
            y: random.below(2_001).cast_signed() - 1_000,
        };
        let arena = Polygon::regular(3, Dir::RIGHT, Dir::RIGHT.left());
        let mut game = Self {
            rules,
            worlds,
            world: 0,
            finished: 0,
            deep: 0,
            random,
            arena,
            walls: arena.walls(),
            size: 0,
            first_size: 0,
            grown: 0,
            zoom: 0,
            grain: Dir::RIGHT,
            speed: 0,
            #[cfg(feature = "full")]
            clock: 0,
            tenant: Tenant::new(Dir::toward(any).0),
            blade: None,
            slice: None,
        };
        game.enter();
        Ok(game)
    }

    /// Avanza di un passo, un sessantesimo di secondo. Un taglio chiesto mentre la lama corre si ignora.
    pub fn step(&mut self, cut: Option<Cut>) -> Events {
        let mut events = Events::NONE;
        if let (Some(cut), None) = (cut, self.blade) {
            events.add(if self.launch(cut) { Event::Launched } else { Event::Refused });
        }
        #[cfg(feature = "full")]
        self.stir();
        if let Some(wall) = self.tenant.advance(&self.arena, &self.walls) {
            events.add(self.reach(wall));
        }
        let Some(blade) = &mut self.blade else { return events };
        match blade.advance(self.tenant.at, self.tenant.radius) {
            Progress::Running => {}
            Progress::Broken => {
                self.blade = None;
                events.add(Event::Broken);
            }
            Progress::Done => {
                let blade = *blade;
                self.close(&blade, &mut events);
            }
        }
        events
    }

    /// Se un taglio si può fare: attraversa l'arena, e abbastanza.
    #[must_use]
    pub fn split(&self, cut: Cut) -> Option<Split> {
        let split = self.arena.split(cut.from, cut.dir)?;
        (length(&split, cut.dir) >= fraction(self.size, self.rules.shortest_cut)).then_some(split)
    }

    fn launch(&mut self, cut: Cut) -> bool {
        let Some(split) = self.split(cut) else { return false };
        let speed = fraction(self.size, self.rules.blade_speed);
        self.blade = Some(Blade::new(split, cut.dir, speed, self.world().blade, self.grain));
        true
    }

    /// L'inquilino ha raggiunto una parete.
    fn reach(&mut self, wall: usize) -> Event {
        #[cfg(feature = "full")]
        if !self.world().walls {
            let turn = self.random.below(12);
            let angle = TURNS[usize::from(turn / 2)];
            self.tenant.cross(&self.arena, &self.walls, if turn % 2 == 0 { angle } else { angle.mirrored() });
            return Event::Crossed;
        }
        self.tenant.bounce(&self.arena, &self.walls, wall);
        Event::Bounced
    }

    /// Fa passare il tempo dell'attesa e dello scatto.
    #[cfg(feature = "full")]
    fn stir(&mut self) {
        if self.world().dashes {
            self.clock = if self.clock + 1 < CYCLE { self.clock + 1 } else { 0 };
            if self.clock == 0 || self.clock == WAIT {
                self.tenant.hurry(&self.arena, &self.walls, self.pace());
            }
        }
    }

    /// Il taglio è riuscito: il pezzo senza l'inquilino cade, l'altro si ingrandisce.
    fn close(&mut self, blade: &Blade, events: &mut Events) {
        let Split { left, right, entry, .. } = blade.split;
        let on_right = blade.dir().aside(self.tenant.at - entry).is_negative();
        let (kept, piece) = if on_right { (right, left) } else { (left, right) };
        let bravery = self.bravery(root(blade.nearest));
        let fit = kept.fit();
        self.slice = Some(Slice { piece, fit, points: self.points(&piece, bravery), bravery });
        events.add(Event::Cut);
        if bravery > self.rules.zakun {
            events.add(Event::Zakun);
        }
        self.blade = None;
        self.grown += fit.zoom();
        self.tenant.at = fit.apply(self.tenant.at);
        let measure = self.replace(kept.fitted(fit));
        // Togliere una punta sottile può ingrandire di un soffio la stima della taglia: lo zoom non torna
        // mai indietro.
        self.zoom = self.zoom.max(self.first_size - log2(self.size) + self.grown);
        if self.zoom >= self.rules.goal {
            self.world = if self.world + 1 < self.worlds.len() { self.world + 1 } else { 0 };
            self.finished = self.finished.saturating_add(1);
            self.deep = self.depth();
            self.enter();
            events.add(Event::NewWorld);
        } else {
            self.settle(measure);
        }
    }

    /// Una lastra nuova: la forma dal mondo, la rotazione dal caso.
    fn enter(&mut self) {
        let World { sides, mut start, turn, .. } = *self.world();
        for _ in 0..self.random.below(TILTS) {
            start = start.turned(TILT);
        }
        self.grain = start.turned(GRAIN);
        let measure = self.replace(Polygon::regular(sides, start, turn));
        self.first_size = log2(self.size);
        self.grown = 0;
        self.zoom = 0;
        #[cfg(feature = "full")]
        {
            self.clock = 0;
        }
        self.tenant.at = Point::ORIGIN;
        self.settle(measure);
    }

    fn replace(&mut self, arena: Polygon) -> Measure {
        self.arena = arena;
        self.walls = arena.walls();
        let measure = arena.measure(&self.walls);
        self.size = measure.size;
        measure
    }

    /// Il raggio e la velocità dell'inquilino per la taglia, lo zoom e i mondi finiti.
    fn settle(&mut self, measure: Measure) {
        let Rules { tenant_speed, tenant_top_speed, tenant_radius, .. } = self.rules;
        let zoom = u32::from(self.zoom.max(0).unsigned_abs());
        let quicker = ((zoom * u32::from(self.rules.speed_growth)) >> 8)
            + u32::from(self.finished) * u32::from(self.rules.world_growth);
        let speed = grow(fraction(self.size, tenant_speed), low(quicker.min(0xFFFF)));
        let top = fraction(self.size, tenant_top_speed);
        let larger = low((zoom * u32::from(self.rules.radius_growth)) >> 8);
        self.speed = speed.min(top);
        let radius = grow(fraction(self.size, tenant_radius), larger);
        let room = (u32::from(measure.room) * u32::from(self.rules.radius_room)) >> 8;
        let radius = narrow(u32::from(radius).min(room).cast_signed());
        self.tenant.settle(&self.arena, &self.walls, radius, self.pace(), self.world().walls);
    }

    /// Quanto avanza l'inquilino in un passo, adesso: nemmeno uno scatto supera la velocità massima.
    fn pace(&self) -> i16 {
        #[cfg(feature = "full")]
        if self.world().dashes {
            let part = if self.clock < WAIT { STILL } else { DASH };
            let top = u32::from(fraction(self.size, self.rules.tenant_top_speed));
            return narrow(((u32::from(self.speed) * part) >> 8).min(top).cast_signed());
        }
        narrow(i32::from(self.speed))
    }

    /// Il coraggio di un taglio passato a `nearest` dall'inquilino, in 256-esimi: da 1 al massimo.
    fn bravery(&self, nearest: u16) -> u16 {
        let gap = u32::from(nearest.saturating_sub(self.tenant.radius.unsigned_abs()));
        let reach = u32::from(fraction(self.size, self.rules.brave_reach)).max(1);
        let extra = u32::from(self.rules.brave_most - 256);
        low(u32::from(self.rules.brave_most) - extra * gap.min(reach) / reach)
    }

    /// I punti: la parte tagliata in percentuale, per il coraggio.
    fn points(&self, piece: &Polygon, bravery: u16) -> u16 {
        let whole = self.arena.double_area();
        let (part, whole) = reduce(piece.double_area().min(whole), whole);
        let (part, whole) = (u32::from(part.unsigned_abs()), u32::from(whole.unsigned_abs()));
        low((part * 100 * u32::from(bravery) + whole * 128) / (whole * 256))
    }

    /// L'arena.
    #[must_use]
    pub const fn arena(&self) -> &Polygon {
        &self.arena
    }

    /// La taglia dell'arena, in sedicesimi.
    #[must_use]
    pub const fn size(&self) -> u16 {
        self.size
    }

    /// L'inquilino.
    #[must_use]
    pub const fn tenant(&self) -> &Tenant {
        &self.tenant
    }

    /// Se l'inquilino trema, perché sta per scattare.
    #[must_use]
    pub fn trembles(&self) -> bool {
        #[cfg(feature = "full")]
        if self.world().dashes {
            return (WAIT - TREMBLE..WAIT).contains(&self.clock);
        }
        false
    }

    /// Dove non ci sono pareti: da dove uscirà l'inquilino, e da dove rientrerà.
    #[must_use]
    pub fn gates(&self) -> Option<(Point, Point)> {
        #[cfg(feature = "full")]
        if !self.world().walls {
            let end = |dir| self.tenant.end(&self.arena, &self.walls, dir).1;
            return Some((end(self.tenant.heading), end(self.tenant.heading.back())));
        }
        None
    }

    /// La lama, se sta correndo.
    #[must_use]
    pub const fn blade(&self) -> Option<&Blade> {
        self.blade.as_ref()
    }

    /// L'ultimo taglio riuscito.
    #[must_use]
    pub const fn slice(&self) -> Option<&Slice> {
        self.slice.as_ref()
    }

    /// Lo zoom in questo mondo: log₂, in 256-esimi.
    #[must_use]
    pub const fn zoom(&self) -> i16 {
        self.zoom
    }

    /// Lo zoom da quando è cominciata la partita: log₂, in 256-esimi.
    #[must_use]
    pub const fn depth(&self) -> u16 {
        self.deep.saturating_add_signed(self.zoom)
    }

    /// La direzione delle venature.
    #[must_use]
    pub const fn grain(&self) -> Dir {
        self.grain
    }

    /// Le regole del mondo di adesso.
    #[must_use]
    pub fn world(&self) -> &'static World {
        &self.worlds[self.world]
    }

    /// Quale mondo, nell'ordine in cui si incontrano.
    #[must_use]
    pub const fn world_index(&self) -> usize {
        self.world
    }

    /// Quanti mondi sono finiti.
    #[must_use]
    pub const fn finished(&self) -> u16 {
        self.finished
    }

    /// Le regole.
    #[must_use]
    pub const fn rules(&self) -> &Rules {
        &self.rules
    }
}

#[cfg(all(test, feature = "full"))]
mod full_tests;
#[cfg(test)]
mod tests;
