//! Tempo in words and tapping the tempo.

/// Tempo described in plain words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TempoWord {
    Slow,
    Medium,
    Fast,
}

impl TempoWord {
    pub const ALL: [TempoWord; 3] = [TempoWord::Slow, TempoWord::Medium, TempoWord::Fast];

    /// BPM range for the word (inclusive).
    pub fn range(self) -> (u32, u32) {
        match self {
            TempoWord::Slow => (MIN_BPM, 80),
            TempoWord::Medium => (81, 110),
            TempoWord::Fast => (111, MAX_BPM),
        }
    }

    /// Typical BPM used when the word is chosen.
    pub fn default_bpm(self) -> u32 {
        match self {
            TempoWord::Slow => 70,
            TempoWord::Medium => 92,
            TempoWord::Fast => 126,
        }
    }

    pub fn from_bpm(bpm: u32) -> TempoWord {
        if bpm <= TempoWord::Slow.range().1 {
            TempoWord::Slow
        } else if bpm <= TempoWord::Medium.range().1 {
            TempoWord::Medium
        } else {
            TempoWord::Fast
        }
    }

    /// The word as used in commands: "pomalu", "středně", "rychle" (slow, medium, fast).
    pub fn adverb(self) -> &'static str {
        match self {
            TempoWord::Slow => crate::tr!("pomalu", "slow"),
            TempoWord::Medium => crate::tr!("středně", "medium"),
            TempoWord::Fast => crate::tr!("rychle", "fast"),
        }
    }

    /// The word as a label: "pomalé", "střední", "rychlé" (slow, medium, fast).
    pub fn adjective(self) -> &'static str {
        match self {
            TempoWord::Slow => crate::tr!("pomalé", "slow"),
            TempoWord::Medium => crate::tr!("střední", "medium"),
            TempoWord::Fast => crate::tr!("rychlé", "fast"),
        }
    }

    /// Parses a word with or without diacritics ("stredne", "středně", "střední").
    pub fn parse(text: &str) -> Option<TempoWord> {
        let folded = crate::text::fold_diacritics(text.trim()).to_lowercase();
        match folded.as_str() {
            "pomalu" | "pomale" | "slow" => Some(TempoWord::Slow),
            "stredne" | "stredni" | "medium" => Some(TempoWord::Medium),
            "rychle" | "fast" => Some(TempoWord::Fast),
            _ => None,
        }
    }
}

/// Slowest tempo the tool plays.
pub const MIN_BPM: u32 = 40;
/// Fastest tempo the tool plays.
pub const MAX_BPM: u32 = 220;
/// Default tempo of a new song.
pub const DEFAULT_BPM: u32 = 92;

/// Clamps a tempo into the playable range.
pub fn clamp_bpm(bpm: u32) -> u32 {
    bpm.clamp(MIN_BPM, MAX_BPM)
}

/// Tempo from taps: tap a key on each beat, the tool averages the gaps.
#[derive(Debug, Clone, Default)]
pub struct TapTempo {
    taps: Vec<f64>,
}

impl TapTempo {
    /// A pause longer than this starts a new measurement.
    pub const RESET_AFTER_SECONDS: f64 = 2.5;
    /// Only the last taps count, so the tempo can drift while tapping.
    pub const KEEP_TAPS: usize = 8;

    pub fn new() -> Self {
        Self::default()
    }

    /// Records a tap at `seconds` (any monotonic clock) and returns the
    /// tempo once there are at least two taps.
    pub fn tap(&mut self, seconds: f64) -> Option<u32> {
        if let Some(&last) = self.taps.last()
            && (seconds - last > Self::RESET_AFTER_SECONDS || seconds < last)
        {
            self.taps.clear();
        }
        self.taps.push(seconds);
        if self.taps.len() > Self::KEEP_TAPS {
            self.taps.remove(0);
        }
        self.bpm()
    }

    /// Current tempo estimate.
    pub fn bpm(&self) -> Option<u32> {
        if self.taps.len() < 2 {
            return None;
        }
        let span = self.taps.last()? - self.taps.first()?;
        let average_gap = span / (self.taps.len() - 1) as f64;
        if average_gap <= 0.0 {
            return None;
        }
        Some(clamp_bpm((60.0 / average_gap).round() as u32))
    }

    /// Number of taps in the current measurement.
    pub fn count(&self) -> usize {
        self.taps.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_ranges() {
        assert_eq!(TempoWord::from_bpm(70), TempoWord::Slow);
        assert_eq!(TempoWord::from_bpm(80), TempoWord::Slow);
        assert_eq!(TempoWord::from_bpm(81), TempoWord::Medium);
        assert_eq!(TempoWord::from_bpm(92), TempoWord::Medium);
        assert_eq!(TempoWord::from_bpm(111), TempoWord::Fast);
        for word in TempoWord::ALL {
            assert_eq!(TempoWord::from_bpm(word.default_bpm()), word);
        }
        assert_eq!(TempoWord::parse("stredne"), Some(TempoWord::Medium));
        assert_eq!(TempoWord::parse("Středně"), Some(TempoWord::Medium));
        assert_eq!(TempoWord::parse("rychle"), Some(TempoWord::Fast));
        assert_eq!(TempoWord::parse("hodně"), None);
    }

    #[test]
    fn tapping() {
        let mut tap = TapTempo::new();
        assert_eq!(tap.tap(10.0), None);
        assert_eq!(tap.tap(10.5), Some(120));
        assert_eq!(tap.tap(11.0), Some(120));
        // A long pause starts over.
        assert_eq!(tap.tap(20.0), None);
        assert_eq!(tap.tap(21.0), Some(60));
        // Very fast taps are clamped.
        let mut fast = TapTempo::new();
        fast.tap(0.0);
        assert_eq!(fast.tap(0.05), Some(MAX_BPM));
    }
}
