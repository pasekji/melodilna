//! ChordPro reading, writing and preview layout.
//!
//! A [`Document`] keeps every line exactly as written. Lines are parsed on
//! demand, and only lines the program changes are rewritten, so a file
//! edited by hand (or by another ChordPro program) survives a round trip
//! byte for byte.

use unicode_width::UnicodeWidthStr;

/// A ChordPro file as a list of raw lines.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Document {
    pub lines: Vec<String>,
    /// Did the file end with a newline?
    pub trailing_newline: bool,
}

impl Document {
    /// Splits text into lines. Carriage returns stay in the raw lines.
    pub fn parse(text: &str) -> Document {
        if text.is_empty() {
            return Document::default();
        }
        let trailing_newline = text.ends_with('\n');
        let body = if trailing_newline {
            &text[..text.len() - 1]
        } else {
            text
        };
        Document {
            lines: body.split('\n').map(String::from).collect(),
            trailing_newline,
        }
    }

    /// The exact text back.
    pub fn to_text(&self) -> String {
        let mut text = self.lines.join("\n");
        if self.trailing_newline {
            text.push('\n');
        }
        text
    }

    /// The parsed meaning of line `index`.
    pub fn line(&self, index: usize) -> Line {
        parse_line(self.lines.get(index).map_or("", |s| s.as_str()))
    }
}

/// What one line means.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    /// `{name: value}` or `{name}`. The name is lowercase with aliases expanded.
    Directive {
        name: String,
        value: Option<String>,
    },
    /// Lyrics with chords in brackets.
    Lyrics(Vec<Segment>),
    /// A `#` comment line (not shown).
    Comment(String),
    Empty,
}

/// A piece of a lyrics line: an optional chord and the text after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    pub chord: Option<String>,
    pub text: String,
}

/// Expands short directive names to their full form.
fn canonical_name(name: &str) -> String {
    let lower = name.trim().to_lowercase();
    let full = match lower.as_str() {
        "t" => "title",
        "st" => "subtitle",
        "c" => "comment",
        "ci" => "comment_italic",
        "cb" => "comment_box",
        "soc" => "start_of_chorus",
        "eoc" => "end_of_chorus",
        "sov" => "start_of_verse",
        "eov" => "end_of_verse",
        "sob" => "start_of_bridge",
        "eob" => "end_of_bridge",
        "sot" => "start_of_tab",
        "eot" => "end_of_tab",
        "sog" => "start_of_grid",
        "eog" => "end_of_grid",
        other => other,
    };
    full.to_string()
}

/// Parses one raw line.
pub fn parse_line(raw: &str) -> Line {
    let line = raw.trim_end_matches('\r');
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Line::Empty;
    }
    if trimmed.starts_with('{') && trimmed.ends_with('}') && trimmed.len() >= 2 {
        let inner = &trimmed[1..trimmed.len() - 1];
        let (name, value) = match inner.split_once(':') {
            Some((name, value)) => (name, Some(value.trim().to_string())),
            None => match inner.trim().split_once(char::is_whitespace) {
                Some((name, value)) => (name, Some(value.trim().to_string())),
                None => (inner, None),
            },
        };
        if !name.trim().is_empty() && !name.trim().contains(char::is_whitespace) {
            return Line::Directive {
                name: canonical_name(name),
                value: value.filter(|v| !v.is_empty()),
            };
        }
    }
    if let Some(comment) = trimmed.strip_prefix('#') {
        return Line::Comment(comment.trim().to_string());
    }
    Line::Lyrics(parse_lyrics(line))
}

/// Splits a lyrics line into chord + text segments.
pub fn parse_lyrics(line: &str) -> Vec<Segment> {
    let mut segments = Vec::new();
    let mut current = Segment {
        chord: None,
        text: String::new(),
    };
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        let Some(close_rel) = rest[open..].find(']') else {
            break;
        };
        let close = open + close_rel;
        current.text.push_str(&rest[..open]);
        if current.chord.is_some() || !current.text.is_empty() {
            segments.push(current);
        }
        current = Segment {
            chord: Some(rest[open + 1..close].to_string()),
            text: String::new(),
        };
        rest = &rest[close + 1..];
    }
    current.text.push_str(rest);
    if current.chord.is_some() || !current.text.is_empty() || segments.is_empty() {
        segments.push(current);
    }
    segments
}

/// Writes segments back as a lyrics line.
pub fn write_lyrics(segments: &[Segment]) -> String {
    let mut line = String::new();
    for segment in segments {
        if let Some(chord) = &segment.chord {
            line.push('[');
            line.push_str(chord);
            line.push(']');
        }
        line.push_str(&segment.text);
    }
    line
}

/// Writes a directive line.
pub fn write_directive(name: &str, value: Option<&str>) -> String {
    match value {
        Some(v) => format!("{{{name}: {v}}}"),
        None => format!("{{{name}}}"),
    }
}

