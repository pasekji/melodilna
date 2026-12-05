//! Side B: the chord loop with metronome.

use super::app::App;
use super::widgets::{DASH, word_with_label};
use melodilna_core::audio::sequencer::{PlaySettings, build_loop};
use melodilna_core::music::chord::Chord;
use melodilna_core::music::shapes::shape_for;
use melodilna_core::music::tab::render_tab;
use melodilna_core::music::tempo::TempoWord;
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

/// Beats per bar offered by the `b` key.
const BEAT_CHOICES: [u32; 3] = [4, 3, 2];
/// Bars per chord offered by the `d` key.
const BAR_CHOICES: [u32; 3] = [1, 2, 4];

fn next_in<T: PartialEq + Copy>(choices: &[T], current: T) -> T {
    let index = choices.iter().position(|c| *c == current).unwrap_or(0);
    choices[(index + 1) % choices.len()]
}

impl App {
    /// Chords of the selected progression.
    pub fn practice_chords(&self) -> Vec<Chord> {
        self.progressions
            .get(self.practice.progression)
            .map(|p| p.chords())
            .unwrap_or_default()
    }

    fn practice_settings(&self) -> PlaySettings {
        PlaySettings {
            bpm: self.practice.bpm,
            beats_per_bar: self.practice.beats_per_bar,
            bars_per_chord: self.practice.bars_per_chord,
            metronome: self.practice.metronome,
            accompaniment: true,
            instrument: self.practice.instrument,
        }
    }

    pub fn start_loop(&mut self) {
        let chords = self.practice_chords();
        let arrangement = build_loop(&chords, &self.practice_settings(), self.player.sample_rate);
        if self.player.has_sound() {
            self.session.activity(tr!("smyčka", "loop"));
        }
        self.play_arrangement(arrangement, tr!("smyčka", "loop"));
    }

    /// After a change, a playing loop restarts with the new settings.
    fn loop_changed(&mut self) {
        if self
            .playing
            .as_ref()
            .is_some_and(|p| p.what == tr!("smyčka", "loop"))
        {
            self.start_loop();
        }
    }

    pub fn loop_key(&mut self, key: KeyEvent) {
        let count = self.progressions.len().max(1);
        match key.code {
            KeyCode::Char(' ') => {
                if self.is_playing() {
                    self.stop();
                } else {
                    self.start_loop();
                }
            }
            KeyCode::Right | KeyCode::Char('l') => {
                self.practice.progression = (self.practice.progression + 1) % count;
                self.loop_changed();
            }
            KeyCode::Left | KeyCode::Char('h') => {
                self.practice.progression = (self.practice.progression + count - 1) % count;
                self.loop_changed();
            }
            KeyCode::Char('t') => {
                let seconds = self.started.elapsed().as_secs_f64();
                match self.practice.tap.tap(seconds) {
                    Some(bpm) => {
                        self.practice.bpm = bpm;
                        self.loop_changed();
                    }
                    None => self.note(tr!("ťukej t do rytmu dál", "keep tapping t to the beat")),
                }
            }
            KeyCode::Char('r') => {
                let current = TempoWord::from_bpm(self.practice.bpm);
                let next = next_in(&TempoWord::ALL, current);
                self.practice.bpm = next.default_bpm();
                self.loop_changed();
            }
            KeyCode::Char('b') => {
                self.practice.beats_per_bar = next_in(&BEAT_CHOICES, self.practice.beats_per_bar);
                self.loop_changed();
            }
            KeyCode::Char('d') => {
                self.practice.bars_per_chord = next_in(&BAR_CHOICES, self.practice.bars_per_chord);
                self.loop_changed();
            }
            KeyCode::Char('i') => {
                self.practice.instrument = self.practice.instrument.toggled();
                self.player.set_instrument(self.practice.instrument);
            }
            KeyCode::Char('m') => {
                self.practice.metronome = !self.practice.metronome;
                self.loop_changed();
            }
            _ => {}
        }
    }

