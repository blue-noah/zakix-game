//! Il disegnatore: dalla lista al Canvas 2D (ADR 0005).

use std::f64::consts::TAU;

use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, Path2d};
use zakix_scene::{Color, Letter, List, Palette, Rgb, Shape, Spot};

pub struct Painter {
    context: CanvasRenderingContext2d,
    /// Quanti punti veri fa un sedicesimo di punto della scena.
    scale: f64,
    palette: Option<Palette>,
    styles: Vec<String>,
    /// Le lettere già disegnate una volta.
    letters: Vec<Option<Path2d>>,
}

fn style([red, green, blue]: Rgb) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}")
}

fn flat(spot: Spot) -> (f64, f64) {
    (spot.x.into(), spot.y.into())
}

impl Painter {
    pub fn new(canvas: &HtmlCanvasElement) -> Result<Self, JsValue> {
        let context = canvas.get_context("2d")?.ok_or("questo browser non ha un Canvas 2D")?.dyn_into()?;
        Ok(Self { context, scale: 1.0, palette: None, styles: Vec::new(), letters: Vec::new() })
    }

    /// Quanti punti veri fa un punto della scena.
    pub fn zoom(&mut self, scale: f64) {
        self.scale = scale / 16.0;
    }

    fn style(&self, color: Color) -> &str {
        &self.styles[color as usize]
    }

    pub fn draw(&mut self, list: &List, width: f64, height: f64) -> Result<(), JsValue> {
        if self.palette != Some(list.palette) {
            self.palette = Some(list.palette);
            self.styles = list.palette.colors().iter().copied().map(style).collect();
        }
        let context = self.context.clone();
        context.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0)?;
        context.set_fill_style_str(self.style(Color::Ground));
        context.fill_rect(0.0, 0.0, width, height);
        context.set_transform(self.scale, 0.0, 0.0, self.scale, 0.0, 0.0)?;
        context.set_line_cap("round");
        for shape in list.shapes() {
            match *shape {
                Shape::Polygon(corners, color) => {
                    context.begin_path();
                    for (x, y) in list.corners(corners).iter().copied().map(flat) {
                        context.line_to(x, y);
                    }
                    context.set_fill_style_str(self.style(color));
                    context.fill();
                }
                Shape::Line { from, to, width, color } => {
                    context.begin_path();
                    context.move_to(from.x.into(), from.y.into());
                    context.line_to(to.x.into(), to.y.into());
                    context.set_line_width(width.into());
                    context.set_stroke_style_str(self.style(color));
                    context.stroke();
                }
                Shape::Disc { at, radius, color } => {
                    context.begin_path();
                    context.arc(at.x.into(), at.y.into(), radius.max(0).into(), 0.0, TAU)?;
                    context.set_fill_style_str(self.style(color));
                    context.fill();
                }
                Shape::Letter(letter, color) => self.letter(letter, color)?,
            }
        }
        Ok(())
    }

    fn letter(&mut self, letter: Letter, color: Color) -> Result<(), JsValue> {
        let index = usize::from(letter.glyph);
        if self.letters.len() <= index {
            self.letters.resize(index + 1, None);
        }
        if self.letters[index].is_none() {
            self.letters[index] = Some(outline(letter)?);
        }
        let em = f64::from(letter.size) / f64::from(zakix_scene::font::UNITS) * self.scale;
        let (x, y) = (f64::from(letter.turn.x()) / 16_384.0 * em, f64::from(letter.turn.y()) / 16_384.0 * em);
        let (left, top) = flat(letter.at);
        self.context.save();
        self.context.set_transform(x, y, y, -x, left * self.scale, top * self.scale)?;
        self.context.set_fill_style_str(self.style(color));
        if let Some(path) = &self.letters[index] {
            self.context.fill_with_path_2d(path);
        }
        self.context.restore();
        Ok(())
    }
}

/// I contorni di una lettera, nelle sue unità.
fn outline(letter: Letter) -> Result<Path2d, JsValue> {
    let path = Path2d::new()?;
    let mut first = 0;
    for end in letter.ends() {
        let end = usize::from(*end);
        for [x, y] in &letter.points()[first..end] {
            path.line_to((*x).into(), (*y).into());
        }
        path.close_path();
        // Il prossimo contorno comincia da un punto suo.
        if let Some([x, y]) = letter.points().get(end) {
            path.move_to((*x).into(), (*y).into());
        }
        first = end;
    }
    Ok(path)
}
