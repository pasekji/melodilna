//! Chord names: parsing, printing and transposing.

use super::note::{PitchClass, Spelling};
use std::fmt;

/// Chord types the tool knows how to finger and play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Quality {
    Major,
    Minor,
    Dom7,
    Min7,
    Maj7,
    Sus2,
    Sus4,
}

impl Quality {
    /// Canonical suffix written after the root.
    pub fn suffix(self) -> &'static str {
        match self {
            Quality::Major => "",
            Quality::Minor => "m",
            Quality::Dom7 => "7",
            Quality::Min7 => "m7",
            Quality::Maj7 => "maj7",
            Quality::Sus2 => "sus2",
            Quality::Sus4 => "sus4",
        }
    }

    /// Recognizes a suffix, including common alternative spellings.
    pub fn from_suffix(suffix: &str) -> Option<Quality> {
        match suffix {
            "" | "maj" | "M" => Some(Quality::Major),
            "m" | "min" | "-" => Some(Quality::Minor),
            "7" => Some(Quality::Dom7),
            "m7" | "min7" | "-7" => Some(Quality::Min7),
            "maj7" | "M7" | "Maj7" => Some(Quality::Maj7),
            "sus2" => Some(Quality::Sus2),
            "sus4" | "sus" => Some(Quality::Sus4),
            _ => None,
        }
    }

    /// Semitones above the root.
    pub fn intervals(self) -> &'static [u8] {
        match self {
            Quality::Major => &[0, 4, 7],
            Quality::Minor => &[0, 3, 7],
            Quality::Dom7 => &[0, 4, 7, 10],
            Quality::Min7 => &[0, 3, 7, 10],
            Quality::Maj7 => &[0, 4, 7, 11],
            Quality::Sus2 => &[0, 2, 7],
            Quality::Sus4 => &[0, 5, 7],
        }
    }

    /// Is the chord's character minor (sad)?
    pub fn is_minor(self) -> bool {
        matches!(self, Quality::Minor | Quality::Min7)
    }
}

/// A chord symbol such as `Am`, `F#7` or `C/G`.
///
/// The suffix is kept as written so that unknown chord types survive
/// transposition and saving unchanged.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Chord {
    pub root: PitchClass,
    pub spelling: Spelling,
    pub suffix: String,
    pub bass: Option<PitchClass>,
}

impl Chord {
    /// A chord from a root and a known quality, spelled with sharps.
    pub fn new(root: PitchClass, quality: Quality) -> Self {
        Chord {
            root,
            spelling: Spelling::Sharps,
            suffix: quality.suffix().to_string(),
            bass: None,
        }
    }

    /// Parses a chord symbol. Returns `None` for text that is not a chord.
    pub fn parse(text: &str) -> Option<Chord> {
        let text = text.trim();
        let (root, spelling, used) = PitchClass::parse_prefix(text)?;
        let rest = &text[used..];
        let (suffix, bass) = match rest.split_once('/') {
            Some((suffix, bass_text)) => {
                let (bass, _, bass_used) = PitchClass::parse_prefix(bass_text)?;
                if bass_used != bass_text.len() {
                    return None;
                }
                (suffix, Some(bass))
            }
            None => (rest, None),
        };
        if !is_valid_suffix(suffix) {
            return None;
        }
        Some(Chord {
            root,
            spelling,
            suffix: suffix.to_string(),
            bass,
        })
    }

    /// The chord type, if it is one we know.
    pub fn quality(&self) -> Option<Quality> {
        Quality::from_suffix(&self.suffix)
    }

    /// Is the chord minor? Unknown types count as minor when the suffix starts with `m`
    /// (but not `maj`).
    pub fn is_minor(&self) -> bool {
        match self.quality() {
            Some(q) => q.is_minor(),
            None => self.suffix.starts_with('m') && !self.suffix.starts_with("maj"),
        }
    }

    /// The same chord moved by `semitones`, spelled with `spelling`.
    pub fn transposed(&self, semitones: i32, spelling: Spelling) -> Chord {
        Chord {
            root: self.root.transpose(semitones),
            spelling,
            suffix: self.suffix.clone(),
            bass: self.bass.map(|b| b.transpose(semitones)),
        }
    }

