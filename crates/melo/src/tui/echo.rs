//! Side B: Ozvěna, playful exercises for hitting notes with the voice.
//!
//! The tool always plays first and listens afterwards, so no headphones are
//! needed: microphone samples that arrive while it plays are thrown away.
//! The logic (tasks, judging, the round) lives in `melodilna_core::echo`;
//! this module plays, listens and shows the answers.

use super::app::{App, ScreenB};
use crate::mic::Mic;
use chrono::{DateTime, Local};
use melodilna_core::audio::pitch::{Frame, PitchTracker, Verdict, longest_note};
use melodilna_core::audio::sequencer::note_sequence;
use melodilna_core::audio::synth::Instrument;
use melodilna_core::echo::{
    FIND_HOLD, FIND_TIMEOUT, Game, HoldJudge, LIFT_HOLD, LIFT_TIMEOUT, NOTE_SECONDS, NoteResult,
    PAIR_SECONDS, ROUND_TASKS, Round, Strictness, Task, TaskOutcome, evaluate_row,
};
use melodilna_core::folder::SETTINGS_FILE;
use melodilna_core::session::{self, EchoRound};
use melodilna_core::settings::save_voice_range;
use melodilna_core::voice::{VoiceRange, note_name};
use ratatui::Frame as TuiFrame;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use std::time::Instant;

/// Seconds of listening for one end of the voice range.
const MEASURE_SECONDS: f32 = 4.0;
/// Seconds the target note of výtah sounds.
const LIFT_NOTE_SECONDS: f32 = 1.2;
/// Seconds the note of najdi tón sounds (once).
const FIND_NOTE_SECONDS: f32 = 1.0;
/// Quiet time after the tool plays, before it listens (the room rings out).
const AFTER_PLAY_SECONDS: f32 = 0.25;

/// Where the screen is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Choosing the game and the strictness.
    Setup,
    /// Measuring the voice range: which end, and listening or not.
    Measure { high: bool, listening: bool },
    /// The range is measured; enter goes on.
    Measured,
    /// The tool plays the task.
    Playing,
    /// The tool listens.
    Listening,
    /// The answer of a task.
    Feedback,
    /// The round is over.
    Summary,
}

/// The Ozvěna screen.
pub struct EchoView {
    pub selected: usize,
    pub strictness: Strictness,
    pub phase: Phase,
    pub round: Option<Round>,
    pub task: Option<Task>,
    /// The first try of a task counts; retries are practice.
    pub first_try: bool,
    /// Pair of střídačka being played (0 to 3).
    pub pair: usize,
    /// Answers of the pairs sung so far (střídačka).
    pub pair_results: Vec<NoteResult>,
    pub tracker: Option<PitchTracker>,
    pub frames: Vec<Frame>,
    /// Seconds of microphone audio heard in this listening phase.
    pub heard: f32,
    pub hold: Option<HoldJudge>,
    pub outcome: Option<TaskOutcome>,
    pub mic: Option<Mic>,
    /// When the tool started playing (real sound only).
    pub playing_since: Option<(Instant, f32)>,
    pub round_started: Option<(DateTime<Local>, Instant)>,
    /// The measured low end, waiting for the high one.
    pub measured_low: Option<f32>,
    pub measured: Option<VoiceRange>,
    /// The user skipped measuring: use the careful default range.
    pub skipped_measuring: bool,
    /// Start a round right after measuring.
    pub start_after_measure: bool,
    pub summary: Option<String>,
    pub zero_signal_noted: bool,
    /// The hint about a too quiet microphone was shown.
    pub weak_signal_noted: bool,
    pub seed: u64,
}

impl EchoView {
    pub fn new(seed: u64) -> Self {
        EchoView {
            selected: 0,
            strictness: Strictness::default(),
            phase: Phase::Setup,
            round: None,
            task: None,
            first_try: true,
            pair: 0,
            pair_results: Vec::new(),
            tracker: None,
            frames: Vec::new(),
            heard: 0.0,
            hold: None,
            outcome: None,
            mic: None,
            playing_since: None,
            round_started: None,
            measured_low: None,
            measured: None,
            skipped_measuring: false,
            start_after_measure: false,
            summary: None,
            zero_signal_noted: false,
            weak_signal_noted: false,
            seed,
        }
    }

