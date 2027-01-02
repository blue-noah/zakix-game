//! Zakix nel browser: gli eventi della pagina entrano in un [`zakix_play::Player`], e i suoi quadri escono
//! su un Canvas 2D. Nessuna regola di gioco, qui.

#![cfg(target_arch = "wasm32")]

mod canvas;
mod page;
mod sound;

/// Nel browser va solo l'edizione gratuita: con quella completa non si compila (ADR 0009).
const _: () = assert!(
    zakix_core::game::WORLDS.len() == zakix_core::game::FREE.len(),
    "la versione web è solo quella gratuita: si compila senza `full`"
);

use wasm_bindgen::prelude::*;

/// Parte quando la pagina ha caricato il modulo.
///
/// # Errors
///
/// La pagina non ha ciò che serve, o il browser non ha un Canvas 2D.
#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    page::start()
}
