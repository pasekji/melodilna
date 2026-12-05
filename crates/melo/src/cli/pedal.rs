//! `melo pedal`: effects on the voice, live through the speakers or on a
//! recording saved to WAV.

use anyhow::{Result, anyhow, bail};
use melodilna_core::audio::effects::{Effect, Pedal, PedalSettings};
use melodilna_core::audio::wav::{read_wav, write_wav};
use std::path::{Path, PathBuf};

/// What to do.
pub struct Options {
    /// Effects to use instead of the saved ones: "dozvuk=sal,echo".
    pub efekty: Option<String>,
    /// A recording to put the effects on.
    pub soubor: Option<PathBuf>,
    /// Where to save the result.
    pub wav: Option<PathBuf>,
    /// Tempo for the echo on the beat.
    pub tempo: Option<String>,
    /// Also play the dry voice.
    pub suchy: bool,
}

/// The settings from `mistni.toml`, changed by the options.
fn settings(options: &Options, context: &super::Context) -> Result<PedalSettings> {
    let mut settings = PedalSettings::from_local(&context.local.pedal);
    if let Some(list) = &options.efekty {
        settings.choose(list).map_err(|word| {
            anyhow!(
                "{}",
                trf!(
                    "„{word}“ neznám. Efekty: {}. Druh se píše za rovnítko, třeba dozvuk=sal.",
                    "I don't know “{word}”. Effects: {}. A variant goes after an equals sign, like reverb=hall.",
                    effect_names()
                )
            )
        })?;
    }
    if let Some(text) = &options.tempo {
        settings.bpm = super::smycka::parse_tempo(text)?;
    }
    if options.suchy {
        settings.dry = true;
    }
    Ok(settings)
}

