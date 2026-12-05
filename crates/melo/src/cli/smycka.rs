//! `melo smycka`: play a chord loop from the shell, or render it to WAV.

use super::Context;
use anyhow::{Result, bail};
use melodilna_core::audio::engine::{Command, Engine, render_pattern};
use melodilna_core::audio::sequencer::{Arrangement, PlaySettings, SectionPlan, build_sections};
use melodilna_core::audio::soundfont::SoundFontSynth;
use melodilna_core::audio::synth::Instrument;
use melodilna_core::audio::wav::write_wav;
use melodilna_core::music::chord::{Chord, parse_chord_list};
use melodilna_core::music::tempo::{TempoWord, clamp_bpm};
use melodilna_core::progressions::{self, Progression};
use std::path::{Path, PathBuf};

/// Sample rate for rendered files.
pub const FILE_SAMPLE_RATE: u32 = 48_000;

/// Command line options of `melo smycka`.
#[derive(Debug, Clone, Default)]
pub struct Options {
    pub chords: Option<String>,
    pub mood: Option<String>,
    pub tempo: Option<String>,
    pub beats_per_bar: Option<u32>,
    pub bars_per_chord: Option<u32>,
    pub instrument: Option<String>,
    pub no_metronome: bool,
    pub wav: Option<PathBuf>,
    pub times: Option<u32>,
    /// Play the whole form of this song instead of a loop.
    pub song: Option<String>,
}

/// Parses a tempo given as a word ("stredne") or a number ("92").
pub fn parse_tempo(text: &str) -> Result<u32> {
    if let Some(word) = TempoWord::parse(text) {
        return Ok(word.default_bpm());
    }
    match text.trim().parse::<u32>() {
        Ok(bpm) => Ok(clamp_bpm(bpm)),
        Err(_) => bail!(
            "{}",
            trf!(
                "Tempo „{text}“ neznám. Napiš pomalu, stredne, rychle nebo číslo.",
                "I don't know the tempo “{text}”. Write slow, medium, fast or a number."
            )
        ),
    }
}

/// What will play: a loop (one section, repeated) or a song form.
pub struct LoopChoice {
    pub label: String,
    pub sections: Vec<SectionPlan>,
    pub settings: PlaySettings,
    /// Loops repeat until stopped; a song form plays once.
    pub looping: bool,
}

impl LoopChoice {
    /// Builds the pattern for a sample rate.
    pub fn arrangement(&self, sample_rate: u32) -> Arrangement {
        build_sections(&self.sections, &self.settings, sample_rate, self.looping)
    }
}

fn instrument_option(options: &Options, context: &Context) -> Result<Instrument> {
    match &options.instrument {
        Some(text) => match Instrument::parse(text) {
            Some(i) => Ok(i),
            None => bail!(
                "{}",
                trf!(
                    "Nástroj „{text}“ neznám. Zvol kytara nebo piano.",
                    "I don't know the instrument “{text}”. Choose guitar or piano."
                )
            ),
        },
        None => Ok(Instrument::parse(&context.settings.doprovod.nastroj).unwrap_or_default()),
    }
}

/// The whole form of a song from the library.
fn choose_song(query: &str, options: &Options, context: &Context) -> Result<LoopChoice> {
    let library = super::pisne::open_library(context)?;
    let Some(entry) = library.find_song(query) else {
        bail!(
            "{}",
            trf!(
                "Píseň „{query}“ nemám. Seznam ukáže melo pisne.",
                "I don't have the song “{query}”. melo songs shows the list."
            )
        );
    };
    let song = &entry.song;
    let bpm = match &options.tempo {
        Some(text) => parse_tempo(text)?,
        None => song.tempo(),
    };
    let settings = PlaySettings {
        bpm,
        beats_per_bar: options
            .beats_per_bar
            .unwrap_or(song.beats_per_bar())
            .clamp(1, 12),
        bars_per_chord: options
            .bars_per_chord
            .unwrap_or(song.bars_per_chord())
            .clamp(1, 16),
        metronome: context.settings.doprovod.metronom && !options.no_metronome,
        accompaniment: true,
        instrument: instrument_option(options, context)?,
    };
    Ok(LoopChoice {
        label: entry.title(),
        sections: song.form_plan(),
        settings,
        looping: false,
    })
}

