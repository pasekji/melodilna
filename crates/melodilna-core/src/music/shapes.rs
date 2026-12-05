//! Guitar chord shapes ("hmaty") as frets on strings E A D G B e.

use super::chord::{Chord, Quality};
use super::note::{PitchClass, Spelling};

/// MIDI notes of the open strings, low E to high e (standard tuning).
pub const OPEN_STRINGS: [u8; 6] = [40, 45, 50, 55, 59, 64];
/// String names, low to high, as written in tabs.
pub const STRING_NAMES: [&str; 6] = ["E", "A", "D", "G", "B", "e"];

/// How hard a shape is to play, 1 (easiest) to 5 (barré).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Difficulty(pub u8);

impl Difficulty {
    /// A shape this hard or harder counts as hard.
    pub const HARD: Difficulty = Difficulty(4);

    pub fn is_hard(self) -> bool {
        self >= Self::HARD
    }

    /// Plain word for the difficulty.
    pub fn word(self) -> &'static str {
        match self.0 {
            0..=2 => crate::tr!("lehký", "easy"),
            3 => crate::tr!("střední", "medium"),
            _ => crate::tr!("těžký", "hard"),
        }
    }
}

/// A fingering: one fret per string (low E first), `None` = string not played.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChordShape {
    pub frets: [Option<u8>; 6],
    pub difficulty: Difficulty,
    /// One finger presses several strings at once.
    pub barre: bool,
}

impl ChordShape {
    /// MIDI notes sounding when the shape is strummed, low to high.
    pub fn midi_notes(&self) -> Vec<u8> {
        self.frets
            .iter()
            .zip(OPEN_STRINGS)
            .filter_map(|(fret, open)| fret.map(|f| open + f))
            .collect()
    }
}

const X: i8 = -1;

/// The built-in dictionary: name, frets (low E to high e, -1 = muted), difficulty, barré.
const DICTIONARY: &[(&str, [i8; 6], u8, bool)] = &[
    ("Em", [0, 2, 2, 0, 0, 0], 1, false),
    ("Em7", [0, 2, 0, 0, 0, 0], 1, false),
    ("Asus2", [X, 0, 2, 2, 0, 0], 1, false),
    ("Am", [X, 0, 2, 2, 1, 0], 2, false),
    ("E", [0, 2, 2, 1, 0, 0], 2, false),
    ("A", [X, 0, 2, 2, 2, 0], 2, false),
    ("D", [X, X, 0, 2, 3, 2], 2, false),
    ("Dm", [X, X, 0, 2, 3, 1], 2, false),
    ("Am7", [X, 0, 2, 0, 1, 0], 2, false),
    ("E7", [0, 2, 0, 1, 0, 0], 2, false),
    ("A7", [X, 0, 2, 0, 2, 0], 2, false),
    ("Cmaj7", [X, 3, 2, 0, 0, 0], 2, false),
    ("Asus4", [X, 0, 2, 2, 3, 0], 2, false),
    ("Dsus2", [X, X, 0, 2, 3, 0], 2, false),
    ("Dsus4", [X, X, 0, 2, 3, 3], 2, false),
    ("Esus4", [0, 2, 2, 2, 0, 0], 2, false),
    ("C", [X, 3, 2, 0, 1, 0], 3, false),
    ("G", [3, 2, 0, 0, 0, 3], 3, false),
    ("D7", [X, X, 0, 2, 1, 2], 3, false),
    ("G7", [3, 2, 0, 0, 0, 1], 3, false),
    ("C7", [X, 3, 2, 3, 1, 0], 3, false),
    ("Dm7", [X, X, 0, 2, 1, 1], 3, false),
    ("Fmaj7", [X, X, 3, 2, 1, 0], 3, false),
    ("Amaj7", [X, 0, 2, 1, 2, 0], 3, false),
    ("Dmaj7", [X, X, 0, 2, 2, 2], 3, false),
    ("B7", [X, 2, 1, 2, 0, 2], 3, false),
    ("F", [1, 3, 3, 2, 1, 1], 5, true),
    ("Bm", [X, 2, 4, 4, 3, 2], 5, true),
];