/// Names of all effects for messages, in the language of the interface.
fn effect_names() -> String {
    Effect::ALL
        .iter()
        .map(|e| tr!(e.slug(), e.english_slug()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The effects with their variants, one per line, for the start of a session.
#[cfg_attr(not(feature = "device"), allow(dead_code))]
fn list(settings: &PedalSettings) -> Vec<String> {
    Effect::ALL
        .iter()
        .map(|&effect| {
            let slot = settings.slot(effect);
            let mark = if slot.on { "[x]" } else { "[ ]" };
            let variants: Vec<String> = effect
                .variants()
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    if i == usize::from(slot.variant) {
                        format!("({})", v.word())
                    } else {
                        v.word().to_string()
                    }
                })
                .collect();
            format!(
                "  {mark} {:<12} {:<18} {}",
                tr!(effect.slug(), effect.english_slug()),
                variants.join(" "),
                trf!("množství {}", "amount {}", slot.amount)
            )
        })
        .collect()
}

pub fn run(options: &Options) -> Result<()> {
    let context = super::Context::load();
    let settings = settings(options, &context)?;
    match (&options.soubor, &options.wav) {
        (Some(input), Some(output)) => render_file(settings, input, output),
        (Some(_), None) => bail!(
            "{}",
            tr!(
                "K --soubor patří i --wav: kam výsledek uložit.",
                "--file needs --wav too: where to save the result."
            )
        ),
        (None, Some(_)) => bail!(
            "{}",
            tr!(
                "--wav potřebuje --soubor s nahrávkou, na kterou efekty dát. Živý zpěv se zatím nenahrává.",
                "--wav needs --file with a recording to put the effects on. Live singing isn't recorded yet."
            )
        ),
        (None, None) => run_live(settings, &context),
    }
}

/// Puts the effects on a recording. The dry voice is part of the result.
fn render_file(mut settings: PedalSettings, input: &Path, output: &Path) -> Result<()> {
    let recording = read_wav(input)?;
    settings.on = true;
    settings.dry = true;
    let mut pedal = Pedal::new(recording.sample_rate);
    pedal.set(settings);
    let out = pedal.process_recording(&recording.samples, 3.0);
    write_wav(output, &out, recording.sample_rate)?;
    println!(
        "{}",
        trf!(
            "Hotovo: {} · {}",
            "Done: {} · {}",
            output.display(),
            settings.describe()
        )
    );
    Ok(())
}

/// A level bar from a peak value: ▮▮▮▮▯▯▯▯▯▯.
#[cfg_attr(not(feature = "device"), allow(dead_code))]
fn meter(peak: f32) -> String {
    let db = melodilna_core::audio::level::peak_dbfs(peak);
    let filled = (((db + 60.0) / 6.0).round().clamp(0.0, 10.0)) as usize;
    format!("{}{}", "▮".repeat(filled), "▯".repeat(10 - filled))
}

#[cfg(not(feature = "device"))]
fn run_live(_settings: PedalSettings, _context: &super::Context) -> Result<()> {
    bail!(
        "{}",
        tr!(
            "Tahle verze je sestavená bez zvukového zařízení. Efekty jde dát na nahrávku: \
             melo pedal --soubor zpev.wav --wav s-efektem.wav",
            "This build has no audio device support. Effects can go on a recording: \
             melo pedal --file voice.wav --wav with-effects.wav"
        )
    )
}

#[cfg(feature = "device")]
fn run_live(settings: PedalSettings, context: &super::Context) -> Result<()> {
    use crate::pedal::{PedalRig, dry_voice_note, feedback_advice};
    use crate::player::{Player, SoundChoice};
    use std::io::IsTerminal;

    let mut player = Player::open(&context.local.zvuk, &SoundChoice::default());
    if !player.has_sound() {
        bail!(
            "{}",
            trf!(
                "Zvuk nejde přehrát. {}",
                "Sound can't play. {}",
                player.problem.clone().unwrap_or_default()
            )
        );
    }
    let mut rig = PedalRig::new(settings);
    rig.switch_on(&mut player, &context.local.zvuk)
        .map_err(|e| anyhow!("{e}"))?;
    println!(
        "{}",
        trf!("PEDÁL · {}", "PEDAL · {}", rig.settings.describe())
    );
    for line in list(&rig.settings) {
        println!("{line}");
    }
    println!(
        "{}",
        trf!(
            "Mikrofon {} · bedny {}",
            "Microphone {} · speakers {}",
            rig.input_name().unwrap_or_default(),
            player.device_name.clone().unwrap_or_default()
        )
    );
    println!("{}", dry_voice_note(&rig.settings));
    if context.local.zvuk.blok.is_none() {
        println!(
            "{}",
            tr!(
                "Tip: blok = 128 v sekci [zvuk] souboru mistni.toml zkrátí zpoždění pedálu.",
                "Tip: blok = 128 in the [zvuk] section of mistni.toml shortens the pedal's delay."
            )
        );
    }
    println!(
        "{}",
        tr!(
            "Efekty, druhy a množství se mění v mistni.toml nebo v rozhraní (strana B, klávesa 4).",
            "Effects, variants and amounts are set in mistni.toml or in the interface (side B, key 4)."
        )
    );
    if std::io::stdin().is_terminal() {
        run_raw(&mut rig, &mut player, &context.local.zvuk)?;
    } else {
        println!("{}", tr!("Enter skončí.", "Enter ends."));
        let mut line = String::new();
        let _ = std::io::stdin().read_line(&mut line);
        if rig.check_feedback(&mut player) {
            println!("{}", feedback_advice());
        }
    }
    rig.switch_off(&mut player);
    // Let the echo and the reverb ring out.
    std::thread::sleep(std::time::Duration::from_millis(1500));
    Ok(())
}

/// Stomping with f or the space bar, q or Enter ends; a live meter shows
/// the microphone.
#[cfg(feature = "device")]
fn run_raw(
    rig: &mut crate::pedal::PedalRig,
    player: &mut crate::player::Player,
    audio: &melodilna_core::settings::LocalAudio,
) -> Result<()> {
    use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
    use ratatui::crossterm::terminal;
    use std::io::Write;
    use std::time::Duration;

    println!(
        "{}",
        tr!(
            "f nebo mezerník šlápne na pedál · q skončí",
            "f or the space bar stomps the pedal · q ends"
        )
    );
    terminal::enable_raw_mode()?;
    let outcome = (|| -> Result<()> {
        loop {
            player.tick();
            if rig.check_feedback(player) {
                print!("\r{:<60}\r\n", "");
                print!("{}\r\n", crate::pedal::feedback_advice());
            }
            let state = if rig.is_on() { "● ON " } else { "○ OFF" };
            let level = rig.input_peak().map(meter).unwrap_or_default();
            print!("\r  {state}   {level}   ");
            std::io::stdout().flush()?;
            if !event::poll(Duration::from_millis(80))? {
                continue;
            }
            let Event::Key(key) = event::read()? else {
                continue;
            };
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Char('f') | KeyCode::Char(' ') => {
                    if rig.is_on() {
                        rig.switch_off(player);
                    } else if let Err(e) = rig.switch_on(player, audio) {
                        print!("\r{e}\r\n");
                    }
                }
                KeyCode::Char('q') | KeyCode::Esc | KeyCode::Enter => return Ok(()),
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    return Ok(());
                }
                _ => {}
            }
        }
    })();
    terminal::disable_raw_mode()?;
    println!();
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effects_go_on_a_recording() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("zpev.wav");
        let output = dir.path().join("s-efektem.wav");
        let voice = melodilna_core::audio::effects::demo_voice(24_000);
        write_wav(&input, &voice, 24_000).unwrap();
        let mut settings = PedalSettings::default();
        settings.choose("echo=dlouhe").unwrap();
        render_file(settings, &input, &output).unwrap();
        let result = read_wav(&output).unwrap();
        assert_eq!(result.sample_rate, 24_000);
        // The voice plus three seconds for the echo to ring out.
        assert_eq!(result.samples.len(), voice.len() + 72_000);
        let after_voice = &result.samples[voice.len() + 2_400..voice.len() + 24_000];
        assert!(melodilna_core::audio::analysis::rms(after_voice) > 0.005);
    }

    #[test]
    fn effect_list_reads_both_languages_and_explains_mistakes() {
        let options = Options {
            efekty: Some("reverb=hall,tape".into()),
            soubor: None,
            wav: None,
            tempo: None,
            suchy: false,
        };
        let context = crate::cli::Context::load();
        let error = settings(&options, &context).unwrap_err().to_string();
        assert!(error.contains("tape"), "{error}");
        let options = Options {
            efekty: Some("reverb=hall,echo".into()),
            ..options
        };
        let chosen = settings(&options, &context).unwrap();
        assert_eq!(chosen.active(), vec![Effect::Echo, Effect::Reverb]);
        assert!(meter(1.0).starts_with("▮▮▮▮▮▮▮▮▮▮"));
        assert_eq!(meter(0.0), "▯".repeat(10));
    }
}
