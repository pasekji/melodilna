//! The interface state and key routing.
//!
//! One `App` holds everything. Each screen lives in its own module as an
//! `impl App` block with a `draw_*` and a `*_key` function, so borrowing
//! stays simple: screens read and change the app directly.

use super::overlays::{InputPurpose, InputState, Overlay, PickerState};
use super::theme::Palette;
use super::widgets::{self, TapeState};
use crate::player::Player;
use chrono::{DateTime, Local, NaiveDate};
use melodilna_core::audio::engine::Pattern;
use melodilna_core::audio::sequencer::{Arrangement, MarkerInfo};
use melodilna_core::audio::synth::Instrument;
use melodilna_core::ideas::{self, Idea, IdeaKind};
use melodilna_core::library::{IDEAS_DIR, Library, SongEntry};
use melodilna_core::progressions::Progression;
use melodilna_core::session::SessionLog;
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::time::{Duration, Instant};

/// Side A writes, side B practices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    A,
    B,
}

/// Screens of side A.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenA {
    /// The cover with the song list.
    Cover,
    /// Weekly review of captured ideas.
    Review,
    /// One song: preview, form and editor.
    Song,
    /// Writing games.
    Workshop,
    /// The first-song guide.
    Guide,
}

/// Screens of side B.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenB {
    /// Chord loop with metronome.
    Loop,
    /// Chords as tablature.
    Chords,
    /// Ozvěna: hitting notes with the voice.
    Echo,
    /// The voice pedal.
    Pedal,
}

/// Where "now" comes from: the real clock, or a fixed moment in tests.
#[derive(Debug, Clone, Copy)]
pub enum Clock {
    Real,
    #[cfg_attr(not(test), allow(dead_code))]
    Fixed(DateTime<Local>),
}

impl Clock {
    pub fn now(&self) -> DateTime<Local> {
        match self {
            Clock::Real => Local::now(),
            Clock::Fixed(moment) => *moment,
        }
    }
}

/// A short note in the hint line.
#[derive(Debug, Clone)]
pub struct Message {
    pub text: String,
    pub error: bool,
    pub shown_at: Instant,
}

/// How long a message stays.
const MESSAGE_SECONDS: u64 = 5;

/// What is playing, to show the active chord and the counter.
#[derive(Debug, Clone)]
pub struct Playing {
    /// "smyčka", "píseň", "ukázka".
    pub what: String,
    pub pattern: Pattern,
    pub markers: Vec<MarkerInfo>,
    pub sample_rate: u32,
}

/// Settings of the loop on side B.
#[derive(Debug, Clone)]
pub struct Practice {
    /// Index into the progression list.
    pub progression: usize,
    pub bpm: u32,
    pub beats_per_bar: u32,
    pub bars_per_chord: u32,
    pub instrument: Instrument,
    pub metronome: bool,
    pub tap: melodilna_core::music::tempo::TapTempo,
}

/// The whole interface.
pub struct App {
    pub palette: Palette,
    pub library: Library,
    pub progressions: Vec<Progression>,
    pub player: Player,
    pub session: SessionLog,
    pub clock: Clock,
    pub side: Side,
    pub screen_a: ScreenA,
    pub screen_b: ScreenB,
    pub overlay: Option<Overlay>,
    pub message: Option<Message>,
    pub quit: bool,
    /// Songs on the cover: (cover number, entry), in display order.
    pub songs: Vec<(usize, SongEntry)>,
    pub cover_selected: usize,
    /// Open ideas for the review.
    pub ideas: Vec<Idea>,
    pub review_selected: usize,
    pub practice: Practice,
    pub playing: Option<Playing>,
    /// The open song (side A).
    pub song_view: Option<super::song::SongView>,
    /// The writing workshop (side A).
    pub workshop: super::workshop::Workshop,
    /// The first-song guide (side A).
    pub guide: Option<super::guide::GuideView>,
    /// The chord screen (side B).
    pub chords: super::chords::ChordsView,
    /// The voice exercises (side B).
    pub echo: super::echo::EchoView,
    /// The voice pedal (side B, and `f` everywhere).
    pub pedal: super::pedal::PedalView,
    /// The last save conflict, to repeat it after the interface closes.
    pub last_conflict: Option<String>,
    /// Start of the app, for tap timing.
    pub started: Instant,
}

