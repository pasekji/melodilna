//! Side A: one song. A preview with chords above the words, the form
//! (sections) on the right, and an editor for writing.

use super::app::{App, ScreenA};
use super::overlays::{BuilderState, Overlay, PickerPurpose, PickerState};
use super::widgets::{PLAY, word_with_label};
use melodilna_core::audio::sequencer::{build_loop, chord_preview};
use melodilna_core::editor_text::EditorText;
use melodilna_core::library::{SaveOutcome, SongEntry};
use melodilna_core::music::chord::Chord;
use melodilna_core::music::shapes::sort_by_ease;
use melodilna_core::music::tempo::TempoWord;
use melodilna_core::music::transpose::CapoSuggestion;
use melodilna_core::progressions::Progression;
use melodilna_core::song::{PreviewLine, SectionKind, Song, next_chord_at};
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui_textarea::{CursorMove, TextArea};

/// Width of the form panel on the right.
const PANEL_WIDTH: u16 = 30;
/// Beats per bar offered by the `b` key.
const BEAT_CHOICES: [u32; 3] = [4, 3, 2];

/// Preview or writing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SongMode {
    Preview,
    Edit,
}

/// The open song.
pub struct SongView {
    pub entry: SongEntry,
    /// Cover number.
    pub number: usize,
    pub mode: SongMode,
    pub editor: TextArea<'static>,
    /// What the editor shows and how it goes back into the file.
    pub editor_text: EditorText,
    /// Selected section in the form.
    pub section: usize,
    /// Capo advice after the last move up or down.
    pub capo: Option<CapoSuggestion>,
}

impl SongView {
    pub fn song(&self) -> &Song {
        &self.entry.song
    }
}

/// Pattern for highlighting in the editor: chords in brackets and section header lines.
const HIGHLIGHT_PATTERN: &str = r"\[[^\]\[]*\]|── .* ──";

impl App {
    /// Opens the song at `index` of the cover list.
    pub fn open_song(&mut self, index: usize) {
        let Some((number, entry)) = self.songs.get(index).cloned() else {
            return;
        };
        self.song_view = Some(SongView {
            entry,
            number,
            mode: SongMode::Preview,
            editor: TextArea::default(),
            editor_text: EditorText::from_song(&Song::default()),
            section: 0,
            capo: None,
        });
        self.screen_a = ScreenA::Song;
    }

    /// Saves a song. A song changed elsewhere is not overwritten: the save
    /// goes next to it, the message says so, and the cover is reloaded from
    /// disk. Returns `Ok(true)` when the song itself was saved.
    pub fn save_entry(&mut self, entry: &mut SongEntry) -> std::io::Result<bool> {
        match self.library.save(entry)? {
            SaveOutcome::Saved => Ok(true),
            SaveOutcome::Conflict { kept, changed_at } => {
                let message = crate::cli::pisne::conflict_message(&kept, changed_at);
                self.error(&message);
                self.last_conflict = Some(message);
                self.reload();
                Ok(false)
            }
        }
    }

    /// Writes the open song to disk and refreshes the cover. After a
    /// conflict the view switches to the version on disk.
    fn save_song(&mut self) {
        let Some(view) = &mut self.song_view else {
            return;
        };
        let mut entry = view.entry.clone();
        match self.save_entry(&mut entry) {
            Ok(true) => {
                let slug = entry.slug.clone();
                if let Some(view) = &mut self.song_view {
                    view.entry = entry;
                }
                self.reload();
                if let Some(i) = self.songs.iter().position(|(_, e)| e.slug == slug) {
                    self.cover_selected = i;
                }
            }
            Ok(false) => {
                if let Ok(fresh) = self.library.reread(&entry)
                    && let Some(view) = &mut self.song_view
                {
                    view.entry = fresh;
                    view.mode = SongMode::Preview;
                }
            }
            Err(e) => self.error(&trf!(
                "Píseň se neuložila: {e}",
                "The song wasn't saved: {e}"
            )),
        }
    }

