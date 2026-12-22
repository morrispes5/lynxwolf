//! From a song's text to timed notes. Everything here is checked for every song by the tests,
//! so at run time a mistake can only mean a missing note, never a crash.

use super::chords::{Chord, below, parse_chords, parse_note, up_from};
use super::voices::{Drum, Tone};
use super::{Section, Song};

/// One sound to mix in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sound {
    Note { tone: Tone, midi: f32, seconds: f32 },
    Drum(Drum),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    pub start_s: f32,
    pub level: f32,
    pub sound: Sound,
}

/// A song ready to render: the events of each bar, in playing order.
#[derive(Clone, Debug, Default)]
pub struct Score {
    pub seconds: f32,
    pub bars: Vec<Vec<Event>>,
}

/// Levels of the parts in the mix.
const LEAD: f32 = 0.30;
const HARMONY: f32 = 0.13;
const ARP: f32 = 0.10;
const BASS: f32 = 0.27;
const PAD: f32 = 0.075;
const KICK: f32 = 0.42;
const SNARE: f32 = 0.20;
const HAT: f32 = 0.11;
/// The lead's echo: beats after the note and share of its level.
const ECHO: [(f32, f32); 2] = [(0.75, 0.26), (1.5, 0.10)];

/// Writes `song` out in full, or says what is wrong with it.
pub fn write_score(song: &Song) -> Result<Score, String> {
    let mut writer = Writer {
        song,
        beat_s: 60.0 / song.bpm,
        bars: Vec::new(),
        last_lead: Vec::new(),
    };
    for &index in song.order {
        let section = song
            .sections
            .get(index)
            .ok_or_else(|| format!("no section {index}"))?;
        writer
            .section(section)
            .map_err(|err| format!("section {index}: {err}"))?;
    }
    let bar_s = song.beats_per_bar as f32 * writer.beat_s;
    Ok(Score {
        seconds: writer.bars.len() as f32 * bar_s,
        bars: writer.bars,
    })
}

struct Writer<'a> {
    song: &'a Song,
    beat_s: f32,
    bars: Vec<Vec<Event>>,
    /// Bar and index of the events of the lead note that may still be held.
    last_lead: Vec<(usize, usize)>,
}

