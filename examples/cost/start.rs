//! What happens before the first frame, timed piece by piece.

use std::sync::Arc;
use std::time::Instant;

use lynxwolf::art::pix;
use lynxwolf::audio::Cue;
use lynxwolf::audio::effects::voice;
use lynxwolf::audio::music::render::Renderer;
use lynxwolf::audio::music::song;
use lynxwolf::audio::music::voices::Bank;
use lynxwolf::audio::synth;
use lynxwolf::cutscene::CutsceneLibrary;
use lynxwolf::level::LevelLibrary;
use lynxwolf::level::data::Music;

fn ms(from: Instant) -> f64 {
    from.elapsed().as_secs_f64() * 1000.0
}

/// Every `.pix` sheet under `dir`.
fn sheets(dir: &std::path::Path, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            sheets(&path, out);
        } else if path.extension().is_some_and(|e| e == "pix")
            && let Ok(text) = std::fs::read_to_string(&path)
        {
            out.push(text);
        }
    }
}

pub fn report() {
    let mut art = Vec::new();
    sheets(std::path::Path::new("assets/art"), &mut art);
    let from = Instant::now();
    let sprites: usize = art
        .iter()
        .filter_map(|a| pix::parse(a).ok())
        .map(|s| s.len())
        .sum();
    println!(
        "decode {} art sheets ({sprites} sprites): {:.1} ms",
        art.len(),
        ms(from)
    );

    let from = Instant::now();
    let samples: usize = Cue::ALL
        .iter()
        .map(|&c| synth::render(&voice(c)).len())
        .sum();
    println!(
        "render {} sound cues ({samples} samples): {:.1} ms",
        Cue::ALL.len(),
        ms(from)
    );

    let from = Instant::now();
    let levels = LevelLibrary::load().0.len();
    println!("parse {levels} levels: {:.1} ms", ms(from));
    let from = Instant::now();
    let scenes = CutsceneLibrary::load().0.len();
    println!("parse {scenes} cutscenes: {:.1} ms", ms(from));

    let from = Instant::now();
    let (mut songs, mut bars, mut worst) = (0, 0, 0.0_f64);
    let bank = Arc::new(Bank::default());
    for &music in &Music::ALL {
        let Ok(mut renderer) = Renderer::new(song(music), bank.clone()) else {
            continue;
        };
        songs += 1;
        loop {
            let bar = Instant::now();
            let done = renderer.step().is_some();
            worst = worst.max(ms(bar));
            bars += 1;
            if done {
                break;
            }
        }
    }
    println!(
        "render {songs} songs (later, a bar a frame): {:.0} ms, {bars} bars, worst bar {worst:.1} ms",
        ms(from)
    );

    let from = Instant::now();
    let mut app = crate::game(None);
    println!("build the app: {:.1} ms", ms(from));
    let from = Instant::now();
    app.update();
    println!("first update (Startup): {:.1} ms", ms(from));
    let from = Instant::now();
    crate::common::setup::load(&mut app, "stage_01.ron");
    println!("load stage 1 and 10 frames: {:.1} ms", ms(from));
}
