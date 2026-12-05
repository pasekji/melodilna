//! Optional SoundFont playback through rustysynth.
//!
//! When the user drops an `.sf2` file into `zvuky/`, the accompaniment uses it
//! instead of the built-in synthesizer. Loading happens off the audio thread;
//! rendering uses buffers allocated at load time.

use super::synth::Instrument;
use rustysynth::{SoundFont, Synthesizer, SynthesizerSettings};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// MIDI channel used for the accompaniment.
const CHANNEL: i32 = 0;
/// Largest block rendered at once.
const SCRATCH: usize = 4096;

/// General MIDI program number for an instrument.
fn program(instrument: Instrument) -> i32 {
    match instrument {
        // Acoustic Guitar (steel).
        Instrument::Guitar => 25,
        // Acoustic Grand Piano.
        Instrument::Piano => 0,
    }
}

/// A loaded SoundFont ready to play.
pub struct SoundFontSynth {
    synth: Synthesizer,
    left: Vec<f32>,
    right: Vec<f32>,
    /// Name of the file, for display.
    pub name: String,
}

impl std::fmt::Debug for SoundFontSynth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SoundFontSynth")
            .field("name", &self.name)
            .finish()
    }
}

/// Error while loading a SoundFont.
#[derive(Debug)]
pub enum SoundFontError {
    Io(String, std::io::Error),
    Invalid(String, String),
}

impl std::fmt::Display for SoundFontError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SoundFontError::Io(path, e) => f.write_str(&crate::trf!(
                "soubor {path} nejde otevřít: {e}",
                "file {path} can't be opened: {e}"
            )),
            SoundFontError::Invalid(path, e) => f.write_str(&crate::trf!(
                "soubor {path} není použitelný SoundFont: {e}",
                "file {path} is not a usable SoundFont: {e}"
            )),
        }
    }
}

impl std::error::Error for SoundFontError {}

impl SoundFontSynth {
    /// Loads a SoundFont file for the given sample rate.
    pub fn load(
        path: &Path,
        sample_rate: u32,
        instrument: Instrument,
    ) -> Result<Self, SoundFontError> {
        let display = path.display().to_string();
        let mut file =
            std::fs::File::open(path).map_err(|e| SoundFontError::Io(display.clone(), e))?;
        let font = SoundFont::new(&mut file)
            .map_err(|e| SoundFontError::Invalid(display.clone(), format!("{e:?}")))?;
        let settings = SynthesizerSettings::new(sample_rate as i32);
        let synth = Synthesizer::new(&Arc::new(font), &settings)
            .map_err(|e| SoundFontError::Invalid(display.clone(), format!("{e:?}")))?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or(display);
        let mut result = SoundFontSynth {
            synth,
            left: vec![0.0; SCRATCH],
            right: vec![0.0; SCRATCH],
            name,
        };
        result.set_instrument(instrument);
        Ok(result)
    }

    pub fn set_instrument(&mut self, instrument: Instrument) {
        self.synth
            .process_midi_message(CHANNEL, 0xC0, program(instrument), 0);
    }

    pub fn note_on(&mut self, midi: u8, velocity: f32) {
        let velocity = (velocity * 127.0).round().clamp(1.0, 127.0) as i32;
        self.synth.note_on(CHANNEL, midi as i32, velocity);
    }

    pub fn note_off(&mut self, midi: u8) {
        self.synth.note_off(CHANNEL, midi as i32);
    }

    pub fn all_notes_off(&mut self) {
        self.synth.note_off_all(false);
    }

    /// Adds the SoundFont output, mixed to mono and scaled by `gain`, to `out`.
    pub fn render_add(&mut self, out: &mut [f32], gain: f32) {
        for chunk in out.chunks_mut(SCRATCH) {
            let n = chunk.len();
            let (left, right) = (&mut self.left[..n], &mut self.right[..n]);
            self.synth.render(left, right);
            for (i, sample) in chunk.iter_mut().enumerate() {
                *sample += 0.5 * gain * (left[i] + right[i]);
            }
        }
    }
}

/// The first `.sf2` file in a folder (alphabetically), if any.
pub fn find_soundfont(folder: &Path) -> Option<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
        .ok()?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| {
            p.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("sf2"))
        })
        .collect();
    files.sort();
    files.into_iter().next()
}

/// Resolves the `zvuk` setting: `vestaveny` never uses a SoundFont, `auto`
/// and `soundfont` use the first `.sf2` file in `folder` when there is one.
pub fn choose_soundfont(folder: &Path, setting: &str) -> Option<PathBuf> {
    match crate::text::fold_diacritics(setting.trim())
        .to_lowercase()
        .as_str()
    {
        "vestaveny" | "builtin" => None,
        _ => find_soundfont(folder),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_sf2_files_only() {
        let dir = tempfile::tempdir().unwrap();
        assert!(find_soundfont(dir.path()).is_none());
        std::fs::write(dir.path().join("readme.txt"), "x").unwrap();
        std::fs::write(dir.path().join("b.SF2"), "x").unwrap();
        std::fs::write(dir.path().join("a.sf2"), "x").unwrap();
        let found = find_soundfont(dir.path()).unwrap();
        assert_eq!(found.file_name().unwrap(), "a.sf2");
        assert!(choose_soundfont(dir.path(), "auto").is_some());
        assert!(choose_soundfont(dir.path(), "vestavěný").is_none());
    }

    #[test]
    fn broken_soundfont_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("broken.sf2");
        std::fs::write(&path, b"not a soundfont").unwrap();
        let err = SoundFontSynth::load(&path, 48_000, Instrument::Guitar).unwrap_err();
        assert!(err.to_string().contains("není použitelný SoundFont"));
    }
}