    pub fn game(&self) -> Game {
        Game::ALL[self.selected.min(Game::ALL.len() - 1)]
    }

    /// Is a round being played (for the tape counter)?
    pub fn in_round(&self) -> bool {
        self.round.is_some()
            && matches!(
                self.phase,
                Phase::Playing | Phase::Listening | Phase::Feedback | Phase::Summary
            )
    }
}

impl App {
    /// The voice range to use: measured, or the careful default.
    fn echo_range(&self) -> Option<VoiceRange> {
        self.echo
            .measured
            .or_else(|| self.voice_range())
            .or(self.echo.skipped_measuring.then_some(VoiceRange::DEFAULT))
    }

    /// Opens the microphone if it is not open yet. Returns false (and says why) when it fails.
    fn ensure_mic(&mut self) -> bool {
        if self.echo.mic.is_some() {
            return true;
        }
        let audio = self.library.local_settings().unwrap_or_default().zvuk;
        match Mic::open(&audio) {
            Ok(mic) => {
                self.echo.mic = Some(mic);
                true
            }
            Err(e) => {
                self.error(&trf!(
                    "Mikrofon nejde otevřít. {e}",
                    "The microphone can't be opened. {e}"
                ));
                false
            }
        }
    }

    /// Opens the Ozvěna screen with a game and strictness (from the shell).
    pub fn open_echo(&mut self, game: Option<Game>, strictness: Option<Strictness>) {
        self.side = super::app::Side::B;
        self.screen_b = ScreenB::Echo;
        if let Some(strictness) = strictness {
            self.echo.strictness = strictness;
        }
        if let Some(game) = game {
            self.echo.selected = Game::ALL.iter().position(|g| *g == game).unwrap_or(0);
            self.start_round();
        }
    }

    /// Starts a round, or the measurement first when the range is unknown.
    pub fn start_round(&mut self) {
        let Some(range) = self.echo_range() else {
            self.echo.start_after_measure = true;
            self.start_measure();
            return;
        };
        if !self.ensure_mic() {
            return;
        }
        let game = self.echo.game();
        let seed = self.echo.seed;
        self.echo.seed = self.echo.seed.wrapping_add(1);
        self.echo.round = Some(Round::new(game, self.echo.strictness, range, seed));
        self.echo.round_started = Some((self.clock.now(), Instant::now()));
        self.echo.summary = None;
        self.session.activity(tr!("ozvěna", "echo"));
        self.next_echo_task();
    }

    fn next_echo_task(&mut self) {
        let task = self.echo.round.as_mut().and_then(|r| r.next_task());
        match task {
            Some(task) => {
                self.echo.task = Some(task);
                self.echo.first_try = true;
                self.start_task();
            }
            None => self.end_round(),
        }
    }

    /// Plays the task from its start (also a retry).
    fn start_task(&mut self) {
        self.echo.pair = 0;
        self.echo.pair_results.clear();
        self.echo.outcome = None;
        self.play_task_part();
    }

    /// Plays what the user should sing next, then listens.
    fn play_task_part(&mut self) {
        let Some(task) = self.echo.task.clone() else {
            return;
        };
        let (notes, seconds): (Vec<u8>, f32) = match task.game {
            Game::Echo => (task.notes.clone(), NOTE_SECONDS),
            Game::Lift => (task.notes.clone(), LIFT_NOTE_SECONDS),
            Game::Find => (task.notes.clone(), FIND_NOTE_SECONDS),
            Game::Alternate => (
                task.notes.clone(),
                PAIR_SECONDS[self.echo.pair.min(PAIR_SECONDS.len() - 1)],
            ),
        };
        self.echo.hold = None;
        self.echo.frames.clear();
        if self.player.has_sound() {
            let pattern =
                note_sequence(&notes, seconds, Instrument::Piano, self.player.sample_rate);
            let length = pattern.length as f32 / self.player.sample_rate as f32;
            self.player.set_instrument(Instrument::Piano);
            self.player.play(pattern);
            self.playing = None;
            self.echo.playing_since = Some((Instant::now(), length + AFTER_PLAY_SECONDS));
            self.echo.phase = Phase::Playing;
        } else {
            // Without sound (tests) the listening starts right away.
            self.start_listening();
        }
    }

