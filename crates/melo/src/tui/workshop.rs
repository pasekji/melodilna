//! Side A: the writing workshop. Pick a game, write against the tape
//! counter, then mark the strongest lines and send them on.

use super::app::{App, ScreenA};
use super::overlays::{PickerPurpose, PickerState};
use melodilna_core::games::{self, GameKind, Packs, clamp_minutes, writing_lines};
use melodilna_core::ideas::IdeaKind;
use melodilna_core::library::{GAMES_DIR, IDEAS_DIR};
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};
use ratatui_textarea::TextArea;
use std::time::Instant;

/// Where the workshop is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// Choosing a game.
    Choose,
    /// Writing against the counter.
    Writing,
    /// Marking the strongest lines.
    Select,
}

/// State of the workshop.
pub struct Workshop {
    pub packs: Packs,
    pub games: Vec<GameKind>,
    pub selected: usize,
    pub minutes: u32,
    /// "Bez mazání": no deleting while writing.
    pub no_delete: bool,
    pub stage: Stage,
    pub game: Option<GameKind>,
    pub prompt: String,
    pub editor: TextArea<'static>,
    pub started: Option<Instant>,
    /// Counter value when writing stopped.
    pub stopped_at: u32,
    pub time_up_noted: bool,
    pub lines: Vec<String>,
    pub marked: Vec<bool>,
    pub line_selected: usize,
    pub rng: fastrand::Rng,
}

impl Workshop {
    pub fn new(packs: Packs, minutes: u32, rng: fastrand::Rng) -> Self {
        let games = packs.games();
        Workshop {
            packs,
            games,
            selected: 0,
            minutes: clamp_minutes(minutes),
            no_delete: false,
            stage: Stage::Choose,
            game: None,
            prompt: String::new(),
            editor: TextArea::default(),
            started: None,
            stopped_at: 0,
            time_up_noted: false,
            lines: Vec::new(),
            marked: Vec::new(),
            line_selected: 0,
            rng,
        }
    }

    /// Seconds written so far (the tape counter).
    pub fn elapsed(&self) -> u32 {
        match (self.stage, self.started) {
            (Stage::Writing, Some(start)) => (start.elapsed().as_secs() as u32).min(999),
            _ => self.stopped_at,
        }
    }

    pub fn time_left(&self) -> u32 {
        (self.minutes * 60).saturating_sub(self.elapsed())
    }

    pub fn marked_lines(&self) -> Vec<String> {
        self.lines
            .iter()
            .zip(&self.marked)
            .filter(|(_, m)| **m)
            .map(|(l, _)| l.trim().to_string())
            .collect()
    }
}

/// Keys that delete text, blocked in the no-delete mode.
fn deletes(key: &KeyEvent) -> bool {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    match key.code {
        KeyCode::Backspace | KeyCode::Delete => true,
        KeyCode::Char('h' | 'd' | 'w' | 'k' | 'u' | 'x') if ctrl => true,
        KeyCode::Char(_) if alt => true,
        _ => false,
    }
}

impl App {
    /// Reloads the game packs (they may have changed on disk).
    pub fn open_workshop(&mut self) {
        let packs = Packs::load(&self.library.path(GAMES_DIR));
        self.workshop.games = packs.games();
        self.workshop.packs = packs;
        self.workshop.selected = self
            .workshop
            .selected
            .min(self.workshop.games.len().saturating_sub(1));
        self.workshop.stage = Stage::Choose;
        self.screen_a = ScreenA::Workshop;
    }

    pub fn workshop_is_writing(&self) -> bool {
        self.screen_a == ScreenA::Workshop && self.workshop.stage == Stage::Writing
    }

    /// Prepares the workshop for a game picked by short name (the guide's theme step).
    pub fn prepare_workshop(&mut self, game: &str, minutes: u32) {
        let packs = Packs::load(&self.library.path(GAMES_DIR));
        self.workshop.games = packs.games();
        self.workshop.packs = packs;
        self.workshop.selected = self
            .workshop
            .games
            .iter()
            .position(|g| g.slug() == game)
            .unwrap_or(0);
        self.workshop.minutes = clamp_minutes(minutes);
        self.workshop.stage = Stage::Choose;
    }

