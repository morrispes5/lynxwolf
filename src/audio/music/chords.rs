//! Reading note and chord names.

/// Chord kinds and their notes, in half steps over the root.
pub const CHORDS: [(&str, &[u8]); 13] = [
    ("", &[0, 4, 7]),
    ("m", &[0, 3, 7]),
    ("7", &[0, 4, 7, 10]),
    ("m7", &[0, 3, 7, 10]),
    ("maj7", &[0, 4, 7, 11]),
    ("6", &[0, 4, 7, 9]),
    ("m6", &[0, 3, 7, 9]),
    ("sus4", &[0, 5, 7]),
    ("sus2", &[0, 2, 7]),
    ("dim", &[0, 3, 6]),
    ("5", &[0, 7]),
    ("add9", &[0, 4, 7, 14]),
    ("m9", &[0, 3, 7, 14]),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chord {
    /// Pitch class of the root, 0 for C.
    pub root: u8,
    pub notes: &'static [u8],
    /// Pitch class in the bass.
    pub bass: u8,
}

impl Chord {
    /// Pitch classes of the chord.
    pub fn classes(&self) -> impl Iterator<Item = u8> + '_ {
        self.notes.iter().map(|n| (self.root + n) % 12)
    }

    /// The chord's notes from `low` up, each pitch class once, lowest first.
    pub(super) fn voiced(&self, low: u8) -> Vec<u8> {
        let mut notes: Vec<u8> = self.classes().map(|c| up_from(low, c)).collect();
        notes.sort_unstable();
        notes.dedup();
        notes
    }
}

/// The lowest note at or over `low` in pitch class `class`.
pub(super) fn up_from(low: u8, class: u8) -> u8 {
    low + (class + 12 - low % 12) % 12
}

fn pitch_class(text: &str) -> Option<(u8, &str)> {
    let mut chars = text.chars();
    let base = match chars.next()?.to_ascii_lowercase() {
        'c' => 0,
        'd' => 2,
        'e' => 4,
        'f' => 5,
        'g' => 7,
        'a' => 9,
        'b' => 11,
        _ => return None,
    };
    let rest = chars.as_str();
    if let Some(rest) = rest.strip_prefix('#') {
        Some(((base + 1) % 12, rest))
    } else if let Some(rest) = rest.strip_prefix('b') {
        Some(((base + 11) % 12, rest))
    } else {
        Some((base, rest))
    }
}

/// `bb4` to its MIDI number (`a4` is 69).
pub fn parse_note(text: &str) -> Result<u8, String> {
    let bad = || format!("{text:?} is not a note");
    let (class, octave) = pitch_class(text).ok_or_else(bad)?;
    let octave: u8 = octave.parse().map_err(|_| bad())?;
    // `cb5` is the b under it, `b#4` the c over it.
    let shift = match (text.as_bytes().first(), class) {
        (Some(b'c'), 11) => -12i16,
        (Some(b'b'), 0) => 12,
        _ => 0,
    };
    let midi = 12 * (i16::from(octave) + 1) + i16::from(class) + shift;
    u8::try_from(midi).map_err(|_| bad())
}

/// `F#m7` or `C/E`.
pub fn parse_chord(text: &str) -> Result<Chord, String> {
    let bad = || format!("{text:?} is not a chord");
    let (name, bass) = match text.split_once('/') {
        Some((name, bass)) => (name, Some(bass)),
        None => (text, None),
    };
    let (root, kind) = pitch_class(name).ok_or_else(bad)?;
    let notes = CHORDS
        .iter()
        .find(|(k, _)| *k == kind)
        .map(|(_, notes)| *notes)
        .ok_or_else(bad)?;
    let bass = match bass {
        Some(b) => match pitch_class(b) {
            Some((class, "")) => class,
            _ => return Err(bad()),
        },
        None => root,
    };
    Ok(Chord { root, notes, bass })
}

/// The chords of each bar.
pub fn parse_chords(text: &str) -> Result<Vec<Vec<Chord>>, String> {
    text.split('|')
        .map(|bar| bar.split_whitespace().map(parse_chord).collect())
        .collect()
}

/// The nearest chord tone at least a minor third under `midi`.
pub(super) fn below(chord: &Chord, midi: u8) -> Option<u8> {
    let classes: Vec<u8> = chord.classes().collect();
    (midi.checked_sub(10)?..=midi.checked_sub(3)?)
        .rev()
        .find(|m| classes.contains(&(m % 12)))
}
