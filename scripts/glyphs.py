# /// script
# requires-python = ">=3.14"
# dependencies = ["fonttools==4.60.2", "shapely==2.1.2", "mapbox-earcut==1.0.3", "numpy==2.3.5"]
# ///
"""Rigenera le lettere del gioco dal font (ADR 0005, ADR 0015).

Legge `assets/fonts/LilitaOne-Regular.ttf` e scrive `crates/zakix_scene/src/font.rs`: per ogni
carattere l'avanzamento, i contorni già ridotti a segmenti e i triangoli che li riempiono. Poi le stesse
cifre ingrossate, che fanno da bordo, e le lettere di ZAKUN! già tagliate in due.

Dalla radice del repository:

    uv run scripts/glyphs.py

Senza cambiare il font, il file non cambia.
"""

from pathlib import Path

import mapbox_earcut
import numpy
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.ttLib import TTFont
from shapely.geometry import MultiPolygon, Polygon, box

ROOT = Path(__file__).resolve().parent.parent
FONT = ROOT / "assets/fonts/LilitaOne-Regular.ttf"
OUT = ROOT / "crates/zakix_scene/src/font.rs"

UNITS = 1024
LATIN = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
TEXT = "0123456789" + LATIN + LATIN.lower() + "àèéìòù×!'(),-.:?+"
BORDERED = "+0123456789"
WORD = "ZAKUN!"
# Quanto sporge il bordo, e dove passa il taglio, in parti di em.
BORDER = 0.075
CUT = 0.34
# Di quanto un segmento può scostarsi dalla curva.
TOLERANCE = 0.0025


def flatten(start, control, end, steps=8):
    for index in range(1, steps + 1):
        t = index / steps
        yield tuple((1 - t) ** 2 * a + 2 * t * (1 - t) * b + t * t * c for a, b, c in zip(start, control, end))


def outline(glyphs, name, scale):
    """Il glifo come poligoni, in em."""
    pen = DecomposingRecordingPen(glyphs)
    glyphs[name].draw(pen)
    rings, ring = [], []
    for operation, points in pen.value:
        match operation:
            case "moveTo":
                ring = [points[0]]
            case "lineTo":
                ring.append(points[0])
            case "qCurveTo":
                if points[-1] is None:
                    # Un contorno di soli punti di controllo comincia a metà fra l'ultimo e il primo.
                    begin = tuple((a + b) / 2 for a, b in zip(points[-2], points[0]))
                    ring, points = [begin], [*points[:-1], begin]
                controls = list(points[:-1])
                for index, control in enumerate(controls):
                    last = index + 1 == len(controls)
                    end = points[-1] if last else tuple((a + b) / 2 for a, b in zip(control, controls[index + 1]))
                    ring.extend(flatten(ring[-1], control, end))
            case "closePath" | "endPath":
                rings.append(Polygon([(x * scale, y * scale) for x, y in ring]).buffer(0))
            case _:
                raise ValueError(operation)
    # Un contorno dentro un altro è un buco.
    shape = Polygon()
    for ring in sorted(rings, key=lambda ring: -ring.area):
        shape = shape.symmetric_difference(ring)
    return shape


def polygons(shape):
    parts = shape.geoms if isinstance(shape, MultiPolygon) else [shape]
    return [part for part in parts if not part.is_empty and part.area > 1e-5]


class Table:
    def __init__(self):
        self.points, self.ends, self.triangles, self.glyphs = [], [], [], []

    def add(self, advance, shape):
        points, ends, triangles = [], [], []
        for part in polygons(shape.simplify(TOLERANCE)):
            part = part.normalize()
            first, rings, count = len(points), [], 0
            for ring in [part.exterior, *part.interiors]:
                corners = [(round(x * UNITS), round(y * UNITS)) for x, y in list(ring.coords)[:-1]]
                points.extend(corners)
                count += len(corners)
                rings.append(count)
                ends.append(len(points))
            indices = mapbox_earcut.triangulate_int32(
                numpy.array(points[first:], dtype=numpy.int32), numpy.array(rings, dtype=numpy.uint32)
            )
            triangles.extend([int(a) + first for a in indices[i : i + 3]] for i in range(0, len(indices), 3))
        assert len(points) < 256, "un indice sta in un byte"
        self.glyphs.append(
            (round(advance * UNITS), len(self.points), len(points), len(self.ends), len(ends), len(self.triangles), len(triangles))
        )
        self.points += points
        self.ends += ends
        self.triangles += triangles


def rows(items, width=108):
    line, out = "   ", []
    for item in items:
        if len(line) + len(item) + 2 > width:
            out.append(line)
            line = "   "
        line += f" {item},"
    return "\n".join([*out, line])


def main():
    font = TTFont(FONT)
    scale = 1 / font["head"].unitsPerEm
    glyphs, cmap, widths = font.getGlyphSet(), font.getBestCmap(), font["hmtx"]
    shape = lambda letter: outline(glyphs, cmap[ord(letter)], scale)
    advance = lambda letter: widths[cmap[ord(letter)]][0] * scale
    border = lambda form: form.buffer(BORDER, quad_segs=3)

    table = Table()
    for letter in TEXT:
        table.add(advance(letter), shape(letter))
    for letter in BORDERED:
        table.add(advance(letter), border(shape(letter)))
    for form in (lambda half: half, border):
        for half in (box(-9, CUT, 9, 9), box(-9, -9, 9, CUT)):
            for letter in WORD:
                table.add(advance(letter), form(shape(letter).intersection(half)))

    number = lambda value: f"{value:_}"
    space = round(advance(" ") * UNITS)
    OUT.write_text(
        f"""//! Le lettere, da Lilita One di Juan Montoreano, SIL Open Font License 1.1
//! (`assets/fonts/LilitaOne-OFL.txt`). Generato da `scripts/glyphs.py`: non si modifica a mano.

use crate::letters::Outline;

/// Quante unità fa un em.
pub const UNITS: i16 = {number(UNITS)};
/// Quanto avanza uno spazio.
pub const SPACE: i16 = {space};
/// I caratteri, nell'ordine delle lettere.
pub const TEXT: &str = "{TEXT}";
/// I caratteri che hanno anche il bordo, che seguono.
pub const BORDERED: &str = "{BORDERED}";
/// La parola tagliata in due: le metà di sopra, quelle di sotto, e i bordi delle une e delle altre.
pub const WORD: &str = "{WORD}";

#[rustfmt::skip]
pub static OUTLINES: [Outline; {len(table.glyphs)}] = [
{rows("Outline::new(" + ", ".join(map(number, glyph)) + ")" for glyph in table.glyphs)}
];

#[rustfmt::skip]
pub static POINTS: [[i16; 2]; {number(len(table.points))}] = [
{rows(f"[{number(x)}, {number(y)}]" for x, y in table.points)}
];

/// Dove finisce ogni contorno, contando i punti della lettera.
#[rustfmt::skip]
pub static ENDS: [u8; {number(len(table.ends))}] = [
{rows(map(str, table.ends))}
];

#[rustfmt::skip]
pub static TRIANGLES: [[u8; 3]; {number(len(table.triangles))}] = [
{rows(str(triangle) for triangle in table.triangles)}
];
"""
    )
    print(f"{len(table.glyphs)} lettere, {len(table.points)} punti, {len(table.triangles)} triangoli")


main()
