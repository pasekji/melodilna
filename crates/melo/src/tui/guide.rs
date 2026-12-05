//! Side A: the first-song guide. Eight steps, one sentence and one main
//! action each. The logic lives in `melodilna_core::guide`; this module
//! shows the steps, plays the music and moves between them.

use super::app::{App, ScreenA};
use super::cover::chord_chain;
use super::overlays::{InputPurpose, InputState, Overlay, PickerPurpose, PickerState};
use super::widgets::word_with_label;
use super::workshop::Stage;
use melodilna_core::audio::sequencer::build_loop;
use melodilna_core::games::writing_lines;
use melodilna_core::guide::{
    self, CHORUS_LINES, GAME_MINUTES, GuideState, MARKED_LINES, STEP_COUNT, Step, VERSE_LINES,
};
use melodilna_core::ideas::IdeaKind;
use melodilna_core::library::SongEntry;
use melodilna_core::music::chord::Chord;
use melodilna_core::progressions::Progression;
use melodilna_core::text::plural;
use melodilna_core::voice::VoiceRange;
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};
use ratatui_textarea::{CursorMove, TextArea};

/// The guide on screen.
pub struct GuideView {
    pub entry: SongEntry,
    pub state: GuideState,
    /// The three progressions of the mood step.
    pub offered: Vec<Progression>,
    /// Cursor in the step's list.
    pub selected: usize,
    /// Verse writing (step 6).
    pub verse_editor: TextArea<'static>,
    pub editing: bool,
    /// Finished sketches, shown in the last step.
    pub finished_sketches: usize,
}

impl App {
    /// Opens the guide on a song (new or with progress in `x_pruvodce`).
    pub fn open_guide(&mut self, entry: SongEntry) {
        let state = GuideState::from_song(&entry.song).unwrap_or_default();
        self.stop();
        self.guide = Some(GuideView {
            entry,
            state,
            offered: guide::offered_progressions(&self.progressions),
            selected: 0,
            verse_editor: TextArea::default(),
            editing: false,
            finished_sketches: 0,
        });
        self.screen_a = ScreenA::Guide;
        self.session.activity(tr!("průvodce", "guide"));
        self.enter_step();
    }

    /// Songs with a guide in progress: (folder name, title, step).
    pub fn guides_in_progress(&self) -> Vec<(String, String, Step)> {
        self.songs
            .iter()
            .filter_map(|(_, e)| {
                GuideState::from_song(&e.song).map(|g| (e.slug.clone(), e.title(), g.step))
            })
            .collect()
    }

    /// Opens the guide from the shell (`melo pruvodce [název]`): a title of
    /// a song with a guide in progress continues it, another title starts a
    /// new song, no title offers what is in progress or asks for one.
    pub fn open_guide_for(&mut self, title: Option<&str>) {
        let Some(title) = title.map(str::trim).filter(|t| !t.is_empty()) else {
            self.offer_guide();
            return;
        };
        let in_progress = self.library.find_song(title).filter(|e| {
            GuideState::from_song(&e.song).is_some()
                && melodilna_core::text::fold_diacritics(&e.title()).to_lowercase()
                    == melodilna_core::text::fold_diacritics(title).to_lowercase()
        });
        match in_progress {
            Some(entry) => self.open_guide(entry),
            None => self.start_guide(title),
        }
    }

    /// The `p` key: continue a guide in progress, or start a new one.
    pub fn offer_guide(&mut self) {
        let open = self.guides_in_progress();
        if open.is_empty() {
            self.ask_guide_title();
            return;
        }
        let mut items: Vec<(String, String)> = open
            .iter()
            .map(|(_, title, step)| {
                (
                    trf!("pokračovat: {title}", "continue: {title}"),
                    trf!(
                        "krok {} z {STEP_COUNT} · {}",
                        "step {} of {STEP_COUNT} · {}",
                        step.number(),
                        step.title()
                    ),
                )
            })
            .collect();
        items.push((
            tr!("nová píseň", "new song").into(),
            tr!("od začátku", "from the start").into(),
        ));
        self.open_picker(PickerState {
            title: tr!("průvodce první písní", "first song guide").into(),
            items,
            selected: 0,
            purpose: PickerPurpose::GuideResume(open.into_iter().map(|(s, _, _)| s).collect()),
            hint: tr!("enter vybrat  esc zpět", "enter choose  esc back").into(),
        });
    }

