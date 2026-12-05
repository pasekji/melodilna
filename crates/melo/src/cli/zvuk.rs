//! `melo zvuk`: the sound check.

use anyhow::Result;
use melodilna_core::audio::level::{LevelWord, peak_dbfs};
use melodilna_core::audio::tone::render_test_tone;
use melodilna_core::audio::wav::write_wav;
use melodilna_core::lang::is_en as lang_is_en;
use std::path::Path;

/// Sample rate used when the tone is written to a file.
const FILE_SAMPLE_RATE: u32 = 48_000;

#[cfg_attr(not(feature = "device"), allow(dead_code))]
/// Seconds of microphone recording.
pub const RECORD_SECONDS: u64 = 3;

pub fn run(wav: Option<&Path>) -> Result<()> {
    match wav {
        Some(path) => run_to_file(path),
        None => run_on_device(),
    }
}

fn run_to_file(path: &Path) -> Result<()> {
    let tone = render_test_tone(FILE_SAMPLE_RATE);
    write_wav(path, &tone, FILE_SAMPLE_RATE)?;
    println!(
        "{}",
        tr!(
            "Zvukový test bez zařízení.",
            "Sound check without a device."
        )
    );
    println!(
        "{}",
        trf!(
            "Tón A (440 Hz, jedna sekunda) je uložený v {}.",
            "The note A (440 Hz, one second) is saved in {}.",
            path.display()
        )
    );
    println!(
        "{}",
        tr!(
            "Mikrofon jde vyzkoušet jen se zařízením: melo zvuk",
            "The microphone can only be tried with a device: melo sound"
        )
    );
    Ok(())
}

#[cfg_attr(not(feature = "device"), allow(dead_code))]
/// Describes a measured microphone peak for the user.
pub fn describe_peak(peak: f32) -> String {
    let level = LevelWord::from_peak(peak);
    match level {
        LevelWord::Zero => level.word().to_string(),
        _ => trf!(
            "{} (špička {:.0} dB)",
            "{} (peak {:.0} dB)",
            level.word(),
            peak_dbfs(peak)
        ),
    }
}

#[cfg(feature = "device")]
fn run_on_device() -> Result<()> {
    use crate::device;
    use std::time::Duration;

    let local = super::Context::load().local;
    let list = device::list_devices();
    println!(
        "{}",
        trf!(
            "Zvukový test · systém {}",
            "Sound check · system {}",
            list.host
        )
    );
    println!();
    println!("{}", tr!("Přehrávání:", "Playback:"));
    for d in &list.outputs {
        println!("  {:<12} {}", d.id, d.name);
    }
    if list.outputs.is_empty() {
        println!("  {}", tr!("nic", "none"));
    }
    println!("{}", tr!("Nahrávání:", "Recording:"));
    for d in &list.inputs {
        println!("  {:<12} {}", d.id, d.name);
    }
    if list.inputs.is_empty() {
        println!("  {}", tr!("nic", "none"));
    }
    println!();

    // Playback.
    let output = device::open_output(
        local.zvuk.vystup.as_deref(),
        local.zvuk.blok,
        |sample_rate| {
            let tone = render_test_tone(sample_rate);
            let mut position = 0;
            move |out: &mut [f32]| {
                for sample in out.iter_mut() {
                    *sample = tone.get(position).copied().unwrap_or(0.0);
                    position += 1;
                }
            }
        },
    );
    match output {
        Ok(output) => {
            println!(
                "{}",
                trf!(
                    "Hraje tón A na zařízení {} ({} Hz).",
                    "Playing the note A on {} ({} Hz).",
                    output.device_name,
                    output.sample_rate
                )
            );
            std::thread::sleep(Duration::from_millis(1300));
            drop(output);
        }
        Err(e) => println!(
            "{}",
            trf!("Přehrávání nejde: {e}", "Playback doesn't work: {e}")
        ),
    }

    // Recording.
    let wanted_channel = local.zvuk.input_channel();
    match device::open_level_meter(local.zvuk.vstup.as_deref(), wanted_channel) {
        Ok(meter) => {
            println!(
                "{}",
                trf!(
                    "Nahrávám tři sekundy ze zařízení {} ({} Hz). Řekni něco nahlas.",
                    "Recording three seconds from {} ({} Hz). Say something out loud.",
                    meter.device_name,
                    meter.sample_rate
                )
            );
            std::thread::sleep(Duration::from_secs(RECORD_SECONDS));
            let peaks = meter.channel_peaks();
            let frames = meter.frames();
            let channel = meter.channel;
            let missing = meter
                .channel_missing
                .then_some((wanted_channel, meter.channels));
            let device_name = meter.device_name.clone();
            drop(meter);
            for line in describe_channels(&peaks, channel) {
                println!("{line}");
            }
            if frames == 0 {
                println!(
                    "{}",
                    tr!(
                        "Z mikrofonu nepřišla žádná data. Zkontroluj, že ho nepoužívá jiný program.",
                        "No data came from the microphone. Check that no other program uses it."
                    )
                );
            } else if peaks.iter().all(|&p| p == 0.0) {
                println!("{}", crate::mic::Mic::permission_hint());
            } else {
                for line in channel_advice(&peaks, channel, missing) {
                    println!("{line}");
                }
            }
            if let Some(line) = system_route(&device_name) {
                println!();
                println!("{line}");
            }
        }
        Err(e) => println!(
            "{}",
            trf!("Nahrávání nejde: {e}", "Recording doesn't work: {e}")
        ),
    }
    println!();
    println!(
        "{}",
        tr!(
            "Zařízení jde změnit v mistni.toml (vystup, vstup a vstup_kanal) v tvé složce Melodílny.",
            "Devices are set in mistni.toml (vystup, vstup and vstup_kanal) in your Melodílna folder."
        )
    );
    Ok(())
}

