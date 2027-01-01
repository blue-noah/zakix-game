//! La geometria dell'arena: poligoni convessi, tagli dritti, rimbalzi (ADR 0003).

mod polygon;
mod vector;

pub use polygon::{Fit, MAX_SIDES, Measure, Polygon, Split, Walls};
pub use vector::{Dir, LIMIT, Offset, Point};
