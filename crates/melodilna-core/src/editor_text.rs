//! What the song editor shows, and how edits go back into the file.
//!
//! The editor shows only lyrics with chords in brackets and one header line
//! per section (`── sloka 1 ──`). Everything else in the ChordPro file
//! (title, tempo, `{x_...}` directives, `{start_of_...}` and `{end_of_...}`,
//! comments) stays hidden and comes back unchanged when the text is merged.
//!
//! How hidden lines find their place again: the file is split into parts
//! (the head before the first section, each section, loose lines after a
//! section). Within a part, a hidden line remembers how many visible lines
//! came before it and is put back before the same visible line; the end of
//! a section always stays after all of its lines.

use crate::chordpro::{Document, Line, parse_line};
use crate::song::Song;
use std::fmt;

/// Start of a section header line in the editor.
pub const HEADER_LEFT: &str = "── ";
/// End of a section header line in the editor.
pub const HEADER_RIGHT: &str = " ──";
/// Header of lyrics that are outside any section.
pub fn loose_label() -> &'static str {
    crate::tr!("bez sekce", "no section")
}

/// The header line for a section label.
pub fn header_line(label: &str) -> String {
    format!("{HEADER_LEFT}{label}{HEADER_RIGHT}")
}

/// The label of a header line, or `None` for any other line.
pub fn parse_header(line: &str) -> Option<&str> {
    let inner = line
        .trim()
        .strip_prefix(HEADER_LEFT)?
        .strip_suffix(HEADER_RIGHT)?;
    Some(inner.trim())
}

/// How a line of the file appears in the editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    /// Shown and editable.
    Visible,
    /// Hidden; put back before the same visible line.
    Hidden,
    /// Hidden; always after all visible lines (the end of a section).
    Closing,
}

/// A piece of the file shown under one header.
#[derive(Debug, Clone)]
struct Part {
    /// Header label; `None` for the head of the file.
    label: Option<String>,
    /// Line of the `{start_of_...}` directive, for sections.
    start: Option<usize>,
    /// The part's lines (file line numbers) and their roles.
    lines: Vec<(usize, Role)>,
}

impl Part {
    fn visible_count(&self) -> usize {
        self.lines
            .iter()
            .filter(|(_, r)| *r == Role::Visible)
            .count()
    }
}

/// The editor text could not be merged back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditorError {
    /// Section header lines were changed, added or removed.
    Headers,
}

impl fmt::Display for EditorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EditorError::Headers => write!(
                f,
                "{}",
                crate::tr!(
                    "Řádky sekcí (── … ──) se v psaní nemění. Vrať je, jak byly; sekce přidáš a přesuneš v náhledu.",
                    "Section lines (── … ──) can't be changed while writing. Put them back as they were; add and move sections in the preview."
                )
            ),
        }
    }
}

/// The merged file and where each editor row ended up in it.
#[derive(Debug, Clone, PartialEq)]
pub struct Merged {
    pub doc: Document,
    /// For each editor row, the line of the merged file it belongs to.
    pub row_to_line: Vec<usize>,
}

/// The editor's view of a song.
#[derive(Debug, Clone)]
pub struct EditorText {
    /// The lines the editor shows.
    pub lines: Vec<String>,
    doc: Document,
    parts: Vec<Part>,
    /// Editor row of each part's header (or first line).
    part_rows: Vec<usize>,
}

fn is_lyrics(line: &str) -> bool {
    matches!(parse_line(line), Line::Lyrics(_))
}

fn is_visible_kind(line: &str) -> bool {
    matches!(parse_line(line), Line::Lyrics(_) | Line::Empty)
}

/// Roles for a part that is not a section: visible only when it has lyrics.
fn free_roles(doc: &Document, range: std::ops::Range<usize>) -> Vec<(usize, Role)> {
    let has_lyrics = range.clone().any(|i| is_lyrics(&doc.lines[i]));
    range
        .map(|i| {
            let role = if has_lyrics && is_visible_kind(&doc.lines[i]) {
                Role::Visible
            } else {
                Role::Hidden
            };
            (i, role)
        })
        .collect()
}

