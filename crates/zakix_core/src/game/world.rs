//! I mondi: righe di dati (ADR 0006). Nomi, colori e suoni stanno nella scena e nell'audio.

use crate::geometry::Dir;

/// Un mondo: la forma della lastra e la regola del suo materiale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct World {
    /// Quanti lati ha la lastra nuova.
    pub sides: u8,
    /// Verso dove sta il primo vertice, prima della rotazione a caso.
    pub start: Dir,
    /// L'angolo da un vertice al successivo.
    pub turn: Dir,
    /// La velocità della lama secondo la direzione.
    pub blade: BladePace,
    /// Se le pareti fermano l'inquilino. Altrimenti esce, e rientra dal capo opposto.
    pub walls: bool,
    /// Se l'inquilino sta quasi fermo e poi scatta.
    pub dashes: bool,
}

/// La velocità della lama secondo l'angolo con le venature, in 256-esimi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BladePace {
    /// Di traverso.
    pub across: u16,
    /// Quanto si aggiunge lungo le venature, per il coseno dell'angolo.
    pub along: u16,
}

/// I mondi di questa edizione, nell'ordine in cui si incontrano.
#[cfg(not(feature = "full"))]
pub static WORLDS: &[World] = FREE;

/// I mondi di questa edizione, nell'ordine in cui si incontrano.
#[cfg(feature = "full")]
pub static WORLDS: &[World] = &[PAPER, WOOD, GRASS, VOID];

/// I mondi che ci sono in ogni edizione: la sfida del giorno usa solo questi (ADR 0009).
pub static FREE: &[World] = &[PAPER, WOOD];

/// La lama che non bada alla direzione.
const PLAIN: BladePace = BladePace { across: 256, along: 0 };

/// La carta: un esagono, e nessuna regola in più.
const PAPER: World = World {
    sides: 6,
    start: Dir::raw(15_775, 4_427),
    turn: Dir::raw(8_192, 14_189),
    blade: PLAIN,
    walls: true,
    dashes: false,
};

/// Il legno: un quadrato, e la lama corre lungo le venature.
const WOOD: World = World {
    sides: 4,
    start: Dir::raw(14_091, 8_359),
    turn: Dir::raw(0, 16_384),
    blade: BladePace { across: 128, along: 307 },
    walls: true,
    dashes: false,
};

/// L'erba: un pentagono, dove bisogna scegliere il momento.
#[cfg(feature = "full")]
const GRASS: World = World {
    sides: 5,
    start: Dir::raw(15_225, 6_052),
    turn: Dir::raw(5_063, 15_582),
    blade: PLAIN,
    walls: true,
    dashes: true,
};

/// Il vuoto: quasi un cerchio, e niente pareti.
#[cfg(feature = "full")]
const VOID: World = World {
    sides: 16,
    start: Dir::raw(16_360, -879),
    turn: Dir::raw(15_137, 6_270),
    blade: PLAIN,
    walls: false,
    dashes: false,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_an_edition_when_listing_its_worlds_then_the_paid_ones_are_only_in_the_full_one() {
        let sides: std::vec::Vec<u8> = WORLDS.iter().map(|world| world.sides).collect();

        let paid = usize::from(cfg!(feature = "full")) * 2;
        assert_eq!(sides, [6, 4, 5, 16][..2 + paid]);
        assert_eq!(FREE, &WORLDS[..2]);
    }

    #[test]
    fn given_every_world_when_reading_its_data_then_the_angles_make_a_full_turn() {
        for world in WORLDS {
            let side = core::f64::consts::TAU / f64::from(world.sides);
            for (dir, angle) in [(world.start, side / 2.0 - 0.25), (world.turn, side)] {
                assert!((f64::from(dir.x()) - angle.cos() * 16_384.0).abs() <= 1.0, "{world:?}");
                assert!((f64::from(dir.y()) - angle.sin() * 16_384.0).abs() <= 1.0, "{world:?}");
            }
        }
    }
}