    /// Merges the editor text into the song and saves it when it changed.
    /// Returns `false` (and says why) when the text can't be merged back,
    /// so the editor stays open.
    pub fn flush_editor(&mut self) -> bool {
        let Some(view) = &mut self.song_view else {
            return true;
        };
        if view.mode != SongMode::Edit {
            return true;
        }
        match view.editor_text.merge(view.editor.lines()) {
            Ok(merged) => {
                if merged.doc.lines != view.entry.song.doc.lines {
                    view.entry.song = Song { doc: merged.doc };
                    self.session.activity(tr!("psaní", "writing"));
                    self.save_song();
                }
                true
            }
            Err(e) => {
                self.error(&e.to_string());
                false
            }
        }
    }

    /// On quit: saves the editor, or keeps unmergeable text next to the song.
    pub fn flush_editor_on_quit(&mut self) {
        if self.flush_editor() {
            return;
        }
        let Some(view) = &self.song_view else {
            return;
        };
        let text = view.editor.lines().join("\n") + "\n";
        match self.library.keep_aside(&view.entry, &text) {
            Ok(path) => {
                self.last_conflict = Some(trf!(
                    "Text z psaní nešel vrátit do písně, protože se změnily řádky sekcí. Je uložený v {}; přenes ho do písně ručně.",
                    "The text from writing couldn't go back into the song because the section lines changed. It is saved in {}; move it into the song by hand.",
                    path.display()
                ));
            }
            Err(e) => {
                self.last_conflict = Some(trf!(
                    "Text z psaní se neuložil: {e}",
                    "The text from writing wasn't saved: {e}"
                ))
            }
        }
    }

    pub fn start_editing(&mut self) {
        let palette = self.palette;
        let Some(view) = &mut self.song_view else {
            return;
        };
        let text = EditorText::from_song(&view.entry.song);
        let row = text.section_row(view.section);
        let mut editor = TextArea::new(text.lines.clone());
        editor.set_style(palette.base());
        editor.set_cursor_line_style(palette.base());
        editor.set_cursor_style(palette.inverted());
        editor.set_search_style(palette.strong().add_modifier(Modifier::UNDERLINED));
        let _ = editor.set_search_pattern(HIGHLIGHT_PATTERN);
        editor.move_cursor(CursorMove::Jump(row as u16, 0));
        view.editor = editor;
        view.editor_text = text;
        view.mode = SongMode::Edit;
    }

    fn stop_editing(&mut self) {
        if !self.flush_editor() {
            return;
        }
        if let Some(view) = &mut self.song_view {
            view.mode = SongMode::Preview;
        }
    }

    /// Inserts the next chord of the section's progression at the cursor and plays it.
    fn insert_next_chord(&mut self) {
        let instrument = self.practice.instrument;
        let sample_rate = self.player.sample_rate;
        let Some(view) = &mut self.song_view else {
            return;
        };
        let ratatui_textarea::DataCursor(row, column) = view.editor.cursor();
        // The chord depends on the section, so look at the whole file.
        let merged = match view.editor_text.merge(view.editor.lines()) {
            Ok(merged) => merged,
            Err(e) => {
                self.error(&e.to_string());
                return;
            }
        };
        let line = merged.row_to_line.get(row).copied().unwrap_or(0);
        match next_chord_at(&merged.doc.lines, line, column) {
            Some(chord) => {
                view.editor.insert_str(format!("[{chord}]"));
                self.player
                    .preview(chord_preview(&chord, instrument, sample_rate));
            }
            None => self.error(tr!(
                "Píseň nemá postup. Vyber ho klávesou p v náhledu.",
                "The song has no progression. Choose one with p in the preview."
            )),
        }
    }

    /// Changes the open song, saves it and restarts playback if it played.
    fn change_song(&mut self, change: impl FnOnce(&mut Song)) {
        let Some(view) = &mut self.song_view else {
            return;
        };
        change(&mut view.entry.song);
        self.save_song();
        if self
            .playing
            .as_ref()
            .is_some_and(|p| p.what == tr!("píseň", "song"))
            && let Some(view) = &self.song_view
        {
            let song = view.entry.song.clone();
            let (arrangement, _) = self.song_arrangement(&song);
            self.play_arrangement(arrangement, tr!("píseň", "song"));
        }
    }

    fn transpose_song(&mut self, steps: i32) {
        let mut capo = None;
        self.change_song(|song| capo = song.transpose(steps));
        let key = self
            .song_view
            .as_ref()
            .and_then(|v| v.song().key())
            .map(|k| k.display_name())
            .unwrap_or_default();
        let direction = if steps > 0 {
            tr!("výš", "up")
        } else {
            tr!("níž", "down")
        };
        self.note(&trf!(
            "o krok {direction} · teď {key}",
            "a step {direction} · now {key}"
        ));
        if let Some(view) = &mut self.song_view {
            view.capo = capo;
        }
    }

