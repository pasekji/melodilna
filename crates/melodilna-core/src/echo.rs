//! Ozvěna: playful exercises for hitting notes with the voice.
//!
//! Only generated exercises: the tool makes up the notes, plays them, then
//! listens. No songs, no lyrics, no melodies of others, and no judging of
//! sung songs (that is Singito's job). Every task is judged note by note
//! with plain words: low, on target, high.

use crate::audio::pitch::{Frame, Segment, Verdict, cents_from_target, segments, verdict};
use crate::voice::VoiceRange;

/// The four games.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Game {
    /// A row of 1 to 5 notes, sung back.
    Echo,
    /// Reach the note and hold it for two seconds.
    Lift,
    /// The note sounds once; find it by humming.
    Find,
    /// Two notes back and forth, faster and faster.
    Alternate,
}

impl Game {
    pub const ALL: [Game; 4] = [Game::Echo, Game::Lift, Game::Find, Game::Alternate];

    pub fn word(self) -> &'static str {
        match self {
            Game::Echo => crate::tr!("ozvěna", "echo"),
            Game::Lift => crate::tr!("výtah", "lift"),
            Game::Find => crate::tr!("najdi tón", "find the note"),
            Game::Alternate => crate::tr!("střídačka", "seesaw"),
        }
    }

    /// Name in commands: ozvena, vytah, najdi, stridacka.
    pub fn slug(self) -> &'static str {
        match self {
            Game::Echo => "ozvena",
            Game::Lift => "vytah",
            Game::Find => "najdi",
            Game::Alternate => "stridacka",
        }
    }

    /// The short English name for commands: echo, lift, find, seesaw.
    pub fn english_slug(self) -> &'static str {
        match self {
            Game::Echo => "echo",
            Game::Lift => "lift",
            Game::Find => "find",
            Game::Alternate => "seesaw",
        }
    }

    /// Parses a game by its Czech or English short name or by its word.
    pub fn parse(text: &str) -> Option<Game> {
        let folded = crate::text::fold_diacritics(text.trim()).to_lowercase();
        Game::ALL.into_iter().find(|g| {
            g.slug() == folded
                || g.english_slug() == folded
                || (*g == Game::Alternate && folded == "alternate")
                || crate::text::fold_diacritics(g.word()) == folded
        })
    }

    /// One sentence about the game.
    pub fn description(self) -> &'static str {
        match self {
            Game::Echo => crate::tr!(
                "Zazní řada tónů a ty ji zazpíváš zpátky.",
                "A row of notes plays and you sing it back."
            ),
            Game::Lift => crate::tr!(
                "Zazní tón, dostaneš se k němu a dvě sekundy ho držíš.",
                "A note plays, you get to it and hold it for two seconds."
            ),
            Game::Find => crate::tr!(
                "Tón zazní jednou a ztichne, najdeš ho broukáním.",
                "A note plays once and goes quiet; you find it by humming."
            ),
            Game::Alternate => crate::tr!(
                "Dva tóny se střídají čím dál rychleji a ty je zpíváš po nich.",
                "Two notes take turns, faster and faster; sing after them."
            ),
        }
    }
}

/// How close is close enough.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Strictness {
    #[default]
    Loose,
    Medium,
    Strict,
}

impl Strictness {
    pub const ALL: [Strictness; 3] = [Strictness::Loose, Strictness::Medium, Strictness::Strict];

    /// Allowed distance from the target in cents.
    pub fn tolerance(self) -> f32 {
        match self {
            Strictness::Loose => 50.0,
            Strictness::Medium => 35.0,
            Strictness::Strict => 20.0,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Strictness::Loose => crate::tr!("volná", "loose"),
            Strictness::Medium => crate::tr!("střední", "medium"),
            Strictness::Strict => crate::tr!("přísná", "strict"),
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Strictness::Loose => "volna",
            Strictness::Medium => "stredni",
            Strictness::Strict => "prisna",
        }
    }

