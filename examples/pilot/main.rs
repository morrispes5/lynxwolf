//! Finds a way through a stage with no death and writes its keys to
//! `tests/act_three/keys/`, where the tests play them back.
//! `cargo run --example pilot -- 21`. Add `dry` to only look, `talk` to see every step,
//! `resume` to go on from the closest point of the last try (`target/pilot/`).
//!
//! The goals of every stage are in `goals.rs`. A stage takes up to two minutes, so CI only
//! plays the keys back.

#[path = "../../tests/common/explore/mod.rs"]
mod explore;
mod goals;
#[path = "../../tests/common/keylog.rs"]
mod keylog;
#[path = "../../tests/common/keys.rs"]
mod keys;
mod moves;
mod plan;
mod search;
#[path = "../../tests/common/setup.rs"]
mod setup;

use keylog::{Held, read_keys, write_keys};
use lynxwolf::level::LEVEL_FILES;
use lynxwolf::level::data::parse_level;
use search::Pilot;

fn part(id: u32) -> String {
    format!("target/pilot/stage_{id:02}.txt")
}

fn save_part(id: u32, done: usize, keys: &[Held]) {
    let text = format!("# goals {done}\n{}", write_keys(keys));
    let saved =
        std::fs::create_dir_all("target/pilot").and_then(|()| std::fs::write(part(id), text));
    if let Err(why) = saved {
        eprintln!("cannot save the try: {why}");
    }
}

fn load_part(id: u32) -> Option<(usize, Vec<Held>)> {
    let text = std::fs::read_to_string(part(id)).ok()?;
    let done = text
        .lines()
        .next()?
        .strip_prefix("# goals ")?
        .parse()
        .ok()?;
    Some((done, read_keys(&text)))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dry = args.iter().any(|a| a == "dry");
    for id in args.iter().filter_map(|a| a.parse::<u32>().ok()) {
        let file = format!("stage_{id:02}.ron");
        let Some((_, text)) = LEVEL_FILES.iter().find(|(f, _)| *f == file) else {
            println!("no {file}");
            continue;
        };
        let level = match parse_level(text) {
            Ok(level) => level,
            Err(why) => {
                println!("{file}: {why}");
                continue;
            }
        };
        let started = std::time::Instant::now();
        let mut pilot = Pilot::new(&level, &file);
        pilot.talk = args.iter().any(|a| a == "talk");
        pilot.save = Some(save_part);
        if args.iter().any(|a| a == "resume") {
            pilot.resume = load_part(id);
        }
        let result = pilot.fly(goals::of(id));
        let took = started.elapsed().as_secs_f32();
        match result {
            Ok(run) => {
                let secs = run.keys.len() as f32 / 60.0;
                println!(
                    "{file}: caught {:?} after {secs:.1} s of play ({} runs, {took:.0} s)",
                    run.caught(),
                    pilot.tries
                );
                let text = format!(
                    "# Stage {id}, by examples/pilot.rs\n{}",
                    write_keys(&run.keys)
                );
                let path = format!("tests/act_three/keys/stage_{id:02}.txt");
                if dry {
                    println!("{text}");
                } else if let Err(why) = std::fs::write(&path, text) {
                    println!("cannot write {path}: {why}");
                }
            }
            Err(why) => println!("{file}: {why} ({} runs, {took:.0} s)", pilot.tries),
        }
    }
}
