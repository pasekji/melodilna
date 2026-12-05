//! Pitch detection for the voice exercises (Ozvěna).
//!
//! The detector is YIN (de Cheveigné and Kawahara, 2002). For each block it
//! compares the signal with itself shifted by every possible period; the
//! period where the signal repeats best is the pitch. The normalized
//! difference at that period also says how sure the detection is, which
//! gives the confidence for free.
//!
//! Everything works on plain `f32` blocks, independent of any audio device.

/// Lowest pitch detected (a deep male voice).
pub const MIN_HZ: f32 = 60.0;
/// Highest pitch detected (a high female voice).
pub const MAX_HZ: f32 = 1100.0;
/// Below this level (RMS) a block is silence.
pub const SILENCE_RMS: f32 = 0.008;
/// YIN threshold: a period counts when the normalized difference drops below it.
const THRESHOLD: f32 = 0.2;
/// Frames with less confidence than this are not judged.
pub const MIN_CLARITY: f32 = 0.6;

/// A detected pitch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pitch {
    pub hz: f32,
    /// How sure the detection is, 0 to 1.
    pub clarity: f32,
}

impl Pitch {
    /// The pitch as a (fractional) MIDI note number.
    pub fn midi(&self) -> f32 {
        hz_to_midi(self.hz)
    }
}

/// Frequency to a fractional MIDI note number (A4 = 69 = 440 Hz).
pub fn hz_to_midi(hz: f32) -> f32 {
    69.0 + 12.0 * (hz / 440.0).log2()
}

/// The YIN detector for one sample rate. Its buffers are allocated once.
#[derive(Debug, Clone)]
pub struct Yin {
    sample_rate: u32,
    tau_min: usize,
    tau_max: usize,
    difference: Vec<f32>,
    normalized: Vec<f32>,
}

impl Yin {
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate as f32;
        let tau_min = ((sr / MAX_HZ).floor() as usize).max(2);
        let tau_max = (sr / MIN_HZ).ceil() as usize + 1;
        Yin {
            sample_rate,
            tau_min,
            tau_max,
            difference: vec![0.0; tau_max + 2],
            normalized: vec![0.0; tau_max + 2],
        }
    }

    /// Samples one block must have: two of the longest periods.
    pub fn window_len(&self) -> usize {
        2 * self.tau_max
    }

    /// Detects the pitch of a block, or `None` for silence and for sounds
    /// without a clear pitch.
    pub fn detect(&mut self, block: &[f32]) -> Option<Pitch> {
        if block.len() < self.window_len() {
            return None;
        }
        let rms = (block.iter().map(|s| s * s).sum::<f32>() / block.len() as f32).sqrt();
        if rms < SILENCE_RMS {
            return None;
        }
        let tau_max = self.tau_max;
        let width = block.len() - tau_max;

        // 1. Difference: how much the signal differs from itself shifted by tau.
        for tau in 1..=tau_max {
            let mut sum = 0.0;
            for j in 0..width {
                let d = block[j] - block[j + tau];
                sum += d * d;
            }
            self.difference[tau] = sum;
        }
        // 2. Normalized by the running average, so short periods are not favoured.
        self.normalized[0] = 1.0;
        let mut running = 0.0;
        for tau in 1..=tau_max {
            running += self.difference[tau];
            self.normalized[tau] = if running > 0.0 {
                self.difference[tau] * tau as f32 / running
            } else {
                1.0
            };
        }
        // 3. The first period under the threshold, then down to its local minimum.
        let mut tau = (self.tau_min..tau_max).find(|&t| self.normalized[t] < THRESHOLD)?;
        while tau + 1 < tau_max && self.normalized[tau + 1] < self.normalized[tau] {
            tau += 1;
        }
        // 4. A parabola through the three points around the minimum, for
        //    precision finer than one sample.
        let (a, b, c) = (
            self.normalized[tau - 1],
            self.normalized[tau],
            self.normalized[tau + 1],
        );
        let denominator = a - 2.0 * b + c;
        let offset = if denominator.abs() > f32::EPSILON {
            (0.5 * (a - c) / denominator).clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let hz = self.sample_rate as f32 / (tau as f32 + offset);
        if !(MIN_HZ * 0.95..=MAX_HZ * 1.05).contains(&hz) {
            return None;
        }
        Some(Pitch {
            hz,
            clarity: (1.0 - b).clamp(0.0, 1.0),
        })
    }
}