    /// The short English name for commands: loose, medium, strict.
    pub fn english_slug(self) -> &'static str {
        match self {
            Strictness::Loose => "loose",
            Strictness::Medium => "medium",
            Strictness::Strict => "strict",
        }
    }

    /// Parses a strictness by its Czech or English short name.
    pub fn parse(text: &str) -> Option<Strictness> {
        let folded = crate::text::fold_diacritics(text.trim()).to_lowercase();
        Strictness::ALL
            .into_iter()
            .find(|s| s.slug() == folded || s.english_slug() == folded)
    }

    pub fn next(self) -> Strictness {
        match self {
            Strictness::Loose => Strictness::Medium,
            Strictness::Medium => Strictness::Strict,
            Strictness::Strict => Strictness::Loose,
        }
    }
}

/// How hard the tasks are: notes in a row (ozvěna) and the largest jump
/// between two notes, in steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    pub notes: u8,
    pub leap: u8,
}

impl Level {
    /// The start: one note, small jumps (notes close together).
    pub const START: Level = Level { notes: 1, leap: 2 };
    pub const MAX_NOTES: u8 = 5;
    pub const MAX_LEAP: u8 = 12;

    /// One step harder: ozvěna first adds a note, then larger jumps.
    pub fn harder(self, game: Game) -> Level {
        if game == Game::Echo && self.notes < Self::MAX_NOTES {
            Level {
                notes: self.notes + 1,
                ..self
            }
        } else {
            Level {
                leap: (self.leap + 1).min(Self::MAX_LEAP),
                ..self
            }
        }
    }

    /// One step easier, never below one note and a jump of one step.
    pub fn easier(self, game: Game) -> Level {
        if game == Game::Echo && self.notes > 1 {
            Level {
                notes: self.notes - 1,
                ..self
            }
        } else {
            Level {
                leap: self.leap.saturating_sub(1).max(1),
                ..self
            }
        }
    }
}

/// Seconds each note of a row sounds.
pub const NOTE_SECONDS: f32 = 0.8;
/// Note lengths of the pairs in střídačka, faster and faster.
pub const PAIR_SECONDS: [f32; 4] = [0.8, 0.65, 0.5, 0.4];
/// Seconds a note must be held in the band (výtah).
pub const LIFT_HOLD: f32 = 2.0;
/// Seconds the found note must be held (najdi tón).
pub const FIND_HOLD: f32 = 1.0;
/// Seconds before výtah gives up.
pub const LIFT_TIMEOUT: f32 = 12.0;
/// Seconds before najdi tón gives up.
pub const FIND_TIMEOUT: f32 = 20.0;

/// One task: the notes to play (MIDI).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub game: Game,
    pub notes: Vec<u8>,
}

impl Task {
    /// The largest jump between neighbouring notes (0 for one note).
    pub fn largest_leap(&self) -> u8 {
        self.notes
            .windows(2)
            .map(|w| w[0].abs_diff(w[1]))
            .max()
            .unwrap_or(0)
    }

    /// How long to listen after playing (row games), in seconds.
    pub fn listen_seconds(&self, pair: usize) -> f32 {
        match self.game {
            Game::Echo => self.notes.len() as f32 * (NOTE_SECONDS + 0.2) + 1.5,
            Game::Alternate => 2.0 * PAIR_SECONDS[pair.min(PAIR_SECONDS.len() - 1)] + 1.4,
            Game::Lift => LIFT_TIMEOUT,
            Game::Find => FIND_TIMEOUT,
        }
    }
}

/// A random note in the range within `leap` steps of `from` (and not equal
/// to it). When none fits, any note of the range other than `from`.
fn step_from(from: u8, leap: u8, range: &VoiceRange, rng: &mut fastrand::Rng) -> u8 {
    let near: Vec<u8> = (range.low..=range.high)
        .filter(|&n| n != from && n.abs_diff(from) <= leap.max(1))
        .collect();
    if near.is_empty() {
        let any: Vec<u8> = (range.low..=range.high).filter(|&n| n != from).collect();
        return any[rng.usize(..any.len())];
    }
    near[rng.usize(..near.len())]
}

/// Makes a task inside the range. `previous` is the last note of the
/// previous task (one-note games jump from it).
pub fn generate(
    game: Game,
    level: Level,
    range: &VoiceRange,
    previous: Option<u8>,
    rng: &mut fastrand::Rng,
) -> Task {
    let random_note = |rng: &mut fastrand::Rng| rng.u8(range.low..=range.high);
    let notes = match game {
        Game::Echo => {
            let mut notes = vec![random_note(rng)];
            while notes.len() < level.notes as usize {
                let last = *notes.last().expect("not empty");
                notes.push(step_from(last, level.leap, range, rng));
            }
            notes
        }
        Game::Lift | Game::Find => {
            let note = match previous.filter(|p| range.contains(*p)) {
                Some(from) => step_from(from, level.leap, range, rng),
                None => random_note(rng),
            };
            vec![note]
        }
        Game::Alternate => {
            let first = random_note(rng);
            vec![first, step_from(first, level.leap, range, rng)]
        }
    };
    Task { game, notes }
}

