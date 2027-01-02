//! Salva in `snapshots/suoni.wav` tutti i suoni di ogni mondo, uno dopo l'altro:
//! `make sounds`.

use std::{fs, io};

use zakix_audio::{Cue, render};

const RATE: u32 = 48_000;

fn main() -> io::Result<()> {
    let worlds = if cfg!(feature = "full") { 4 } else { 2 };
    let mut samples = Vec::new();
    for world in 0..worlds {
        let cuts = (0..6).map(|step| Cue::Cut(step * 2));
        let first = [Cue::NewWorld, Cue::Launched].into_iter().chain(cuts);
        for cue in first.chain([Cue::Zakun, Cue::Refused, Cue::Broken, Cue::Over]) {
            samples.extend(render(cue, world, RATE));
            samples.extend(vec![0.0; 6_000]);
        }
        samples.extend(vec![0.0; 24_000]);
    }
    let size = u32::try_from(2 * samples.len()).map_err(io::Error::other)?;
    let mut wav = Vec::new();
    wav.extend(b"RIFF");
    wav.extend((36 + size).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    wav.extend(RATE.to_le_bytes());
    wav.extend((2 * RATE).to_le_bytes());
    wav.extend(b"\x02\0\x10\0data");
    wav.extend(size.to_le_bytes());
    #[expect(clippy::cast_possible_truncation, reason = "sono fra -1 e 1")]
    wav.extend(samples.iter().flat_map(|sample| ((sample * 32_767.0) as i16).to_le_bytes()));
    fs::create_dir_all("snapshots")?;
    fs::write("snapshots/suoni.wav", wav)
}
