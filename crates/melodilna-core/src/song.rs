//! A song: a ChordPro document plus what Melodílna knows about it.
//!
//! Own data lives in `x_` directives: `x_stav` (status), `x_postup` and
//! `x_nalada` (progression and its mood, in the header for the whole song or
//! inside a section for that section), `x_takty` (bars per chord),
//! `x_opakovani` (repeats of a section), `x_zalozeno` and
//! `x_skica_dokoncena` (dates).

use crate::audio::sequencer::SectionPlan;
use crate::chordpro::{ChordedLine, Document, Line, layout_line, write_directive, write_lyrics};
use crate::music::chord::{Chord, parse_chord_list};
use crate::music::key::Key;
use crate::music::tempo::DEFAULT_BPM;
use crate::music::transpose::{CapoSuggestion, suggest_capo, transpose_chord};
use crate::progressions::Progression;
use crate::text::fold_diacritics;
use chrono::NaiveDate;

/// Most passes a section can repeat its progression.
pub const MAX_REPEATS: u32 = 32;

/// Where a song is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SongStatus {
    Sketch,
    InProgress,
    Done,
    Shelved,
}

impl SongStatus {
    pub const ALL: [SongStatus; 4] = [
        SongStatus::Sketch,
        SongStatus::InProgress,
        SongStatus::Done,
        SongStatus::Shelved,
    ];

    /// The Czech word stored in the song file (`x_stav`), the same in both
    /// languages of the interface.
    pub fn stored(self) -> &'static str {
        match self {
            SongStatus::Sketch => "skica",
            SongStatus::InProgress => "rozestavěno",
            SongStatus::Done => "hotovo",
            SongStatus::Shelved => "odloženo",
        }
    }

    /// The English word, also accepted in commands.
    fn english(self) -> &'static str {
        match self {
            SongStatus::Sketch => "sketch",
            SongStatus::InProgress => "in progress",
            SongStatus::Done => "done",
            SongStatus::Shelved => "shelved",
        }
    }

    /// The word shown in the interface.
    pub fn word(self) -> &'static str {
        crate::tr!(self.stored(), self.english())
    }

    /// Parses a status word in Czech (with or without diacritics) or in
    /// English (`in-progress` works too).
    pub fn parse(text: &str) -> Option<SongStatus> {
        let folded = fold_diacritics(text.trim())
            .to_lowercase()
            .replace(['-', '_'], " ");
        SongStatus::ALL
            .into_iter()
            .find(|s| fold_diacritics(s.stored()) == folded || s.english() == folded)
    }

    /// Order on the cover: work in progress first, then sketches, finished
    /// songs and shelved ones.
    pub fn cover_rank(self) -> u8 {
        match self {
            SongStatus::InProgress => 0,
            SongStatus::Sketch => 1,
            SongStatus::Done => 2,
            SongStatus::Shelved => 3,
        }
    }

    /// The next status in the cycle (for a single key in the interface).
    pub fn next(self) -> SongStatus {
        match self {
            SongStatus::Sketch => SongStatus::InProgress,
            SongStatus::InProgress => SongStatus::Done,
            SongStatus::Done => SongStatus::Shelved,
            SongStatus::Shelved => SongStatus::Sketch,
        }
    }
}

/// Kind of song section.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SectionKind {
    Intro,
    Verse,
    Chorus,
    Bridge,
    Outro,
    Other(String),
}

impl SectionKind {
    /// The standard sections, in the order they are offered.
    pub const OFFERED: [SectionKind; 5] = [
        SectionKind::Intro,
        SectionKind::Verse,
        SectionKind::Chorus,
        SectionKind::Bridge,
        SectionKind::Outro,
    ];

    /// From the part after `start_of_`.
    pub fn from_directive(suffix: &str) -> SectionKind {
        match suffix {
            "intro" => SectionKind::Intro,
            "verse" => SectionKind::Verse,
            "chorus" => SectionKind::Chorus,
            "bridge" => SectionKind::Bridge,
            "outro" => SectionKind::Outro,
            other => SectionKind::Other(other.to_string()),
        }
    }

    /// The part after `start_of_` / `end_of_`.
    pub fn directive(&self) -> &str {
        match self {
            SectionKind::Intro => "intro",
            SectionKind::Verse => "verse",
            SectionKind::Chorus => "chorus",
            SectionKind::Bridge => "bridge",
            SectionKind::Outro => "outro",
            SectionKind::Other(name) => name,
        }
    }

    /// The word shown in the interface (and used as the label of a new section).
    pub fn word(&self) -> &str {
        match self {
            SectionKind::Intro => "intro",
            SectionKind::Verse => crate::tr!("sloka", "verse"),
            SectionKind::Chorus => crate::tr!("refrén", "chorus"),
            SectionKind::Bridge => "bridge",
            SectionKind::Outro => "outro",
            SectionKind::Other(name) => name,
        }
    }
}

/// A section found in the document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub kind: SectionKind,
    /// Label from the start directive, e.g. "sloka 1".
    pub label: Option<String>,
    /// Line of the start directive (or first line of an implicit section).
    pub start: usize,
    /// Last line belonging to the section (the end directive when there is one).
    pub end: usize,
    /// `false` for the implicit section of a file without sections.
    pub explicit: bool,
}

impl Section {
    /// Name shown in the interface.
    pub fn name(&self) -> String {
        self.label
            .clone()
            .unwrap_or_else(|| self.kind.word().to_string())
    }
}

