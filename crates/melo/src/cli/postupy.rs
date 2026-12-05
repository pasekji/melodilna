//! `melo postupy`: the progression library.

use super::Context;
use anyhow::Result;
use melodilna_core::progressions::Progression;

/// One progression as two lines: mood and chords, then the description.
pub fn describe(p: &Progression) -> Vec<String> {
    let key = p.key().map(|k| k.display_name()).unwrap_or_default();
    vec![
        format!("{:<16}{:<16}{key}", p.mood(), p.chord_line()),
        format!("{:<16}{}", "", p.description()),
    ]
}

pub fn run() -> Result<()> {
    println!(
        "{}",
        tr!(
            "Postupy podle nálady. Přehraješ je: melo smycka --nalada <nálada>",
            "Progressions by mood. Play one: melo loop --mood <mood>"
        )
    );
    println!();
    for p in Context::load().progressions() {
        for line in describe(&p) {
            println!("{line}");
        }
    }
    Ok(())
}
