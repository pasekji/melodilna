//! The terminal interface (`melo` without a subcommand).

pub mod app;
mod chords;
mod cover;
mod echo;
mod guide;
mod overlays;
mod pedal;
mod practice;
mod review;
mod song;
pub mod theme;
pub mod widgets;
mod workshop;

#[cfg(test)]
mod tests;

use crate::cli::Context;
use crate::player::{Player, SoundChoice};
use anyhow::Result;
use app::{App, Clock};
use melodilna_core::audio::synth::Instrument;
use melodilna_core::library::Library;
use melodilna_core::session;
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use std::io::Write;
use std::time::Duration;
use theme::Palette;

/// Where the interface opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Start {
    /// The cover (side A).
    Cover,
    /// The first-song guide, optionally for a song title.
    Guide(Option<String>),
    /// Ozvěna on side B; with a game the round starts right away.
    Echo {
        game: Option<melodilna_core::echo::Game>,
        strictness: Option<melodilna_core::echo::Strictness>,
    },
}

/// Runs the interface on the cover.
pub fn run() -> Result<()> {
    run_from(Start::Cover)
}

/// Runs the interface until the user quits, then logs the session and
/// offers a git commit.
pub fn run_from(start: Start) -> Result<()> {
    let context = Context::load();
    let library = crate::cli::pisne::open_library(&context)?;
    let choice = SoundChoice {
        instrument: Instrument::parse(&context.settings.doprovod.nastroj).unwrap_or_default(),
        soundfont: context.soundfont(),
    };
    let player = Player::open(&context.local.zvuk, &choice);
    let mut app = App::new(library, player, Palette::detect(), Clock::Real);
    app.start_at(start);

    let mut terminal = ratatui::init();
    let result = event_loop(&mut terminal, &mut app);
    ratatui::restore();
    app.flush_editor_on_quit();
    app.flush_guide();
    app.stop();
    result?;
    if let Some(conflict) = &app.last_conflict {
        eprintln!("{conflict}");
    }
    finish_session(&app);
    Ok(())
}

fn event_loop(terminal: &mut ratatui::DefaultTerminal, app: &mut App) -> Result<()> {
    while !app.quit {
        terminal.draw(|frame| app.draw(frame))?;
        if event::poll(Duration::from_millis(40))?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            app.handle_key(key);
        }
        app.tick();
    }
    Ok(())
}

/// Writes the session log and offers to commit the changes.
fn finish_session(app: &App) {
    let library: &Library = &app.library;
    if let Some(record) = app.session.finish(app.clock.now())
        && let Err(e) = session::append(&library.sessions_path(), &record)
    {
        eprintln!("Záznam sezení se neuložil: {e}");
    }
    let root = &library.root;
    if !crate::git::is_repository(root) {
        return;
    }
    let changes = crate::git::changes(root);
    if changes.is_empty() {
        return;
    }
    print!(
        "Ve složce je {} změněných souborů. Uložit je do gitu? [a/N] ",
        changes.len()
    );
    let _ = std::io::stdout().flush();
    let mut answer = String::new();
    if std::io::stdin().read_line(&mut answer).is_err() {
        return;
    }
    if matches!(
        answer.trim().to_lowercase().as_str(),
        "a" | "ano" | "y" | "yes"
    ) {
        let message = format!("Melodílna: sezení {}", app.today());
        match crate::git::commit_all(root, &message) {
            Ok(()) => println!("Uloženo: {message}"),
            Err(e) => println!("Commit se nepovedl: {e}"),
        }
    }
}