    fn start_listening(&mut self) {
        let sample_rate = self.echo.mic.as_ref().map_or(48_000, |m| m.sample_rate());
        // What the microphone heard while the tool played is thrown away.
        if let Some(mic) = &mut self.echo.mic {
            let _ = mic.take();
        }
        self.echo.tracker = Some(PitchTracker::new(sample_rate));
        self.echo.frames.clear();
        self.echo.heard = 0.0;
        self.echo.playing_since = None;
        let tolerance = self.echo.strictness.tolerance();
        self.echo.hold = self.echo.task.as_ref().and_then(|t| match t.game {
            Game::Lift => Some(HoldJudge::new(t.notes[0], tolerance, LIFT_HOLD)),
            Game::Find => Some(HoldJudge::new(t.notes[0], tolerance, FIND_HOLD)),
            _ => None,
        });
        self.echo.phase = Phase::Listening;
    }

    /// Takes new microphone audio into the tracker; returns the new frames.
    fn listen_more(&mut self) -> Vec<Frame> {
        let (Some(mic), Some(tracker)) = (&mut self.echo.mic, &mut self.echo.tracker) else {
            return Vec::new();
        };
        let samples = mic.take();
        self.echo.heard += samples.len() as f32 / mic.sample_rate() as f32;
        let frames = tracker.push(&samples);
        self.echo.frames.extend(frames.iter().copied());
        if !self.echo.zero_signal_noted && self.echo.heard > 1.0 && mic.is_silent_zero() {
            self.echo.zero_signal_noted = true;
            self.error(&Mic::permission_hint());
        }
        frames
    }

    /// Housekeeping: ends playing, follows listening, finishes tasks.
    pub fn echo_tick(&mut self) {
        match self.echo.phase {
            Phase::Playing => {
                if let Some((since, seconds)) = self.echo.playing_since
                    && since.elapsed().as_secs_f32() >= seconds
                {
                    self.start_listening();
                }
            }
            Phase::Listening => {
                let frames = self.listen_more();
                let Some(task) = self.echo.task.clone() else {
                    return;
                };
                match task.game {
                    Game::Lift | Game::Find => {
                        if let Some(hold) = &mut self.echo.hold {
                            for frame in &frames {
                                hold.feed(frame);
                            }
                        }
                        let timeout = if task.game == Game::Lift {
                            LIFT_TIMEOUT
                        } else {
                            FIND_TIMEOUT
                        };
                        let done = self.echo.hold.as_ref().is_some_and(|h| h.is_done());
                        if done || self.echo.heard >= timeout {
                            self.finish_listening();
                        }
                    }
                    Game::Echo | Game::Alternate => {
                        if self.echo.heard >= task.listen_seconds(self.echo.pair) {
                            self.finish_listening();
                        }
                    }
                }
            }
            Phase::Measure {
                high,
                listening: true,
            } => {
                let _ = self.listen_more();
                if self.echo.heard >= MEASURE_SECONDS {
                    self.finish_measure(high);
                }
            }
            _ => {}
        }
    }

