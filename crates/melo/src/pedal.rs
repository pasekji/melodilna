//! The voice pedal as the program holds it: its settings, the open
//! microphone and whether it is stepped on. The effects themselves run in
//! the engine (`melodilna_core::audio::effects`); this only connects them.

use crate::player::Player;
use melodilna_core::audio::effects::PedalSettings;
use melodilna_core::settings::LocalAudio;

/// What to do when the speakers come back into the microphone.
pub fn feedback_advice() -> &'static str {
    tr!(
        "Pedál se vypnul: z beden se hlas vracel do mikrofonu a začalo to pískat. \
         Ztlum bedny, otoč mikrofon od nich nebo uber dozvuk a echo, a šlápni znovu.",
        "The pedal switched off: the speakers came back into the microphone and it started \
         to howl. Turn the speakers down, point the microphone away from them or use less \
         reverb and echo, then stomp again."
    )
}

/// Where the plain voice comes from, in one line.
pub fn dry_voice_note(settings: &PedalSettings) -> &'static str {
    if settings.dry {
        tr!(
            "Melodílna hraje i suchý hlas: přímý odposlech (Mix) dej k přehrávání.",
            "Melodílna plays the dry voice too: turn the Mix knob to playback."
        )
    } else {
        tr!(
            "Suchý hlas jde rovnou ze zvukovky (knob Mix), Melodílna přidává jen efekty.",
            "The dry voice comes from the sound card (Mix knob); Melodílna adds effects."
        )
    }
}

/// The pedal and its microphone.
pub struct PedalRig {
    pub settings: PedalSettings,
    #[cfg(feature = "device")]
    input: Option<crate::device::LevelMeter>,
}

impl PedalRig {
    pub fn new(settings: PedalSettings) -> PedalRig {
        PedalRig {
            settings: PedalSettings {
                on: false,
                ..settings
            },
            #[cfg(feature = "device")]
            input: None,
        }
    }

    pub fn is_on(&self) -> bool {
        self.settings.on
    }

    /// Steps on the pedal: opens the microphone and starts the effects.
    #[cfg(feature = "device")]
    pub fn switch_on(&mut self, player: &mut Player, audio: &LocalAudio) -> Result<(), String> {
        use melodilna_core::audio::live::LiveInput;
        if !player.has_sound() {
            return Err(trf!(
                "Pedál nejde zapnout, zvuk nehraje: {}",
                "The pedal can't switch on, there is no sound: {}",
                player.describe()
            ));
        }
        let mut meter =
            crate::device::open_capture(audio.vstup.as_deref(), audio.input_channel(), audio.blok)
                .map_err(|e| e.to_string())?;
        let samples = meter.take_samples().ok_or_else(|| {
            tr!(
                "Mikrofon neposílá vzorky.",
                "The microphone sends no samples."
            )
            .to_string()
        })?;
        player.set_input(Some(LiveInput::new(
            samples,
            meter.sample_rate,
            player.sample_rate,
        )));
        self.input = Some(meter);
        self.settings.on = true;
        player.set_pedal(self.settings);
        Ok(())
    }

    #[cfg(not(feature = "device"))]
    pub fn switch_on(&mut self, _player: &mut Player, _audio: &LocalAudio) -> Result<(), String> {
        Err(tr!(
            "Tahle verze je sestavená bez zvukového zařízení, pedál nejde zapnout.",
            "This build has no audio device support, the pedal can't switch on."
        )
        .into())
    }

    /// Steps off: the effects ring out and the microphone closes.
    pub fn switch_off(&mut self, player: &mut Player) {
        self.settings.on = false;
        player.set_pedal(self.settings);
        player.set_input(None);
        #[cfg(feature = "device")]
        {
            self.input = None;
        }
    }

    /// Sends changed settings to the engine.
    pub fn update(&mut self, player: &mut Player) {
        player.set_pedal(self.settings);
    }

    /// The loudest microphone value since the last call, when it is open.
    pub fn input_peak(&self) -> Option<f32> {
        #[cfg(feature = "device")]
        {
            self.input.as_ref().map(|m| m.take_peak())
        }
        #[cfg(not(feature = "device"))]
        {
            None
        }
    }

    /// Name of the microphone device, when it is open.
    #[cfg_attr(not(feature = "device"), allow(dead_code))]
    pub fn input_name(&self) -> Option<String> {
        #[cfg(feature = "device")]
        {
            self.input.as_ref().map(|m| m.device_name.clone())
        }
        #[cfg(not(feature = "device"))]
        {
            None
        }
    }

    /// Checks whether the engine switched the pedal off because of
    /// feedback; then the microphone closes too. Returns true when it did.
    pub fn check_feedback(&mut self, player: &mut Player) -> bool {
        if self.is_on() && player.take_pedal_tripped() {
            self.switch_off(player);
            return true;
        }
        false
    }
}
