//! Boxes drawn over a screen: help, a one-line text input and a list picker.

use super::app::App;
use super::widgets::{centered, popup};
use melodilna_core::glossary::{self, TERMS};
use melodilna_core::ideas::IdeaKind;
use melodilna_core::music::chord::Chord;
use melodilna_core::music::shapes::{difficulty_of, shape_for};
use melodilna_core::music::tab::render_tab;
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Layout};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui_textarea::TextArea;

/// Where the written guide to the first song lives (in the repository).
/// The written guide to the first song, in the language of the interface.
pub fn guide_doc() -> &'static str {
    tr!("docs/navod.md", "docs/guide.md")
}

/// An open overlay.
pub enum Overlay {
    Help(HelpState),
    Input(Box<InputState>),
    Picker(PickerState),
    Builder(BuilderState),
}

/// Building a custom progression from chords that fit the song.
#[derive(Debug, Clone)]
pub struct BuilderState {
    /// Chords that fit, easiest first.
    pub candidates: Vec<Chord>,
    pub selected: usize,
    /// The progression so far.
    pub built: Vec<Chord>,
    /// Section that gets the progression.
    pub section: usize,
}

/// Help: keys of the screen and the glossary.
#[derive(Debug, Default, Clone)]
pub struct HelpState {
    pub selected: usize,
}

/// What a text input is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputPurpose {
    /// A note on the cover (captured idea).
    Capture,
    /// Title of a new song.
    NewSong,
    /// Title of a new song made with the guide.
    GuideSong,
}

/// A one-line text input.
pub struct InputState {
    pub purpose: InputPurpose,
    pub area: TextArea<'static>,
    /// Kind of idea (only for capture).
    pub kind: IdeaKind,
}

impl InputState {
    pub fn new(purpose: InputPurpose, kind: IdeaKind) -> Self {
        let mut area = TextArea::default();
        area.set_cursor_line_style(ratatui::style::Style::default());
        let placeholder = match purpose {
            InputPurpose::Capture => tr!("piš, enter uloží", "write, enter saves"),
            InputPurpose::NewSong | InputPurpose::GuideSong => {
                tr!("název, klidně pracovní", "a title, a working one is fine")
            }
        };
        area.set_placeholder_text(placeholder);
        InputState {
            purpose,
            area,
            kind,
        }
    }

    pub fn text(&self) -> String {
        self.area.lines().join(" ")
    }
}

/// What a picker chooses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickerPurpose {
    /// Song for the open idea with this index.
    AssignIdea(usize),
    /// Progression for a section of the open song.
    SectionProgression(usize),
    /// Kind of a new section, added after this section.
    AddSection(usize),
    /// Song that gets the marked workshop lines.
    LinesToSong,
    /// Continue one of the guides in progress, or (last item) start a new one.
    GuideResume(Vec<String>),
}

/// A list to choose one item from.
#[derive(Debug, Clone)]
pub struct PickerState {
    pub title: String,
    /// Label and a muted detail for each item.
    pub items: Vec<(String, String)>,
    pub selected: usize,
    pub purpose: PickerPurpose,
    /// Hint shown at the bottom.
    pub hint: String,
}

impl App {
    pub fn overlay_key(&mut self, overlay: Overlay, key: KeyEvent) {
        match overlay {
            Overlay::Help(state) => self.help_key(state, key),
            Overlay::Input(state) => self.input_key(state, key),
            Overlay::Picker(state) => self.picker_key(state, key),
            Overlay::Builder(state) => self.builder_key(state, key),
        }
    }

