//! I colori: sedici per quadro, perché l'MSX non ne ha di più (ADR 0005, ADR 0015).

/// Rosso, verde e blu, da 0 a 255.
pub type Rgb = [u8; 3];

/// A che cosa serve ogni colore. Che colore è, lo dice la [`Palette`] del quadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Color {
    /// Il buio sotto la lastra.
    Ground,
    /// L'ombra della lastra.
    Shadow,
    /// Il pezzo che cade, e il suo spessore.
    Piece,
    /// Lo spessore del pezzo che cade.
    PieceSide,
    /// La lastra.
    Slab,
    /// Il bordo chiaro della lastra.
    Rim,
    /// L'ombra dell'inquilino.
    Shade,
    /// I disegni scuri della superficie.
    Detail,
    /// I disegni chiari della superficie.
    Bright,
    /// Il ciuffo e il contorno dell'inquilino.
    Dark,
    /// L'inquilino.
    Body,
    /// Occhi, lama e scritte.
    Light,
    /// Pupille, bordi delle scritte.
    Ink,
    /// L'oro di ZAKUN!
    Gold,
    /// Il tempo che sta per finire.
    Alarm,
}

const COLORS: usize = 16;
const LIGHT: Rgb = [0xFF, 0xF6, 0xEE];
const INK: Rgb = [0x2B, 0x10, 0x38];
const GOLD: Rgb = [0xFF, 0xC2, 0x3D];
const CORAL: Rgb = [0xFF, 0x6B, 0x4A];

/// I colori di un mondo.
#[derive(Debug, Clone, Copy)]
pub struct Paint {
    ground: Rgb,
    /// Quelli della lastra: cambiano a ogni taglio.
    slabs: &'static [Rgb],
    /// I disegni della superficie, scuri e chiari: verso quale colore va la lastra, e quanto.
    detail: (Rgb, u8),
    bright: (Rgb, u8),
    /// L'inquilino: il contorno e il corpo.
    tenant: [Rgb; 2],
}

const PAPER: Paint = Paint {
    ground: INK,
    slabs: &[CORAL, GOLD, [0x2E, 0xC4, 0xA6], [0x4A, 0xA8, 0xFF], [0xF5, 0x8B, 0xC0], [0xB8, 0xE0, 0x4A]],
    detail: (INK, 61),
    bright: (LIGHT, 72),
    tenant: [INK, [0x5A, 0x2B, 0x70]],
};

const WOOD: Paint = Paint {
    ground: [0x33, 0x17, 0x0F],
    slabs: &[[0xE5, 0x9A, 0x52], [0xD1, 0x83, 0x40], [0xEF, 0xB8, 0x70], [0xC9, 0x74, 0x3C]],
    ..PAPER
};

#[cfg(feature = "full")]
const GRASS: Paint = Paint {
    ground: [0x2C, 0x1C, 0x10],
    slabs: &[[0x7C, 0xC2, 0x42], [0x69, 0xB1, 0x3A], [0x92, 0xCF, 0x4E], [0x5A, 0xA3, 0x36]],
    detail: ([0x2C, 0x1C, 0x10], 72),
    bright: ([0xF4, 0xFF, 0xB0], 110),
    ..PAPER
};

#[cfg(feature = "full")]
const VOID: Paint = Paint {
    ground: [0x09, 0x07, 0x16],
    slabs: &[[0x35, 0x46, 0xA8], [0x4A, 0x3A, 0xA0], [0x2D, 0x5B, 0xB0], [0x5A, 0x3F, 0x9C]],
    detail: (LIGHT, 110),
    bright: ([0xFF, 0xE9, 0xA8], 240),
    tenant: [CORAL, GOLD],
};

/// I colori dei mondi, nell'ordine in cui si incontrano.
pub const PAINTS: &[Paint] = &[
    PAPER,
    WOOD,
    #[cfg(feature = "full")]
    GRASS,
    #[cfg(feature = "full")]
    VOID,
];

/// Un colore portato verso un altro, in 256-esimi.
fn mix(from: Rgb, to: Rgb, part: u8) -> Rgb {
    let mut mixed = from;
    for (channel, to) in mixed.iter_mut().zip(to) {
        let (from, to, part) = (u16::from(*channel), u16::from(to), u16::from(part));
        // La somma dei pesi è 256: il risultato sta in un byte.
        [*channel, _] = (((from * (256 - part) + to * part) >> 8) & 0xFF).to_le_bytes();
    }
    mixed
}