/// One analysed moment of a recording.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// Time of the frame's middle, in seconds from the start.
    pub time: f32,
    pub pitch: Option<Pitch>,
}

impl Frame {
    /// The pitch as MIDI, when the frame is sure enough to be judged.
    pub fn judged_midi(&self) -> Option<f32> {
        self.pitch
            .filter(|p| p.clarity >= MIN_CLARITY)
            .map(|p| p.midi())
    }
}

/// Cuts a stream of samples into overlapping blocks and detects each.
#[derive(Debug, Clone)]
pub struct PitchTracker {
    yin: Yin,
    sample_rate: u32,
    window: usize,
    hop: usize,
    buffer: Vec<f32>,
    frames_done: u64,
}

impl PitchTracker {
    pub fn new(sample_rate: u32) -> Self {
        let yin = Yin::new(sample_rate);
        let window = yin.window_len();
        PitchTracker {
            yin,
            sample_rate,
            window,
            hop: window / 2,
            buffer: Vec::with_capacity(window * 2),
            frames_done: 0,
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Seconds between frames.
    pub fn hop_seconds(&self) -> f32 {
        self.hop as f32 / self.sample_rate as f32
    }

    /// Adds samples and returns the frames that became complete.
    pub fn push(&mut self, samples: &[f32]) -> Vec<Frame> {
        self.buffer.extend_from_slice(samples);
        let mut frames = Vec::new();
        while self.buffer.len() >= self.window {
            let pitch = self.yin.detect(&self.buffer[..self.window]);
            let start = self.frames_done * self.hop as u64;
            let middle = start as f32 + self.window as f32 / 2.0;
            frames.push(Frame {
                time: middle / self.sample_rate as f32,
                pitch,
            });
            self.frames_done += 1;
            self.buffer.drain(..self.hop);
        }
        frames
    }

    /// Starts over (time back to zero).
    pub fn reset(&mut self) {
        self.buffer.clear();
        self.frames_done = 0;
    }
}

/// All frames of a recording (convenience for whole buffers).
pub fn track(samples: &[f32], sample_rate: u32) -> Vec<Frame> {
    PitchTracker::new(sample_rate).push(samples)
}

// ----- judging ---------------------------------------------------------------

/// How far the sung note is from the target in cents (hundredths of a
/// step), regardless of octave: the result is between -600 and 600, so a
/// lower or higher voice singing the same note an octave away is spot on.
pub fn cents_from_target(target_midi: f32, sung_midi: f32) -> f32 {
    let difference = (sung_midi - target_midi) * 100.0;
    (difference + 600.0).rem_euclid(1200.0) - 600.0
}

/// The plain-word answer for one note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Verdict {
    Low,
    OnTarget,
    High,
}

impl Verdict {
    pub fn word(self) -> &'static str {
        match self {
            Verdict::Low => crate::tr!("nízko", "low"),
            Verdict::OnTarget => crate::tr!("sedí", "on pitch"),
            Verdict::High => crate::tr!("vysoko", "high"),
        }
    }
}

/// Judges a note `cents` away from the target with a tolerance in cents.
pub fn verdict(cents: f32, tolerance: f32) -> Verdict {
    if cents < -tolerance {
        Verdict::Low
    } else if cents > tolerance {
        Verdict::High
    } else {
        Verdict::OnTarget
    }
}

/// A sung note found in a recording.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment {
    pub start: f32,
    pub end: f32,
    /// Median pitch of the steady middle, as MIDI.
    pub midi: f32,
}

/// A pause longer than this ends a note.
const GAP_SECONDS: f32 = 0.12;
/// Notes shorter than this are noise.
const MIN_NOTE_SECONDS: f32 = 0.15;
/// A move further than this (in steps) starts a new note...
const SPLIT_STEPS: f32 = 0.7;
/// ...when it lasts this many frames.
const SPLIT_FRAMES: usize = 3;
/// Share of a note cut off at its start (the attack) and at its end.
const TRIM_START: f32 = 0.25;
const TRIM_END: f32 = 0.2;

