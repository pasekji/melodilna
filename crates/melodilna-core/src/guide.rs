//! The first-song guide ("průvodce první písní"): eight steps from an empty
//! page to a finished sketch.
//!
//! The guide works on an ordinary song. Its progress lives in the song file
//! as one directive, `{x_pruvodce: krok=3; nalada=...; ...}`, so it can be
//! interrupted at any moment and picked up again. When the guide finishes,
//! the directive goes away and what is left is a normal song.
//!
//! Everything here works without a terminal and without sound; the
//! interface only shows the steps and plays the music.

use crate::music::chord::{Chord, parse_chord_list};
use crate::music::key::Key;
use crate::music::transpose::transpose_chord;
use crate::progressions::Progression;
use crate::song::{SectionKind, Song, SongStatus};
use chrono::NaiveDate;

/// Directive that holds the guide's progress inside the song.
pub const DIRECTIVE: &str = "x_pruvodce";
/// Number of steps.
pub const STEP_COUNT: u8 = 8;
/// Finished sketches needed to open phase 2 (the "gate").
pub const GATE_SKETCHES: usize = 3;
/// Strongest lines marked after the writing game.
pub const MARKED_LINES: usize = 4;
/// Lines of the chorus.
pub const CHORUS_LINES: usize = 2;
/// Lines of the verse.
pub const VERSE_LINES: usize = 4;
/// Minutes of the writing game.
pub const GAME_MINUTES: u32 = 10;
/// Default writing game of the theme step.
pub const DEFAULT_GAME: &str = "dopis";
/// Note left in the empty second verse.
pub fn later_note() -> &'static str {
    crate::tr!(
        "tuhle sloku dopíšeš později",
        "you'll finish this verse later"
    )
}
/// How far the position step moves the song, in steps (semitones).
pub const MAX_SHIFT: i32 = 7;

/// The eight steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Step {
    Mood,
    Position,
    Theme,
    Chorus,
    ChorusMelody,
    Verse,
    Form,
    Done,
}

impl Step {
    pub const ALL: [Step; 8] = [
        Step::Mood,
        Step::Position,
        Step::Theme,
        Step::Chorus,
        Step::ChorusMelody,
        Step::Verse,
        Step::Form,
        Step::Done,
    ];

    /// Number of the step, 1 to 8.
    pub fn number(self) -> u8 {
        Step::ALL.iter().position(|s| *s == self).unwrap_or(0) as u8 + 1
    }

    pub fn from_number(number: u8) -> Option<Step> {
        Step::ALL.get(number.checked_sub(1)? as usize).copied()
    }

    pub fn next(self) -> Step {
        Step::from_number(self.number() + 1).unwrap_or(Step::Done)
    }

    pub fn previous(self) -> Step {
        Step::from_number(self.number().saturating_sub(1)).unwrap_or(Step::Mood)
    }

    /// Short name of the step.
    pub fn title(self) -> &'static str {
        match self {
            Step::Mood => crate::tr!("nálada", "mood"),
            Step::Position => crate::tr!("poloha", "position"),
            Step::Theme => crate::tr!("téma", "theme"),
            Step::Chorus => crate::tr!("refrén", "chorus"),
            Step::ChorusMelody => crate::tr!("melodie refrénu", "chorus melody"),
            Step::Verse => crate::tr!("sloka", "verse"),
            Step::Form => crate::tr!("forma", "form"),
            Step::Done => crate::tr!("hotovo", "done"),
        }
    }

    /// One sentence: what to do in this step.
    pub fn instruction(self) -> &'static str {
        match self {
            Step::Mood => crate::tr!(
                "Pusť si tři nálady a vyber tu, která sedí k tomu, o čem chceš zpívat.",
                "Play three moods and pick the one that fits what you want to sing about."
            ),
            Step::Position => crate::tr!(
                "Nech postup hrát, broukej si k němu a posouvej ho výš nebo níž, dokud se ti nezpívá pohodlně.",
                "Let the progression play, hum along and move it up or down until singing feels comfortable."
            ),
            Step::Theme => crate::tr!(
                "Deset minut piš bez přemýšlení, pak označ čtyři nejsilnější řádky.",
                "Write for ten minutes without thinking, then mark the four strongest lines."
            ),
            Step::Chorus => crate::tr!(
                "Z označených řádků vyber dva, které chceš zpívat pořád dokola: to bude refrén.",
                "From the marked lines pick two you want to sing over and over: that is your chorus."
            ),
            Step::ChorusMelody => crate::tr!(
                "Zpívej refrén nad smyčkou, dokud se melodie neusadí, a nahraj si ji diktafonem v telefonu, protože tady se zatím nenahrává.",
                "Sing the chorus over the loop until the melody settles, and record it with your phone's voice recorder, because there is no recording here yet."
            ),
            Step::Verse => crate::tr!(
                "Dopiš čtyři řádky sloky, klidně ze zbylých označených, a pak je zpívej nad smyčkou jako refrén.",
                "Write four lines of a verse, from the other marked lines if you like, then sing them over the loop like the chorus."
            ),
            Step::Form => crate::tr!(
                "Píseň je poskládaná: sloka, refrén, sloka, refrén, akordy jsou na začátku řádků. Pusť si ji celou.",
                "The song is put together: verse, chorus, verse, chorus, with chords at the start of the lines. Play it through."
            ),
            Step::Done => crate::tr!(
                "Skica je hotová a je na obalu jako rozestavěná.",
                "The sketch is done and sits on the cover as in progress."
            ),
        }
    }
}

