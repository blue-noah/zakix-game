//! Una partita giocata dai comandi ai quadri: la lista di disegno è la stessa sul Mac e in WebAssembly, cioè
//! nel browser (ADR 0005). È l'edizione gratuita, che hanno tutti e due.

use zakix_core::game::Mode;
use zakix_play::{Button, Day, Player, Setup};
use zakix_scene::{Language, List, View};

const PICTURES: u32 = 0x096F_8325;

#[test]
#[cfg_attr(feature = "full", ignore = "i mondi dell'edizione completa danno altri quadri")]
fn given_the_same_hands_then_the_mac_and_the_browser_draw_the_same_pictures() {
    let setup = Setup {
        view: View::new(1_280, 800),
        language: Language::Italian,
        calm: false,
        day: Day { year: 2027, month: 1, day: 2 },
        seed: 3,
    };
    let mut player = Player::new(setup, "");
    player.play(Mode::Flow);
    let mut list = List::new();
    let mut pictures = 0_u32;
    for frame in 0_i16..1_800 {
        match frame % 90 {
            20 => player.press(400 + frame / 3, 760),
            24 => player.slide(420 + frame / 3, 90),
            28 => player.release(),
            50 => player.hold(Button::Left, true),
            70 => player.hold(Button::Left, false),
            75 => player.strike(),
            _ => {}
        }
        player.advance(16_667, &mut |_, _| {});
        player.draw(&mut list);
        pictures = pictures.rotate_left(5) ^ list.fingerprint();
    }

    assert!(player.session().cuts() > 3, "{}", player.session().cuts());
    assert_eq!(pictures, PICTURES, "{pictures:#010x}");
}
