//! The microphone as a stream of mono samples for the voice exercises.
//!
//! With the `device` feature it is the real microphone. Tests use a
//! scripted microphone that plays back prepared samples.

#[cfg(feature = "device")]
use melodilna_core::audio::level::LevelWord;
use melodilna_core::settings::LocalAudio;
use std::collections::VecDeque;

/// What to do about a microphone that is too quiet.
pub fn weak_advice() -> &'static str {
    tr!(
        "Přidej zesílení vstupu na zvukovce. Dynamický mikrofon zapoj kabelem XLR: jack \
         v kombinované zdířce vede do linkového vstupu a mikrofon v něm zní potichu.",
        "Turn up the input gain on the sound card. Connect a dynamic microphone with an XLR \
         cable: a jack in the combo socket goes to the line input, where the microphone is quiet."
    )
}

/// The weak microphone hint for the one-line message in the interface.
pub fn weak_short() -> &'static str {
    tr!(
        "Mikrofon je slabý: přidej zesílení na zvukovce, zapoj ho kabelem XLR.",
        "The microphone is weak: turn up the gain, connect it with an XLR cable."
    )
}

/// The weak microphone hint for the shell, with the reason.
pub fn weak_hint() -> String {
    trf!(
        "Mikrofon je moc slabý. {} Úroveň ukáže melo zvuk.",
        "The microphone is too quiet. {} melo sound shows the level.",
        weak_advice()
    )
}

/// Where the samples come from.
pub enum Mic {
    #[cfg(feature = "device")]
    Device(crate::device::LevelMeter),
    /// Prepared samples (tests).
    #[allow(dead_code)] // Only tests script the microphone.
    Script {
        samples: VecDeque<f32>,
        sample_rate: u32,
    },
}

impl Mic {
    /// Opens the microphone from the settings of this machine (device and
    /// channel), or says why it can't be opened.
    #[cfg(feature = "device")]
    pub fn open(audio: &LocalAudio) -> Result<Mic, String> {
        crate::device::open_capture(audio.vstup.as_deref(), audio.input_channel(), audio.blok)
            .map(Mic::Device)
            .map_err(|e| e.to_string())
    }

    #[cfg(not(feature = "device"))]
    pub fn open(_audio: &LocalAudio) -> Result<Mic, String> {
        Err(tr!(
            "Tahle verze je sestavená bez zvukového zařízení, mikrofon nejde otevřít.",
            "This build has no audio device support, the microphone can't be opened."
        )
        .into())
    }

    /// A microphone that hands out prepared samples.
    #[allow(dead_code)] // Only tests script the microphone.
    pub fn scripted(sample_rate: u32) -> Mic {
        Mic::Script {
            samples: VecDeque::new(),
            sample_rate,
        }
    }

    /// Adds prepared samples (scripted microphone only).
    #[allow(dead_code)]
    // Only tests script the microphone.
    // Without the `device` feature the script is the only kind of microphone.
    #[allow(irrefutable_let_patterns)]
    pub fn feed(&mut self, more: &[f32]) {
        if let Mic::Script { samples, .. } = self {
            samples.extend(more.iter().copied());
        }
    }

    pub fn sample_rate(&self) -> u32 {
        match self {
            #[cfg(feature = "device")]
            Mic::Device(meter) => meter.sample_rate,
            Mic::Script { sample_rate, .. } => *sample_rate,
        }
    }

    /// Every sample received since the last call.
    pub fn take(&mut self) -> Vec<f32> {
        match self {
            #[cfg(feature = "device")]
            Mic::Device(meter) => {
                let mut out = Vec::new();
                meter.drain_into(&mut out);
                out
            }
            Mic::Script { samples, .. } => samples.drain(..).collect(),
        }
    }

    /// Does the microphone deliver data but only zeros? Then the system
    /// most likely blocks it (macOS asks for permission per terminal).
    pub fn is_silent_zero(&self) -> bool {
        match self {
            #[cfg(feature = "device")]
            Mic::Device(meter) => meter.frames() > 0 && meter.peak() == 0.0,
            Mic::Script { .. } => false,
        }
    }

    /// Was the microphone too quiet so far to hear any notes (but not
    /// muted)? Only a real microphone knows; the script never is.
    pub fn is_weak(&self) -> bool {
        match self {
            #[cfg(feature = "device")]
            Mic::Device(meter) => {
                meter.frames() > 0
                    && matches!(
                        LevelWord::from_peak(meter.peak()),
                        LevelWord::Silence | LevelWord::Weak
                    )
            }
            Mic::Script { .. } => false,
        }
    }

    /// What to do about a microphone that only sends zeros.
    pub fn permission_hint() -> String {
        #[cfg(feature = "device")]
        {
            trf!(
                "Mikrofon posílá jen nuly. {}",
                "The microphone sends only zeros. {}",
                crate::device::permission_hint()
            )
        }
        #[cfg(not(feature = "device"))]
        {
            tr!(
                "Mikrofon posílá jen nuly.",
                "The microphone sends only zeros."
            )
            .to_string()
        }
    }
}
