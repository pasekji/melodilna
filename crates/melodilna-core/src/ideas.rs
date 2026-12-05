//! Captured ideas ("nápady"): one Markdown file per month in `napady/`.
//!
//! Each idea is one task-list line:
//!
//! ```text
//! - [ ] 2026-10-11 14:03 · řádek · grey light on the window
//! - [x] 2026-10-11 14:05 · název · static → grey-morning
//! - [x] 2026-10-11 14:07 · téma · ~~losing keys~~ (zahozeno)
//! ```
//!
//! Hand-written lines like `- some words` count as open ideas too; every
//! other line is left alone.

use crate::library::{read_text_lossy, write_atomic};
use crate::text::fold_diacritics;
use chrono::{DateTime, Local, NaiveDate};
use std::io;
use std::path::{Path, PathBuf};

/// What kind of idea it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum IdeaKind {
    /// A line of lyrics.
    #[default]
    Line,
    /// A song title.
    Title,
    /// A theme to write about.
    Theme,
}

impl IdeaKind {
    pub const ALL: [IdeaKind; 3] = [IdeaKind::Line, IdeaKind::Title, IdeaKind::Theme];

    /// The Czech word stored in the ideas file, the same in both languages.
    pub fn stored(self) -> &'static str {
        match self {
            IdeaKind::Line => "řádek",
            IdeaKind::Title => "název",
            IdeaKind::Theme => "téma",
        }
    }

    fn english(self) -> &'static str {
        match self {
            IdeaKind::Line => "line",
            IdeaKind::Title => "title",
            IdeaKind::Theme => "theme",
        }
    }

    /// The word shown in the interface.
    pub fn word(self) -> &'static str {
        crate::tr!(self.stored(), self.english())
    }

    /// Parses a kind in Czech (with or without diacritics) or in English.
    pub fn parse(text: &str) -> Option<IdeaKind> {
        let folded = fold_diacritics(text.trim()).to_lowercase();
        IdeaKind::ALL
            .into_iter()
            .find(|k| fold_diacritics(k.stored()) == folded || k.english() == folded)
    }

    pub fn next(self) -> IdeaKind {
        match self {
            IdeaKind::Line => IdeaKind::Title,
            IdeaKind::Title => IdeaKind::Theme,
            IdeaKind::Theme => IdeaKind::Line,
        }
    }
}

/// Whether an idea still waits for the weekly review.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdeaState {
    Open,
    /// Assigned to the song with this folder name.
    Assigned(String),
    Discarded,
}

/// One idea and where it is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Idea {
    pub file: PathBuf,
    /// Line number in the file (0-based).
    pub line: usize,
    /// The raw line, to find it again if the file changed.
    pub raw: String,
    /// "2026-10-11 14:03", or empty for hand-written lines.
    pub stamp: String,
    pub kind: IdeaKind,
    pub text: String,
    pub state: IdeaState,
}

impl Idea {
    /// Date of the idea, when the stamp has one.
    pub fn date(&self) -> Option<NaiveDate> {
        self.stamp.get(..10).and_then(|d| d.parse().ok())
    }
}

const SEPARATOR: &str = " · ";
const DISCARDED: &str = "(zahozeno)";

/// Parses one line of an ideas file.
pub fn parse_line(raw: &str) -> Option<(String, IdeaKind, String, IdeaState)> {
    let line = raw.trim_end_matches('\r').trim();
    let (done, rest) = if let Some(rest) = line.strip_prefix("- [ ]") {
        (false, rest)
    } else if let Some(rest) = line
        .strip_prefix("- [x]")
        .or_else(|| line.strip_prefix("- [X]"))
    {
        (true, rest)
    } else {
        let rest = line
            .strip_prefix("- ")
            .or_else(|| line.strip_prefix("* "))?;
        (false, rest)
    };
    let rest = rest.trim();
    if rest.is_empty() {
        return None;
    }
    let parts: Vec<&str> = rest.splitn(3, SEPARATOR).collect();
    let (stamp, kind, text) = match parts.as_slice() {
        [stamp, kind, text] if IdeaKind::parse(kind).is_some() => (
            stamp.to_string(),
            IdeaKind::parse(kind).unwrap_or_default(),
            text.to_string(),
        ),
        _ => (String::new(), IdeaKind::Line, rest.to_string()),
    };
    if !done {
        return Some((stamp, kind, text, IdeaState::Open));
    }
    if let Some(body) = text.strip_suffix(DISCARDED) {
        let body = body.trim().trim_start_matches("~~").trim_end_matches("~~");
        return Some((stamp, kind, body.to_string(), IdeaState::Discarded));
    }
    match text.rsplit_once(" → ") {
        Some((body, slug)) => Some((
            stamp,
            kind,
            body.to_string(),
            IdeaState::Assigned(slug.trim().to_string()),
        )),
        None => Some((stamp, kind, text, IdeaState::Assigned(String::new()))),
    }
}