fn median(values: &mut [f32]) -> Option<f32> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(|a, b| a.total_cmp(b));
    let middle = values.len() / 2;
    Some(if values.len().is_multiple_of(2) {
        0.5 * (values[middle - 1] + values[middle])
    } else {
        values[middle]
    })
}

/// The steady pitch of a run of frames: the attack and the end are cut off
/// and the median of the rest is taken.
pub fn steady_midi(frames: &[(f32, f32)]) -> Option<f32> {
    let n = frames.len();
    let skip_start = ((n as f32 * TRIM_START) as usize).min(n.saturating_sub(1));
    let skip_end = (n as f32 * TRIM_END) as usize;
    let end = n.saturating_sub(skip_end).max(skip_start + 1).min(n);
    let mut middle: Vec<f32> = frames[skip_start..end].iter().map(|(_, m)| *m).collect();
    median(&mut middle)
}

/// Splits a recording into sung notes by pauses and by changes of pitch.
pub fn segments(frames: &[Frame]) -> Vec<Segment> {
    let mut result = Vec::new();
    // Voiced runs (time, midi) separated by long enough pauses.
    let mut current: Vec<(f32, f32)> = Vec::new();
    let mut last_voiced: Option<f32> = None;
    let finish = |run: &mut Vec<(f32, f32)>, result: &mut Vec<Segment>| {
        for note in split_by_pitch(run) {
            let (start, end) = (note[0].0, note[note.len() - 1].0);
            if end - start + 1e-3 >= MIN_NOTE_SECONDS
                && let Some(midi) = steady_midi(&note)
            {
                result.push(Segment { start, end, midi });
            }
        }
        run.clear();
    };
    for frame in frames {
        match frame.judged_midi() {
            Some(midi) => {
                if let Some(last) = last_voiced
                    && frame.time - last > GAP_SECONDS
                {
                    finish(&mut current, &mut result);
                }
                current.push((frame.time, midi));
                last_voiced = Some(frame.time);
            }
            None => {
                if let Some(last) = last_voiced
                    && frame.time - last > GAP_SECONDS
                    && !current.is_empty()
                {
                    finish(&mut current, &mut result);
                }
            }
        }
    }
    finish(&mut current, &mut result);
    result
}

/// Splits one voiced run where the pitch moves away and stays away.
fn split_by_pitch(run: &[(f32, f32)]) -> Vec<Vec<(f32, f32)>> {
    let mut notes: Vec<Vec<(f32, f32)>> = Vec::new();
    let mut note: Vec<(f32, f32)> = Vec::new();
    let mut i = 0;
    while i < run.len() {
        if note.len() >= SPLIT_FRAMES {
            let mut recent: Vec<f32> = note.iter().rev().take(5).map(|(_, m)| *m).collect();
            let reference = median(&mut recent).unwrap_or(run[i].1);
            let moved = run[i..]
                .iter()
                .take(SPLIT_FRAMES)
                .all(|(_, m)| (m - reference).abs() > SPLIT_STEPS);
            if moved && run.len() - i >= SPLIT_FRAMES {
                notes.push(std::mem::take(&mut note));
            }
        }
        note.push(run[i]);
        i += 1;
    }
    if !note.is_empty() {
        notes.push(note);
    }
    notes
}

