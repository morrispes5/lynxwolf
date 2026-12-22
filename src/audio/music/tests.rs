//! Every song is checked as text (it parses, bars line up, the tune fits its chords) and as
//! sound (length, loudness, no click at the loop point). Nobody can hear a test, so the
//! harmony rules stand in for an ear.

use super::chords::{parse_chord, parse_chords, parse_note};
use super::render::{TARGET_RMS, render};
use super::score::{Sound, write_score};
use super::voices::Tone;
use super::*;
use crate::audio::synth::SAMPLE_RATE;

fn all() -> impl Iterator<Item = (Music, &'static Song)> {
    Music::ALL.into_iter().map(|m| (m, song(m)))
}

#[test]
fn notes_and_chords_parse() {
    assert_eq!(parse_note("a4"), Ok(69));
    assert_eq!(parse_note("bb4"), Ok(70));
    assert_eq!(parse_note("c#5"), Ok(73));
    assert_eq!(parse_note("b4"), Ok(71));
    assert_eq!(parse_note("cb5"), Ok(71));
    assert_eq!(parse_note("b#4"), Ok(72));
    assert!(parse_note("h4").is_err());
    assert!(parse_note("a").is_err());
    let chord = parse_chord("F#m7").unwrap();
    assert_eq!(chord.classes().collect::<Vec<_>>(), [6, 9, 1, 4]);
    assert_eq!(chord.bass, 6);
    assert_eq!(parse_chord("C/E").unwrap().bass, 4);
    assert_eq!(parse_chord("Bbmaj7").unwrap().root, 10);
    assert!(parse_chord("Cmaj8").is_err());
    assert_eq!(parse_chords("Dm | Gm7 C7").unwrap()[1].len(), 2);
}

#[test]
fn every_song_is_written_without_a_mistake() {
    for (music, song) in all() {
        let score = write_score(song).unwrap_or_else(|err| panic!("{music:?}: {err}"));
        assert!(score.bars.iter().all(|b| !b.is_empty()), "{music:?}");
        // Unused sections would be notes nobody hears.
        for i in 0..song.sections.len() {
            assert!(
                song.order.contains(&i),
                "{music:?}: section {i} is not used"
            );
        }
    }
}

/// The owner found the first loops (17 to 21 s) too short (22 Dec 2026).
#[test]
fn songs_are_long_and_have_more_than_one_part() {
    for (music, song) in all() {
        let seconds = write_score(song).unwrap().seconds;
        assert!((55.0..=110.0).contains(&seconds), "{music:?}: {seconds} s");
        assert!(song.sections.len() >= 2, "{music:?}");
    }
}

/// A lead note that starts on a beat and rings for a beat or more must not sit a half step
/// over a chord tone: that is the clash that sounds like a wrong note. The seventh of a
/// chord it belongs to is fine.
#[test]
fn long_notes_fit_their_chord() {
    for (music, song) in all() {
        for (s, section) in song.sections.iter().enumerate() {
            let chords = parse_chords(section.chords).unwrap();
            for (bar, line) in section.lead.iter().enumerate() {
                let words: Vec<&str> = line.split_whitespace().collect();
                let step = song.beats_per_bar as f32 / words.len() as f32;
                for (i, word) in words.iter().enumerate() {
                    if ["-", "."].contains(word) {
                        continue;
                    }
                    let held = words[i + 1..].iter().take_while(|w| **w == "-").count();
                    let beats = step * (1 + held) as f32;
                    if (i as f32 * step).fract() > 0.01 || beats < 1.0 {
                        continue;
                    }
                    let at = i * chords[bar].len() / words.len();
                    let chord = &chords[bar][at];
                    let class = parse_note(word).unwrap() % 12;
                    let own = chord.classes().any(|c| c == class);
                    let clash = chord.classes().any(|c| (c + 1) % 12 == class);
                    assert!(
                        own || !clash,
                        "{music:?} section {s} bar {}: {word} clashes with its chord",
                        bar + 1
                    );
                }
            }
        }
    }
}

/// A melody has to stay where a small speaker plays it and where it can be sung.
#[test]
fn tunes_stay_in_range_and_move_in_singable_steps() {
    for (music, song) in all() {
        for section in song.sections {
            let notes: Vec<i32> = section
                .lead
                .iter()
                .flat_map(|l| l.split_whitespace())
                .filter(|w| !["-", "."].contains(w))
                .map(|w| i32::from(parse_note(w).unwrap()))
                .collect();
            for pair in notes.windows(2) {
                assert!(
                    (pair[1] - pair[0]).abs() <= 14,
                    "{music:?}: a leap {pair:?}"
                );
            }
            assert!(notes.iter().all(|n| (64..=92).contains(n)), "{music:?}");
        }
    }
}

#[test]
fn every_song_is_as_loud_as_the_others_and_loops_without_a_click() {
    for (music, song) in all() {
        let samples = render(song).unwrap();
        let score = write_score(song).unwrap();
        let expected = (score.seconds * SAMPLE_RATE as f32).round() as usize;
        assert_eq!(samples.len(), expected, "{music:?}");
        assert!(samples.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        let power: f32 = samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32;
        let rms = power.sqrt();
        assert!((rms - TARGET_RMS).abs() < 0.02, "{music:?}: {rms}");
        // The step over the loop point is no bigger than the steps inside the song.
        let step = |a: f32, b: f32| (a - b).abs();
        let inside = samples
            .windows(2)
            .map(|w| step(w[0], w[1]))
            .fold(0.0f32, f32::max);
        let seam = step(samples[0], samples[samples.len() - 1]);
        assert!(seam <= inside, "{music:?}: {seam} at the seam");
        assert!(seam < 0.12, "{music:?}: {seam} at the seam");
    }
}

#[test]
fn rendering_is_deterministic() {
    let song = song(Music::Frost);
    assert_eq!(render(song), render(song));
}

/// A held note is one long note, also over a bar line, and its echoes hold with it.
#[test]
fn a_dash_holds_the_note_before() {
    const HELD: Song = Song {
        title: "TEST",
        bpm: 60.0,
        beats_per_bar: 4,
        swing: 0.5,
        order: &[0],
        sections: &[Section {
            chords: "C | C",
            lead: &[". . c5 -", "- . e5 ."],
            tone: Tone::Flute,
            ..EMPTY
        }],
    };
    let score = write_score(&HELD).unwrap();
    let lengths: Vec<f32> = score
        .bars
        .iter()
        .flatten()
        .map(|e| match e.sound {
            Sound::Note { seconds, .. } => seconds,
            Sound::Drum(_) => 0.0,
        })
        .collect();
    // Each lead note and its two echoes.
    assert_eq!(lengths, [3.0, 3.0, 3.0, 1.0, 1.0, 1.0]);
}

#[test]
fn titles_can_be_drawn() {
    for (music, song) in all() {
        assert!(!song.title.is_empty());
        for c in song.title.chars() {
            assert!(crate::ui::font::has_glyph(c), "{music:?}: {c:?}");
        }
    }
}