    /// Asks for the title of a new guided song.
    pub fn ask_guide_title(&mut self) {
        self.overlay = Some(Overlay::Input(Box::new(InputState::new(
            InputPurpose::GuideSong,
            IdeaKind::Title,
        ))));
    }

    /// Continues the guide of the song in folder `slug`.
    pub fn resume_guide(&mut self, slug: &str) {
        match self.library.find_song(slug) {
            Some(entry) => self.open_guide(entry),
            None => self.error(tr!(
                "Tu píseň nemůžu najít, obal se mezitím změnil.",
                "I can't find that song, the cover changed in the meantime."
            )),
        }
    }

    /// Starts the guide on a new song.
    pub fn start_guide(&mut self, title: &str) {
        let Some(first) = self.progressions.first().cloned() else {
            self.error(tr!(
                "Nemám žádný postup, zkontroluj postupy.toml.",
                "I have no progression, check postupy.toml."
            ));
            return;
        };
        let bpm = melodilna_core::music::tempo::DEFAULT_BPM;
        match self
            .library
            .create_song(title, &first, bpm, 4, self.today())
        {
            Ok(mut entry) => {
                GuideState::default().write_to(&mut entry.song);
                if let Err(e) = self.library.save(&mut entry) {
                    self.error(&trf!(
                        "Píseň se nezaložila: {e}",
                        "The song wasn't created: {e}"
                    ));
                    return;
                }
                self.session
                    .created(trf!("píseň {}", "song {}", entry.slug));
                self.reload();
                self.open_guide(entry);
            }
            Err(e) => self.error(&trf!(
                "Píseň se nezaložila: {e}",
                "The song wasn't created: {e}"
            )),
        }
    }

    pub fn guide_is_typing(&self) -> bool {
        let Some(view) = &self.guide else {
            return false;
        };
        match view.state.step {
            Step::Theme => self.workshop.stage == Stage::Writing,
            Step::Verse => view.editing,
            _ => false,
        }
    }

    /// Plays chords as a loop at the song's tempo.
    fn guide_loop(&mut self, chords: &[Chord]) {
        let Some(view) = &self.guide else {
            return;
        };
        if chords.is_empty() || !self.player.has_sound() {
            return;
        }
        let settings = self.song_settings(&view.entry.song);
        let arrangement = build_loop(chords, &settings, self.player.sample_rate);
        self.play_arrangement(arrangement, tr!("smyčka", "loop"));
    }

    fn toggle_guide_loop(&mut self, chords: &[Chord]) {
        if self.is_playing() {
            self.stop();
        } else if !self.player.has_sound() {
            let problem = self.player.problem.clone().unwrap_or_default();
            self.error(&trf!("Zvuk nehraje: {problem}", "No sound: {problem}"));
        } else {
            self.guide_loop(chords);
        }
    }

    /// Sets up the current step (music, workshop, editor).
    fn enter_step(&mut self) {
        let palette = self.palette;
        let Some(view) = &mut self.guide else {
            return;
        };
        view.selected = 0;
        view.editing = false;
        let step = view.state.step;
        let chords = view.state.progression_chords();
        match step {
            Step::Mood => {
                if let Some(mood) = &view.state.mood
                    && let Some(i) = view.offered.iter().position(|p| &p.nalada == mood)
                {
                    view.selected = i;
                }
            }
            Step::Position => {
                // The first time here, start from the position the range suggests.
                if view.state.shift == 0
                    && let Some(shift) = self.suggested_shift()
                    && let Some(view) = &mut self.guide
                {
                    view.state.shift = shift;
                }
                let chords = self
                    .guide
                    .as_ref()
                    .map(|v| v.state.progression_chords())
                    .unwrap_or_default();
                self.guide_loop(&chords);
            }
            Step::ChorusMelody => self.guide_loop(&chords),
            Step::Theme => {
                let game = view.state.game.clone();
                let writing = view.state.writing.clone();
                let marked = view.state.marked.clone();
                self.prepare_workshop(&game, GAME_MINUTES);
                // Written before: go straight to marking the lines.
                if !writing.is_empty() {
                    let w = &mut self.workshop;
                    w.lines = writing_lines(&writing.join("\n"));
                    w.marked = w
                        .lines
                        .iter()
                        .map(|l| marked.contains(&l.trim().to_string()))
                        .collect();
                    w.line_selected = 0;
                    w.stage = Stage::Select;
                }
            }
            Step::Verse => {
                let mut editor = TextArea::new(view.state.verse.clone());
                editor.set_style(palette.base());
                editor.set_cursor_line_style(palette.base());
                editor.set_cursor_style(palette.inverted());
                editor.set_placeholder_text(tr!("čtyři řádky sloky", "four verse lines"));
                editor.set_placeholder_style(palette.muted());
                view.verse_editor = editor;
            }
            Step::Form => {
                let state = view.state.clone();
                state.build_form(&mut view.entry.song);
                self.save_guide();
                if let Some(view) = &self.guide {
                    let song = view.entry.song.clone();
                    if self.player.has_sound() {
                        let (arrangement, _) = self.song_arrangement(&song);
                        self.play_arrangement(arrangement, tr!("píseň", "song"));
                    }
                }
            }
            Step::Done => self.finish_guide(),
            Step::Chorus => {}
        }
    }

