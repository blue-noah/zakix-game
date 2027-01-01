//! Gioca da solo e salva dei quadri in `snapshots/`, senza finestra (docs/architettura.md, punto 5):
//! `make snapshot`.
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "qui si dipinge un'immagine, non si gioca"
)]

use std::{fs, io};

use zakix_core::game::{Cursor, Cut, Event, Hand, Mode, Rules, Session, WORLDS};
use zakix_core::geometry::{Dir, Offset};
use zakix_scene::{Aim, Board, Color, Language, List, Rgb, Scene, Shape, Spot, View};

/// I campioni per lato di ogni punto: 4 × 4.
const SAMPLES: usize = 4;

type Flat = (f32, f32);

fn flat(spot: Spot) -> Flat {
    (f32::from(spot.x) / 16.0, f32::from(spot.y) / 16.0)
}

fn inside(polygon: &[Flat], (x, y): Flat) -> bool {
    let sides = (0..polygon.len()).map(|index| {
        let (a, b) = (polygon[index], polygon[(index + 1) % polygon.len()]);
        (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0)
    });
    sides.clone().all(|side| side >= 0.0) || sides.clone().all(|side| side <= 0.0)
}

struct Image {
    width: usize,
    height: usize,
    samples: Vec<Rgb>,
}

impl Image {
    /// Colora i campioni che stanno `within`, cercandoli intorno ai punti dati.
    fn fill(&mut self, around: &[Flat], grow: f32, rgb: Rgb, within: impl Fn(Flat) -> bool) {
        let scale = SAMPLES as f32;
        let (columns, rows) = (self.width * SAMPLES, self.height * SAMPLES);
        let range = |along: fn(&Flat) -> f32, limit: usize| {
            let (mut least, mut most) = (f32::MAX, f32::MIN);
            for at in around {
                (least, most) = (least.min(along(at)), most.max(along(at)));
            }
            let sample = |value: f32| (value.max(0.0) * scale) as usize;
            sample(least - grow)..limit.min(sample(most + grow) + 1)
        };
        let across = range(|at| at.0, columns);
        for row in range(|at| at.1, rows) {
            for column in across.clone() {
                if within(((column as f32 + 0.5) / scale, (row as f32 + 0.5) / scale)) {
                    self.samples[row * columns + column] = rgb;
                }
            }
        }
    }

    fn draw(list: &List, width: usize, height: usize) -> Self {
        let ground = list.palette.rgb(Color::Ground);
        let mut image = Self { width, height, samples: vec![ground; width * height * SAMPLES * SAMPLES] };
        for shape in list.shapes() {
            match *shape {
                Shape::Polygon(corners, color) => {
                    let corners: Vec<Flat> = list.corners(corners).iter().copied().map(flat).collect();
                    image.fill(&corners, 0.0, list.palette.rgb(color), |at| inside(&corners, at));
                }
                Shape::Line { from, to, width, color } => {
                    let (a, b, radius) = (flat(from), flat(to), f32::from(width) / 32.0);
                    let way = (b.0 - a.0, b.1 - a.1);
                    let long = (way.0 * way.0 + way.1 * way.1).max(1e-6);
                    image.fill(&[a, b], radius, list.palette.rgb(color), |at| {
                        let t = (((at.0 - a.0) * way.0 + (at.1 - a.1) * way.1) / long).clamp(0.0, 1.0);
                        (at.0 - a.0 - way.0 * t).hypot(at.1 - a.1 - way.1 * t) <= radius
                    });
                }
                Shape::Disc { at: center, radius, color } => {
                    let (center, radius) = (flat(center), f32::from(radius) / 16.0);
                    image.fill(&[center], radius, list.palette.rgb(color), |at| {
                        (at.0 - center.0).hypot(at.1 - center.1) <= radius
                    });
                }
                Shape::Letter(letter, color) => {
                    for corners in letter.triangles() {
                        let corners =
                            corners.map(|index| flat(letter.place(letter.points()[usize::from(index)])));
                        image.fill(&corners, 0.0, list.palette.rgb(color), |at| inside(&corners, at));
                    }
                }
            }
        }
        image
    }