/// One line of the song preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviewLine {
    /// Section heading.
    Heading {
        section: usize,
        text: String,
    },
    /// Lyrics, with chords above when there are any.
    Lyrics {
        section: Option<usize>,
        source_line: usize,
        line: ChordedLine,
    },
    /// A visible ChordPro comment (`{comment: ...}`).
    Note(String),
    Blank,
}

/// A song document.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Song {
    pub doc: Document,
}

impl Song {
    pub fn parse(text: &str) -> Song {
        Song {
            doc: Document::parse(text),
        }
    }

    pub fn to_text(&self) -> String {
        self.doc.to_text()
    }

    /// A new sketch with a default progression, tempo and meter, and two empty sections.
    pub fn new_sketch(
        title: &str,
        progression: &Progression,
        bpm: u32,
        beats_per_bar: u32,
        today: NaiveDate,
    ) -> Song {
        let key = progression
            .key()
            .map(|k| k.chordpro_name())
            .unwrap_or_else(|| "C".into());
        let text = format!(
            "{{title: {title}}}\n{{key: {key}}}\n{{tempo: {bpm}}}\n{{time: {beats_per_bar}/4}}\n\
             {{x_stav: {}}}\n{{x_zalozeno: {today}}}\n{{x_postup: {}}}\n{{x_nalada: {}}}\n\n\
             {{start_of_verse: {} 1}}\n{{end_of_verse}}\n\n\
             {{start_of_chorus: {}}}\n{{end_of_chorus}}\n",
            SongStatus::Sketch.stored(),
            progression.chord_line(),
            progression.nalada,
            SectionKind::Verse.word(),
            SectionKind::Chorus.word(),
        );
        Song::parse(&text)
    }

    // ----- directives -------------------------------------------------

    /// Index of the first line that is not part of the header (a section
    /// start or lyrics).
    fn header_end(&self) -> usize {
        (0..self.doc.lines.len())
            .find(|&i| match self.doc.line(i) {
                Line::Lyrics(_) => true,
                Line::Directive { name, .. } => name.starts_with("start_of_"),
                _ => false,
            })
            .unwrap_or(self.doc.lines.len())
    }

    /// Value of the first header directive called `name`.
    pub fn directive(&self, name: &str) -> Option<String> {
        (0..self.header_end()).find_map(|i| match self.doc.line(i) {
            Line::Directive { name: n, value } if n == name => Some(value.unwrap_or_default()),
            _ => None,
        })
    }

    /// Sets a header directive: replaces the first one, or adds it after the
    /// last header directive.
    pub fn set_directive(&mut self, name: &str, value: &str) {
        let end = self.header_end();
        let line = write_directive(name, Some(value));
        if let Some(i) = (0..end)
            .find(|&i| matches!(self.doc.line(i), Line::Directive { name: n, .. } if n == name))
        {
            self.doc.lines[i] = line;
            return;
        }
        let insert_at = (0..end)
            .rev()
            .find(|&i| matches!(self.doc.line(i), Line::Directive { .. }))
            .map_or(0, |i| i + 1);
        self.doc.lines.insert(insert_at, line);
        if self.doc.lines.len() == 1 {
            self.doc.trailing_newline = true;
        }
    }

    /// Removes every header directive called `name`. Returns whether any was there.
    pub fn remove_directive(&mut self, name: &str) -> bool {
        let end = self.header_end();
        let found: Vec<usize> = (0..end)
            .filter(|&i| matches!(self.doc.line(i), Line::Directive { name: n, .. } if n == name))
            .collect();
        for i in found.iter().rev() {
            self.doc.lines.remove(*i);
        }
        !found.is_empty()
    }

    /// Directive inside a section (before its first lyrics).
    fn section_directive(&self, section: &Section, name: &str) -> Option<(usize, String)> {
        let first = if section.explicit {
            section.start + 1
        } else {
            section.start
        };
        (first..=section.end.min(self.doc.lines.len().saturating_sub(1))).find_map(|i| {
            match self.doc.line(i) {
                Line::Directive { name: n, value } if n == name => {
                    Some((i, value.unwrap_or_default()))
                }
                _ => None,
            }
        })
    }

    // ----- metadata ---------------------------------------------------

    pub fn title(&self) -> Option<String> {
        self.directive("title").filter(|t| !t.is_empty())
    }

    /// Status; unknown or missing counts as a sketch.
    pub fn status(&self) -> SongStatus {
        self.directive("x_stav")
            .and_then(|s| SongStatus::parse(&s))
            .unwrap_or(SongStatus::Sketch)
    }

    /// Changes the status. Leaving the sketch state for the first time
    /// records the date the sketch was finished.
    pub fn set_status(&mut self, status: SongStatus, today: NaiveDate) {
        let leaving_sketch = self.status() == SongStatus::Sketch
            && matches!(status, SongStatus::InProgress | SongStatus::Done);
        if leaving_sketch && self.directive("x_skica_dokoncena").is_none() {
            self.set_directive("x_skica_dokoncena", &today.to_string());
        }
        self.set_directive("x_stav", status.stored());
    }

    /// Date the sketch was finished, if known.
    pub fn sketch_finished(&self) -> Option<NaiveDate> {
        self.directive("x_skica_dokoncena")
            .and_then(|d| d.trim().parse().ok())
    }

