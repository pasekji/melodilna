//! Small measurement helpers used by tests and diagnostics.

/// Estimates the fundamental frequency of a steady tone with autocorrelation.
///
/// Good enough to check that a rendered note has the right pitch; it is not a
/// general pitch detector.
pub fn estimate_frequency(samples: &[f32], sample_rate: u32) -> f32 {
    let sr = sample_rate as f32;
    let min_lag = (sr / 2000.0) as usize;
    let max_lag = ((sr / 40.0) as usize).min(samples.len() / 2);
    let correlation = |lag: usize| -> f32 {
        samples
            .iter()
            .zip(&samples[lag..])
            .map(|(a, b)| a * b)
            .sum::<f32>()
            / (samples.len() - lag) as f32
    };
    let energy = correlation(0);
    if energy <= 0.0 {
        return 0.0;
    }
    // Pick the first lag whose correlation is close to the global maximum.
    // That avoids octave errors where a multiple of the period scores higher.
    let values: Vec<f32> = (0..=max_lag)
        .map(|lag| if lag < min_lag { 0.0 } else { correlation(lag) })
        .collect();
    let best = values.iter().cloned().fold(f32::MIN, f32::max);
    let mut lag = (min_lag..=max_lag)
        .find(|&l| {
            values[l] >= 0.9 * best
                && values[l] >= values[l - 1]
                && (l + 1 > max_lag || values[l] >= values[l + 1])
        })
        .unwrap_or(min_lag);
    // Parabolic interpolation around the peak for sub-sample accuracy.
    let mut refined = lag as f32;
    if lag > min_lag && lag < max_lag {
        let (a, b, c) = (values[lag - 1], values[lag], values[lag + 1]);
        let denom = a - 2.0 * b + c;
        if denom.abs() > f32::EPSILON {
            refined += 0.5 * (a - c) / denom;
        }
    } else {
        lag = lag.max(1);
        refined = lag as f32;
    }
    sr / refined
}

/// Index of the first sample whose magnitude exceeds `threshold`.
pub fn first_onset(samples: &[f32], threshold: f32) -> Option<usize> {
    samples.iter().position(|s| s.abs() > threshold)
}

/// Root mean square of a buffer.
pub fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}