/// Progress of the guide: the current step and what the done steps chose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuideState {
    pub step: Step,
    /// Mood of the chosen progression.
    pub mood: Option<String>,
    /// The chosen progression in its own key (before the position shift).
    pub chords: Vec<String>,
    /// Position: steps up (positive) or down from the progression's own key.
    pub shift: i32,
    /// Writing game of the theme step (its short name, e.g. "dopis").
    pub game: String,
    /// What was written in the game (kept so nothing is lost on a break).
    pub writing: Vec<String>,
    /// The strongest lines marked after the game.
    pub marked: Vec<String>,
    /// The chorus lines, in order.
    pub chorus: Vec<String>,
    /// The verse lines.
    pub verse: Vec<String>,
}

impl Default for GuideState {
    fn default() -> Self {
        GuideState {
            step: Step::Mood,
            mood: None,
            chords: Vec::new(),
            shift: 0,
            game: DEFAULT_GAME.to_string(),
            writing: Vec::new(),
            marked: Vec::new(),
            chorus: Vec::new(),
            verse: Vec::new(),
        }
    }
}

// ----- the directive value ------------------------------------------------

/// Escapes characters that separate fields (and braces, so the directive
/// stays one clean ChordPro line).
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '%' => out.push_str("%25"),
            ';' => out.push_str("%3B"),
            '|' => out.push_str("%7C"),
            '=' => out.push_str("%3D"),
            '{' => out.push_str("%7B"),
            '}' => out.push_str("%7D"),
            '\n' => out.push_str("%0A"),
            '\r' => out.push_str("%0D"),
            c => out.push(c),
        }
    }
    out
}