/// Turns the options into chords and settings.
pub fn choose(options: &Options, context: &Context) -> Result<LoopChoice> {
    if let Some(query) = &options.song {
        return choose_song(query, options, context);
    }
    let list: Vec<Progression> = context.progressions();
    let (label, chords) = if let Some(text) = &options.chords {
        match parse_chord_list(text) {
            Ok(chords) if !chords.is_empty() => {
                let label = progressions::find_by_chords(
                    &list,
                    &chords.iter().map(|c| c.to_string()).collect::<Vec<_>>(),
                )
                .map(|p| p.mood().to_string())
                .unwrap_or_else(|| tr!("vlastní postup", "own progression").to_string());
                (label, chords)
            }
            Ok(_) => bail!("{}", tr!("Postup je prázdný.", "The progression is empty.")),
            Err(word) => bail!(
                "{}",
                trf!(
                    "„{word}“ není akord. Akordy se píšou anglicky, třeba Am F C G.",
                    "“{word}” is not a chord. Chords use English names, like Am F C G."
                )
            ),
        }
    } else if let Some(mood) = &options.mood {
        match progressions::find_by_mood(&list, mood) {
            Some(p) => (p.mood().to_string(), p.chords()),
            None => {
                let moods: Vec<&str> = list.iter().map(|p| p.mood()).collect();
                bail!(
                    "{}",
                    trf!(
                        "Náladu „{mood}“ nemám. Vyber si: {}.",
                        "I don't have the mood “{mood}”. Choose from: {}.",
                        moods.join(", ")
                    )
                );
            }
        }
    } else {
        let first = list
            .first()
            .cloned()
            .unwrap_or_else(|| progressions::builtin()[0].clone());
        (first.mood().to_string(), first.chords())
    };

    let defaults = &context.settings.doprovod;
    let instrument = instrument_option(options, context)?;
    let bpm = match &options.tempo {
        Some(text) => parse_tempo(text)?,
        None => TempoWord::Medium.default_bpm(),
    };
    let settings = PlaySettings {
        bpm,
        beats_per_bar: options.beats_per_bar.unwrap_or(4).clamp(1, 12),
        bars_per_chord: options.bars_per_chord.unwrap_or(1).clamp(1, 16),
        metronome: defaults.metronom && !options.no_metronome,
        accompaniment: true,
        instrument,
    };
    Ok(LoopChoice {
        label,
        sections: vec![SectionPlan {
            label: String::new(),
            chords,
            repeats: 1,
        }],
        settings,
        looping: true,
    })
}

