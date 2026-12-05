//! Effects on the voice: the pedal.
//!
//! The microphone goes through a chain like a row of pedals on the floor.
//! First come the effects that change the voice itself (radio, distortion,
//! ring modulator, tremolo, rotating speaker), then the ones that add copies
//! of it (double, echo, reverb). Every effect is one that The Beatles,
//! Nine Inch Nails or Marilyn Manson are documented to have used on a voice;
//! `docs/efekty.md` lists the sources.
//!
//! The dry voice normally comes straight from the sound card (its monitor
//! knob), with no delay. The pedal then adds only what the effects make.
//! When an effect changes the voice itself, the changed voice is played too,
//! and `dry` adds the plain voice (for headphones).
//!
//! Like the rest of the engine, [`Pedal`] allocates everything in
//! [`Pedal::new`] and never again, so it can run on the audio thread.

use crate::settings::{LocalPedal, PedalSlot};
use std::f32::consts::TAU;

/// The effects in the order the voice goes through them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Effect {
    /// A band-limited, overdriven voice, as through a CB radio.
    Radio,
    Distortion,
    RingMod,
    Tremolo,
    /// A rotating speaker (Leslie).
    Leslie,
    /// Artificial double tracking: a second, slightly wandering copy.
    Double,
    Echo,
    Reverb,
}

/// One choice of an effect, such as "sál" for the reverb.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Variant {
    slug: &'static str,
    word: [&'static str; 2],
}

impl Variant {
    /// The name stored in `mistni.toml` and used in commands.
    pub fn slug(&self) -> &'static str {
        self.slug
    }

    /// The word in the language of the interface.
    pub fn word(&self) -> &'static str {
        crate::tr!(self.word[0], self.word[1])
    }
}

const fn variant(slug: &'static str, czech: &'static str, english: &'static str) -> Variant {
    Variant {
        slug,
        word: [czech, english],
    }
}

const RADIO_VARIANTS: &[Variant] = &[
    variant("cista", "čistá", "clean"),
    variant("chrciva", "chrčivá", "crackly"),
];
const DISTORTION_VARIANTS: &[Variant] = &[
    variant("spina", "špína", "grit"),
    variant("naplno", "naplno", "full"),
];
const PITCH_VARIANTS: &[Variant] = &[
    variant("nizko", "nízko", "low"),
    variant("stredne", "středně", "medium"),
    variant("vysoko", "vysoko", "high"),
];
const SPEED_VARIANTS: &[Variant] = &[
    variant("pomalu", "pomalu", "slow"),
    variant("stredne", "středně", "medium"),
    variant("rychle", "rychle", "fast"),
];
const LESLIE_VARIANTS: &[Variant] = &[
    variant("pomalu", "pomalu", "slow"),
    variant("rychle", "rychle", "fast"),
];
const DOUBLE_VARIANTS: &[Variant] = &[
    variant("tesne", "těsné", "tight"),
    variant("siroke", "široké", "wide"),
];
const ECHO_VARIANTS: &[Variant] = &[
    variant("kratke", "krátké", "short"),
    variant("v-rytmu", "v rytmu", "on the beat"),
    variant("dlouhe", "dlouhé", "long"),
];
const REVERB_VARIANTS: &[Variant] = &[
    variant("pokoj", "pokoj", "room"),
    variant("komora", "komora", "chamber"),
    variant("sal", "sál", "hall"),
];

impl Effect {
    /// All effects in the order of the chain.
    pub const ALL: [Effect; 8] = [
        Effect::Radio,
        Effect::Distortion,
        Effect::RingMod,
        Effect::Tremolo,
        Effect::Leslie,
        Effect::Double,
        Effect::Echo,
        Effect::Reverb,
    ];

    /// Position in [`Effect::ALL`] and in [`PedalSettings::slots`].
    pub fn index(self) -> usize {
        self as usize
    }

