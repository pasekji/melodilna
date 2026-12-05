//! Drawing chord shapes as six-line tablature (top line is the high e string).

use super::shapes::{ChordShape, STRING_NAMES};

/// Dashes before the first column and after the last one.
const EDGE: usize = 4;
/// Dashes between two columns.
const GAP: usize = 5;
/// The line character.
const LINE: char = '─';

/// Renders labelled shapes side by side:
///
/// ```text
///       G     C
/// e|────3─────0────
/// B|────0─────1────
/// ```
///
/// Returns seven lines: the labels and then strings e B G D A E.
pub fn render_tab(columns: &[(String, ChordShape)]) -> Vec<String> {
    let widths: Vec<usize> = columns
        .iter()
        .map(|(label, shape)| {
            let fret_width = shape
                .frets
                .iter()
                .map(|f| f.map_or(1, |n| n.to_string().len()))
                .max()
                .unwrap_or(1);
            fret_width.max(label.chars().count()).max(1)
        })
        .collect();

    let mut lines = Vec::with_capacity(7);
    let mut label_line = " ".repeat(2 + EDGE);
    for (i, (label, _)) in columns.iter().enumerate() {
        if i > 0 {
            label_line.push_str(&" ".repeat(GAP));
        }
        label_line.push_str(label);
        label_line.push_str(&" ".repeat(widths[i] - label.chars().count()));
    }
    lines.push(label_line.trim_end().to_string());

    for string in (0..6).rev() {
        let mut line = format!("{}|", STRING_NAMES[string]);
        line.extend(std::iter::repeat_n(LINE, EDGE));
        for (i, (_, shape)) in columns.iter().enumerate() {
            if i > 0 {
                line.extend(std::iter::repeat_n(LINE, GAP));
            }
            let fret = shape.frets[string].map_or("x".to_string(), |f| f.to_string());
            let pad = widths[i] - fret.chars().count();
            line.push_str(&fret);
            line.extend(std::iter::repeat_n(LINE, pad));
        }
        line.extend(std::iter::repeat_n(LINE, EDGE));
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::chord::Chord;
    use crate::music::shapes::shape_for;

    fn column(name: &str) -> (String, ChordShape) {
        let chord = Chord::parse(name).unwrap();
        (name.to_string(), shape_for(&chord).unwrap())
    }

    #[test]
    fn matches_the_brief_example() {
        let lines = render_tab(&[column("G"), column("C")]);
        let expected = [
            "      G     C",
            "e|────3─────0────",
            "B|────0─────1────",
            "G|────0─────0────",
            "D|────0─────2────",
            "A|────2─────3────",
            "E|────3─────x────",
        ];
        assert_eq!(lines, expected);
    }

    #[test]
    fn wide_labels_and_high_frets_stay_aligned() {
        let lines = render_tab(&[column("Am"), column("C#m")]);
        let width = lines[1].chars().count();
        for line in &lines[1..] {
            assert_eq!(line.chars().count(), width);
        }
        assert_eq!(lines[0], "      Am     C#m");
        assert_eq!(lines[1], "e|────0──────4──────");
    }
}
