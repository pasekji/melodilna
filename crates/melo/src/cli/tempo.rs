//! `melo tempo`: tap the tempo in the shell.

use anyhow::Result;
use melodilna_core::music::tempo::{TapTempo, TempoWord};
use std::io::{IsTerminal, Write};
use std::time::Instant;

fn describe(bpm: u32) -> String {
    format!("{} · {bpm} BPM", TempoWord::from_bpm(bpm).adjective())
}

pub fn run() -> Result<()> {
    if std::io::stdin().is_terminal() {
        run_raw()
    } else {
        run_lines()
    }
}

/// Taps from single key presses (space or Enter), q or Esc ends.
fn run_raw() -> Result<()> {
    use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};
    use ratatui::crossterm::terminal;

    println!(
        "{}",
        tr!(
            "Ťukej mezerníkem do rytmu. q skončí.",
            "Tap the space bar to the beat. q ends."
        )
    );
    terminal::enable_raw_mode()?;
    let start = Instant::now();
    let mut tap = TapTempo::new();
    let mut result = None;
    let outcome = (|| -> Result<()> {
        loop {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                match key.code {
                    KeyCode::Char(' ') | KeyCode::Enter => {
                        if let Some(bpm) = tap.tap(start.elapsed().as_secs_f64()) {
                            result = Some(bpm);
                            print!("\r{:<40}", describe(bpm));
                        } else {
                            print!("\r{:<40}", tr!("ťukej dál…", "keep tapping…"));
                        }
                        std::io::stdout().flush()?;
                    }
                    KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                    KeyCode::Char('c') if key.modifiers.contains(event::KeyModifiers::CONTROL) => {
                        return Ok(());
                    }
                    _ => {}
                }
            }
        }
    })();
    terminal::disable_raw_mode()?;
    outcome?;
    println!();
    match result {
        Some(bpm) => println!(
            "{}",
            trf!(
                "Tempo: {}. Použiješ ho: melo smycka --tempo {bpm}",
                "Tempo: {}. Use it: melo loop --tempo {bpm}",
                describe(bpm)
            )
        ),
        None => println!("{}", need_two_taps()),
    }
    Ok(())
}

fn need_two_taps() -> &'static str {
    tr!(
        "Na tempo potřebuju aspoň dvě ťuknutí.",
        "I need at least two taps for a tempo."
    )
}

/// Fallback without a terminal: each line is a tap.
fn run_lines() -> Result<()> {
    let start = Instant::now();
    let mut tap = TapTempo::new();
    let mut line = String::new();
    while std::io::stdin().read_line(&mut line)? > 0 {
        tap.tap(start.elapsed().as_secs_f64());
        line.clear();
    }
    match tap.bpm() {
        Some(bpm) => println!("Tempo: {}", describe(bpm)),
        None => println!("{}", need_two_taps()),
    }
    Ok(())
}
