//! Dalla lista di disegno ai triangoli, già nelle coordinate della GPU.

use zakix_scene::{Color, List, Shape, Spot};

/// Quanti byte occupa un vertice: due `f32` per la posizione e quattro byte di colore.
pub const VERTEX: usize = 12;

type Flat = (f32, f32);

/// I triangoli di un quadro. Si riusa da un quadro all'altro, senza allocare di nuovo.
#[derive(Debug, Default)]
pub struct Mesh {
    /// I vertici, pronti per la GPU: tre per triangolo.
    pub bytes: Vec<u8>,
    /// Quanto vale un sedicesimo di punto, in larghezza e in altezza.
    scale: Flat,
    /// Quanti punti veri fa un sedicesimo: da qui quanti lati ha un disco.
    sharp: f32,
    color: [u8; 4],
}

fn flat(spot: Spot) -> Flat {
    (spot.x.into(), spot.y.into())
}

impl Mesh {
    /// I triangoli di `list` in un'immagine di `width` × `height` punti veri, dove un sedicesimo di punto
    /// della scena ne fa `sharp`.
    pub fn fill(&mut self, list: &List, (width, height): (u32, u32), sharp: f32) {
        self.bytes.clear();
        self.sharp = sharp;
        #[expect(clippy::cast_precision_loss, reason = "le misure di uno schermo stanno in un f32")]
        let side = |side: u32| 2.0 * sharp / side.max(1) as f32;
        self.scale = (side(width), side(height));
        for shape in list.shapes() {
            match *shape {
                Shape::Polygon(corners, color) => {
                    self.paint(list, color);
                    self.fan(&mut list.corners(corners).iter().copied().map(flat));
                }
                Shape::Line { from, to, width, color } => {
                    self.paint(list, color);
                    self.line(flat(from), flat(to), f32::from(width) / 2.0);
                }
                Shape::Disc { at, radius, color } => {
                    self.paint(list, color);
                    self.disc(flat(at), radius.into());
                }
                Shape::Letter(letter, color) => {
                    self.paint(list, color);
                    for corners in letter.triangles() {
                        let place = |corner: u8| flat(letter.place(letter.points()[usize::from(corner)]));
                        self.triangle(corners.map(place));
                    }
                }
            }
        }
    }

    /// Quanti vertici sono.
    #[must_use]
    pub fn vertices(&self) -> u32 {
        u32::try_from(self.bytes.len() / VERTEX).unwrap_or_default()
    }

    fn paint(&mut self, list: &List, color: Color) {
        let [red, green, blue] = list.palette.rgb(color);
        self.color = [red, green, blue, 255];
    }

    fn triangle(&mut self, corners: [Flat; 3]) {
        for (x, y) in corners {
            self.bytes.extend((x * self.scale.0 - 1.0).to_le_bytes());
            self.bytes.extend((1.0 - y * self.scale.1).to_le_bytes());
            self.bytes.extend(self.color);
        }
    }

    /// Un poligono convesso è un ventaglio di triangoli (ADR 0005).
    fn fan(&mut self, corners: &mut dyn Iterator<Item = Flat>) {
        let (Some(first), Some(mut before)) = (corners.next(), corners.next()) else { return };
        for corner in corners {
            self.triangle([first, before, corner]);
            before = corner;
        }
    }

    fn disc(&mut self, (x, y): Flat, radius: f32) {
        // Con questi lati il bordo si scosta dal cerchio di meno di un decimo di punto.
        let pixels = radius * self.sharp;
        let sides = if pixels < 4.0 {
            12_u8
        } else if pixels < 24.0 {
            24
        } else {
            64
        };
        let turn = std::f32::consts::TAU / f32::from(sides);
        self.fan(&mut (0..sides).map(|side| {
            let (sin, cos) = (f32::from(side) * turn).sin_cos();
            (x + cos * radius, y + sin * radius)
        }));
    }