fn format_line(stamp: &str, kind: IdeaKind, text: &str, state: &IdeaState) -> String {
    match state {
        IdeaState::Open => format!("- [ ] {stamp}{SEPARATOR}{}{SEPARATOR}{text}", kind.stored()),
        IdeaState::Assigned(slug) => format!(
            "- [x] {stamp}{SEPARATOR}{}{SEPARATOR}{text} → {slug}",
            kind.stored()
        ),
        IdeaState::Discarded => format!(
            "- [x] {stamp}{SEPARATOR}{}{SEPARATOR}~~{text}~~ {DISCARDED}",
            kind.stored()
        ),
    }
}

/// The month file for a date: `napady/2026-10.md`.
pub fn month_file(dir: &Path, now: DateTime<Local>) -> PathBuf {
    dir.join(format!("{}.md", now.format("%Y-%m")))
}

/// Saves an idea into the current month's file. Fast on purpose: no sound,
/// no interface, one small append.
pub fn capture(
    dir: &Path,
    kind: IdeaKind,
    text: &str,
    now: DateTime<Local>,
) -> io::Result<PathBuf> {
    let text: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            crate::tr!("prázdný nápad se neukládá", "an empty idea is not saved"),
        ));
    }
    let path = month_file(dir, now);
    let mut content = std::fs::read_to_string(&path).unwrap_or_default();
    if content.is_empty() {
        content = crate::trf!("# Nápady · {}\n\n", "# Ideas · {}\n\n", now.format("%Y-%m"));
    } else if !content.ends_with('\n') {
        content.push('\n');
    }
    let stamp = now.format("%Y-%m-%d %H:%M").to_string();
    content.push_str(&format_line(&stamp, kind, &text, &IdeaState::Open));
    content.push('\n');
    write_atomic(&path, &content)?;
    Ok(path)
}

/// All ideas from all month files, oldest file first.
pub fn list(dir: &Path) -> Vec<Idea> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == "md"))
        .collect();
    files.sort();
    let mut ideas = Vec::new();
    for file in files {
        let Ok(text) = read_text_lossy(&file) else {
            continue;
        };
        for (line, raw) in text.lines().enumerate() {
            if let Some((stamp, kind, text, state)) = parse_line(raw) {
                ideas.push(Idea {
                    file: file.clone(),
                    line,
                    raw: raw.to_string(),
                    stamp,
                    kind,
                    text,
                    state,
                });
            }
        }
    }
    ideas
}

/// Ideas that wait for the review.
pub fn open_ideas(dir: &Path) -> Vec<Idea> {
    list(dir)
        .into_iter()
        .filter(|i| i.state == IdeaState::Open)
        .collect()
}

/// Rewrites an idea's line with a new state.
fn set_state(idea: &Idea, state: IdeaState) -> io::Result<()> {
    let text = read_text_lossy(&idea.file)?;
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    // The file may have been edited since it was read: find the line again.
    let index = if lines.get(idea.line) == Some(&idea.raw) {
        idea.line
    } else {
        lines.iter().position(|l| *l == idea.raw).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                crate::tr!(
                    "nápad mezitím někdo upravil, načti je znovu",
                    "the idea was changed in the meantime, load the ideas again"
                ),
            )
        })?
    };
    let stamp = if idea.stamp.is_empty() {
        crate::tr!("bez data", "undated").to_string()
    } else {
        idea.stamp.clone()
    };
    lines[index] = format_line(&stamp, idea.kind, &idea.text, &state);
    let mut new_text = lines.join("\n");
    if text.ends_with('\n') {
        new_text.push('\n');
    }
    write_atomic(&idea.file, &new_text)
}