    /// Un PNG senza compressione: bastano due somme di controllo.
    fn png(&self) -> Vec<u8> {
        let mut raw = Vec::new();
        for y in 0..self.height {
            raw.push(0);
            for x in 0..self.width {
                let mut sum = [0_usize; 3];
                for index in 0..SAMPLES * SAMPLES {
                    let (row, column) = (y * SAMPLES + index / SAMPLES, x * SAMPLES + index % SAMPLES);
                    let sample = self.samples[row * self.width * SAMPLES + column];
                    for (sum, channel) in sum.iter_mut().zip(sample) {
                        *sum += usize::from(channel);
                    }
                }
                raw.extend(sum.map(|sum| (sum / (SAMPLES * SAMPLES)) as u8));
            }
        }
        let mut data = vec![0x78, 1];
        let blocks = raw.chunks(0xFFFF);
        let last = blocks.len() - 1;
        for (index, block) in blocks.enumerate() {
            let length = block.len() as u16;
            data.push(u8::from(index == last));
            data.extend(length.to_le_bytes());
            data.extend((!length).to_le_bytes());
            data.extend(block);
        }
        let (one, two) = raw.iter().fold((1_u32, 0_u32), |(one, two), byte| {
            let one = (one + u32::from(*byte)) % 65_521;
            (one, (two + one) % 65_521)
        });
        data.extend(((two << 16) | one).to_be_bytes());

        let size = |side: usize| (side as u32).to_be_bytes();
        let header = [&size(self.width)[..], &size(self.height), &[8, 2, 0, 0, 0]].concat();
        let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
        for (kind, body) in [(b"IHDR", header), (b"IDAT", data), (b"IEND", Vec::new())] {
            file.extend(size(body.len()));
            let named = [&kind[..], &body].concat();
            let crc = named.iter().fold(u32::MAX, |crc, byte| {
                (0..8).fold(crc ^ u32::from(*byte), |crc, _| (crc >> 1) ^ ((crc & 1) * 0xEDB8_8320))
            });
            file.extend(named);
            file.extend((!crc).to_be_bytes());
        }
        file
    }
}

/// Un taglio accanto all'inquilino, a tanti quarti del suo raggio: spesso riesce, e fa ZAKUN!
fn cut(session: &Session, quarters: i16) -> Cut {
    let tenant = session.game().tenant();
    let from = tenant.at() + tenant.heading().left().times(tenant.radius() / 4 * quarters);
    Cut { from, dir: tenant.heading().turned(Dir::toward(Offset { x: 8, y: 1 }).0) }
}

fn main() -> io::Result<()> {
    fs::create_dir_all("snapshots")?;
    let board = Board { language: Language::Italian, best: 900, paused: false };
    let mut list = List::new();
    for (name, width, height) in [("telefono", 375_u16, 740_u16), ("scrivania", 1_280, 800)] {
        let mut save = |session: &Session, scene: &Scene, aim: Aim, name: String| {
            scene.draw(session, board, aim, 16_384, &mut list);
            println!("{name}: {} forme, {} vertici", list.shapes().len(), list.used());
            fs::write(format!("snapshots/{name}.png"), Image::draw(&list, width.into(), height.into()).png())
        };
        let rules = Rules { goal: 700, ..Rules::default() };
        let mut session = Session::new(rules, Mode::Flow, 7).expect("le regole vanno bene");
        let mut scene = Scene::new(&session, View::new(width, height), false);
        let mut left: Vec<(usize, &str)> = (0..WORLDS.len())
            .flat_map(|world| ["fermo", "lama", "zakun", "cade"].map(|moment| (world, moment)))
            .collect();
        let (mut wait, mut zakun, mut fell) = (50, 0_u32, 0_u32);
        for _ in 0..100_000 {
            let ready = session.game().blade().is_none() && wait == 0;
            let events = session.step(ready.then(|| cut(&session, 7)), Hand::Cursor);
            wait = if ready { 40 } else { u32::saturating_sub(wait, 1) };
            scene.step(&session, events);
            zakun = if events.has(Event::Zakun) { 1 } else { zakun + 1 };
            fell = if events.has(Event::Cut) { 1 } else { fell + 1 };
            let game = session.game();
            let along = game.blade().map_or(0, |blade| (blade.tip() - blade.from()).squared());
            let now = [
                ("fermo", game.blade().is_none() && wait == 1),
                ("lama", along > 9_000 * 9_000),
                ("zakun", zakun == 26),
                ("cade", fell == 16 && game.zoom() > 200),
            ];
            let found = now.iter().filter(|(_, now)| *now).map(|(moment, _)| (game.world_index(), *moment));
            let Some(found) = found.into_iter().find(|found| left.contains(found)) else { continue };
            left.retain(|other| *other != found);
            let aim = Cursor::new(game.arena(), game.arena().points()[0]).cut(game);
            let aim = aim.filter(|_| found.1 == "fermo").map_or(Aim::Nothing, Aim::Cursor);
            save(&session, &scene, aim, format!("{name}-{}-{}", found.0 + 1, found.1))?;
            if left.is_empty() {
                break;
            }
        }
        // Una partita finita male.
        let mut session = Session::new(Rules::default(), Mode::Tension, 7).expect("le regole vanno bene");
        let mut scene = Scene::new(&session, View::new(width, height), false);
        for _ in 0..240 {
            let events = session.step(Some(cut(&session, 0)), Hand::Cursor);
            scene.step(&session, events);
        }
        save(&session, &scene, Aim::Nothing, format!("{name}-fine"))?;
    }
    Ok(())
}
