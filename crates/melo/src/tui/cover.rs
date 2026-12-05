//! Side A home: the cassette cover with the numbered song list.

use super::app::{App, ScreenA};
use super::overlays::{InputPurpose, InputState, Overlay};
use super::widgets::{self, DASH, word_with_label};
use melodilna_core::audio::sequencer::{Arrangement, PlaySettings, SectionPlan, build_sections};
use melodilna_core::ideas::{IdeaKind, review_due};
use melodilna_core::music::chord::Chord;
use melodilna_core::music::tempo::TempoWord;
use melodilna_core::song::Song;
use melodilna_core::text::{count_songs, plural};
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

/// Chords joined with dashes: "Am ─ F ─ C ─ G".
pub fn chord_chain(chords: &[Chord]) -> String {
    chords
        .iter()
        .map(|c| c.to_string())
        .collect::<Vec<_>>()
        .join(&format!(" {DASH} "))
}

impl App {
    /// Playback settings for a song.
    pub fn song_settings(&self, song: &Song) -> PlaySettings {
        PlaySettings {
            bpm: song.tempo(),
            beats_per_bar: song.beats_per_bar(),
            bars_per_chord: song.bars_per_chord(),
            metronome: self.practice.metronome,
            accompaniment: true,
            instrument: self.practice.instrument,
        }
    }

    /// The whole form of a song, ready to play.
    pub fn song_arrangement(&self, song: &Song) -> (Arrangement, Vec<SectionPlan>) {
        let plan = song.form_plan();
        let arrangement = build_sections(
            &plan,
            &self.song_settings(song),
            self.player.sample_rate,
            false,
        );
        (arrangement, plan)
    }

    /// Plays the form of a song, or stops when something plays.
    pub fn toggle_song(&mut self, song: &Song) {
        if self.is_playing() {
            self.stop();
            return;
        }
        let (arrangement, _) = self.song_arrangement(song);
        self.play_arrangement(arrangement, tr!("píseň", "song"));
    }

    pub fn create_song(&mut self, title: &str) {
        let Some(progression) = self.progressions.first().cloned() else {
            self.error(tr!(
                "Nemám žádný postup, zkontroluj postupy.toml.",
                "I have no progression, check postupy.toml."
            ));
            return;
        };
        let bpm = TempoWord::Medium.default_bpm();
        match self
            .library
            .create_song(title, &progression, bpm, 4, self.today())
        {
            Ok(entry) => {
                self.session.activity(tr!("psaní", "writing"));
                self.session
                    .created(trf!("píseň {}", "song {}", entry.slug));
                self.reload();
                if let Some(index) = self.songs.iter().position(|(_, e)| e.slug == entry.slug) {
                    self.cover_selected = index;
                }
                if let Some(index) = self.songs.iter().position(|(_, e)| e.slug == entry.slug) {
                    self.open_song(index);
                }
                self.note(tr!(
                    "píseň je založená · space ji přehraje, e otevře psaní",
                    "the song is created · space plays it, e opens writing"
                ));
            }
            Err(e) => self.error(&trf!(
                "Píseň se nezaložila: {e}",
                "The song wasn't created: {e}"
            )),
        }
    }

    fn cycle_status(&mut self) {
        let Some((_, entry)) = self.songs.get(self.cover_selected) else {
            return;
        };
        let mut entry = entry.clone();
        let next = entry.song.status().next();
        entry.song.set_status(next, self.today());
        match self.save_entry(&mut entry) {
            Ok(false) => {}
            Ok(true) => {
                let slug = entry.slug.clone();
                self.reload();
                if let Some(i) = self.songs.iter().position(|(_, e)| e.slug == slug) {
                    self.cover_selected = i;
                }
                self.note(&format!("[{}]", next.word()));
            }
            Err(e) => self.error(&trf!(
                "Stav se neuložil: {e}",
                "The state wasn't saved: {e}"
            )),
        }
    }