    /// Takes what the step's screen holds into the guide state.
    fn leave_step(&mut self) {
        self.stop();
        let Some(view) = &mut self.guide else {
            return;
        };
        match view.state.step {
            Step::Theme => {
                let w = &self.workshop;
                if let Some(game) = w.games.get(w.selected) {
                    view.state.game = game.slug();
                }
                match w.stage {
                    Stage::Writing => view.state.writing = w.editor.lines().to_vec(),
                    Stage::Select => {
                        view.state.writing = w.lines.clone();
                        view.state.marked = w.marked_lines();
                        view.state.marked.truncate(MARKED_LINES);
                    }
                    Stage::Choose => {}
                }
            }
            Step::Verse if view.editing => {
                view.editing = false;
                view.state.verse = trimmed_lines(view.verse_editor.lines());
            }
            _ => {}
        }
    }

    /// Writes the guide's progress into the song file.
    fn save_guide(&mut self) {
        let Some(view) = &mut self.guide else {
            return;
        };
        if GuideState::from_song(&view.entry.song).is_some() || view.state.step != Step::Done {
            view.state.write_to(&mut view.entry.song);
        }
        let mut entry = view.entry.clone();
        match self.save_entry(&mut entry) {
            Ok(true) => {
                if let Some(view) = &mut self.guide {
                    view.entry = entry;
                }
            }
            Ok(false) => {
                // Changed elsewhere: continue from the version on disk.
                if let Ok(fresh) = self.library.reread(&entry)
                    && let Some(view) = &mut self.guide
                {
                    view.state = GuideState::from_song(&fresh.song).unwrap_or_default();
                    view.entry = fresh;
                }
            }
            Err(e) => self.error(&trf!(
                "Průvodce se neuložil: {e}",
                "The guide wasn't saved: {e}"
            )),
        }
    }

    /// Saves the guide when the interface closes, so nothing is lost.
    pub fn flush_guide(&mut self) {
        if self
            .guide
            .as_ref()
            .is_some_and(|v| v.state.step != Step::Done)
        {
            self.leave_step();
            self.save_guide();
        }
    }

    fn finish_guide(&mut self) {
        let today = self.today();
        let Some(view) = &mut self.guide else {
            return;
        };
        GuideState::finish(&mut view.entry.song, today);
        self.save_guide();
        self.session
            .created(tr!("skica z průvodce", "sketch from the guide").to_string());
        let finished = self.library.stats(today).finished_total;
        if let Some(view) = &mut self.guide {
            view.finished_sketches = finished;
        }
        self.reload();
    }

    fn guide_move(&mut self, how: Move) {
        let library = self.progressions.clone();
        self.leave_step();
        let Some(view) = &mut self.guide else {
            return;
        };
        match how {
            Move::Next => {
                if view.state.step == Step::Mood
                    && let Some(p) = view.offered.get(view.selected)
                {
                    view.state.choose_progression(p);
                }
                if view.state.step == Step::Mood && view.state.chords.is_empty() {
                    view.state.skip(&library);
                } else {
                    view.state.advance();
                }
            }
            Move::Back => view.state.back(),
            Move::Skip => view.state.skip(&library),
        }
        self.save_guide();
        self.enter_step();
    }

    /// Leaves the guide; the progress stays in the song.
    fn quit_guide(&mut self) {
        self.flush_guide();
        self.guide = None;
        self.screen_a = ScreenA::Cover;
        self.note(tr!(
            "průvodce počká, p v něm pokračuje",
            "the guide will wait, p continues it"
        ));
    }