    /// Opens the progression picker for the selected section.
    fn pick_progression(&mut self) {
        let Some(view) = &self.song_view else {
            return;
        };
        let key = view.song().key();
        let mut items: Vec<(String, String)> = self
            .progressions
            .iter()
            .map(|p| {
                let chords = match key {
                    Some(k) => p.in_key(k).chord_line(),
                    None => p.chord_line(),
                };
                (p.mood().to_string(), chords)
            })
            .collect();
        items.push((
            tr!("vlastní postup", "own progression").into(),
            tr!(
                "z akordů, které k sobě sedí",
                "from chords that fit together"
            )
            .into(),
        ));
        let section = view.section;
        let name = view
            .song()
            .sections()
            .get(section)
            .map(|s| s.name())
            .unwrap_or_else(|| tr!("píseň", "song").into());
        self.open_picker(PickerState {
            title: trf!("postup pro {name}", "progression for {name}"),
            items,
            selected: 0,
            purpose: PickerPurpose::SectionProgression(section),
            hint: tr!(
                "space poslechnout  enter vybrat  esc zpět",
                "space listen  enter choose  esc back"
            )
            .into(),
        });
    }

    /// The progression at `index` moved into the open song's key.
    fn progression_for_song(&self, index: usize) -> Option<Progression> {
        let progression = self.progressions.get(index)?;
        let key = self.song_view.as_ref().and_then(|v| v.song().key());
        Some(match key {
            Some(k) => progression.in_key(k),
            None => progression.clone(),
        })
    }

    /// Plays a progression as a loop at the song's tempo (a preview in the picker).
    pub fn preview_progression_for_song(&mut self, chords: &[Chord]) {
        let Some(view) = &self.song_view else {
            return;
        };
        let settings = self.song_settings(view.song());
        let arrangement = build_loop(chords, &settings, self.player.sample_rate);
        self.play_arrangement(arrangement, tr!("postup", "progression"));
    }

    pub fn preview_song_progression(&mut self, index: usize) {
        if index >= self.progressions.len() {
            return;
        }
        if let Some(p) = self.progression_for_song(index) {
            self.preview_progression_for_song(&p.chords());
        }
    }

    /// Applies a picked progression (or opens the builder for a custom one).
    pub fn set_song_progression(&mut self, section: usize, index: usize) {
        if index >= self.progressions.len() {
            self.open_builder(section);
            return;
        }
        if self
            .playing
            .as_ref()
            .is_some_and(|p| p.what == tr!("postup", "progression"))
        {
            self.stop();
        }
        let Some(progression) = self.progressions.get(index).cloned() else {
            return;
        };
        self.change_song(|song| song.set_section_progression(section, &progression));
        self.note(&trf!("postup: {}", "progression: {}", progression.mood()));
    }

    /// Opens the custom progression builder with the chords that fit the song.
    fn open_builder(&mut self, section: usize) {
        let Some(view) = &self.song_view else {
            return;
        };
        let Some(key) = view.song().key() else {
            self.error(tr!(
                "Píseň nemá tóninu, vlastní postup nejde poskládat.",
                "The song has no key, an own progression can't be built."
            ));
            return;
        };
        let mut candidates = key.fitting_chords();
        sort_by_ease(&mut candidates);
        self.overlay = Some(Overlay::Builder(BuilderState {
            candidates,
            selected: 0,
            built: Vec::new(),
            section,
        }));
    }

    /// Saves a custom progression into a section.
    pub fn apply_custom_progression(&mut self, section: usize, chords: &[Chord]) {
        if chords.is_empty() {
            return;
        }
        if self
            .playing
            .as_ref()
            .is_some_and(|p| p.what == tr!("postup", "progression"))
        {
            self.stop();
        }
        let line = chords
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(" ");
        let progression = Progression::new(tr!("vlastní", "own"), "", &line);
        self.change_song(|song| song.set_section_chords(section, &progression));
        self.note(tr!(
            "vlastní postup je v sekci",
            "the own progression is in the section"
        ));
    }

