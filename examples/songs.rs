//! Writes every song to a WAV file, to listen to them outside the game:
//! `cargo run --example songs -- /tmp/songs`.

use std::path::PathBuf;

use lynxwolf::audio::music::{render::render, song};
use lynxwolf::audio::synth::SAMPLE_RATE;
use lynxwolf::audio::wav::wav_bytes;
use lynxwolf::level::data::Music;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "songs".into()));
    std::fs::create_dir_all(&dir)?;
    for (i, music) in Music::ALL.into_iter().enumerate() {
        let samples = render(song(music))?;
        let path = dir.join(format!("{:02}_{music:?}.wav", i + 1).to_lowercase());
        std::fs::write(&path, wav_bytes(&samples, SAMPLE_RATE))?;
        println!(
            "{} {:.1} s",
            path.display(),
            samples.len() as f32 / SAMPLE_RATE as f32
        );
    }
    Ok(())
}