    pub fn guide_key(&mut self, key: KeyEvent) {
        let Some(view) = &self.guide else {
            self.screen_a = ScreenA::Cover;
            return;
        };
        let step = view.state.step;

        // Text entry first: everything goes to the text, esc ends it.
        if step == Step::Verse && view.editing {
            if key.code == KeyCode::Esc {
                if let Some(view) = &mut self.guide {
                    view.editing = false;
                    view.state.verse = trimmed_lines(view.verse_editor.lines());
                }
            } else if let Some(view) = &mut self.guide {
                view.verse_editor.input(key);
            }
            return;
        }
        if step == Step::Theme && self.workshop.stage == Stage::Writing {
            if key.code == KeyCode::Esc {
                self.finish_game();
            } else {
                self.workshop_key(key);
            }
            return;
        }

        if step == Step::Done {
            match key.code {
                KeyCode::Char('e') => {
                    let slug = view.entry.slug.clone();
                    self.guide = None;
                    if let Some(i) = self.songs.iter().position(|(_, e)| e.slug == slug) {
                        self.open_song(i);
                        self.start_editing();
                    }
                }
                KeyCode::Enter | KeyCode::Esc | KeyCode::Right | KeyCode::Char('l') => {
                    self.guide = None;
                    self.screen_a = ScreenA::Cover;
                }
                _ => {}
            }
            return;
        }

        match key.code {
            KeyCode::Right | KeyCode::Char('l') => return self.guide_move(Move::Next),
            KeyCode::Enter if step != Step::Theme => return self.guide_move(Move::Next),
            KeyCode::Left | KeyCode::Char('h') if step != Step::Mood => {
                return self.guide_move(Move::Back);
            }
            KeyCode::Char('x') => return self.guide_move(Move::Skip),
            KeyCode::Esc => return self.quit_guide(),
            _ => {}
        }
        self.guide_step_key(step, key);
    }

    /// Keys of one step (the main action).
    fn guide_step_key(&mut self, step: Step, key: KeyEvent) {
        let Some(view) = &mut self.guide else {
            return;
        };
        let list_len = match step {
            Step::Mood => view.offered.len(),
            Step::Chorus => view.state.marked.len(),
            Step::Verse => view.state.leftover_lines().len(),
            _ => 0,
        };
        match (step, key.code) {
            (Step::Mood | Step::Chorus | Step::Verse, KeyCode::Down | KeyCode::Char('j')) => {
                view.selected = (view.selected + 1).min(list_len.saturating_sub(1));
            }
            (Step::Mood | Step::Chorus | Step::Verse, KeyCode::Up | KeyCode::Char('k')) => {
                view.selected = view.selected.saturating_sub(1);
            }
            (Step::Mood, KeyCode::Char(' ')) => {
                let chords = view
                    .offered
                    .get(view.selected)
                    .map(|p| p.chords())
                    .unwrap_or_default();
                self.toggle_guide_loop(&chords);
            }
            (Step::Position, KeyCode::Char('+') | KeyCode::Char('=')) => {
                view.state.move_position(1);
                let chords = view.state.progression_chords();
                self.guide_loop(&chords);
            }
            (Step::Position, KeyCode::Char('-')) => {
                view.state.move_position(-1);
                let chords = view.state.progression_chords();
                self.guide_loop(&chords);
            }
            (Step::Position | Step::ChorusMelody | Step::Verse, KeyCode::Char(' ')) => {
                let chords = view.state.progression_chords();
                self.toggle_guide_loop(&chords);
            }
            (Step::Theme, _) => self.guide_theme_key(key),
            (Step::Chorus, KeyCode::Char(' ')) => {
                if let Some(line) = view.state.marked.get(view.selected).cloned() {
                    if let Some(i) = view.state.chorus.iter().position(|l| *l == line) {
                        view.state.chorus.remove(i);
                    } else if view.state.chorus.len() < CHORUS_LINES {
                        view.state.chorus.push(line);
                    } else {
                        self.note(tr!(
                            "refrén má dva řádky, nejdřív jeden odeber",
                            "the chorus has two lines, remove one first"
                        ));
                    }
                }
            }
            (Step::Chorus, KeyCode::Char('o')) => view.state.chorus.reverse(),
            (Step::Verse, KeyCode::Char('e')) => {
                let mut editor = std::mem::take(&mut view.verse_editor);
                editor = rebuild_editor(editor, &view.state.verse);
                view.verse_editor = editor;
                view.editing = true;
            }
            (Step::Verse, KeyCode::Char('v')) => {
                if let Some(line) = view.state.leftover_lines().get(view.selected).cloned() {
                    if view.state.verse.contains(&line) {
                        self.note(tr!(
                            "tenhle řádek už ve sloce je",
                            "this line is already in the verse"
                        ));
                    } else {
                        view.state.verse.push(line);
                        let editor = std::mem::take(&mut view.verse_editor);
                        view.verse_editor = rebuild_editor(editor, &view.state.verse);
                    }
                }
            }
            (Step::Form, KeyCode::Char(' ')) => {
                let song = view.entry.song.clone();
                self.toggle_song(&song);
            }
            _ => {}
        }
    }