/// The steady pitch of the longest sung note in a recording.
pub fn longest_note(frames: &[Frame]) -> Option<Segment> {
    segments(frames)
        .into_iter()
        .max_by(|a, b| (a.end - a.start).total_cmp(&(b.end - b.start)))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::music::note::midi_to_hz;
    use std::f32::consts::TAU;

    /// A small deterministic noise source.
    pub struct Noise(u32);

    impl Noise {
        pub fn new(seed: u32) -> Self {
            Noise(seed.max(1))
        }
        pub fn next(&mut self) -> f32 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            self.0 = x;
            (x as f32 / u32::MAX as f32) * 2.0 - 1.0
        }
    }

    /// A voice-like tone: a fundamental and a few weaker harmonics.
    pub fn voice(hz: f32, seconds: f32, sample_rate: u32) -> Vec<f32> {
        let n = (seconds * sample_rate as f32) as usize;
        (0..n)
            .map(|i| {
                let t = i as f32 / sample_rate as f32;
                (1..=4)
                    .map(|k| 0.3 / k as f32 * (TAU * hz * k as f32 * t).sin())
                    .sum::<f32>()
            })
            .collect()
    }

    fn cents(hz: f32, expected: f32) -> f32 {
        1200.0 * (hz / expected).log2()
    }

    fn median_hz(frames: &[Frame]) -> f32 {
        let mut values: Vec<f32> = frames
            .iter()
            .filter_map(|f| f.pitch)
            .map(|p| p.hz)
            .collect();
        median(&mut values).expect("some voiced frames")
    }

    #[test]
    fn pure_tones_within_five_cents() {
        for sr in [44_100, 48_000] {
            for hz in [65.0, 82.4, 110.0, 196.0, 261.6, 440.0, 659.3, 1046.5] {
                let n = sr as usize / 2;
                let tone: Vec<f32> = (0..n)
                    .map(|i| 0.4 * (TAU * hz * i as f32 / sr as f32).sin())
                    .collect();
                let frames = track(&tone, sr);
                assert!(!frames.is_empty());
                for frame in &frames {
                    let pitch = frame.pitch.unwrap_or_else(|| panic!("{sr} {hz}: no pitch"));
                    assert!(cents(pitch.hz, hz).abs() < 5.0, "{sr} {hz}: {}", pitch.hz);
                    assert!(pitch.clarity > 0.9);
                }
            }
        }
    }

    #[test]
    fn voice_with_harmonics_is_not_an_octave_off() {
        for sr in [44_100, 48_000] {
            for hz in [98.0, 146.8, 220.0, 392.0] {
                let frames = track(&voice(hz, 0.5, sr), sr);
                assert!(cents(median_hz(&frames), hz).abs() < 5.0, "{sr} {hz}");
            }
        }
    }

    #[test]
    fn vibrato_median_is_the_center() {
        for sr in [44_100, 48_000] {
            let center = 220.0;
            let n = sr as usize;
            let mut phase = 0.0;
            let tone: Vec<f32> = (0..n)
                .map(|i| {
                    let t = i as f32 / sr as f32;
                    // ±30 cents at 5.5 Hz, like a singer's vibrato.
                    let hz = center * 2f32.powf(0.3 / 12.0 * (TAU * 5.5 * t).sin());
                    phase += TAU * hz / sr as f32;
                    0.4 * phase.sin()
                })
                .collect();
            let frames = track(&tone, sr);
            assert!(cents(median_hz(&frames), center).abs() < 5.0, "{sr}");
        }
    }

    #[test]
    fn tone_in_noise() {
        for sr in [44_100, 48_000] {
            let mut noise = Noise::new(7);
            let hz = 311.1;
            let tone: Vec<f32> = voice(hz, 0.6, sr)
                .into_iter()
                .map(|s| s + 0.05 * noise.next())
                .collect();
            let frames = track(&tone, sr);
            let voiced = frames.iter().filter(|f| f.pitch.is_some()).count();
            assert!(
                voiced * 10 >= frames.len() * 9,
                "{sr}: too many unvoiced frames"
            );
            assert!(cents(median_hz(&frames), hz).abs() < 5.0, "{sr}");
        }
    }

    #[test]
    fn silence_and_noise_have_no_pitch() {
        for sr in [44_100, 48_000] {
            let silence = vec![0.0; sr as usize / 2];
            assert!(track(&silence, sr).iter().all(|f| f.pitch.is_none()));
            let mut noise = Noise::new(3);
            let quiet: Vec<f32> = (0..sr / 2).map(|_| 0.004 * noise.next()).collect();
            assert!(track(&quiet, sr).iter().all(|f| f.pitch.is_none()));
            let loud: Vec<f32> = (0..sr / 2).map(|_| 0.3 * noise.next()).collect();
            let frames = track(&loud, sr);
            let judged = frames.iter().filter(|f| f.judged_midi().is_some()).count();
            assert_eq!(judged, 0, "{sr}: noise judged as a tone");
        }
    }

    #[test]
    fn octave_does_not_matter_when_judging() {
        assert!((cents_from_target(57.0, 69.0)).abs() < 1e-3);
        assert!((cents_from_target(57.0, 45.0)).abs() < 1e-3);
        assert!((cents_from_target(57.0, 57.3) - 30.0).abs() < 1e-3);
        assert!((cents_from_target(57.0, 68.7) + 30.0).abs() < 1e-3);
        assert_eq!(verdict(-30.0, 50.0), Verdict::OnTarget);
        assert_eq!(verdict(-60.0, 50.0), Verdict::Low);
        assert_eq!(verdict(40.0, 35.0), Verdict::High);
        // A whole recording an octave below the target.
        let sr = 48_000;
        let frames = track(&voice(midi_to_hz(48.0), 0.8, sr), sr);
        let note = longest_note(&frames).unwrap();
        assert!(cents_from_target(60.0, note.midi).abs() < 5.0);
    }

    /// A sung note: starts 80 cents flat and slides up during the first
    /// 80 ms, like a real attack.
    fn sung_note(midi: f32, seconds: f32, sample_rate: u32) -> Vec<f32> {
        let n = (seconds * sample_rate as f32) as usize;
        let mut phase = 0.0;
        (0..n)
            .map(|i| {
                let t = i as f32 / sample_rate as f32;
                let slide = (1.0 - t / 0.08).max(0.0) * -0.8;
                let hz = midi_to_hz(midi + slide);
                phase += TAU * hz / sample_rate as f32;
                let fade = (t / 0.02).min(1.0) * ((seconds - t) / 0.03).clamp(0.0, 1.0);
                0.35 * fade * (phase.sin() + 0.4 * (2.0 * phase).sin())
            })
            .collect()
    }

    #[test]
    fn notes_are_split_by_pauses_and_attacks_ignored() {
        for sr in [44_100, 48_000] {
            let mut recording = vec![0.0; sr as usize / 5];
            for midi in [55.0, 59.0, 57.0] {
                recording.extend(sung_note(midi, 0.6, sr));
                recording.extend(vec![0.0; sr as usize / 4]);
            }
            let found = segments(&track(&recording, sr));
            assert_eq!(found.len(), 3, "{sr}: {found:?}");
            for (segment, expected) in found.iter().zip([55.0, 59.0, 57.0]) {
                assert!(
                    (segment.midi - expected).abs() * 100.0 < 5.0,
                    "{sr}: {} vs {expected}",
                    segment.midi
                );
            }
        }
    }

    #[test]
    fn notes_are_split_by_a_change_of_pitch_without_a_pause() {
        let sr = 48_000;
        let mut recording = sung_note(57.0, 0.6, sr);
        let mut phase = 0.0;
        // Straight on to a note three steps higher, no pause.
        recording.extend((0..(0.6 * sr as f32) as usize).map(|i| {
            let t = i as f32 / sr as f32;
            phase += TAU * midi_to_hz(60.0) / sr as f32;
            0.35 * ((0.6 - t) / 0.03).clamp(0.0, 1.0) * phase.sin()
        }));
        let found = segments(&track(&recording, sr));
        assert_eq!(found.len(), 2, "{found:?}");
        assert!((found[0].midi - 57.0).abs() < 0.05);
        assert!((found[1].midi - 60.0).abs() < 0.05);
    }

    #[test]
    fn short_blips_are_not_notes() {
        let sr = 48_000;
        let mut recording = vec![0.0; sr as usize / 4];
        recording.extend(sung_note(60.0, 0.08, sr));
        recording.extend(vec![0.0; sr as usize / 4]);
        assert!(segments(&track(&recording, sr)).is_empty());
    }

    #[test]
    fn tracker_works_in_small_pieces() {
        let sr = 44_100;
        let tone = voice(220.0, 0.5, sr);
        let whole = track(&tone, sr);
        let mut tracker = PitchTracker::new(sr);
        let mut pieces = Vec::new();
        for chunk in tone.chunks(333) {
            pieces.extend(tracker.push(chunk));
        }
        assert_eq!(whole, pieces);
    }
}