impl App {
    /// Creates the interface for a library.
    pub fn new(library: Library, player: Player, palette: Palette, clock: Clock) -> App {
        let settings = library.settings().unwrap_or_default();
        let loaded = library.progressions();
        let instrument = Instrument::parse(&settings.doprovod.nastroj).unwrap_or_default();
        let metronome = settings.doprovod.metronom;
        let minutes = settings.dilna.minuty;
        let library_games = library.path(melodilna_core::library::GAMES_DIR);
        let pedal_settings = melodilna_core::audio::effects::PedalSettings::from_local(
            &library.local_settings().unwrap_or_default().pedal,
        );
        // Fixed clocks are for tests; they also get repeatable prompts.
        let rng = match clock {
            Clock::Real => fastrand::Rng::new(),
            Clock::Fixed(_) => fastrand::Rng::with_seed(1),
        };
        let echo_seed = match clock {
            Clock::Real => fastrand::u64(..),
            Clock::Fixed(_) => 7,
        };
        let mut app = App {
            palette,
            progressions: loaded.progressions,
            library,
            player,
            session: SessionLog::start(clock.now()),
            clock,
            side: Side::A,
            screen_a: ScreenA::Cover,
            screen_b: ScreenB::Loop,
            overlay: None,
            message: None,
            quit: false,
            songs: Vec::new(),
            cover_selected: 0,
            ideas: Vec::new(),
            review_selected: 0,
            practice: Practice {
                progression: 0,
                bpm: melodilna_core::music::tempo::DEFAULT_BPM,
                beats_per_bar: 4,
                bars_per_chord: 1,
                instrument,
                metronome,
                tap: Default::default(),
            },
            playing: None,
            song_view: None,
            workshop: super::workshop::Workshop::new(
                melodilna_core::games::Packs::load(&library_games),
                minutes,
                rng,
            ),
            guide: None,
            chords: Default::default(),
            echo: super::echo::EchoView::new(echo_seed),
            pedal: super::pedal::PedalView::new(pedal_settings),
            last_conflict: None,
            started: Instant::now(),
        };
        if let Some(warning) = loaded.warnings.first() {
            app.error(warning);
        }
        if let Some(problem) = app.player.problem.clone() {
            app.note(&trf!("bez zvuku: {problem}", "no sound: {problem}"));
        }
        app.reload();
        app
    }

    /// Opens the screen the interface was started for.
    pub fn start_at(&mut self, start: super::Start) {
        match start {
            super::Start::Cover => {}
            super::Start::Guide(title) => self.open_guide_for(title.as_deref()),
            super::Start::Echo { game, strictness } => self.open_echo(game, strictness),
        }
    }

    pub fn today(&self) -> NaiveDate {
        self.clock.now().date_naive()
    }

    /// Reloads songs and ideas from disk, keeping the selection in range.
    pub fn reload(&mut self) {
        self.songs = self.library.songs_by_status();
        self.cover_selected = self.cover_selected.min(self.songs.len().saturating_sub(1));
        self.ideas = ideas::open_ideas(&self.library.path(IDEAS_DIR));
        self.review_selected = self.review_selected.min(self.ideas.len().saturating_sub(1));
    }

    /// Switches the interface between Czech and English and saves the
    /// choice to `melodilna.toml`.
    pub fn toggle_language(&mut self) {
        let new = melodilna_core::lang::current().other();
        melodilna_core::lang::set(new);
        let path = self.library.path(melodilna_core::folder::SETTINGS_FILE);
        match melodilna_core::settings::save_language(&path, new) {
            Ok(()) => self.note(tr!(
                "rozhraní mluví česky, uloženo do melodilna.toml",
                "the interface speaks English, saved to melodilna.toml"
            )),
            Err(e) => self.error(&trf!(
                "Jazyk se neuložil: {e}",
                "The language wasn't saved: {e}"
            )),
        }
    }

    /// Shows a note in the hint line.
    pub fn note(&mut self, text: &str) {
        self.message = Some(Message {
            text: text.to_string(),
            error: false,
            shown_at: Instant::now(),
        });
    }

    /// Shows an error in the hint line (in red).
    pub fn error(&mut self, text: &str) {
        self.message = Some(Message {
            text: text.to_string(),
            error: true,
            shown_at: Instant::now(),
        });
    }

    // ----- sound --------------------------------------------------------

    /// Starts playing an arrangement as the main pattern.
    pub fn play_arrangement(&mut self, arrangement: Arrangement, what: &str) {
        if !self.player.has_sound() {
            let problem = self.player.problem.clone().unwrap_or_default();
            self.error(&trf!("Zvuk nehraje: {problem}", "No sound: {problem}"));
            return;
        }
        // Ozvěna plays its notes on the piano; the accompaniment uses the chosen instrument.
        self.player.set_instrument(self.practice.instrument);
        self.player.play(arrangement.pattern.clone());
        self.playing = Some(Playing {
            what: what.to_string(),
            pattern: arrangement.pattern,
            markers: arrangement.markers,
            sample_rate: self.player.sample_rate,
        });
    }

