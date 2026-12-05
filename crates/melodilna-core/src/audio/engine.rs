//! The one sound engine behind every feature.
//!
//! [`Engine`] plays [`Pattern`]s (lists of timed events) with preallocated
//! voices and renders into mono `f32` buffers. The same code renders WAV files
//! offline and feeds the audio device in real time. It also runs the voice
//! pedal: microphone samples come in as a [`LiveInput`] and go out through
//! the [`Pedal`] effects, mixed with everything else.
//!
//! In real time the engine lives on the audio thread as [`RtEngine`]. The rest
//! of the program talks to it through an [`EngineController`]: commands go in
//! through an `rtrb` ring buffer, and big objects the engine no longer needs
//! (old patterns, an old SoundFont) come back through a second ring buffer so
//! they are freed outside the audio thread. The audio thread never allocates,
//! frees memory, locks or blocks.

use super::effects::{Pedal, PedalSettings};
use super::live::LiveInput;
use super::soundfont::SoundFontSynth;
use super::synth::{Instrument, Voice};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

/// Number of preallocated voices.
pub const MAX_VOICES: usize = 48;
/// Overall output level; keeps a full strummed chord below clipping.
const MASTER_GAIN: f32 = 0.3;
/// SoundFonts play quieter than the built-in voices; this evens it out.
const SOUNDFONT_GAIN: f32 = 2.5;
/// Capacity of the internal lists that must never grow on the audio thread.
const GARBAGE_CAPACITY: usize = 16;
const NOTE_OFF_CAPACITY: usize = 512;
/// Marker value meaning "no marker yet".
pub const NO_MARKER: u32 = u32::MAX;

/// What happens at one moment of a pattern.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EventKind {
    /// Play a note of the accompaniment instrument for `duration` samples.
    Note {
        midi: u8,
        velocity: f32,
        duration: u64,
    },
    /// A metronome click; the first beat of a bar is accented.
    Click { accent: bool },
    /// A position marker for the interface (for example "third chord").
    Marker(u32),
}

/// An event at an exact sample position within its pattern.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Event {
    pub at: u64,
    pub kind: EventKind,
}

/// A list of events with a length, played once or in a loop.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pattern {
    /// Events sorted by `at`.
    pub events: Vec<Event>,
    /// Length in samples.
    pub length: u64,
    pub looping: bool,
}

impl Pattern {
    /// Sorts events by time; call after building a pattern by hand.
    pub fn sort(&mut self) {
        self.events.sort_by_key(|e| e.at);
    }

    /// Sample positions of all clicks.
    pub fn click_positions(&self) -> Vec<u64> {
        self.events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Click { .. }))
            .map(|e| e.at)
            .collect()
    }
}

/// Commands sent to the engine.
pub enum Command {
    /// Replace the main pattern (loop, song form, demo) and start it.
    Play(Box<Pattern>),
    /// Play a short one-shot pattern on top of the main one (chord preview).
    Preview(Box<Pattern>),
    /// Stop everything and let ringing notes fade out.
    Stop,
    SetInstrument(Instrument),
    /// Use a SoundFont, or go back to the built-in synthesizer with `None`.
    SetSoundFont(Option<Box<SoundFontSynth>>),
    /// New settings of the voice pedal (stepping on it, effects, levels).
    SetPedal(PedalSettings),
    /// Connect the microphone to the pedal, or disconnect it with `None`.
    SetInput(Option<Box<LiveInput>>),
    /// Play prepared samples once on top of everything (effect demos).
    Clip(Box<Clip>),
}

/// Objects the engine hands back to be freed outside the audio thread.
pub enum Garbage {
    Pattern(Box<Pattern>),
    SoundFont(Box<SoundFontSynth>),
    Input(Box<LiveInput>),
    Clip(Box<Clip>),
}

/// Prepared samples played once, at the engine's sample rate.
pub struct Clip {
    samples: Vec<f32>,
    position: usize,
}

impl Clip {
    pub fn new(samples: Vec<f32>) -> Clip {
        Clip {
            samples,
            position: 0,
        }
    }

