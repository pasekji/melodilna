//! Writing games ("dílna textu"). The tool only gives a prompt and a timer;
//! the writing is the author's. Prompts are in English, like the lyrics.

use crate::library::write_atomic;
use crate::text::{fold_diacritics, slugify};
use chrono::{DateTime, Local};
use std::io;
use std::path::{Path, PathBuf};

/// Objects for the senses game.
const OBJECTS: &[&str] = &[
    "a rusted bicycle bell",
    "a cracked teacup",
    "an old bus ticket",
    "a wool glove with a hole in it",
    "a jar of mismatched buttons",
    "a houseplant nobody waters",
    "a pocket radio",
    "a key with no lock",
    "a wet umbrella by the door",
    "a box of matches",
    "a blunt pencil",
    "a seashell on a windowsill",
    "a half-burnt candle",
    "a pair of worn-out shoes",
    "a cold cup of coffee",
    "a stopped wristwatch",
    "a folded paper map",
    "a chipped enamel bowl",
];

/// Recipients for the letter you won't send.
const RECIPIENTS: &[&str] = &[
    "the person who taught you to swim",
    "your first landlord",
    "the house you grew up in",
    "someone you lost touch with",
    "yourself at sixteen",
    "a stranger from a night train",
    "the friend you stopped calling",
    "your hometown",
    "the last person who made you laugh",
    "a teacher you never thanked",
    "the version of you from last winter",
];

/// Seed words for the ten titles game.
const SEEDS: &[&str] = &[
    "window",
    "salt",
    "late train",
    "paper",
    "static",
    "harbour",
    "kitchen light",
    "winter coat",
    "echo",
    "spare key",
    "low tide",
];

/// The kinds of games.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameKind {
    /// Writing about a random object through the senses.
    Senses,
    /// A letter you will never send.
    Letter,
    /// Ten song titles.
    Titles,
    /// A pack from `hry/<name>.txt`.
    Custom(String),
}

impl GameKind {
    /// The name in the interface.
    pub fn name(&self) -> String {
        match self {
            GameKind::Senses => crate::tr!("smysly", "senses").into(),
            GameKind::Letter => {
                crate::tr!("dopis, který neodešleš", "a letter you won't send").into()
            }
            GameKind::Titles => crate::tr!("deset názvů", "ten titles").into(),
            GameKind::Custom(name) => name.clone(),
        }
    }

    /// One sentence about the game.
    pub fn description(&self) -> &'static str {
        match self {
            GameKind::Senses => crate::tr!(
                "Náhodný předmět a pět smyslů: co vidíš, slyšíš, cítíš.",
                "A random object and five senses: see, hear, feel."
            ),
            GameKind::Letter => crate::tr!(
                "Dopis někomu, komu ho nikdy nepošleš.",
                "A letter to someone you will never send it to."
            ),
            GameKind::Titles => crate::tr!(
                "Deset názvů písní za sebou, bez hodnocení.",
                "Ten song titles in a row, no judging."
            ),
            GameKind::Custom(_) => crate::tr!(
                "Vlastní balíček zadání ze složky hry/.",
                "Your own prompt pack from the hry/ folder."
            ),
        }
    }

    /// Short name for files and commands.
    pub fn slug(&self) -> String {
        match self {
            GameKind::Senses => "smysly".into(),
            GameKind::Letter => "dopis".into(),
            GameKind::Titles => "nazvy".into(),
            GameKind::Custom(name) => slugify(name),
        }
    }

    /// The English short name of a built-in game (`senses`, `letter`,
    /// `titles`); custom packs keep their own name.
    pub fn english_slug(&self) -> String {
        match self {
            GameKind::Senses => "senses".into(),
            GameKind::Letter => "letter".into(),
            GameKind::Titles => "titles".into(),
            GameKind::Custom(name) => slugify(name),
        }
    }
}

/// Prompt packs: the built-in lists plus lines from `hry/*.txt`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packs {
    pub objects: Vec<String>,
    pub recipients: Vec<String>,
    pub seeds: Vec<String>,
    /// Custom games: name and prompts.
    pub custom: Vec<(String, Vec<String>)>,
}

impl Default for Packs {
    fn default() -> Self {
        let owned = |list: &[&str]| list.iter().map(|s| s.to_string()).collect();
        Packs {
            objects: owned(OBJECTS),
            recipients: owned(RECIPIENTS),
            seeds: owned(SEEDS),
            custom: Vec::new(),
        }
    }
}

/// Prompt lines of a pack file: no blank lines, no `#` comments.
fn pack_lines(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(String::from)
        .collect()
}