    fn line(&mut self, from: Flat, to: Flat, half: f32) {
        let (x, y) = (to.0 - from.0, to.1 - from.1);
        let long = x.hypot(y);
        if long > 0.0 {
            let (x, y) = (x / long * half, y / long * half);
            let corners = [
                (from.0 - y, from.1 + x),
                (from.0 + y, from.1 - x),
                (to.0 + y, to.1 - x),
                (to.0 - y, to.1 + x),
            ];
            self.fan(&mut corners.into_iter());
        }
        self.disc(from, half);
        self.disc(to, half);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zakix_core::game::{Mode, Rules, Session};
    use zakix_scene::{Aim, Board, Language, Scene, View};

    fn picture() -> List {
        let session = Session::new(Rules::default(), Mode::Tension, 1).unwrap();
        let scene = Scene::new(&session, View::new(400, 300), true);
        let mut list = List::new();
        let board = Board { language: Language::English, best: 0, paused: false };
        scene.draw(&session, board, Aim::Nothing, 0, &mut list);
        list
    }

    /// I vertici, in coordinate della GPU.
    fn read(mesh: &Mesh) -> Vec<Flat> {
        let number = |bytes: &[u8]| f32::from_le_bytes(bytes.try_into().unwrap());
        mesh.bytes.chunks(VERTEX).map(|vertex| (number(&vertex[..4]), number(&vertex[4..8]))).collect()
    }

    fn mesh(draw: impl Fn(&mut Mesh)) -> Mesh {
        let mut mesh = Mesh { scale: (1.0, 1.0), sharp: 1.0, ..Mesh::default() };
        draw(&mut mesh);
        mesh
    }

    fn area(mesh: &Mesh) -> f32 {
        let corners = read(mesh);
        let triangle = |at: &[Flat]| {
            let (a, b, c) = (at[0], at[1], at[2]);
            ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs() / 2.0
        };
        corners.chunks(3).map(triangle).sum()
    }

    #[test]
    fn given_a_picture_then_it_is_all_triangles_within_the_screen() {
        let mut mesh = Mesh::default();
        mesh.fill(&picture(), (800, 600), 2.0 / 16.0);

        let corners = read(&mesh);

        assert_eq!(corners.len(), usize::try_from(mesh.vertices()).unwrap());
        assert!(corners.len() > 300 && corners.len() % 3 == 0);
        assert!(corners.iter().all(|(x, y)| x.abs() <= 1.01 && y.abs() <= 1.01));
        let again = mesh.bytes.clone();
        mesh.fill(&picture(), (800, 600), 2.0 / 16.0);
        assert_eq!(mesh.bytes, again, "un quadro non si aggiunge a quello prima");
    }

    #[test]
    fn given_a_disc_of_any_size_then_its_triangles_cover_it() {
        for radius in [2.0_f32, 10.0, 100.0] {
            let drawn = area(&mesh(|mesh| mesh.disc((50.0, 50.0), radius)));
            let whole = std::f32::consts::PI * radius * radius;

            assert!((drawn / whole - 1.0).abs() < 0.05, "{radius}: {drawn} {whole}");
        }
    }

    #[test]
    fn given_a_line_then_it_is_as_long_and_thick_as_asked_and_a_point_is_a_dot() {
        let dot = area(&mesh(|mesh| mesh.line((5.0, 5.0), (5.0, 5.0), 3.0)));
        let line = area(&mesh(|mesh| mesh.line((5.0, 5.0), (35.0, 45.0), 3.0)));

        assert!((line - dot - 50.0 * 6.0).abs() < 0.1, "{line} {dot}");
    }

    #[test]
    fn given_fewer_than_three_corners_then_there_is_nothing() {
        assert_eq!(mesh(|mesh| mesh.fan(&mut [(0.0, 0.0)].into_iter())).vertices(), 0);
        assert_eq!(mesh(|mesh| mesh.fan(&mut [(0.0, 0.0), (1.0, 1.0)].into_iter())).vertices(), 0);
    }
}