    pub fn cover_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                self.cover_selected =
                    (self.cover_selected + 1).min(self.songs.len().saturating_sub(1));
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.cover_selected = self.cover_selected.saturating_sub(1);
            }
            KeyCode::Char('n') => {
                self.overlay = Some(Overlay::Input(Box::new(InputState::new(
                    InputPurpose::NewSong,
                    IdeaKind::Title,
                ))));
            }
            KeyCode::Char('s') => self.cycle_status(),
            KeyCode::Enter | KeyCode::Char('l') | KeyCode::Right => {
                if !self.songs.is_empty() {
                    self.open_song(self.cover_selected);
                }
            }
            KeyCode::Char(' ') => {
                if let Some((_, entry)) = self.songs.get(self.cover_selected) {
                    let song = entry.song.clone();
                    self.toggle_song(&song);
                } else if self.is_playing() {
                    self.stop();
                }
            }
            KeyCode::Char('d') => self.open_workshop(),
            KeyCode::Char('p') => self.offer_guide(),
            KeyCode::Char('r') => {
                if self.ideas.is_empty() {
                    self.note(tr!(
                        "na obalu nejsou poznámky k projití",
                        "no notes on the cover to review"
                    ));
                } else {
                    self.review_selected = 0;
                    self.screen_a = ScreenA::Review;
                }
            }
            _ => {}
        }
    }

    pub fn cover_hints(&self) -> Vec<(&'static str, &'static str)> {
        let mut hints = vec![
            ("n", tr!("nová píseň", "new song")),
            ("p", tr!("průvodce", "guide")),
            ("d", tr!("dílna textu", "lyrics workshop")),
        ];
        if !self.songs.is_empty() {
            hints.push(("enter", tr!("otevřít", "open")));
            hints.push(("space", tr!("hrát", "play")));
            hints.push(("s", tr!("stav", "state")));
        }
        if !self.ideas.is_empty() {
            hints.push(("r", tr!("projít poznámky", "review notes")));
        }
        hints
    }

    pub fn draw_cover(&self, frame: &mut Frame, area: Rect) {
        let p = &self.palette;
        let list_rows = (self.songs.len() as u16).clamp(1, area.height.saturating_sub(10).max(1));
        let [head, list, _, reels, _, details, step, _, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(list_rows),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(2),
        ])
        .areas(area);

        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(tr!("  obal · ", "  cover · "), p.muted()),
                Span::styled(count_songs(self.songs.len()), p.base()),
            ]))
            .style(p.base()),
            head,
        );

        if self.songs.is_empty() {
            frame.render_widget(
                Paragraph::new(Line::styled(
                    tr!(
                        "  zatím prázdno · p tě provede první písní, n založí prázdnou",
                        "  empty so far · p guides you through a first song, n makes a blank one"
                    ),
                    p.muted(),
                ))
                .style(p.base()),
                list,
            );
        } else {
            let visible = list.height as usize;
            let first = self
                .cover_selected
                .saturating_sub(visible.saturating_sub(1));
            let lines: Vec<Line> = self
                .songs
                .iter()
                .enumerate()
                .skip(first)
                .take(visible)
                .map(|(i, (number, entry))| {
                    let title = format!("{:<24}", entry.title());
                    let stamp = format!("[{}]", entry.song.status().word());
                    if i == self.cover_selected {
                        let row = format!("  {number:02} {title} {stamp}");
                        let width = list.width as usize;
                        Line::styled(format!("{row:<width$}"), p.inverted())
                    } else {
                        Line::from(vec![
                            Span::styled(format!("  {number:02} "), p.muted()),
                            Span::styled(title, p.base()),
                            Span::styled(format!(" {stamp}"), p.base()),
                        ])
                    }
                })
                .collect();
            frame.render_widget(Paragraph::new(lines).style(p.base()), list);
        }

        frame.render_widget(
            Paragraph::new(widgets::reels(area.width)).style(p.base()),
            reels,
        );

        if let Some((_, entry)) = self.songs.get(self.cover_selected) {
            let song = &entry.song;
            let [chords_area, mood_area, tempo_area] = Layout::horizontal([
                Constraint::Length(24),
                Constraint::Length(20),
                Constraint::Min(10),
            ])
            .areas(details);
            frame.render_widget(
                Paragraph::new(format!("  {}", chord_chain(&song.progression()))).style(p.base()),
                chords_area,
            );
            let key = song.key().map(|k| k.display_name()).unwrap_or_default();
            let mood = song
                .mood()
                .map(|m| melodilna_core::progressions::mood_word(&m).to_string())
                .unwrap_or_else(|| tr!("vlastní", "own").into());
            frame.render_widget(
                Paragraph::new(word_with_label(
                    &mood,
                    &trf!("nálada · {key}", "mood · {key}"),
                    p,
                ))
                .style(p.base()),
                mood_area,
            );
            let bpm = song.tempo();
            frame.render_widget(
                Paragraph::new(word_with_label(
                    TempoWord::from_bpm(bpm).adjective(),
                    &format!("tempo · {bpm} BPM"),
                    p,
                ))
                .style(p.base()),
                tempo_area,
            );
            frame.render_widget(
                Paragraph::new(Line::from(vec![
                    Span::styled(tr!("  další krok: ", "  next step: "), p.muted()),
                    Span::styled(song.next_step(), p.base()),
                ]))
                .style(p.base()),
                step,
            );
        }

        let mut footer_lines = vec![Line::styled(
            format!("  {}", self.library.stats(self.today()).describe()),
            p.muted(),
        )];
        if !self.ideas.is_empty() {
            let count = self.ideas.len();
            let due = if review_due(&self.ideas, self.today()) {
                tr!(
                    " · je čas na týdenní průchod",
                    " · time for the weekly review"
                )
            } else {
                ""
            };
            footer_lines.push(Line::styled(
                trf!(
                    "  na obalu {count} {} k projití{due}",
                    "  {count} {} on the cover to review{due}",
                    tr!(
                        plural(count, "poznámka", "poznámky", "poznámek"),
                        melodilna_core::lang::plural_en(count, "note", "notes")
                    )
                ),
                p.muted(),
            ));
        }
        frame.render_widget(Paragraph::new(footer_lines).style(p.base()), footer);
    }
}