/// The answer for one note of a task.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoteResult {
    pub target: u8,
    /// The sung pitch (MIDI), when a note was heard.
    pub sung: Option<f32>,
    /// Distance from the target in cents (octave does not matter).
    pub cents: Option<f32>,
    pub verdict: Option<Verdict>,
}

impl NoteResult {
    fn judge(target: u8, sung: Option<f32>, tolerance: f32) -> NoteResult {
        let cents = sung.map(|s| cents_from_target(target as f32, s));
        NoteResult {
            target,
            sung,
            cents,
            verdict: cents.map(|c| verdict(c, tolerance)),
        }
    }

    pub fn hit(&self) -> bool {
        self.verdict == Some(Verdict::OnTarget)
    }

    /// The word for this note: nízko, sedí, vysoko, or "neslyšel jsem".
    pub fn word(&self) -> &'static str {
        self.verdict
            .map_or(crate::tr!("neslyšel jsem", "didn't hear"), |v| v.word())
    }
}

/// The outcome of a whole task.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskOutcome {
    pub results: Vec<NoteResult>,
    /// Every note sat (rows) or the note was held long enough (výtah, najdi tón).
    pub hit: bool,
}

impl TaskOutcome {
    /// Outcome of a sung row: a hit when every note sits.
    pub fn from_row(results: Vec<NoteResult>) -> TaskOutcome {
        let hit = !results.is_empty() && results.iter().all(|r| r.hit());
        TaskOutcome { results, hit }
    }

    /// Outcome of a held note.
    pub fn from_hold(judge: &HoldJudge) -> TaskOutcome {
        TaskOutcome {
            results: vec![judge.result()],
            hit: judge.is_done(),
        }
    }
}

/// Judges a sung row: the n-th sung note against the n-th target.
pub fn evaluate_row(targets: &[u8], frames: &[Frame], tolerance: f32) -> Vec<NoteResult> {
    let sung: Vec<Segment> = segments(frames);
    targets
        .iter()
        .enumerate()
        .map(|(i, &target)| NoteResult::judge(target, sung.get(i).map(|s| s.midi), tolerance))
        .collect()
}

/// What the live indicator shows (výtah, najdi tón).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Live {
    /// Distance from the target right now, in cents.
    pub cents: Option<f32>,
    pub verdict: Option<Verdict>,
    /// Seconds held in the band so far.
    pub held: f32,
    /// The note was held long enough.
    pub done: bool,
}

/// Follows a held note live: in the band long enough means success. Short
/// gaps (a breath, a crackle) don't break the hold.
#[derive(Debug, Clone)]
pub struct HoldJudge {
    target: u8,
    tolerance: f32,
    hold: f32,
    in_band_since: Option<f32>,
    last_voiced: Option<f32>,
    pub live: Live,
}

/// Gaps shorter than this don't break a held note.
const HOLD_GAP: f32 = 0.15;

impl HoldJudge {
    pub fn new(target: u8, tolerance: f32, hold: f32) -> Self {
        HoldJudge {
            target,
            tolerance,
            hold,
            in_band_since: None,
            last_voiced: None,
            live: Live::default(),
        }
    }

    /// Takes one analysed frame and updates the live answer.
    pub fn feed(&mut self, frame: &Frame) -> Live {
        if self.live.done {
            return self.live;
        }
        match frame.judged_midi() {
            Some(midi) => {
                let cents = cents_from_target(self.target as f32, midi);
                let v = verdict(cents, self.tolerance);
                self.live.cents = Some(cents);
                self.live.verdict = Some(v);
                self.last_voiced = Some(frame.time);
                if v == Verdict::OnTarget {
                    let since = *self.in_band_since.get_or_insert(frame.time);
                    self.live.held = frame.time - since;
                    if self.live.held >= self.hold {
                        self.live.done = true;
                    }
                } else {
                    self.in_band_since = None;
                    self.live.held = 0.0;
                }
            }
            None => {
                let gap = self.last_voiced.map_or(f32::MAX, |t| frame.time - t);
                if gap > HOLD_GAP {
                    self.in_band_since = None;
                    self.live.held = 0.0;
                    self.live.cents = None;
                    self.live.verdict = None;
                }
            }
        }
        self.live
    }