    pub fn start_game(&mut self) {
        let palette = self.palette;
        let w = &mut self.workshop;
        let Some(game) = w.games.get(w.selected).cloned() else {
            return;
        };
        w.prompt = w.packs.prompt(&game, &mut w.rng);
        w.game = Some(game);
        let mut editor = TextArea::default();
        editor.set_style(palette.base());
        editor.set_cursor_line_style(palette.base());
        editor.set_cursor_style(palette.inverted());
        editor.set_placeholder_text(tr!(
            "piš, co tě napadne · esc konec",
            "write whatever comes · esc ends"
        ));
        editor.set_placeholder_style(palette.muted());
        w.editor = editor;
        w.started = Some(Instant::now());
        w.stopped_at = 0;
        w.time_up_noted = false;
        w.stage = Stage::Writing;
        self.session.activity(tr!("dílna textu", "lyrics workshop"));
    }

    pub fn finish_game(&mut self) {
        let w = &mut self.workshop;
        w.stopped_at = w.elapsed();
        let text = w.editor.lines().join("\n");
        w.lines = writing_lines(&text);
        w.marked = vec![false; w.lines.len()];
        w.line_selected = 0;
        if w.lines.is_empty() {
            w.stage = Stage::Choose;
            self.note(tr!(
                "nic nenapsáno, nic se neukládá",
                "nothing written, nothing saved"
            ));
            return;
        }
        w.stage = Stage::Select;
        let game = w.game.clone().unwrap_or(GameKind::Senses);
        let prompt = w.prompt.clone();
        let dir = self.library.path(IDEAS_DIR).join("dilna");
        match games::save_writing(&dir, &game, &prompt, &text, self.clock.now()) {
            Ok(path) => {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                self.session
                    .created(trf!("zápis z dílny {name}", "workshop writing {name}"));
                self.note(tr!(
                    "zápis je uložený · označ nejsilnější řádky",
                    "the writing is saved · mark the strongest lines"
                ));
            }
            Err(e) => self.error(&trf!(
                "Zápis se neuložil: {e}",
                "The writing wasn't saved: {e}"
            )),
        }
    }

    /// Sends the marked lines to the capture file.
    fn marked_to_capture(&mut self) {
        let lines = self.workshop.marked_lines();
        if lines.is_empty() {
            self.note(tr!(
                "nejdřív označ řádky mezerníkem",
                "mark lines with space first"
            ));
            return;
        }
        for line in &lines {
            self.capture(IdeaKind::Line, line);
        }
        self.note(&trf!(
            "{} řádků je na obalu",
            "{} lines are on the cover",
            lines.len()
        ));
    }

    /// Appends the marked lines to the song at `index` of the cover list.
    pub fn marked_to_song(&mut self, index: usize) {
        let lines = self.workshop.marked_lines();
        let Some((_, entry)) = self.songs.get(index) else {
            return;
        };
        let mut entry = entry.clone();
        let mut block = vec![tr!("{comment: z dílny}", "{comment: from the workshop}").to_string()];
        block.extend(lines);
        entry.song.append_lyrics(None, &block);
        match self.save_entry(&mut entry) {
            Ok(false) => {}
            Ok(true) => {
                self.session.activity(tr!("psaní", "writing"));
                self.reload();
                self.note(&trf!(
                    "řádky jsou na konci písně {}",
                    "the lines are at the end of the song {}",
                    entry.title()
                ));
            }
            Err(e) => self.error(&trf!(
                "Píseň se neuložila: {e}",
                "The song wasn't saved: {e}"
            )),
        }
    }

