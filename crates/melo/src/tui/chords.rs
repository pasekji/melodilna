//! Side B: chords as tablature. The whole dictionary, or the chords that fit
//! the song selected on the cover, with the capo worked out.

use super::app::{App, ScreenB};
use melodilna_core::music::chord::Chord;
use melodilna_core::music::shapes::{dictionary, difficulty_of, shape_for, sort_by_ease};
use melodilna_core::music::tab::render_tab;
use melodilna_core::music::transpose::{MAX_CAPO, shapes_with_capo};
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

/// Which chords the screen lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChordList {
    /// Every chord of the dictionary, easiest first.
    Dictionary,
    /// Chords that fit the song selected on the cover.
    Song,
}

/// State of the chord screen.
#[derive(Debug, Clone)]
pub struct ChordsView {
    pub list: ChordList,
    pub selected: usize,
    /// Capo fret, 0 = no capo.
    pub capo: u8,
}

impl Default for ChordsView {
    fn default() -> Self {
        ChordsView {
            list: ChordList::Dictionary,
            selected: 0,
            capo: 0,
        }
    }
}

impl App {
    /// The chords listed now, with a title.
    pub fn listed_chords(&self) -> (Vec<Chord>, String) {
        match self.chords.list {
            ChordList::Dictionary => (
                dictionary().into_iter().map(|(c, _)| c).collect(),
                tr!(
                    "slovník akordů · od nejlehčích",
                    "chord dictionary · easiest first"
                )
                .into(),
            ),
            ChordList::Song => {
                let Some((number, entry)) = self.songs.get(self.cover_selected) else {
                    return (
                        Vec::new(),
                        tr!("obal je prázdný", "the cover is empty").into(),
                    );
                };
                let Some(key) = entry.song.key() else {
                    return (
                        Vec::new(),
                        trf!("{} nemá tóninu", "{} has no key", entry.title()),
                    );
                };
                let mut chords = key.fitting_chords();
                sort_by_ease(&mut chords);
                (
                    chords,
                    trf!(
                        "akordy k písni {number:02} {} · {}",
                        "chords for song {number:02} {} · {}",
                        entry.title(),
                        key.display_name()
                    ),
                )
            }
        }
    }