    /// Is this a finished sketch (it left the sketch state)?
    pub fn is_finished_sketch(&self) -> bool {
        self.sketch_finished().is_some()
            || matches!(self.status(), SongStatus::InProgress | SongStatus::Done)
    }

    pub fn created(&self) -> Option<NaiveDate> {
        self.directive("x_zalozeno")
            .and_then(|d| d.trim().parse().ok())
    }

    pub fn tempo(&self) -> u32 {
        self.directive("tempo")
            .and_then(|t| t.trim().parse::<f32>().ok())
            .map(|t| crate::music::tempo::clamp_bpm(t.round() as u32))
            .unwrap_or(DEFAULT_BPM)
    }

    pub fn set_tempo(&mut self, bpm: u32) {
        self.set_directive("tempo", &crate::music::tempo::clamp_bpm(bpm).to_string());
    }

    /// Beats per bar from `{time: 3/4}`; four when missing.
    pub fn beats_per_bar(&self) -> u32 {
        self.directive("time")
            .and_then(|t| t.split('/').next().and_then(|n| n.trim().parse().ok()))
            .filter(|&n: &u32| (1..=12).contains(&n))
            .unwrap_or(4)
    }

    pub fn set_beats_per_bar(&mut self, beats: u32) {
        self.set_directive("time", &format!("{}/4", beats.clamp(1, 12)));
    }

    pub fn bars_per_chord(&self) -> u32 {
        self.directive("x_takty")
            .and_then(|t| t.trim().parse().ok())
            .filter(|&n: &u32| (1..=16).contains(&n))
            .unwrap_or(1)
    }

    /// The song's progression (header `x_postup`).
    pub fn progression(&self) -> Vec<Chord> {
        self.directive("x_postup")
            .and_then(|p| parse_chord_list(&p).ok())
            .unwrap_or_default()
    }

    pub fn mood(&self) -> Option<String> {
        self.directive("x_nalada").filter(|m| !m.is_empty())
    }

    /// Key from `{key}`, or guessed from the progression.
    pub fn key(&self) -> Option<Key> {
        self.directive("key")
            .and_then(|k| Key::parse(&k))
            .or_else(|| Key::guess_from(&self.progression()))
    }

    // ----- sections ---------------------------------------------------

    /// Sections in document order. A file without sections has one
    /// implicit section with all of its lyrics.
    pub fn sections(&self) -> Vec<Section> {
        let mut sections = Vec::new();
        let mut open: Option<Section> = None;
        for i in 0..self.doc.lines.len() {
            if let Line::Directive { name, value } = self.doc.line(i) {
                if let Some(kind) = name.strip_prefix("start_of_") {
                    if let Some(mut previous) = open.take() {
                        previous.end = i.saturating_sub(1).max(previous.start);
                        sections.push(previous);
                    }
                    open = Some(Section {
                        kind: SectionKind::from_directive(kind),
                        label: value.filter(|v| !v.is_empty()),
                        start: i,
                        end: i,
                        explicit: true,
                    });
                } else if name.starts_with("end_of_")
                    && let Some(mut section) = open.take()
                {
                    section.end = i;
                    sections.push(section);
                }
            }
        }
        if let Some(mut section) = open {
            section.end = self.doc.lines.len().saturating_sub(1).max(section.start);
            sections.push(section);
        }
        if sections.is_empty() {
            let first_lyrics =
                (0..self.doc.lines.len()).find(|&i| matches!(self.doc.line(i), Line::Lyrics(_)));
            if let Some(start) = first_lyrics {
                sections.push(Section {
                    kind: SectionKind::Verse,
                    label: None,
                    start,
                    end: self.doc.lines.len() - 1,
                    explicit: false,
                });
            }
        }
        sections
    }

    /// Index of the section containing `line`.
    pub fn section_at_line(&self, line: usize) -> Option<usize> {
        self.sections()
            .iter()
            .position(|s| s.start <= line && line <= s.end)
    }

    /// The progression a section plays: its own `x_postup`, or the song's.
    pub fn section_progression(&self, index: usize) -> Vec<Chord> {
        let sections = self.sections();
        let own = sections
            .get(index)
            .and_then(|s| self.section_directive(s, "x_postup"))
            .and_then(|(_, p)| parse_chord_list(&p).ok())
            .filter(|c| !c.is_empty());
        own.unwrap_or_else(|| self.progression())
    }

    /// The mood of a section's progression.
    pub fn section_mood(&self, index: usize) -> Option<String> {
        let sections = self.sections();
        let section = sections.get(index)?;
        if self.section_directive(section, "x_postup").is_some() {
            self.section_directive(section, "x_nalada").map(|(_, m)| m)
        } else {
            self.mood()
        }
    }

    /// Gives a section its own progression, moved into the song's key.
    pub fn set_section_progression(&mut self, index: usize, progression: &Progression) {
        let progression = match self.key() {
            Some(key) => progression.in_key(key),
            None => progression.clone(),
        };
        self.set_section_chords(index, &progression);
    }

    /// Gives a section its own progression exactly as given (no key change).
    pub fn set_section_chords(&mut self, index: usize, progression: &Progression) {
        let sections = self.sections();
        let Some(section) = sections.get(index) else {
            return;
        };
        if !section.explicit {
            self.set_directive("x_postup", &progression.chord_line());
            self.set_directive("x_nalada", &progression.nalada);
            return;
        }
        // Inserted right after the start line, so the last one ends up first.
        let values = [
            ("x_nalada", progression.nalada.clone()),
            ("x_postup", progression.chord_line()),
        ];
        for (name, value) in values {
            let section = self.sections()[index].clone();
            let line = write_directive(name, Some(&value));
            match self.section_directive(&section, name) {
                Some((i, _)) => self.doc.lines[i] = line,
                None => self.doc.lines.insert(section.start + 1, line),
            }
        }
    }

