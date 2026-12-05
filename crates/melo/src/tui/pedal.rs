//! Side B, screen 6: the voice pedal. Chooses the effects; `f` steps on
//! the pedal from anywhere in the interface (except while writing).

use super::app::App;
use crate::pedal::{PedalRig, dry_voice_note, feedback_advice};
use melodilna_core::audio::effects::{Effect, MAX_AMOUNT, PedalSettings};
use melodilna_core::folder::LOCAL_FILE;
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

/// Rows of the pedal screen: the eight effects, then the level and the dry voice.
const LEVEL_ROW: usize = 8;
const DRY_ROW: usize = 9;
const ROWS: usize = 10;

/// The pedal screen.
pub struct PedalView {
    pub rig: PedalRig,
    pub selected: usize,
    /// Microphone level shown on the screen (decays between reads).
    pub level: f32,
}

impl PedalView {
    pub fn new(settings: PedalSettings) -> PedalView {
        PedalView {
            rig: PedalRig::new(settings),
            selected: Effect::ALL.len() - 1,
            level: 0.0,
        }
    }
}

/// An amount as a bar: ▮▮▮▮▯▯▯▯▯▯.
fn bar(amount: u8) -> String {
    let filled = usize::from(amount.min(MAX_AMOUNT));
    format!(
        "{}{}",
        "▮".repeat(filled),
        "▯".repeat(usize::from(MAX_AMOUNT) - filled)
    )
}

impl App {
    /// The tempo the echo follows: the open song's, otherwise the loop's.
    fn pedal_bpm(&self) -> u32 {
        self.song_view
            .as_ref()
            .map(|view| view.entry.song.tempo())
            .unwrap_or(self.practice.bpm)
    }

    /// Steps on the pedal or off it.
    pub fn stomp(&mut self) {
        if self.pedal.rig.is_on() {
            self.pedal.rig.switch_off(&mut self.player);
            self.note(tr!("pedál vypnutý", "pedal off"));
            return;
        }
        self.pedal.rig.settings.bpm = self.pedal_bpm();
        let audio = self.library.local_settings().unwrap_or_default().zvuk;
        match self.pedal.rig.switch_on(&mut self.player, &audio) {
            Ok(()) => {
                self.session.activity(tr!("pedál", "pedal"));
                self.note(&trf!(
                    "pedál zapnutý · {}",
                    "pedal on · {}",
                    self.pedal.rig.settings.describe()
                ));
            }
            Err(e) => self.error(&e),
        }
    }

    /// Called between key presses: the feedback guard and the meter.
    pub fn pedal_tick(&mut self) {
        if self.pedal.rig.check_feedback(&mut self.player) {
            self.error(feedback_advice());
        }
        if let Some(peak) = self.pedal.rig.input_peak() {
            self.pedal.level = peak.max(self.pedal.level * 0.7);
        } else {
            self.pedal.level = 0.0;
        }
    }

    /// Sends the settings to the engine and saves them to `mistni.toml`.
    fn pedal_changed(&mut self) {
        self.pedal.rig.settings.bpm = self.pedal_bpm();
        self.pedal.rig.update(&mut self.player);
        let local = self.pedal.rig.settings.to_local();
        if let Err(e) = melodilna_core::settings::save_pedal(&self.library.path(LOCAL_FILE), &local)
        {
            self.error(&trf!(
                "Nastavení pedálu se neuložilo: {e}",
                "The pedal settings weren't saved: {e}"
            ));
        }
    }