    fn is_done(&self) -> bool {
        self.position >= self.samples.len()
    }
}

/// State the interface can read while the engine plays.
#[derive(Debug)]
pub struct EngineStatus {
    playing: AtomicBool,
    marker: AtomicU32,
    position: AtomicU64,
    loops: AtomicU32,
    pedal_tripped: AtomicBool,
}

impl Default for EngineStatus {
    fn default() -> Self {
        EngineStatus {
            playing: AtomicBool::new(false),
            marker: AtomicU32::new(NO_MARKER),
            position: AtomicU64::new(0),
            loops: AtomicU32::new(0),
            pedal_tripped: AtomicBool::new(false),
        }
    }
}

impl EngineStatus {
    /// Is the main pattern playing?
    pub fn is_playing(&self) -> bool {
        self.playing.load(Ordering::Relaxed)
    }

    /// Last marker passed in the main pattern, if any.
    pub fn marker(&self) -> Option<u32> {
        match self.marker.load(Ordering::Relaxed) {
            NO_MARKER => None,
            m => Some(m),
        }
    }

    /// Position in samples within the main pattern.
    pub fn position(&self) -> u64 {
        self.position.load(Ordering::Relaxed)
    }

    /// How many times the main pattern has wrapped around.
    pub fn loops(&self) -> u32 {
        self.loops.load(Ordering::Relaxed)
    }

    /// Did the pedal switch itself off because of feedback since the last
    /// call? Reading clears it.
    pub fn take_pedal_tripped(&self) -> bool {
        self.pedal_tripped.swap(false, Ordering::Relaxed)
    }
}

/// Plays one pattern: keeps the position and the next event.
#[derive(Default)]
struct Player {
    pattern: Option<Box<Pattern>>,
    position: u64,
    next_event: usize,
    loops: u32,
}

impl Player {
    fn start(&mut self, pattern: Box<Pattern>) -> Option<Box<Pattern>> {
        self.position = 0;
        self.next_event = 0;
        self.loops = 0;
        self.pattern.replace(pattern)
    }

    fn stop(&mut self) -> Option<Box<Pattern>> {
        self.pattern.take()
    }

    /// Samples until the next event or the end of the pattern.
    fn samples_to_boundary(&self) -> u64 {
        match &self.pattern {
            None => u64::MAX,
            Some(p) => {
                let end = p
                    .events
                    .get(self.next_event)
                    .map_or(p.length, |e| e.at.min(p.length));
                end.saturating_sub(self.position)
            }
        }
    }
}

/// The sound engine: voices, an optional SoundFont and two pattern players.
pub struct Engine {
    sample_rate: u32,
    voices: Vec<Voice>,
    main: Player,
    preview: Player,
    /// Global sample clock.
    now: u64,
    instrument: Instrument,
    soundfont: Option<Box<SoundFontSynth>>,
    /// Pending SoundFont note-offs: (time, midi note). Never grows past its capacity.
    note_offs: Vec<(u64, u8)>,
    /// Objects waiting to be handed back. Never grows past its capacity.
    garbage: Vec<Garbage>,
    status: Arc<EngineStatus>,
    pedal: Pedal,
    input: Option<Box<LiveInput>>,
    clip: Option<Box<Clip>>,
}

