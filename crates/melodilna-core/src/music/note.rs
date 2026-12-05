//! Pitch classes and their names (English notation: B, not H).

use std::fmt;

/// How to spell black keys: with sharps (C#) or flats (Db).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Spelling {
    #[default]
    Sharps,
    Flats,
}

const SHARP_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
const FLAT_NAMES: [&str; 12] = [
    "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
];

/// One of the twelve notes of the octave, 0 = C, 1 = C#, ..., 11 = B.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PitchClass(u8);

impl PitchClass {
    pub const C: PitchClass = PitchClass(0);
    pub const D: PitchClass = PitchClass(2);
    pub const E: PitchClass = PitchClass(4);
    pub const F: PitchClass = PitchClass(5);
    pub const G: PitchClass = PitchClass(7);
    pub const A: PitchClass = PitchClass(9);
    pub const B: PitchClass = PitchClass(11);

    /// Creates a pitch class, wrapping any integer into 0..12.
    pub fn new(value: i32) -> Self {
        PitchClass(value.rem_euclid(12) as u8)
    }

    /// Number of semitones above C (0..12).
    pub fn index(self) -> u8 {
        self.0
    }

    /// Moves up (positive) or down (negative) by semitones.
    pub fn transpose(self, semitones: i32) -> Self {
        PitchClass::new(self.0 as i32 + semitones)
    }

    /// Semitones from `self` up to `other` (0..12).
    pub fn interval_to(self, other: PitchClass) -> u8 {
        (other.0 + 12 - self.0) % 12
    }

    /// The note's name with the given spelling.
    pub fn name(self, spelling: Spelling) -> &'static str {
        match spelling {
            Spelling::Sharps => SHARP_NAMES[self.0 as usize],
            Spelling::Flats => FLAT_NAMES[self.0 as usize],
        }
    }

    /// Is this a black key (needs a sharp or flat)?
    pub fn is_accidental(self) -> bool {
        SHARP_NAMES[self.0 as usize].len() > 1
    }

    /// Parses a note name at the start of `text` ("C", "F#", "Bb", "H").
    /// Returns the pitch class, the spelling used and the number of bytes read.
    pub fn parse_prefix(text: &str) -> Option<(PitchClass, Spelling, usize)> {
        let mut chars = text.chars();
        let letter = chars.next()?;
        let base = match letter {
            'C' => 0,
            'D' => 2,
            'E' => 4,
            'F' => 5,
            'G' => 7,
            'A' => 9,
            // Czech/German H means B; we accept it but always print B.
            'B' | 'H' => 11,
            _ => return None,
        };
        match chars.next() {
            Some(c @ ('#' | '♯')) => Some((
                PitchClass::new(base + 1),
                Spelling::Sharps,
                1 + c.len_utf8(),
            )),
            Some(c @ ('b' | '♭')) => {
                Some((PitchClass::new(base - 1), Spelling::Flats, 1 + c.len_utf8()))
            }
            _ => Some((PitchClass::new(base), Spelling::Sharps, 1)),
        }
    }
}

impl fmt::Display for PitchClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name(Spelling::Sharps))
    }
}

/// MIDI note number to frequency in Hz (A4 = 69 = 440 Hz).
pub fn midi_to_hz(midi: f32) -> f32 {
    440.0 * 2.0_f32.powf((midi - 69.0) / 12.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_names() {
        assert_eq!(
            PitchClass::parse_prefix("C"),
            Some((PitchClass::C, Spelling::Sharps, 1))
        );
        assert_eq!(
            PitchClass::parse_prefix("F#m"),
            Some((PitchClass::new(6), Spelling::Sharps, 2))
        );
        assert_eq!(
            PitchClass::parse_prefix("Bb7"),
            Some((PitchClass::new(10), Spelling::Flats, 2))
        );
        assert_eq!(
            PitchClass::parse_prefix("H"),
            Some((PitchClass::B, Spelling::Sharps, 1))
        );
        assert_eq!(
            PitchClass::parse_prefix("Cb"),
            Some((PitchClass::B, Spelling::Flats, 2))
        );
        assert_eq!(PitchClass::parse_prefix("x"), None);
        assert_eq!(PitchClass::parse_prefix(""), None);
    }

    #[test]
    fn names_and_transposition() {
        assert_eq!(PitchClass::B.name(Spelling::Sharps), "B");
        assert_eq!(PitchClass::new(10).name(Spelling::Flats), "Bb");
        assert_eq!(PitchClass::new(10).name(Spelling::Sharps), "A#");
        assert_eq!(PitchClass::A.transpose(3), PitchClass::C);
        assert_eq!(PitchClass::C.transpose(-1), PitchClass::B);
        assert_eq!(PitchClass::A.interval_to(PitchClass::C), 3);
        assert!(PitchClass::new(1).is_accidental());
        assert!(!PitchClass::E.is_accidental());
    }

    #[test]
    fn midi_frequencies() {
        assert!((midi_to_hz(69.0) - 440.0).abs() < 1e-3);
        assert!((midi_to_hz(40.0) - 82.41).abs() < 0.01);
    }
}
