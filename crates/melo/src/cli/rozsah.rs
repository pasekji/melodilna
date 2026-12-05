//! `melo rozsah`: measures the comfortable voice range and saves it.

use super::Context;
use crate::mic::Mic;
use anyhow::{Result, anyhow, bail};
use melodilna_core::audio::pitch::{PitchTracker, longest_note};
use melodilna_core::folder::SETTINGS_FILE;
use melodilna_core::settings::save_voice_range;
use melodilna_core::voice::{VoiceRange, note_name};
use std::io::Write;
use std::time::{Duration, Instant};

/// Seconds of listening for one end of the range.
pub const LISTEN_SECONDS: f32 = 4.0;

/// The two prompts of the measurement.
pub fn prompts() -> [&'static str; 2] {
    [
        tr!(
            "Zazpívej nejnižší tón, který pohodlně udržíš, na „a“ nebo brumendo.",
            "Sing the lowest note you can hold comfortably, on “ah” or humming."
        ),
        tr!(
            "Teď nejvyšší tón, který pohodlně udržíš, bez tlačení.",
            "Now the highest note you can hold comfortably, without pushing."
        ),
    ]
}

/// The range in words for the user: the big word and the small names.
pub fn describe(range: &VoiceRange) -> (String, String) {
    (
        trf!(
            "tvůj pohodlný rozsah: {}",
            "your comfortable range: {}",
            range.width_words()
        ),
        trf!("rozsah · {}", "range · {}", range.names()),
    )
}

/// Listens for `LISTEN_SECONDS` and returns the longest sung note (MIDI).
fn listen(mic: &mut Mic) -> Result<Option<f32>> {
    let mut tracker = PitchTracker::new(mic.sample_rate());
    let mut frames = Vec::new();
    let _ = mic.take();
    let start = Instant::now();
    while start.elapsed().as_secs_f32() < LISTEN_SECONDS {
        std::thread::sleep(Duration::from_millis(80));
        let new = tracker.push(&mic.take());
        if let Some(midi) = new.iter().rev().find_map(|f| f.judged_midi()) {
            print!(
                "\r  {} {:<5}",
                tr!("slyším", "hearing"),
                note_name(midi.round().clamp(0.0, 127.0) as u8)
            );
            let _ = std::io::stdout().flush();
        }
        frames.extend(new);
    }
    println!();
    if mic.is_silent_zero() {
        bail!("{}", Mic::permission_hint());
    }
    Ok(longest_note(&frames).map(|n| n.midi))
}

fn wait_for_enter() -> Result<()> {
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    Ok(())
}

pub fn run() -> Result<()> {
    let context = Context::load();
    let library = super::pisne::open_library(&context)?;
    let mut mic = Mic::open(&context.local.zvuk).map_err(|e| {
        anyhow!(
            "{}",
            trf!(
                "Mikrofon nejde otevřít. {e}",
                "The microphone can't be opened. {e}"
            )
        )
    })?;
    println!(
        "{}",
        tr!(
            "Měření rozsahu hlasu. Zpívej potichu a pohodlně, nejde o výkon.",
            "Measuring your voice range. Sing softly and comfortably, it's not a performance."
        )
    );
    let mut ends = Vec::new();
    for (i, prompt) in prompts().iter().enumerate() {
        println!();
        println!("{}/2  {prompt}", i + 1);
        print!(
            "     {} ",
            tr!(
                "Enter spustí poslech na čtyři sekundy.",
                "Enter starts listening for four seconds."
            )
        );
        std::io::stdout().flush()?;
        wait_for_enter()?;
        match listen(&mut mic)? {
            Some(midi) => {
                println!(
                    "  {} {}",
                    tr!("změřeno:", "measured:"),
                    note_name(midi.round() as u8)
                );
                ends.push(midi);
            }
            None if mic.is_weak() => bail!("{}", crate::mic::weak_hint()),
            None => bail!(
                "{}",
                tr!(
                    "Žádný držený tón jsem neslyšel. Zkus to znovu o kousek hlasitěji a tón chvíli drž.",
                    "I didn't hear a held note. Try again a bit louder and hold the note for a while."
                )
            ),
        }
    }
    let Some(range) = VoiceRange::from_measured(ends[0], ends[1]) else {
        bail!(
            "{}",
            tr!(
                "Oba tóny jsou skoro stejně vysoko. Zkus to znovu: dole níž, nahoře výš.",
                "Both notes are almost the same height. Try again: lower at the bottom, higher at the top."
            )
        );
    };
    save_voice_range(&library.root.join(SETTINGS_FILE), range.low, range.high)?;
    let (big, small) = describe(&range);
    println!();
    println!("{big}");
    println!("  {small}");
    println!(
        "{}",
        tr!(
            "Uloženo do melodilna.toml. Ozvěna i průvodce ho použijí.",
            "Saved in melodilna.toml. Echo and the guide will use it."
        )
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_in_words() {
        let (big, small) = describe(&VoiceRange { low: 45, high: 64 });
        assert_eq!(big, "tvůj pohodlný rozsah: široký");
        assert_eq!(small, "rozsah · A2 až E4");
    }
}