/// Peak at which the input is overdriven (clipped).
const CLIPPING_PEAK: f32 = 0.98;

#[cfg_attr(not(feature = "device"), allow(dead_code))]
/// One line per input channel with its level; the microphone channel is marked.
pub fn describe_channels(peaks: &[f32], microphone: usize) -> Vec<String> {
    if peaks.len() <= 1 {
        let peak = peaks.first().copied().unwrap_or(0.0);
        return vec![trf!(
            "Úroveň signálu: {}",
            "Signal level: {}",
            describe_peak(peak)
        )];
    }
    let mut lines =
        vec![tr!("Úroveň signálu po kanálech:", "Signal level per channel:").to_string()];
    for (i, &peak) in peaks.iter().enumerate() {
        let mark = if i == microphone {
            tr!("  ← mikrofon", "  ← microphone")
        } else {
            ""
        };
        lines.push(trf!(
            "  kanál {}  {}{mark}",
            "  channel {}  {}{mark}",
            i + 1,
            describe_peak(peak)
        ));
    }
    lines
}

#[cfg_attr(not(feature = "device"), allow(dead_code))]
/// What to do, judged from the levels of the channels. `missing` is the
/// configured channel (from 0) and the channel count when the device does
/// not have it.
pub fn channel_advice(
    peaks: &[f32],
    microphone: usize,
    missing: Option<(usize, usize)>,
) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some((wanted, channels)) = missing {
        lines.push(if lang_is_en() {
            format!(
                "mistni.toml sets vstup_kanal = {}, but the device has only {channels} {}. Using channel 1.",
                wanted + 1,
                if channels == 1 { "channel" } else { "channels" }
            )
        } else {
            format!(
                "V mistni.toml je vstup_kanal = {}, ale zařízení má jen {channels} {}. Používám kanál 1.",
                wanted + 1,
                if channels == 1 { "kanál" } else { "kanály" }
            )
        });
    }
    let level = |c: usize| LevelWord::from_peak(peaks.get(c).copied().unwrap_or(0.0));
    let audible = |c: usize| matches!(level(c), LevelWord::Weak | LevelWord::Fine);
    let mic_peak = peaks.get(microphone).copied().unwrap_or(0.0);
    if !audible(microphone) {
        let loudest = (0..peaks.len())
            .filter(|&c| c != microphone && audible(c))
            .max_by(|&a, &b| peaks[a].total_cmp(&peaks[b]));
        if let Some(other) = loudest {
            lines.push(trf!(
                "Signál je na kanálu {}. Jestli tam máš mikrofon, nastav v mistni.toml: vstup_kanal = {}",
                "The signal is on channel {}. If your microphone is there, set in mistni.toml: vstup_kanal = {}",
                other + 1,
                other + 1
            ));
        }
    } else if level(microphone) == LevelWord::Weak {
        lines.push(trf!(
            "Signál je slabý. {}",
            "The signal is weak. {}",
            crate::mic::weak_advice()
        ));
    } else if mic_peak >= CLIPPING_PEAK {
        lines.push(
            tr!(
                "Signál je přebuzený. Uber zesílení vstupu na zvukovce, ať se tóny měří přesně.",
                "The signal is clipping. Turn down the input gain so notes are measured precisely."
            )
            .to_string(),
        );
    }
    lines
}

/// The name of the system's default device from `wpctl inspect` output.
pub fn wpctl_device_name(inspect: &str) -> Option<String> {
    let value = |key: &str| {
        inspect.lines().find_map(|line| {
            let line = line.trim_start_matches([' ', '*']).trim();
            let rest = line.strip_prefix(key)?.trim_start().strip_prefix('=')?;
            let name = rest.trim().trim_matches('"').trim();
            (!name.is_empty()).then(|| name.to_string())
        })
    };
    value("node.description")
        .or_else(|| value("node.nick"))
        .or_else(|| value("node.name"))
}

