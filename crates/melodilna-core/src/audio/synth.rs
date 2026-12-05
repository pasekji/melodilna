//! The built-in synthesizer: a plucked string (Karplus–Strong), a simple
//! piano made of decaying harmonics, and the metronome click.
//!
//! Every voice owns its buffers from the start. Starting a note only writes
//! into memory that already exists, so voices can be started from the audio
//! thread.

use crate::music::note::midi_to_hz;
use std::f32::consts::TAU;

/// The instrument used for accompaniment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Instrument {
    #[default]
    Guitar,
    Piano,
}

impl Instrument {
    /// The word shown in the interface ("kytara" or "guitar"). Settings
    /// store the Czech word; `parse` reads both.
    pub fn word(self) -> &'static str {
        match self {
            Instrument::Guitar => crate::tr!("kytara", "guitar"),
            Instrument::Piano => "piano",
        }
    }

    /// Parses "kytara" or "piano" (also "guitar").
    pub fn parse(text: &str) -> Option<Instrument> {
        match text.trim().to_lowercase().as_str() {
            "kytara" | "guitar" => Some(Instrument::Guitar),
            "piano" | "klavir" | "klavír" => Some(Instrument::Piano),
            _ => None,
        }
    }

    /// The other instrument.
    pub fn toggled(self) -> Instrument {
        match self {
            Instrument::Guitar => Instrument::Piano,
            Instrument::Piano => Instrument::Guitar,
        }
    }
}

/// Lowest frequency a string voice can play; sets the delay line size.
const LOWEST_HZ: f32 = 30.0;
/// Number of harmonics in a piano voice.
const HARMONICS: usize = 6;

/// What a voice is currently playing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VoiceKind {
    Idle,
    String,
    Piano,
    Click,
}

/// One preallocated voice.
#[derive(Debug, Clone)]
pub struct Voice {
    kind: VoiceKind,
    /// Global sample time when the note started (for voice stealing).
    started_at: u64,
    /// Samples left until the voice falls silent and is freed.
    remaining: u64,
    /// Samples left until the note is released (key lifted).
    hold: u64,
    released: bool,
    velocity: f32,

    // Plucked string state.
    delay: Vec<f32>,
    delay_len: usize,
    delay_pos: usize,
    loop_gain: f32,
    release_gain: f32,
    allpass_coef: f32,
    allpass_x1: f32,
    allpass_y1: f32,
    lowpass_prev: f32,
    noise_seed: u32,

    // Piano and click state.
    phases: [f32; HARMONICS],
    increments: [f32; HARMONICS],
    amplitudes: [f32; HARMONICS],
    decays: [f32; HARMONICS],
    attack_step: f32,
    envelope: f32,
    release_decay: f32,
    release_level: f32,
}

impl Voice {
    /// Creates an idle voice whose delay line can hold the lowest note at `sample_rate`.
    pub fn new(sample_rate: u32, seed: u32) -> Self {
        let capacity = (sample_rate as f32 / LOWEST_HZ).ceil() as usize + 4;
        Voice {
            kind: VoiceKind::Idle,
            started_at: 0,
            remaining: 0,
            hold: 0,
            released: false,
            velocity: 0.0,
            delay: vec![0.0; capacity],
            delay_len: 1,
            delay_pos: 0,
            loop_gain: 0.0,
            release_gain: 0.0,
            allpass_coef: 0.0,
            allpass_x1: 0.0,
            allpass_y1: 0.0,
            lowpass_prev: 0.0,
            noise_seed: seed.max(1),
            phases: [0.0; HARMONICS],
            increments: [0.0; HARMONICS],
            amplitudes: [0.0; HARMONICS],
            decays: [1.0; HARMONICS],
            attack_step: 1.0,
            envelope: 0.0,
            release_decay: 1.0,
            release_level: 1.0,
        }
    }

    pub fn is_idle(&self) -> bool {
        self.kind == VoiceKind::Idle
    }

    pub fn started_at(&self) -> u64 {
        self.started_at
    }

    /// Is this an instrument voice (not a click)?
    pub fn is_instrument(&self) -> bool {
        matches!(self.kind, VoiceKind::String | VoiceKind::Piano)
    }

