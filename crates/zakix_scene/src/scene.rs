//! La scena: segue la partita passo per passo, e ne disegna i quadri.

use zakix_core::game::{Cut, Event, Events, Session};
use zakix_core::geometry::{Dir, Offset, Point, Polygon};

use crate::board::{Board, PAUSE, zakun_size};
use crate::letters::digits;
use crate::list::{List, Spot};
use crate::number::{ONE, blend, part, ratio, settle};
use crate::palette::{Color, PAINTS, Palette};
use crate::surface::Surface;
use crate::tenant::{AHEAD, Mood, Portrait, turn};
use crate::view::{DOT, Lens, View};

/// Quanto durano le animazioni, in passi.
const ZOOM: u8 = 26;
const FALL: u8 = 54;
const ZAKUN: u8 = 58;
const POINTS: u8 = 66;
const OFFENDED: u8 = 48;
const LAUGH: u8 = 60;
/// Un'animazione finita, o mai cominciata.
const STILL: u8 = u8::MAX;
/// La scossa di quando la lama si spezza, in sedicesimi.
const SHAKE: i16 = 9 * DOT;

/// Che cosa si sta mirando.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aim {
    /// Niente.
    Nothing,
    /// Con il dito o il mouse: la retta che si sta tracciando.
    Pointer(Cut),
    /// Con il cursore sul bordo.
    Cursor(Cut),
}

/// Il pezzo che cade.
#[derive(Debug, Clone, Copy)]
struct Fall {
    piece: Polygon,
    lens: Lens,
    points: u16,
    /// Quanto è girato.
    turned: Dir,
    age: u8,
}

/// La scena di una partita.
#[derive(Debug, Clone, Copy)]
pub struct Scene {
    view: View,
    /// Chi chiede meno movimento non vede scosse, rotazioni e rimbalzi.
    calm: bool,
    /// Dov'era l'arena prima dell'ultimo zoom, e da quanti passi.
    from: Lens,
    zoomed: u8,
    /// La lente dell'ultimo passo.
    seen: Lens,
    /// Dov'erano l'inquilino e la punta della lama un passo fa, e dove sono adesso.
    tenant: [Point; 2],
    tip: [Point; 2],
    look: Offset,
    surface: Surface,
    fall: Option<Fall>,
    /// I tagli riusciti in questo mondo.
    cuts: usize,
    since_zakun: u8,
    since_cut: u8,
    since_broken: u8,
    since_over: u8,
    shake: i16,
    steps: u8,
}

/// Un passo in più, fino a fermarsi.
fn older(age: u8) -> u8 {
    age.saturating_add(1)
}

impl Scene {
    /// La scena di una partita appena cominciata.
    #[must_use]
    pub fn new(session: &Session, view: View, calm: bool) -> Self {
        let game = session.game();
        let from = Lens::new(view, game.arena()).far();
        let at = game.tenant().at();
        Self {
            view,
            calm,
            from,
            zoomed: 0,
            seen: from,
            tenant: [at; 2],
            tip: [at; 2],
            look: AHEAD,
            surface: Surface::new(game),
            fall: None,
            cuts: 0,
            since_zakun: STILL,
            since_cut: STILL,
            since_broken: STILL,
            since_over: STILL,
            shake: 0,
            steps: 0,
        }
    }

    /// Lo schermo ha cambiato misura: si ridisegna tutto al suo posto.
    pub fn resize(&mut self, session: &Session, view: View) {
        self.view = view;
        self.zoomed = ZOOM;
        self.fall = None;
        self.seen = self.lens(session);
    }

    /// Dove va a finire l'arena in questo momento.
    fn lens(&self, session: &Session) -> Lens {
        let to = Lens::new(self.view, session.game().arena());
        self.from.toward(to, settle(ratio(self.zoomed.into(), ZOOM.into())))
    }

    /// Il punto dell'arena sotto un punto dello schermo, in punti interi.
    #[must_use]
    pub fn point(&self, session: &Session, x: i16, y: i16) -> Point {
        self.view.arena(self.lens(session), x, y)
    }