    pub fn workshop_key(&mut self, key: KeyEvent) {
        match self.workshop.stage {
            Stage::Choose => match key.code {
                KeyCode::Esc | KeyCode::Backspace => self.screen_a = ScreenA::Cover,
                KeyCode::Down | KeyCode::Char('j') => {
                    let w = &mut self.workshop;
                    w.selected = (w.selected + 1).min(w.games.len().saturating_sub(1));
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    self.workshop.selected = self.workshop.selected.saturating_sub(1);
                }
                KeyCode::Enter => self.start_game(),
                KeyCode::Char('m') => self.workshop.no_delete = !self.workshop.no_delete,
                KeyCode::Char('+') | KeyCode::Char('=') => {
                    self.workshop.minutes = clamp_minutes(self.workshop.minutes + 1);
                }
                KeyCode::Char('-') => {
                    self.workshop.minutes = clamp_minutes(self.workshop.minutes.saturating_sub(1));
                }
                _ => {}
            },
            Stage::Writing => {
                if key.code == KeyCode::Esc {
                    self.finish_game();
                    return;
                }
                if self.workshop.no_delete && deletes(&key) {
                    return;
                }
                self.workshop.editor.input(key);
            }
            Stage::Select => {
                let count = self.workshop.lines.len();
                match key.code {
                    KeyCode::Esc | KeyCode::Backspace => self.workshop.stage = Stage::Choose,
                    KeyCode::Down | KeyCode::Char('j') => {
                        let w = &mut self.workshop;
                        w.line_selected = (w.line_selected + 1).min(count.saturating_sub(1));
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        self.workshop.line_selected = self.workshop.line_selected.saturating_sub(1);
                    }
                    KeyCode::Char(' ') | KeyCode::Enter => {
                        let w = &mut self.workshop;
                        if let Some(mark) = w.marked.get_mut(w.line_selected) {
                            *mark = !*mark;
                        }
                    }
                    KeyCode::Char('c') => self.marked_to_capture(),
                    KeyCode::Char('p') => {
                        if self.workshop.marked_lines().is_empty() {
                            self.note(tr!(
                                "nejdřív označ řádky mezerníkem",
                                "mark lines with space first"
                            ));
                        } else if self.songs.is_empty() {
                            self.error(tr!("Nejdřív založ píseň.", "Create a song first."));
                        } else {
                            let items = self
                                .songs
                                .iter()
                                .map(|(n, e)| {
                                    (
                                        format!("{n:02} {}", e.title()),
                                        format!("[{}]", e.song.status().word()),
                                    )
                                })
                                .collect();
                            self.open_picker(PickerState {
                                title: tr!("poslat do písně", "send to a song").into(),
                                items,
                                selected: 0,
                                purpose: PickerPurpose::LinesToSong,
                                hint: tr!(
                                    "enter připsat na konec písně  esc zpět",
                                    "enter append to the end of the song  esc back"
                                )
                                .into(),
                            });
                        }
                    }
                    _ => {}
                }
            }
        }
        if self.workshop.stage == Stage::Writing
            && self.workshop.time_left() == 0
            && !self.workshop.time_up_noted
        {
            self.workshop.time_up_noted = true;
            self.note(tr!(
                "čas vypršel · dopiš větu a esc",
                "time is up · finish the sentence and esc"
            ));
        }
    }

    pub fn workshop_hints(&self) -> Vec<(&'static str, &'static str)> {
        match self.workshop.stage {
            Stage::Choose => vec![
                ("enter", tr!("začít", "start")),
                ("m", tr!("bez mazání", "no deleting")),
                ("+ -", tr!("minuty", "minutes")),
                ("esc", tr!("obal", "cover")),
            ],
            Stage::Writing => vec![("esc", tr!("konec hry", "end game"))],
            Stage::Select => vec![
                ("space", tr!("označit", "mark")),
                ("c", tr!("do záchytu", "to capture")),
                ("p", tr!("do písně", "to a song")),
                ("esc", tr!("hry", "games")),
            ],
        }
    }

