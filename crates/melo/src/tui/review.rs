//! Weekly review of captured ideas: assign each one to a song, or throw it away.

use super::app::{App, ScreenA};
use super::overlays::{PickerPurpose, PickerState};
use melodilna_core::ideas;
use melodilna_core::text::plural;
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

impl App {
    /// Assigns open idea `idea` to the song at `song` in the cover order.
    pub fn assign_idea(&mut self, idea: usize, song: usize) {
        let (Some(item), Some((_, entry))) = (self.ideas.get(idea), self.songs.get(song)) else {
            return;
        };
        match ideas::assign(item, &entry.slug, &entry.notes_path()) {
            Ok(()) => {
                self.session.activity(tr!("průchod nápadů", "idea review"));
                let title = entry.title();
                self.reload();
                self.note(&trf!(
                    "nápad je v poznámkách písně {title}",
                    "the idea is in the notes of {title}"
                ));
            }
            Err(e) => self.error(&trf!(
                "Nápad se nepřiřadil: {e}",
                "The idea wasn't assigned: {e}"
            )),
        }
        if self.ideas.is_empty() {
            self.screen_a = ScreenA::Cover;
        }
    }

    fn discard_idea(&mut self) {
        let Some(item) = self.ideas.get(self.review_selected) else {
            return;
        };
        match ideas::discard(item) {
            Ok(()) => {
                self.session.activity(tr!("průchod nápadů", "idea review"));
                self.reload();
                self.note(tr!("zahozeno", "discarded"));
            }
            Err(e) => self.error(&trf!(
                "Nápad se nezahodil: {e}",
                "The idea wasn't discarded: {e}"
            )),
        }
        if self.ideas.is_empty() {
            self.screen_a = ScreenA::Cover;
        }
    }

    pub fn review_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Backspace => self.screen_a = ScreenA::Cover,
            KeyCode::Down | KeyCode::Char('j') => {
                self.review_selected =
                    (self.review_selected + 1).min(self.ideas.len().saturating_sub(1));
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.review_selected = self.review_selected.saturating_sub(1);
            }
            KeyCode::Enter | KeyCode::Char('p') => {
                if self.songs.is_empty() {
                    self.error(tr!(
                        "Není k čemu přiřadit, nejdřív založ píseň.",
                        "Nothing to assign to, create a song first."
                    ));
                    return;
                }
                let items = self
                    .songs
                    .iter()
                    .map(|(n, e)| {
                        (
                            format!("{n:02} {}", e.title()),
                            format!("[{}]", e.song.status().word()),
                        )
                    })
                    .collect();
                self.open_picker(PickerState {
                    title: tr!("přiřadit k písni", "assign to a song").into(),
                    items,
                    selected: 0,
                    purpose: PickerPurpose::AssignIdea(self.review_selected),
                    hint: tr!("enter přiřadit  esc zpět", "enter assign  esc back").into(),
                });
            }
            KeyCode::Char('x') | KeyCode::Char('d') => self.discard_idea(),
            _ => {}
        }
    }

    pub fn review_hints(&self) -> Vec<(&'static str, &'static str)> {
        vec![
            ("enter", tr!("přiřadit k písni", "assign to a song")),
            ("x", tr!("zahodit", "discard")),
            ("esc", tr!("obal", "cover")),
        ]
    }

    pub fn draw_review(&self, frame: &mut Frame, area: Rect) {
        let p = &self.palette;
        let count = self.ideas.len();
        let mut lines = vec![
            Line::from(vec![
                Span::styled(tr!("  průchod poznámek · ", "  note review · "), p.muted()),
                Span::styled(
                    format!(
                        "{count} {}",
                        tr!(
                            plural(count, "poznámka", "poznámky", "poznámek"),
                            melodilna_core::lang::plural_en(count, "note", "notes")
                        )
                    ),
                    p.base(),
                ),
            ]),
            Line::styled(
                tr!(
                    "  každou přiřaď k písni, nebo zahoď",
                    "  assign each to a song, or discard it"
                ),
                p.muted(),
            ),
            Line::raw(""),
        ];
        let visible = area.height.saturating_sub(3) as usize;
        let first = self
            .review_selected
            .saturating_sub(visible.saturating_sub(1));
        for (i, idea) in self.ideas.iter().enumerate().skip(first).take(visible) {
            let row = format!(
                "  {:<16}  {:<6} {}",
                idea.stamp,
                idea.kind.word(),
                idea.text
            );
            if i == self.review_selected {
                let width = area.width as usize;
                lines.push(Line::styled(format!("{row:<width$}"), p.inverted()));
            } else {
                lines.push(Line::from(vec![
                    Span::styled(format!("  {:<16}  ", idea.stamp), p.muted()),
                    Span::styled(format!("{:<6} ", idea.kind.word()), p.muted()),
                    Span::styled(idea.text.clone(), p.base()),
                ]));
            }
        }
        frame.render_widget(Paragraph::new(lines).style(p.base()), area);
    }
}
