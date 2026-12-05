//! The microphone as it reaches the engine in real time.
//!
//! The input and the output are two streams with their own clocks, and
//! they may even run at different sample rates. [`LiveInput`] reads the
//! microphone samples from a ring buffer and hands them to the engine at
//! the output rate:
//!
//! - different rates are bridged by linear interpolation,
//! - a small cushion of samples stays in the ring so the output never waits;
//!   after a gap the cushion doubles (up to 0.1 s), so a busy machine
//!   settles on a safe latency by itself,
//! - when the ring fills up (the clocks drift apart), the oldest samples are
//!   dropped, so the delay never grows.
//!
//! Everything here is real-time safe: no allocation, no locks.

/// Microphone samples for the engine, at the output rate.
pub struct LiveInput {
    samples: rtrb::Consumer<f32>,
    /// Input samples per output sample.
    step: f64,
    /// Position between `previous` and `current`, from 0 to 1.
    phase: f64,
    previous: f32,
    current: f32,
    /// Samples kept in the ring as a safety margin.
    cushion: usize,
    largest_cushion: usize,
    /// Waiting for the cushion to fill before playing.
    waiting: bool,
}

impl LiveInput {
    pub fn new(samples: rtrb::Consumer<f32>, input_rate: u32, output_rate: u32) -> LiveInput {
        let input_rate = input_rate.max(1);
        LiveInput {
            samples,
            step: f64::from(input_rate) / f64::from(output_rate.max(1)),
            phase: 0.0,
            previous: 0.0,
            current: 0.0,
            cushion: 128,
            largest_cushion: (input_rate / 10) as usize,
            waiting: true,
        }
    }

    /// The safety margin in samples at the input rate.
    pub fn cushion_samples(&self) -> usize {
        self.cushion
    }

    /// The next microphone sample at the output rate.
    pub fn next_sample(&mut self) -> f32 {
        if self.waiting {
            if self.samples.slots() < self.cushion {
                return 0.0;
            }
            self.waiting = false;
        }
        // The clocks drifted and too much piled up: drop the oldest.
        let most = self.cushion * 2 + 256;
        let available = self.samples.slots();
        if available > most {
            for _ in 0..available - self.cushion {
                let _ = self.samples.pop();
            }
        }
        self.phase += self.step;
        while self.phase >= 1.0 {
            self.phase -= 1.0;
            self.previous = self.current;
            match self.samples.pop() {
                Ok(sample) => self.current = sample,
                Err(_) => {
                    // A gap: fade to silence, wait for a bigger cushion.
                    self.current = 0.0;
                    self.waiting = true;
                    self.cushion = (self.cushion * 2).min(self.largest_cushion.max(128));
                }
            }
        }
        self.previous + (self.current - self.previous) * self.phase as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the two streams like a sound card does: the input delivers a
    /// block, then the output asks for a block, over and over.
    fn stream(
        input_rate: u32,
        output_rate: u32,
        seconds: f32,
        signal: impl Fn(usize) -> f32,
    ) -> Vec<f32> {
        let (mut tx, rx) = rtrb::RingBuffer::new(input_rate as usize);
        let mut input = LiveInput::new(rx, input_rate, output_rate);
        let blocks = (seconds * 100.0) as usize;
        let (in_block, out_block) = (input_rate as usize / 100, output_rate as usize / 100);
        let mut out = Vec::new();
        for block in 0..blocks {
            for i in 0..in_block {
                tx.push(signal(block * in_block + i)).unwrap();
            }
            for _ in 0..out_block {
                out.push(input.next_sample());
            }
        }
        out
    }

    #[test]
    fn same_rate_passes_the_samples_through() {
        let out = stream(48_000, 48_000, 0.5, |i| i as f32);
        // After the cushion has filled, every next sample is one higher:
        // nothing lost, nothing repeated.
        let steady: Vec<f32> = out.into_iter().skip_while(|s| *s == 0.0).collect();
        assert!(steady.len() > 20_000);
        for pair in steady.windows(2) {
            assert!((pair[1] - pair[0] - 1.0).abs() < 1e-3, "{pair:?}");
        }
    }

    #[test]
    fn different_rates_keep_the_pitch() {
        let freq = 440.0;
        let out = stream(44_100, 48_000, 1.0, |i| {
            (std::f32::consts::TAU * freq * i as f32 / 44_100.0).sin()
        });
        let found = crate::audio::analysis::estimate_frequency(&out[4_800..], 48_000);
        assert!((found - freq).abs() < 2.0, "{found}");
    }

    #[test]
    fn a_gap_grows_the_cushion_and_a_pile_up_is_dropped() {
        let (mut tx, rx) = rtrb::RingBuffer::new(48_000);
        let mut input = LiveInput::new(rx, 48_000, 48_000);
        for _ in 0..200 {
            tx.push(0.5).unwrap();
        }
        for _ in 0..300 {
            input.next_sample();
        }
        assert!(input.cushion_samples() > 128);
        // A burst far bigger than the cushion: the delay must not grow.
        for _ in 0..20_000 {
            tx.push(0.25).unwrap();
        }
        for _ in 0..10 {
            input.next_sample();
        }
        assert!(tx.slots() > 48_000 - input.cushion_samples() * 3 - 512);
    }
}
