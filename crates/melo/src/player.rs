//! The program's handle to the sound engine.
//!
//! With the `device` feature and a working audio device, commands go to the
//! engine running on the audio thread. Without a device the player stays
//! silent and remembers why, so the interface can say it.

use melodilna_core::audio::effects::PedalSettings;
use melodilna_core::audio::engine::{Clip, Command, EngineController, EngineStatus, Pattern};
use melodilna_core::audio::live::LiveInput;
use melodilna_core::audio::synth::Instrument;
use melodilna_core::settings::LocalAudio;
use std::path::PathBuf;

/// What the engine should sound like.
#[derive(Debug, Clone, Default)]
#[cfg_attr(not(feature = "device"), allow(dead_code))]
pub struct SoundChoice {
    pub instrument: Instrument,
    /// SoundFont file to use instead of the built-in synthesizer.
    pub soundfont: Option<PathBuf>,
}

/// Sends patterns to the engine, or does nothing when there is no sound.
pub struct Player {
    controller: Option<EngineController>,
    #[cfg(feature = "device")]
    _output: Option<crate::device::Output>,
    /// Why there is no sound, in Czech.
    pub problem: Option<String>,
    /// Name of the output device in use.
    pub device_name: Option<String>,
    /// Name of the SoundFont in use.
    pub soundfont_name: Option<String>,
    pub sample_rate: u32,
}

impl Player {
    /// A player that makes no sound, with the reason.
    pub fn silent(reason: &str) -> Player {
        Player {
            controller: None,
            #[cfg(feature = "device")]
            _output: None,
            problem: Some(reason.to_string()),
            device_name: None,
            soundfont_name: None,
            sample_rate: 48_000,
        }
    }

    /// Opens the audio device of this machine (`[zvuk]` in `mistni.toml`)
    /// and starts the engine on it.
    #[cfg(feature = "device")]
    pub fn open(audio: &LocalAudio, choice: &SoundChoice) -> Player {
        use melodilna_core::audio::engine::{Engine, realtime};
        use melodilna_core::audio::soundfont::SoundFontSynth;

        let mut controller_slot: Option<EngineController> = None;
        let mut soundfont_name = None;
        let mut soundfont_problem = None;
        let result =
            crate::device::open_output(audio.vystup.as_deref(), audio.blok, |sample_rate| {
                let mut engine = Engine::new(sample_rate);
                engine.handle(Command::SetInstrument(choice.instrument));
                if let Some(path) = &choice.soundfont {
                    match SoundFontSynth::load(path, sample_rate, choice.instrument) {
                        Ok(sf) => {
                            soundfont_name = Some(sf.name.clone());
                            engine.handle(Command::SetSoundFont(Some(Box::new(sf))));
                        }
                        Err(e) => soundfont_problem = Some(format!("{e}.")),
                    }
                }
                let (mut rt, controller) = realtime(engine);
                controller_slot = Some(controller);
                move |out: &mut [f32]| rt.render(out)
            });
        match result {
            Ok(output) => Player {
                controller: controller_slot,
                device_name: Some(output.device_name.clone()),
                sample_rate: output.sample_rate,
                _output: Some(output),
                problem: soundfont_problem,
                soundfont_name,
            },
            Err(e) => Player::silent(&e.to_string()),
        }
    }

    /// Without the `device` feature there is never sound.
    #[cfg(not(feature = "device"))]
    pub fn open(_audio: &LocalAudio, _choice: &SoundChoice) -> Player {
        Player::silent(tr!(
            "tahle verze je sestavená bez zvukového zařízení",
            "this build has no audio device support"
        ))
    }

    /// Where the sound goes, in words.
    pub fn describe(&self) -> String {
        match (&self.device_name, &self.problem) {
            (Some(device), _) => {
                let sound = match &self.soundfont_name {
                    Some(name) => format!("SoundFont {name}"),
                    None => tr!("vestavěný zvuk", "built-in sound").to_string(),
                };
                format!("{device} · {sound}")
            }
            (None, Some(problem)) => trf!("bez zvuku: {problem}", "no sound: {problem}"),
            (None, None) => tr!("bez zvuku", "no sound").to_string(),
        }
    }

    pub fn has_sound(&self) -> bool {
        self.controller.is_some()
    }

    fn send(&mut self, command: Command) {
        if let Some(controller) = &mut self.controller {
            controller.send(command);
        }
    }

    /// Plays a pattern as the main pattern (replacing what plays).
    pub fn play(&mut self, pattern: Pattern) {
        self.send(Command::Play(Box::new(pattern)));
    }

    /// Plays a short pattern on top (chord preview).
    pub fn preview(&mut self, pattern: Pattern) {
        self.send(Command::Preview(Box::new(pattern)));
    }

    pub fn stop(&mut self) {
        self.send(Command::Stop);
    }

    pub fn set_instrument(&mut self, instrument: Instrument) {
        self.send(Command::SetInstrument(instrument));
    }

    /// New settings for the voice pedal.
    pub fn set_pedal(&mut self, settings: PedalSettings) {
        self.send(Command::SetPedal(settings));
    }

    /// Connects the microphone to the pedal (or disconnects it).
    pub fn set_input(&mut self, input: Option<LiveInput>) {
        self.send(Command::SetInput(input.map(Box::new)));
    }

    /// Plays prepared samples once (effect demos).
    pub fn play_clip(&mut self, samples: Vec<f32>) {
        self.send(Command::Clip(Box::new(Clip::new(samples))));
    }

    /// Did the pedal switch itself off because of feedback?
    pub fn take_pedal_tripped(&self) -> bool {
        self.status().is_some_and(|s| s.take_pedal_tripped())
    }

    /// Engine state, when there is an engine.
    pub fn status(&self) -> Option<&EngineStatus> {
        self.controller.as_ref().map(|c| c.status())
    }

    pub fn is_playing(&self) -> bool {
        self.status().is_some_and(|s| s.is_playing())
    }

    /// Frees objects handed back by the audio thread; call regularly.
    pub fn tick(&mut self) {
        if let Some(controller) = &mut self.controller {
            controller.collect_garbage();
        }
    }
}