fn frets_from(raw: [i8; 6]) -> [Option<u8>; 6] {
    raw.map(|f| if f < 0 { None } else { Some(f as u8) })
}

fn shape_from_entry(entry: &(&str, [i8; 6], u8, bool)) -> ChordShape {
    ChordShape {
        frets: frets_from(entry.1),
        difficulty: Difficulty(entry.2),
        barre: entry.3,
    }
}

/// Every chord of the built-in dictionary with its shape, easiest first.
pub fn dictionary() -> Vec<(Chord, ChordShape)> {
    let mut all: Vec<(Chord, ChordShape)> = DICTIONARY
        .iter()
        .map(|entry| {
            let chord = Chord::parse(entry.0).expect("dictionary names are valid chords");
            (chord, shape_from_entry(entry))
        })
        .collect();
    // Stable sort keeps the hand-picked order within one difficulty.
    all.sort_by_key(|(_, shape)| shape.difficulty);
    all
}

/// Barré templates relative to the barré fret, low E to high e.
fn barre_template(quality: Quality, on_a_string: bool) -> Option<[i8; 6]> {
    let template = if on_a_string {
        match quality {
            Quality::Major => [X, 0, 2, 2, 2, 0],
            Quality::Minor => [X, 0, 2, 2, 1, 0],
            Quality::Dom7 => [X, 0, 2, 0, 2, 0],
            Quality::Min7 => [X, 0, 2, 0, 1, 0],
            Quality::Maj7 => [X, 0, 2, 1, 2, 0],
            Quality::Sus2 => [X, 0, 2, 2, 0, 0],
            Quality::Sus4 => [X, 0, 2, 2, 3, 0],
        }
    } else {
        match quality {
            Quality::Major => [0, 2, 2, 1, 0, 0],
            Quality::Minor => [0, 2, 2, 0, 0, 0],
            Quality::Dom7 => [0, 2, 0, 1, 0, 0],
            Quality::Min7 => [0, 2, 0, 0, 0, 0],
            Quality::Sus4 => [0, 2, 2, 2, 0, 0],
            Quality::Maj7 | Quality::Sus2 => return None,
        }
    };
    Some(template)
}

/// A movable barré shape for chords without an open shape.
fn generated_barre(root: PitchClass, quality: Quality) -> Option<ChordShape> {
    let candidates = [(false, PitchClass::E), (true, PitchClass::A)];
    candidates
        .iter()
        .filter_map(|&(on_a, string_root)| {
            let mut fret = string_root.interval_to(root);
            if fret == 0 {
                fret = 12;
            }
            let template = barre_template(quality, on_a)?;
            let frets = template.map(|t| if t < 0 { None } else { Some(t as u8 + fret) });
            Some((fret, frets))
        })
        .min_by_key(|(fret, _)| *fret)
        .map(|(_, frets)| ChordShape {
            frets,
            difficulty: Difficulty(5),
            barre: true,
        })
}

/// The best shape for a chord: an open shape from the dictionary, otherwise
/// a movable barré shape. Unknown chord types have no shape.
pub fn shape_for(chord: &Chord) -> Option<ChordShape> {
    let quality = chord.quality()?;
    DICTIONARY
        .iter()
        .find(|entry| {
            let known = Chord::parse(entry.0).expect("dictionary names are valid chords");
            known.root == chord.root && known.quality() == Some(quality)
        })
        .map(shape_from_entry)
        .or_else(|| generated_barre(chord.root, quality))
}

/// Difficulty of a chord; chords without a shape count as hardest.
pub fn difficulty_of(chord: &Chord) -> Difficulty {
    shape_for(chord)
        .map(|s| s.difficulty)
        .unwrap_or(Difficulty(6))
}

