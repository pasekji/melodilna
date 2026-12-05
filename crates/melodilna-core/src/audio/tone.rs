//! The short test tone played by `melo zvuk`.

use std::f32::consts::TAU;

/// Frequency of the test tone (the note A above middle C).
pub const TEST_TONE_HZ: f32 = 440.0;
/// Length of the test tone in seconds.
pub const TEST_TONE_SECONDS: f32 = 1.0;

/// Renders a quiet sine tone with short fades so it does not click.
pub fn render_test_tone(sample_rate: u32) -> Vec<f32> {
    render_sine(TEST_TONE_HZ, TEST_TONE_SECONDS, 0.3, sample_rate)
}

/// Renders a sine wave of the given frequency, length and amplitude.
pub fn render_sine(freq: f32, seconds: f32, amplitude: f32, sample_rate: u32) -> Vec<f32> {
    let sr = sample_rate as f32;
    let len = (seconds * sr).round() as usize;
    let fade = ((0.01 * sr) as usize).max(1).min(len / 2);
    (0..len)
        .map(|i| {
            let envelope = if i < fade {
                i as f32 / fade as f32
            } else if i >= len - fade {
                (len - 1 - i) as f32 / fade as f32
            } else {
                1.0
            };
            amplitude * envelope * (TAU * freq * i as f32 / sr).sin()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::analysis::estimate_frequency;

    #[test]
    fn test_tone_has_expected_length_and_pitch() {
        for sr in [44_100, 48_000] {
            let tone = render_test_tone(sr);
            assert_eq!(tone.len(), sr as usize);
            let freq = estimate_frequency(&tone[1000..20_000], sr);
            assert!((freq - 440.0).abs() < 1.0, "{freq}");
            assert_eq!(tone[0], 0.0);
        }
    }
}