    /// A tiny deterministic noise generator (xorshift), so renders repeat exactly.
    fn next_noise(&mut self) -> f32 {
        let mut x = self.noise_seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.noise_seed = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// Starts a plucked string note.
    pub fn start_string(&mut self, midi: u8, velocity: f32, hold: u64, now: u64, sample_rate: u32) {
        let sr = sample_rate as f32;
        let freq = midi_to_hz(midi as f32).max(LOWEST_HZ);
        // Loop delay = delay line (N) + averaging filter (0.5) + all-pass (d).
        let period = sr / freq;
        let n = ((period - 0.6).floor() as usize).clamp(2, self.delay.len());
        let d = (period - 0.5 - n as f32).clamp(0.05, 1.5);
        self.delay_len = n;
        self.delay_pos = 0;
        self.allpass_coef = (1.0 - d) / (1.0 + d);
        self.allpass_x1 = 0.0;
        self.allpass_y1 = 0.0;
        self.lowpass_prev = 0.0;

        // Low strings ring longer than high ones.
        let ring_seconds = (3.0 * (110.0 / freq).powf(0.3)).clamp(1.0, 5.0);
        self.loop_gain = 10.0_f32.powf(-3.0 / (ring_seconds * freq));
        self.release_gain = 10.0_f32.powf(-3.0 / (0.12 * freq));

        // Excite the string with softened noise and remove its average.
        let mut smooth = 0.0;
        let mut sum = 0.0;
        for i in 0..n {
            let noise = self.next_noise();
            smooth += 0.5 * (noise - smooth);
            self.delay[i] = smooth;
            sum += smooth;
        }
        let mean = sum / n as f32;
        let mut peak = 0.0_f32;
        for value in &mut self.delay[..n] {
            *value -= mean;
            peak = peak.max(value.abs());
        }
        let scale = if peak > 0.0 { velocity / peak } else { 0.0 };
        for value in &mut self.delay[..n] {
            *value *= scale;
        }

        self.kind = VoiceKind::String;
        self.velocity = velocity;
        self.started_at = now;
        self.hold = hold;
        self.released = false;
        self.remaining = (ring_seconds * 1.5 * sr) as u64;
    }

    /// Starts a piano note.
    pub fn start_piano(&mut self, midi: u8, velocity: f32, hold: u64, now: u64, sample_rate: u32) {
        let sr = sample_rate as f32;
        let freq = midi_to_hz(midi as f32);
        let ring_seconds = (3.0 * (261.6 / freq).powf(0.4)).clamp(0.8, 6.0);
        let mut total = 0.0;
        for k in 0..HARMONICS {
            let number = (k + 1) as f32;
            // Real piano strings are slightly stiff, so harmonics run a bit sharp.
            let harmonic_freq = number * freq * (1.0 + 0.0004 * number * number).sqrt();
            let audible = harmonic_freq < 0.45 * sr;
            self.phases[k] = 0.0;
            self.increments[k] = TAU * harmonic_freq / sr;
            self.amplitudes[k] = if audible { 1.0 / number.powf(1.3) } else { 0.0 };
            let harmonic_ring = ring_seconds / number.powf(0.7);
            self.decays[k] = 10.0_f32.powf(-3.0 / (harmonic_ring * sr));
            total += self.amplitudes[k];
        }
        for amp in &mut self.amplitudes {
            *amp *= velocity / total;
        }
        self.attack_step = 1.0 / (0.004 * sr);
        self.envelope = 0.0;
        self.release_decay = 10.0_f32.powf(-3.0 / (0.25 * sr));
        self.release_level = 1.0;
        self.kind = VoiceKind::Piano;
        self.velocity = velocity;
        self.started_at = now;
        self.hold = hold;
        self.released = false;
        self.remaining = (ring_seconds * 1.2 * sr) as u64;
    }

    /// Starts a metronome click. Accented clicks (first beat of a bar) are higher.
    /// The first sample of a click is already at full level, so its position
    /// in a render is exact.
    pub fn start_click(&mut self, accent: bool, now: u64, sample_rate: u32) {
        let sr = sample_rate as f32;
        let freq = if accent { 1600.0 } else { 1100.0 };
        self.phases = [0.0; HARMONICS];
        self.increments = [0.0; HARMONICS];
        self.amplitudes = [0.0; HARMONICS];
        self.increments[0] = TAU * freq / sr;
        // Loud enough to cut through a strummed chord after the master gain.
        self.amplitudes[0] = if accent { 1.6 } else { 1.1 };
        self.envelope = 1.0;
        self.decays = [1.0; HARMONICS];
        self.decays[0] = 10.0_f32.powf(-3.0 / (0.03 * sr));
        self.kind = VoiceKind::Click;
        self.started_at = now;
        self.hold = u64::MAX;
        self.released = false;
        self.remaining = (0.045 * sr) as u64;
    }

    /// Lets go of the note: it fades out quickly.
    pub fn release(&mut self) {
        self.released = true;
        self.hold = 0;
    }

    /// Adds this voice's output to `out`.
    pub fn render_add(&mut self, out: &mut [f32]) {
        match self.kind {
            VoiceKind::Idle => {}
            VoiceKind::String => self.render_string(out),
            VoiceKind::Piano => self.render_piano(out),
            VoiceKind::Click => self.render_click(out),
        }
    }

    /// Counts down hold and lifetime; returns how many samples to render.
    fn advance(&mut self, len: usize) -> usize {
        let n = (len as u64).min(self.remaining) as usize;
        self.remaining -= n as u64;
        n
    }

    fn render_string(&mut self, out: &mut [f32]) {
        let n = self.advance(out.len());
        for sample in out.iter_mut().take(n) {
            if !self.released {
                if self.hold == 0 {
                    self.released = true;
                } else {
                    self.hold -= 1;
                }
            }
            let gain = if self.released {
                self.release_gain
            } else {
                self.loop_gain
            };
            let current = self.delay[self.delay_pos];
            let averaged = 0.5 * (current + self.lowpass_prev);
            self.lowpass_prev = current;
            let c = self.allpass_coef;
            let tuned = c * averaged + self.allpass_x1 - c * self.allpass_y1;
            self.allpass_x1 = averaged;
            self.allpass_y1 = tuned;
            self.delay[self.delay_pos] = tuned * gain;
            self.delay_pos += 1;
            if self.delay_pos >= self.delay_len {
                self.delay_pos = 0;
            }
            *sample += current;
        }
        if self.remaining == 0 {
            self.kind = VoiceKind::Idle;
        }
    }

    fn render_piano(&mut self, out: &mut [f32]) {
        let n = self.advance(out.len());
        for sample in out.iter_mut().take(n) {
            if !self.released {
                if self.hold == 0 {
                    self.released = true;
                } else {
                    self.hold -= 1;
                }
            }
            if self.envelope < 1.0 {
                self.envelope = (self.envelope + self.attack_step).min(1.0);
            }
            if self.released {
                self.release_level *= self.release_decay;
                if self.release_level < 0.001 {
                    self.remaining = 0;
                }
            }
            let mut value = 0.0;
            for k in 0..HARMONICS {
                value += self.amplitudes[k] * self.phases[k].sin();
                self.phases[k] += self.increments[k];
                if self.phases[k] > TAU {
                    self.phases[k] -= TAU;
                }
                self.amplitudes[k] *= self.decays[k];
            }
            *sample += value * self.envelope * self.release_level;
        }
        if self.remaining == 0 {
            self.kind = VoiceKind::Idle;
        }
    }

    fn render_click(&mut self, out: &mut [f32]) {
        let n = self.advance(out.len());
        for sample in out.iter_mut().take(n) {
            *sample += self.amplitudes[0] * self.envelope * self.phases[0].cos();
            self.phases[0] += self.increments[0];
            self.envelope *= self.decays[0];
        }
        if self.remaining == 0 {
            self.kind = VoiceKind::Idle;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::analysis::estimate_frequency;

    fn render_voice(voice: &mut Voice, len: usize) -> Vec<f32> {
        let mut out = vec![0.0; len];
        voice.render_add(&mut out);
        out
    }

    #[test]
    fn string_pitch_is_accurate() {
        for sr in [44_100, 48_000, 96_000] {
            for midi in [40_u8, 45, 57, 64, 69, 76] {
                let mut voice = Voice::new(sr, 7);
                voice.start_string(midi, 0.8, u64::MAX, 0, sr);
                let out = render_voice(&mut voice, sr as usize);
                let start = (0.1 * sr as f32) as usize;
                let freq = estimate_frequency(&out[start..start + sr as usize / 4], sr);
                let expected = midi_to_hz(midi as f32);
                let cents = 1200.0 * (freq / expected).log2();
                assert!(
                    cents.abs() < 5.0,
                    "sr {sr} midi {midi}: {freq} vs {expected}"
                );
            }
        }
    }

    #[test]
    fn piano_pitch_is_accurate() {
        let sr = 48_000;
        for midi in [48_u8, 57, 60, 69] {
            let mut voice = Voice::new(sr, 1);
            voice.start_piano(midi, 0.8, u64::MAX, 0, sr);
            let out = render_voice(&mut voice, sr as usize / 2);
            let freq = estimate_frequency(&out[2000..14_000], sr);
            let expected = midi_to_hz(midi as f32);
            let cents = 1200.0 * (freq / expected).log2();
            assert!(cents.abs() < 5.0, "midi {midi}: {freq} vs {expected}");
        }
    }

    #[test]
    fn voices_fall_silent_and_free_themselves() {
        let sr = 48_000;
        let mut voice = Voice::new(sr, 3);
        voice.start_string(52, 0.8, sr as u64 / 10, 0, sr);
        let out = render_voice(&mut voice, 10 * sr as usize);
        assert!(voice.is_idle());
        let tail = &out[sr as usize..2 * sr as usize];
        assert!(
            tail.iter().all(|s| s.abs() < 0.001),
            "released note keeps ringing"
        );

        let mut click = Voice::new(sr, 3);
        click.start_click(true, 0, sr);
        let out = render_voice(&mut click, sr as usize / 10);
        assert!(out[0] > 1.0);
        assert!(click.is_idle());
    }

    #[test]
    fn instrument_words() {
        assert_eq!(Instrument::parse("kytara"), Some(Instrument::Guitar));
        assert_eq!(Instrument::parse("Piano"), Some(Instrument::Piano));
        assert_eq!(Instrument::Guitar.toggled().word(), "piano");
    }
}