    pub fn pedal_key(&mut self, key: KeyEvent) {
        let selected = self.pedal.selected;
        let effect = Effect::ALL.get(selected).copied();
        let settings = &mut self.pedal.rig.settings;
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                self.pedal.selected = (selected + 1).min(ROWS - 1);
                return;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.pedal.selected = selected.saturating_sub(1);
                return;
            }
            KeyCode::Char(' ') => {
                if self.is_playing() {
                    self.stop();
                } else {
                    self.start_loop();
                }
                return;
            }
            KeyCode::Enter => match effect {
                Some(effect) => {
                    let slot = settings.slot_mut(effect);
                    slot.on = !slot.on;
                    let note = match (slot.on, settings.on) {
                        (true, true) => trf!("{} zapnutý", "{} on", effect.word()),
                        // The effect is ready, but nothing sounds until the pedal is on.
                        (true, false) => trf!(
                            "{} zapnutý · pedál stojí, šlápni f",
                            "{} on · the pedal is off, stomp f",
                            effect.word()
                        ),
                        (false, _) => trf!("{} vypnutý", "{} off", effect.word()),
                    };
                    self.note(&note);
                }
                None if selected == DRY_ROW => settings.dry = !settings.dry,
                None => return,
            },
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Left | KeyCode::Char('h') => {
                let Some(effect) = effect else { return };
                let count = effect.variants().len() as u8;
                let slot = settings.slot_mut(effect);
                slot.variant = if matches!(key.code, KeyCode::Right | KeyCode::Char('l')) {
                    (slot.variant + 1) % count
                } else {
                    (slot.variant + count - 1) % count
                };
            }
            KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::Char('-') => {
                let up = key.code != KeyCode::Char('-');
                let amount = match effect {
                    Some(effect) => &mut settings.slot_mut(effect).amount,
                    None if selected == LEVEL_ROW => &mut settings.level,
                    None => return,
                };
                *amount = if up {
                    (*amount + 1).min(MAX_AMOUNT)
                } else {
                    amount.saturating_sub(1)
                };
            }
            _ => return,
        }
        self.pedal_changed();
    }

    pub fn pedal_hints(&self) -> Vec<(&'static str, &'static str)> {
        vec![
            ("f", tr!("pedál", "pedal")),
            ("enter", tr!("efekt", "effect")),
            ("← →", tr!("druh", "variant")),
            ("+ -", tr!("kolik", "amount")),
            ("space", tr!("smyčka", "loop")),
        ]
    }

    pub fn draw_pedal(&self, frame: &mut Frame, area: Rect) {
        let p = &self.palette;
        let [tabs, _, state, _, rows, _, notes] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(ROWS as u16 + 1),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .areas(area);
        frame.render_widget(Paragraph::new(self.side_b_tabs()).style(p.base()), tabs);

        let rig = &self.pedal.rig;
        let mut head = vec![Span::raw("  ")];
        if rig.is_on() {
            head.push(Span::styled(" ● ON ", p.inverted()));
            head.push(Span::styled(
                trf!("   mikrofon {}", "   microphone {}", {
                    let db = melodilna_core::audio::level::peak_dbfs(self.pedal.level);
                    bar((((db + 60.0) / 6.0).round().clamp(0.0, 10.0)) as u8)
                }),
                p.muted(),
            ));
        } else {
            head.push(Span::styled("○ OFF", p.base()));
            head.push(Span::styled(
                tr!("   f šlápne na pedál", "   f steps on the pedal"),
                p.muted(),
            ));
        }
        frame.render_widget(Paragraph::new(Line::from(head)).style(p.base()), state);

        let settings = &rig.settings;
        let mut lines = Vec::new();
        for (row, effect) in Effect::ALL.into_iter().enumerate() {
            let slot = settings.slot(effect);
            let mark = if slot.on { "[x]" } else { "[ ]" };
            let word_style = if row == self.pedal.selected {
                p.inverted()
            } else if slot.on {
                p.strong()
            } else {
                p.base()
            };
            lines.push(Line::from(vec![
                Span::styled(format!("  {mark} "), p.base()),
                Span::styled(format!("{:<18}", effect.word()), word_style),
                // In English some words are their own technical name.
                Span::styled(
                    format!(
                        " {:<16}",
                        if effect.label() == effect.word() {
                            ""
                        } else {
                            effect.label()
                        }
                    ),
                    p.muted(),
                ),
                Span::styled(
                    format!("‹ {:<11} ›", settings.variant(effect).word()),
                    p.base(),
                ),
                Span::styled(format!("   {}", bar(slot.amount)), p.muted()),
            ]));
        }
        lines.push(Line::raw(""));
        let level_style = if self.pedal.selected == LEVEL_ROW {
            p.inverted()
        } else {
            p.base()
        };
        // The bar lines up with the bars of the effects above.
        lines.push(Line::from(vec![
            Span::raw("      "),
            Span::styled(tr!("hlasitost pedálu", "pedal level"), level_style),
            Span::styled(
                format!(
                    "{:pad$}{}",
                    "",
                    bar(settings.level),
                    pad = 53 - tr!("hlasitost pedálu", "pedal level").chars().count()
                ),
                p.muted(),
            ),
        ]));
        let dry_style = if self.pedal.selected == DRY_ROW {
            p.inverted()
        } else {
            p.base()
        };
        lines.push(Line::from(vec![
            Span::styled(
                format!("  {} ", if settings.dry { "[x]" } else { "[ ]" }),
                p.base(),
            ),
            Span::styled(
                tr!(
                    "suchý hlas taky z Melodílny",
                    "dry voice from Melodílna too"
                ),
                dry_style,
            ),
        ]));
        frame.render_widget(Paragraph::new(lines).style(p.base()), rows);

        let mut notes_lines = Vec::new();
        if let Some(effect) = Effect::ALL.get(self.pedal.selected) {
            notes_lines.push(Line::styled(format!("  {}", effect.history()), p.muted()));
        }
        notes_lines.push(Line::styled(
            format!("  {}", dry_voice_note(settings)),
            p.muted(),
        ));
        frame.render_widget(Paragraph::new(notes_lines).style(p.base()), notes);
    }
}