    /// Judges what was sung and shows the answer.
    fn finish_listening(&mut self) {
        let Some(task) = self.echo.task.clone() else {
            return;
        };
        self.note_weak_signal();
        let tolerance = self.echo.strictness.tolerance();
        let outcome = match task.game {
            Game::Echo => {
                TaskOutcome::from_row(evaluate_row(&task.notes, &self.echo.frames, tolerance))
            }
            Game::Lift | Game::Find => match &self.echo.hold {
                Some(hold) => TaskOutcome::from_hold(hold),
                None => TaskOutcome::from_row(Vec::new()),
            },
            Game::Alternate => {
                let pair = evaluate_row(&task.notes, &self.echo.frames, tolerance);
                self.echo.pair_results.extend(pair);
                self.echo.pair += 1;
                if self.echo.pair < PAIR_SECONDS.len() {
                    // Next pair, a little faster.
                    self.play_task_part();
                    return;
                }
                TaskOutcome::from_row(self.echo.pair_results.clone())
            }
        };
        if self.echo.first_try
            && let Some(round) = &mut self.echo.round
        {
            round.record(&outcome);
        }
        self.echo.first_try = false;
        self.echo.outcome = Some(outcome);
        self.echo.phase = Phase::Feedback;
    }

    /// Nothing was heard and the microphone is quiet: say once what to do,
    /// so a missed note is not taken for a missed pitch.
    fn note_weak_signal(&mut self) {
        let heard_nothing = self.echo.frames.iter().all(|f| f.judged_midi().is_none());
        let weak = self.echo.mic.as_ref().is_some_and(|m| m.is_weak());
        if heard_nothing && weak && !self.echo.weak_signal_noted {
            self.echo.weak_signal_noted = true;
            self.error(crate::mic::weak_short());
        }
    }

    /// Ends the round: the note on the cover and the session log.
    fn end_round(&mut self) {
        self.player.stop();
        let Some(round) = &self.echo.round else {
            self.echo.phase = Phase::Setup;
            return;
        };
        self.echo.summary = Some(round.summary());
        if round.tasks_done() > 0
            && let Some((started, instant)) = self.echo.round_started
        {
            let seconds = instant.elapsed().as_secs() as u32;
            let record = EchoRound::record(round, started, seconds);
            if let Err(e) = session::append(&self.library.sessions_path(), &record) {
                self.error(&trf!(
                    "Kolo se nezapsalo do záznamu sezení: {e}",
                    "The round wasn't written to the session log: {e}"
                ));
            }
        }
        self.echo.phase = Phase::Summary;
    }

    fn skip_task(&mut self) {
        if self.echo.first_try
            && let Some(round) = &mut self.echo.round
        {
            round.skip();
        }
        self.player.stop();
        self.next_echo_task();
    }

    // ----- measuring the range -------------------------------------------

    pub fn start_measure(&mut self) {
        self.echo.measured_low = None;
        self.echo.phase = Phase::Measure {
            high: false,
            listening: false,
        };
    }

    fn measure_listen(&mut self, high: bool) {
        if !self.ensure_mic() {
            return;
        }
        self.start_listening();
        self.echo.hold = None;
        self.echo.phase = Phase::Measure {
            high,
            listening: true,
        };
    }

    fn finish_measure(&mut self, high: bool) {
        let note = longest_note(&self.echo.frames).map(|n| n.midi);
        let Some(note) = note else {
            let weak = self.echo.mic.as_ref().is_some_and(|m| m.is_weak());
            if weak {
                self.error(crate::mic::weak_short());
            } else {
                self.error(tr!(
                    "Žádný držený tón jsem neslyšel. Zkus to znovu, tón chvíli drž.",
                    "I didn't hear a held note. Try again and hold the note for a while."
                ));
            }
            self.echo.phase = Phase::Measure {
                high,
                listening: false,
            };
            return;
        };
        if !high {
            self.echo.measured_low = Some(note);
            self.echo.phase = Phase::Measure {
                high: true,
                listening: false,
            };
            return;
        }
        let low = self.echo.measured_low.unwrap_or(note);
        match VoiceRange::from_measured(low, note) {
            Some(range) => {
                let path = self.library.root.join(SETTINGS_FILE);
                if let Err(e) = save_voice_range(&path, range.low, range.high) {
                    self.error(&trf!(
                        "Rozsah se neuložil: {e}",
                        "The range wasn't saved: {e}"
                    ));
                }
                self.echo.measured = Some(range);
                self.echo.phase = Phase::Measured;
            }
            None => {
                self.error(
                    tr!("Oba tóny jsou skoro stejně vysoko. Zkus to znovu: dole níž, nahoře výš.", "Both notes are almost the same height. Try again: lower at the bottom, higher at the top."),
                );
                self.start_measure();
            }
        }
    }