/// Chord names in a lyrics line, in order.
pub fn chords_in_line(raw: &str) -> Vec<String> {
    match parse_line(raw) {
        Line::Lyrics(segments) => segments.into_iter().filter_map(|s| s.chord).collect(),
        _ => Vec::new(),
    }
}

/// A lyrics line laid out with chords above the words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChordedLine {
    /// The chord line; empty when the line has no chords.
    pub chords: String,
    pub lyrics: String,
    /// Display column and name of each chord, in order.
    pub positions: Vec<(usize, String)>,
}

/// Lays out segments so each chord sits above the syllable it precedes.
/// When chords would collide, the lyrics get spaces so nothing overlaps.
pub fn layout_line(segments: &[Segment]) -> ChordedLine {
    let mut chords = String::new();
    let mut lyrics = String::new();
    let mut positions = Vec::new();
    for segment in segments {
        if let Some(chord) = &segment.chord {
            let lyric_col = lyrics.width();
            let chord_end = chords.width();
            let min_col = if chord_end == 0 { 0 } else { chord_end + 1 };
            let col = lyric_col.max(min_col);
            lyrics.push_str(&" ".repeat(col - lyric_col));
            chords.push_str(&" ".repeat(col - chord_end));
            chords.push_str(chord);
            positions.push((col, chord.clone()));
        }
        lyrics.push_str(&segment.text);
    }
    ChordedLine {
        chords,
        lyrics: lyrics.trim_end().to_string(),
        positions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "{title: Grey Morning}\n{x_stav: skica}\n# a comment\n\n{start_of_verse: sloka 1}\n[Am]Grey morning [F]light\n  odd   spacing [C]here  \n{end_of_verse}\n{sov}\n[G]\n{eov}\n";

    #[test]
    fn round_trip_is_exact() {
        for text in [
            SAMPLE,
            "",
            "no newline at end",
            "\n\n\n",
            "crlf line\r\n[Am]x\r\n",
            "{weird:}\n{  title  :  spaced  }\n[unclosed bracket\n",
        ] {
            assert_eq!(Document::parse(text).to_text(), text);
        }
    }

    #[test]
    fn line_kinds() {
        let doc = Document::parse(SAMPLE);
        assert_eq!(
            doc.line(0),
            Line::Directive {
                name: "title".into(),
                value: Some("Grey Morning".into())
            }
        );
        assert_eq!(doc.line(2), Line::Comment("a comment".into()));
        assert_eq!(doc.line(3), Line::Empty);
        assert_eq!(
            doc.line(8),
            Line::Directive {
                name: "start_of_verse".into(),
                value: None
            }
        );
        assert_eq!(
            parse_line("{t:Hello}"),
            Line::Directive {
                name: "title".into(),
                value: Some("Hello".into())
            }
        );
        assert_eq!(
            parse_line("{title Hello there}"),
            Line::Directive {
                name: "title".into(),
                value: Some("Hello there".into())
            }
        );
        assert_eq!(
            parse_line("{weird:}"),
            Line::Directive {
                name: "weird".into(),
                value: None
            }
        );
    }

    #[test]
    fn lyrics_segments_round_trip() {
        for line in [
            "[Am]Grey morning [F]light",
            "no chords here",
            "[G]",
            "lead [C]in",
            "[unclosed",
            "two [A][B]chords",
        ] {
            let segments = parse_lyrics(line);
            assert_eq!(write_lyrics(&segments), line, "{line}");
        }
        let segments = parse_lyrics("[Am]Grey morning [F]light");
        assert_eq!(segments.len(), 2);
        assert_eq!(segments[1].chord.as_deref(), Some("F"));
        assert_eq!(segments[1].text, "light");
        assert_eq!(chords_in_line("[Am]a [F]b"), vec!["Am", "F"]);
    }

    #[test]
    fn layout_puts_chords_over_syllables() {
        let laid = layout_line(&parse_lyrics("[Am]Grey morning [F]light"));
        assert_eq!(laid.chords, "Am           F");
        assert_eq!(laid.lyrics, "Grey morning light");
        assert_eq!(laid.positions, vec![(0, "Am".into()), (13, "F".into())]);

        // Chords closer than their own width push the lyrics apart.
        let laid = layout_line(&parse_lyrics("[Am]a[Fmaj7]b[G]c"));
        assert_eq!(laid.chords, "Am Fmaj7 G");
        assert_eq!(laid.lyrics, "a  b     c");

        let plain = layout_line(&parse_lyrics("just words"));
        assert_eq!(plain.chords, "");
        assert_eq!(plain.lyrics, "just words");
    }

    #[test]
    fn layout_measures_wide_characters() {
        let laid = layout_line(&parse_lyrics("[C]žluť[G]ák"));
        assert_eq!(laid.positions[1].0, 4);
    }

    #[test]
    fn directive_writing() {
        assert_eq!(write_directive("x_stav", Some("skica")), "{x_stav: skica}");
        assert_eq!(write_directive("end_of_verse", None), "{end_of_verse}");
    }
}