    /// The last answer for the note (what the indicator showed).
    pub fn result(&self) -> NoteResult {
        NoteResult {
            target: self.target,
            sung: self.live.cents.map(|c| self.target as f32 + c / 100.0),
            cents: self.live.cents,
            verdict: self.live.verdict,
        }
    }

    pub fn is_done(&self) -> bool {
        self.live.done
    }
}

// ----- the round -------------------------------------------------------------

/// Tasks in one round.
pub const ROUND_TASKS: usize = 10;
/// Misses in a row that make the tasks easier.
const MISSES_TO_EASE: u32 = 2;

/// Sizes of jumps, for the note at the end of a round.
const LEAP_GROUPS: [[&str; 2]; 3] = [
    ["tóny blízko u sebe", "notes close together"],
    ["střední skoky", "medium jumps"],
    ["velké skoky", "big jumps"],
];

/// The name of a size of jump in the language of the interface.
fn leap_group_name(group: &[&'static str; 2]) -> &'static str {
    crate::tr!(group[0], group[1])
}

/// Which of `LEAP_GROUPS` a jump belongs to.
fn leap_group(leap: u8) -> usize {
    match leap {
        0..=2 => 0,
        3..=5 => 1,
        _ => 2,
    }
}

/// One task of the round as it went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Attempt {
    /// The jump the task asked for (largest in a row, or from the previous note).
    leap: u8,
    hit: bool,
    skipped: bool,
    /// Missed notes that were low and high.
    low: u32,
    high: u32,
}

/// A round of ten tasks. The tasks get harder after a hit and easier after
/// two misses in a row. The only number is the streak of hits.
#[derive(Debug, Clone)]
pub struct Round {
    pub game: Game,
    pub strictness: Strictness,
    pub range: VoiceRange,
    pub level: Level,
    /// Hits in a row right now.
    pub streak: u32,
    /// The longest streak of the round.
    pub best_streak: u32,
    misses_in_row: u32,
    previous: Option<u8>,
    current_leap: u8,
    attempts: Vec<Attempt>,
    rng: fastrand::Rng,
}

impl Round {
    pub fn new(game: Game, strictness: Strictness, range: VoiceRange, seed: u64) -> Round {
        Round {
            game,
            strictness,
            range,
            level: Level::START,
            streak: 0,
            best_streak: 0,
            misses_in_row: 0,
            previous: None,
            current_leap: 0,
            attempts: Vec::new(),
            rng: fastrand::Rng::with_seed(seed),
        }
    }

    /// Number of the task being played, 1 to 10.
    pub fn task_number(&self) -> usize {
        (self.attempts.len() + 1).min(ROUND_TASKS)
    }

    /// Tasks finished (sung or skipped).
    pub fn tasks_done(&self) -> usize {
        self.attempts.len()
    }

    pub fn is_over(&self) -> bool {
        self.attempts.len() >= ROUND_TASKS
    }

    /// The next task, or `None` when the round is over.
    pub fn next_task(&mut self) -> Option<Task> {
        if self.is_over() {
            return None;
        }
        let task = generate(
            self.game,
            self.level,
            &self.range,
            self.previous,
            &mut self.rng,
        );
        self.current_leap = match (self.game, self.previous) {
            (Game::Lift | Game::Find, Some(previous)) => task.notes[0].abs_diff(previous),
            (Game::Lift | Game::Find, None) => 0,
            _ => task.largest_leap(),
        };
        self.previous = task.notes.last().copied();
        Some(task)
    }

    /// Records the first try of a task. Retries are practice and don't count.
    pub fn record(&mut self, outcome: &TaskOutcome) {
        if self.is_over() {
            return;
        }
        let missed = |v: Verdict| {
            outcome
                .results
                .iter()
                .filter(|r| r.verdict == Some(v))
                .count() as u32
        };
        self.attempts.push(Attempt {
            leap: self.current_leap,
            hit: outcome.hit,
            skipped: false,
            low: if outcome.hit { 0 } else { missed(Verdict::Low) },
            high: if outcome.hit {
                0
            } else {
                missed(Verdict::High)
            },
        });
        if outcome.hit {
            self.streak += 1;
            self.best_streak = self.best_streak.max(self.streak);
            self.misses_in_row = 0;
            self.level = self.level.harder(self.game);
        } else {
            self.streak = 0;
            self.misses_in_row += 1;
            if self.misses_in_row >= MISSES_TO_EASE {
                self.level = self.level.easier(self.game);
                self.misses_in_row = 0;
            }
        }
    }

    /// Skips a task: it counts as done but changes nothing else.
    pub fn skip(&mut self) {
        if self.is_over() {
            return;
        }
        self.attempts.push(Attempt {
            leap: self.current_leap,
            hit: false,
            skipped: true,
            low: 0,
            high: 0,
        });
    }

    /// A short note at the end of the round, like one written on the cover:
    /// what went and what didn't, never a grade of the person.
    pub fn summary(&self) -> String {
        let sung: Vec<&Attempt> = self.attempts.iter().filter(|a| !a.skipped).collect();
        if sung.is_empty() {
            return crate::tr!(
                "dnes bez zpívání, kolo počká na příště",
                "no singing today, the round will wait for next time"
            )
            .to_string();
        }
        // (name, hits, tried) for each size of jump.
        let mut stats: Vec<(&str, usize, usize)> = LEAP_GROUPS
            .iter()
            .map(|n| (leap_group_name(n), 0, 0))
            .collect();
        for attempt in &sung {
            let group = &mut stats[leap_group(attempt.leap)];
            group.2 += 1;
            if attempt.hit {
                group.1 += 1;
            }
        }
        stats.retain(|(_, _, tried)| *tried > 0);
        let total_hits: usize = stats.iter().map(|(_, h, _)| h).sum();
        let mut note = if total_hits == 0 {
            crate::tr!(
                "dnes se tóny teprve hledaly",
                "today the notes were still being found"
            )
            .to_string()
        } else {
            let best = stats
                .iter()
                .max_by(|a, b| {
                    let ra = a.1 as f32 / a.2 as f32;
                    let rb = b.1 as f32 / b.2 as f32;
                    ra.total_cmp(&rb).then(a.2.cmp(&b.2))
                })
                .map(|(name, _, _)| *name)
                .unwrap_or_else(|| leap_group_name(&LEAP_GROUPS[0]));
            if stats.len() == 1 {
                crate::trf!("dnes ti seděly {best}", "today you hit {best}")
            } else {
                crate::trf!("dnes ti nejvíc seděly {best}", "today you hit {best} best")
            }
        };
        let low: u32 = sung.iter().map(|a| a.low).sum();
        let high: u32 = sung.iter().map(|a| a.high).sum();
        if low + high >= 2 && low >= 2 * high.max(1) {
            note.push_str(crate::tr!(
                "; když to ujelo, bylo to spíš nízko",
                "; when it drifted, it was mostly low"
            ));
        } else if low + high >= 2 && high >= 2 * low.max(1) {
            note.push_str(crate::tr!(
                "; když to ujelo, bylo to spíš vysoko",
                "; when it drifted, it was mostly high"
            ));
        }
        note
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::audio::pitch::track;
    use crate::music::note::midi_to_hz;
    use std::f32::consts::TAU;

    /// A sung note with a short flat attack (synthetic voice).
    pub fn sung(midi: f32, seconds: f32, sample_rate: u32) -> Vec<f32> {
        let n = (seconds * sample_rate as f32) as usize;
        let mut phase = 0.0;
        (0..n)
            .map(|i| {
                let t = i as f32 / sample_rate as f32;
                let slide = (1.0 - t / 0.08).max(0.0) * -0.6;
                phase += TAU * midi_to_hz(midi + slide) / sample_rate as f32;
                let fade = (t / 0.02).min(1.0) * ((seconds - t) / 0.03).clamp(0.0, 1.0);
                0.3 * fade * (phase.sin() + 0.3 * (2.0 * phase).sin())
            })
            .collect()
    }

    pub fn pause(seconds: f32, sample_rate: u32) -> Vec<f32> {
        vec![0.0; (seconds * sample_rate as f32) as usize]
    }

    #[test]
    fn generated_notes_never_leave_the_range() {
        let ranges = [
            VoiceRange { low: 40, high: 44 },
            VoiceRange::DEFAULT,
            VoiceRange { low: 45, high: 72 },
        ];
        for seed in 0..300 {
            let mut rng = fastrand::Rng::with_seed(seed);
            for range in &ranges {
                for game in Game::ALL {
                    let level = Level {
                        notes: rng.u8(1..=5),
                        leap: rng.u8(1..=12),
                    };
                    let previous = Some(rng.u8(30..90));
                    let task = generate(game, level, range, previous, &mut rng);
                    assert!(!task.notes.is_empty());
                    for note in &task.notes {
                        assert!(range.contains(*note), "{seed} {game:?} {note} {range:?}");
                    }
                    if game == Game::Echo {
                        assert_eq!(task.notes.len(), level.notes as usize);
                    }
                    if range.width() >= level.leap {
                        assert!(task.largest_leap() <= level.leap, "{task:?} {level:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn same_seed_same_tasks() {
        let make = |seed| {
            let mut rng = fastrand::Rng::with_seed(seed);
            (0..20)
                .map(|_| {
                    generate(
                        Game::Echo,
                        Level { notes: 4, leap: 5 },
                        &VoiceRange::DEFAULT,
                        None,
                        &mut rng,
                    )
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(make(42), make(42));
        assert_ne!(make(42), make(43));
    }

    #[test]
    fn a_row_is_judged_note_by_note() {
        let sr = 48_000;
        let targets = [55, 59, 57];
        let mut recording = pause(0.3, sr);
        // On target, a bit high (+70 cents) and an octave lower.
        for (midi, _) in [(55.0, 0), (59.7, 0), (45.0, 0)] {
            recording.extend(sung(midi, 0.6, sr));
            recording.extend(pause(0.25, sr));
        }
        let results = evaluate_row(
            &targets,
            &track(&recording, sr),
            Strictness::Loose.tolerance(),
        );
        let words: Vec<&str> = results.iter().map(|r| r.word()).collect();
        assert_eq!(words, ["sedí", "vysoko", "sedí"]);
        assert!(results[0].hit());
        assert!((results[1].cents.unwrap() - 70.0).abs() < 5.0);
        assert!(!TaskOutcome::from_row(results.clone()).hit);
        // Nothing sung: every note "not heard".
        let silent = evaluate_row(&targets, &track(&pause(2.0, sr), sr), 50.0);
        assert!(
            silent
                .iter()
                .all(|r| r.verdict.is_none() && r.word() == "neslyšel jsem")
        );
    }

    #[test]
    fn strictness_changes_the_answer() {
        let sr = 44_100;
        let recording = [pause(0.2, sr), sung(60.3, 0.7, sr)].concat();
        let frames = track(&recording, sr);
        assert!(evaluate_row(&[60], &frames, Strictness::Loose.tolerance())[0].hit());
        assert!(evaluate_row(&[60], &frames, Strictness::Medium.tolerance())[0].hit());
        assert_eq!(
            evaluate_row(&[60], &frames, Strictness::Strict.tolerance())[0].verdict,
            Some(Verdict::High)
        );
    }

    #[test]
    fn holding_a_note_for_two_seconds() {
        let sr = 48_000;
        // Comes from below, then holds the target for 2.5 s with a short breath gap.
        let mut recording = sung(57.0, 0.5, sr);
        recording.extend(sung(60.0, 1.2, sr));
        recording.extend(pause(0.05, sr));
        recording.extend(sung(60.0, 1.3, sr));
        let mut judge = HoldJudge::new(60, 50.0, LIFT_HOLD);
        let mut saw_low = false;
        for frame in track(&recording, sr) {
            let live = judge.feed(&frame);
            saw_low |= live.verdict == Some(Verdict::Low);
        }
        assert!(saw_low, "the approach from below shows as low");
        assert!(judge.is_done());
        assert!(TaskOutcome::from_hold(&judge).hit);

        // Too short: not done.
        let mut short = HoldJudge::new(60, 50.0, LIFT_HOLD);
        for frame in track(&sung(60.0, 1.0, sr), sr) {
            short.feed(&frame);
        }
        assert!(!short.is_done());
        assert!(!TaskOutcome::from_hold(&short).hit);
        assert_eq!(short.result().word(), "sedí");
    }

    #[test]
    fn games_and_strictness_by_name() {
        assert_eq!(Game::parse("vytah"), Some(Game::Lift));
        assert_eq!(Game::parse("Střídačka"), Some(Game::Alternate));
        assert_eq!(Game::parse("najdi"), Some(Game::Find));
        assert_eq!(Strictness::parse("prisna"), Some(Strictness::Strict));
        assert_eq!(Strictness::default().tolerance(), 50.0);
        for game in Game::ALL {
            assert!(game.description().ends_with('.'));
        }
    }

    fn outcome(hit: bool, verdict: Verdict) -> TaskOutcome {
        TaskOutcome {
            results: vec![NoteResult {
                target: 60,
                sung: Some(60.0),
                cents: Some(0.0),
                verdict: Some(verdict),
            }],
            hit,
        }
    }

    #[test]
    fn difficulty_follows_hits_and_misses() {
        let mut round = Round::new(Game::Echo, Strictness::Loose, VoiceRange::DEFAULT, 1);
        let start = round.level;
        round.next_task();
        round.record(&outcome(true, Verdict::OnTarget));
        round.next_task();
        round.record(&outcome(true, Verdict::OnTarget));
        assert_eq!(round.level.notes, start.notes + 2);
        // One miss changes nothing, the second one in a row makes it easier.
        round.next_task();
        round.record(&outcome(false, Verdict::Low));
        assert_eq!(round.level.notes, start.notes + 2);
        round.next_task();
        round.record(&outcome(false, Verdict::Low));
        assert_eq!(round.level.notes, start.notes + 1);
        // Never below the minimum.
        let mut easy = Round::new(Game::Lift, Strictness::Loose, VoiceRange::DEFAULT, 2);
        for _ in 0..10 {
            easy.next_task();
            easy.record(&outcome(false, Verdict::High));
        }
        assert_eq!(easy.level, Level { notes: 1, leap: 1 });
        assert!(easy.is_over());
        assert!(easy.next_task().is_none());
    }

    #[test]
    fn streaks() {
        let mut round = Round::new(Game::Find, Strictness::Medium, VoiceRange::DEFAULT, 3);
        let pattern = [true, true, true, false, true, true, false, true, true, true];
        for hit in pattern {
            round.next_task();
            round.record(&outcome(hit, Verdict::OnTarget));
        }
        assert_eq!(round.best_streak, 3);
        assert_eq!(round.streak, 3);
        assert_eq!(round.tasks_done(), ROUND_TASKS);
        // Skips count as done but don't break the streak.
        let mut skipping = Round::new(Game::Find, Strictness::Medium, VoiceRange::DEFAULT, 3);
        skipping.next_task();
        skipping.record(&outcome(true, Verdict::OnTarget));
        skipping.next_task();
        skipping.skip();
        skipping.next_task();
        skipping.record(&outcome(true, Verdict::OnTarget));
        assert_eq!(skipping.streak, 2);
        assert_eq!(skipping.task_number(), 4);
    }

    #[test]
    fn the_round_ends_with_a_note() {
        let mut round = Round::new(Game::Echo, Strictness::Loose, VoiceRange::DEFAULT, 4);
        assert_eq!(round.summary(), "dnes bez zpívání, kolo počká na příště");
        // Hits on single notes, misses (low) once rows have larger jumps.
        for i in 0..10 {
            round.next_task();
            let hit = i < 2;
            round.record(&outcome(
                hit,
                if hit { Verdict::OnTarget } else { Verdict::Low },
            ));
        }
        let note = round.summary();
        assert!(
            note.starts_with("dnes ti nejvíc seděly tóny blízko u sebe")
                || note.starts_with("dnes ti seděly"),
            "{note}"
        );
        assert!(note.ends_with("spíš nízko"), "{note}");
        assert!(!note.contains('!'));
    }

    #[test]
    fn level_steps() {
        let mut level = Level::START;
        for _ in 0..10 {
            level = level.harder(Game::Echo);
        }
        assert_eq!(level.notes, Level::MAX_NOTES);
        assert!(level.leap > Level::START.leap);
        for _ in 0..30 {
            level = level.easier(Game::Echo);
        }
        assert_eq!(level, Level { notes: 1, leap: 1 });
        assert_eq!(Level::START.harder(Game::Lift), Level { notes: 1, leap: 3 });
    }
}