    /// Step 3 uses the writing workshop; marking stops at four lines.
    fn guide_theme_key(&mut self, key: KeyEvent) {
        let w = &self.workshop;
        match (w.stage, key.code) {
            (Stage::Choose, KeyCode::Backspace) => {}
            (Stage::Select, KeyCode::Char(' ') | KeyCode::Enter) => {
                let already = w.marked.iter().filter(|m| **m).count();
                let this_marked = w.marked.get(w.line_selected).copied().unwrap_or(false);
                if !this_marked && already >= MARKED_LINES {
                    self.note(tr!(
                        "čtyři řádky stačí, nejdřív jeden odznač",
                        "four lines are enough, unmark one first"
                    ));
                } else {
                    self.workshop_key(KeyEvent::from(KeyCode::Char(' ')));
                }
            }
            // The workshop's own sending keys don't belong to the guide.
            (Stage::Select, KeyCode::Char('c') | KeyCode::Char('p') | KeyCode::Backspace) => {}
            _ => self.workshop_key(key),
        }
    }

    pub fn guide_hints(&self) -> Vec<(&'static str, &'static str)> {
        let Some(view) = &self.guide else {
            return Vec::new();
        };
        let step = view.state.step;
        if self.guide_is_typing() {
            return vec![
                (step_label(step.number()), ""),
                ("esc", tr!("hotovo", "done")),
            ];
        }
        if step == Step::Done {
            return vec![
                (step_label(STEP_COUNT), ""),
                ("e", tr!("otevřít v editoru", "open in the editor")),
                ("enter", tr!("na obal", "to the cover")),
            ];
        }
        let mut hints = vec![(step_label(step.number()), ""), ("→", tr!("dál", "next"))];
        if step != Step::Mood {
            hints.push(("←", tr!("zpět", "back")));
        }
        hints.push(("x", tr!("přeskočit", "skip")));
        hints.push(("esc", tr!("ukončit", "quit")));
        hints
    }

    /// The guide's hints: the step first, help last (no side hint, the
    /// step counter matters more here).
    pub fn guide_hints_with_help(&self) -> Vec<(&'static str, &'static str)> {
        let mut hints = self.guide_hints();
        if !self.guide_is_typing() {
            hints.push(("?", tr!("nápověda", "help")));
        }
        hints
    }

