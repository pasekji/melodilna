//! Turns chords, tempo and bars into a [`Pattern`] with sample-exact events.
//!
//! Every event time is computed from its beat number with integer math, so
//! the positions never drift, however long a song is.

use super::engine::{Event, EventKind, Pattern};
use super::synth::Instrument;
use crate::music::chord::Chord;
use crate::music::shapes::chord_midi_notes;
use crate::music::tempo::{DEFAULT_BPM, clamp_bpm};

/// Tempo and meter, converted to sample positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timing {
    pub bpm: u32,
    pub beats_per_bar: u32,
    pub sample_rate: u32,
}

impl Timing {
    /// Sample position of beat number `beat` (rounded to the nearest sample).
    pub fn beat_sample(&self, beat: u64) -> u64 {
        let bpm = clamp_bpm(self.bpm) as u64;
        (beat * 60 * self.sample_rate as u64 + bpm / 2) / bpm
    }

    /// Length of one beat in seconds.
    pub fn beat_seconds(&self) -> f64 {
        60.0 / clamp_bpm(self.bpm) as f64
    }
}

/// How the accompaniment plays.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaySettings {
    pub bpm: u32,
    /// Beats in a bar ("takt"): 4 unless the user changes it.
    pub beats_per_bar: u32,
    /// Bars each chord lasts.
    pub bars_per_chord: u32,
    pub metronome: bool,
    /// Play chords (off = metronome only).
    pub accompaniment: bool,
    pub instrument: Instrument,
}

impl Default for PlaySettings {
    fn default() -> Self {
        PlaySettings {
            bpm: DEFAULT_BPM,
            beats_per_bar: 4,
            bars_per_chord: 1,
            metronome: true,
            accompaniment: true,
            instrument: Instrument::Guitar,
        }
    }
}

/// One section of a song form for playback.
#[derive(Debug, Clone, PartialEq)]
pub struct SectionPlan {
    /// Label shown while it plays ("sloka 1").
    pub label: String,
    pub chords: Vec<Chord>,
    /// How many times the progression repeats in this section.
    pub repeats: u32,
}

/// Where a marker points: a chord within a section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarkerInfo {
    pub section: usize,
    /// Index of the chord within the section's progression.
    pub chord: usize,
    /// Pass of the progression within the section (0-based).
    pub pass: u32,
    /// Sample position of the marker.
    pub at: u64,
}

/// A pattern plus what its markers mean.
#[derive(Debug, Clone, PartialEq)]
pub struct Arrangement {
    pub pattern: Pattern,
    pub markers: Vec<MarkerInfo>,
    pub timing: Timing,
    /// Total number of bars.
    pub bars: u64,
}

/// Delay between strings of a strum, in seconds.
fn strum_gap_seconds(instrument: Instrument) -> f32 {
    match instrument {
        Instrument::Guitar => 0.012,
        Instrument::Piano => 0.003,
    }
}

/// Note events for a chord strummed at `at`, lasting `length` samples.
pub fn strum_events(
    chord: &Chord,
    at: u64,
    length: u64,
    instrument: Instrument,
    sample_rate: u32,
) -> Vec<Event> {
    let gap = (strum_gap_seconds(instrument) * sample_rate as f32).round() as u64;
    let notes = chord_midi_notes(chord);
    let count = notes.len().max(1) as f32;
    notes
        .iter()
        .enumerate()
        .map(|(i, &midi)| {
            let offset = gap * i as u64;
            Event {
                at: at + offset,
                kind: EventKind::Note {
                    midi,
                    // Low strings a little stronger, like a downstroke.
                    velocity: 0.8 - 0.2 * (i as f32 / count),
                    duration: length.saturating_sub(offset),
                },
            }
        })
        .collect()
}

