//! Grey collection visits. Each line starts with a count of ticks to reuse from the
//! clear route, followed by new key presses. Leaving a stage banks its pickups.
//! Every visit starts from the regular spawn with the preceding in-memory save.

use crate::keylog::{Run, read_keys};
use lynxwolf::{
    save::{Progress, SaveStore},
    settings::{Settings, WolfSkin},
};

pub fn play(file: &str, id: u32, mut save: Option<String>, collect: bool) -> (Run, usize, usize) {
    let folder = if id <= 20 {
        "examples/grey/keys"
    } else {
        "tests/act_three/keys"
    };
    let path = format!("{folder}/stage_{id:02}.txt");
    let base = read_keys(&std::fs::read_to_string(path).expect("recorded route"));
    let visits = if collect {
        let text = std::fs::read_to_string(format!("examples/grey/collection/stage_{id:02}.txt"))
            .expect("collection routes");
        text.lines()
            .map(|line| {
                let (count, rest) = line.split_once(' ').unwrap_or((line, ""));
                let prefix = count.parse::<usize>().expect("prefix length");
                let mut keys = base[..prefix].to_vec();
                keys.extend(read_keys(rest));
                keys
            })
            .collect::<Vec<_>>()
    } else {
        vec![base]
    };
    let count = visits.len();
    let mut ticks = 0;
    for (index, route) in visits.into_iter().enumerate() {
        let mut run = Run::with_save(file, id, save);
        let world = run.app.world();
        assert_eq!(world.resource::<Settings>().skin, WolfSkin::Grey);
        assert_eq!(world.resource::<Progress>().unlocked_stage, id);
        for held in route {
            run.press(held);
            if run.over() {
                break;
            }
        }
        ticks += run.keys.len();
        assert_eq!(
            run.deaths(),
            0,
            "stage {id}, visit {}, tick {}",
            index + 1,
            run.keys.len()
        );
        if index + 1 == count {
            return (run, count, ticks);
        }
        assert!(run.caught().is_none(), "stage {id} finished too early");
        save = run
            .app
            .world()
            .resource::<SaveStore>()
            .read()
            .expect("pickup save");
    }
    panic!("stage {id} has no visits")
}