    /// Chords written in a section's lyrics.
    pub fn section_chords(&self, index: usize) -> Vec<String> {
        let sections = self.sections();
        let Some(section) = sections.get(index) else {
            return Vec::new();
        };
        (section.start..=section.end)
            .flat_map(|i| match self.doc.line(i) {
                Line::Lyrics(segments) => segments.into_iter().filter_map(|s| s.chord).collect(),
                _ => Vec::new(),
            })
            .collect()
    }

    /// Does the section contain any lyrics text?
    pub fn section_has_lyrics(&self, index: usize) -> bool {
        let sections = self.sections();
        let Some(section) = sections.get(index) else {
            return false;
        };
        (section.start..=section.end).any(|i| match self.doc.line(i) {
            Line::Lyrics(segments) => segments.iter().any(|s| !s.text.trim().is_empty()),
            _ => false,
        })
    }

    /// Lines of lyrics in a section (lines with words or chords).
    pub fn section_text_lines(&self, index: usize) -> usize {
        let sections = self.sections();
        let Some(section) = sections.get(index) else {
            return 0;
        };
        (section.start..=section.end)
            .filter(|&i| match self.doc.line(i) {
                Line::Lyrics(segments) => segments
                    .iter()
                    .any(|s| s.chord.is_some() || !s.text.trim().is_empty()),
                _ => false,
            })
            .count()
    }

    /// The default length of a section: one pass of its progression per line
    /// of lyrics, and one pass when it has no lyrics yet.
    pub fn default_section_repeats(&self, index: usize) -> u32 {
        (self.section_text_lines(index) as u32).clamp(1, MAX_REPEATS)
    }

    /// The `x_opakovani` set by hand for a section, if any. A file without
    /// sections keeps it in the header.
    fn manual_repeats(&self, index: usize) -> Option<(Option<usize>, u32)> {
        let sections = self.sections();
        let section = sections.get(index)?;
        let found = if section.explicit {
            self.section_directive(section, "x_opakovani")
                .map(|(line, v)| (Some(line), v))
        } else {
            self.directive("x_opakovani").map(|v| (None, v))
        };
        let (line, value) = found?;
        let n = value.trim().parse::<u32>().ok()?;
        Some((line, n.clamp(1, MAX_REPEATS)))
    }

    /// Was the length of a section set by hand?
    pub fn section_repeats_manual(&self, index: usize) -> bool {
        self.manual_repeats(index).is_some()
    }

    /// How many passes of its progression a section plays: the number set by
    /// hand (`x_opakovani`), otherwise the default.
    pub fn section_repeats(&self, index: usize) -> u32 {
        self.manual_repeats(index)
            .map(|(_, n)| n)
            .unwrap_or_else(|| self.default_section_repeats(index))
    }

    /// Sets the length of a section by hand. Setting it back to the default
    /// removes the setting, so the length follows the lyrics again.
    pub fn set_section_repeats(&mut self, index: usize, repeats: u32) {
        let sections = self.sections();
        let Some(section) = sections.get(index).cloned() else {
            return;
        };
        let repeats = repeats.clamp(1, MAX_REPEATS);
        let is_default = repeats == self.default_section_repeats(index);
        let existing = self.manual_repeats(index);
        if !section.explicit {
            if is_default {
                let end = self.header_end();
                if let Some(i) = (0..end).find(|&i| {
                    matches!(self.doc.line(i), Line::Directive { ref name, .. } if name == "x_opakovani")
                }) {
                    self.doc.lines.remove(i);
                }
            } else {
                self.set_directive("x_opakovani", &repeats.to_string());
            }
            return;
        }
        let line = write_directive("x_opakovani", Some(&repeats.to_string()));
        match (existing, is_default) {
            (Some((Some(i), _)), true) => {
                self.doc.lines.remove(i);
            }
            (Some((Some(i), _)), false) => self.doc.lines[i] = line,
            (_, true) => {}
            (_, false) => self.doc.lines.insert(section.start + 1, line),
        }
    }

    /// The song form for playback.
    pub fn form_plan(&self) -> Vec<SectionPlan> {
        let sections = self.sections();
        if sections.is_empty() {
            return vec![SectionPlan {
                label: crate::tr!("píseň", "song").into(),
                chords: self.progression(),
                repeats: 1,
            }];
        }
        sections
            .iter()
            .enumerate()
            .map(|(i, s)| SectionPlan {
                label: s.name(),
                chords: self.section_progression(i),
                repeats: self.section_repeats(i),
            })
            .collect()
    }