    fn builder_key(&mut self, mut state: BuilderState, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                if self
                    .playing
                    .as_ref()
                    .is_some_and(|p| p.what == tr!("postup", "progression"))
                {
                    self.stop();
                }
                return;
            }
            KeyCode::Down | KeyCode::Char('j') => {
                state.selected = (state.selected + 1).min(state.candidates.len().saturating_sub(1));
            }
            KeyCode::Up | KeyCode::Char('k') => state.selected = state.selected.saturating_sub(1),
            KeyCode::Enter => {
                if let Some(chord) = state.candidates.get(state.selected).cloned() {
                    self.play_chord(&chord);
                    if state.built.len() < 8 {
                        state.built.push(chord);
                    }
                }
            }
            KeyCode::Backspace => {
                state.built.pop();
            }
            KeyCode::Char(' ') => {
                if self.is_playing() {
                    self.stop();
                } else if !state.built.is_empty() {
                    self.preview_progression_for_song(&state.built.clone());
                }
            }
            KeyCode::Char('u') if !state.built.is_empty() => {
                self.apply_custom_progression(state.section, &state.built.clone());
                return;
            }
            _ => {}
        }
        self.overlay = Some(Overlay::Builder(state));
    }

    fn help_key(&mut self, mut state: HelpState, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('?') | KeyCode::Char('q') => return,
            KeyCode::Down | KeyCode::Char('j') => {
                state.selected = (state.selected + 1).min(TERMS.len() - 1);
            }
            KeyCode::Up | KeyCode::Char('k') => state.selected = state.selected.saturating_sub(1),
            KeyCode::Char('l') => self.toggle_language(),
            KeyCode::Enter | KeyCode::Char(' ') => {
                let term = &TERMS[state.selected];
                let sound = glossary::demo_sound(
                    term.demo,
                    self.practice.instrument,
                    self.player.sample_rate,
                );
                if self.player.has_sound() {
                    match sound {
                        glossary::DemoSound::Pattern(pattern) => self.play_demo(pattern),
                        glossary::DemoSound::Samples(samples) => self.player.play_clip(samples),
                    }
                } else {
                    self.error(tr!(
                        "Zvuk nehraje, ukázka nejde přehrát.",
                        "No sound, the demo can't play."
                    ));
                }
            }
            _ => {}
        }
        self.overlay = Some(Overlay::Help(state));
    }

    fn input_key(&mut self, mut state: Box<InputState>, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => return,
            KeyCode::Enter => {
                let text = state.text();
                if text.trim().is_empty() {
                    return;
                }
                match state.purpose {
                    InputPurpose::Capture => self.capture(state.kind, &text),
                    InputPurpose::NewSong => self.create_song(&text),
                    InputPurpose::GuideSong => self.start_guide(&text),
                }
                return;
            }
            KeyCode::Up if state.purpose == InputPurpose::Capture => {
                state.kind = state.kind.next().next();
            }
            KeyCode::Down if state.purpose == InputPurpose::Capture => {
                state.kind = state.kind.next();
            }
            _ => {
                state.area.input(key);
            }
        }
        self.overlay = Some(Overlay::Input(state));
    }

    fn picker_key(&mut self, mut state: PickerState, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                if self
                    .playing
                    .as_ref()
                    .is_some_and(|p| p.what == tr!("postup", "progression"))
                {
                    self.stop();
                }
                return;
            }
            KeyCode::Down | KeyCode::Char('j') => {
                state.selected = (state.selected + 1).min(state.items.len().saturating_sub(1));
            }
            KeyCode::Up | KeyCode::Char('k') => state.selected = state.selected.saturating_sub(1),
            KeyCode::Enter => {
                if !state.items.is_empty() {
                    self.picked(&state.purpose, state.selected);
                }
                return;
            }
            KeyCode::Char(' ') => self.picker_preview(&state.purpose, state.selected),
            _ => {}
        }
        self.overlay = Some(Overlay::Picker(state));
    }

    /// Acts on a picked item.
    fn picked(&mut self, purpose: &PickerPurpose, index: usize) {
        match purpose {
            PickerPurpose::AssignIdea(idea) => self.assign_idea(*idea, index),
            PickerPurpose::SectionProgression(section) => {
                self.set_song_progression(*section, index)
            }
            PickerPurpose::AddSection(after) => self.add_section(*after, index),
            PickerPurpose::LinesToSong => self.marked_to_song(index),
            PickerPurpose::GuideResume(slugs) => match slugs.get(index) {
                Some(slug) => self.resume_guide(slug),
                None => self.ask_guide_title(),
            },
        }
    }

    /// Plays a preview of an item (space in a picker).
    fn picker_preview(&mut self, purpose: &PickerPurpose, index: usize) {
        match purpose {
            PickerPurpose::SectionProgression(_) => {
                if self.is_playing() {
                    self.stop();
                } else {
                    self.preview_song_progression(index);
                }
            }
            PickerPurpose::AssignIdea(_)
            | PickerPurpose::AddSection(_)
            | PickerPurpose::LinesToSong
            | PickerPurpose::GuideResume(_) => {}
        }
    }

    pub fn draw_overlay(&self, frame: &mut Frame, overlay: &Overlay) {
        match overlay {
            Overlay::Help(state) => self.draw_help(frame, state),
            Overlay::Input(state) => self.draw_input(frame, state),
            Overlay::Picker(state) => self.draw_picker(frame, state),
            Overlay::Builder(state) => self.draw_builder(frame, state),
        }
    }

    fn draw_builder(&self, frame: &mut Frame, state: &BuilderState) {
        let p = &self.palette;
        let area = centered(frame.area(), 70, 18);
        let inner = popup(frame, area, tr!("vlastní postup", "own progression"), p);
        let [top, middle, chain, hint] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(7),
            Constraint::Length(2),
            Constraint::Length(2),
        ])
        .areas(inner);
        frame.render_widget(
            Paragraph::new(Line::styled(
                tr!(
                    " akordy, které k sobě sedí, od nejlehčích",
                    " chords that fit together, easiest first"
                ),
                p.muted(),
            ))
            .style(p.base()),
            top,
        );
        let [list, tab] =
            Layout::horizontal([Constraint::Length(22), Constraint::Min(10)]).areas(middle);
        let lines: Vec<Line> = state
            .candidates
            .iter()
            .enumerate()
            .map(|(i, chord)| {
                let word = difficulty_of(chord).word();
                let style = if i == state.selected {
                    p.inverted()
                } else {
                    p.base()
                };
                Line::from(vec![
                    Span::styled(format!(" {:<6}", chord.to_string()), style),
                    Span::styled(format!(" {word}"), p.muted()),
                ])
            })
            .collect();
        frame.render_widget(Paragraph::new(lines).style(p.base()), list);
        if let Some(chord) = state.candidates.get(state.selected)
            && let Some(shape) = shape_for(chord)
        {
            let tab_lines: Vec<Line> = render_tab(&[(chord.to_string(), shape)])
                .into_iter()
                .map(|l| Line::styled(l, p.base()))
                .collect();
            frame.render_widget(Paragraph::new(tab_lines).style(p.base()), tab);
        }
        let built = if state.built.is_empty() {
            Line::styled(
                tr!(" postup: zatím prázdný", " progression: empty so far"),
                p.muted(),
            )
        } else {
            let mut line = self.chain_line(&state.built, None);
            line.spans[0] = Span::styled(tr!(" postup: ", " progression: "), p.muted());
            line
        };
        frame.render_widget(
            Paragraph::new(vec![Line::raw(""), built]).style(p.base()),
            chain,
        );
        frame.render_widget(
            Paragraph::new(vec![
                Line::styled(
                    tr!(
                        " enter přidat a slyšet  backspace ubrat  space poslechnout",
                        " enter add and hear  backspace remove  space listen"
                    ),
                    p.muted(),
                ),
                Line::styled(
                    tr!(
                        " u uložit do sekce  esc zpět",
                        " u save to the section  esc back"
                    ),
                    p.muted(),
                ),
            ])
            .style(p.base()),
            hint,
        );
    }

    /// Every key of the current screen, for the help.
    fn help_keys(&self) -> Vec<(&'static str, &'static str)> {
        let mut keys = self.hints();
        keys.retain(|(k, label)| *k != "?" && !label.is_empty());
        keys.extend([
            ("ctrl+o, z", tr!("poznámka na obal", "note for the cover")),
            ("f", tr!("pedál zapnout a vypnout", "pedal on and off")),
            ("0", tr!("přetočit na začátek", "rewind to the start")),
            ("j k, ↑ ↓", tr!("pohyb", "move")),
            ("q", tr!("konec", "quit")),
        ]);
        keys
    }

    fn draw_help(&self, frame: &mut Frame, state: &HelpState) {
        let p = &self.palette;
        let area = centered(frame.area(), 76, frame.area().height.saturating_sub(4));
        let inner = popup(frame, area, tr!("nápověda", "help"), p);
        let keys = self.help_keys();
        let key_rows = keys.len().div_ceil(2) as u16;
        let [keys_area, terms_area, sentence_area] = Layout::vertical([
            Constraint::Length(key_rows + 1),
            Constraint::Min(3),
            Constraint::Length(4),
        ])
        .areas(inner);

        let half = keys.len().div_ceil(2);
        let mut lines = Vec::new();
        for row in 0..half {
            let mut spans = Vec::new();
            for column in [row, row + half] {
                if let Some((key, label)) = keys.get(column) {
                    spans.push(Span::styled(format!(" {key:<10}"), p.base()));
                    spans.push(Span::styled(format!("{label:<24}"), p.muted()));
                }
            }
            lines.push(Line::from(spans));
        }
        frame.render_widget(Paragraph::new(lines).style(p.base()), keys_area);

        // Glossary: a scrolling column of words.
        let visible = terms_area.height.saturating_sub(1) as usize;
        let first = state.selected.saturating_sub(visible.saturating_sub(1));
        let mut term_lines = vec![Line::from(vec![
            Span::styled(tr!(" pojmy", " terms"), p.strong()),
            Span::styled(
                tr!("   enter přehraje ukázku", "   enter plays a demo"),
                p.muted(),
            ),
            Span::styled(
                format!("   l {}", melodilna_core::lang::current().other().name()),
                p.muted(),
            ),
        ])];
        for (i, term) in TERMS.iter().enumerate().skip(first).take(visible) {
            let style = if i == state.selected {
                p.inverted()
            } else {
                p.base()
            };
            term_lines.push(Line::from(Span::styled(
                format!(" {:<12}", term.word()),
                style,
            )));
        }
        frame.render_widget(Paragraph::new(term_lines).style(p.base()), terms_area);

        let term = &TERMS[state.selected];
        let sentence = vec![
            Line::from(vec![
                Span::styled(format!("{} ", term.word()), p.strong()),
                Span::styled(term.sentence(), p.base()),
            ]),
            Line::styled(
                trf!("zvuk: {}", "sound: {}", self.player.describe()),
                p.muted(),
            ),
            Line::styled(
                trf!(
                    "první píseň krok za krokem: p na obalu, návod v {}",
                    "first song step by step: p on the cover, guide in {}",
                    guide_doc()
                ),
                p.muted(),
            ),
        ];
        // The padding keeps wrapped lines in line with the first one.
        frame.render_widget(
            Paragraph::new(sentence)
                .style(p.base())
                .block(
                    ratatui::widgets::Block::default()
                        .padding(ratatui::widgets::Padding::horizontal(1)),
                )
                .wrap(ratatui::widgets::Wrap { trim: true }),
            sentence_area,
        );
    }

    fn draw_input(&self, frame: &mut Frame, state: &InputState) {
        let p = &self.palette;
        let title = match state.purpose {
            InputPurpose::Capture => tr!("poznámka na obal", "note for the cover"),
            InputPurpose::NewSong => tr!("nová píseň", "new song"),
            InputPurpose::GuideSong => tr!("průvodce první písní", "first song guide"),
        };
        let area = centered(frame.area(), 64, 6);
        let inner = popup(frame, area, title, p);
        let [field, _, info] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(2),
        ])
        .areas(inner);
        let mut textarea = state.area.clone();
        textarea.set_style(p.base());
        textarea.set_placeholder_style(p.muted());
        textarea.set_cursor_style(p.inverted());
        frame.render_widget(&textarea, field);
        let info_line = match state.purpose {
            InputPurpose::Capture => {
                let mut spans = vec![Span::styled(tr!(" typ ", " kind "), p.muted())];
                for kind in IdeaKind::ALL {
                    let style = if kind == state.kind {
                        p.inverted()
                    } else {
                        p.muted()
                    };
                    spans.push(Span::styled(format!(" {} ", kind.word()), style));
                }
                spans.push(Span::styled(
                    tr!(
                        "   ↑↓ typ  enter uložit  esc zpět",
                        "   ↑↓ kind  enter save  esc back"
                    ),
                    p.muted(),
                ));
                Line::from(spans)
            }
            InputPurpose::NewSong => Line::styled(
                tr!(
                    " postup, tempo i takt jsou předvolené · enter založit  esc zpět",
                    " progression, tempo and beat are preset · enter create  esc back"
                ),
                p.muted(),
            ),
            InputPurpose::GuideSong => Line::styled(
                tr!(
                    " jak se bude píseň jmenovat · enter začít  esc zpět",
                    " what the song will be called · enter start  esc back"
                ),
                p.muted(),
            ),
        };
        frame.render_widget(Paragraph::new(info_line).style(p.base()), info);
    }

    fn draw_picker(&self, frame: &mut Frame, state: &PickerState) {
        let p = &self.palette;
        let height = (state.items.len() as u16 + 4).min(frame.area().height.saturating_sub(2));
        let area = centered(frame.area(), 66, height);
        let inner = popup(frame, area, &state.title, p);
        let [list, hint] =
            Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(inner);
        let visible = list.height as usize;
        let first = state.selected.saturating_sub(visible.saturating_sub(1));
        let lines: Vec<Line> = state
            .items
            .iter()
            .enumerate()
            .skip(first)
            .take(visible)
            .map(|(i, (label, detail))| {
                let style = if i == state.selected {
                    p.inverted()
                } else {
                    p.base()
                };
                Line::from(vec![
                    Span::styled(format!(" {label:<28}"), style),
                    Span::styled(format!(" {detail}"), p.muted()),
                ])
            })
            .collect();
        frame.render_widget(Paragraph::new(lines).style(p.base()), list);
        frame.render_widget(
            Paragraph::new(Line::styled(format!(" {}", state.hint), p.muted())).style(p.base()),
            hint,
        );
    }
}