    /// Plays a one-off pattern (glossary demos) as the main pattern.
    pub fn play_demo(&mut self, pattern: Pattern) {
        self.player.play(pattern.clone());
        self.playing = Some(Playing {
            what: tr!("ukázka", "demo").into(),
            pattern,
            markers: Vec::new(),
            sample_rate: self.player.sample_rate,
        });
    }

    pub fn stop(&mut self) {
        self.player.stop();
        self.playing = None;
    }

    /// Restarts what played last from the beginning.
    pub fn rewind(&mut self) {
        if let Some(playing) = &self.playing {
            self.player.play(playing.pattern.clone());
        }
    }

    pub fn is_playing(&self) -> bool {
        self.playing.is_some()
    }

    /// The marker the engine passed last, if something plays.
    pub fn current_marker(&self) -> Option<MarkerInfo> {
        let playing = self.playing.as_ref()?;
        let index = self.player.status()?.marker()?;
        playing.markers.get(index as usize).copied()
    }

    /// The tape counter: seconds written in a workshop game, otherwise
    /// seconds played.
    pub fn counter(&self) -> u32 {
        if self.side == Side::B && self.screen_b == ScreenB::Echo && self.echo.in_round() {
            return self.echo.round.as_ref().map_or(0, |r| {
                if self.echo.phase == super::echo::Phase::Feedback
                    || self.echo.phase == super::echo::Phase::Summary
                {
                    r.tasks_done() as u32
                } else {
                    r.task_number() as u32
                }
            });
        }
        let guide_theme = self.screen_a == ScreenA::Guide
            && self
                .guide
                .as_ref()
                .is_some_and(|g| g.state.step == melodilna_core::guide::Step::Theme);
        if (self.screen_a == ScreenA::Workshop || guide_theme)
            && self.workshop.stage != super::workshop::Stage::Choose
        {
            return self.workshop.elapsed();
        }
        let (Some(playing), Some(status)) = (&self.playing, self.player.status()) else {
            return 0;
        };
        let samples = status.loops() as u64 * playing.pattern.length + status.position();
        (samples / playing.sample_rate.max(1) as u64) as u32
    }

    /// Housekeeping between key presses.
    pub fn tick(&mut self) {
        self.player.tick();
        self.echo_tick();
        self.pedal_tick();
        if self.playing.is_some() && self.player.has_sound() && !self.player.is_playing() {
            self.playing = None;
        }
        if (self.workshop_is_writing() || self.guide_is_typing())
            && self.workshop.stage == super::workshop::Stage::Writing
            && self.workshop.time_left() == 0
            && !self.workshop.time_up_noted
        {
            self.workshop.time_up_noted = true;
            self.note(tr!(
                "čas vypršel · dopiš větu a esc",
                "time is up · finish the sentence and esc"
            ));
        }
        if let Some(message) = &self.message
            && message.shown_at.elapsed() > Duration::from_secs(MESSAGE_SECONDS)
        {
            self.message = None;
        }
    }

    // ----- keys ---------------------------------------------------------