    pub fn draw_workshop(&self, frame: &mut Frame, area: Rect) {
        let p = &self.palette;
        let w = &self.workshop;
        let deleting = if w.no_delete {
            tr!("bez mazání", "no deleting")
        } else {
            tr!("mazání povolené", "deleting allowed")
        };
        match w.stage {
            Stage::Choose => {
                let mut lines = vec![
                    Line::from(vec![
                        Span::styled(tr!("  dílna textu", "  lyrics workshop"), p.strong()),
                        Span::styled(
                            trf!(
                                "   hra na {} min · {deleting}",
                                "   {}-minute game · {deleting}",
                                w.minutes
                            ),
                            p.muted(),
                        ),
                    ]),
                    Line::raw(""),
                ];
                for (i, game) in w.games.iter().enumerate() {
                    let name = format!("  {:<26}", game.name());
                    if i == w.selected {
                        let row = format!("{name}{}", game.description());
                        let width = area.width as usize;
                        lines.push(Line::styled(format!("{row:<width$}"), p.inverted()));
                    } else {
                        lines.push(Line::from(vec![
                            Span::styled(name, p.base()),
                            Span::styled(game.description(), p.muted()),
                        ]));
                    }
                }
                lines.push(Line::raw(""));
                lines.push(Line::styled(
                    tr!(
                        "  zadání jsou anglicky · vlastní balíčky patří do složky hry/",
                        "  prompts are in English · your own packs go in the hry/ folder"
                    ),
                    p.muted(),
                ));
                frame.render_widget(Paragraph::new(lines).style(p.base()), area);
            }
            Stage::Writing => {
                let [head, prompt, rule, editor] = Layout::vertical([
                    Constraint::Length(1),
                    Constraint::Length(3),
                    Constraint::Length(1),
                    Constraint::Min(1),
                ])
                .areas(area);
                let left = w.time_left();
                let name = w.game.as_ref().map(|g| g.name()).unwrap_or_default();
                frame.render_widget(
                    Paragraph::new(Line::from(vec![
                        Span::styled(format!("  {name}"), p.strong()),
                        Span::styled(
                            trf!(
                                "   {deleting} · zbývá {}:{:02}",
                                "   {deleting} · {}:{:02} left",
                                left / 60,
                                left % 60
                            ),
                            p.muted(),
                        ),
                    ]))
                    .style(p.base()),
                    head,
                );
                let [prompt] = Layout::horizontal([Constraint::Min(1)])
                    .horizontal_margin(2)
                    .areas(prompt);
                frame.render_widget(
                    Paragraph::new(Line::styled(w.prompt.clone(), p.base()))
                        .style(p.base())
                        .wrap(Wrap { trim: true }),
                    prompt,
                );
                frame.render_widget(
                    Paragraph::new(Line::styled(
                        format!("  {}", "─".repeat(area.width.saturating_sub(4) as usize)),
                        p.muted(),
                    ))
                    .style(p.base()),
                    rule,
                );
                let [editor_area] = Layout::horizontal([Constraint::Min(1)])
                    .horizontal_margin(2)
                    .areas(editor);
                frame.render_widget(&w.editor, editor_area);
            }
            Stage::Select => {
                let mut lines = vec![
                    Line::styled(tr!("  nejsilnější řádky", "  strongest lines"), p.strong()),
                    Line::styled(
                        if self.screen_a == ScreenA::Guide {
                            tr!("  space označí řádek", "  space marks a line")
                        } else {
                            tr!(
                                "  space označí · c pošle do záchytu · p připíše do písně",
                                "  space marks · c sends to capture · p appends to a song"
                            )
                        },
                        p.muted(),
                    ),
                    Line::raw(""),
                ];
                let visible = area.height.saturating_sub(3) as usize;
                let first = w.line_selected.saturating_sub(visible.saturating_sub(1));
                for (i, line) in w.lines.iter().enumerate().skip(first).take(visible) {
                    let mark = if w.marked[i] { "[x]" } else { "[ ]" };
                    let row = format!("  {mark} {}", line.trim());
                    if i == w.line_selected {
                        let width = area.width as usize;
                        lines.push(Line::styled(format!("{row:<width$}"), p.inverted()));
                    } else {
                        lines.push(Line::styled(row, p.base()));
                    }
                }
                frame.render_widget(Paragraph::new(lines).style(p.base()), area);
            }
        }
    }
}