#[cfg_attr(not(feature = "device"), allow(dead_code))]
/// Where the sound server sends the sound: with the `pipewire`, `pulse` or
/// `default` device the real device is the system default, so name it.
/// Asks WirePlumber (`wpctl`); without it says nothing.
fn system_route(device_name: &str) -> Option<String> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let lower = device_name.to_lowercase();
    if !(lower.contains("pipewire") || lower.contains("pulse")) {
        return None;
    }
    let inspect = |target: &str| {
        let output = std::process::Command::new("wpctl")
            .args(["inspect", target])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        wpctl_device_name(&String::from_utf8_lossy(&output.stdout))
    };
    let sink = inspect("@DEFAULT_AUDIO_SINK@")?;
    let source =
        inspect("@DEFAULT_AUDIO_SOURCE@").unwrap_or_else(|| tr!("nevím", "unknown").to_string());
    Some(trf!(
        "Výchozí zařízení systému: hraje {sink}, mikrofon bere z {source}.\n\
         Když to není tvoje zvukovka, vyber ji v pavucontrol (Konfigurace a Výstupní zařízení) \
         nebo příkazem wpctl set-default (čísla ukáže wpctl status).",
        "System default devices: playing on {sink}, microphone from {source}.\n\
         If that is not your sound card, choose it in pavucontrol (Configuration and Output Devices) \
         or with wpctl set-default (wpctl status shows the numbers)."
    ))
}

#[cfg(not(feature = "device"))]
fn run_on_device() -> Result<()> {
    println!(
        "{}",
        tr!(
            "Tahle verze je sestavená bez zvukového zařízení. Tón ulož do souboru: melo sound --wav tone.wav",
            "This build has no audio device support. Save the tone to a file: melo sound --wav tone.wav"
        )
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tone_file_is_written() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ton.wav");
        run(Some(&path)).unwrap();
        let data = melodilna_core::audio::wav::read_wav(&path).unwrap();
        assert_eq!(data.sample_rate, FILE_SAMPLE_RATE);
        assert_eq!(data.samples.len(), FILE_SAMPLE_RATE as usize);
    }

    #[test]
    fn channels_are_listed_with_the_microphone_marked() {
        let lines = describe_channels(&[0.4, 0.001], 0);
        assert_eq!(lines[0], "Úroveň signálu po kanálech:");
        assert_eq!(lines[1], "  kanál 1  v pořádku (špička -8 dB)  ← mikrofon");
        assert_eq!(lines[2], "  kanál 2  ticho (špička -60 dB)");
        // A mono device keeps the single line.
        assert_eq!(
            describe_channels(&[0.5], 0),
            vec!["Úroveň signálu: v pořádku (špička -6 dB)"]
        );
    }

    #[test]
    fn advice_points_to_the_channel_with_the_signal() {
        let advice = channel_advice(&[0.001, 0.3], 0, None);
        assert_eq!(
            advice,
            vec![
                "Signál je na kanálu 2. Jestli tam máš mikrofon, nastav v mistni.toml: vstup_kanal = 2"
            ]
        );
        // A good microphone channel needs no advice.
        assert!(channel_advice(&[0.3, 0.001], 0, None).is_empty());
    }

    #[test]
    fn advice_for_weak_clipped_and_missing_channels() {
        let weak = channel_advice(&[0.02, 0.0005], 0, None);
        assert_eq!(weak.len(), 1);
        assert!(weak[0].starts_with("Signál je slabý."), "{weak:?}");
        assert!(weak[0].contains("XLR"), "{weak:?}");
        let clipped = channel_advice(&[1.0, 0.0], 0, None);
        assert!(clipped[0].contains("přebuzený"), "{clipped:?}");
        let missing = channel_advice(&[0.3], 0, Some((2, 1)));
        assert_eq!(
            missing,
            vec![
                "V mistni.toml je vstup_kanal = 3, ale zařízení má jen 1 kanál. Používám kanál 1."
            ]
        );
    }

    #[test]
    fn default_device_name_from_wpctl() {
        let inspect = "id 56, type PipeWire:Interface:Node\n    audio.channels = \"2\"\n  * node.description = \"AudioBox GO Analog Stereo\"\n  * node.name = \"alsa_input.usb-PreSonus_AudioBox_GO\"\n";
        assert_eq!(
            wpctl_device_name(inspect).as_deref(),
            Some("AudioBox GO Analog Stereo")
        );
        let only_name = "  * node.name = \"audiobox-out\"\n";
        assert_eq!(
            wpctl_device_name(only_name).as_deref(),
            Some("audiobox-out")
        );
        assert_eq!(wpctl_device_name("nic"), None);
    }

    #[test]
    fn peak_descriptions() {
        assert_eq!(describe_peak(0.0), "ticho");
        assert_eq!(describe_peak(0.5), "v pořádku (špička -6 dB)");
    }
}
