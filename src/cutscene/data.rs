//! Cutscene scripts: the RON format in `assets/cutscenes/` and the rules a script follows.
//!
//! ```ron
//! Scene(steps: [
//!     Pan(to: (40, 6), secs: 1.0),
//!     Say(who: Sheep, text: "YOU FOUND OUR SCRAPBOOK.", secs: 2.5),
//!     Show(art: "scrapbook/page_01", secs: 3.0),
//!     Wait(secs: 0.5),
//! ])
//! ```

use serde::Deserialize;

use crate::level::signs::check_words;

/// The longest a scene may run at normal speed (ROADMAP 6.4).
pub const MAX_SCENE_S: f32 = 15.0;
/// No step is shorter than this, so every line can be read.
pub const MIN_STEP_S: f32 = 0.3;

/// A parsed script.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub steps: Vec<Step>,
}

/// Who speaks a line. The portrait comes with the speaker unless the line names a `face`.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    Wolf,
    Sheep,
    /// The owl that takes the flock's bets.
    Owl,
    /// The whole Wolf Prank Club at once.
    Flock,
}

impl Speaker {
    /// The name over the line.
    pub fn name(self) -> &'static str {
        match self {
            Speaker::Wolf => "WOLF",
            Speaker::Sheep => "SHEEP",
            Speaker::Owl => "OWL",
            Speaker::Flock => "THE FLOCK",
        }
    }

    /// The portrait shown next to the line, if the speaker has one.
    pub fn portrait(self) -> Option<&'static str> {
        match self {
            Speaker::Wolf => Some("portraits/wolf"),
            Speaker::Sheep => Some("portraits/sheep_smirk"),
            Speaker::Owl | Speaker::Flock => None,
        }
    }
}

/// One beat of a scene.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub enum Step {
    /// Moves the camera to tile (col, row from top) over `secs`.
    Pan { to: (usize, usize), secs: f32 },
    /// A line of speech.
    Say {
        who: Speaker,
        text: String,
        secs: f32,
        /// Another portrait for this line (an art key), say `portraits/wolf_clear`.
        #[serde(default)]
        face: Option<String>,
    },
    /// A picture in the middle of the screen (an art key).
    Show { art: String, secs: f32 },
    /// Nothing happens for a while.
    Wait { secs: f32 },
}

impl Step {
    pub fn secs(&self) -> f32 {
        match self {
            Step::Pan { secs, .. }
            | Step::Say { secs, .. }
            | Step::Show { secs, .. }
            | Step::Wait { secs } => *secs,
        }
    }

    /// Every art key the step draws.
    pub fn art_keys(&self) -> Vec<&str> {
        match self {
            Step::Say { who, face, .. } => face.as_deref().or(who.portrait()).into_iter().collect(),
            Step::Show { art, .. } => vec![art.as_str()],
            Step::Pan { .. } | Step::Wait { .. } => Vec::new(),
        }
    }
}

impl Scene {
    /// Seconds the whole scene takes at normal speed.
    pub fn length(&self) -> f32 {
        self.steps.iter().map(Step::secs).sum()
    }
}

/// Parses a script and checks the rules that need no art or level: lines the font can
/// draw and the box can hold, steps long enough to read, the whole under `MAX_SCENE_S`.
/// Art keys are checked against the sheets by the art tests, and pan targets against the
/// level that plays the scene.
pub fn parse_scene(text: &str) -> Result<Scene, String> {
    let scene: Scene = ron::from_str(text).map_err(|e| e.to_string())?;
    if scene.steps.is_empty() {
        return Err("has no steps".into());
    }
    for (i, step) in scene.steps.iter().enumerate() {
        if step.secs() < MIN_STEP_S {
            return Err(format!("step {} is shorter than {MIN_STEP_S} s", i + 1));
        }
        if let Step::Say { text, .. } = step {
            check_words(text).map_err(|why| format!("line {text:?} {why}"))?;
        }
    }
    let length = scene.length();
    if length > MAX_SCENE_S {
        return Err(format!("runs {length:.1} s; keep it under {MAX_SCENE_S} s"));
    }
    Ok(scene)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_script_parses() {
        let scene = parse_scene(
            r#"Scene(steps: [
                Pan(to: (3, 4), secs: 1.0),
                Say(who: Sheep, text: "HELLO", secs: 2.0),
                Say(who: Wolf, text: "GRR", secs: 1.0, face: Some("portraits/wolf_clear")),
                Show(art: "portraits/sheep", secs: 1.0),
                Wait(secs: 0.5),
            ])"#,
        )
        .unwrap();
        assert_eq!(scene.steps.len(), 5);
        assert_eq!(scene.length(), 5.5);
        assert_eq!(scene.steps[2].art_keys(), ["portraits/wolf_clear"]);
        assert_eq!(scene.steps[1].art_keys(), ["portraits/sheep_smirk"]);
    }

    #[test]
    fn long_scenes_and_bad_lines_are_refused() {
        let long = r#"Scene(steps: [Wait(secs: 9.0), Wait(secs: 7.0)])"#;
        assert!(parse_scene(long).unwrap_err().contains("under 15"));
        let quick = r#"Scene(steps: [Wait(secs: 0.1)])"#;
        assert!(parse_scene(quick).unwrap_err().contains("shorter"));
        let glyph = r#"Scene(steps: [Say(who: Owl, text: "~", secs: 1.0)])"#;
        assert!(parse_scene(glyph).unwrap_err().contains("font"));
        assert!(parse_scene("Scene(steps: [])").is_err());
    }
}