    /// The name in `mistni.toml` and in commands (Czech, no diacritics).
    pub fn slug(self) -> &'static str {
        match self {
            Effect::Radio => "vysilacka",
            Effect::Distortion => "zkresleni",
            Effect::RingMod => "kruh",
            Effect::Tremolo => "tremolo",
            Effect::Leslie => "leslie",
            Effect::Double => "zdvojeni",
            Effect::Echo => "echo",
            Effect::Reverb => "dozvuk",
        }
    }

    /// The English name for commands.
    pub fn english_slug(self) -> &'static str {
        match self {
            Effect::Radio => "radio",
            Effect::Distortion => "distortion",
            Effect::RingMod => "ring",
            Effect::Tremolo => "tremolo",
            Effect::Leslie => "leslie",
            Effect::Double => "double",
            Effect::Echo => "echo",
            Effect::Reverb => "reverb",
        }
    }

    /// Reads a name in either language ("dozvuk", "reverb", "zdvojení").
    pub fn parse(text: &str) -> Option<Effect> {
        let wanted = crate::text::fold_diacritics(text.trim()).to_lowercase();
        Effect::ALL.into_iter().find(|e| {
            e.slug() == wanted
                || e.english_slug() == wanted
                || crate::text::fold_diacritics(e.word()).to_lowercase() == wanted
        })
    }

    /// The everyday word, big on the screen.
    pub fn word(self) -> &'static str {
        match self {
            Effect::Radio => crate::tr!("vysílačka", "radio"),
            Effect::Distortion => crate::tr!("zkreslení", "distortion"),
            Effect::RingMod => crate::tr!("kruhová modulace", "ring modulation"),
            Effect::Tremolo => crate::tr!("pulzování", "pulsing"),
            Effect::Leslie => crate::tr!("točící se repro", "rotating speaker"),
            Effect::Double => crate::tr!("zdvojení", "double"),
            Effect::Echo => crate::tr!("echo", "tape echo"),
            Effect::Reverb => crate::tr!("dozvuk", "reverb"),
        }
    }

    /// The technical name, small next to the word.
    pub fn label(self) -> &'static str {
        match self {
            Effect::Radio => crate::tr!("CB rádio", "CB radio"),
            Effect::Distortion => "distortion",
            Effect::RingMod => "ring modulator",
            Effect::Tremolo => "tremolo",
            Effect::Leslie => "Leslie",
            Effect::Double => "ADT",
            Effect::Echo => "delay",
            Effect::Reverb => "reverb",
        }
    }

    /// Who used it, in one short line (the sources are in `docs/efekty.md`).
    pub fn history(self) -> &'static str {
        match self {
            Effect::Radio => crate::tr!(
                "Marilyn Manson, 2000: přepojená CB vysílačka místo mikrofonu",
                "Marilyn Manson, 2000: a rewired CB radio as the microphone"
            ),
            Effect::Distortion => crate::tr!(
                "Nine Inch Nails: předzesilovač přebuzený do řady kompresorů",
                "Nine Inch Nails: a preamp overdriven into a chain of compressors"
            ),
            Effect::RingMod => crate::tr!(
                "Nine Inch Nails, 1994: kruhová modulace z Eventidu H3500 a Zoomu 9030",
                "Nine Inch Nails, 1994: ring modulation from an Eventide H3500 and a Zoom 9030"
            ),
            Effect::Tremolo => crate::tr!(
                "Marilyn Manson, 1996: Electro-Harmonix Pulse Modulator na hlase",
                "Marilyn Manson, 1996: an Electro-Harmonix Pulse Modulator on the voice"
            ),
            Effect::Leslie => crate::tr!(
                "Beatles, 1966: Lennonův hlas přes reproduktor varhan Leslie",
                "The Beatles, 1966: Lennon's voice through a Leslie organ speaker"
            ),
            Effect::Double => crate::tr!(
                "Beatles, 1966: ADT, které pro ně v Abbey Road vymyslel Ken Townsend",
                "The Beatles, 1966: ADT, made for them at Abbey Road by Ken Townsend"
            ),
            Effect::Echo => crate::tr!(
                "Beatles, 1964: pásková ozvěna STEED z Abbey Road",
                "The Beatles, 1964: the STEED tape echo at Abbey Road"
            ),
            Effect::Reverb => crate::tr!(
                "Beatles: ozvěnová komora Studia 2 v Abbey Road",
                "The Beatles: the Studio Two echo chamber at Abbey Road"
            ),
        }
    }

    /// Does the effect change the voice itself (rather than add copies)?
    pub fn shapes_voice(self) -> bool {
        matches!(
            self,
            Effect::Radio | Effect::Distortion | Effect::RingMod | Effect::Tremolo | Effect::Leslie
        )
    }

    /// The choices of this effect.
    pub fn variants(self) -> &'static [Variant] {
        match self {
            Effect::Radio => RADIO_VARIANTS,
            Effect::Distortion => DISTORTION_VARIANTS,
            Effect::RingMod => PITCH_VARIANTS,
            Effect::Tremolo => SPEED_VARIANTS,
            Effect::Leslie => LESLIE_VARIANTS,
            Effect::Double => DOUBLE_VARIANTS,
            Effect::Echo => ECHO_VARIANTS,
            Effect::Reverb => REVERB_VARIANTS,
        }
    }

    /// Finds a variant by its name in either language.
    pub fn parse_variant(self, text: &str) -> Option<u8> {
        let wanted = crate::text::fold_diacritics(text.trim()).to_lowercase();
        self.variants()
            .iter()
            .position(|v| {
                v.slug == wanted
                    || v.word.iter().any(|w| {
                        crate::text::fold_diacritics(w)
                            .to_lowercase()
                            .replace(' ', "-")
                            == wanted.replace(' ', "-")
                    })
            })
            .map(|i| i as u8)
    }
}

/// The highest amount of an effect and of the whole pedal.
pub const MAX_AMOUNT: u8 = 10;

/// One effect on the pedal: on or off, which variant and how much.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    pub on: bool,
    pub variant: u8,
    /// 0 to [`MAX_AMOUNT`].
    pub amount: u8,
}

/// Everything the pedal needs to know. Small and `Copy`, so it can be sent
/// to the audio thread as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PedalSettings {
    /// Is the pedal stepped on?
    pub on: bool,
    /// One slot per effect, in the order of [`Effect::ALL`].
    pub slots: [Slot; 8],
    /// Level of everything the pedal plays, 0 to [`MAX_AMOUNT`].
    pub level: u8,
    /// Also play the plain voice (headphones, or the sound card's monitor
    /// turned fully to playback).
    pub dry: bool,
    /// Tempo for the echo on the beat.
    pub bpm: u32,
}

impl Default for PedalSettings {
    fn default() -> Self {
        PedalSettings::from_local(&LocalPedal::default())
    }
}

impl PedalSettings {
    pub fn slot(&self, effect: Effect) -> Slot {
        self.slots[effect.index()]
    }

    pub fn slot_mut(&mut self, effect: Effect) -> &mut Slot {
        &mut self.slots[effect.index()]
    }

    /// The effects that are on, in chain order.
    pub fn active(&self) -> Vec<Effect> {
        Effect::ALL
            .into_iter()
            .filter(|e| self.slot(*e).on)
            .collect()
    }