    pub fn loop_hints(&self) -> Vec<(&'static str, &'static str)> {
        vec![
            ("2", tr!("akordy", "chords")),
            ("space", tr!("hrát", "play")),
            ("← →", tr!("nálada", "mood")),
            ("t", tr!("ťukat tempo", "tap tempo")),
            ("r", "tempo"),
            ("b", tr!("takt", "bar")),
            ("i", tr!("nástroj", "instrument")),
            ("m", tr!("metronom", "metronome")),
        ]
    }

    /// The chord chain with the playing chord inverted.
    pub fn chain_line(&self, chords: &[Chord], active: Option<usize>) -> Line<'static> {
        let p = &self.palette;
        let mut spans = vec![Span::raw("  ")];
        for (i, chord) in chords.iter().enumerate() {
            if i > 0 {
                spans.push(Span::styled(format!(" {DASH} "), p.muted()));
            }
            let style = if Some(i) == active {
                p.inverted()
            } else {
                p.strong()
            };
            spans.push(Span::styled(chord.to_string(), style));
        }
        Line::from(spans)
    }

    pub fn draw_loop(&self, frame: &mut Frame, area: Rect) {
        let p = &self.palette;
        let Some(progression) = self.progressions.get(self.practice.progression) else {
            return;
        };
        let chords = progression.chords();
        let [head, _, words, _, chain, _, tab, description] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(7),
            Constraint::Min(0),
        ])
        .areas(area);
        let mut tabs = self.side_b_tabs();
        tabs.spans.push(Span::styled(
            trf!(
                "      postup {} z {}",
                "      progression {} of {}",
                self.practice.progression + 1,
                self.progressions.len()
            ),
            p.muted(),
        ));
        frame.render_widget(Paragraph::new(tabs).style(p.base()), head);

        let columns = Layout::horizontal([
            Constraint::Length(20),
            Constraint::Length(16),
            Constraint::Length(9),
            Constraint::Length(12),
            Constraint::Length(11),
            Constraint::Min(0),
        ])
        .split(words);
        let key = progression
            .key()
            .map(|k| k.display_name())
            .unwrap_or_default();
        let bpm = self.practice.bpm;
        let bars = match self.practice.bars_per_chord {
            1 => tr!("1 takt", "1 bar").to_string(),
            n => trf!("{n} takty", "{n} bars"),
        };
        let cells = [
            (
                format!("  {}", progression.mood()),
                trf!("  nálada · {key}", "  mood · {key}"),
            ),
            (
                TempoWord::from_bpm(bpm).adjective().to_string(),
                format!("tempo · {bpm} BPM"),
            ),
            (
                trf!("{} doby", "{} beats", self.practice.beats_per_bar),
                tr!("takt", "bar").to_string(),
            ),
            (bars, tr!("akord trvá", "chord lasts").to_string()),
            (
                self.practice.instrument.word().to_string(),
                tr!("nástroj", "instrument").to_string(),
            ),
            (
                if self.practice.metronome {
                    tr!("zapnutý", "on").to_string()
                } else {
                    tr!("vypnutý", "off").to_string()
                },
                tr!("metronom", "metronome").to_string(),
            ),
        ];
        for (cell, (word, label)) in columns.iter().zip(cells) {
            frame.render_widget(
                Paragraph::new(word_with_label(&word, &label, p)).style(p.base()),
                *cell,
            );
        }

        let active = self.current_marker().map(|m| m.chord);
        frame.render_widget(
            Paragraph::new(self.chain_line(&chords, active)).style(p.base()),
            chain,
        );

        let tab_columns: Vec<_> = chords
            .iter()
            .filter_map(|c| shape_for(c).map(|s| (c.to_string(), s)))
            .collect();
        let tab_lines: Vec<Line> = render_tab(&tab_columns)
            .into_iter()
            .map(|l| Line::styled(format!("  {l}"), p.base()))
            .collect();
        frame.render_widget(Paragraph::new(tab_lines).style(p.base()), tab);

        let mut info = vec![Line::styled(
            format!("  {}", progression.description()),
            p.muted(),
        )];
        if self.practice.tap.count() > 0 {
            info.push(Line::styled(
                trf!("  ťuknuto {}×", "  tapped {}×", self.practice.tap.count()),
                p.muted(),
            ));
        }
        frame.render_widget(Paragraph::new(info).style(p.base()), description);
    }
}