    // ----- keys ----------------------------------------------------------

    pub fn echo_key(&mut self, key: KeyEvent) {
        match self.echo.phase {
            Phase::Setup => match key.code {
                KeyCode::Down | KeyCode::Char('j') => {
                    self.echo.selected = (self.echo.selected + 1).min(Game::ALL.len() - 1);
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    self.echo.selected = self.echo.selected.saturating_sub(1);
                }
                KeyCode::Char('s') => self.echo.strictness = self.echo.strictness.next(),
                KeyCode::Char('r') => {
                    self.echo.start_after_measure = false;
                    self.start_measure();
                }
                KeyCode::Enter => self.start_round(),
                _ => {}
            },
            Phase::Measure { high, listening } => match key.code {
                KeyCode::Enter if !listening => self.measure_listen(high),
                KeyCode::Char('x') | KeyCode::Esc => {
                    self.echo.phase = Phase::Setup;
                    if self.echo.start_after_measure && key.code == KeyCode::Char('x') {
                        // Skipped: the careful default range.
                        self.echo.skipped_measuring = true;
                        self.echo.start_after_measure = false;
                        self.start_round();
                    }
                }
                _ => {}
            },
            Phase::Measured => {
                if matches!(key.code, KeyCode::Enter | KeyCode::Esc) {
                    self.echo.phase = Phase::Setup;
                    if self.echo.start_after_measure && key.code == KeyCode::Enter {
                        self.echo.start_after_measure = false;
                        self.start_round();
                    }
                }
            }
            Phase::Playing | Phase::Listening | Phase::Feedback => match key.code {
                KeyCode::Char(' ') => {
                    self.player.stop();
                    self.start_task();
                }
                KeyCode::Char('x') => self.skip_task(),
                KeyCode::Esc => self.end_round(),
                KeyCode::Enter | KeyCode::Right | KeyCode::Char('l') => {
                    match self.echo.phase {
                        Phase::Feedback => self.next_echo_task(),
                        // A row sung already: no need to wait for the end.
                        Phase::Listening
                            if self.echo.task.as_ref().is_some_and(|t| {
                                matches!(t.game, Game::Echo | Game::Alternate)
                            }) =>
                        {
                            self.finish_listening();
                        }
                        _ => {}
                    }
                }
                _ => {}
            },
            Phase::Summary => {
                if matches!(key.code, KeyCode::Enter | KeyCode::Esc) {
                    self.echo.round = None;
                    self.echo.task = None;
                    self.echo.phase = Phase::Setup;
                }
            }
        }
    }

    pub fn echo_hints(&self) -> Vec<(&'static str, &'static str)> {
        match self.echo.phase {
            Phase::Setup => vec![
                ("enter", tr!("začít kolo", "start a round")),
                ("j k", tr!("hra", "game")),
                ("s", tr!("přísnost", "strictness")),
                ("r", tr!("změřit rozsah", "measure range")),
                ("1", tr!("smyčka", "loop")),
            ],
            Phase::Measure {
                listening: false, ..
            } => {
                vec![
                    ("enter", tr!("poslouchej", "listen")),
                    ("x", tr!("přeskočit", "skip")),
                    ("esc", tr!("zpět", "back")),
                ]
            }
            Phase::Measure { .. } => vec![],
            Phase::Measured => vec![("enter", tr!("dál", "next"))],
            Phase::Playing | Phase::Listening | Phase::Feedback => vec![
                ("enter", tr!("dál", "next")),
                ("space", tr!("znovu", "again")),
                ("x", tr!("přeskočit", "skip")),
                ("esc", tr!("konec kola", "end round")),
            ],
            Phase::Summary => vec![("enter", tr!("hotovo", "done"))],
        }
    }