    /// The variant of an effect as chosen.
    pub fn variant(&self, effect: Effect) -> &'static Variant {
        let variants = effect.variants();
        &variants[usize::from(self.slot(effect).variant).min(variants.len() - 1)]
    }

    /// "dozvuk sál · echo krátké", or a word for no effect.
    pub fn describe(&self) -> String {
        let active = self.active();
        if active.is_empty() {
            return crate::tr!("žádný efekt", "no effect").to_string();
        }
        active
            .iter()
            .map(|e| format!("{} {}", e.word(), self.variant(*e).word()))
            .collect::<Vec<_>>()
            .join(" · ")
    }

    /// Turns on exactly the listed effects, each as `name` or
    /// `name=variant` ("dozvuk=sal,echo"). Returns the name that was not
    /// understood.
    pub fn choose(&mut self, list: &str) -> Result<(), String> {
        let mut chosen = Vec::new();
        for item in list.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let (name, variant) = match item.split_once('=') {
                Some((name, variant)) => (name, Some(variant)),
                None => (item, None),
            };
            let effect = Effect::parse(name).ok_or_else(|| name.to_string())?;
            let variant = match variant {
                Some(text) => Some(effect.parse_variant(text).ok_or_else(|| text.to_string())?),
                None => None,
            };
            chosen.push((effect, variant));
        }
        for slot in &mut self.slots {
            slot.on = false;
        }
        for (effect, variant) in chosen {
            let slot = self.slot_mut(effect);
            slot.on = true;
            if let Some(variant) = variant {
                slot.variant = variant;
            }
        }
        Ok(())
    }

    /// Reads the settings from `mistni.toml`. The pedal starts off.
    pub fn from_local(local: &LocalPedal) -> PedalSettings {
        let slot = |effect: Effect, stored: &PedalSlot| Slot {
            on: stored.zapnuto,
            variant: stored
                .druh
                .as_deref()
                .and_then(|text| effect.parse_variant(text))
                .unwrap_or(0),
            amount: stored.mnozstvi.unwrap_or(5).min(MAX_AMOUNT),
        };
        let stored = local.slots();
        let mut slots = [Slot {
            on: false,
            variant: 0,
            amount: 5,
        }; 8];
        for (i, effect) in Effect::ALL.into_iter().enumerate() {
            slots[i] = slot(effect, stored[i]);
        }
        PedalSettings {
            on: false,
            slots,
            level: local.hlasitost.min(MAX_AMOUNT),
            dry: local.suchy,
            bpm: 92,
        }
    }

    /// The settings as they are stored in `mistni.toml`.
    pub fn to_local(&self) -> LocalPedal {
        let slot = |effect: Effect| {
            let s = self.slot(effect);
            PedalSlot {
                zapnuto: s.on,
                druh: Some(self.variant(effect).slug().to_string()),
                mnozstvi: Some(s.amount),
            }
        };
        LocalPedal {
            hlasitost: self.level,
            suchy: self.dry,
            vysilacka: slot(Effect::Radio),
            zkresleni: slot(Effect::Distortion),
            kruh: slot(Effect::RingMod),
            tremolo: slot(Effect::Tremolo),
            leslie: slot(Effect::Leslie),
            zdvojeni: slot(Effect::Double),
            echo: slot(Effect::Echo),
            dozvuk: slot(Effect::Reverb),
        }
    }
}

// ----- building blocks ----------------------------------------------------

