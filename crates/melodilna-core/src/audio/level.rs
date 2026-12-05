//! Describing signal levels in words.

/// Peak level of a recorded signal, described in plain words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelWord {
    /// Exactly zero: the input is muted or blocked (missing permission).
    Zero,
    /// Some signal, but too quiet to be useful.
    Silence,
    /// Audible but weak.
    Weak,
    /// Good level.
    Fine,
}

impl LevelWord {
    /// Below this peak (about -50 dBFS) we call the signal silence.
    pub const SILENCE_BELOW: f32 = 0.003;
    /// Below this peak (about -26 dBFS) we call the signal weak.
    pub const WEAK_BELOW: f32 = 0.05;

    pub fn from_peak(peak: f32) -> Self {
        let peak = peak.abs();
        if peak == 0.0 {
            LevelWord::Zero
        } else if peak < Self::SILENCE_BELOW {
            LevelWord::Silence
        } else if peak < Self::WEAK_BELOW {
            LevelWord::Weak
        } else {
            LevelWord::Fine
        }
    }

    /// The word shown to the user.
    pub fn word(self) -> &'static str {
        match self {
            LevelWord::Zero | LevelWord::Silence => crate::tr!("ticho", "silence"),
            LevelWord::Weak => crate::tr!("slabé", "weak"),
            LevelWord::Fine => crate::tr!("v pořádku", "good"),
        }
    }
}

/// Largest absolute sample value.
pub fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0_f32, |acc, s| acc.max(s.abs()))
}

/// Peak in decibels relative to full scale. Silence gives `f32::NEG_INFINITY`.
pub fn peak_dbfs(peak: f32) -> f32 {
    20.0 * peak.abs().log10()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_for_levels() {
        assert_eq!(LevelWord::from_peak(0.0), LevelWord::Zero);
        assert_eq!(LevelWord::from_peak(0.001).word(), "ticho");
        assert_eq!(LevelWord::from_peak(0.01).word(), "slabé");
        assert_eq!(LevelWord::from_peak(0.4).word(), "v pořádku");
        assert_eq!(LevelWord::from_peak(-0.4).word(), "v pořádku");
    }

    #[test]
    fn peak_finds_largest_magnitude() {
        assert_eq!(peak(&[0.1, -0.7, 0.3]), 0.7);
        assert_eq!(peak(&[]), 0.0);
        assert!((peak_dbfs(0.5) + 6.02).abs() < 0.01);
    }
}