impl Packs {
    /// Built-in packs plus every `.txt` file in `dir`. `smysly.txt`,
    /// `dopis.txt` and `nazvy.txt` extend the built-in games; other files
    /// become custom games named after the file.
    pub fn load(dir: &Path) -> Packs {
        let mut packs = Packs::default();
        let Ok(entries) = std::fs::read_dir(dir) else {
            return packs;
        };
        let mut files: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("txt")))
            .collect();
        files.sort();
        for file in files {
            let Ok(text) = crate::library::read_text_lossy(&file) else {
                continue;
            };
            let lines = pack_lines(&text);
            if lines.is_empty() {
                continue;
            }
            let stem = file
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            match fold_diacritics(&stem).to_lowercase().as_str() {
                "smysly" => packs.objects.extend(lines),
                "dopis" => packs.recipients.extend(lines),
                "nazvy" => packs.seeds.extend(lines),
                _ => packs.custom.push((stem, lines)),
            }
        }
        packs
    }

    /// All games, built-in first.
    pub fn games(&self) -> Vec<GameKind> {
        let mut games = vec![GameKind::Senses, GameKind::Letter, GameKind::Titles];
        games.extend(
            self.custom
                .iter()
                .map(|(name, _)| GameKind::Custom(name.clone())),
        );
        games
    }

    /// Finds a game by name or slug ("smysly", "dopis", "nazvy", a pack
    /// name) in either language ("senses", "letter", "titles").
    pub fn find(&self, name: &str) -> Option<GameKind> {
        let wanted = slugify(name);
        self.games().into_iter().find(|g| {
            g.slug() == wanted || g.english_slug() == wanted || slugify(&g.name()) == wanted
        })
    }

    /// Draws a prompt for a game.
    pub fn prompt(&self, kind: &GameKind, rng: &mut fastrand::Rng) -> String {
        let pick = |list: &[String], rng: &mut fastrand::Rng| -> String {
            if list.is_empty() {
                String::new()
            } else {
                list[rng.usize(..list.len())].clone()
            }
        };
        match kind {
            GameKind::Senses => format!(
                "Object: {}. Write about it through your senses: what you see, hear, smell, taste and touch. Stay with the object, don't explain it.",
                pick(&self.objects, rng)
            ),
            GameKind::Letter => format!(
                "Write a letter you will never send. To: {}. Say what you never said.",
                pick(&self.recipients, rng)
            ),
            GameKind::Titles => format!(
                "Write ten song titles, one per line. If you get stuck, start from \"{}\". Don't judge them.",
                pick(&self.seeds, rng)
            ),
            GameKind::Custom(name) => self
                .custom
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, lines)| pick(lines, rng))
                .unwrap_or_default(),
        }
    }
}

/// Longest game: the tape counter shows at most 999 seconds.
pub const MAX_MINUTES: u32 = 16;

/// Clamps a game length into 1..=16 minutes.
pub fn clamp_minutes(minutes: u32) -> u32 {
    minutes.clamp(1, MAX_MINUTES)
}

/// The non-empty lines of a piece of writing.
pub fn writing_lines(text: &str) -> Vec<String> {
    text.lines()
        .map(|l| l.trim_end().to_string())
        .filter(|l| !l.trim().is_empty())
        .collect()
}

/// Saves the writing from a game into `napady/dilna/` and returns the path.
pub fn save_writing(
    dir: &Path,
    kind: &GameKind,
    prompt: &str,
    text: &str,
    now: DateTime<Local>,
) -> io::Result<PathBuf> {
    let base = format!("{}-{}", now.format("%Y-%m-%d-%H%M"), kind.slug());
    let mut path = dir.join(format!("{base}.md"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{base}-{n}.md"));
        n += 1;
    }
    let content = format!(
        "# {} · {}\n\n> {prompt}\n\n{}\n",
        kind.name(),
        now.format("%Y-%m-%d %H:%M"),
        text.trim_end()
    );
    write_atomic(&path, &content)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn built_in_games_draw_english_prompts() {
        let packs = Packs::default();
        let mut rng = fastrand::Rng::with_seed(7);
        let games = packs.games();
        assert_eq!(games.len(), 3);
        for game in &games {
            let prompt = packs.prompt(game, &mut rng);
            assert!(prompt.is_ascii(), "{prompt}");
            assert!(prompt.len() > 20);
        }
        assert!(
            packs
                .prompt(&GameKind::Senses, &mut rng)
                .starts_with("Object: ")
        );
        assert!(
            packs
                .prompt(&GameKind::Titles, &mut rng)
                .contains("ten song titles")
        );
    }

    #[test]
    fn packs_from_files() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("smysly.txt"), "# moje\n\na tin whistle\n").unwrap();
        std::fs::write(
            dir.path().join("Ráno.txt"),
            "Write about the first sound you hear.\n",
        )
        .unwrap();
        std::fs::write(dir.path().join("prazdny.txt"), "\n# nic\n").unwrap();
        std::fs::write(dir.path().join("README.md"), "- not a pack\n").unwrap();
        let packs = Packs::load(dir.path());
        assert_eq!(packs.objects.last().unwrap(), "a tin whistle");
        assert_eq!(packs.custom.len(), 1);
        let games = packs.games();
        assert_eq!(games.len(), 4);
        assert_eq!(games[3], GameKind::Custom("Ráno".into()));
        assert_eq!(packs.find("rano"), Some(GameKind::Custom("Ráno".into())));
        assert_eq!(packs.find("dopis"), Some(GameKind::Letter));
        let mut rng = fastrand::Rng::with_seed(1);
        assert_eq!(
            packs.prompt(&games[3], &mut rng),
            "Write about the first sound you hear."
        );
    }

    #[test]
    fn writing_is_saved_and_split_into_lines() {
        let dir = tempfile::tempdir().unwrap();
        let now = Local.with_ymd_and_hms(2026, 10, 11, 18, 5, 0).unwrap();
        let text = "the cup is cold\n\n  rim like a moon  \n";
        let path =
            save_writing(dir.path(), &GameKind::Senses, "Object: a cup.", text, now).unwrap();
        assert_eq!(path.file_name().unwrap(), "2026-10-11-1805-smysly.md");
        let again = save_writing(dir.path(), &GameKind::Senses, "x", "y", now).unwrap();
        assert_eq!(again.file_name().unwrap(), "2026-10-11-1805-smysly-2.md");
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.starts_with("# smysly · 2026-10-11 18:05\n\n> Object: a cup.\n\n"));
        assert_eq!(
            writing_lines(text),
            vec!["the cup is cold", "  rim like a moon"]
        );
        assert_eq!(clamp_minutes(0), 1);
        assert_eq!(clamp_minutes(30), 16);
    }
}