    pub fn draw_guide(&self, frame: &mut Frame, area: Rect) {
        let Some(view) = &self.guide else {
            return;
        };
        let p = &self.palette;
        let step = view.state.step;
        let [head, instruction, _, body] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .areas(area);
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(tr!("  průvodce · ", "  guide · "), p.muted()),
                Span::styled(view.entry.title(), p.base()),
                Span::styled("   ", p.muted()),
                Span::styled(step.title().to_string(), p.strong()),
            ]))
            .style(p.base()),
            head,
        );
        let [instruction] = Layout::horizontal([Constraint::Min(1)])
            .horizontal_margin(2)
            .areas(instruction);
        frame.render_widget(
            Paragraph::new(Line::styled(step.instruction(), p.base()))
                .style(p.base())
                .wrap(Wrap { trim: true }),
            instruction,
        );
        match step {
            Step::Mood => self.draw_guide_mood(frame, body, view),
            Step::Position => self.draw_guide_position(frame, body, view),
            Step::Theme => self.draw_guide_theme(frame, body),
            Step::Chorus => self.draw_guide_chorus(frame, body, view),
            Step::ChorusMelody => self.draw_big_lines(frame, body, view, &view.state.chorus),
            Step::Verse => self.draw_guide_verse(frame, body, view),
            Step::Form => {
                let (lines, _) = self.preview_lines(&view.entry.song, 0);
                frame.render_widget(Paragraph::new(lines).style(p.base()), body);
            }
            Step::Done => self.draw_guide_done(frame, body, view),
        }
    }

    fn draw_guide_mood(&self, frame: &mut Frame, area: Rect, view: &GuideView) {
        let p = &self.palette;
        let mut lines = Vec::new();
        for (i, progression) in view.offered.iter().enumerate() {
            let key = progression
                .key()
                .map(|k| k.display_name())
                .unwrap_or_default();
            let style = if i == view.selected {
                p.inverted()
            } else {
                p.strong()
            };
            lines.push(Line::from(vec![
                Span::raw("  "),
                Span::styled(format!(" {:<16}", progression.mood()), style),
            ]));
            lines.push(Line::styled(
                trf!(
                    "    nálada · {key} · {}",
                    "    mood · {key} · {}",
                    chord_chain(&progression.chords())
                ),
                p.muted(),
            ));
            lines.push(Line::styled(
                format!("    {}", progression.description()),
                p.muted(),
            ));
            lines.push(Line::raw(""));
        }
        lines.push(Line::styled(
            tr!(
                "  space pustí vybranou · → vybere a jde dál",
                "  space plays the selected one · → chooses and goes on"
            ),
            p.muted(),
        ));
        frame.render_widget(Paragraph::new(lines).style(p.base()), area);
    }

    fn draw_guide_position(&self, frame: &mut Frame, area: Rect, view: &GuideView) {
        let p = &self.palette;
        let shift = view.state.shift;
        let steps = |n: usize| {
            tr!(
                plural(n, "krok", "kroky", "kroků"),
                melodilna_core::lang::plural_en(n, "step", "steps")
            )
        };
        let word = match shift {
            0 => tr!("výchozí poloha", "starting position").to_string(),
            s if s > 0 => trf!("o {s} {} výš", "{s} {} up", steps(s as usize)),
            s => trf!(
                "o {} {} níž",
                "{} {} down",
                -s,
                steps(s.unsigned_abs() as usize)
            ),
        };
        let key = view
            .state
            .key()
            .map(|k| k.display_name())
            .unwrap_or_default();
        let [words, _, chain, _, hint] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .areas(area);
        let [words] = Layout::horizontal([Constraint::Min(1)])
            .horizontal_margin(2)
            .areas(words);
        frame.render_widget(
            Paragraph::new(word_with_label(
                &word,
                &trf!("posun · tónina {key}", "shift · key {key}"),
                p,
            ))
            .style(p.base()),
            words,
        );
        let active = self.current_marker().map(|m| m.chord);
        frame.render_widget(
            Paragraph::new(self.chain_line(&view.state.progression_chords(), active))
                .style(p.base()),
            chain,
        );
        let mut hints = vec![Line::styled(
            tr!(
                "  + výš · - níž · space smyčka · → tady se mi zpívá dobře",
                "  + up · - down · space loop · → this feels good to sing"
            ),
            p.muted(),
        )];
        if let Some(suggestion) = self.guide_position_suggestion() {
            hints.push(Line::styled(format!("  {suggestion}"), p.muted()));
        }
        frame.render_widget(Paragraph::new(hints).style(p.base()), hint);
    }

    /// The measured voice range, if there is one.
    pub fn voice_range(&self) -> Option<VoiceRange> {
        let settings = self.library.settings().unwrap_or_default();
        VoiceRange::from_settings(&settings.hlas)
    }

    /// The position the measured range suggests for the chosen progression.
    fn suggested_shift(&self) -> Option<i32> {
        let view = self.guide.as_ref()?;
        let range = self.voice_range()?;
        let own_key = melodilna_core::music::key::Key::guess_from(
            &melodilna_core::music::chord::parse_chord_list(&view.state.chords.join(" ")).ok()?,
        )?;
        Some(range.suggest_shift(own_key))
    }

    /// A hint about the position from the measured voice range.
    pub fn guide_position_suggestion(&self) -> Option<String> {
        let shift = self.suggested_shift()?;
        let range = self.voice_range()?;
        let place = match shift {
            0 => tr!("výchozí poloha", "the starting position").to_string(),
            s if s > 0 => trf!("o {s} výš", "{s} up"),
            s => trf!("o {} níž", "{} down", -s),
        };
        Some(trf!(
            "podle tvého rozsahu ({}) se hodí {place}; rozhoduje ale tvoje ucho",
            "for your range ({}) {place} fits; your ear decides, though",
            range.names()
        ))
    }

    fn draw_guide_theme(&self, frame: &mut Frame, area: Rect) {
        let p = &self.palette;
        let [top, rest] = Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).areas(area);
        let marked = self.workshop.marked.iter().filter(|m| **m).count();
        let note = match self.workshop.stage {
            Stage::Choose => tr!(
                "  enter začne hru · j k jiná hra",
                "  enter starts the game · j k another game"
            )
            .to_string(),
            Stage::Writing => tr!("  esc ukončí psaní", "  esc ends the writing").to_string(),
            Stage::Select => {
                trf!(
                    "  označeno {marked} ze {MARKED_LINES} · space označí · → dál",
                    "  marked {marked} of {MARKED_LINES} · space marks · → next"
                )
            }
        };
        frame.render_widget(
            Paragraph::new(Line::styled(note, p.muted())).style(p.base()),
            top,
        );
        self.draw_workshop(frame, rest);
    }

    fn draw_guide_chorus(&self, frame: &mut Frame, area: Rect, view: &GuideView) {
        let p = &self.palette;
        let mut lines = Vec::new();
        if view.state.marked.is_empty() {
            lines.push(Line::styled(
                tr!(
                    "  žádné označené řádky · ← zpět k tématu, nebo x přeskočí",
                    "  no marked lines · ← back to the theme, or x skips"
                ),
                p.muted(),
            ));
        }
        for (i, line) in view.state.marked.iter().enumerate() {
            let place = view
                .state
                .chorus
                .iter()
                .position(|c| c == line)
                .map_or("   ".to_string(), |n| format!("{}. ", n + 1));
            let style = if i == view.selected {
                p.inverted()
            } else {
                p.base()
            };
            lines.push(Line::from(vec![
                Span::styled(format!("  {place}"), p.strong()),
                Span::styled(line.clone(), style),
            ]));
        }
        lines.push(Line::raw(""));
        lines.push(Line::styled(tr!("  refrén", "  chorus"), p.muted()));
        for line in &view.state.chorus {
            lines.push(Line::styled(format!("  {line}"), p.strong()));
        }
        lines.push(Line::raw(""));
        lines.push(Line::styled(
            tr!(
                "  space vybere řádek · o prohodí pořadí · → dál",
                "  space picks a line · o swaps the order · → next"
            ),
            p.muted(),
        ));
        frame.render_widget(Paragraph::new(lines).style(p.base()), area);
    }

    /// Lyrics in large: bold, centered, with air around them.
    fn draw_big_lines(&self, frame: &mut Frame, area: Rect, view: &GuideView, text: &[String]) {
        let p = &self.palette;
        let mut lines = vec![Line::raw("")];
        if text.is_empty() {
            lines.push(Line::styled(
                tr!("zatím bez textu", "no lyrics yet"),
                p.muted(),
            ));
        }
        for line in text {
            lines.push(Line::styled(line.to_uppercase(), p.strong()));
            lines.push(Line::raw(""));
        }
        let active = self.current_marker().map(|m| m.chord);
        let mut chain = self.chain_line(&view.state.progression_chords(), active);
        chain.spans.remove(0);
        lines.push(chain);
        lines.push(Line::raw(""));
        lines.push(Line::styled(
            tr!("space smyčka · → dál", "space loop · → next"),
            p.muted(),
        ));
        frame.render_widget(
            Paragraph::new(lines)
                .style(p.base())
                .alignment(Alignment::Center),
            area,
        );
    }

    fn draw_guide_verse(&self, frame: &mut Frame, area: Rect, view: &GuideView) {
        let p = &self.palette;
        let [left, right] =
            Layout::horizontal([Constraint::Min(30), Constraint::Length(32)]).areas(area);
        if view.editing {
            let [editor] = Layout::horizontal([Constraint::Min(1)])
                .horizontal_margin(2)
                .areas(left);
            frame.render_widget(&view.verse_editor, editor);
        } else {
            let mut lines: Vec<Line> = Vec::new();
            for line in &view.state.verse {
                lines.push(Line::styled(format!("  {line}"), p.strong()));
            }
            let missing = VERSE_LINES.saturating_sub(view.state.verse.len());
            for _ in 0..missing {
                lines.push(Line::styled("  ·", p.muted()));
            }
            lines.push(Line::raw(""));
            lines.push(Line::styled(
                tr!(
                    "  e psát · space smyčka · → dál",
                    "  e write · space loop · → next"
                ),
                p.muted(),
            ));
            frame.render_widget(Paragraph::new(lines).style(p.base()), left);
        }
        let leftover = view.state.leftover_lines();
        let mut lines = vec![Line::styled(
            tr!("zbylé označené řádky", "other marked lines"),
            p.muted(),
        )];
        if leftover.is_empty() {
            lines.push(Line::styled(tr!("žádné", "none"), p.muted()));
        }
        for (i, line) in leftover.iter().enumerate() {
            let style = if i == view.selected && !view.editing {
                p.inverted()
            } else {
                p.base()
            };
            lines.push(Line::styled(line.clone(), style));
        }
        if !leftover.is_empty() {
            lines.push(Line::styled(
                tr!("v vezme řádek do sloky", "v takes the line into the verse"),
                p.muted(),
            ));
        }
        frame.render_widget(Paragraph::new(lines).style(p.base()), right);
    }

    fn draw_guide_done(&self, frame: &mut Frame, area: Rect, view: &GuideView) {
        let p = &self.palette;
        let missing = guide::sketches_to_gate(view.finished_sketches);
        let gate = if missing == 0 {
            tr!(
                "brána je otevřená: máš tři dokončené skici",
                "the gate is open: you have three finished sketches"
            )
            .to_string()
        } else if melodilna_core::lang::is_en() {
            format!(
                "{missing} more {} to the gate",
                melodilna_core::lang::plural_en(missing, "sketch", "sketches")
            )
        } else {
            format!(
                "do brány {} ještě {missing} {}",
                plural(missing, "zbývá", "zbývají", "zbývá"),
                plural(missing, "skica", "skici", "skic")
            )
        };
        let lines = vec![
            Line::raw(""),
            Line::styled(format!("  {}", view.entry.title()), p.strong()),
            Line::styled(
                format!(
                    "  [{}]",
                    melodilna_core::song::SongStatus::InProgress.word()
                ),
                p.base(),
            ),
            Line::raw(""),
            Line::styled(
                trf!(
                    "  dokončené skici {}",
                    "  finished sketches {}",
                    view.finished_sketches
                ),
                p.base(),
            ),
            Line::styled(format!("  {gate}"), p.muted()),
            Line::raw(""),
            Line::styled(
                tr!(
                    "  e otevře píseň v editoru · enter tě vrátí na obal",
                    "  e opens the song in the editor · enter takes you back to the cover"
                ),
                p.muted(),
            ),
        ];
        frame.render_widget(Paragraph::new(lines).style(p.base()), area);
    }
}