impl Writer<'_> {
    fn beats(&self) -> f32 {
        self.song.beats_per_bar as f32
    }

    /// Time of `beat` (in beats from the start of bar `bar`), with the swing.
    fn time(&self, bar: usize, beat: f32) -> f32 {
        let swing = self.song.swing;
        let part = beat.fract();
        let warped = if part < 0.5 {
            part * 2.0 * swing
        } else {
            swing + (part - 0.5) * 2.0 * (1.0 - swing)
        };
        (bar as f32 * self.beats() + beat.floor() + warped) * self.beat_s
    }

    fn section(&mut self, section: &Section) -> Result<(), String> {
        let chords = parse_chords(section.chords)?;
        if chords.iter().any(Vec::is_empty) {
            return Err("a bar without a chord".into());
        }
        if !section.lead.is_empty() && section.lead.len() != chords.len() {
            return Err(format!(
                "{} bars of tune over {} bars of chords",
                section.lead.len(),
                chords.len()
            ));
        }
        self.last_lead.clear();
        for (i, bar_chords) in chords.iter().enumerate() {
            let bar = self.bars.len();
            self.bars.push(Vec::new());
            let next = chords.get(i + 1).unwrap_or(&chords[0]);
            self.pad(bar, bar_chords, section.pad);
            self.arp(bar, bar_chords, section.arp)?;
            self.bass(bar, bar_chords, next, section.bass)?;
            for (drum, steps, level) in [
                (Drum::Kick, section.kick, KICK),
                (Drum::Snare, section.snare, SNARE),
                (Drum::Hat, section.hat, HAT),
            ] {
                self.drum(bar, drum, steps, level)?;
            }
            if let Some(line) = section.lead.get(i) {
                self.lead(bar, bar_chords, line, section)
                    .map_err(|err| format!("bar {}: {err}", i + 1))?;
            }
        }
        Ok(())
    }

    fn note(&mut self, bar: usize, beat: f32, beats: f32, level: f32, tone: Tone, midi: f32) {
        let start_s = self.time(bar, beat);
        let event = Event {
            start_s,
            level,
            sound: Sound::Note {
                tone,
                midi,
                seconds: beats * self.beat_s,
            },
        };
        self.bars[bar].push(event);
    }

    fn chord_at<'c>(&self, chords: &'c [Chord], beat: f32) -> &'c Chord {
        let i = (beat / self.beats() * chords.len() as f32 + 1e-3) as usize;
        &chords[i.min(chords.len() - 1)]
    }

    fn pad(&mut self, bar: usize, chords: &[Chord], level: f32) {
        if level <= 0.0 {
            return;
        }
        let beats = self.beats() / chords.len() as f32;
        for (i, chord) in chords.iter().enumerate() {
            for midi in chord.voiced(55) {
                // Two voices a hair apart make the chord breathe.
                for detune in [-0.05, 0.05] {
                    let beat = i as f32 * beats;
                    let midi = f32::from(midi) + detune;
                    self.note(bar, beat, beats, level * PAD * 0.5, Tone::Pad, midi);
                }
            }
        }
    }

    fn arp(&mut self, bar: usize, chords: &[Chord], steps: &str) -> Result<(), String> {
        let step = self.beats() / steps.len().max(1) as f32;
        for (i, c) in steps.chars().enumerate() {
            if c == '.' {
                continue;
            }
            let pick = c.to_digit(10).ok_or_else(|| format!("arp step {c:?}"))? as usize;
            let beat = i as f32 * step;
            let tones = self.chord_at(chords, beat).voiced(60);
            let midi = f32::from(tones[pick % tones.len()]) + 12.0 * (pick / tones.len()) as f32;
            self.note(bar, beat, step * 1.5, ARP, Tone::Pluck, midi);
        }
        Ok(())
    }

    fn bass(
        &mut self,
        bar: usize,
        chords: &[Chord],
        next: &[Chord],
        steps: &str,
    ) -> Result<(), String> {
        let step = self.beats() / steps.len().max(1) as f32;
        let chars: Vec<char> = steps.chars().collect();
        for (i, &c) in chars.iter().enumerate() {
            if c == '.' || c == '-' {
                continue;
            }
            let beat = i as f32 * step;
            let chord = self.chord_at(chords, beat);
            let root = up_from(33, chord.bass);
            let nth = |n: usize| chord.notes.get(n).copied().unwrap_or(7);
            let midi = match c {
                'r' => root,
                'o' => root + 12,
                // Over a slash bass the upper notes still come from the chord itself.
                '3' => up_from(root, (chord.root + nth(1)) % 12),
                '5' => up_from(root, (chord.root + nth(2)) % 12),
                '7' => up_from(root, (chord.root + nth(3)) % 12),
                'a' => up_from(33, next[0].bass) - 1,
                _ => return Err(format!("bass step {c:?}")),
            };
            let held = chars[i + 1..].iter().take_while(|c| **c == '-').count();
            let beats = step * (1 + held) as f32 * 0.92;
            self.note(bar, beat, beats, BASS, Tone::Bass, f32::from(midi));
        }
        Ok(())
    }

    fn drum(&mut self, bar: usize, drum: Drum, steps: &str, level: f32) -> Result<(), String> {
        let step = self.beats() / steps.len().max(1) as f32;
        for (i, c) in steps.chars().enumerate() {
            let level = match c {
                'x' => level,
                'o' => level * 0.45,
                '.' => continue,
                _ => return Err(format!("drum step {c:?}")),
            };
            let start_s = self.time(bar, i as f32 * step);
            self.bars[bar].push(Event {
                start_s,
                level,
                sound: Sound::Drum(drum),
            });
        }
        Ok(())
    }

    fn lead(
        &mut self,
        bar: usize,
        chords: &[Chord],
        line: &str,
        section: &Section,
    ) -> Result<(), String> {
        let words: Vec<&str> = line.split_whitespace().collect();
        let step = self.beats() / words.len().max(1) as f32;
        for (i, word) in words.iter().enumerate() {
            match *word {
                "-" => self.hold(step * self.beat_s),
                "." => self.last_lead.clear(),
                word => {
                    let midi = parse_note(word)?;
                    let beat = i as f32 * step;
                    self.lead_note(bar, chords, beat, step, midi, section);
                }
            }
        }
        Ok(())
    }

    fn lead_note(
        &mut self,
        bar: usize,
        chords: &[Chord],
        beat: f32,
        step: f32,
        midi: u8,
        section: &Section,
    ) {
        self.last_lead.clear();
        let tone = section.tone;
        // Notes on the beat are a little stronger than those between.
        let level = LEAD * if beat.fract() < 0.01 { 1.0 } else { 0.86 };
        let first = self.bars[bar].len();
        self.note(bar, beat, step, level, tone, f32::from(midi));
        for (later, share) in ECHO {
            let start_s = self.time(bar, beat) + later * self.beat_s;
            self.note(bar, beat, step, level * share, tone, f32::from(midi));
            if let Some(echo) = self.bars[bar].last_mut() {
                echo.start_s = start_s;
            }
        }
        if section.harmony
            && let Some(below) = below(self.chord_at(chords, beat), midi)
        {
            self.note(bar, beat, step, HARMONY, tone, f32::from(below));
        }
        self.last_lead = (first..self.bars[bar].len()).map(|i| (bar, i)).collect();
    }

    /// Makes the last lead note longer.
    fn hold(&mut self, more_s: f32) {
        for &(bar, i) in &self.last_lead {
            if let Some(Event {
                sound: Sound::Note { seconds, .. },
                ..
            }) = self.bars[bar].get_mut(i)
            {
                *seconds += more_s;
            }
        }
    }
}
