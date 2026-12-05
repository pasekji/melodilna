//! Shared drawing helpers: the cassette frame, the tape bar and key hints.

use super::theme::Palette;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};

/// Glyphs used on the tape bar and the cover. All are one column wide in
/// Western terminals (checked by a test).
pub const REELS_LEFT: &str = "◎";
pub const TAPE: char = '═';
pub const REC_OFF: &str = "○";
pub const REWIND: &str = "◄◄";
pub const PLAY: &str = "▶";
pub const STOP: &str = "■";
pub const DASH: &str = "─";

/// Areas of the cassette frame.
pub struct FrameAreas {
    pub content: Rect,
    pub tape: Rect,
    pub hints: Rect,
}

/// Draws the outer frame with titles and the separator above the tape bar.
pub fn draw_frame(frame: &mut Frame, palette: &Palette, right_title: &str) -> FrameAreas {
    let area = frame.area();
    frame.render_widget(Block::new().style(palette.base()), area);
    let [main, hints] = Layout::vertical([Constraint::Min(4), Constraint::Length(1)]).areas(area);
    let block = Block::bordered()
        .style(palette.base())
        .border_style(palette.base())
        .title_top(Line::from(Span::styled(" MELODÍLNA ", palette.strong())))
        .title_top(
            Line::from(Span::styled(format!(" {right_title} "), palette.base())).right_aligned(),
        );
    let inner = block.inner(main);
    frame.render_widget(block, main);
    let [content, separator, tape] = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(inner);
    // The separator joins the side borders: ├────┤
    let width = main.width.saturating_sub(2) as usize;
    let line = format!("├{}┤", "─".repeat(width));
    frame.render_widget(
        Paragraph::new(line).style(palette.base()),
        Rect::new(main.x, separator.y, main.width, 1),
    );
    FrameAreas {
        content,
        tape,
        hints,
    }
}

/// What the tape bar shows.
pub struct TapeState<'a> {
    pub playing: bool,
    pub counter: u32,
    /// What plays, e.g. "smyčka" or "píseň".
    pub what: &'a str,
    /// Is the voice pedal stepped on?
    pub pedal: bool,
}

/// The tape bar: REC (hollow in phase 1), the counter and the transport buttons.
pub fn draw_tape(frame: &mut Frame, area: Rect, palette: &Palette, state: &TapeState) {
    let mut spans = vec![
        Span::styled(format!("  {REC_OFF} REC   "), palette.muted()),
        Span::styled(tr!("páska stojí", "tape stopped"), palette.base()),
        Span::styled(
            trf!(
                "   počítadlo {:03}   ",
                "   counter {:03}   ",
                state.counter % 1000
            ),
            palette.base(),
        ),
        Span::styled(REWIND.to_string(), palette.base()),
        Span::raw("  "),
    ];
    if state.playing {
        spans.push(Span::styled(format!("{PLAY} PLAY"), palette.inverted()));
        spans.push(Span::raw("  "));
        spans.push(Span::styled(STOP.to_string(), palette.base()));
        spans.push(Span::styled(format!("   {}", state.what), palette.muted()));
    } else {
        spans.push(Span::styled(PLAY.to_string(), palette.base()));
        spans.push(Span::raw("  "));
        spans.push(Span::styled(format!("{STOP} STOP"), palette.base()));
    }
    if state.pedal {
        spans.push(Span::raw("   "));
        spans.push(Span::styled(" FX ", palette.inverted()));
    }
    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(palette.base()),
        area,
    );
}

/// Key hints under the frame: "tab strana B    n nová píseň". Hints that
/// don't fit are left out (the last one, help, always stays); the help lists them all.
pub fn hint_line<'a>(hints: &[(&'a str, &'a str)], palette: &Palette, width: u16) -> Line<'a> {
    let measure = |list: &[(&str, &str)]| -> usize {
        list.iter()
            .map(|(k, l)| k.chars().count() + 1 + l.chars().count())
            .sum::<usize>()
            + 4 * list.len().saturating_sub(1)
            + 2
    };
    let mut shown: Vec<(&'a str, &'a str)> = hints.to_vec();
    while shown.len() > 2 && measure(&shown) > width as usize {
        shown.remove(shown.len() - 2);
    }
    let hints = shown;
    let mut spans = vec![Span::raw("  ")];
    for (i, (key, label)) in hints.iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw("    "));
        }
        spans.push(Span::styled(*key, palette.base()));
        spans.push(Span::styled(format!(" {label}"), palette.muted()));
    }
    Line::from(spans)
}

/// A big word with a small muted label under it.
pub fn word_with_label<'a>(word: &str, label: &str, palette: &Palette) -> Vec<Line<'a>> {
    vec![
        Line::from(Span::styled(word.to_string(), palette.strong())),
        Line::from(Span::styled(label.to_string(), palette.muted())),
    ]
}

/// The cassette reels: ◎ ══════ ◎
pub fn reels(width: u16) -> String {
    let tape = (width as usize).saturating_sub(12).clamp(4, 40);
    format!(
        "      {REELS_LEFT} {} {REELS_LEFT}",
        TAPE.to_string().repeat(tape)
    )
}

/// A centered rectangle of at most `width` x `height`.
pub fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let w = width.min(area.width);
    let h = height.min(area.height);
    Rect::new(
        area.x + (area.width - w) / 2,
        area.y + (area.height - h) / 2,
        w,
        h,
    )
}

/// Clears an area and draws a bordered box with a title; returns the inside.
pub fn popup(frame: &mut Frame, area: Rect, title: &str, palette: &Palette) -> Rect {
    frame.render_widget(Clear, area);
    let block = Block::bordered()
        .style(palette.base())
        .title_top(Line::from(Span::styled(
            format!(" {title} "),
            palette.strong(),
        )));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use unicode_width::UnicodeWidthStr;

    #[test]
    fn interface_glyphs_are_one_column_wide() {
        for glyph in [
            REELS_LEFT, REC_OFF, PLAY, STOP, DASH, "═", "├", "┤", "·", "→", "–",
        ] {
            assert_eq!(glyph.width(), 1, "{glyph}");
        }
        assert_eq!(REWIND.width(), 2);
        for word in [
            "MELODÍLNA",
            "rozestavěno",
            "odloženo",
            "refrén",
            "páska stojí",
        ] {
            assert_eq!(word.width(), word.chars().count(), "{word}");
        }
    }
}