    /// Il taglio di chi trascina da un punto dello schermo a un altro. Niente se sono troppo vicini.
    #[must_use]
    pub fn drag(&self, session: &Session, from: (i16, i16), to: (i16, i16)) -> Option<Cut> {
        let way = Offset { x: to.0.saturating_sub(from.0), y: from.1.saturating_sub(to.1) };
        let far = way.squared() >= 22 * 22;
        far.then(|| Cut { from: self.point(session, from.0, from.1), dir: Dir::toward(way).0 })
    }

    /// Segue la partita. Va chiamata dopo ogni passo, con i suoi eventi.
    pub fn step(&mut self, session: &Session, events: Events) {
        let game = session.game();
        self.steps = self.steps.wrapping_add(1);
        for age in [
            &mut self.zoomed,
            &mut self.since_zakun,
            &mut self.since_cut,
            &mut self.since_broken,
            &mut self.since_over,
        ] {
            *age = older(*age);
        }
        self.shake = part(self.shake, ONE / 8 * 7);
        if let Some(fall) = &mut self.fall {
            fall.age = older(fall.age);
            if !self.calm {
                // Da fermo prende velocità: a ogni passo gira di un trentaduesimo di radiante.
                fall.turned = fall.turned.turned(Dir::toward(Offset { x: 16_376, y: 512 }).0);
            }
        }
        if let (true, Some(slice)) = (events.has(Event::Cut), game.slice()) {
            let lens = self.seen;
            self.fall =
                Some(Fall { piece: slice.piece, lens, points: slice.points, turned: Dir::RIGHT, age: 0 });
            self.from = lens.before(slice.fit);
            self.zoomed = 0;
            self.cuts += 1;
            self.since_cut = 0;
        }
        if events.has(Event::NewWorld) {
            self.from = Lens::new(self.view, game.arena()).far();
            self.fall = None;
            self.cuts = 0;
        }
        if events.has(Event::Zakun) {
            self.since_zakun = 0;
            self.shake = SHAKE / 2;
        }
        if events.has(Event::Broken) {
            self.since_broken = 0;
            self.shake = SHAKE;
        }
        if events.has(Event::Over) {
            self.since_over = 0;
        }
        self.follow(session, events);
        self.surface.step(game, events);
        self.seen = self.lens(session);
    }

    /// L'inquilino, la punta della lama e lo sguardo.
    fn follow(&mut self, session: &Session, events: Events) {
        let game = session.game();
        let tenant = game.tenant();
        let mut before = self.tenant[1];
        if let (true, Some(slice)) = (events.has(Event::Cut), game.slice()) {
            before = slice.fit.apply(before);
        }
        if events.has(Event::NewWorld) || events.has(Event::Crossed) {
            before = tenant.at();
        }
        self.tenant = [before, tenant.at()];
        let mut toward = tenant.heading();
        if let Some(blade) = game.blade() {
            let before = if events.has(Event::Launched) { blade.from() } else { self.tip[1] };
            self.tip = [before, blade.tip()];
            toward = Dir::toward(blade.tip() - tenant.at()).0;
        }
        self.look = turn(self.look, toward.x(), -toward.y());
    }

    /// Che faccia fa l'inquilino.
    fn mood(&self, session: &Session) -> Mood {
        let game = session.game();
        if self.since_broken < LAUGH {
            Mood::Laughing
        } else if game.blade().is_some() {
            let gap = self.tip[1] - self.tenant[1];
            let near = u32::from(game.tenant().radius().unsigned_abs()) * 4;
            // Entro quattro raggi.
            if gap.squared().max(near * near) == near * near { Mood::Tight } else { Mood::Amazed }
        } else if self.since_cut < OFFENDED {
            Mood::Offended
        } else {
            Mood::Calm
        }
    }