    /// Moves section `index` one place up (`-1`) or down (`+1`).
    /// Returns the new index, or `None` when it can't move.
    pub fn move_section(&mut self, index: usize, delta: i32) -> Option<usize> {
        let sections = self.sections();
        let other = index as i64 + delta as i64;
        if other < 0 || other as usize >= sections.len() || delta == 0 {
            return None;
        }
        let (first, second) = if delta < 0 {
            (&sections[other as usize], &sections[index])
        } else {
            (&sections[index], &sections[other as usize])
        };
        if !first.explicit || !second.explicit {
            return None;
        }
        let lines = &self.doc.lines;
        let mut new_lines = Vec::with_capacity(lines.len());
        new_lines.extend_from_slice(&lines[..first.start]);
        new_lines.extend_from_slice(&lines[second.start..=second.end]);
        new_lines.extend_from_slice(&lines[first.end + 1..second.start]);
        new_lines.extend_from_slice(&lines[first.start..=first.end]);
        new_lines.extend_from_slice(&lines[second.end + 1..]);
        self.doc.lines = new_lines;
        Some(other as usize)
    }

    /// Adds an empty section after section `after` (or at the end).
    /// Returns its index.
    pub fn add_section(&mut self, kind: SectionKind, after: Option<usize>) -> usize {
        let sections = self.sections();
        let label = match kind {
            SectionKind::Verse => {
                let verses = sections.iter().filter(|s| s.kind == kind).count();
                format!("{} {}", kind.word(), verses + 1)
            }
            _ => kind.word().to_string(),
        };
        let (insert_at, new_index) = match after.and_then(|i| sections.get(i).map(|s| (i, s))) {
            Some((i, s)) => (s.end + 1, i + 1),
            None => (self.doc.lines.len(), sections.len()),
        };
        let block = vec![
            String::new(),
            write_directive(&format!("start_of_{}", kind.directive()), Some(&label)),
            write_directive(&format!("end_of_{}", kind.directive()), None),
        ];
        // Drop the blank line when inserting right after another blank line.
        let skip_blank = insert_at > 0
            && self
                .doc
                .lines
                .get(insert_at - 1)
                .is_some_and(|l| l.trim().is_empty());
        let block: Vec<String> = block.into_iter().skip(usize::from(skip_blank)).collect();
        for (offset, line) in block.into_iter().enumerate() {
            self.doc.lines.insert(insert_at + offset, line);
        }
        self.doc.trailing_newline = true;
        new_index
    }

    /// Removes a section with everything in it.
    pub fn remove_section(&mut self, index: usize) -> bool {
        let sections = self.sections();
        let Some(section) = sections.get(index).filter(|s| s.explicit) else {
            return false;
        };
        let mut end = section.end;
        // Take one following blank line along, so blanks don't pile up.
        if self
            .doc
            .lines
            .get(end + 1)
            .is_some_and(|l| l.trim().is_empty())
        {
            end += 1;
        }
        self.doc.lines.drain(section.start..=end);
        true
    }

    /// Adds lyrics lines at the end of a section (or of the song).
    pub fn append_lyrics(&mut self, section: Option<usize>, lines: &[String]) {
        let sections = self.sections();
        let insert_at = match section.and_then(|i| sections.get(i)) {
            Some(s) if s.explicit => {
                let closing = matches!(
                    self.doc.line(s.end),
                    Line::Directive { ref name, .. } if name.starts_with("end_of_")
                );
                if closing { s.end } else { s.end + 1 }
            }
            _ => self.doc.lines.len(),
        };
        for (offset, line) in lines.iter().enumerate() {
            self.doc.lines.insert(insert_at + offset, line.clone());
        }
        self.doc.trailing_newline = true;
    }

    // ----- transposition ----------------------------------------------

    /// Every chord the song uses: progressions and chords in the lyrics.
    pub fn all_chords(&self) -> Vec<Chord> {
        let mut chords: Vec<Chord> = Vec::new();
        let mut add = |chord: Chord| {
            if !chords.contains(&chord) {
                chords.push(chord);
            }
        };
        for i in 0..self.sections().len().max(1) {
            for chord in self.section_progression(i) {
                add(chord);
            }
        }
        for i in 0..self.doc.lines.len() {
            if let Line::Lyrics(segments) = self.doc.line(i) {
                for name in segments.into_iter().filter_map(|s| s.chord) {
                    if let Some(chord) = Chord::parse(&name) {
                        add(chord);
                    }
                }
            }
        }
        chords
    }

    /// Moves the whole song up or down by semitones: chords in the lyrics,
    /// all progressions and the key. Returns capo advice for the new chords.
    pub fn transpose(&mut self, semitones: i32) -> Option<CapoSuggestion> {
        let key = self.key();
        let move_chord = |name: &str| -> String {
            match Chord::parse(name) {
                Some(chord) => transpose_chord(&chord, semitones, key).to_string(),
                None => name.to_string(),
            }
        };
        for i in 0..self.doc.lines.len() {
            match self.doc.line(i) {
                Line::Lyrics(mut segments) if segments.iter().any(|s| s.chord.is_some()) => {
                    for segment in &mut segments {
                        if let Some(chord) = &segment.chord {
                            segment.chord = Some(move_chord(chord));
                        }
                    }
                    self.doc.lines[i] = write_lyrics(&segments);
                }
                Line::Directive {
                    name,
                    value: Some(value),
                } if name == "x_postup" => {
                    let moved: Vec<String> = value.split_whitespace().map(move_chord).collect();
                    self.doc.lines[i] = write_directive("x_postup", Some(&moved.join(" ")));
                }
                _ => {}
            }
        }
        if let Some(key) = key {
            self.set_directive("key", &key.transposed(semitones).chordpro_name());
        }
        suggest_capo(&self.all_chords())
    }

    // ----- writing help -----------------------------------------------

