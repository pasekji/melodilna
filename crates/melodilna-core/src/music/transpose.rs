//! Moving songs up and down, and the capo.

use super::chord::Chord;
use super::key::Key;
use super::note::Spelling;
use super::shapes::{Difficulty, common_spelling, difficulty_of};

/// Spelling to use for a chord after moving a song: the key's spelling when
/// the key is known, otherwise the usual name of the new root.
pub fn spelling_after(chord: &Chord, semitones: i32, key: Option<Key>) -> Spelling {
    match key {
        Some(key) => key.transposed(semitones).spelling(),
        None => common_spelling(chord.root.transpose(semitones)),
    }
}

/// Moves a chord by `semitones`, spelled to fit the (moved) key.
pub fn transpose_chord(chord: &Chord, semitones: i32, key: Option<Key>) -> Chord {
    chord.transposed(semitones, spelling_after(chord, semitones, key))
}

/// The capo advice after moving a song.
#[derive(Debug, Clone, PartialEq)]
pub struct CapoSuggestion {
    /// Fret to put the capo on.
    pub capo: u8,
    /// Shapes to play with the capo on, in the same order as the song chords.
    pub shapes: Vec<Chord>,
}

/// Highest capo position we suggest.
pub const MAX_CAPO: u8 = 7;

/// The shapes to play for `chords` with a capo on `capo`.
pub fn shapes_with_capo(chords: &[Chord], capo: u8) -> Vec<Chord> {
    chords
        .iter()
        .map(|c| {
            let root = c.root.transpose(-(capo as i32));
            c.transposed(-(capo as i32), common_spelling(root))
        })
        .collect()
}

/// When some chords are hard and a capo makes all of them easy, suggests the
/// capo position with the easiest shapes. Returns `None` when the chords are
/// already easy or no capo helps.
pub fn suggest_capo(chords: &[Chord]) -> Option<CapoSuggestion> {
    let all_easy = |list: &[Chord]| list.iter().all(|c| !difficulty_of(c).is_hard());
    if chords.is_empty() || all_easy(chords) {
        return None;
    }
    (1..=MAX_CAPO)
        .map(|capo| (capo, shapes_with_capo(chords, capo)))
        .filter(|(_, shapes)| all_easy(shapes))
        .min_by_key(|(capo, shapes)| {
            let total: u32 = shapes
                .iter()
                .map(|c| difficulty_of(c).0 as u32)
                .sum::<u32>();
            (total, *capo)
        })
        .map(|(capo, shapes)| CapoSuggestion { capo, shapes })
}

/// The hardest shape among chords.
pub fn hardest(chords: &[Chord]) -> Option<Difficulty> {
    chords.iter().map(difficulty_of).max()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::chord::parse_chord_list;

    fn names(chords: &[Chord]) -> Vec<String> {
        chords.iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn moving_a_progression_up_and_down() {
        let key = Key::parse("Am");
        let chords = parse_chord_list("Am F C G").unwrap();
        let up: Vec<Chord> = chords.iter().map(|c| transpose_chord(c, 1, key)).collect();
        assert_eq!(names(&up), ["Bbm", "Gb", "Db", "Ab"]);
        let down: Vec<Chord> = chords.iter().map(|c| transpose_chord(c, -2, key)).collect();
        assert_eq!(names(&down), ["Gm", "Eb", "Bb", "F"]);
        let back: Vec<Chord> = up
            .iter()
            .map(|c| transpose_chord(c, -1, Key::parse("Bbm")))
            .collect();
        assert_eq!(names(&back), ["Am", "F", "C", "G"]);
    }

    #[test]
    fn capo_after_moving_up() {
        // Moved up two steps, the song needs a barré Bm; capo 7 gives easy shapes.
        let chords = parse_chord_list("Bm G D A").unwrap();
        let suggestion = suggest_capo(&chords).unwrap();
        assert_eq!(suggestion.capo, 7);
        assert_eq!(names(&suggestion.shapes), ["Em", "C", "G", "D"]);
    }

    #[test]
    fn capo_only_when_needed() {
        // F is a barré; capo 5 turns the progression into easy shapes.
        let chords = parse_chord_list("Am F C G").unwrap();
        let suggestion = suggest_capo(&chords).unwrap();
        assert_eq!(suggestion.capo, 5);
        assert_eq!(names(&suggestion.shapes), ["Em", "C", "G", "D"]);
        let easy = parse_chord_list("Em C G D").unwrap();
        assert!(suggest_capo(&easy).is_none());
    }

    #[test]
    fn capo_shapes() {
        let chords = parse_chord_list("Bb F Gm Eb").unwrap();
        let s = suggest_capo(&chords).unwrap();
        for shape in &s.shapes {
            assert!(!difficulty_of(shape).is_hard(), "{shape}");
        }
        assert_eq!(names(&shapes_with_capo(&chords, 3)), ["G", "D", "Em", "C"]);
    }
}