/// Builds the pattern for a song form: each section plays its progression
/// `repeats` times; each chord lasts `bars_per_chord` bars and is struck on
/// the first beat of every bar.
pub fn build_sections(
    sections: &[SectionPlan],
    settings: &PlaySettings,
    sample_rate: u32,
    looping: bool,
) -> Arrangement {
    let timing = Timing {
        bpm: clamp_bpm(settings.bpm),
        beats_per_bar: settings.beats_per_bar.clamp(1, 12),
        sample_rate,
    };
    let beats_per_bar = timing.beats_per_bar as u64;
    let bars_per_chord = settings.bars_per_chord.clamp(1, 16) as u64;
    let mut events = Vec::new();
    let mut markers = Vec::new();
    let mut bar: u64 = 0;

    for (section_index, section) in sections.iter().enumerate() {
        // A section without chords still takes one bar, so it is not skipped.
        let chord_slots: Vec<Option<&Chord>> = if section.chords.is_empty() {
            vec![None]
        } else {
            section.chords.iter().map(Some).collect()
        };
        for pass in 0..section.repeats.max(1) {
            for (chord_index, chord) in chord_slots.iter().enumerate() {
                let marker_at = timing.beat_sample(bar * beats_per_bar);
                events.push(Event {
                    at: marker_at,
                    kind: EventKind::Marker(markers.len() as u32),
                });
                markers.push(MarkerInfo {
                    section: section_index,
                    chord: chord_index,
                    pass,
                    at: marker_at,
                });
                for _ in 0..bars_per_chord {
                    let first_beat = bar * beats_per_bar;
                    let start = timing.beat_sample(first_beat);
                    let end = timing.beat_sample(first_beat + beats_per_bar);
                    if settings.accompaniment
                        && let Some(chord) = chord
                    {
                        // Release a moment before the next bar so strums don't smear.
                        let length = (end - start).saturating_sub(sample_rate as u64 / 50);
                        events.extend(strum_events(
                            chord,
                            start,
                            length,
                            settings.instrument,
                            sample_rate,
                        ));
                    }
                    if settings.metronome {
                        for beat in 0..beats_per_bar {
                            events.push(Event {
                                at: timing.beat_sample(first_beat + beat),
                                kind: EventKind::Click { accent: beat == 0 },
                            });
                        }
                    }
                    bar += 1;
                }
            }
        }
    }

    let mut pattern = Pattern {
        events,
        length: timing.beat_sample(bar * beats_per_bar),
        looping,
    };
    pattern.sort();
    Arrangement {
        pattern,
        markers,
        timing,
        bars: bar,
    }
}

/// A looping progression ("smyčka").
pub fn build_loop(chords: &[Chord], settings: &PlaySettings, sample_rate: u32) -> Arrangement {
    let section = SectionPlan {
        label: String::new(),
        chords: chords.to_vec(),
        repeats: 1,
    };
    build_sections(&[section], settings, sample_rate, true)
}

/// A single chord strummed once and left ringing (for previews).
pub fn chord_preview(chord: &Chord, instrument: Instrument, sample_rate: u32) -> Pattern {
    let length = (1.6 * sample_rate as f32) as u64;
    Pattern {
        events: strum_events(chord, 0, length, instrument, sample_rate),
        length,
        looping: false,
    }
}

