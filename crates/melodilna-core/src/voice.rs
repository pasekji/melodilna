//! The singer's comfortable voice range and what follows from it.

use crate::music::key::Key;
use crate::music::note::{PitchClass, Spelling};
use crate::settings::VoiceSettings;

/// A comfortable range of notes, as MIDI note numbers (inclusive).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceRange {
    pub low: u8,
    pub high: u8,
}

/// Narrowest range accepted from a measurement (in steps).
pub const MIN_WIDTH: u8 = 4;

impl VoiceRange {
    /// The careful default when the range was not measured: G3 to E4, where
    /// most voices are comfortable (lower voices sing it an octave down,
    /// which the exercises accept).
    pub const DEFAULT: VoiceRange = VoiceRange { low: 55, high: 64 };

    /// A range from two measured pitches (fractional MIDI), rounded inwards
    /// so the ends stay comfortable. `None` when the two are too close.
    pub fn from_measured(lowest: f32, highest: f32) -> Option<VoiceRange> {
        let (lowest, highest) = if lowest <= highest {
            (lowest, highest)
        } else {
            (highest, lowest)
        };
        let low = lowest.ceil().clamp(24.0, 108.0) as u8;
        let high = highest.floor().clamp(24.0, 108.0) as u8;
        (high >= low + MIN_WIDTH).then_some(VoiceRange { low, high })
    }

    /// The range from the settings, if it was measured.
    pub fn from_settings(settings: &VoiceSettings) -> Option<VoiceRange> {
        match (settings.nejnizsi, settings.nejvyssi) {
            (Some(low), Some(high)) if high >= low + MIN_WIDTH => Some(VoiceRange { low, high }),
            _ => None,
        }
    }

    pub fn contains(&self, midi: u8) -> bool {
        (self.low..=self.high).contains(&midi)
    }

    /// Width in steps.
    pub fn width(&self) -> u8 {
        self.high - self.low
    }

    /// The ends as note names: "G3 až E4".
    pub fn names(&self) -> String {
        crate::trf!(
            "{} až {}",
            "{} to {}",
            note_name(self.low),
            note_name(self.high)
        )
    }

    /// The width in plain words.
    pub fn width_words(&self) -> &'static str {
        match self.width() {
            0..=9 => crate::tr!("úzký", "narrow"),
            10..=16 => crate::tr!("střední", "medium"),
            _ => crate::tr!("široký", "wide"),
        }
    }

    /// How many steps to move a song in `key` so that a typical melody
    /// (around the home note and a few steps above it) sits in the middle of
    /// the range. The octave is free (everyone sings in their own octave),
    /// so only the note matters; the result is between -6 and 6, and the
    /// smaller move wins a tie.
    pub fn suggest_shift(&self, key: Key) -> i32 {
        let center = (self.low as f32 + self.high as f32) / 2.0;
        let melody_above_home = 4.0;
        let distance = |shift: i32| -> f32 {
            let home = key.tonic.transpose(shift).index() as f32;
            // The melody centre in every octave; the nearest one counts.
            (0..10)
                .map(|octave| (home + 12.0 * octave as f32 + melody_above_home - center).abs())
                .fold(f32::MAX, f32::min)
        };
        let mut best = 0;
        for shift in [0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5, 6, -6] {
            if distance(shift) + 1e-3 < distance(best) {
                best = shift;
            }
        }
        best
    }
}

/// A note with its octave in English notation: 57 → "A3", 61 → "C#4".
pub fn note_name(midi: u8) -> String {
    let octave = midi as i32 / 12 - 1;
    format!(
        "{}{octave}",
        PitchClass::new(midi as i32).name(Spelling::Sharps)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measured_ranges_round_inwards() {
        let range = VoiceRange::from_measured(44.6, 64.4).unwrap();
        assert_eq!(range, VoiceRange { low: 45, high: 64 });
        assert_eq!(range.names(), "A2 až E4");
        assert_eq!(range.width_words(), "široký");
        // Swapped order is fine, too close is not.
        assert_eq!(VoiceRange::from_measured(64.0, 45.0).unwrap().low, 45);
        assert!(VoiceRange::from_measured(60.0, 62.5).is_none());
        assert!(VoiceRange::DEFAULT.contains(60));
        assert_eq!(VoiceRange::DEFAULT.names(), "G3 až E4");
    }

    #[test]
    fn note_names_with_octaves() {
        assert_eq!(note_name(60), "C4");
        assert_eq!(note_name(69), "A4");
        assert_eq!(note_name(61), "C#4");
        assert_eq!(note_name(47), "B2");
    }

    #[test]
    fn settings_need_both_ends() {
        let none = VoiceSettings::default();
        assert!(VoiceRange::from_settings(&none).is_none());
        let measured = VoiceSettings {
            nejnizsi: Some(48),
            nejvyssi: Some(67),
        };
        assert_eq!(
            VoiceRange::from_settings(&measured),
            Some(VoiceRange { low: 48, high: 67 })
        );
    }

    #[test]
    fn shift_puts_the_melody_in_the_middle() {
        let a_minor = Key::parse("Am").unwrap();
        // Centre 59 (B3): A + 4 steps = C#; moving the home note down two
        // steps (G) puts the melody centre right on B.
        let range = VoiceRange { low: 52, high: 66 };
        assert_eq!(range.suggest_shift(a_minor), -2);
        // A range whose centre already fits keeps the song where it is.
        let fits = VoiceRange { low: 54, high: 68 };
        assert_eq!(fits.suggest_shift(a_minor), 0);
        for low in 40..70 {
            let range = VoiceRange {
                low,
                high: low + 12,
            };
            assert!((-6..=6).contains(&range.suggest_shift(a_minor)));
        }
    }
}
