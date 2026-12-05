//! Colors: black background, cream text, muted cream, red only for errors
//! (and, from phase 2 on, a running recording).

use ratatui::style::{Color, Modifier, Style};

/// The four colors of the cassette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub background: Color,
    pub text: Color,
    pub muted: Color,
    pub signal: Color,
}

impl Palette {
    /// Target colors for terminals with full color.
    pub const TRUE_COLOR: Palette = Palette {
        background: Color::Rgb(0x0D, 0x0C, 0x0A),
        text: Color::Rgb(0xE8, 0xDF, 0xC8),
        muted: Color::Rgb(0xA3, 0x9C, 0x8A),
        signal: Color::Rgb(0xD0, 0x34, 0x2C),
    };

    /// Nearest colors of the basic 16-color palette.
    pub const BASIC: Palette = Palette {
        background: Color::Black,
        text: Color::White,
        muted: Color::DarkGray,
        signal: Color::Red,
    };

    /// No colors at all (`NO_COLOR`): the terminal's own colors, selection
    /// shown by reversing them.
    pub const MONO: Palette = Palette {
        background: Color::Reset,
        text: Color::Reset,
        muted: Color::Reset,
        signal: Color::Reset,
    };

    /// Picks the palette: none when `NO_COLOR` is set (see no-color.org),
    /// otherwise from `COLORTERM` (set to `truecolor` or `24bit` by terminals
    /// with full color).
    pub fn detect() -> Palette {
        let no_color = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
        if no_color {
            return Palette::MONO;
        }
        let full = std::env::var("COLORTERM")
            .map(|v| matches!(v.to_lowercase().as_str(), "truecolor" | "24bit"))
            .unwrap_or(false);
        if full {
            Palette::TRUE_COLOR
        } else {
            Palette::BASIC
        }
    }

    /// Normal text on the black background.
    pub fn base(&self) -> Style {
        Style::new().fg(self.text).bg(self.background)
    }

    /// The "big" word: bold cream.
    pub fn strong(&self) -> Style {
        self.base().add_modifier(Modifier::BOLD)
    }

    /// Small labels, song numbers, key hints.
    pub fn muted(&self) -> Style {
        Style::new().fg(self.muted).bg(self.background)
    }

    /// Selected row and active chord: cream background, black text.
    pub fn inverted(&self) -> Style {
        if self.is_mono() {
            return Style::new().add_modifier(Modifier::REVERSED);
        }
        Style::new().fg(self.background).bg(self.text)
    }

    /// Errors.
    pub fn signal(&self) -> Style {
        if self.is_mono() {
            return Style::new().add_modifier(Modifier::BOLD);
        }
        Style::new().fg(self.signal).bg(self.background)
    }

    /// Is this the palette without colors?
    pub fn is_mono(&self) -> bool {
        *self == Palette::MONO
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mono_palette_keeps_selection_and_errors_visible() {
        let mono = Palette::MONO;
        assert!(mono.inverted().add_modifier.contains(Modifier::REVERSED));
        assert!(mono.signal().add_modifier.contains(Modifier::BOLD));
        assert_eq!(mono.base().fg, Some(Color::Reset));
        // The colored palettes swap the colors instead.
        let full = Palette::TRUE_COLOR;
        assert_eq!(full.inverted().bg, Some(full.text));
        assert!(!full.is_mono());
    }
}