    /// The preview: section headings, chords above lyrics, visible comments.
    pub fn preview(&self) -> Vec<PreviewLine> {
        let sections = self.sections();
        let section_of = |line: usize| {
            sections
                .iter()
                .position(|s| s.start <= line && line <= s.end)
        };
        let mut out: Vec<PreviewLine> = Vec::new();
        for i in 0..self.doc.lines.len() {
            match self.doc.line(i) {
                Line::Directive { name, value } => {
                    if name.starts_with("start_of_")
                        && let Some(index) = section_of(i)
                    {
                        if out.last().is_some_and(|l| *l != PreviewLine::Blank) {
                            out.push(PreviewLine::Blank);
                        }
                        out.push(PreviewLine::Heading {
                            section: index,
                            text: sections[index].name(),
                        });
                    } else if name.starts_with("comment") {
                        out.push(PreviewLine::Note(value.unwrap_or_default()));
                    }
                }
                Line::Lyrics(segments) => out.push(PreviewLine::Lyrics {
                    section: section_of(i),
                    source_line: i,
                    line: layout_line(&segments),
                }),
                Line::Empty => {
                    if out.last().is_some_and(|l| *l != PreviewLine::Blank) {
                        out.push(PreviewLine::Blank);
                    }
                }
                Line::Comment(_) => {}
            }
        }
        while out.last() == Some(&PreviewLine::Blank) {
            out.pop();
        }
        out
    }

    /// Does the song have any lyrics text?
    pub fn has_lyrics(&self) -> bool {
        (0..self.doc.lines.len()).any(|i| match self.doc.line(i) {
            Line::Lyrics(segments) => segments.iter().any(|s| !s.text.trim().is_empty()),
            _ => false,
        })
    }

    /// Does the song have chords in its lyrics?
    pub fn has_chords_in_lyrics(&self) -> bool {
        (0..self.doc.lines.len()).any(|i| match self.doc.line(i) {
            Line::Lyrics(segments) => segments.iter().any(|s| s.chord.is_some()),
            _ => false,
        })
    }

    /// One sentence: what to do next with this song.
    pub fn next_step(&self) -> &'static str {
        match self.status() {
            SongStatus::Shelved => crate::tr!(
                "nech ji odpočinout, nebo ji vrať mezi skici",
                "let it rest, or bring it back to the sketches"
            ),
            SongStatus::Done => crate::tr!(
                "zahraj si ji celou a užij si ji",
                "play it through and enjoy it"
            ),
            SongStatus::InProgress => {
                let sections = self.sections();
                let empty = (0..sections.len()).any(|i| !self.section_has_lyrics(i));
                if empty {
                    crate::tr!("dopiš prázdné sekce", "fill in the empty sections")
                } else {
                    crate::tr!(
                        "přehraj celou formu a oprav místa, která drhnou",
                        "play the whole form and fix the rough spots"
                    )
                }
            }
            SongStatus::Sketch => {
                let has_chorus = self
                    .sections()
                    .iter()
                    .enumerate()
                    .any(|(i, s)| s.kind == SectionKind::Chorus && self.section_has_lyrics(i));
                if !self.has_lyrics() {
                    crate::tr!("napiš první řádek", "write the first line")
                } else if !self.has_chords_in_lyrics() {
                    crate::tr!(
                        "vlož do textu akordy a poslechni si, jak sedí",
                        "put chords into the lyrics and hear how they fit"
                    )
                } else if !has_chorus {
                    crate::tr!("najdi refrén", "find the chorus")
                } else {
                    crate::tr!(
                        "přehraj skicu celou a rozhodni, jestli je hotová",
                        "play the sketch through and decide if it is done"
                    )
                }
            }
        }
    }
}