fn chord_names(chords: &[Chord]) -> String {
    chords
        .iter()
        .map(|c| c.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

/// One-line description of a loop.
pub fn describe(choice: &LoopChoice) -> String {
    let chords = if choice.looping {
        chord_names(&choice.sections[0].chords)
    } else {
        choice
            .sections
            .iter()
            .map(|s| format!("{} ({} ×{})", s.label, chord_names(&s.chords), s.repeats))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let word = TempoWord::from_bpm(choice.settings.bpm);
    let metronome = if choice.settings.metronome {
        tr!("s metronomem", "with metronome")
    } else {
        tr!("bez metronomu", "no metronome")
    };
    trf!(
        "{} · {} · {} ({} BPM) · {} doby v taktu · {} · {}",
        "{} · {} · {} ({} BPM) · {} beats per bar · {} · {}",
        choice.label,
        chords,
        word.adjective(),
        choice.settings.bpm,
        choice.settings.beats_per_bar,
        choice.settings.instrument.word(),
        metronome
    )
}

/// Renders the loop `times` times plus a short tail into a WAV file.
pub fn render_to_file(
    arrangement: Arrangement,
    instrument: Instrument,
    soundfont: Option<&Path>,
    times: u32,
    path: &Path,
) -> Result<f32> {
    let mut engine = Engine::new(FILE_SAMPLE_RATE);
    engine.handle(Command::SetInstrument(instrument));
    if let Some(sf_path) = soundfont {
        let sf = SoundFontSynth::load(sf_path, FILE_SAMPLE_RATE, instrument)?;
        engine.handle(Command::SetSoundFont(Some(Box::new(sf))));
    }
    let samples = render_pattern(&mut engine, arrangement.pattern, times, 1.5);
    write_wav(path, &samples, FILE_SAMPLE_RATE)?;
    Ok(samples.len() as f32 / FILE_SAMPLE_RATE as f32)
}

pub fn run(options: &Options) -> Result<()> {
    let context = Context::load();
    let choice = choose(options, &context)?;
    let soundfont = context.soundfont();
    if let Some(path) = &options.wav {
        let arrangement = choice.arrangement(FILE_SAMPLE_RATE);
        let default_times = if choice.looping { 2 } else { 1 };
        let times = options.times.unwrap_or(default_times).max(1);
        let seconds = render_to_file(
            arrangement,
            choice.settings.instrument,
            soundfont.as_deref(),
            times,
            path,
        )?;
        println!("{}", describe(&choice));
        println!(
            "{}",
            trf!(
                "Nahrávka {times}× dokola ({seconds:.0} s) je uložená v {}.",
                "The recording, {times}× round ({seconds:.0} s), is saved in {}.",
                path.display()
            )
        );
        return Ok(());
    }
    play_on_device(&choice, &context, soundfont, options.times)
}

#[cfg(feature = "device")]
fn play_on_device(
    choice: &LoopChoice,
    context: &Context,
    soundfont: Option<PathBuf>,
    times: Option<u32>,
) -> Result<()> {
    use crate::player::{Player, SoundChoice};
    use std::io::Write;
    use std::sync::mpsc;
    use std::time::Duration;

    let sound = SoundChoice {
        instrument: choice.settings.instrument,
        soundfont,
    };
    let mut player = Player::open(&context.local.zvuk, &sound);
    if !player.has_sound() {
        bail!(
            "{}",
            trf!(
                "Zvuk nejde přehrát. {} Smyčku můžeš uložit do souboru: melo loop --wav loop.wav",
                "Sound can't play. {} You can save the loop to a file: melo loop --wav loop.wav",
                player.problem.clone().unwrap_or_default()
            )
        );
    }
    if let Some(problem) = &player.problem {
        println!(
            "{}",
            trf!(
                "Pozor: {problem} Hraje vestavěný zvuk.",
                "Note: {problem} Playing the built-in sound."
            )
        );
    }
    let arrangement = choice.arrangement(player.sample_rate);
    let loop_samples = arrangement.pattern.length;
    let markers = arrangement.markers.clone();
    player.play(arrangement.pattern);
    println!("{}", describe(choice));
    let sound_name = match &player.soundfont_name {
        Some(name) => format!("SoundFont {name}"),
        None => tr!("vestavěný zvuk", "built-in sound").to_string(),
    };
    println!(
        "{}",
        trf!(
            "Zařízení {} · {sound_name}",
            "Device {} · {sound_name}",
            player.device_name.clone().unwrap_or_default()
        )
    );
    match times {
        Some(n) => println!(
            "{}",
            trf!("PLAY · hraje {n}× dokola.", "PLAY · plays {n}× round.")
        ),
        None => println!("{}", tr!("PLAY · Enter zastaví.", "PLAY · Enter stops.")),
    }

    let (stop_tx, stop_rx) = mpsc::channel();
    if times.is_none() {
        std::thread::spawn(move || {
            let mut line = String::new();
            let _ = std::io::stdin().read_line(&mut line);
            let _ = stop_tx.send(());
        });
    }
    let total = times.map(|n| n as u64 * loop_samples);
    let mut last_marker = None;
    loop {
        if stop_rx.try_recv().is_ok() {
            break;
        }
        let Some(status) = player.status() else { break };
        if !status.is_playing() {
            break;
        }
        let played = status.loops() as u64 * loop_samples + status.position();
        if total.is_some_and(|t| played >= t) {
            break;
        }
        let marker = status.marker();
        if marker != last_marker
            && let Some(index) = marker
            && let Some(info) = markers.get(index as usize)
        {
            let section = &choice.sections[info.section];
            let chord = section
                .chords
                .get(info.chord)
                .map(|c| c.to_string())
                .unwrap_or_default();
            print!("\r  {:<14} {:<6}", section.label, chord);
            let _ = std::io::stdout().flush();
            last_marker = marker;
        }
        player.tick();
        std::thread::sleep(Duration::from_millis(30));
    }
    player.stop();
    std::thread::sleep(Duration::from_millis(300));
    println!("\r{:<24}", "STOP");
    Ok(())
}

#[cfg(not(feature = "device"))]
fn play_on_device(
    _choice: &LoopChoice,
    _context: &Context,
    _soundfont: Option<PathBuf>,
    _times: Option<u32>,
) -> Result<()> {
    bail!(
        "{}",
        tr!(
            "Tahle verze je sestavená bez zvukového zařízení. Smyčku ulož do souboru: melo loop --wav loop.wav",
            "This build has no audio device support. Save the loop to a file: melo loop --wav loop.wav"
        )
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_play_the_first_progression_at_medium_tempo() {
        let context = Context::default();
        let choice = choose(&Options::default(), &context).unwrap();
        assert_eq!(choice.label, "melancholická");
        assert_eq!(choice.settings.bpm, 92);
        assert_eq!(choice.settings.beats_per_bar, 4);
        assert!(choice.settings.metronome);
        assert!(describe(&choice).contains("Am F C G"));
    }

    #[test]
    fn options_are_parsed() {
        let context = Context::default();
        let options = Options {
            mood: Some("temna".into()),
            tempo: Some("pomalu".into()),
            beats_per_bar: Some(3),
            instrument: Some("piano".into()),
            no_metronome: true,
            ..Options::default()
        };
        let choice = choose(&options, &context).unwrap();
        assert_eq!(choice.label, "temná");
        assert_eq!(choice.settings.bpm, 70);
        assert_eq!(choice.settings.beats_per_bar, 3);
        assert_eq!(choice.settings.instrument, Instrument::Piano);
        assert!(!choice.settings.metronome);

        let custom = Options {
            chords: Some("C G Am F".into()),
            tempo: Some("120".into()),
            ..Options::default()
        };
        let choice = choose(&custom, &context).unwrap();
        assert_eq!(choice.label, "otevřená");
        assert_eq!(choice.settings.bpm, 120);

        let bad = Options {
            mood: Some("veselá".into()),
            ..Options::default()
        };
        assert!(choose(&bad, &context).is_err());
    }

    #[test]
    fn renders_a_wav_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("smycka.wav");
        let context = Context::default();
        let choice = choose(&Options::default(), &context).unwrap();
        let arrangement = choice.arrangement(FILE_SAMPLE_RATE);
        let seconds = render_to_file(arrangement, Instrument::Guitar, None, 1, &path).unwrap();
        // Four bars of 4/4 at 92 BPM is about 10.4 s, plus 1.5 s of tail.
        assert!((seconds - 11.93).abs() < 0.05, "{seconds}");
        let data = melodilna_core::audio::wav::read_wav(&path).unwrap();
        assert!(melodilna_core::audio::analysis::rms(&data.samples) > 0.01);
    }
}