/// Reverses `escape`. Unknown escapes are kept as they are.
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find('%') {
        out.push_str(&rest[..i]);
        let code = rest.get(i + 1..i + 3);
        match code.and_then(|c| u8::from_str_radix(c, 16).ok()) {
            Some(byte) if byte.is_ascii() => {
                out.push(byte as char);
                rest = &rest[i + 3..];
            }
            _ => {
                out.push('%');
                rest = &rest[i + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn join_list(lines: &[String]) -> String {
    lines
        .iter()
        .map(|l| escape(l))
        .collect::<Vec<_>>()
        .join("|")
}

fn split_list(value: &str) -> Vec<String> {
    if value.is_empty() {
        return Vec::new();
    }
    value.split('|').map(unescape).collect()
}

impl GuideState {
    /// The directive value: `krok=3; nalada=...; postup=Am F C G; ...`.
    pub fn encode(&self) -> String {
        let mut fields = vec![format!("krok={}", self.step.number())];
        if let Some(mood) = &self.mood {
            fields.push(format!("nalada={}", escape(mood)));
        }
        if !self.chords.is_empty() {
            fields.push(format!("postup={}", escape(&self.chords.join(" "))));
        }
        fields.push(format!("posun={}", self.shift));
        fields.push(format!("hra={}", escape(&self.game)));
        let lists = [
            ("zapis", &self.writing),
            ("oznacene", &self.marked),
            ("refren", &self.chorus),
            ("sloka", &self.verse),
        ];
        for (name, list) in lists {
            if !list.is_empty() {
                fields.push(format!("{name}={}", join_list(list)));
            }
        }
        fields.join("; ")
    }

    /// Reads a directive value. Unknown fields are ignored, missing ones get
    /// defaults, so a hand-edited value still works.
    pub fn decode(value: &str) -> GuideState {
        let mut state = GuideState::default();
        for field in value.split(';') {
            let Some((name, raw)) = field.split_once('=') else {
                continue;
            };
            let raw = raw.trim();
            match name.trim() {
                "krok" => {
                    if let Some(step) = raw.parse().ok().and_then(Step::from_number) {
                        state.step = step;
                    }
                }
                "nalada" => state.mood = Some(unescape(raw)).filter(|m| !m.is_empty()),
                "postup" => {
                    state.chords = unescape(raw).split_whitespace().map(String::from).collect()
                }
                "posun" => {
                    state.shift = raw.parse::<i32>().unwrap_or(0).clamp(-MAX_SHIFT, MAX_SHIFT)
                }
                "hra" if !raw.is_empty() => state.game = unescape(raw),
                "zapis" => state.writing = split_list(raw),
                "oznacene" => state.marked = split_list(raw),
                "refren" => state.chorus = split_list(raw),
                "sloka" => state.verse = split_list(raw),
                _ => {}
            }
        }
        state
    }

    /// The guide state stored in a song, if the song is in the guide.
    pub fn from_song(song: &Song) -> Option<GuideState> {
        song.directive(DIRECTIVE).map(|v| GuideState::decode(&v))
    }

    // ----- music ----------------------------------------------------------

    /// The chosen progression in its own key.
    fn own_chords(&self) -> Vec<Chord> {
        parse_chord_list(&self.chords.join(" ")).unwrap_or_default()
    }

    /// The chosen progression moved to the chosen position.
    pub fn progression_chords(&self) -> Vec<Chord> {
        let own = self.own_chords();
        let key = Key::guess_from(&own);
        own.iter()
            .map(|c| transpose_chord(c, self.shift, key))
            .collect()
    }

    /// The key at the chosen position.
    pub fn key(&self) -> Option<Key> {
        Key::guess_from(&self.own_chords()).map(|k| k.transposed(self.shift))
    }

    /// Chooses a progression (step 1).
    pub fn choose_progression(&mut self, progression: &Progression) {
        self.mood = Some(progression.nalada.clone());
        self.chords = progression.akordy.clone();
    }

    /// Moves the position one step up or down (step 2), within limits.
    pub fn move_position(&mut self, delta: i32) {
        self.shift = (self.shift + delta).clamp(-MAX_SHIFT, MAX_SHIFT);
    }

    // ----- moving between steps -------------------------------------------

    /// Goes to the next step.
    pub fn advance(&mut self) {
        self.step = self.step.next();
    }

    /// Goes back one step; the choices made stay.
    pub fn back(&mut self) {
        self.step = self.step.previous();
    }

    /// Skips the current step: it gets a sensible default and the guide moves on.
    pub fn skip(&mut self, library: &[Progression]) {
        match self.step {
            Step::Mood => {
                if self.chords.is_empty()
                    && let Some(first) = library.first()
                {
                    self.choose_progression(first);
                }
            }
            Step::Position | Step::ChorusMelody | Step::Form | Step::Done => {}
            Step::Theme => self.marked.truncate(MARKED_LINES),
            Step::Chorus => self.chorus.truncate(CHORUS_LINES),
            Step::Verse => {}
        }
        if self.step != Step::Done {
            self.advance();
        }
    }

    /// Marked lines that did not go into the chorus (offered for the verse).
    pub fn leftover_lines(&self) -> Vec<String> {
        self.marked
            .iter()
            .filter(|l| !self.chorus.contains(l))
            .cloned()
            .collect()
    }

    // ----- the song ---------------------------------------------------------

    /// Writes the guide's progress and choices into the song: the directive,
    /// and the progression, mood and key in the header.
    pub fn write_to(&self, song: &mut Song) {
        song.set_directive(DIRECTIVE, &self.encode());
        let chords = self.progression_chords();
        if !chords.is_empty() {
            let line = chords
                .iter()
                .map(|c| c.to_string())
                .collect::<Vec<_>>()
                .join(" ");
            song.set_directive("x_postup", &line);
            if let Some(mood) = &self.mood {
                song.set_directive("x_nalada", mood);
            }
            if let Some(key) = self.key() {
                song.set_directive("key", &key.chordpro_name());
            }
        }
    }

    /// Builds the form (step 7): verse, chorus, verse, chorus. The second
    /// verse is empty with a note. Every line starts with the first chord of
    /// the progression, because each line is one pass of the progression.
    /// Earlier sections of the song are replaced, so building twice gives
    /// the same song.
    pub fn build_form(&self, song: &mut Song) {
        while song.sections().iter().any(|s| s.explicit) {
            let index = song.sections().iter().position(|s| s.explicit).unwrap_or(0);
            if !song.remove_section(index) {
                break;
            }
        }
        // Drop blank lines left at the end, so the sections follow cleanly.
        while song.doc.lines.last().is_some_and(|l| l.trim().is_empty()) {
            song.doc.lines.pop();
        }
        let first_chord = self.progression_chords().first().map(|c| c.to_string());
        let with_chord = |lines: &[String]| -> Vec<String> {
            lines
                .iter()
                .map(|l| l.trim())
                .filter(|l| !l.is_empty())
                .map(|l| match &first_chord {
                    Some(chord) => format!("[{chord}]{l}"),
                    None => l.to_string(),
                })
                .collect()
        };
        let verse = with_chord(&self.verse);
        let chorus = with_chord(&self.chorus);

        let first_verse = song.add_section(SectionKind::Verse, None);
        song.append_lyrics(Some(first_verse), &verse);
        let first_chorus = song.add_section(SectionKind::Chorus, Some(first_verse));
        song.append_lyrics(Some(first_chorus), &chorus);
        let second_verse = song.add_section(SectionKind::Verse, Some(first_chorus));
        song.append_lyrics(
            Some(second_verse),
            &[format!("{{comment: {}}}", later_note())],
        );
        let second_chorus = song.add_section(SectionKind::Chorus, Some(second_verse));
        song.append_lyrics(Some(second_chorus), &chorus);
    }

    /// Finishes the guide (step 8): the song becomes "rozestavěno" (which
    /// counts it as a finished sketch) and the guide directive goes away.
    pub fn finish(song: &mut Song, today: NaiveDate) {
        song.remove_directive(DIRECTIVE);
        song.set_status(SongStatus::InProgress, today);
    }
}

/// Three progressions with different moods for the first step.
pub fn offered_progressions(library: &[Progression]) -> Vec<Progression> {
    let mut offered: Vec<Progression> = Vec::new();
    for p in library {
        if offered.len() == 3 {
            break;
        }
        if !offered.iter().any(|o| o.nalada == p.nalada) && !p.chords().is_empty() {
            offered.push(p.clone());
        }
    }
    offered
}

/// Sketches still missing before the gate opens.
pub fn sketches_to_gate(finished: usize) -> usize {
    GATE_SKETCHES.saturating_sub(finished)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chordpro::Document;
    use crate::progressions::builtin;

    fn day() -> NaiveDate {
        "2026-10-17".parse().unwrap()
    }

    fn full_state() -> GuideState {
        let mut state = GuideState::default();
        state.choose_progression(&builtin()[0]);
        state.move_position(2);
        state.writing = vec![
            "the kettle; sings | before = i do".into(),
            "salt on {the} window".into(),
            "50% of a promise".into(),
        ];
        state.marked = vec![
            "salt on the window".into(),
            "paper boats".into(),
            "a key with no door".into(),
            "late again".into(),
        ];
        state.chorus = vec!["paper boats".into(), "salt on the window".into()];
        state.verse = vec![
            "a key with no door".into(),
            "late again".into(),
            "the radio hums".into(),
            "nobody calls".into(),
        ];
        state.step = Step::Verse;
        state
    }

    #[test]
    fn steps_in_order() {
        assert_eq!(Step::Mood.number(), 1);
        assert_eq!(Step::Done.number(), STEP_COUNT);
        assert_eq!(Step::Theme.next(), Step::Chorus);
        assert_eq!(Step::Done.next(), Step::Done);
        assert_eq!(Step::Mood.previous(), Step::Mood);
        for step in Step::ALL {
            assert_eq!(Step::from_number(step.number()), Some(step));
            assert!(step.instruction().ends_with('.'));
            assert!(!step.instruction().contains('!'));
        }
    }

    #[test]
    fn state_survives_the_directive() {
        let state = full_state();
        let value = state.encode();
        assert!(!value.contains('{') && !value.contains('}'), "{value}");
        assert_eq!(GuideState::decode(&value), state);

        // As a line of a ChordPro file, read back from the text.
        let mut song = Song::new_sketch("boats", &builtin()[0], 92, 4, day());
        state.write_to(&mut song);
        let reread = Song::parse(&song.to_text());
        assert_eq!(GuideState::from_song(&reread), Some(state));
        assert_eq!(reread.to_text(), song.to_text());
    }

    #[test]
    fn hand_edited_values_are_tolerated() {
        let state = GuideState::decode("krok=9; neco=1; posun=x; hra=; refren=a|b");
        assert_eq!(state.step, Step::Mood);
        assert_eq!(state.shift, 0);
        assert_eq!(state.game, DEFAULT_GAME);
        assert_eq!(state.chorus, vec!["a", "b"]);
        assert_eq!(GuideState::decode("").step, Step::Mood);
        assert_eq!(unescape("100%"), "100%");
    }

    #[test]
    fn position_moves_the_progression_and_key() {
        let mut state = GuideState::default();
        state.choose_progression(&builtin()[0]);
        state.move_position(2);
        let names: Vec<String> = state
            .progression_chords()
            .iter()
            .map(|c| c.to_string())
            .collect();
        assert_eq!(names, ["Bm", "G", "D", "A"]);
        assert_eq!(state.key().unwrap().display_name(), "B moll");
        state.move_position(20);
        assert_eq!(state.shift, MAX_SHIFT);
        let mut song = Song::new_sketch("x", &builtin()[0], 92, 4, day());
        state.shift = 2;
        state.write_to(&mut song);
        assert_eq!(song.key().unwrap().display_name(), "B moll");
        assert_eq!(song.directive("x_postup").as_deref(), Some("Bm G D A"));
    }

    #[test]
    fn skipping_gives_defaults() {
        let library = builtin();
        let mut state = GuideState::default();
        state.skip(&library);
        assert_eq!(state.step, Step::Position);
        assert_eq!(state.mood.as_deref(), Some("melancholická"));
        state.skip(&library);
        assert_eq!(state.shift, 0);
        state.marked = (0..6).map(|i| format!("line {i}")).collect();
        state.skip(&library);
        assert_eq!(state.marked.len(), MARKED_LINES);
        state.skip(&library);
        assert!(state.chorus.is_empty());
        assert_eq!(state.step, Step::ChorusMelody);
        while state.step != Step::Done {
            state.skip(&library);
        }
        state.skip(&library);
        assert_eq!(state.step, Step::Done);
        state.back();
        assert_eq!(state.step, Step::Form);
    }

    #[test]
    fn form_is_verse_chorus_verse_chorus_with_chords() {
        let state = full_state();
        let mut song = Song::new_sketch("boats", &builtin()[0], 92, 4, day());
        state.write_to(&mut song);
        state.build_form(&mut song);
        let names: Vec<String> = song.sections().iter().map(|s| s.name()).collect();
        assert_eq!(names, ["sloka 1", "refrén", "sloka 2", "refrén"]);
        let text = song.to_text();
        assert!(text.contains("{start_of_verse: sloka 1}\n[Bm]a key with no door\n[Bm]late again\n[Bm]the radio hums\n[Bm]nobody calls\n{end_of_verse}"), "{text}");
        assert_eq!(text.matches("[Bm]paper boats").count(), 2);
        assert!(text.contains("{comment: tuhle sloku dopíšeš později}"));
        // One pass per line: four for the verse, two for each chorus, one for the empty verse.
        let repeats: Vec<u32> = song.form_plan().iter().map(|p| p.repeats).collect();
        assert_eq!(repeats, [4, 2, 1, 2]);
        // Building again gives the same song.
        let before = song.to_text();
        state.build_form(&mut song);
        assert_eq!(song.to_text(), before);
        // The file is plain ChordPro and survives a round trip.
        assert_eq!(Document::parse(&before).to_text(), before);
    }

    #[test]
    fn finishing_removes_the_guide_and_counts_the_sketch() {
        let state = full_state();
        let mut song = Song::new_sketch("boats", &builtin()[0], 92, 4, day());
        state.write_to(&mut song);
        state.build_form(&mut song);
        assert!(!song.is_finished_sketch());
        GuideState::finish(&mut song, day());
        assert!(!song.to_text().contains(DIRECTIVE));
        assert!(GuideState::from_song(&song).is_none());
        assert_eq!(song.status(), SongStatus::InProgress);
        assert!(song.is_finished_sketch());
        assert_eq!(sketches_to_gate(1), 2);
        assert_eq!(sketches_to_gate(5), 0);
    }

    #[test]
    fn three_different_moods_are_offered() {
        let offered = offered_progressions(&builtin());
        assert_eq!(offered.len(), 3);
        assert_ne!(offered[0].nalada, offered[1].nalada);
        assert_ne!(offered[1].nalada, offered[2].nalada);
        let leftover = full_state().leftover_lines();
        assert_eq!(leftover, vec!["a key with no door", "late again"]);
    }
}