    /// Plays one chord over whatever plays.
    pub fn play_chord(&mut self, chord: &Chord) {
        let pattern = chord_preview(chord, self.practice.instrument, self.player.sample_rate);
        self.player.preview(pattern);
    }

    fn pick_section_kind(&mut self) {
        let items = SectionKind::OFFERED
            .iter()
            .map(|k| (k.word().to_string(), String::new()))
            .collect();
        let after = self.song_view.as_ref().map_or(0, |v| v.section);
        self.open_picker(PickerState {
            title: tr!("přidat sekci", "add a section").into(),
            items,
            selected: 1,
            purpose: PickerPurpose::AddSection(after),
            hint: tr!(
                "enter přidat za vybranou sekci  esc zpět",
                "enter add after the selected section  esc back"
            )
            .into(),
        });
    }

    pub fn add_section(&mut self, after: usize, kind_index: usize) {
        let Some(kind) = SectionKind::OFFERED.get(kind_index).cloned() else {
            return;
        };
        let mut new_index = 0;
        let has_sections = self
            .song_view
            .as_ref()
            .is_some_and(|v| !v.song().sections().is_empty());
        self.change_song(|song| {
            new_index = song.add_section(kind, has_sections.then_some(after));
        });
        if let Some(view) = &mut self.song_view {
            view.section = new_index;
        }
    }

    /// Plays the selected section one pass longer or shorter.
    fn change_section_length(&mut self, delta: i32) {
        let Some(view) = &self.song_view else {
            return;
        };
        let index = view.section;
        if view.song().sections().is_empty() {
            return;
        }
        let current = view.song().section_repeats(index) as i32;
        let wanted = (current + delta).max(1) as u32;
        self.change_song(|song| song.set_section_repeats(index, wanted));
        if let Some(view) = &self.song_view {
            let song = view.song();
            let how = if song.section_repeats_manual(index) {
                tr!("nastaveno ručně", "set by hand")
            } else {
                tr!("podle řádků textu", "from the lyric lines")
            };
            self.note(&trf!(
                "{}× postup sekce · {how}",
                "{}× the section's progression · {how}",
                song.section_repeats(index)
            ));
        }
    }

    fn move_section(&mut self, delta: i32) {
        let Some(view) = &self.song_view else {
            return;
        };
        let index = view.section;
        let mut moved = None;
        self.change_song(|song| moved = song.move_section(index, delta));
        if let (Some(new_index), Some(view)) = (moved, &mut self.song_view) {
            view.section = new_index;
        }
    }

    pub fn song_key(&mut self, key: KeyEvent) {
        let Some(view) = &self.song_view else {
            self.screen_a = ScreenA::Cover;
            return;
        };
        if view.mode == SongMode::Edit {
            self.editor_key(key);
            return;
        }
        let sections = view.song().sections().len();
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc | KeyCode::Backspace => {
                if self
                    .playing
                    .as_ref()
                    .is_some_and(|p| p.what == tr!("píseň", "song"))
                {
                    self.stop();
                }
                self.screen_a = ScreenA::Cover;
            }
            KeyCode::Enter | KeyCode::Char('e') => self.start_editing(),
            KeyCode::Char('g') if ctrl => self.start_editing(),
            KeyCode::Down | KeyCode::Char('j') => {
                if let Some(view) = &mut self.song_view {
                    view.section = (view.section + 1).min(sections.saturating_sub(1));
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if let Some(view) = &mut self.song_view {
                    view.section = view.section.saturating_sub(1);
                }
            }
            KeyCode::Char('>') | KeyCode::Char('.') => self.change_section_length(1),
            KeyCode::Char('<') | KeyCode::Char(',') => self.change_section_length(-1),
            KeyCode::Char('J') => self.move_section(1),
            KeyCode::Char('K') => self.move_section(-1),
            KeyCode::Char('a') => self.pick_section_kind(),
            KeyCode::Char('p') => self.pick_progression(),
            KeyCode::Char('+') | KeyCode::Char('=') => self.transpose_song(1),
            KeyCode::Char('-') => self.transpose_song(-1),
            KeyCode::Char(' ') => {
                let song = view.song().clone();
                self.session.activity(tr!("psaní", "writing"));
                self.toggle_song(&song);
            }
            KeyCode::Char('t') => {
                let seconds = self.started.elapsed().as_secs_f64();
                match self.practice.tap.tap(seconds) {
                    Some(bpm) => self.change_song(|song| song.set_tempo(bpm)),
                    None => self.note(tr!("ťukej t do rytmu dál", "keep tapping t to the beat")),
                }
            }
            KeyCode::Char('r') => {
                let current = TempoWord::from_bpm(view.song().tempo());
                let index = TempoWord::ALL
                    .iter()
                    .position(|w| *w == current)
                    .unwrap_or(0);
                let next = TempoWord::ALL[(index + 1) % TempoWord::ALL.len()];
                self.change_song(|song| song.set_tempo(next.default_bpm()));
            }
            KeyCode::Char('b') => {
                let current = view.song().beats_per_bar();
                let index = BEAT_CHOICES.iter().position(|b| *b == current).unwrap_or(0);
                let next = BEAT_CHOICES[(index + 1) % BEAT_CHOICES.len()];
                self.change_song(|song| song.set_beats_per_bar(next));
            }
            KeyCode::Char('s') => {
                let today = self.today();
                let next = view.song().status().next();
                self.change_song(|song| song.set_status(next, today));
                self.note(&format!("[{}]", next.word()));
            }
            _ => {}
        }
    }