/// MIDI notes to play for a chord: the guitar shape when there is one,
/// otherwise the chord tones around C3.
pub fn chord_midi_notes(chord: &Chord) -> Vec<u8> {
    match shape_for(chord) {
        Some(shape) => shape.midi_notes(),
        None => {
            let mut notes: Vec<u8> = chord
                .pitch_classes()
                .iter()
                .map(|pc| 48 + chord.root.index() + chord.root.interval_to(*pc))
                .collect();
            if let Some(bass) = chord.bass {
                notes.insert(0, 36 + bass.index());
            }
            notes
        }
    }
}

/// The common spelling of a root when there is no key to follow:
/// C#, Eb, F#, Ab, Bb.
pub fn common_spelling(root: PitchClass) -> Spelling {
    match root.index() {
        3 | 8 | 10 => Spelling::Flats,
        _ => Spelling::Sharps,
    }
}

/// Sorts chords from the easiest shape to the hardest (stable).
pub fn sort_by_ease(chords: &mut [Chord]) {
    chords.sort_by_key(difficulty_of);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(name: &str) -> ChordShape {
        shape_for(&Chord::parse(name).unwrap()).unwrap()
    }

    #[test]
    fn required_open_chords_exist_and_barres_are_hard() {
        for name in [
            "C", "D", "E", "G", "A", "Am", "Dm", "Em", "F", "D7", "E7", "A7", "B7", "Bm",
        ] {
            let found = DICTIONARY.iter().any(|e| e.0 == name);
            assert!(found, "{name} missing from dictionary");
        }
        assert!(shape("F").difficulty.is_hard());
        assert!(shape("Bm").difficulty.is_hard());
        assert!(shape("F").barre);
        assert!(!shape("Em").difficulty.is_hard());
        assert_eq!(shape("Em").difficulty.word(), "lehký");
        assert_eq!(shape("G").difficulty.word(), "střední");
        assert_eq!(shape("F").difficulty.word(), "těžký");
    }

    #[test]
    fn dictionary_shapes_sound_their_chord() {
        for (chord, shape) in dictionary() {
            let expected = chord.pitch_classes();
            for midi in shape.midi_notes() {
                let pc = PitchClass::new(midi as i32);
                assert!(expected.contains(&pc), "{chord}: stray note {pc}");
            }
            // The root must be among the sounding notes.
            assert!(
                shape
                    .midi_notes()
                    .iter()
                    .any(|&m| PitchClass::new(m as i32) == chord.root),
                "{chord}: no root"
            );
        }
    }

    #[test]
    fn generated_barres() {
        let fsharp_m = shape("F#m");
        assert_eq!(
            fsharp_m.frets,
            [Some(2), Some(4), Some(4), Some(2), Some(2), Some(2)]
        );
        assert!(fsharp_m.barre);
        let c_sharp = shape("C#");
        assert_eq!(c_sharp.frets[0], None, "A-string barré at fret 4");
        assert_eq!(c_sharp.frets[1], Some(4));
        let bb = shape("Bb");
        assert_eq!(bb.frets[1], Some(1));
        assert!(shape_for(&Chord::parse("Cadd9").unwrap()).is_none());
    }

    #[test]
    fn ease_order() {
        let mut chords: Vec<Chord> = ["F", "G", "Em", "Am"]
            .iter()
            .map(|n| Chord::parse(n).unwrap())
            .collect();
        sort_by_ease(&mut chords);
        let names: Vec<String> = chords.iter().map(|c| c.to_string()).collect();
        assert_eq!(names, ["Em", "Am", "G", "F"]);
    }

    #[test]
    fn midi_notes_of_g() {
        assert_eq!(shape("G").midi_notes(), vec![43, 47, 50, 55, 59, 67]);
        let unknown = chord_midi_notes(&Chord::parse("Cadd9").unwrap());
        assert_eq!(unknown, vec![48, 52, 55]);
    }
}