/// Che colore è ogni [`Color`] in un quadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette([Rgb; COLORS]);

impl Palette {
    pub(crate) const BLACK: Self = Self([[0; 3]; COLORS]);

    /// Tutti, nell'ordine di [`Color`].
    #[must_use]
    pub const fn colors(&self) -> &[Rgb; COLORS] {
        &self.0
    }

    /// Il colore.
    #[must_use]
    pub const fn rgb(&self, color: Color) -> Rgb {
        self.0[color as usize]
    }

    /// I colori di un mondo dopo `cuts` tagli. `turning` dice quanto manca, in 256-esimi, perché la lastra
    /// finisca di cambiare colore; `fallen` quanto il pezzo si è già perso nel buio.
    pub(crate) fn new(paint: &Paint, cuts: usize, turning: u8, fallen: u8) -> Self {
        let slab = |cuts: usize| paint.slabs[cuts % paint.slabs.len()];
        let before = slab(cuts + paint.slabs.len() - 1);
        // Una lastra nuova ha già il suo colore.
        let now = if cuts == 0 { slab(0) } else { mix(slab(cuts), before, turning) };
        let piece = mix(before, paint.ground, fallen);
        let mut palette = Self::BLACK;
        for (color, rgb) in [
            (Color::Ground, paint.ground),
            (Color::Shadow, mix(paint.ground, [0; 3], 115)),
            (Color::Piece, piece),
            (Color::PieceSide, mix(piece, paint.ground, 140)),
            (Color::Slab, now),
            (Color::Rim, mix(now, LIGHT, 166)),
            (Color::Shade, mix(now, INK, 76)),
            (Color::Detail, mix(now, paint.detail.0, paint.detail.1)),
            (Color::Bright, mix(now, paint.bright.0, paint.bright.1)),
            (Color::Dark, paint.tenant[0]),
            (Color::Body, paint.tenant[1]),
            (Color::Light, LIGHT),
            (Color::Ink, INK),
            (Color::Gold, GOLD),
            (Color::Alarm, CORAL),
        ] {
            palette.0[color as usize] = rgb;
        }
        palette
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_two_colours_when_mixing_then_each_channel_goes_part_of_the_way() {
        assert_eq!(mix([0, 100, 255], [255, 200, 255], 128), [127, 150, 255]);
        assert_eq!(mix([1, 2, 3], [9, 9, 9], 0), [1, 2, 3]);
    }

    #[test]
    fn given_every_world_then_it_has_its_colours() {
        assert_eq!(PAINTS.len(), zakix_core::game::WORLDS.len());
    }

    #[test]
    fn given_a_cut_then_the_slab_goes_from_the_old_colour_to_the_new_one_and_the_piece_keeps_the_old() {
        let colors = |cuts, turning, fallen| Palette::new(&PAPER, cuts, turning, fallen);

        assert_eq!(colors(0, 200, 0).rgb(Color::Slab), CORAL);
        assert_eq!(colors(7, 0, 0).rgb(Color::Slab), GOLD);
        assert_eq!(colors(1, 0, 0).rgb(Color::Piece), CORAL);
        assert_eq!(colors(1, 128, 0).rgb(Color::Slab), mix(GOLD, CORAL, 128));
        assert_eq!(colors(1, 0, 200).rgb(Color::Piece), mix(CORAL, INK, 200));
    }

    /// Quanto è chiaro un colore, a occhio, in 1 000-esimi.
    fn luma([red, green, blue]: Rgb) -> u32 {
        u32::from(red) * 299 + u32::from(green) * 587 + u32::from(blue) * 114
    }

    #[test]
    fn given_every_slab_then_the_tenant_and_the_rim_stand_out() {
        for paint in PAINTS {
            for cuts in 0..paint.slabs.len() {
                let palette = Palette::new(paint, cuts, 0, 0);
                let apart = |one, other| luma(palette.rgb(one)).abs_diff(luma(palette.rgb(other)));

                assert!(apart(Color::Body, Color::Slab) > 40_000, "{palette:?}");
                assert!(apart(Color::Slab, Color::Ground) > 40_000, "{palette:?}");
                assert!(apart(Color::Rim, Color::Ground) > 100_000, "{palette:?}");
            }
        }
    }
}