    /// Pitch classes of the chord tones (root first). Unknown types fall back
    /// to a major or minor triad.
    pub fn pitch_classes(&self) -> Vec<PitchClass> {
        let quality = self.quality().unwrap_or(if self.is_minor() {
            Quality::Minor
        } else {
            Quality::Major
        });
        quality
            .intervals()
            .iter()
            .map(|&i| self.root.transpose(i as i32))
            .collect()
    }
}

impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.root.name(self.spelling), self.suffix)?;
        if let Some(bass) = self.bass {
            write!(f, "/{}", bass.name(self.spelling))?;
        }
        Ok(())
    }
}

/// Chord suffixes are built from these pieces (plus digits).
const SUFFIX_PIECES: &[&str] = &[
    "maj", "min", "dim", "aug", "sus", "add", "m", "M", "b", "#", "+", "-", "(", ")", "°", "ø",
];

/// Is `suffix` made only of known chord suffix pieces and digits?
fn is_valid_suffix(suffix: &str) -> bool {
    let mut rest = suffix;
    while !rest.is_empty() {
        if let Some(c) = rest.chars().next()
            && c.is_ascii_digit()
        {
            rest = &rest[1..];
            continue;
        }
        match SUFFIX_PIECES.iter().find(|p| rest.starts_with(*p)) {
            Some(piece) => rest = &rest[piece.len()..],
            None => return false,
        }
    }
    true
}

/// Parses a space separated list of chords, e.g. `"Am F C G"`.
/// Returns the first word that is not a chord as the error.
pub fn parse_chord_list(text: &str) -> Result<Vec<Chord>, String> {
    text.split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty())
        .map(|w| Chord::parse(w).ok_or_else(|| w.to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_print() {
        for name in [
            "C", "Am", "F#m", "Bb", "D7", "Cmaj7", "Asus2", "Esus4", "C/G", "Ebm7", "Cadd9",
        ] {
            let chord = Chord::parse(name).unwrap_or_else(|| panic!("{name}"));
            assert_eq!(chord.to_string(), name);
        }
        assert_eq!(Chord::parse("Hm").unwrap().to_string(), "Bm");
        assert!(Chord::parse("N.C.").is_none());
        assert!(Chord::parse("hello").is_none());
        assert!(Chord::parse("Hello").is_none());
        assert!(Chord::parse("Am7b5").is_some());
        assert!(Chord::parse("Csus").is_some());
        assert!(Chord::parse("Dmaj9").is_some());
        assert!(Chord::parse("C/x").is_none());
        assert!(Chord::parse("").is_none());
    }

    #[test]
    fn qualities() {
        assert_eq!(Chord::parse("Am").unwrap().quality(), Some(Quality::Minor));
        assert_eq!(
            Chord::parse("Amin").unwrap().quality(),
            Some(Quality::Minor)
        );
        assert_eq!(Chord::parse("G7").unwrap().quality(), Some(Quality::Dom7));
        assert_eq!(Chord::parse("Cadd9").unwrap().quality(), None);
        assert!(Chord::parse("Am").unwrap().is_minor());
        assert!(!Chord::parse("Cmaj7").unwrap().is_minor());
        assert!(Chord::parse("Em9").unwrap().is_minor());
    }

    #[test]
    fn transposing_keeps_suffix_and_bass() {
        let c = Chord::parse("C/G").unwrap();
        assert_eq!(c.transposed(2, Spelling::Sharps).to_string(), "D/A");
        let am = Chord::parse("Am7").unwrap();
        assert_eq!(am.transposed(1, Spelling::Flats).to_string(), "Bbm7");
        assert_eq!(am.transposed(1, Spelling::Sharps).to_string(), "A#m7");
        assert_eq!(am.transposed(-12, Spelling::Sharps).to_string(), "Am7");
    }

    #[test]
    fn chord_tones() {
        let tones = Chord::parse("Am").unwrap().pitch_classes();
        assert_eq!(tones, vec![PitchClass::A, PitchClass::C, PitchClass::E]);
    }

    #[test]
    fn chord_lists() {
        let list = parse_chord_list("Am F, C  G").unwrap();
        assert_eq!(list.len(), 4);
        assert_eq!(parse_chord_list("Am hello").unwrap_err(), "hello");
    }
}
