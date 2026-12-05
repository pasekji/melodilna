//! `melo hra`: a writing game in the shell. The prompt is printed, you
//! write line by line, Ctrl+D (or the time) ends it.

use super::Context;
use anyhow::{Result, anyhow};
use melodilna_core::games::{self, GameKind, Packs, clamp_minutes, writing_lines};
use melodilna_core::ideas::{self, IdeaKind};
use melodilna_core::library::{GAMES_DIR, IDEAS_DIR};
use std::io::{BufRead, Write};
use std::time::{Duration, Instant};

pub fn run(game: Option<&str>, minutes: Option<u32>) -> Result<()> {
    let context = Context::load();
    let library = super::pisne::open_library(&context)?;
    let packs = Packs::load(&library.path(GAMES_DIR));
    let Some(name) = game else {
        println!(
            "{}",
            tr!("Hry v dílně textu:", "Games in the lyrics workshop:")
        );
        for kind in packs.games() {
            println!(
                "  {:<12} {}",
                tr!(kind.slug(), kind.english_slug()),
                kind.description()
            );
        }
        println!(
            "{}",
            tr!("Spustíš je: melo hra smysly", "Start one: melo game senses")
        );
        return Ok(());
    };
    let kind: GameKind = packs.find(name).ok_or_else(|| {
        anyhow!(
            "{}",
            trf!(
                "Hru „{name}“ neznám. Seznam ukáže melo hra.",
                "I don't know the game “{name}”. melo game shows the list."
            )
        )
    })?;
    let minutes = clamp_minutes(minutes.unwrap_or(context.settings.dilna.minuty));
    let prompt = packs.prompt(&kind, &mut fastrand::Rng::new());
    println!("{} · {minutes} min", kind.name());
    println!();
    println!("{prompt}");
    println!();
    println!(
        "{}",
        tr!(
            "Piš po řádcích. Konec: Ctrl+D, nebo až vyprší čas.",
            "Write line by line. End: Ctrl+D, or when the time is up."
        )
    );

    let limit = Duration::from_secs(minutes as u64 * 60);
    let start = Instant::now();
    let mut text = String::new();
    for line in std::io::stdin().lock().lines() {
        text.push_str(&line?);
        text.push('\n');
        if start.elapsed() >= limit {
            println!("{}", tr!("Čas vypršel.", "Time is up."));
            break;
        }
    }
    let lines = writing_lines(&text);
    if lines.is_empty() {
        println!(
            "{}",
            tr!(
                "Nic nenapsáno, nic se neukládá.",
                "Nothing written, nothing saved."
            )
        );
        return Ok(());
    }
    let path = games::save_writing(
        &library.path(IDEAS_DIR).join("dilna"),
        &kind,
        &prompt,
        &text,
        chrono::Local::now(),
    )?;
    println!();
    println!(
        "{}",
        trf!("Zápis je v {}.", "The writing is in {}.", path.display())
    );
    for (i, line) in lines.iter().enumerate() {
        println!("{:>3}  {}", i + 1, line.trim());
    }
    print!(
        "{}",
        tr!(
            "Čísla nejsilnějších řádků do záchytu (třeba 2 5), Enter nic: ",
            "Numbers of the strongest lines to capture (like 2 5), Enter for none: "
        )
    );
    std::io::stdout().flush()?;
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer)?;
    let mut sent = 0;
    for number in answer
        .split_whitespace()
        .filter_map(|n| n.parse::<usize>().ok())
    {
        if let Some(line) = number.checked_sub(1).and_then(|i| lines.get(i)) {
            ideas::capture(
                &library.path(IDEAS_DIR),
                IdeaKind::Line,
                line,
                chrono::Local::now(),
            )?;
            sent += 1;
        }
    }
    if sent > 0 {
        println!(
            "{}",
            trf!(
                "{sent} řádků je na obalu. Do písně je pošleš při průchodu: melo napady",
                "{sent} lines are on the cover. Send them to a song in the review: melo ideas"
            )
        );
    }
    Ok(())
}