/// How to move in the guide.
#[derive(Debug, Clone, Copy)]
enum Move {
    Next,
    Back,
    Skip,
}

/// "krok 1 z 8" ... as static strings for the hint line.
const STEP_LABELS_CS: [&str; STEP_COUNT as usize] = [
    "krok 1 z 8",
    "krok 2 z 8",
    "krok 3 z 8",
    "krok 4 z 8",
    "krok 5 z 8",
    "krok 6 z 8",
    "krok 7 z 8",
    "krok 8 z 8",
];

const STEP_LABELS_EN: [&str; STEP_COUNT as usize] = [
    "step 1 of 8",
    "step 2 of 8",
    "step 3 of 8",
    "step 4 of 8",
    "step 5 of 8",
    "step 6 of 8",
    "step 7 of 8",
    "step 8 of 8",
];

/// The hint label of a step (1 to 8).
fn step_label(number: u8) -> &'static str {
    tr!(STEP_LABELS_CS, STEP_LABELS_EN)[number as usize - 1]
}

/// Non-empty, trimmed lines.
fn trimmed_lines(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

/// A text area with new lines, keeping its look, cursor at the end.
fn rebuild_editor(old: TextArea<'static>, lines: &[String]) -> TextArea<'static> {
    let mut editor = TextArea::new(if lines.is_empty() {
        vec![String::new()]
    } else {
        lines.to_vec()
    });
    editor.set_style(old.style());
    editor.set_cursor_line_style(old.cursor_line_style());
    editor.set_cursor_style(old.cursor_style());
    editor.set_placeholder_text(old.placeholder_text().to_string());
    if let Some(style) = old.placeholder_style() {
        editor.set_placeholder_style(style);
    }
    editor.move_cursor(CursorMove::Bottom);
    editor.move_cursor(CursorMove::End);
    editor
}