    // ----- drawing -------------------------------------------------------

    pub fn draw_echo(&self, frame: &mut TuiFrame, area: Rect) {
        let p = &self.palette;
        let [tabs, head, _, body] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .areas(area);
        frame.render_widget(Paragraph::new(self.side_b_tabs()).style(p.base()), tabs);

        let range = self.echo.measured.or_else(|| self.voice_range());
        let [game_area, strict_area, range_area] = Layout::horizontal([
            Constraint::Length(16),
            Constraint::Length(25),
            Constraint::Min(10),
        ])
        .areas(head);
        let game_lines = vec![
            Line::styled(format!("  {}", self.echo.game().word()), p.strong()),
            Line::styled(tr!("  hra", "  game"), p.muted()),
        ];
        frame.render_widget(Paragraph::new(game_lines).style(p.base()), game_area);
        frame.render_widget(
            Paragraph::new(vec![
                Line::styled(self.echo.strictness.word(), p.strong()),
                Line::styled(
                    trf!(
                        "přísnost · ±{:.0} centů",
                        "strictness · ±{:.0} cents",
                        self.echo.strictness.tolerance()
                    ),
                    p.muted(),
                ),
            ])
            .style(p.base()),
            strict_area,
        );
        let (big, small) = match range {
            Some(r) => (
                trf!(
                    "tvůj pohodlný rozsah: {}",
                    "your comfortable range: {}",
                    r.width_words()
                ),
                trf!("rozsah · {}", "range · {}", r.names()),
            ),
            None => (
                tr!("rozsah zatím neznám", "range not known yet").to_string(),
                trf!(
                    "výchozí rozsah · {}",
                    "default range · {}",
                    VoiceRange::DEFAULT.names()
                ),
            ),
        };
        frame.render_widget(
            Paragraph::new(vec![
                Line::styled(big, p.strong()),
                Line::styled(small, p.muted()),
            ])
            .style(p.base()),
            range_area,
        );

        match self.echo.phase {
            Phase::Setup => self.draw_echo_setup(frame, body),
            Phase::Measure { high, listening } => self.draw_measure(frame, body, high, listening),
            Phase::Measured => {
                let lines = vec![
                    Line::styled(
                        tr!(
                            "  rozsah je změřený a uložený",
                            "  the range is measured and saved"
                        ),
                        p.strong(),
                    ),
                    Line::styled(
                        tr!(
                            "  použije ho Ozvěna i průvodce v kroku poloha",
                            "  Echo and the guide's position step will use it"
                        ),
                        p.muted(),
                    ),
                ];
                frame.render_widget(Paragraph::new(lines).style(p.base()), body);
            }
            Phase::Playing | Phase::Listening | Phase::Feedback => self.draw_task(frame, body),
            Phase::Summary => self.draw_summary(frame, body),
        }
    }