/// A second-order filter (the "biquad" from the RBJ audio EQ cookbook).
#[derive(Debug, Clone, Copy, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    /// Shared part of the cookbook formulas: (cos w0, alpha).
    fn prepare(rate: f32, freq: f32, q: f32) -> (f32, f32) {
        let freq = freq.clamp(10.0, rate * 0.45);
        let w0 = TAU * freq / rate;
        (w0.cos(), w0.sin() / (2.0 * q))
    }

    fn from_coefficients(b: [f32; 3], a: [f32; 3]) -> Biquad {
        Biquad {
            b0: b[0] / a[0],
            b1: b[1] / a[0],
            b2: b[2] / a[0],
            a1: a[1] / a[0],
            a2: a[2] / a[0],
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn lowpass(rate: f32, freq: f32, q: f32) -> Biquad {
        let (cos, alpha) = Biquad::prepare(rate, freq, q);
        Biquad::from_coefficients(
            [(1.0 - cos) / 2.0, 1.0 - cos, (1.0 - cos) / 2.0],
            [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
        )
    }

    fn highpass(rate: f32, freq: f32, q: f32) -> Biquad {
        let (cos, alpha) = Biquad::prepare(rate, freq, q);
        Biquad::from_coefficients(
            [(1.0 + cos) / 2.0, -(1.0 + cos), (1.0 + cos) / 2.0],
            [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
        )
    }

    /// A band-pass filter with 0 dB at its centre.
    fn bandpass(rate: f32, freq: f32, q: f32) -> Biquad {
        let (cos, alpha) = Biquad::prepare(rate, freq, q);
        Biquad::from_coefficients([alpha, 0.0, -alpha], [1.0 + alpha, -2.0 * cos, 1.0 - alpha])
    }

    /// Keeps the filter memory, changes the curve.
    fn retune(&mut self, other: Biquad) {
        *self = Biquad {
            z1: self.z1,
            z2: self.z2,
            ..other
        };
    }

    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

/// A one-pole low-pass filter: cheap, gentle, for damping.
#[derive(Debug, Clone, Copy, Default)]
struct OnePole {
    k: f32,
    y: f32,
}

impl OnePole {
    fn new(rate: f32, freq: f32) -> OnePole {
        OnePole {
            k: 1.0 - (-TAU * freq / rate).exp(),
            y: 0.0,
        }
    }

    fn process(&mut self, x: f32) -> f32 {
        self.y += self.k * (x - self.y);
        self.y
    }
}

/// A delay line with a fixed length, read at fractional positions.
#[derive(Debug, Clone)]
struct DelayLine {
    buffer: Vec<f32>,
    write: usize,
}

impl DelayLine {
    fn new(samples: usize) -> DelayLine {
        DelayLine {
            buffer: vec![0.0; samples.max(4)],
            write: 0,
        }
    }

    fn push(&mut self, x: f32) {
        self.buffer[self.write] = x;
        self.write = (self.write + 1) % self.buffer.len();
    }

    /// The sample pushed `delay` samples ago (1 is the newest), with linear
    /// interpolation between neighbours.
    fn read(&self, delay: f32) -> f32 {
        let len = self.buffer.len();
        let delay = delay.clamp(1.0, (len - 2) as f32);
        let mut position = self.write as f32 - delay;
        if position < 0.0 {
            position += len as f32;
        }
        let i = position as usize % len;
        let next = (i + 1) % len;
        let fraction = position - position.floor();
        self.buffer[i] + (self.buffer[next] - self.buffer[i]) * fraction
    }
}

/// Moves a gain smoothly towards its target, so switching clicks less.
#[derive(Debug, Clone, Copy)]
struct Ramp {
    value: f32,
    step: f32,
}

impl Ramp {
    fn new(rate: f32) -> Ramp {
        Ramp {
            value: 0.0,
            step: 1.0 / (0.02 * rate),
        }
    }

    fn next(&mut self, target: f32) -> f32 {
        if self.value < target {
            self.value = (self.value + self.step).min(target);
        } else if self.value > target {
            self.value = (self.value - self.step).max(target);
        }
        self.value
    }
}

/// A soft limit that keeps a level near `level`: like tanh, normalised so
/// that a typical voice comes out about as loud as it went in.
fn saturate(x: f32, drive: f32, typical: f32) -> f32 {
    (drive * x).tanh() * (typical / (drive * typical).tanh())
}

// ----- the effects --------------------------------------------------------

/// Comb filter of the reverb (Freeverb by Jezar at Dreampoint).
#[derive(Debug, Clone)]
struct Comb {
    buffer: Vec<f32>,
    position: usize,
    damped: f32,
}

impl Comb {
    fn process(&mut self, x: f32, feedback: f32, damp: f32) -> f32 {
        let out = self.buffer[self.position];
        self.damped = out * (1.0 - damp) + self.damped * damp;
        self.buffer[self.position] = x + self.damped * feedback;
        self.position = (self.position + 1) % self.buffer.len();
        out
    }
}

/// All-pass filter of the reverb.
#[derive(Debug, Clone)]
struct Allpass {
    buffer: Vec<f32>,
    position: usize,
}

impl Allpass {
    fn process(&mut self, x: f32) -> f32 {
        let stored = self.buffer[self.position];
        self.buffer[self.position] = x + stored * 0.5;
        self.position = (self.position + 1) % self.buffer.len();
        stored - x
    }
}

/// Comb and all-pass lengths of Freeverb, in samples at 44.1 kHz.
const COMB_TUNING: [usize; 8] = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
const ALLPASS_TUNING: [usize; 4] = [556, 441, 341, 225];

/// A room: eight combs in parallel, then four all-pass filters in a row.
#[derive(Debug, Clone)]
struct Reverb {
    combs: Vec<Comb>,
    allpasses: Vec<Allpass>,
    predelay: DelayLine,
    rate: f32,
    feedback: f32,
    damp: f32,
    predelay_samples: f32,
}

impl Reverb {
    fn new(rate: f32) -> Reverb {
        let scale = rate / 44_100.0;
        let length = |tuning: usize| ((tuning as f32 * scale) as usize).max(8);
        Reverb {
            combs: COMB_TUNING
                .iter()
                .map(|&t| Comb {
                    buffer: vec![0.0; length(t)],
                    position: 0,
                    damped: 0.0,
                })
                .collect(),
            allpasses: ALLPASS_TUNING
                .iter()
                .map(|&t| Allpass {
                    buffer: vec![0.0; length(t)],
                    position: 0,
                })
                .collect(),
            predelay: DelayLine::new((rate * 0.06) as usize),
            rate,
            feedback: 0.84,
            damp: 0.3,
            predelay_samples: 1.0,
        }
    }

    /// Room, chamber or hall: how long it rings and how dark it gets.
    fn set_variant(&mut self, variant: u8) {
        let (feedback, damp, predelay_ms) = match variant {
            0 => (0.74, 0.45, 4.0),
            1 => (0.84, 0.3, 12.0),
            _ => (0.91, 0.22, 25.0),
        };
        self.feedback = feedback;
        self.damp = damp;
        self.predelay_samples = (predelay_ms / 1000.0 * self.rate).max(1.0);
    }

    fn process(&mut self, x: f32) -> f32 {
        self.predelay.push(x);
        let input = self.predelay.read(self.predelay_samples) * 0.015;
        let mut sum = 0.0;
        for comb in &mut self.combs {
            sum += comb.process(input, self.feedback, self.damp);
        }
        for allpass in &mut self.allpasses {
            sum = allpass.process(sum);
        }
        sum * 3.0
    }
}

/// Tape echo: repeats that get darker and wobble a little, like tape.
#[derive(Debug, Clone)]
struct Echo {
    line: DelayLine,
    tone: OnePole,
    wow: f32,
}

impl Echo {
    fn process(&mut self, x: f32, delay: f32, feedback: f32, rate: f32) -> f32 {
        self.wow = (self.wow + 0.5 / rate) % 1.0;
        let wobble = 0.0004 * rate * (TAU * self.wow).sin();
        let out = self.line.read(delay + wobble);
        let repeat = self.tone.process(out) * feedback;
        self.line.push(x + repeat);
        out
    }
}

/// Artificial double tracking: a copy 8 to 12 ms late whose delay wanders,
/// as when Abbey Road varied the speed of the second tape machine.
#[derive(Debug, Clone)]
struct Double {
    line: DelayLine,
    slow: f32,
    slower: f32,
}

impl Double {
    fn process(&mut self, x: f32, base_ms: f32, depth_ms: f32, rate: f32) -> f32 {
        self.slow = (self.slow + 0.37 / rate) % 1.0;
        self.slower = (self.slower + 0.13 / rate) % 1.0;
        let wander = 0.7 * (TAU * self.slow).sin() + 0.3 * (TAU * self.slower).sin();
        self.line.push(x);
        self.line
            .read((base_ms + depth_ms * wander) / 1000.0 * rate)
    }
}

/// A rotating speaker: the horn comes closer and goes away, so the pitch
/// wobbles and the level swells. The speed changes slowly, like a real rotor.
#[derive(Debug, Clone)]
struct Leslie {
    line: DelayLine,
    horn_low: Biquad,
    horn_high: Biquad,
    phase: f32,
    speed: f32,
}

impl Leslie {
    fn process(&mut self, x: f32, target_hz: f32, depth: f32, rate: f32) -> f32 {
        self.speed += (target_hz - self.speed) / (0.8 * rate);
        self.phase = (self.phase + self.speed / rate) % 1.0;
        let horn = self.horn_high.process(self.horn_low.process(x));
        self.line.push(horn);
        let swing = (TAU * self.phase).sin();
        let delay = (1.2 + 0.45 * depth * swing) / 1000.0 * rate;
        let level = 1.0 - depth * 0.35 * (1.0 + (TAU * self.phase).cos());
        self.line.read(delay) * level
    }
}

/// The voice through a CB radio: only the middle of the voice, overdriven.
#[derive(Debug, Clone, Copy)]
struct Radio {
    filters: [Biquad; 4],
}

impl Radio {
    fn new(rate: f32, variant: u8) -> Radio {
        let (low, high) = if variant == 0 {
            (400.0, 2800.0)
        } else {
            (650.0, 2100.0)
        };
        Radio {
            filters: [
                Biquad::highpass(rate, low, 0.707),
                Biquad::highpass(rate, low, 0.707),
                Biquad::lowpass(rate, high, 0.707),
                Biquad::lowpass(rate, high, 0.707),
            ],
        }
    }

    fn process(&mut self, x: f32, drive: f32) -> f32 {
        let mut v = x;
        for filter in &mut self.filters {
            v = filter.process(v);
        }
        saturate(v * 2.0, drive, 0.3)
    }
}

/// Distortion: grit like a plug-in turned up slightly, or full like a
/// preamp driven into a chain of compressors.
#[derive(Debug, Clone, Copy)]
struct Distortion {
    low_cut: Biquad,
    tone: Biquad,
}

impl Distortion {
    fn new(rate: f32, variant: u8) -> Distortion {
        Distortion {
            low_cut: Biquad::highpass(rate, 120.0, 0.707),
            tone: Biquad::lowpass(rate, if variant == 0 { 7000.0 } else { 4500.0 }, 0.707),
        }
    }

    fn process(&mut self, x: f32, variant: u8, amount: f32) -> f32 {
        let v = self.low_cut.process(x);
        let out = if variant == 0 {
            saturate(v, 1.0 + 5.0 * amount, 0.25)
        } else {
            let first = saturate(v, 8.0 + 40.0 * amount, 0.25);
            saturate(first, 3.0, 0.25)
        };
        self.tone.process(out)
    }
}

/// Loudness of the microphone above which a long stretch counts as
/// feedback: a mean square of 0.25 is a level of -6 dB held all the time.
const HOWL_LEVEL: f32 = 0.25;
/// How long the microphone may stay that loud before the pedal switches off.
const HOWL_SECONDS: f32 = 1.5;

/// The whole pedal: every effect, ready to run on the audio thread.
#[derive(Debug, Clone)]
pub struct Pedal {
    rate: f32,
    settings: PedalSettings,
    low_cut: Biquad,
    radio: Radio,
    distortion: Distortion,
    ring_phase: f32,
    tremolo_phase: f32,
    leslie: Leslie,
    double: Double,
    echo: Echo,
    reverb: Reverb,
    /// Smooth on/off for every effect, in chain order.
    ramps: [Ramp; 8],
    /// Smooth on/off for the voice itself and for the whole pedal.
    voice_ramp: Ramp,
    pedal_ramp: Ramp,
    /// Limiter memory.
    envelope: f32,
    release: f32,
    /// Feedback guard: loudness of the microphone and how long it stayed high.
    loudness: f32,
    loud_samples: u32,
    tripped: bool,
    /// Samples since anything was audible (to skip work when silent).
    quiet_samples: u32,
}

impl Pedal {
    /// Creates the pedal for a sample rate. All memory is allocated here.
    pub fn new(sample_rate: u32) -> Pedal {
        let rate = sample_rate.max(8_000) as f32;
        let settings = PedalSettings::default();
        let mut pedal = Pedal {
            rate,
            settings,
            low_cut: Biquad::highpass(rate, 80.0, 0.707),
            radio: Radio::new(rate, 0),
            distortion: Distortion::new(rate, 0),
            ring_phase: 0.0,
            tremolo_phase: 0.0,
            leslie: Leslie {
                line: DelayLine::new((rate * 0.005) as usize),
                horn_low: Biquad::highpass(rate, 250.0, 0.707),
                horn_high: Biquad::lowpass(rate, 6000.0, 0.707),
                phase: 0.0,
                speed: 0.8,
            },
            double: Double {
                line: DelayLine::new((rate * 0.03) as usize),
                slow: 0.0,
                slower: 0.25,
            },
            echo: Echo {
                line: DelayLine::new((rate * 2.2) as usize),
                tone: OnePole::new(rate, 3200.0),
                wow: 0.0,
            },
            reverb: Reverb::new(rate),
            ramps: [Ramp::new(rate); 8],
            voice_ramp: Ramp::new(rate),
            pedal_ramp: Ramp::new(rate),
            envelope: 0.0,
            release: (-1.0 / (0.1 * rate)).exp(),
            loudness: 0.0,
            loud_samples: 0,
            tripped: false,
            quiet_samples: u32::MAX,
        };
        pedal.set(settings);
        pedal
    }

    pub fn settings(&self) -> PedalSettings {
        self.settings
    }

    /// Takes new settings. Real-time safe: only numbers change.
    pub fn set(&mut self, settings: PedalSettings) {
        let radio = Radio::new(self.rate, settings.slot(Effect::Radio).variant);
        for (filter, new) in self.radio.filters.iter_mut().zip(radio.filters) {
            filter.retune(new);
        }
        let distortion = Distortion::new(self.rate, settings.slot(Effect::Distortion).variant);
        self.distortion.low_cut.retune(distortion.low_cut);
        self.distortion.tone.retune(distortion.tone);
        self.reverb
            .set_variant(settings.slot(Effect::Reverb).variant);
        if settings.on {
            self.tripped = false;
            self.loud_samples = 0;
        }
        self.settings = settings;
    }

    /// Did the feedback guard switch the pedal off since the last call?
    pub fn take_tripped(&mut self) -> bool {
        std::mem::take(&mut self.tripped)
    }

    /// Has nothing been audible for a while (no input, tails rung out)?
    pub fn is_quiet(&self) -> bool {
        self.quiet_samples > self.rate as u32
    }

    /// Amount of an effect from 0 to 1.
    fn amount(&self, effect: Effect) -> f32 {
        f32::from(self.settings.slot(effect).amount) / f32::from(MAX_AMOUNT)
    }

    /// Echo delay in samples and how much of it repeats.
    fn echo_timing(&self) -> (f32, f32) {
        let seconds_and_feedback = match self.settings.slot(Effect::Echo).variant {
            0 => (0.12, 0.15),
            1 => (60.0 / self.settings.bpm.clamp(40, 240) as f32, 0.35),
            _ => (0.42, 0.4),
        };
        (seconds_and_feedback.0 * self.rate, seconds_and_feedback.1)
    }

    /// Watches the microphone for feedback (speakers back into the
    /// microphone): too loud for too long switches the pedal off.
    fn guard(&mut self, input: f32) {
        self.loudness += (input * input - self.loudness) * (20.0 / self.rate);
        if self.settings.on && self.loudness > HOWL_LEVEL {
            self.loud_samples += 1;
            if self.loud_samples as f32 > HOWL_SECONDS * self.rate {
                self.settings.on = false;
                self.tripped = true;
                self.loud_samples = 0;
            }
        } else {
            self.loud_samples = 0;
        }
    }

    /// Processes one sample of the microphone and returns what goes to the
    /// speakers. Real-time safe.
    pub fn process(&mut self, input: f32) -> f32 {
        self.guard(input);
        let rate = self.rate;
        let open = self
            .pedal_ramp
            .next(if self.settings.on { 1.0 } else { 0.0 });
        let mut voice = self.low_cut.process(input) * open;

        // Effects that change the voice itself.
        let mut shaping = 0.0_f32;
        for effect in Effect::ALL.into_iter().filter(|e| e.shapes_voice()) {
            let target = if self.settings.slot(effect).on {
                1.0
            } else {
                0.0
            };
            let gain = self.ramps[effect.index()].next(target);
            if gain <= 0.0 {
                continue;
            }
            shaping = shaping.max(gain);
            let amount = self.amount(effect);
            let variant = self.settings.slot(effect).variant;
            let changed = match effect {
                Effect::Radio => self.radio.process(voice, 1.5 + 9.0 * amount),
                Effect::Distortion => self.distortion.process(voice, variant, amount),
                Effect::RingMod => {
                    let carrier = [40.0, 160.0, 600.0][usize::from(variant).min(2)];
                    self.ring_phase = (self.ring_phase + carrier / rate) % 1.0;
                    let ring = voice * (TAU * self.ring_phase).sin();
                    voice + (ring - voice) * amount
                }
                Effect::Tremolo => {
                    let speed = [3.0, 6.0, 11.0][usize::from(variant).min(2)];
                    self.tremolo_phase = (self.tremolo_phase + speed / rate) % 1.0;
                    // A soft square wave: the voice is chopped, not just wavy.
                    let pulse = 0.5 + 0.5 * (3.0 * (TAU * self.tremolo_phase).sin()).tanh();
                    voice * (1.0 - amount * (1.0 - pulse))
                }
                Effect::Leslie => {
                    let speed = if variant == 0 { 0.8 } else { 6.7 };
                    self.leslie.process(voice, speed, amount.max(0.2), rate)
                }
                Effect::Double | Effect::Echo | Effect::Reverb => voice,
            };
            voice += (changed - voice) * gain;
        }

        // The voice itself plays when it was changed or when asked for.
        let voice_target = if self.settings.dry { 1.0 } else { shaping };
        let direct = voice * self.voice_ramp.next(voice_target);

        // Effects that add copies of the voice.
        let double_gain =
            self.ramps[Effect::Double.index()].next(if self.settings.slot(Effect::Double).on {
                1.0
            } else {
                0.0
            });
        let (base, depth) = if self.settings.slot(Effect::Double).variant == 0 {
            (8.0, 0.7)
        } else {
            (12.0, 1.5)
        };
        let double = self.double.process(voice, base, depth, rate)
            * double_gain
            * 0.8
            * self.amount(Effect::Double);

        let echo_gain =
            self.ramps[Effect::Echo.index()].next(if self.settings.slot(Effect::Echo).on {
                1.0
            } else {
                0.0
            });
        let (delay, feedback) = self.echo_timing();
        let echo = self.echo.process(voice * echo_gain, delay, feedback, rate)
            * 0.8
            * self.amount(Effect::Echo);

        let reverb_gain =
            self.ramps[Effect::Reverb.index()].next(if self.settings.slot(Effect::Reverb).on {
                1.0
            } else {
                0.0
            });
        // The echo also goes into the room, as STEED fed the echo chamber.
        let reverb = self.reverb.process((voice + echo * 0.5) * reverb_gain)
            * 1.2
            * self.amount(Effect::Reverb);

        let level = f32::from(self.settings.level) / f32::from(MAX_AMOUNT) * 1.2;
        let mixed = (direct + double + echo + reverb) * level;

        // Limiter: keeps the pedal from getting louder than about -3 dB.
        self.envelope = mixed.abs().max(self.envelope * self.release);
        let limited = if self.envelope > 0.7 {
            mixed * 0.7 / self.envelope
        } else {
            mixed
        };
        if limited.abs() > 1e-5 || open > 0.0 {
            self.quiet_samples = 0;
        } else {
            self.quiet_samples = self.quiet_samples.saturating_add(1);
        }
        limited.clamp(-1.0, 1.0)
    }

    /// Processes a whole recording offline (not for the audio thread):
    /// the input, then `tail_seconds` for the echo and reverb to ring out.
    pub fn process_recording(&mut self, input: &[f32], tail_seconds: f32) -> Vec<f32> {
        let tail = (tail_seconds * self.rate) as usize;
        input
            .iter()
            .copied()
            .chain(std::iter::repeat_n(0.0, tail))
            .map(|x| self.process(x))
            .collect()
    }
}

// ----- demos ----------------------------------------------------------------

/// A short sung-like phrase for demos: a voice singing "ah" on four notes,
/// with a little vibrato. Made up here, so no recording is needed.
pub fn demo_voice(sample_rate: u32) -> Vec<f32> {
    let rate = sample_rate as f32;
    let notes = [220.0_f32, 261.63, 329.63, 261.63];
    let note_samples = (0.42 * rate) as usize;
    let mut first_formant = Biquad::bandpass(rate, 730.0, 4.0);
    let mut second_formant = Biquad::bandpass(rate, 1090.0, 5.0);
    let mut out = Vec::with_capacity(note_samples * notes.len());
    let mut phase = 0.0_f32;
    for (n, &freq) in notes.iter().enumerate() {
        for i in 0..note_samples {
            let t = (n * note_samples + i) as f32 / rate;
            let vibrato = 1.0 + 0.006 * (TAU * 5.2 * t).sin();
            phase = (phase + freq * vibrato / rate) % 1.0;
            // A bright buzz from the first harmonics, like vocal cords.
            let mut buzz = 0.0;
            for harmonic in 1..=12 {
                buzz += (TAU * phase * harmonic as f32).sin() / harmonic as f32;
            }
            let shaped =
                first_formant.process(buzz) + 0.6 * second_formant.process(buzz) + 0.08 * buzz;
            let attack = (i as f32 / (0.03 * rate)).min(1.0);
            let release = ((note_samples - i) as f32 / (0.06 * rate)).min(1.0);
            out.push(shaped * attack * release);
        }
    }
    let peak = out.iter().fold(0.0_f32, |a, s| a.max(s.abs())).max(1e-6);
    for sample in &mut out {
        *sample *= 0.35 / peak;
    }
    out
}

/// The demo voice through one effect, with the plain voice under it.
pub fn effect_demo(effect: Effect, sample_rate: u32) -> Vec<f32> {
    let mut settings = PedalSettings::default();
    for slot in &mut settings.slots {
        slot.on = false;
    }
    let slot = settings.slot_mut(effect);
    slot.on = true;
    slot.amount = 7;
    if effect == Effect::Reverb {
        slot.variant = 2;
    }
    settings.on = true;
    settings.dry = true;
    settings.level = 8;
    settings.bpm = 100;
    let mut pedal = Pedal::new(sample_rate);
    pedal.set(settings);
    pedal.process_recording(&demo_voice(sample_rate), 1.5)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::analysis::{estimate_frequency, rms};

    const RATE: u32 = 48_000;

    fn only(effect: Effect, variant: u8) -> PedalSettings {
        let mut settings = PedalSettings::default();
        for slot in &mut settings.slots {
            slot.on = false;
        }
        let slot = settings.slot_mut(effect);
        slot.on = true;
        slot.variant = variant;
        slot.amount = 7;
        settings.on = true;
        settings
    }

    fn sine(freq: f32, seconds: f32, level: f32) -> Vec<f32> {
        (0..(seconds * RATE as f32) as usize)
            .map(|i| level * (TAU * freq * i as f32 / RATE as f32).sin())
            .collect()
    }

    /// A short click after 50 ms of silence (the switches fade in over 20 ms).
    const CLICK_AT: f32 = 0.05;

    fn click() -> Vec<f32> {
        let start = (CLICK_AT * RATE as f32) as usize;
        (0..start + 200)
            .map(|i| {
                if (start..start + 50).contains(&i) {
                    0.5
                } else {
                    0.0
                }
            })
            .collect()
    }

    /// Seconds from the click to the first clearly audible output.
    fn first_sound_after_click(out: &[f32]) -> f32 {
        let first = out.iter().position(|s| s.abs() > 0.05).expect("a sound");
        first as f32 / RATE as f32 - CLICK_AT
    }

    fn run(settings: PedalSettings, input: &[f32], tail: f32) -> Vec<f32> {
        let mut pedal = Pedal::new(RATE);
        pedal.set(settings);
        pedal.process_recording(input, tail)
    }

    #[test]
    fn names_and_variants_read_in_both_languages() {
        assert_eq!(Effect::parse("dozvuk"), Some(Effect::Reverb));
        assert_eq!(Effect::parse("reverb"), Some(Effect::Reverb));
        assert_eq!(Effect::parse("Zdvojení"), Some(Effect::Double));
        assert_eq!(Effect::Reverb.parse_variant("sál"), Some(2));
        assert_eq!(Effect::Reverb.parse_variant("hall"), Some(2));
        assert_eq!(Effect::Echo.parse_variant("v rytmu"), Some(1));
        assert_eq!(Effect::Echo.parse_variant("on-the-beat"), Some(1));
        let mut settings = PedalSettings::default();
        settings.choose("dozvuk=komora, echo").unwrap();
        assert_eq!(settings.active(), vec![Effect::Echo, Effect::Reverb]);
        assert_eq!(settings.slot(Effect::Reverb).variant, 1);
        assert_eq!(settings.choose("flanger"), Err("flanger".to_string()));
    }

    #[test]
    fn settings_survive_the_settings_file() {
        let mut settings = PedalSettings::default();
        settings.choose("vysilacka=chrciva,echo=dlouhe").unwrap();
        settings.slot_mut(Effect::Echo).amount = 9;
        settings.level = 4;
        let back = PedalSettings::from_local(&settings.to_local());
        assert_eq!(
            back,
            PedalSettings {
                on: false,
                ..settings
            }
        );
    }

    #[test]
    fn switched_off_pedal_is_silent() {
        let settings = PedalSettings {
            on: false,
            ..PedalSettings::default()
        };
        let out = run(settings, &sine(220.0, 1.0, 0.3), 0.0);
        assert!(rms(&out) < 1e-4, "{}", rms(&out));
    }

    #[test]
    fn copies_only_by_default_and_the_voice_on_request() {
        // The reverb alone adds the room but not the voice itself: the dry
        // voice comes from the sound card.
        let voice = sine(220.0, 1.0, 0.3);
        let reverb = run(only(Effect::Reverb, 2), &voice, 0.0);
        let mut with_dry = only(Effect::Reverb, 2);
        with_dry.dry = true;
        let both = run(with_dry, &voice, 0.0);
        // After the 20 ms fade-in, before the hall's first reflections.
        let ms = |m: f32| (m / 1000.0 * RATE as f32) as usize;
        let early = |s: &[f32]| rms(&s[ms(25.0)..ms(45.0)]);
        assert!(early(&reverb) < 0.01, "{}", early(&reverb));
        assert!(early(&both) > 0.05, "{}", early(&both));
    }

    #[test]
    fn reverb_rings_out_longer_in_a_hall_than_in_a_room() {
        let burst = sine(440.0, 0.2, 0.3);
        let tail = |variant| {
            let out = run(only(Effect::Reverb, variant), &burst, 2.0);
            let from = (0.2 + 0.8) * RATE as f32;
            rms(&out[from as usize..])
        };
        let (room, hall) = (tail(0), tail(2));
        assert!(hall > room * 3.0, "room {room} hall {hall}");
        assert!(hall > 0.002, "{hall}");
    }

    #[test]
    fn echo_repeats_after_the_set_time() {
        let mut settings = only(Effect::Echo, 2);
        settings.slot_mut(Effect::Echo).amount = 10;
        let out = run(settings, &click(), 1.0);
        let seconds = first_sound_after_click(&out);
        assert!((0.40..0.45).contains(&seconds), "{seconds}");
    }

    #[test]
    fn echo_on_the_beat_follows_the_tempo() {
        let mut settings = only(Effect::Echo, 1);
        settings.slot_mut(Effect::Echo).amount = 10;
        settings.bpm = 120;
        let out = run(settings, &click(), 1.0);
        let seconds = first_sound_after_click(&out);
        assert!((0.49..0.52).contains(&seconds), "{seconds}");
    }

    #[test]
    fn double_comes_eight_to_twelve_ms_late() {
        let mut settings = only(Effect::Double, 0);
        settings.slot_mut(Effect::Double).amount = 10;
        let out = run(settings, &click(), 0.1);
        let ms = first_sound_after_click(&out) * 1000.0;
        assert!((7.0..13.0).contains(&ms), "{ms}");
    }

    #[test]
    fn radio_keeps_only_the_middle_of_the_voice() {
        let low = run(only(Effect::Radio, 0), &sine(100.0, 0.5, 0.2), 0.0);
        let middle = run(only(Effect::Radio, 0), &sine(1000.0, 0.5, 0.2), 0.0);
        assert!(
            rms(&middle) > rms(&low) * 4.0,
            "{} {}",
            rms(&middle),
            rms(&low)
        );
    }

    #[test]
    fn distortion_adds_harmonics_and_keeps_the_note() {
        let input = sine(220.0, 0.5, 0.2);
        let out = run(only(Effect::Distortion, 1), &input, 0.0);
        let steady = &out[RATE as usize / 10..];
        let freq = estimate_frequency(steady, RATE);
        assert!((freq - 220.0).abs() < 5.0, "{freq}");
        // A distorted sine is closer to a square: its level stays high
        // most of the time.
        let near_top = steady.iter().filter(|s| s.abs() > 0.8 * 0.25).count();
        assert!(
            near_top > steady.len() / 2,
            "{near_top} of {}",
            steady.len()
        );
    }

    #[test]
    fn tremolo_chops_the_level() {
        let out = run(only(Effect::Tremolo, 1), &sine(220.0, 1.0, 0.3), 0.0);
        let window = RATE as usize / 100;
        let levels: Vec<f32> = out[RATE as usize / 5..].chunks(window).map(rms).collect();
        let loud = levels.iter().cloned().fold(0.0, f32::max);
        let quiet = levels.iter().cloned().fold(1.0, f32::min);
        assert!(quiet < loud * 0.5, "{quiet} {loud}");
    }

    #[test]
    fn ring_modulation_moves_the_sound_away_from_the_note() {
        let input = sine(220.0, 0.5, 0.3);
        let mut settings = only(Effect::RingMod, 2);
        settings.slot_mut(Effect::RingMod).amount = 10;
        let out = run(settings, &input, 0.0);
        // 220 Hz times 600 Hz gives 380 and 820 Hz; 220 Hz itself is gone.
        let steady = &out[RATE as usize / 10..];
        let at = |freq: f32| {
            let (mut re, mut im) = (0.0, 0.0);
            for (i, s) in steady.iter().enumerate() {
                let angle = TAU * freq * i as f32 / RATE as f32;
                re += s * angle.cos();
                im += s * angle.sin();
            }
            (re * re + im * im).sqrt()
        };
        assert!(at(820.0) > at(220.0) * 10.0);
    }

    #[test]
    fn leslie_wobbles_the_pitch() {
        let out = run(only(Effect::Leslie, 1), &sine(440.0, 1.0, 0.3), 0.0);
        let window = RATE as usize / 50;
        let pitches: Vec<f32> = out[RATE as usize / 2..]
            .chunks(window)
            .map(|c| estimate_frequency(c, RATE))
            .filter(|f| *f > 0.0)
            .collect();
        let high = pitches.iter().cloned().fold(0.0, f32::max);
        let low = pitches.iter().cloned().fold(f32::MAX, f32::min);
        assert!(high - low > 2.0, "{low} to {high}");
    }

    #[test]
    fn feedback_switches_the_pedal_off() {
        // A loud steady tone in the microphone for two seconds: that is
        // the speakers howling back, not singing.
        let mut pedal = Pedal::new(RATE);
        pedal.set(only(Effect::Reverb, 2));
        let howl = sine(1200.0, 2.0, 0.9);
        let out = pedal.process_recording(&howl, 0.0);
        assert!(pedal.take_tripped());
        assert!(!pedal.settings().on);
        assert!(rms(&out[out.len() - 1000..]) < rms(&out[RATE as usize..RATE as usize + 1000]));
        // Normal singing does not trip it.
        let mut pedal = Pedal::new(RATE);
        pedal.set(only(Effect::Reverb, 2));
        pedal.process_recording(&sine(220.0, 3.0, 0.3), 0.0);
        assert!(!pedal.take_tripped());
    }

    #[test]
    fn output_stays_below_full_scale() {
        let mut settings = PedalSettings::default();
        settings
            .choose("zkresleni=naplno,zdvojeni,echo,dozvuk=sal")
            .unwrap();
        for slot in &mut settings.slots {
            slot.amount = MAX_AMOUNT;
        }
        settings.level = MAX_AMOUNT;
        settings.on = true;
        settings.dry = true;
        let out = run(settings, &sine(330.0, 1.0, 0.45), 1.0);
        let peak = out.iter().fold(0.0_f32, |a, s| a.max(s.abs()));
        assert!(peak <= 0.75, "{peak}");
    }

    #[test]
    fn every_effect_has_an_audible_demo() {
        for effect in Effect::ALL {
            let demo = effect_demo(effect, 24_000);
            assert!(rms(&demo) > 0.01, "{effect:?}");
            assert!(demo.iter().all(|s| s.is_finite()));
        }
    }
}