impl Engine {
    /// Creates an engine for the given sample rate. All memory is allocated here.
    pub fn new(sample_rate: u32) -> Self {
        let voices = (0..MAX_VOICES)
            .map(|i| Voice::new(sample_rate, 0x9E37_79B9 ^ (i as u32 * 7919 + 1)))
            .collect();
        Engine {
            sample_rate,
            voices,
            main: Player::default(),
            preview: Player::default(),
            now: 0,
            instrument: Instrument::Guitar,
            soundfont: None,
            note_offs: Vec::with_capacity(NOTE_OFF_CAPACITY),
            garbage: Vec::with_capacity(GARBAGE_CAPACITY),
            status: Arc::new(EngineStatus::default()),
            pedal: Pedal::new(sample_rate),
            input: None,
            clip: None,
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn status(&self) -> Arc<EngineStatus> {
        self.status.clone()
    }

    pub fn instrument(&self) -> Instrument {
        self.instrument
    }

    /// Is anything still sounding or scheduled?
    pub fn is_silent(&self) -> bool {
        self.main.pattern.is_none()
            && self.preview.pattern.is_none()
            && self.voices.iter().all(|v| v.is_idle())
            && self.clip.is_none()
            && self.input.is_none()
            && self.pedal.is_quiet()
    }

    /// The pedal settings as the engine has them now.
    pub fn pedal_settings(&self) -> PedalSettings {
        self.pedal.settings()
    }

    fn throw_away(&mut self, item: Garbage) {
        if self.garbage.len() < self.garbage.capacity() {
            self.garbage.push(item);
        } else {
            // The return channel is full; leaking is better than freeing
            // memory on the audio thread. This should never happen.
            std::mem::forget(item);
        }
    }

    /// Handles one command.
    pub fn handle(&mut self, command: Command) {
        match command {
            Command::Play(pattern) => {
                self.release_all();
                self.status.marker.store(NO_MARKER, Ordering::Relaxed);
                if let Some(old) = self.main.start(pattern) {
                    self.throw_away(Garbage::Pattern(old));
                }
                self.status.playing.store(true, Ordering::Relaxed);
            }
            Command::Preview(pattern) => {
                if let Some(old) = self.preview.start(pattern) {
                    self.throw_away(Garbage::Pattern(old));
                }
            }
            Command::Stop => {
                if let Some(old) = self.main.stop() {
                    self.throw_away(Garbage::Pattern(old));
                }
                if let Some(old) = self.preview.stop() {
                    self.throw_away(Garbage::Pattern(old));
                }
                self.release_all();
                self.status.playing.store(false, Ordering::Relaxed);
            }
            Command::SetInstrument(instrument) => {
                self.instrument = instrument;
                if let Some(sf) = &mut self.soundfont {
                    sf.set_instrument(instrument);
                }
            }
            Command::SetSoundFont(new) => {
                let new = new.map(|mut sf| {
                    sf.set_instrument(self.instrument);
                    sf
                });
                if let Some(mut old) = std::mem::replace(&mut self.soundfont, new) {
                    old.all_notes_off();
                    self.throw_away(Garbage::SoundFont(old));
                }
            }
            Command::SetPedal(settings) => self.pedal.set(settings),
            Command::SetInput(input) => {
                if let Some(old) = std::mem::replace(&mut self.input, input) {
                    self.throw_away(Garbage::Input(old));
                }
            }
            Command::Clip(clip) => {
                if let Some(old) = self.clip.replace(clip) {
                    self.throw_away(Garbage::Clip(old));
                }
            }
        }
    }

    /// Takes one object that must be freed outside the audio thread.
    pub fn take_garbage(&mut self) -> Option<Garbage> {
        self.garbage.pop()
    }

    fn release_all(&mut self) {
        for voice in &mut self.voices {
            if voice.is_instrument() {
                voice.release();
            }
        }
        if let Some(sf) = &mut self.soundfont {
            sf.all_notes_off();
        }
        self.note_offs.clear();
    }

    /// Index of a free voice, or of the oldest one when all are busy.
    fn voice_for_new_note(&self) -> usize {
        if let Some(i) = self.voices.iter().position(|v| v.is_idle()) {
            return i;
        }
        self.voices
            .iter()
            .enumerate()
            .min_by_key(|(_, v)| v.started_at())
            .map_or(0, |(i, _)| i)
    }

    fn fire(&mut self, kind: EventKind, from_main: bool) {
        match kind {
            EventKind::Note {
                midi,
                velocity,
                duration,
            } => {
                if let Some(sf) = &mut self.soundfont {
                    sf.note_on(midi, velocity);
                    if self.note_offs.len() < self.note_offs.capacity() {
                        self.note_offs.push((self.now + duration, midi));
                    }
                } else {
                    let i = self.voice_for_new_note();
                    let (now, sr) = (self.now, self.sample_rate);
                    match self.instrument {
                        Instrument::Guitar => {
                            self.voices[i].start_string(midi, velocity, duration, now, sr)
                        }
                        Instrument::Piano => {
                            self.voices[i].start_piano(midi, velocity, duration, now, sr)
                        }
                    }
                }
            }
            EventKind::Click { accent } => {
                let i = self.voice_for_new_note();
                let (now, sr) = (self.now, self.sample_rate);
                self.voices[i].start_click(accent, now, sr);
            }
            EventKind::Marker(index) => {
                if from_main {
                    self.status.marker.store(index, Ordering::Relaxed);
                }
            }
        }
    }

    /// Fires all events due now in one player and handles the pattern end.
    fn fire_due(&mut self, main: bool) {
        loop {
            let player = if main {
                &mut self.main
            } else {
                &mut self.preview
            };
            let Some(pattern) = &player.pattern else {
                return;
            };
            if player.position >= pattern.length {
                if pattern.looping && pattern.length > 0 {
                    player.position = 0;
                    player.next_event = 0;
                    player.loops += 1;
                    if main {
                        self.status.loops.store(player.loops, Ordering::Relaxed);
                    }
                    continue;
                }
                if let Some(done) = player.stop() {
                    self.throw_away(Garbage::Pattern(done));
                }
                if main {
                    self.status.playing.store(false, Ordering::Relaxed);
                }
                return;
            }
            let due = pattern
                .events
                .get(player.next_event)
                .filter(|e| e.at <= player.position)
                .map(|e| e.kind);
            match due {
                Some(kind) => {
                    player.next_event += 1;
                    self.fire(kind, main);
                }
                None => return,
            }
        }
    }

    fn process_note_offs(&mut self) {
        let Some(sf) = &mut self.soundfont else {
            return;
        };
        let now = self.now;
        // Swap-remove keeps this allocation free; order does not matter.
        let mut i = 0;
        while i < self.note_offs.len() {
            if self.note_offs[i].0 <= now {
                let (_, midi) = self.note_offs.swap_remove(i);
                sf.note_off(midi);
            } else {
                i += 1;
            }
        }
    }

    /// Renders the next `out.len()` samples (mono). Real-time safe.
    pub fn render(&mut self, out: &mut [f32]) {
        out.fill(0.0);
        let mut offset = 0;
        while offset < out.len() {
            self.fire_due(true);
            self.fire_due(false);
            self.process_note_offs();
            let left = (out.len() - offset) as u64;
            let n = left
                .min(self.main.samples_to_boundary())
                .min(self.preview.samples_to_boundary())
                .max(1) as usize;
            let segment = &mut out[offset..offset + n];
            for voice in &mut self.voices {
                voice.render_add(segment);
            }
            if let Some(sf) = &mut self.soundfont {
                sf.render_add(segment, SOUNDFONT_GAIN);
            }
            for player in [&mut self.main, &mut self.preview] {
                if player.pattern.is_some() {
                    player.position += n as u64;
                }
            }
            self.now += n as u64;
            offset += n;
        }
        for sample in out.iter_mut() {
            *sample *= MASTER_GAIN;
        }
        self.render_clip(out);
        self.render_pedal(out);
        for sample in out.iter_mut() {
            *sample = sample.clamp(-1.0, 1.0);
        }
        self.status
            .position
            .store(self.main.position, Ordering::Relaxed);
    }

    fn render_clip(&mut self, out: &mut [f32]) {
        let Some(clip) = &mut self.clip else {
            return;
        };
        for sample in out.iter_mut() {
            if let Some(value) = clip.samples.get(clip.position) {
                *sample += value;
                clip.position += 1;
            }
        }
        if clip.is_done()
            && let Some(done) = self.clip.take()
        {
            self.throw_away(Garbage::Clip(done));
        }
    }

    /// Adds the voice pedal: the microphone through the effects. Skipped
    /// when there is no microphone and the effect tails have died away.
    fn render_pedal(&mut self, out: &mut [f32]) {
        if self.input.is_none() && self.pedal.is_quiet() {
            return;
        }
        for sample in out.iter_mut() {
            let voice = match &mut self.input {
                Some(input) => input.next_sample(),
                None => 0.0,
            };
            *sample += self.pedal.process(voice);
        }
        if self.pedal.take_tripped() {
            self.status.pedal_tripped.store(true, Ordering::Relaxed);
        }
    }

    /// Renders `samples` samples into a new buffer (not for the audio thread).
    pub fn render_samples(&mut self, samples: usize) -> Vec<f32> {
        let mut out = vec![0.0; samples];
        for chunk in out.chunks_mut(1024) {
            self.render(chunk);
        }
        while self.take_garbage().is_some() {}
        out
    }
}

/// Renders a pattern offline: `loops` passes (1 for one-shot patterns) and
/// then `tail_seconds` of ringing out.
pub fn render_pattern(
    engine: &mut Engine,
    pattern: Pattern,
    loops: u32,
    tail_seconds: f32,
) -> Vec<f32> {
    let length = pattern.length as usize * loops.max(1) as usize;
    engine.handle(Command::Play(Box::new(pattern)));
    let mut out = engine.render_samples(length);
    engine.handle(Command::Stop);
    let tail = (tail_seconds * engine.sample_rate() as f32) as usize;
    out.extend(engine.render_samples(tail));
    out
}

/// The engine as it runs on the audio thread.
pub struct RtEngine {
    engine: Engine,
    commands: rtrb::Consumer<Command>,
    garbage: rtrb::Producer<Garbage>,
}

impl RtEngine {
    /// Applies pending commands and renders. Call this from the audio callback.
    pub fn render(&mut self, out: &mut [f32]) {
        while let Ok(command) = self.commands.pop() {
            self.engine.handle(command);
        }
        self.engine.render(out);
        while let Some(item) = self.engine.take_garbage() {
            if let Err(rtrb::PushError::Full(item)) = self.garbage.push(item) {
                // Should not happen: the controller drains the channel often.
                std::mem::forget(item);
            }
        }
    }
}

/// The program side of a real-time engine.
pub struct EngineController {
    commands: rtrb::Producer<Command>,
    garbage: rtrb::Consumer<Garbage>,
    status: Arc<EngineStatus>,
    sample_rate: u32,
}

impl EngineController {
    /// Sends a command. Returns `false` when the queue is full.
    pub fn send(&mut self, command: Command) -> bool {
        self.collect_garbage();
        self.commands.push(command).is_ok()
    }

    /// Frees objects the audio thread handed back.
    pub fn collect_garbage(&mut self) {
        while let Ok(item) = self.garbage.pop() {
            drop(item);
        }
    }

    pub fn status(&self) -> &EngineStatus {
        &self.status
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
}

/// Splits an engine into its audio-thread part and its controller.
pub fn realtime(engine: Engine) -> (RtEngine, EngineController) {
    let (command_tx, command_rx) = rtrb::RingBuffer::new(64);
    let (garbage_tx, garbage_rx) = rtrb::RingBuffer::new(64);
    let status = engine.status();
    let sample_rate = engine.sample_rate();
    (
        RtEngine {
            engine,
            commands: command_rx,
            garbage: garbage_tx,
        },
        EngineController {
            commands: command_tx,
            garbage: garbage_rx,
            status,
            sample_rate,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn microphone_goes_through_the_pedal_and_rings_out() {
        use crate::audio::analysis::rms;
        let rate = 48_000;
        let mut engine = Engine::new(rate);
        let (mut tx, rx) = rtrb::RingBuffer::new(rate as usize);
        engine.handle(Command::SetInput(Some(Box::new(LiveInput::new(
            rx, rate, rate,
        )))));
        let mut settings = PedalSettings {
            on: true,
            ..PedalSettings::default()
        };
        engine.handle(Command::SetPedal(settings));
        let mut out = Vec::new();
        for block in 0..100 {
            for i in 0..480 {
                let t = (block * 480 + i) as f32 / rate as f32;
                tx.push(0.3 * (std::f32::consts::TAU * 220.0 * t).sin())
                    .unwrap();
            }
            out.extend(engine.render_samples(480));
        }
        assert!(rms(&out[rate as usize / 2..]) > 0.02, "{}", rms(&out));
        // Stepping off: the microphone goes, the hall rings out, then silence.
        settings.on = false;
        engine.handle(Command::SetPedal(settings));
        engine.handle(Command::SetInput(None));
        assert!(matches!(engine.take_garbage(), Some(Garbage::Input(_))));
        let tail = engine.render_samples(rate as usize * 6);
        assert!(rms(&tail[..4800]) > 0.001);
        assert!(rms(&tail[tail.len() - 4800..]) < 1e-4);
        assert!(engine.is_silent());
    }

    #[test]
    fn clips_play_once_and_come_back() {
        let mut engine = Engine::new(8_000);
        engine.handle(Command::Clip(Box::new(Clip::new(vec![0.5; 100]))));
        let out = engine.render_samples(200);
        assert_eq!(out.iter().filter(|s| **s == 0.5).count(), 100);
        assert!(engine.is_silent());
    }

    fn click_pattern(positions: &[u64], length: u64, looping: bool) -> Pattern {
        Pattern {
            events: positions
                .iter()
                .map(|&at| Event {
                    at,
                    kind: EventKind::Click { accent: at == 0 },
                })
                .collect(),
            length,
            looping,
        }
    }

    #[test]
    fn clicks_land_on_exact_samples_across_block_boundaries() {
        let mut engine = Engine::new(48_000);
        let positions = [0, 1023, 1024, 30_001];
        let pattern = click_pattern(&positions, 48_000, false);
        let out = render_pattern(&mut engine, pattern, 1, 0.0);
        for &p in &positions[1..] {
            let p = p as usize;
            assert_ne!(out[p], 0.0, "click missing at {p}");
        }
        assert_ne!(out[0], 0.0);
        assert_eq!(out[30_000], 0.0);
    }

    #[test]
    fn looping_pattern_repeats() {
        let mut engine = Engine::new(44_100);
        let pattern = click_pattern(&[0], 10_000, true);
        let out = render_pattern(&mut engine, pattern, 3, 0.0);
        assert_eq!(out.len(), 30_000);
        for start in [0, 10_000, 20_000] {
            assert_ne!(out[start], 0.0);
            assert_eq!(out[start + 5_000], 0.0);
        }
    }

    #[test]
    fn realtime_pair_plays_and_returns_garbage() {
        let engine = Engine::new(48_000);
        let (mut rt, mut controller) = realtime(engine);
        let pattern = click_pattern(&[0], 4_800, true);
        assert!(controller.send(Command::Play(Box::new(pattern.clone()))));
        let mut buffer = vec![0.0; 512];
        rt.render(&mut buffer);
        assert!(controller.status().is_playing());
        assert_ne!(buffer[0], 0.0);
        // Replacing the pattern returns the old one through the garbage channel.
        assert!(controller.send(Command::Play(Box::new(pattern))));
        rt.render(&mut buffer);
        assert!(controller.garbage.slots() < 64);
        controller.collect_garbage();
        assert!(controller.send(Command::Stop));
        rt.render(&mut buffer);
        assert!(!controller.status().is_playing());
    }

    #[test]
    fn markers_are_reported() {
        let mut engine = Engine::new(48_000);
        let status = engine.status();
        let pattern = Pattern {
            events: vec![
                Event {
                    at: 0,
                    kind: EventKind::Marker(0),
                },
                Event {
                    at: 1000,
                    kind: EventKind::Marker(1),
                },
            ],
            length: 2000,
            looping: true,
        };
        engine.handle(Command::Play(Box::new(pattern)));
        let mut buffer = vec![0.0; 500];
        engine.render(&mut buffer);
        assert_eq!(status.marker(), Some(0));
        engine.render(&mut buffer);
        engine.render(&mut buffer);
        assert_eq!(status.marker(), Some(1));
        assert_eq!(status.position(), 1500);
    }

    #[test]
    fn one_shot_pattern_ends_by_itself() {
        let mut engine = Engine::new(48_000);
        engine.handle(Command::Play(Box::new(click_pattern(&[0], 100, false))));
        let _ = engine.render_samples(48_000);
        assert!(engine.is_silent());
        assert!(!engine.status().is_playing());
    }
}
