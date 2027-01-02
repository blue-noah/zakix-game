//! Salva in `snapshots/mac.ppm` un quadro disegnato dalla GPU, senza finestra:
//! `cargo run --release --package zakix_native --features full --example picture`.

#[cfg(target_os = "macos")]
fn main() -> Result<(), zakix_native::gpu::Error> {
    use zakix_core::game::Mode;
    use zakix_play::{Day, Player, Setup};
    use zakix_scene::{Language, List, View};

    let setup = Setup {
        view: View::new(1_280, 800),
        language: Language::Italian,
        calm: false,
        day: Day { year: 2027, month: 1, day: 2 },
        seed: 3,
    };
    let mut player = Player::new(setup, "");
    player.play(Mode::Flow);
    for (x, steps) in [(420, 60), (860, 90), (640, 30)] {
        (0..steps).for_each(|_| player.advance(16_667, &mut |_, _| {}));
        player.press(x, 760);
        player.slide(x + 20, 90);
        player.release();
    }
    (0..12).for_each(|_| player.advance(16_667, &mut |_, _| {}));
    let mut list = List::new();
    player.draw(&mut list);
    let pixels = zakix_native::gpu::picture(&list, 1_280, 800, 1.0)?;
    let mut file = b"P6 1280 800 255\n".to_vec();
    file.extend(pixels.chunks(4).flat_map(|pixel| &pixel[..3]));
    std::fs::create_dir_all("snapshots")?;
    std::fs::write("snapshots/mac.ppm", file)?;
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn main() {}