    fn draw_echo_setup(&self, frame: &mut TuiFrame, area: Rect) {
        let p = &self.palette;
        let mut lines = Vec::new();
        for (i, game) in Game::ALL.iter().enumerate() {
            let name = format!("  {:<14}", game.word());
            if i == self.echo.selected {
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
                "  nástroj vždy nejdřív zahraje a pak poslouchá, sluchátka nejsou potřeba",
                "  the tool always plays first and listens after, no headphones needed"
            ),
            p.muted(),
        ));
        lines.push(Line::styled(
            trf!(
                "  kolo má {ROUND_TASKS} úloh · tóny jsou jen z tvého rozsahu",
                "  a round has {ROUND_TASKS} tasks · notes come only from your range"
            ),
            p.muted(),
        ));
        // Effects from the speakers come back into the microphone and can
        // change what the game hears (ring modulation changes the pitch).
        if self.pedal.rig.is_on() {
            lines.push(Line::styled(
                tr!(
                    "  pedál je zapnutý: efekty z beden můžou plést poslech · f ho vypne",
                    "  the pedal is on: speaker effects can confuse listening · f stops it"
                ),
                p.base(),
            ));
        }
        frame.render_widget(Paragraph::new(lines).style(p.base()), area);
    }

    fn draw_measure(&self, frame: &mut TuiFrame, area: Rect, high: bool, listening: bool) {
        let p = &self.palette;
        let prompt = if high {
            crate::cli::rozsah::prompts()[1]
        } else {
            crate::cli::rozsah::prompts()[0]
        };
        let mut lines = vec![
            Line::styled(
                trf!(
                    "  měření rozsahu · {} ze 2",
                    "  measuring the range · {} of 2",
                    if high { 2 } else { 1 }
                ),
                p.muted(),
            ),
            Line::styled(format!("  {prompt}"), p.strong()),
            Line::raw(""),
        ];
        if listening {
            let heard = self
                .echo
                .frames
                .iter()
                .rev()
                .find_map(|f| f.judged_midi())
                .map(|m| note_name(m.round().clamp(0.0, 127.0) as u8))
                .unwrap_or_else(|| tr!("nic", "nothing").into());
            lines.push(Line::styled(
                trf!(
                    "  poslouchám · zbývá {:.0} s",
                    "  listening · {:.0} s left",
                    (MEASURE_SECONDS - self.echo.heard).max(0.0).ceil()
                ),
                p.base(),
            ));
            lines.push(Line::styled(
                trf!("  slyším {heard}", "  hearing {heard}"),
                p.muted(),
            ));
        } else {
            lines.push(Line::styled(
                tr!(
                    "  enter: čtyři sekundy poslouchám · x: přeskočit a vzít opatrný rozsah",
                    "  enter: I listen for four seconds · x: skip and use a careful range"
                ),
                p.muted(),
            ));
        }
        frame.render_widget(Paragraph::new(lines).style(p.base()), area);
    }

    fn draw_task(&self, frame: &mut TuiFrame, area: Rect) {
        let p = &self.palette;
        let Some(round) = &self.echo.round else {
            return;
        };
        let task_number = if self.echo.phase == Phase::Feedback {
            round.tasks_done().max(1)
        } else {
            round.task_number()
        };
        let mut lines = vec![Line::from(vec![
            Span::styled(
                trf!(
                    "  úloha {task_number} z {ROUND_TASKS}",
                    "  task {task_number} of {ROUND_TASKS}"
                ),
                p.base(),
            ),
            Span::styled(
                trf!("      série {}", "      streak {}", round.streak),
                p.muted(),
            ),
        ])];
        let game = self.echo.task.as_ref().map(|t| t.game);
        let status = match (self.echo.phase, game) {
            (Phase::Playing, _) => tr!("poslouchej", "listen").to_string(),
            (Phase::Listening, Some(Game::Echo)) => tr!(
                "teď ty: zazpívej řadu zpátky · enter, až budeš hotový",
                "your turn: sing the row back · enter when you're done"
            )
            .to_string(),
            (Phase::Listening, Some(Game::Alternate)) => trf!(
                "teď ty: dvojice {} ze {}",
                "your turn: pair {} of {}",
                self.echo.pair + 1,
                PAIR_SECONDS.len()
            ),
            (Phase::Listening, Some(Game::Lift)) => {
                tr!("dostaň se k tónu a drž ho", "get to the note and hold it").to_string()
            }
            (Phase::Listening, Some(Game::Find)) => {
                tr!("najdi ten tón broukáním", "find the note by humming").to_string()
            }
            (Phase::Feedback, _) => match &self.echo.outcome {
                Some(o) if o.hit => tr!("zásah", "hit").to_string(),
                Some(_) => tr!("space ji přehraje znovu", "space plays it again").to_string(),
                None => String::new(),
            },
            _ => String::new(),
        };
        lines.push(Line::styled(format!("  {status}"), p.muted()));
        lines.push(Line::raw(""));

        // Live indicator while holding a note.
        if self.echo.phase == Phase::Listening
            && let Some(hold) = &self.echo.hold
        {
            lines.extend(self.live_lines(hold.live.cents, hold.live.verdict, hold.live.held));
        }

        // Answers per note.
        let results: Vec<NoteResult> = match (&self.echo.outcome, self.echo.phase) {
            (Some(outcome), Phase::Feedback) => outcome.results.clone(),
            _ => self.echo.pair_results.clone(),
        };
        if !results.is_empty() {
            let mut words = vec![Span::raw("  ")];
            let mut small = vec![Span::raw("  ")];
            for result in &results {
                let word = result.word();
                let style = if result.hit() {
                    p.inverted()
                } else {
                    p.strong()
                };
                words.push(Span::styled(format!(" {word} "), style));
                words.push(Span::raw("  "));
                let cents = result
                    .cents
                    .map(|c| trf!("{c:+.0} centů", "{c:+.0} cents"))
                    .unwrap_or_else(|| "·".into());
                let width = word.chars().count() + 2;
                small.push(Span::styled(format!("{cents:<width$}"), p.muted()));
                small.push(Span::raw("  "));
            }
            lines.push(Line::from(words));
            lines.push(Line::from(small));
        }
        frame.render_widget(Paragraph::new(lines).style(p.base()), area);
    }

    /// The live pitch indicator: a bar from -100 to +100 cents, the word,
    /// and the cents in small print.
    fn live_lines(
        &self,
        cents: Option<f32>,
        verdict: Option<Verdict>,
        held: f32,
    ) -> Vec<Line<'static>> {
        let p = &self.palette;
        const HALF: usize = 20;
        let mut bar: Vec<char> = vec!['─'; 2 * HALF + 1];
        let tolerance = self.echo.strictness.tolerance();
        let band = ((tolerance / 100.0) * HALF as f32).round() as usize;
        let band_start = HALF.saturating_sub(band);
        let band_end = (HALF + band).min(2 * HALF);
        bar[band_start..=band_end].fill('═');
        bar[HALF] = '┼';
        if let Some(c) = cents {
            let position = (HALF as f32 + c.clamp(-100.0, 100.0) / 100.0 * HALF as f32).round();
            bar[position as usize] = '●';
        }
        let bar: String = bar.into_iter().collect();
        let word = verdict.map_or(tr!("ticho", "silence"), |v| v.word());
        vec![
            Line::from(vec![
                Span::styled(tr!("  nízko ", "  low "), p.muted()),
                Span::styled(bar, p.base()),
                Span::styled(tr!(" vysoko", " high"), p.muted()),
            ]),
            Line::raw(""),
            Line::styled(format!("  {word}"), p.strong()),
            Line::styled(
                trf!(
                    "  {} · drženo {:.1} s",
                    "  {} · held {:.1} s",
                    cents.map_or("·".to_string(), |c| trf!("{c:+.0} centů", "{c:+.0} cents")),
                    held
                ),
                p.muted(),
            ),
            Line::raw(""),
        ]
    }

    fn draw_summary(&self, frame: &mut TuiFrame, area: Rect) {
        let p = &self.palette;
        let Some(round) = &self.echo.round else {
            return;
        };
        let lines = vec![
            Line::styled(tr!("  kolo je u konce", "  the round is over"), p.strong()),
            Line::raw(""),
            Line::from(vec![
                Span::styled(
                    trf!(
                        "  nejdelší série {}",
                        "  longest streak {}",
                        round.best_streak
                    ),
                    p.base(),
                ),
                Span::styled(
                    trf!("   úloh {}", "   tasks {}", round.tasks_done()),
                    p.muted(),
                ),
            ]),
            Line::raw(""),
            Line::styled(
                format!("  {}", self.echo.summary.clone().unwrap_or_default()),
                p.base(),
            ),
        ];
        frame.render_widget(Paragraph::new(lines).style(p.base()), area);
    }
}
