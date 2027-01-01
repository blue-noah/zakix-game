//! La partita di riferimento lascia la stessa impronta ovunque (ADR 0002). Gira anche su `wasm32`.

use zakix_core::game::FREE;
use zakix_core::reference::{Reference, SHORT, SHORT_STEPS};

#[test]
fn given_the_short_reference_game_when_played_then_it_leaves_its_fingerprint() {
    let mut reference = Reference::new(FREE).unwrap();
    reference.play(SHORT_STEPS);

    let found = reference.fingerprint();

    assert_eq!(
        found, SHORT,
        "{found:#010x}: se una regola è cambiata apposta, si aggiorna SHORT con il motivo"
    );
}

#[test]
fn given_the_short_reference_game_when_played_then_it_goes_through_more_than_one_world() {
    let mut reference = Reference::new(FREE).unwrap();
    reference.play(SHORT_STEPS);

    assert!(reference.game().finished() > 0);
}

#[test]
fn given_no_worlds_then_there_is_no_reference_game() {
    assert!(Reference::new(&[]).is_none());
}