    /// Handles one key press (releases are filtered out by the caller).
    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.quit = true;
            return;
        }
        if let Some(overlay) = self.overlay.take() {
            self.overlay_key(overlay, key);
            return;
        }
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Tab | KeyCode::BackTab => {
                self.side = match self.side {
                    Side::A => Side::B,
                    Side::B => Side::A,
                };
                return;
            }
            KeyCode::Char('o') if ctrl => {
                self.open_capture();
                return;
            }
            _ => {}
        }
        if self.screen_takes_typing() {
            self.screen_key(key);
            return;
        }
        match key.code {
            KeyCode::Char('?') => self.overlay = Some(Overlay::Help(Default::default())),
            KeyCode::Char('z') => self.open_capture(),
            KeyCode::Char('f') => self.stomp(),
            KeyCode::Char('q') => self.quit = true,
            KeyCode::Char('0') => self.rewind(),
            _ => self.screen_key(key),
        }
    }

    /// Does the current screen want every printable key (text editing)?
    pub fn screen_takes_typing(&self) -> bool {
        self.side == Side::A
            && match self.screen_a {
                ScreenA::Song => self.song_is_editing(),
                ScreenA::Workshop => self.workshop_is_writing(),
                ScreenA::Guide => self.guide_is_typing(),
                _ => false,
            }
    }

    fn screen_key(&mut self, key: KeyEvent) {
        match self.side {
            Side::A => match self.screen_a {
                ScreenA::Cover => self.cover_key(key),
                ScreenA::Review => self.review_key(key),
                ScreenA::Song => self.song_key(key),
                ScreenA::Workshop => self.workshop_key(key),
                ScreenA::Guide => self.guide_key(key),
            },
            Side::B => match key.code {
                KeyCode::Char('1') => self.screen_b = ScreenB::Loop,
                KeyCode::Char('2') => self.screen_b = ScreenB::Chords,
                KeyCode::Char('3') => self.screen_b = ScreenB::Echo,
                KeyCode::Char('4') => self.screen_b = ScreenB::Pedal,
                _ => match self.screen_b {
                    ScreenB::Loop => self.loop_key(key),
                    ScreenB::Chords => self.chords_key(key),
                    ScreenB::Echo => self.echo_key(key),
                    ScreenB::Pedal => self.pedal_key(key),
                },
            },
        }
    }

    pub fn open_capture(&mut self) {
        self.overlay = Some(Overlay::Input(Box::new(InputState::new(
            InputPurpose::Capture,
            IdeaKind::Line,
        ))));
    }

    pub fn open_picker(&mut self, picker: PickerState) {
        self.overlay = Some(Overlay::Picker(picker));
    }

    /// Saves a captured idea.
    pub fn capture(&mut self, kind: IdeaKind, text: &str) {
        match ideas::capture(&self.library.path(IDEAS_DIR), kind, text, self.clock.now()) {
            Ok(_) => {
                self.session.activity(tr!("záchyt", "capture"));
                self.session.created(trf!(
                    "nápad ({}): {}",
                    "idea ({}): {}",
                    kind.word(),
                    text.trim()
                ));
                self.note(tr!("poznámka je na obalu", "the note is on the cover"));
                self.reload();
            }
            Err(e) => self.error(&trf!(
                "Nápad se neuložil: {e}",
                "The idea wasn't saved: {e}"
            )),
        }
    }

    // ----- drawing ------------------------------------------------------

    /// Hints for the current screen.
    pub fn hints(&self) -> Vec<(&'static str, &'static str)> {
        let mut hints = match self.side {
            Side::A => match self.screen_a {
                ScreenA::Cover => self.cover_hints(),
                ScreenA::Review => self.review_hints(),
                ScreenA::Song => self.song_hints(),
                ScreenA::Workshop => self.workshop_hints(),
                ScreenA::Guide => return self.guide_hints_with_help(),
            },
            Side::B => match self.screen_b {
                ScreenB::Loop => self.loop_hints(),
                ScreenB::Chords => self.chords_hints(),
                ScreenB::Echo => self.echo_hints(),
                ScreenB::Pedal => self.pedal_hints(),
            },
        };
        let side = match self.side {
            Side::A => ("tab", tr!("strana B", "side B")),
            Side::B => ("tab", tr!("strana A", "side A")),
        };
        hints.insert(0, side);
        if !self.screen_takes_typing() {
            hints.push(("?", tr!("nápověda", "help")));
        }
        hints
    }

    pub fn draw(&self, frame: &mut Frame) {
        let title = match self.side {
            Side::A => tr!("strana A: psát", "side A: write"),
            Side::B => tr!("strana B: cvičit", "side B: practice"),
        };
        let areas = widgets::draw_frame(frame, &self.palette, title);
        match self.side {
            Side::A => match self.screen_a {
                ScreenA::Cover => self.draw_cover(frame, areas.content),
                ScreenA::Review => self.draw_review(frame, areas.content),
                ScreenA::Song => self.draw_song(frame, areas.content),
                ScreenA::Workshop => self.draw_workshop(frame, areas.content),
                ScreenA::Guide => self.draw_guide(frame, areas.content),
            },
            Side::B => match self.screen_b {
                ScreenB::Loop => self.draw_loop(frame, areas.content),
                ScreenB::Chords => self.draw_chords(frame, areas.content),
                ScreenB::Echo => self.draw_echo(frame, areas.content),
                ScreenB::Pedal => self.draw_pedal(frame, areas.content),
            },
        }
        let echo_playing = self.side == Side::B
            && self.screen_b == ScreenB::Echo
            && self.echo.phase == super::echo::Phase::Playing;
        let what = if echo_playing {
            tr!("ozvěna", "echo")
        } else {
            self.playing.as_ref().map_or("", |p| p.what.as_str())
        };
        widgets::draw_tape(
            frame,
            areas.tape,
            &self.palette,
            &TapeState {
                playing: self.is_playing() || echo_playing,
                counter: self.counter(),
                what,
                pedal: self.pedal.rig.is_on(),
            },
        );
        let hint_line = match &self.message {
            Some(message) => {
                let style = if message.error {
                    self.palette.signal()
                } else {
                    self.palette.base()
                };
                ratatui::text::Line::styled(format!("  {}", message.text), style)
            }
            None => widgets::hint_line(&self.hints(), &self.palette, areas.hints.width),
        };
        frame.render_widget(
            ratatui::widgets::Paragraph::new(hint_line).style(self.palette.base()),
            areas.hints,
        );
        if let Some(overlay) = &self.overlay {
            self.draw_overlay(frame, overlay);
        }
    }
}
