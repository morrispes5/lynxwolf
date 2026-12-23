//! One stage's numbers as Markdown.

use std::fmt::Write;

use crate::Spot;

/// A window narrower than this (0.10 s) is flagged.
const NARROW: isize = 6;
/// A stretch without a flag longer than this is flagged, in seconds.
const LONG_S: f32 = 40.0;

pub struct StageReport {
    pub stage: u32,
    pub seconds: f32,
    pub jumps: usize,
    pub decisions: usize,
    pub unjudged: usize,
    pub stretch_s: f32,
    pub stretch: String,
    pub spots: Vec<Spot>,
}

fn seconds(ticks: isize) -> String {
    if ticks > 2 * crate::window::REACH {
        ">0.40".into()
    } else {
        format!("{:.2}", ticks as f32 / 60.0)
    }
}

fn row(out: &mut String, s: &Spot) {
    let other = s.other.map_or_else(String::new, |o| {
        format!("{} {} (middle {:+.2} s)", seconds(o.ticks), o.how, o.middle as f32 / 60.0)
    });
    let kill = s.kill.as_ref().map_or_else(
        || "misses the next ledge (no death)".to_string(),
        |k| {
            let cue = k.cue_s.map_or_else(String::new, |c| format!(", sign {c:.2} s before"));
            format!("{} at {},{}; on screen {:.2} s{cue}", k.what, k.at.0, k.at.1, k.seen_s)
        },
    );
    let blind = if s.blind { " LANDING OFF SCREEN" } else { "" };
    let _ = writeln!(
        out,
        "| {:.1} | {} | {},{} | {} | {:+}/{:+} | {} | {kill}{blind} |",
        s.at_s,
        s.what,
        s.tile.0,
        s.tile.1,
        seconds(s.window),
        s.early,
        s.late,
        other,
    );
}

const HEAD: &str = "| t (s) | decision | tile | window (s) | ticks | wider way (s) | outside it |\n|---|---|---|---|---|---|---|\n";

impl StageReport {
    pub fn markdown(&self) -> String {
        let mut out = format!("## Stage {}\n\n", self.stage);
        let long = if self.stretch_s > LONG_S { " **over 40 s**" } else { "" };
        let _ = writeln!(
            out,
            "{:.1} s of play, {} jumps, {} decisions ({} not judged). Longest stretch without a flag: {:.1} s ({}){long}.\n",
            self.seconds, self.jumps, self.decisions, self.unjudged, self.stretch_s, self.stretch,
        );
        // Lethal spots first among equals: a miss that costs nothing is not a tight spot.
        let mut spots: Vec<&Spot> = self.spots.iter().collect();
        spots.sort_by_key(|s| (s.kill.is_none(), s.best(), s.window));
        out += "Five tightest where a mistake kills:\n\n";
        out += HEAD;
        for s in spots.iter().take(5) {
            row(&mut out, s);
        }
        let rest: Vec<&&Spot> = spots.iter().skip(5).filter(|s| s.best() < NARROW).collect();
        if !rest.is_empty() {
            out += "\nAlso under 0.10 s:\n\n";
            out += HEAD;
            for s in rest {
                row(&mut out, s);
            }
        }
        out.push('\n');
        out
    }
}