/// Single notes one after another (for demos), each lasting `note_seconds`.
pub fn note_sequence(
    notes: &[u8],
    note_seconds: f32,
    instrument: Instrument,
    sample_rate: u32,
) -> Pattern {
    let _ = instrument;
    let step = (note_seconds * sample_rate as f32) as u64;
    let events = notes
        .iter()
        .enumerate()
        .map(|(i, &midi)| Event {
            at: step * i as u64,
            kind: EventKind::Note {
                midi,
                velocity: 0.8,
                duration: step.saturating_sub(sample_rate as u64 / 50),
            },
        })
        .collect();
    Pattern {
        events,
        length: step * notes.len() as u64 + sample_rate as u64,
        looping: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::analysis::{estimate_frequency, rms};
    use crate::audio::engine::{Engine, render_pattern};
    use crate::music::chord::parse_chord_list;
    use crate::music::note::midi_to_hz;

    fn metronome_only(bpm: u32, beats_per_bar: u32) -> PlaySettings {
        PlaySettings {
            bpm,
            beats_per_bar,
            accompaniment: false,
            ..PlaySettings::default()
        }
    }

    #[test]
    fn beat_positions_are_exact_integers() {
        let t = Timing {
            bpm: 92,
            beats_per_bar: 4,
            sample_rate: 48_000,
        };
        assert_eq!(t.beat_sample(0), 0);
        // 60 / 92 * 48000 = 31304.35 -> 31304
        assert_eq!(t.beat_sample(1), 31_304);
        assert_eq!(t.beat_sample(92), 2_880_000);
        let t = Timing {
            bpm: 120,
            beats_per_bar: 4,
            sample_rate: 44_100,
        };
        assert_eq!(t.beat_sample(3), 66_150);
    }

    #[test]
    fn loop_length_and_click_layout() {
        let chords = parse_chord_list("Am F C G").unwrap();
        let settings = PlaySettings::default();
        let arrangement = build_loop(&chords, &settings, 48_000);
        let timing = arrangement.timing;
        assert_eq!(arrangement.bars, 4);
        assert_eq!(arrangement.pattern.length, timing.beat_sample(16));
        let clicks = arrangement.pattern.click_positions();
        let expected: Vec<u64> = (0..16).map(|b| timing.beat_sample(b)).collect();
        assert_eq!(clicks, expected);
        let accents = arrangement
            .pattern
            .events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Click { accent: true }))
            .count();
        assert_eq!(accents, 4);
        assert_eq!(arrangement.markers.len(), 4);
        assert_eq!(arrangement.markers[2].at, timing.beat_sample(8));
    }

    #[test]
    fn rendered_metronome_clicks_start_on_exact_samples() {
        for (sr, bpm, beats) in [(48_000, 92, 4), (44_100, 137, 3), (96_000, 60, 4)] {
            let settings = metronome_only(bpm, beats);
            let chords = parse_chord_list("Am F").unwrap();
            let arrangement = build_loop(&chords, &settings, sr);
            let timing = arrangement.timing;
            let mut engine = Engine::new(sr);
            let out = render_pattern(&mut engine, arrangement.pattern, 2, 0.0);
            let total_beats = 2 * 2 * beats as u64;
            for beat in 0..total_beats {
                // The second pass starts exactly at the pattern length.
                let loop_beats = 2 * beats as u64;
                let pass = beat / loop_beats;
                let at = (pass * timing.beat_sample(loop_beats)
                    + timing.beat_sample(beat % loop_beats)) as usize;
                assert_ne!(out[at], 0.0, "sr {sr} beat {beat}: no click at {at}");
                if at > 0 {
                    assert_eq!(out[at - 1], 0.0, "sr {sr} beat {beat}: sound before {at}");
                }
            }
        }
    }

    #[test]
    fn rendered_loop_is_audible_and_not_clipping() {
        let chords = parse_chord_list("Am F C G").unwrap();
        for instrument in [Instrument::Guitar, Instrument::Piano] {
            let settings = PlaySettings {
                instrument,
                ..PlaySettings::default()
            };
            let arrangement = build_loop(&chords, &settings, 48_000);
            let length = arrangement.pattern.length as usize;
            let mut engine = Engine::new(48_000);
            engine.handle(crate::audio::engine::Command::SetInstrument(instrument));
            let out = render_pattern(&mut engine, arrangement.pattern, 1, 1.0);
            assert_eq!(out.len(), length + 48_000);
            let loudness = rms(&out[..length]);
            assert!(loudness > 0.02, "{instrument:?} too quiet: {loudness}");
            let peak = out.iter().fold(0.0_f32, |a, s| a.max(s.abs()));
            assert!(peak < 0.99, "{instrument:?} clips: {peak}");
            // Every bar has sound.
            let bar = length / 4;
            for b in 0..4 {
                assert!(rms(&out[b * bar..(b + 1) * bar]) > 0.01);
            }
        }
    }

    #[test]
    fn chord_notes_have_correct_pitch() {
        // A single note of the accompaniment at the right frequency.
        let sr = 48_000;
        let pattern = note_sequence(&[57], 1.0, Instrument::Guitar, sr);
        let mut engine = Engine::new(sr);
        let out = render_pattern(&mut engine, pattern, 1, 0.0);
        let freq = estimate_frequency(&out[4_800..16_800], sr);
        let cents = 1200.0 * (freq / midi_to_hz(57.0)).log2();
        assert!(cents.abs() < 5.0, "{freq}");
    }

    #[test]
    fn strum_starts_on_the_bar() {
        let sr = 48_000;
        let chords = parse_chord_list("E").unwrap();
        let settings = PlaySettings {
            metronome: false,
            ..PlaySettings::default()
        };
        let arrangement = build_loop(&chords, &settings, sr);
        let notes: Vec<u64> = arrangement
            .pattern
            .events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Note { .. }))
            .map(|e| e.at)
            .collect();
        assert_eq!(notes.len(), 6);
        assert_eq!(notes[0], 0);
        assert_eq!(notes[5], 5 * 576);
    }

    #[test]
    fn form_with_sections_and_repeats() {
        let verse = SectionPlan {
            label: "sloka".into(),
            chords: parse_chord_list("Am F C G").unwrap(),
            repeats: 2,
        };
        let chorus = SectionPlan {
            label: "refrén".into(),
            chords: parse_chord_list("C G").unwrap(),
            repeats: 1,
        };
        let empty = SectionPlan {
            label: "outro".into(),
            chords: vec![],
            repeats: 1,
        };
        let settings = PlaySettings {
            bars_per_chord: 2,
            ..PlaySettings::default()
        };
        let arrangement = build_sections(&[verse, chorus, empty], &settings, 48_000, false);
        // (4 chords * 2 passes + 2 chords) * 2 bars + 1 empty bar * 2 bars
        assert_eq!(arrangement.bars, 22);
        assert_eq!(arrangement.markers.len(), 11);
        assert_eq!(arrangement.markers[8].section, 1);
        assert_eq!(arrangement.markers[4].pass, 1);
        assert_eq!(arrangement.markers[10].section, 2);
        assert!(!arrangement.pattern.looping);
    }
}