    /// Scrive un quadro. `moment` è a che punto si è fra il passo di prima e l'ultimo, con 14 bit dopo la
    /// virgola: gli schermi più veloci dei passi vedono comunque un movimento continuo.
    pub fn draw(&self, session: &Session, board: Board, aim: Aim, moment: i16, list: &mut List) {
        let game = session.game();
        list.clear();
        let turning = part(255, ONE - ratio(self.zoomed.into(), ZOOM.into()));
        let fallen = self.fall.map_or(0, |fall| part(230, ratio(fall.age.into(), FALL.into())));
        let byte = |value: i16| u8::try_from(value).unwrap_or(u8::MAX);
        list.palette = Palette::new(&PAINTS[game.world_index()], self.cuts, byte(turning), byte(fallen));

        // La scossa cambia verso a ogni passo, senza consumare il caso della partita.
        let shaken = |most: i16| if self.steps & 2 == 0 { most } else { -most };
        let (x, y) = (shaken(self.shake), -shaken(self.shake / 2));
        let lens = if self.calm { self.lens(session) } else { self.lens(session).moved(x, y) };

        let slab = || game.arena().points().iter().map(|point| lens.place(*point));
        list.polygon(slab().map(|spot| spot.moved(7 * DOT, 11 * DOT)), Color::Shadow);
        self.piece(list);
        list.polygon(slab(), Color::Slab);
        self.surface.draw(game, lens, list);
        for (from, to) in slab().zip(slab().cycle().skip(1)) {
            list.line(from, to, 3 * DOT, Color::Rim);
        }

        let between = |[before, now]: [Point; 2]| {
            let (before, now) = (lens.place(before), lens.place(now));
            Spot { x: blend(before.x, now.x, moment), y: blend(before.y, now.y, moment) }
        };
        let radius = lens.length(game.tenant().radius());
        // Gli anelli del vuoto: da dove esce, e da dove rientra.
        if let Some((exit, entry)) = game.gates() {
            for (gate, color) in [(entry, Color::Light), (exit, Color::Gold)] {
                list.disc(lens.place(gate), radius, color);
                list.disc(lens.place(gate), radius / 4 * 3, Color::Slab);
            }
        }
        let mut at = between(self.tenant);
        if game.trembles() && !self.calm {
            at = at.moved(shaken(radius / 8), 0);
        }
        let tenant = Portrait { at, radius, look: self.look, mood: self.mood(session) };
        tenant.shade(list);

        // Gli effetti stanno sotto la lama e l'inquilino: non nascondono mai ciò che fa perdere.
        self.zakun(list);
        self.points(list);
        Self::aim(session, aim, lens, list);
        if let Some(blade) = game.blade() {
            let (from, tip) = (lens.place(blade.from()), between(self.tip));
            list.line(from, tip, 9 * DOT, Color::Ink);
            list.line(from, tip, 4 * DOT, Color::Light);
            list.disc(tip, 7 * DOT, Color::Light);
        }
        board.header(session, self.view, list);
        if self.card(session) {
            board.card(session, self.view, list);
        } else {
            tenant.draw(list);
        }
    }

    /// Se si vede la scheda di fine partita: da quel momento si può ricominciare.
    #[must_use]
    pub fn card(&self, session: &Session) -> bool {
        session.over() && self.since_over >= PAUSE
    }

    /// Il pezzo che cade: gira, rimpicciolisce verso il centro e si perde nel buio.
    fn piece(&self, list: &mut List) {
        let Some(fall) = self.fall.filter(|fall| fall.age < FALL) else { return };
        let at = ratio(fall.age.into(), FALL.into());
        let near = ONE - part(part(at, at), ONE / 20 * 17);
        let middle = fall.lens.place(fall.piece.middle());
        // Si stacca dall'arena: prima di cadere scivola un po' via.
        let away =
            Dir::toward(Offset { x: middle.x - self.view.center().x, y: middle.y - self.view.center().y }).0;
        let slide = part(30 * DOT, settle(at));
        let pivot = middle.moved(part(away.x(), slide), part(away.y(), slide));
        for (near, color) in [(near / 16 * 15, Color::PieceSide), (near, Color::Piece)] {
            let corner = |point: &Point| {
                let spot = fall.lens.place(*point);
                let (x, y) = (spot.x - middle.x, spot.y - middle.y);
                let (across, down) = (fall.turned.x(), fall.turned.y());
                let turned = pivot.moved(part(x, across) - part(y, down), part(x, down) + part(y, across));
                self.view.deep(turned, near)
            };
            list.polygon(fall.piece.points().iter().map(corner), color);
        }
    }

