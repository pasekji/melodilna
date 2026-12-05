//! The practice and writing session log (`cviceni/sezeni.jsonl`).

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::io::{self, Write};
use std::path::Path;

/// One finished session, one JSON object per line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionRecord {
    /// Date, `YYYY-MM-DD`.
    pub datum: String,
    /// Start time, `HH:MM`.
    pub zacatek: String,
    /// Length in minutes.
    pub minut: u32,
    /// What was done (activities).
    #[serde(default)]
    pub co: Vec<String>,
    /// What came out of it (songs, ideas, writing).
    #[serde(default)]
    pub vzniklo: Vec<String>,
    /// A round of the voice exercises (Ozvěna), when this record is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ozvena: Option<EchoRound>,
}

/// One round of Ozvěna in the log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EchoRound {
    /// The game (ozvena, vytah, najdi, stridacka).
    pub hra: String,
    /// Strictness (volna, stredni, prisna).
    #[serde(default)]
    pub prisnost: String,
    /// Length in seconds.
    pub sekund: u32,
    /// Tasks done.
    pub uloh: u32,
    /// The longest streak of hits.
    pub nejdelsi_serie: u32,
}

impl EchoRound {
    /// The log record of a round that started at `started` and lasted `seconds`.
    pub fn record(
        round: &crate::echo::Round,
        started: DateTime<Local>,
        seconds: u32,
    ) -> SessionRecord {
        SessionRecord {
            datum: started.format("%Y-%m-%d").to_string(),
            zacatek: started.format("%H:%M").to_string(),
            minut: seconds / 60,
            co: vec![crate::trf!("ozvěna: {}", "echo: {}", round.game.word())],
            vzniklo: vec![crate::trf!(
                "{} úloh, nejdelší série {}",
                "{} tasks, longest streak {}",
                round.tasks_done(),
                round.best_streak
            )],
            ozvena: Some(EchoRound {
                hra: round.game.slug().to_string(),
                prisnost: round.strictness.slug().to_string(),
                sekund: seconds,
                uloh: round.tasks_done() as u32,
                nejdelsi_serie: round.best_streak,
            }),
        }
    }
}

/// Collects what happens during a session.
#[derive(Debug, Clone)]
pub struct SessionLog {
    started: DateTime<Local>,
    activities: Vec<String>,
    created: Vec<String>,
}

impl SessionLog {
    pub fn start(now: DateTime<Local>) -> Self {
        SessionLog {
            started: now,
            activities: Vec::new(),
            created: Vec::new(),
        }
    }

    /// Notes an activity once ("psaní", "smyčka", ...).
    pub fn activity(&mut self, what: &str) {
        if !self.activities.iter().any(|a| a == what) {
            self.activities.push(what.to_string());
        }
    }

    /// Notes something that came out of the session.
    pub fn created(&mut self, what: String) {
        self.created.push(what);
    }

    pub fn has_content(&self) -> bool {
        !self.activities.is_empty() || !self.created.is_empty()
    }

    /// The record to store, or `None` when nothing happened.
    pub fn finish(&self, now: DateTime<Local>) -> Option<SessionRecord> {
        if !self.has_content() {
            return None;
        }
        let minutes = (now - self.started).num_seconds().max(0) as u32 / 60;
        Some(SessionRecord {
            datum: self.started.format("%Y-%m-%d").to_string(),
            zacatek: self.started.format("%H:%M").to_string(),
            minut: minutes,
            co: self.activities.clone(),
            vzniklo: self.created.clone(),
            ozvena: None,
        })
    }
}

/// Appends a record to the log file (creating it and its folder).
pub fn append(path: &Path, record: &SessionRecord) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let line = serde_json::to_string(record).map_err(io::Error::other)?;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(file, "{line}")
}

/// Reads all records; lines that don't parse are skipped and counted.
pub fn read(path: &Path) -> (Vec<SessionRecord>, usize) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return (Vec::new(), 0);
    };
    let mut records = Vec::new();
    let mut skipped = 0;
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        match serde_json::from_str(line) {
            Ok(record) => records.push(record),
            Err(_) => skipped += 1,
        }
    }
    (records, skipped)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn log_round_trip_and_tolerance() {
        let start = Local.with_ymd_and_hms(2026, 10, 11, 18, 5, 0).unwrap();
        let mut log = SessionLog::start(start);
        assert!(log.finish(start).is_none());
        log.activity("psaní");
        log.activity("psaní");
        log.activity("smyčka");
        log.created("píseň grey-morning".into());
        let record = log.finish(start + chrono::Duration::minutes(25)).unwrap();
        assert_eq!(record.minut, 25);
        assert_eq!(record.zacatek, "18:05");
        assert_eq!(record.co, vec!["psaní", "smyčka"]);

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cviceni/sezeni.jsonl");
        append(&path, &record).unwrap();
        // A hand-edited broken line in between.
        let mut text = std::fs::read_to_string(&path).unwrap();
        text.push_str("{rozbité\n");
        std::fs::write(&path, text).unwrap();
        append(&path, &record).unwrap();
        let (records, skipped) = read(&path);
        assert_eq!(records, vec![record.clone(), record]);
        assert_eq!(skipped, 1);
    }

    #[test]
    fn echo_rounds_in_the_log() {
        use crate::echo::{Game, Round, Strictness};
        let start = Local.with_ymd_and_hms(2026, 10, 17, 8, 30, 0).unwrap();
        let mut round = Round::new(
            Game::Lift,
            Strictness::Medium,
            crate::voice::VoiceRange::DEFAULT,
            9,
        );
        round.next_task();
        round.skip();
        let record = EchoRound::record(&round, start, 185);
        let echo = record.ozvena.clone().unwrap();
        assert_eq!(echo.hra, "vytah");
        assert_eq!(echo.uloh, 1);
        assert_eq!(record.minut, 3);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sezeni.jsonl");
        append(&path, &record).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"nejdelsi_serie\":0"), "{text}");
        assert_eq!(read(&path).0, vec![record]);
        // Ordinary sessions don't get the field.
        let mut log = SessionLog::start(start);
        log.activity("psaní");
        let plain = serde_json::to_string(&log.finish(start).unwrap()).unwrap();
        assert!(!plain.contains("ozvena"));
    }

    #[test]
    fn minimal_hand_written_record() {
        let record: SessionRecord =
            serde_json::from_str(r#"{"datum":"2026-01-01","zacatek":"10:00","minut":5}"#).unwrap();
        assert!(record.co.is_empty());
    }
}