    pub fn chords_key(&mut self, key: KeyEvent) {
        let (chords, _) = self.listed_chords();
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                self.chords.selected =
                    (self.chords.selected + 1).min(chords.len().saturating_sub(1));
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.chords.selected = self.chords.selected.saturating_sub(1);
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                if let Some(chord) = chords.get(self.chords.selected) {
                    let chord = chord.clone();
                    if self.player.has_sound() {
                        self.session.activity(tr!("akordy", "chords"));
                    }
                    self.play_chord(&chord);
                }
            }
            KeyCode::Char('p') => {
                self.chords.list = match self.chords.list {
                    ChordList::Dictionary => ChordList::Song,
                    ChordList::Song => ChordList::Dictionary,
                };
                self.chords.selected = 0;
            }
            KeyCode::Char('+') | KeyCode::Char('=') => {
                self.chords.capo = (self.chords.capo + 1).min(MAX_CAPO);
            }
            KeyCode::Char('-') => self.chords.capo = self.chords.capo.saturating_sub(1),
            _ => {}
        }
    }

    pub fn chords_hints(&self) -> Vec<(&'static str, &'static str)> {
        let list = match self.chords.list {
            ChordList::Dictionary => ("p", tr!("k písni", "for a song")),
            ChordList::Song => ("p", tr!("slovník", "dictionary")),
        };
        vec![
            ("1", tr!("smyčka", "loop")),
            ("space", tr!("zahrát", "play")),
            list,
            ("+ -", tr!("kapodastr", "capo")),
        ]
    }

    /// The "smyčka · akordy" line on top of side B.
    pub fn side_b_tabs(&self) -> Line<'static> {
        let p = &self.palette;
        let style = |screen| {
            if self.screen_b == screen {
                p.strong()
            } else {
                p.muted()
            }
        };
        Line::from(vec![
            Span::styled(tr!("  1 smyčka", "  1 loop"), style(ScreenB::Loop)),
            Span::styled("   ", p.muted()),
            Span::styled(tr!("2 akordy", "2 chords"), style(ScreenB::Chords)),
            Span::styled("   ", p.muted()),
            Span::styled(tr!("3 ozvěna", "3 echo"), style(ScreenB::Echo)),
            Span::styled("   ", p.muted()),
            Span::styled(tr!("4 pedál", "4 pedal"), style(ScreenB::Pedal)),
        ])
    }

    pub fn draw_chords(&self, frame: &mut Frame, area: Rect) {
        let p = &self.palette;
        let [tabs, title, _, body] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .areas(area);
        frame.render_widget(Paragraph::new(self.side_b_tabs()).style(p.base()), tabs);
        let (chords, heading) = self.listed_chords();
        frame.render_widget(
            Paragraph::new(Line::styled(format!("  {heading}"), p.base())).style(p.base()),
            title,
        );
        let [list, detail] =
            Layout::horizontal([Constraint::Length(24), Constraint::Min(20)]).areas(body);

        let visible = list.height as usize;
        let first = self
            .chords
            .selected
            .saturating_sub(visible.saturating_sub(1));
        let lines: Vec<Line> = chords
            .iter()
            .enumerate()
            .skip(first)
            .take(visible)
            .map(|(i, chord)| {
                let style = if i == self.chords.selected {
                    p.inverted()
                } else {
                    p.base()
                };
                Line::from(vec![
                    Span::styled(format!("  {:<7}", chord.to_string()), style),
                    Span::styled(format!(" {}", difficulty_of(chord).word()), p.muted()),
                ])
            })
            .collect();
        frame.render_widget(Paragraph::new(lines).style(p.base()), list);

        let Some(chord) = chords.get(self.chords.selected) else {
            return;
        };
        let capo = self.chords.capo;
        let shape_chord = if capo > 0 {
            shapes_with_capo(std::slice::from_ref(chord), capo)[0].clone()
        } else {
            chord.clone()
        };
        let mut lines = Vec::new();
        match shape_for(&shape_chord) {
            Some(shape) => {
                lines.extend(
                    render_tab(&[(shape_chord.to_string(), shape)])
                        .into_iter()
                        .map(|l| Line::styled(l, p.base())),
                );
                lines.push(Line::raw(""));
                lines.push(Line::from(vec![
                    Span::styled(shape.difficulty.word().to_string(), p.strong()),
                    Span::styled(
                        if shape.barre {
                            tr!("  · barré", "  · barre")
                        } else {
                            ""
                        },
                        p.muted(),
                    ),
                ]));
                lines.push(Line::styled(tr!("hmat", "shape"), p.muted()));
            }
            None => lines.push(Line::styled(
                tr!("bez hmatu ve slovníku", "no shape in the dictionary"),
                p.muted(),
            )),
        }
        lines.push(Line::raw(""));
        if capo > 0 {
            lines.push(Line::styled(
                trf!("kapodastr na {capo}. pražci", "capo on fret {capo}"),
                p.base(),
            ));
            lines.push(Line::styled(
                trf!(
                    "hraješ {shape_chord}, zní to jako {chord}",
                    "you play {shape_chord}, it sounds like {chord}"
                ),
                p.muted(),
            ));
            lines.push(Line::styled(
                tr!(
                    "pražce v tabulatuře se počítají od kapodastru",
                    "frets in the tab count from the capo"
                ),
                p.muted(),
            ));
        } else {
            lines.push(Line::styled(tr!("bez kapodastru", "no capo"), p.muted()));
        }
        frame.render_widget(Paragraph::new(lines).style(p.base()), detail);
    }
}