    /// ZAKUN! appare con un rimbalzo, poi la metà di sotto scivola via e cade.
    fn zakun(&self, list: &mut List) {
        if self.since_zakun >= ZAKUN {
            return;
        }
        let size = zakun_size(self.view);
        let age = u16::from(self.since_zakun);
        let center = self.view.center();
        let (mut upper, mut lower, mut shown) = (center, center, size);
        if !self.calm {
            let early = ONE - ratio(age, 7);
            let late = ratio(age.saturating_sub(17), 41);
            let fallen = part(part(late, late), size);
            upper = center.moved(-(part(late, size) / 8), 0);
            lower = center.moved(part(late, size) / 3, fallen + fallen / 2);
            shown = part(size, ONE - ratio(age.saturating_sub(46), 12));
            shown = shown.saturating_add(part(part(early, early), size));
        }
        list.zakun(upper, lower, shown, Dir::toward(Offset { x: 1_630, y: -164 }).0);
    }

    /// I punti guadagnati, che salgono da dove è caduto il pezzo.
    fn points(&self, list: &mut List) {
        let Some(fall) = self.fall.filter(|fall| fall.age < POINTS) else { return };
        let spot = fall.lens.place(fall.piece.middle());
        let rise = if self.calm { 0 } else { i16::from(fall.age) * DOT / 2 };
        // Non si sovrappongono a ZAKUN!
        let top = self.view.center().y - zakun_size(self.view);
        let low = self.view.height() - 60 * DOT;
        let y = if self.since_zakun < ZAKUN { top } else { spot.y.clamp(110 * DOT, low) };
        let at = Spot { x: spot.x.clamp(60 * DOT, self.view.width() - 60 * DOT), y: y - rise };
        list.sign("+".chars().chain(digits(fall.points.into())), at, 30 * DOT);
    }

    /// La retta che si sta mirando, a puntini, e il cursore.
    fn aim(session: &Session, aim: Aim, lens: Lens, list: &mut List) {
        let (Aim::Pointer(cut) | Aim::Cursor(cut)) = aim else { return };
        if session.over() {
            return;
        }
        if let (None, Some(split)) = (session.game().blade(), session.game().split(cut)) {
            let (from, to) = (lens.place(split.entry), lens.place(split.exit));
            for dot in 0..24 {
                let at = ratio(dot, 23);
                let spot = Spot { x: blend(from.x, to.x, at), y: blend(from.y, to.y, at) };
                list.disc(spot, 2 * DOT, Color::Ink);
            }
            if matches!(aim, Aim::Pointer(_)) {
                list.disc(from, 7 * DOT, Color::Light);
            }
        }
        if matches!(aim, Aim::Cursor(_)) {
            // Una freccia sul bordo, che guarda dove si taglia.
            let at = lens.place(cut.from);
            let (x, y) = (cut.dir.x(), -cut.dir.y());
            let spot = |ahead: i16, aside: i16| {
                let (ahead, aside) = (ahead * DOT, aside * DOT);
                at.moved(part(ahead, x) - part(aside, y), part(ahead, y) + part(aside, x))
            };
            list.polygon([spot(-28, -16), spot(6, 0), spot(-28, 16)].into_iter(), Color::Ink);
            list.polygon([spot(-24, -10), spot(0, 0), spot(-24, 10)].into_iter(), Color::Gold);
        }
    }
}

#[cfg(test)]
mod tests;