    fn editor_key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc => self.stop_editing(),
            KeyCode::Char('g') if ctrl => self.insert_next_chord(),
            _ => {
                if let Some(view) = &mut self.song_view {
                    view.editor.input(key);
                }
            }
        }
    }

    /// Is the editor open (every printable key goes to the text)?
    pub fn song_is_editing(&self) -> bool {
        self.song_view
            .as_ref()
            .is_some_and(|v| v.mode == SongMode::Edit)
    }

    pub fn song_hints(&self) -> Vec<(&'static str, &'static str)> {
        if self.song_is_editing() {
            return vec![
                ("ctrl+g", tr!("vložit akord", "insert chord")),
                ("esc", tr!("hotovo", "done")),
            ];
        }
        vec![
            ("e", tr!("psát", "write")),
            ("space", tr!("hrát", "play")),
            ("p", tr!("postup", "progression")),
            ("+ -", tr!("výš níž", "up down")),
            ("< >", tr!("délka sekce", "section length")),
            ("J K", tr!("přesun sekce", "move section")),
            ("a", tr!("přidat sekci", "add a section")),
            ("t", tr!("ťukat tempo", "tap tempo")),
            ("r", "tempo"),
            ("b", tr!("takt", "bar")),
            ("s", tr!("stav", "state")),
            ("esc", tr!("obal", "cover")),
        ]
    }

    pub fn draw_song(&self, frame: &mut Frame, area: Rect) {
        let Some(view) = &self.song_view else {
            return;
        };
        let p = &self.palette;
        let song = view.song();
        let [head, _, body] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .areas(area);

        // Title row with mood, tempo and meter in words.
        let [title_area, mood_area, tempo_area, beats_area] = Layout::horizontal([
            Constraint::Min(20),
            Constraint::Length(18),
            Constraint::Length(17),
            Constraint::Length(9),
        ])
        .areas(head);
        let title = vec![
            Line::from(vec![
                Span::styled(format!("  {:02} ", view.number), p.muted()),
                Span::styled(view.entry.title(), p.strong()),
            ]),
            Line::styled(format!("     [{}]", song.status().word()), p.base()),
        ];
        frame.render_widget(Paragraph::new(title).style(p.base()), title_area);
        let section_mood = song
            .section_mood(view.section)
            .or_else(|| song.mood())
            .map(|m| melodilna_core::progressions::mood_word(&m).to_string())
            .unwrap_or_else(|| tr!("vlastní", "own").into());
        let key = song.key().map(|k| k.display_name()).unwrap_or_default();
        frame.render_widget(
            Paragraph::new(word_with_label(
                &section_mood,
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
            Paragraph::new(word_with_label(
                &trf!("{} doby", "{} beats", song.beats_per_bar()),
                tr!("takt", "bar"),
                p,
            ))
            .style(p.base()),
            beats_area,
        );

        let [text_area, panel] =
            Layout::horizontal([Constraint::Min(20), Constraint::Length(PANEL_WIDTH)]).areas(body);
        match view.mode {
            SongMode::Edit => {
                let [editor_area] = Layout::horizontal([Constraint::Min(1)])
                    .horizontal_margin(1)
                    .areas(text_area);
                frame.render_widget(&view.editor, editor_area);
            }
            SongMode::Preview => self.draw_preview(frame, text_area, view),
        }
        self.draw_form_panel(frame, panel, view);
    }

    /// The song preview as lines: section headings, chords above words.
    /// Returns the lines and the line of `selected` section's heading.
    pub fn preview_lines(&self, song: &Song, selected: usize) -> (Vec<Line<'static>>, usize) {
        let p = &self.palette;
        let mut lines: Vec<Line> = Vec::new();
        let mut selected_line = 0;
        for line in song.preview() {
            match line {
                PreviewLine::Heading { section, text } => {
                    if section == selected {
                        selected_line = lines.len();
                    }
                    lines.push(Line::styled(format!("  [{text}]"), p.muted()));
                }
                PreviewLine::Lyrics { line, .. } => {
                    if !line.chords.is_empty() {
                        lines.push(Line::styled(format!("  {}", line.chords), p.strong()));
                    }
                    lines.push(Line::styled(format!("  {}", line.lyrics), p.base()));
                }
                PreviewLine::Note(text) => {
                    lines.push(Line::styled(format!("  ({text})"), p.muted()));
                }
                PreviewLine::Blank => lines.push(Line::raw("")),
            }
        }
        (lines, selected_line)
    }

    fn draw_preview(&self, frame: &mut Frame, area: Rect, view: &SongView) {
        let p = &self.palette;
        let (mut lines, selected_line) = self.preview_lines(view.song(), view.section);
        if !view.song().has_lyrics() {
            lines.push(Line::raw(""));
            lines.push(Line::styled(
                tr!(
                    "  e otevře psaní · ctrl+g vloží akord",
                    "  e opens writing · ctrl+g inserts a chord"
                ),
                p.muted(),
            ));
        }
        let height = area.height as usize;
        let scroll = if selected_line + 2 > height {
            selected_line.saturating_sub(1)
        } else {
            0
        };
        frame.render_widget(
            Paragraph::new(lines)
                .style(p.base())
                .scroll((scroll as u16, 0)),
            area,
        );
    }

    fn draw_form_panel(&self, frame: &mut Frame, area: Rect, view: &SongView) {
        let p = &self.palette;
        let song = view.song();
        let marker = self.current_marker().filter(|_| {
            self.playing
                .as_ref()
                .is_some_and(|pl| pl.what == tr!("píseň", "song"))
        });
        let mut lines = vec![Line::styled(tr!("forma", "form"), p.muted())];
        for (i, section) in song.sections().iter().enumerate() {
            let playing = marker.is_some_and(|m| m.section == i);
            let prefix = if playing {
                format!("{PLAY} ")
            } else {
                "  ".into()
            };
            let manual = if song.section_repeats_manual(i) {
                tr!(" ručně", " by hand")
            } else {
                ""
            };
            let text = format!(
                "{prefix}{:<14}{}×{manual}",
                section.name(),
                song.section_repeats(i)
            );
            let style = if i == view.section {
                p.inverted()
            } else {
                p.base()
            };
            lines.push(Line::styled(text, style));
        }
        if song.sections().is_empty() {
            lines.push(Line::styled(
                tr!(
                    "  zatím bez sekcí · a přidá",
                    "  no sections yet · a adds one"
                ),
                p.muted(),
            ));
        }
        lines.push(Line::raw(""));
        lines.push(Line::styled(
            tr!("postup sekce", "section progression"),
            p.muted(),
        ));
        let chords = song.section_progression(view.section);
        let active = marker
            .filter(|m| m.section == view.section)
            .map(|m| m.chord);
        let mut chain = self.chain_line(&chords, active);
        chain.spans.remove(0);
        lines.push(chain);
        if let Some(capo) = &view.capo {
            let shapes = capo
                .shapes
                .iter()
                .map(|c| c.to_string())
                .collect::<Vec<_>>()
                .join(" ");
            lines.push(Line::raw(""));
            lines.push(Line::styled(
                trf!("kapodastr na {}. pražci", "capo on fret {}", capo.capo),
                p.base(),
            ));
            lines.push(Line::styled(
                trf!("lehčí hmaty: {shapes}", "easier shapes: {shapes}"),
                p.muted(),
            ));
        }
        frame.render_widget(Paragraph::new(lines).style(p.base()), area);
    }
}
