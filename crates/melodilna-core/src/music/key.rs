//! Keys ("tónina"), named in Czech words: "A moll", "C dur".

use super::chord::{Chord, Quality};
use super::note::{PitchClass, Spelling};
use std::fmt;

/// A key: a home note and whether it is minor (sad) or major (bright).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key {
    pub tonic: PitchClass,
    pub minor: bool,
}

impl Key {
    pub fn major(tonic: PitchClass) -> Self {
        Key {
            tonic,
            minor: false,
        }
    }

    pub fn minor(tonic: PitchClass) -> Self {
        Key { tonic, minor: true }
    }

    /// Parses a ChordPro key such as `Am`, `C`, `F#m` or `Bb`.
    pub fn parse(text: &str) -> Option<Key> {
        Chord::parse(text).map(|c| Key::from_chord(&c))
    }

    /// The key whose home chord is `chord`.
    pub fn from_chord(chord: &Chord) -> Key {
        Key {
            tonic: chord.root,
            minor: chord.is_minor(),
        }
    }

    /// Guesses the key of a progression from its first chord. All built-in
    /// progressions start on their home chord.
    pub fn guess_from(chords: &[Chord]) -> Option<Key> {
        chords.first().map(Key::from_chord)
    }

    /// Flats for keys that are traditionally written with flats, sharps otherwise.
    pub fn spelling(self) -> Spelling {
        let flat_majors = [5, 10, 3, 8, 1, 6]; // F Bb Eb Ab Db Gb
        let flat_minors = [2, 7, 0, 5, 10, 3]; // Dm Gm Cm Fm Bbm Ebm
        let list: &[u8] = if self.minor {
            &flat_minors
        } else {
            &flat_majors
        };
        if list.contains(&self.tonic.index()) {
            Spelling::Flats
        } else {
            Spelling::Sharps
        }
    }

    /// Name in words: "A moll", "C dur", "Bb dur" (in English "A minor").
    pub fn display_name(self) -> String {
        let mode = if self.minor {
            crate::tr!("moll", "minor")
        } else {
            crate::tr!("dur", "major")
        };
        format!("{} {mode}", self.tonic.name(self.spelling()))
    }

    /// Name as written in ChordPro `{key: ...}`: "Am", "C".
    pub fn chordpro_name(self) -> String {
        let suffix = if self.minor { "m" } else { "" };
        format!("{}{suffix}", self.tonic.name(self.spelling()))
    }

    /// The same key moved by `semitones`.
    pub fn transposed(self, semitones: i32) -> Key {
        Key {
            tonic: self.tonic.transpose(semitones),
            minor: self.minor,
        }
    }

    /// Chords that fit together in this key ("akordy tóniny"). The diminished
    /// chord is left out (no easy guitar shape); minor keys also get the major
    /// chord on the fifth degree, which most songs in minor use.
    pub fn fitting_chords(self) -> Vec<Chord> {
        use Quality::{Major, Minor};
        let degrees: &[(i32, Quality)] = if self.minor {
            &[
                (0, Minor),
                (3, Major),
                (5, Minor),
                (7, Minor),
                (7, Major),
                (8, Major),
                (10, Major),
            ]
        } else {
            &[
                (0, Major),
                (2, Minor),
                (4, Minor),
                (5, Major),
                (7, Major),
                (9, Minor),
            ]
        };
        let spelling = self.spelling();
        degrees
            .iter()
            .map(|&(step, quality)| {
                let mut chord = Chord::new(self.tonic.transpose(step), quality);
                chord.spelling = spelling;
                chord
            })
            .collect()
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.display_name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(chords: &[Chord]) -> Vec<String> {
        chords.iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn display_names() {
        assert_eq!(Key::parse("Am").unwrap().display_name(), "A moll");
        assert_eq!(Key::parse("C").unwrap().display_name(), "C dur");
        assert_eq!(Key::parse("A#").unwrap().display_name(), "Bb dur");
        assert_eq!(
            Key::parse("Dm").unwrap().transposed(1).display_name(),
            "Eb moll"
        );
        assert_eq!(
            Key::parse("Em").unwrap().transposed(2).display_name(),
            "F# moll"
        );
        assert_eq!(Key::parse("Hm").unwrap().display_name(), "B moll");
    }

    #[test]
    fn fitting_chords_in_keys() {
        let am = Key::parse("Am").unwrap();
        assert_eq!(
            names(&am.fitting_chords()),
            ["Am", "C", "Dm", "Em", "E", "F", "G"]
        );
        let c = Key::parse("C").unwrap();
        assert_eq!(
            names(&c.fitting_chords()),
            ["C", "Dm", "Em", "F", "G", "Am"]
        );
        let f = Key::parse("F").unwrap();
        assert!(names(&f.fitting_chords()).contains(&"Bb".to_string()));
    }

    #[test]
    fn guess_from_first_chord() {
        let chords = super::super::chord::parse_chord_list("Am F C G").unwrap();
        assert_eq!(Key::guess_from(&chords), Key::parse("Am"));
    }
}