impl EditorText {
    /// Builds the editor view of a song.
    pub fn from_song(song: &Song) -> EditorText {
        let doc = song.doc.clone();
        let count = doc.lines.len();
        let sections: Vec<_> = song.sections().into_iter().filter(|s| s.explicit).collect();
        let mut parts = Vec::new();
        let head_end = sections.first().map_or(count, |s| s.start);
        parts.push(Part {
            label: None,
            start: None,
            lines: free_roles(&doc, 0..head_end),
        });
        for (i, section) in sections.iter().enumerate() {
            let next_start = sections.get(i + 1).map_or(count, |s| s.start);
            let mut lines: Vec<(usize, Role)> = (section.start + 1..=section.end)
                .filter(|&l| l < count)
                .map(|l| {
                    let role = match parse_line(&doc.lines[l]) {
                        Line::Directive { name, .. } if name.starts_with("end_of_") => {
                            Role::Closing
                        }
                        Line::Lyrics(_) | Line::Empty => Role::Visible,
                        _ => Role::Hidden,
                    };
                    (l, role)
                })
                .collect();
            let tail = (section.end + 1).min(next_start)..next_start;
            let tail_has_lyrics = tail.clone().any(|l| is_lyrics(&doc.lines[l]));
            if !tail_has_lyrics {
                // Blank lines between sections stay hidden after the section.
                lines.extend(tail.clone().map(|l| (l, Role::Closing)));
            }
            parts.push(Part {
                label: Some(section.name()),
                start: Some(section.start),
                lines,
            });
            if tail_has_lyrics {
                parts.push(Part {
                    label: Some(loose_label().to_string()),
                    start: None,
                    lines: free_roles(&doc, tail),
                });
            }
        }

        let mut lines = Vec::new();
        let mut part_rows = Vec::new();
        for part in &parts {
            part_rows.push(lines.len());
            if let Some(label) = &part.label {
                lines.push(header_line(label));
            }
            for (l, role) in &part.lines {
                if *role == Role::Visible {
                    lines.push(doc.lines[*l].clone());
                }
            }
            // An empty section gets one line to write on.
            if part.start.is_some() && part.visible_count() == 0 {
                lines.push(String::new());
            }
        }
        EditorText {
            lines,
            doc,
            parts,
            part_rows,
        }
    }

    /// Editor row of the first line inside section `index` (0-based, explicit
    /// sections only), or the first row of the text.
    pub fn section_row(&self, index: usize) -> usize {
        let mut seen = 0;
        for (part, row) in self.parts.iter().zip(&self.part_rows) {
            if part.start.is_some() {
                if seen == index {
                    return row + 1;
                }
                seen += 1;
            }
        }
        0
    }

