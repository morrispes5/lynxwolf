//! Prints a stage's grid with every air tile a coin could be taken in marked: for placing
//! coins and floors. `cargo run --example explore -- 21 [grey|glacier|tempest]`
//!
//! `,` a grey wolf (or the coat named) can touch a coin there, `.` it cannot.

#[path = "../tests/common/explore/mod.rs"]
mod explore;

use explore::Explorer;
use lynxwolf::coats::tuned;
use lynxwolf::level::LEVEL_FILES;
use lynxwolf::level::data::parse_level;
use lynxwolf::player::tuning::MovementTuning;
use lynxwolf::settings::WolfSkin;
use lynxwolf::shop::COIN_HALF;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let coat = args.iter().find_map(|a| {
        WolfSkin::ALL
            .into_iter()
            .find(|c| format!("{c:?}").eq_ignore_ascii_case(a))
    });
    let tuning = tuned(coat.and_then(WolfSkin::skill), MovementTuning::default());
    for id in args.iter().filter_map(|a| a.parse::<u32>().ok()) {
        let name = format!("stage_{id:02}.ron");
        let Some((_, text)) = LEVEL_FILES.iter().find(|(f, _)| *f == name) else {
            println!("no {name}");
            continue;
        };
        let level = match parse_level(text) {
            Ok(level) => level,
            Err(why) => {
                println!("{name}: {why}");
                continue;
            }
        };
        let reach = Explorer::new(&level, tuning).run();
        println!("== {name}");
        let tens: String = (0..level.layout.width)
            .map(|c| {
                if c % 10 == 0 {
                    char::from(b'0' + (c / 10 % 10) as u8)
                } else {
                    ' '
                }
            })
            .collect();
        println!("    {tens}");
        for (row, line) in level
            .data
            .tiles_ascii
            .trim_matches('\n')
            .lines()
            .enumerate()
        {
            let shown: String = line
                .chars()
                .enumerate()
                .map(|(col, ch)| match ch {
                    '.' if reach.touches((col, row), COIN_HALF) => ',',
                    ch => ch,
                })
                .collect();
            println!("{row:3} {shown}");
        }
        for coin in level.coins() {
            let at = (coin.0 as usize, coin.1 as usize);
            if !reach.touches(at, COIN_HALF) {
                println!("    OUT OF REACH: coin {at:?}");
            }
        }
    }
}