/// Marks an idea as assigned to a song and writes it into the song's notes.
pub fn assign(idea: &Idea, slug: &str, notes_path: &Path) -> io::Result<()> {
    let mut notes = std::fs::read_to_string(notes_path).unwrap_or_default();
    if notes.is_empty() {
        notes.push_str(crate::tr!("# Poznámky\n", "# Notes\n"));
    }
    // A file started in either language keeps its own heading.
    if !notes.contains("## Nápady") && !notes.contains("## Ideas") {
        if !notes.ends_with('\n') {
            notes.push('\n');
        }
        notes.push_str(crate::tr!("\n## Nápady\n\n", "\n## Ideas\n\n"));
    } else if !notes.ends_with('\n') {
        notes.push('\n');
    }
    let stamp = if idea.stamp.is_empty() {
        String::new()
    } else {
        format!("{}{SEPARATOR}", idea.stamp)
    };
    notes.push_str(&format!(
        "- {stamp}{}{SEPARATOR}{}\n",
        idea.kind.stored(),
        idea.text
    ));
    write_atomic(notes_path, &notes)?;
    set_state(idea, IdeaState::Assigned(slug.to_string()))
}

/// Marks an idea as thrown away (the text stays, crossed out).
pub fn discard(idea: &Idea) -> io::Result<()> {
    set_state(idea, IdeaState::Discarded)
}

/// Is a weekly review due? True when an open idea is a week old or older.
pub fn review_due(ideas: &[Idea], today: NaiveDate) -> bool {
    ideas
        .iter()
        .filter(|i| i.state == IdeaState::Open)
        .filter_map(|i| i.date())
        .any(|d| (today - d).num_days() >= 7)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(day: u32, hour: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 10, day, hour, 3, 0).unwrap()
    }

    #[test]
    fn capture_and_list() {
        let dir = tempfile::tempdir().unwrap();
        let path = capture(
            dir.path(),
            IdeaKind::Line,
            "grey light\non the window",
            at(11, 14),
        )
        .unwrap();
        assert_eq!(path.file_name().unwrap(), "2026-10.md");
        capture(dir.path(), IdeaKind::Title, "static", at(11, 15)).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with(
            "# Nápady · 2026-10\n\n- [ ] 2026-10-11 14:03 · řádek · grey light on the window\n"
        ));
        let ideas = list(dir.path());
        assert_eq!(ideas.len(), 2);
        assert_eq!(ideas[1].kind, IdeaKind::Title);
        assert_eq!(ideas[1].text, "static");
        assert_eq!(ideas[0].date(), Some("2026-10-11".parse().unwrap()));
        assert!(capture(dir.path(), IdeaKind::Line, "   ", at(11, 16)).is_err());
    }

    #[test]
    fn assign_and_discard_keep_the_file_readable() {
        let dir = tempfile::tempdir().unwrap();
        capture(dir.path(), IdeaKind::Line, "first", at(1, 10)).unwrap();
        capture(dir.path(), IdeaKind::Theme, "second", at(2, 10)).unwrap();
        let song_dir = tempfile::tempdir().unwrap();
        let notes = song_dir.path().join("poznamky.md");
        let ideas = open_ideas(dir.path());
        assign(&ideas[0], "grey-morning", &notes).unwrap();
        discard(&ideas[1]).unwrap();
        assert!(open_ideas(dir.path()).is_empty());
        let all = list(dir.path());
        assert_eq!(all[0].state, IdeaState::Assigned("grey-morning".into()));
        assert_eq!(all[0].text, "first");
        assert_eq!(all[1].state, IdeaState::Discarded);
        assert_eq!(all[1].text, "second");
        let notes_text = std::fs::read_to_string(&notes).unwrap();
        assert!(notes_text.contains("## Nápady\n\n- 2026-10-01 10:03 · řádek · first\n"));
    }

    #[test]
    fn hand_written_lines_are_ideas_and_other_lines_stay() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("2026-09.md");
        std::fs::write(&file, "# moje\n\nnějaký text\n- napsané rukou\n- [ ] \n").unwrap();
        let ideas = list(dir.path());
        assert_eq!(ideas.len(), 1);
        assert_eq!(ideas[0].text, "napsané rukou");
        discard(&ideas[0]).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.starts_with(
            "# moje\n\nnějaký text\n- [x] bez data · řádek · ~~napsané rukou~~ (zahozeno)\n"
        ));
    }

    #[test]
    fn review_is_due_after_a_week() {
        let dir = tempfile::tempdir().unwrap();
        capture(dir.path(), IdeaKind::Line, "x", at(1, 10)).unwrap();
        let ideas = list(dir.path());
        assert!(!review_due(&ideas, "2026-10-07".parse().unwrap()));
        assert!(review_due(&ideas, "2026-10-08".parse().unwrap()));
    }

    #[test]
    fn kinds() {
        assert_eq!(IdeaKind::parse("nazev"), Some(IdeaKind::Title));
        assert_eq!(IdeaKind::parse("Téma"), Some(IdeaKind::Theme));
        assert_eq!(IdeaKind::Theme.next(), IdeaKind::Line);
    }
}