    /// Merges edited editor lines back into the full file.
    pub fn merge(&self, edited: &[String]) -> Result<Merged, EditorError> {
        // Split the edited text at header lines.
        let mut chunks: Vec<(Option<String>, Vec<usize>)> = vec![(None, Vec::new())];
        for (row, line) in edited.iter().enumerate() {
            match parse_header(line) {
                Some(label) => chunks.push((Some(label.to_string()), Vec::new())),
                None => chunks.last_mut().expect("never empty").1.push(row),
            }
        }
        let expected: Vec<Option<String>> = self.parts.iter().map(|p| p.label.clone()).collect();
        let found: Vec<Option<String>> = chunks.iter().map(|(l, _)| l.clone()).collect();
        if expected != found {
            return Err(EditorError::Headers);
        }

        let mut out: Vec<String> = Vec::with_capacity(self.doc.lines.len() + edited.len());
        let mut row_to_line = vec![0; edited.len()];
        let mut header_rows = edited
            .iter()
            .enumerate()
            .filter(|(_, l)| parse_header(l).is_some())
            .map(|(r, _)| r);
        for (part, (_, rows)) in self.parts.iter().zip(&chunks) {
            if part.label.is_some() {
                let header_row = header_rows.next().expect("headers were checked");
                row_to_line[header_row] = out.len();
            }
            if let Some(start) = part.start {
                out.push(self.doc.lines[start].clone());
            }
            let mut new_rows: Vec<usize> = rows.clone();
            // The writing line of an empty section, left empty: no change.
            if part.visible_count() == 0 && new_rows.iter().all(|&r| edited[r].trim().is_empty()) {
                for &r in &new_rows {
                    row_to_line[r] = out.len().saturating_sub(1);
                }
                new_rows.clear();
            }
            let mut seen_visible = 0;
            let mut anchored: Vec<(usize, usize)> = Vec::new();
            let mut closing: Vec<usize> = Vec::new();
            for (l, role) in &part.lines {
                match role {
                    Role::Visible => seen_visible += 1,
                    Role::Hidden => anchored.push((seen_visible, *l)),
                    Role::Closing => closing.push(*l),
                }
            }
            for position in 0..=new_rows.len() {
                let last = position == new_rows.len();
                for (anchor, l) in &anchored {
                    if *anchor == position || (last && *anchor > position) {
                        out.push(self.doc.lines[*l].clone());
                    }
                }
                if let Some(&row) = new_rows.get(position) {
                    row_to_line[row] = out.len();
                    out.push(edited[row].clone());
                }
            }
            for l in closing {
                out.push(self.doc.lines[l].clone());
            }
        }
        let trailing_newline =
            self.doc.trailing_newline || (self.doc.lines.is_empty() && !out.is_empty());
        Ok(Merged {
            doc: Document {
                lines: out,
                trailing_newline,
            },
            row_to_line,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progressions::builtin;

    fn sketch() -> Song {
        Song::new_sketch(
            "grey morning",
            &builtin()[0],
            92,
            4,
            "2026-10-11".parse().unwrap(),
        )
    }

    const HAND_WRITTEN: &str = "{title: static}\n# my notes\n{tempo: 80}\n\n{start_of_verse: sloka 1}\n{x_postup: C G Am F}\n{x_nalada: otevřená}\n[C]Static on the [G]line\n\n[Am]second [F]stanza\n{end_of_verse}\n\n{comment: z dílny}\nloose line one\n\n{soc}\n[C]chorus\n{eoc}\n";

    #[test]
    fn editor_shows_only_lyrics_and_section_headers() {
        let text = EditorText::from_song(&Song::parse(HAND_WRITTEN));
        assert_eq!(
            text.lines,
            vec![
                "── sloka 1 ──",
                "[C]Static on the [G]line",
                "",
                "[Am]second [F]stanza",
                "── bez sekce ──",
                "",
                "loose line one",
                "",
                "── refrén ──",
                "[C]chorus",
            ]
        );
        for line in &text.lines {
            assert!(!line.contains("{x_"), "{line}");
        }
        let empty = EditorText::from_song(&sketch());
        assert_eq!(empty.lines, vec!["── sloka 1 ──", "", "── refrén ──", ""]);
        assert_eq!(empty.section_row(1), 3);
    }

    #[test]
    fn unchanged_text_merges_back_byte_for_byte() {
        let samples = [
            HAND_WRITTEN.to_string(),
            sketch().to_text(),
            "{t: no sections}\n[Am]just [F]words\nmore words\n".to_string(),
            "".to_string(),
            "no newline at end".to_string(),
            "{start_of_verse}\nunclosed [G]section\n".to_string(),
            "lead line\n{sov: a}\nx\n{eov}\ntrailing\n".to_string(),
        ];
        for original in samples {
            let song = Song::parse(&original);
            let text = EditorText::from_song(&song);
            let merged = text.merge(&text.lines).unwrap();
            assert_eq!(merged.doc.to_text(), original, "{original:?}");
            assert_eq!(merged.row_to_line.len(), text.lines.len());
        }
    }

    #[test]
    fn edits_go_inside_sections_and_hidden_lines_stay() {
        let song = sketch();
        let text = EditorText::from_song(&song);
        let mut edited = text.lines.clone();
        edited[3] = "[C]Paper [G]boats".to_string();
        edited.insert(4, "on the [Am]sink".to_string());
        let merged = text.merge(&edited).unwrap();
        let out = merged.doc.to_text();
        assert!(
            out.contains(
                "{start_of_chorus: refrén}\n[C]Paper [G]boats\non the [Am]sink\n{end_of_chorus}\n"
            ),
            "{out}"
        );
        // Everything hidden came back unchanged.
        let before: Vec<&String> = song
            .doc
            .lines
            .iter()
            .filter(|l| l.starts_with('{'))
            .collect();
        let after: Vec<&String> = merged
            .doc
            .lines
            .iter()
            .filter(|l| l.starts_with('{'))
            .collect();
        assert_eq!(before, after);
        assert_eq!(
            merged.row_to_line[4],
            merged
                .doc
                .lines
                .iter()
                .position(|l| l == "on the [Am]sink")
                .unwrap()
        );

        // A section's own directives stay at its top when lines are added before them.
        let hand = Song::parse(HAND_WRITTEN);
        let text = EditorText::from_song(&hand);
        let mut edited = text.lines.clone();
        edited.insert(1, "a new first line".to_string());
        let out = text.merge(&edited).unwrap().doc.to_text();
        assert!(
            out.contains("{x_nalada: otevřená}\na new first line\n[C]Static"),
            "{out}"
        );
        // Deleting all lines of a section keeps the section.
        let mut edited = text.lines.clone();
        edited.drain(1..4);
        let out = text.merge(&edited).unwrap().doc.to_text();
        assert!(
            out.contains("{x_nalada: otevřená}\n{end_of_verse}"),
            "{out}"
        );
    }

    #[test]
    fn changed_headers_are_refused() {
        let text = EditorText::from_song(&sketch());
        let mut renamed = text.lines.clone();
        renamed[0] = "── verse ──".to_string();
        assert_eq!(text.merge(&renamed), Err(EditorError::Headers));
        let mut removed = text.lines.clone();
        removed.remove(2);
        assert_eq!(text.merge(&removed), Err(EditorError::Headers));
        assert!(EditorError::Headers.to_string().contains("náhledu"));
    }

    #[test]
    fn header_lines() {
        assert_eq!(parse_header("── sloka 1 ──"), Some("sloka 1"));
        assert_eq!(parse_header("  ── refrén ──  "), Some("refrén"));
        assert_eq!(parse_header("[Am]words ──"), None);
        assert_eq!(header_line("bridge"), "── bridge ──");
    }
}