/// The chord to insert at the editor cursor: the next chord of the
/// progression of the section under the cursor, counting the chords already
/// written in that section before the cursor. `column` counts characters.
pub fn next_chord_at(lines: &[String], row: usize, column: usize) -> Option<Chord> {
    let song = Song {
        doc: Document {
            lines: lines.to_vec(),
            trailing_newline: true,
        },
    };
    let section_index = song.section_at_line(row);
    let progression = match section_index {
        Some(i) => song.section_progression(i),
        None => song.progression(),
    };
    if progression.is_empty() {
        return None;
    }
    let first_line = section_index.map(|i| song.sections()[i].start).unwrap_or(0);
    let mut count = 0;
    for (i, raw) in lines.iter().enumerate().take(row + 1).skip(first_line) {
        let text: String = if i == row {
            raw.chars().take(column).collect()
        } else {
            raw.clone()
        };
        // Only complete [chord] marks before the cursor count.
        if let Line::Lyrics(segments) = crate::chordpro::parse_line(&text) {
            count += segments.iter().filter(|s| s.chord.is_some()).count();
        }
    }
    Some(progression[count % progression.len()].clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progressions::builtin;

    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    fn sketch() -> Song {
        Song::new_sketch("grey morning", &builtin()[0], 92, 4, day("2026-10-11"))
    }

    #[test]
    fn new_sketch_has_defaults() {
        let song = sketch();
        assert_eq!(song.title().as_deref(), Some("grey morning"));
        assert_eq!(song.status(), SongStatus::Sketch);
        assert_eq!(song.tempo(), 92);
        assert_eq!(song.beats_per_bar(), 4);
        assert_eq!(song.key().unwrap().display_name(), "A moll");
        assert_eq!(song.mood().as_deref(), Some("melancholická"));
        assert_eq!(song.created(), Some(day("2026-10-11")));
        let sections = song.sections();
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].name(), "sloka 1");
        assert_eq!(sections[1].kind, SectionKind::Chorus);
        // Playable right away: both sections play the progression once.
        let plan = song.form_plan();
        assert_eq!(plan.len(), 2);
        assert_eq!(plan[0].chords.len(), 4);
        assert_eq!(plan[0].repeats, 1);
        assert_eq!(song.next_step(), "napiš první řádek");
        // Valid ChordPro: every directive is in braces and the text parses back.
        assert_eq!(Song::parse(&song.to_text()), song);
    }

    #[test]
    fn status_changes_record_the_finished_sketch() {
        let mut song = sketch();
        assert!(!song.is_finished_sketch());
        song.set_status(SongStatus::InProgress, day("2026-10-12"));
        assert_eq!(song.status(), SongStatus::InProgress);
        assert_eq!(song.sketch_finished(), Some(day("2026-10-12")));
        song.set_status(SongStatus::Done, day("2026-10-20"));
        assert_eq!(song.sketch_finished(), Some(day("2026-10-12")));
        assert!(song.to_text().contains("{x_stav: hotovo}"));
        assert_eq!(
            SongStatus::parse("rozestaveno"),
            Some(SongStatus::InProgress)
        );
        assert_eq!(SongStatus::parse("Odloženo"), Some(SongStatus::Shelved));
    }

    #[test]
    fn hand_written_file_without_our_directives() {
        let text = "{t: static}\n[C]Hello [G]there\nsecond line\n";
        let song = Song::parse(text);
        assert_eq!(song.title().as_deref(), Some("static"));
        assert_eq!(song.status(), SongStatus::Sketch);
        assert_eq!(song.tempo(), 92);
        let sections = song.sections();
        assert_eq!(sections.len(), 1);
        assert!(!sections[0].explicit);
        assert_eq!(song.section_chords(0), vec!["C", "G"]);
        assert_eq!(song.to_text(), text);
    }

    #[test]
    fn remove_directive_from_the_header() {
        let mut song = Song::parse("{title: x}\n{x_a: 1}\n{tempo: 90}\n\n[Am]la {x_a: 2}\n");
        assert!(song.remove_directive("x_a"));
        assert_eq!(
            song.to_text(),
            "{title: x}\n{tempo: 90}\n\n[Am]la {x_a: 2}\n"
        );
        assert!(!song.remove_directive("x_a"));
    }

    #[test]
    fn set_directive_keeps_other_lines() {
        let mut song = Song::parse("{title: x}\n# keep me\n\n[Am]la\n");
        song.set_tempo(100);
        assert_eq!(
            song.to_text(),
            "{title: x}\n{tempo: 100}\n# keep me\n\n[Am]la\n"
        );
        song.set_tempo(80);
        assert_eq!(
            song.to_text(),
            "{title: x}\n{tempo: 80}\n# keep me\n\n[Am]la\n"
        );
        let mut empty = Song::parse("");
        empty.set_directive("title", "nic");
        assert_eq!(empty.to_text(), "{title: nic}\n");
    }

    #[test]
    fn section_progressions_and_repeats() {
        let mut song = sketch();
        song.set_section_progression(1, &builtin()[1]);
        assert_eq!(song.section_mood(1).as_deref(), Some("otevřená"));
        assert_eq!(song.section_mood(0).as_deref(), Some("melancholická"));
        let names: Vec<String> = song
            .section_progression(1)
            .iter()
            .map(|c| c.to_string())
            .collect();
        assert_eq!(names, ["C", "G", "Am", "F"]);
        // Setting it again replaces instead of duplicating.
        song.set_section_progression(1, &builtin()[2]);
        assert_eq!(song.to_text().matches("x_postup").count(), 2);

        song.append_lyrics(
            Some(0),
            &[
                "[Am]one [F]two [C]three".to_string(),
                "[G]four [Am]five".to_string(),
            ],
        );
        assert!(song.section_has_lyrics(0));
        let text = song.to_text();
        assert!(text.contains("[G]four [Am]five\n{end_of_verse}"), "{text}");
    }

    #[test]
    fn section_length_is_one_pass_per_line_of_lyrics() {
        let mut song = sketch();
        // No lyrics: one pass.
        assert_eq!(song.section_repeats(0), 1);
        // Lines count, not chords: one line with five chords is one pass.
        song.append_lyrics(
            Some(0),
            &["[Am]one [F]two [C]three [G]four [Am]five".to_string()],
        );
        assert_eq!(song.section_repeats(0), 1);
        // Blank lines don't count; a line with words but no chords does.
        song.append_lyrics(
            Some(0),
            &[
                String::new(),
                "words without chords".to_string(),
                "[G]".to_string(),
            ],
        );
        assert_eq!(song.section_text_lines(0), 3);
        assert_eq!(song.section_repeats(0), 3);
        assert!(!song.section_repeats_manual(0));
        assert_eq!(song.form_plan()[0].repeats, 3);
        assert_eq!(song.form_plan()[1].repeats, 1);
    }

    #[test]
    fn section_length_set_by_hand() {
        let mut song = sketch();
        song.set_section_repeats(1, 4);
        assert_eq!(song.section_repeats(1), 4);
        assert!(song.section_repeats_manual(1));
        assert!(
            song.to_text()
                .contains("{start_of_chorus: refrén}\n{x_opakovani: 4}\n")
        );
        song.set_section_repeats(1, 2);
        assert_eq!(song.to_text().matches("x_opakovani").count(), 1);
        // Back to the default: the setting goes away and lyrics decide again.
        song.set_section_repeats(1, 1);
        assert!(!song.to_text().contains("x_opakovani"));
        assert!(!song.section_repeats_manual(1));
        // A file without sections keeps it in the header.
        let mut loose = Song::parse("{title: x}\n[C]one\n");
        loose.set_section_repeats(0, 3);
        assert_eq!(loose.section_repeats(0), 3);
        assert_eq!(loose.to_text(), "{title: x}\n{x_opakovani: 3}\n[C]one\n");
        loose.set_section_repeats(0, 1);
        assert_eq!(loose.to_text(), "{title: x}\n[C]one\n");
    }

    #[test]
    fn moving_adding_and_removing_sections() {
        let mut song = sketch();
        song.append_lyrics(Some(0), &["verse words".to_string()]);
        song.append_lyrics(Some(1), &["chorus words".to_string()]);
        assert_eq!(song.move_section(1, -1), Some(0));
        let sections = song.sections();
        assert_eq!(sections[0].kind, SectionKind::Chorus);
        assert_eq!(sections[1].kind, SectionKind::Verse);
        assert!(song.to_text().find("chorus words") < song.to_text().find("verse words"));
        assert_eq!(song.move_section(0, -1), None);
        assert_eq!(song.move_section(1, 1), None);

        let index = song.add_section(SectionKind::Verse, Some(1));
        assert_eq!(index, 2);
        assert_eq!(song.sections()[2].name(), "sloka 2");
        let bridge = song.add_section(SectionKind::Bridge, None);
        assert_eq!(song.sections()[bridge].kind, SectionKind::Bridge);
        assert!(song.remove_section(bridge));
        assert_eq!(song.sections().len(), 3);
        // The document is still well formed.
        let again = Song::parse(&song.to_text());
        assert_eq!(again.sections().len(), 3);
    }

    #[test]
    fn transposing_moves_everything_and_suggests_capo() {
        let mut song = sketch();
        song.append_lyrics(Some(0), &["[Am]Grey morning [F]light".to_string()]);
        let capo = song.transpose(2);
        assert_eq!(song.key().unwrap().display_name(), "B moll");
        assert!(song.to_text().contains("[Bm]Grey morning [G]light"));
        assert!(song.to_text().contains("{x_postup: Bm G D A}"));
        let capo = capo.expect("Bm is a barré, a capo helps");
        assert_eq!(capo.capo, 7);
        song.transpose(-2);
        assert!(song.to_text().contains("[Am]Grey morning [F]light"));
        assert!(song.to_text().contains("{key: Am}"));
    }

    #[test]
    fn unknown_chords_survive_transposition() {
        let mut song = Song::parse("{key: C}\n[C]a [*riff]b [N.C.]c\n");
        song.transpose(1);
        assert!(song.to_text().contains("[Db]a [*riff]b [N.C.]c"));
    }

    #[test]
    fn preview_lines() {
        let mut song = sketch();
        song.append_lyrics(Some(0), &["[Am]Grey morning [F]light".to_string()]);
        let preview = song.preview();
        assert!(matches!(&preview[0], PreviewLine::Heading { text, .. } if text == "sloka 1"));
        match &preview[1] {
            PreviewLine::Lyrics { line, section, .. } => {
                assert_eq!(line.chords, "Am           F");
                assert_eq!(*section, Some(0));
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(preview[2], PreviewLine::Blank);
        assert!(matches!(&preview[3], PreviewLine::Heading { text, .. } if text == "refrén"));
    }

    #[test]
    fn next_chord_follows_the_section_progression() {
        let mut song = sketch();
        song.set_section_progression(1, &builtin()[1]);
        let lines: Vec<String> = song.to_text().lines().map(String::from).collect::<Vec<_>>();
        let verse_start = song.sections()[0].start;
        let mut lines = lines;
        lines.insert(verse_start + 1, "[Am]Grey morning [F]light".to_string());
        let row = verse_start + 1;
        // Cursor at the end of the line: two chords before it, next is C.
        let next = next_chord_at(&lines, row, 30).unwrap();
        assert_eq!(next.to_string(), "C");
        // Cursor before the second chord: one chord before it, next is F.
        let next = next_chord_at(&lines, row, 10).unwrap();
        assert_eq!(next.to_string(), "F");
        // In the chorus, the chorus progression starts from its first chord.
        let song = Song {
            doc: Document {
                lines: lines.clone(),
                trailing_newline: true,
            },
        };
        let chorus_start = song.sections()[1].start;
        let next = next_chord_at(&lines, chorus_start + 1, 0).unwrap();
        assert_eq!(next.to_string(), "C");
    }

    #[test]
    fn next_steps() {
        let mut song = sketch();
        assert_eq!(song.next_step(), "napiš první řádek");
        song.append_lyrics(Some(0), &["words".to_string()]);
        assert_eq!(
            song.next_step(),
            "vlož do textu akordy a poslechni si, jak sedí"
        );
        song.append_lyrics(Some(0), &["[Am]more".to_string()]);
        assert_eq!(song.next_step(), "najdi refrén");
        song.append_lyrics(Some(1), &["[C]chorus".to_string()]);
        assert_eq!(
            song.next_step(),
            "přehraj skicu celou a rozhodni, jestli je hotová"
        );
    }
}
