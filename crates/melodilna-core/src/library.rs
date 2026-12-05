//! The data folder: songs, settings and the files around them.

use crate::folder::{LOCAL_FILE, SETTINGS_FILE};
use crate::progressions::{self, Progression};
use crate::settings::{LocalSettings, Period, Rhythm, Settings, SettingsError, load_toml};
use crate::song::{Song, SongStatus};
use crate::text::{fold_diacritics, slugify};
use chrono::{Datelike, NaiveDate};
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const SONGS_DIR: &str = "pisne";
pub const SONG_FILE: &str = "pisen.cho";
pub const NOTES_FILE: &str = "poznamky.md";
pub const RECORDINGS_DIR: &str = "nahravky";
pub const IDEAS_DIR: &str = "napady";
pub const GAMES_DIR: &str = "hry";
pub const PRACTICE_DIR: &str = "cviceni";
pub const SESSIONS_FILE: &str = "sezeni.jsonl";
pub const SOUNDS_DIR: &str = "zvuky";
pub const PROGRESSIONS_FILE: &str = "postupy.toml";

/// Lines every `.gitignore` of a data folder needs.
pub const GITIGNORE_LINES: [&str; 3] = ["pisne/*/nahravky/", "zvuky/", "mistni.toml"];

const GAMES_README_CS: &str = "# Balíčky zadání pro psací hry

Každý soubor `.txt` je jeden balíček, jedno zadání na řádek. Zadání piš anglicky.

- `smysly.txt` přidá předměty do hry Smysly (například: a cracked teacup).
- `dopis.txt` přidá adresáty do hry Dopis (například: the friend you stopped calling).
- `nazvy.txt` přidá slova, od kterých se odrazí hra Deset názvů.
- Jakýkoli jiný soubor se objeví jako vlastní hra a zadání se z něj losují.

Prázdné řádky a řádky začínající `#` se přeskakují.
";

const GAMES_README_EN: &str = "# Prompt packs for the writing games

Each `.txt` file is one pack, one prompt per line. Write the prompts in English.

- `smysly.txt` adds objects to the Senses game (for example: a cracked teacup).
- `dopis.txt` adds addressees to the Letter game (for example: the friend you stopped calling).
- `nazvy.txt` adds words for the Ten titles game to start from.
- Any other file shows up as a game of its own, with prompts drawn from it.

Empty lines and lines starting with `#` are skipped.
";

/// Writes a file through a temporary file and a rename, so a crash never
/// leaves a half-written song behind.
pub fn write_atomic(path: &Path, text: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let temp = path.with_file_name(format!(".{file_name}.tmp"));
    std::fs::write(&temp, text)?;
    std::fs::rename(&temp, path)
}

/// Reads a text file, replacing invalid UTF-8 instead of failing.
pub fn read_text_lossy(path: &Path) -> io::Result<String> {
    let bytes = std::fs::read(path)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// What `init` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitReport {
    pub root: PathBuf,
    /// Files and folders created, relative to the root.
    pub created: Vec<String>,
}

/// Creates (or completes) a data folder. Existing files are never overwritten;
/// a `.gitignore` only gets the missing lines appended.
pub fn init(root: &Path) -> io::Result<InitReport> {
    let mut created = Vec::new();
    std::fs::create_dir_all(root)?;
    for dir in [SONGS_DIR, IDEAS_DIR, GAMES_DIR, PRACTICE_DIR, SOUNDS_DIR] {
        let path = root.join(dir);
        if !path.exists() {
            std::fs::create_dir_all(&path)?;
            created.push(format!("{dir}/"));
        }
    }
    let files = [
        (SETTINGS_FILE, crate::settings::settings_template()),
        (LOCAL_FILE, crate::settings::local_template().to_string()),
        (
            PROGRESSIONS_FILE,
            progressions::file_text(&progressions::builtin()),
        ),
        (
            "hry/README.md",
            crate::tr!(GAMES_README_CS, GAMES_README_EN).to_string(),
        ),
    ];
    for (name, text) in files {
        let path = root.join(name);
        if !path.exists() {
            write_atomic(&path, &text)?;
            created.push(name.to_string());
        }
    }
    let gitignore = root.join(".gitignore");
    let existing = std::fs::read_to_string(&gitignore).unwrap_or_default();
    let missing: Vec<&str> = GITIGNORE_LINES
        .iter()
        .copied()
        .filter(|line| !existing.lines().any(|l| l.trim() == *line))
        .collect();
    if !missing.is_empty() {
        let mut text = existing.clone();
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        if existing.is_empty() {
            text.push_str(crate::tr!(
                "# Melodílna: nahrávky, zvuky a nastavení počítače do gitu nepatří.\n",
                "# Melodílna: recordings, sounds and machine settings stay out of git.\n"
            ));
        }
        for line in missing {
            text.push_str(line);
            text.push('\n');
        }
        write_atomic(&gitignore, &text)?;
        created.push(".gitignore".to_string());
    }
    Ok(InitReport {
        root: root.to_path_buf(),
        created,
    })
}

/// Name of the file a conflicting version is saved to, next to `pisen.cho`.
pub const CONFLICT_FILE: &str = "pisen.konflikt.cho";

/// What a song file looked like when it was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiskState {
    pub text: String,
    /// Last modification time, when the file system reports it.
    pub modified: Option<SystemTime>,
}

impl DiskState {
    /// Reads the current state of a file, `None` when it does not exist.
    pub fn read(path: &Path) -> Option<DiskState> {
        let text = read_text_lossy(path).ok()?;
        let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        Some(DiskState { text, modified })
    }
}

/// A song on disk.
#[derive(Debug, Clone, PartialEq)]
pub struct SongEntry {
    /// Folder name inside `pisne/`.
    pub slug: String,
    /// Path of `pisen.cho`.
    pub path: PathBuf,
    pub song: Song,
    /// The file as it was when this entry was read or last saved. Saving
    /// compares it with the disk, so changes made elsewhere are never lost.
    pub on_disk: Option<DiskState>,
}

/// How saving a song went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveOutcome {
    Saved,
    /// The file changed on disk since it was read. Nothing was overwritten;
    /// our version went to `kept`.
    Conflict {
        kept: PathBuf,
        /// When the file on disk was changed, if known.
        changed_at: Option<SystemTime>,
    },
}

impl SongEntry {
    /// Title from the file, or the folder name.
    pub fn title(&self) -> String {
        self.song.title().unwrap_or_else(|| self.slug.clone())
    }

    pub fn folder(&self) -> PathBuf {
        self.path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default()
    }

    /// Path of the song's notes (`poznamky.md`).
    pub fn notes_path(&self) -> PathBuf {
        self.folder().join(NOTES_FILE)
    }

    /// Reads a song file.
    pub fn read(slug: &str, path: PathBuf) -> io::Result<SongEntry> {
        let state = DiskState::read(&path).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                crate::tr!("soubor písně nejde přečíst", "the song file can't be read"),
            )
        })?;
        Ok(SongEntry {
            slug: slug.to_string(),
            song: Song::parse(&state.text),
            path,
            on_disk: Some(state),
        })
    }
}

/// Was the file changed by someone else since `loaded` was read?
///
/// Both the modification time and the content are compared. Some file
/// systems keep the time only to the second, so a quick second edit can keep
/// the same time; and a new time with the same content (a `touch`, a git
/// checkout) loses nothing. So the content decides; the time goes into the
/// message for the user.
fn changed_elsewhere(loaded: Option<&DiskState>, now: Option<&DiskState>) -> bool {
    match (loaded, now) {
        // Deleted elsewhere: writing it again loses nothing.
        (_, None) => false,
        // A file appeared where we expected none.
        (None, Some(_)) => true,
        (Some(loaded), Some(now)) => {
            let untouched = loaded.modified.is_some() && loaded.modified == now.modified;
            if untouched && loaded.text == now.text {
                return false;
            }
            loaded.text != now.text
        }
    }
}

/// A free name for a conflicting copy: `pisen.konflikt.cho`, then `pisen.konflikt-2.cho`, ...
fn conflict_path(folder: &Path) -> PathBuf {
    let first = folder.join(CONFLICT_FILE);
    if !first.exists() {
        return first;
    }
    (2..)
        .map(|n| folder.join(format!("pisen.konflikt-{n}.cho")))
        .find(|p| !p.exists())
        .unwrap_or(first)
}

/// Error opening the data folder.
#[derive(Debug, thiserror::Error)]
pub enum LibraryError {
    #[error("{}", crate::trf!(
        "Složka {0} ještě není složka Melodílny. Založ ji: melo init {0}",
        "The folder {0} is not a Melodílna folder yet. Create it: melo init {0}",
        .0
    ))]
    NotInitialized(String),
    #[error("{0}")]
    Io(#[from] io::Error),
}

/// Progress towards the chosen rhythm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RhythmStats {
    /// Sketches finished so far.
    pub finished_total: usize,
    /// Sketches finished in the current week or month.
    pub finished_this_period: usize,
    pub rhythm: Rhythm,
}

impl RhythmStats {
    /// One line for the cover, e.g. "dokončené skici 2 · rytmus jedna týdně · tento týden 1 z 1".
    pub fn describe(&self) -> String {
        let period = match self.rhythm.obdobi {
            Period::Tyden => crate::tr!("tento týden", "this week"),
            Period::Mesic => crate::tr!("tento měsíc", "this month"),
        };
        crate::trf!(
            "dokončené skici {} · rytmus {} · {period} {} z {}",
            "finished sketches {} · rhythm {} · {period} {} of {}",
            self.finished_total,
            self.rhythm.describe(),
            self.finished_this_period,
            self.rhythm.pocet
        )
    }
}

/// Is `date` in the same week (Monday to Sunday) or month as `today`?
fn same_period(date: NaiveDate, today: NaiveDate, period: Period) -> bool {
    match period {
        Period::Tyden => date.iso_week() == today.iso_week(),
        Period::Mesic => date.year() == today.year() && date.month() == today.month(),
    }
}

/// Counts finished sketches overall and in the current period.
pub fn rhythm_stats(songs: &[SongEntry], rhythm: &Rhythm, today: NaiveDate) -> RhythmStats {
    let finished_total = songs.iter().filter(|e| e.song.is_finished_sketch()).count();
    let finished_this_period = songs
        .iter()
        .filter_map(|e| e.song.sketch_finished())
        .filter(|d| same_period(*d, today, rhythm.obdobi))
        .count();
    RhythmStats {
        finished_total,
        finished_this_period,
        rhythm: rhythm.clone(),
    }
}

/// The opened data folder.
#[derive(Debug, Clone)]
pub struct Library {
    pub root: PathBuf,
}

impl Library {
    /// Opens a data folder; it must contain `melodilna.toml`.
    pub fn open(root: &Path) -> Result<Library, LibraryError> {
        if !root.join(SETTINGS_FILE).is_file() {
            return Err(LibraryError::NotInitialized(root.display().to_string()));
        }
        Ok(Library {
            root: root.to_path_buf(),
        })
    }

    pub fn settings(&self) -> Result<Settings, SettingsError> {
        load_toml(&self.root.join(SETTINGS_FILE))
    }

    pub fn local_settings(&self) -> Result<LocalSettings, SettingsError> {
        load_toml(&self.root.join(LOCAL_FILE))
    }

    pub fn progressions(&self) -> progressions::Loaded {
        progressions::load(&self.root.join(PROGRESSIONS_FILE))
    }

    pub fn path(&self, relative: &str) -> PathBuf {
        self.root.join(relative)
    }

    /// All songs, oldest first (by creation date, then folder name).
    pub fn songs(&self) -> Vec<SongEntry> {
        let Ok(dirs) = std::fs::read_dir(self.root.join(SONGS_DIR)) else {
            return Vec::new();
        };
        let mut songs: Vec<SongEntry> = dirs
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.path().is_dir())
            .filter_map(|entry| {
                let slug = entry.file_name().to_string_lossy().to_string();
                SongEntry::read(&slug, entry.path().join(SONG_FILE)).ok()
            })
            .collect();
        songs.sort_by(|a, b| {
            let key_a = (a.song.created(), &a.slug);
            let key_b = (b.song.created(), &b.slug);
            // Songs without a date go last.
            match (key_a.0, key_b.0) {
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                _ => key_a.cmp(&key_b),
            }
        });
        songs
    }

    /// Songs grouped by status in the order in progress, sketch, done, shelved,
    /// each with its number on the cover (1-based, in creation order).
    pub fn songs_by_status(&self) -> Vec<(usize, SongEntry)> {
        let mut numbered: Vec<(usize, SongEntry)> = self
            .songs()
            .into_iter()
            .enumerate()
            .map(|(i, e)| (i + 1, e))
            .collect();
        numbered.sort_by_key(|(n, e)| (e.song.status().cover_rank(), *n));
        numbered
    }

    /// Finds a song by cover number ("2", "02"), folder name or title.
    pub fn find_song(&self, query: &str) -> Option<SongEntry> {
        let songs = self.songs();
        let query = query.trim();
        if let Ok(number) = query.parse::<usize>() {
            return songs.into_iter().nth(number.checked_sub(1)?);
        }
        let folded = fold_diacritics(query).to_lowercase();
        let slug = slugify(query);
        songs
            .iter()
            .find(|e| e.slug == slug)
            .or_else(|| {
                songs
                    .iter()
                    .find(|e| fold_diacritics(&e.title()).to_lowercase() == folded)
            })
            .or_else(|| songs.iter().find(|e| e.slug.starts_with(&slug)))
            .cloned()
    }

    /// Creates a new song folder with a sketch. A taken folder name gets a number.
    pub fn create_song(
        &self,
        title: &str,
        progression: &Progression,
        bpm: u32,
        beats_per_bar: u32,
        today: NaiveDate,
    ) -> io::Result<SongEntry> {
        let base = slugify(title);
        let songs_dir = self.root.join(SONGS_DIR);
        let mut slug = base.clone();
        let mut n = 2;
        while songs_dir.join(&slug).exists() {
            slug = format!("{base}-{n}");
            n += 1;
        }
        let title = if title.trim().is_empty() {
            crate::tr!("bez názvu", "untitled")
        } else {
            title.trim()
        };
        let song = Song::new_sketch(title, progression, bpm, beats_per_bar, today);
        let path = songs_dir.join(&slug).join(SONG_FILE);
        write_atomic(&path, &song.to_text())?;
        let on_disk = DiskState::read(&path);
        Ok(SongEntry {
            slug,
            path,
            song,
            on_disk,
        })
    }

    /// Writes a song back to its file, unless the file was changed elsewhere
    /// since the entry was read. Then nothing is overwritten and this version
    /// is saved next to it as `pisen.konflikt.cho`.
    pub fn save(&self, entry: &mut SongEntry) -> io::Result<SaveOutcome> {
        let now = DiskState::read(&entry.path);
        let text = entry.song.to_text();
        if changed_elsewhere(entry.on_disk.as_ref(), now.as_ref()) {
            let kept = conflict_path(&entry.folder());
            write_atomic(&kept, &text)?;
            return Ok(SaveOutcome::Conflict {
                kept,
                changed_at: now.and_then(|n| n.modified),
            });
        }
        write_atomic(&entry.path, &text)?;
        entry.on_disk = DiskState::read(&entry.path);
        Ok(SaveOutcome::Saved)
    }

    /// Saves text next to the song as `pisen.konflikt.cho` without touching
    /// the song itself, and returns where it went.
    pub fn keep_aside(&self, entry: &SongEntry, text: &str) -> io::Result<PathBuf> {
        let path = conflict_path(&entry.folder());
        write_atomic(&path, text)?;
        Ok(path)
    }

    /// The song as it is on disk now.
    pub fn reread(&self, entry: &SongEntry) -> io::Result<SongEntry> {
        SongEntry::read(&entry.slug, entry.path.clone())
    }

    /// Progress towards the rhythm from the settings.
    pub fn stats(&self, today: NaiveDate) -> RhythmStats {
        let rhythm = self.settings().unwrap_or_default().rytmus;
        rhythm_stats(&self.songs(), &rhythm, today)
    }

    /// Path of the session log.
    pub fn sessions_path(&self) -> PathBuf {
        self.root.join(PRACTICE_DIR).join(SESSIONS_FILE)
    }

    /// Count of songs with a given status.
    pub fn count_with_status(&self, status: SongStatus) -> usize {
        self.songs()
            .iter()
            .filter(|e| e.song.status() == status)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progressions::builtin;

    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    fn library() -> (tempfile::TempDir, Library) {
        let dir = tempfile::tempdir().unwrap();
        init(dir.path()).unwrap();
        let lib = Library::open(dir.path()).unwrap();
        (dir, lib)
    }

    #[test]
    fn init_creates_everything_once() {
        let dir = tempfile::tempdir().unwrap();
        let report = init(dir.path()).unwrap();
        for name in [
            "pisne/",
            "napady/",
            "hry/",
            "cviceni/",
            "zvuky/",
            "melodilna.toml",
            "mistni.toml",
            "postupy.toml",
            ".gitignore",
        ] {
            assert!(report.created.contains(&name.to_string()), "{name}");
        }
        let gitignore = std::fs::read_to_string(dir.path().join(".gitignore")).unwrap();
        for line in GITIGNORE_LINES {
            assert!(gitignore.contains(line));
        }
        // A second run changes nothing.
        let again = init(dir.path()).unwrap();
        assert!(again.created.is_empty(), "{:?}", again.created);
        // Settings files parse; the new folder remembers its language.
        let lib = Library::open(dir.path()).unwrap();
        let settings = lib.settings().unwrap();
        assert_eq!(settings.rozhrani.language(), Some(crate::lang::Lang::Cs));
        assert_eq!(
            Settings {
                rozhrani: Default::default(),
                ..settings
            },
            Settings::default()
        );
        assert_eq!(lib.progressions().progressions, builtin());
    }

    #[test]
    fn init_completes_an_existing_gitignore() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(".gitignore"), "*.bak\nzvuky/").unwrap();
        init(dir.path()).unwrap();
        let text = std::fs::read_to_string(dir.path().join(".gitignore")).unwrap();
        assert!(text.starts_with("*.bak\nzvuky/\n"));
        assert_eq!(text.matches("zvuky/").count(), 1);
        assert!(text.contains("mistni.toml"));
    }

    #[test]
    fn open_requires_settings() {
        let dir = tempfile::tempdir().unwrap();
        let err = Library::open(dir.path()).unwrap_err();
        assert!(err.to_string().contains("melo init"));
    }

    #[test]
    fn create_find_and_save_songs() {
        let (_dir, lib) = library();
        let first = lib
            .create_song("grey morning", &builtin()[0], 92, 4, day("2026-10-01"))
            .unwrap();
        assert_eq!(first.slug, "grey-morning");
        let second = lib
            .create_song("grey morning", &builtin()[1], 92, 4, day("2026-10-02"))
            .unwrap();
        assert_eq!(second.slug, "grey-morning-2");
        lib.create_song("Static", &builtin()[0], 92, 4, day("2026-10-03"))
            .unwrap();

        let songs = lib.songs();
        assert_eq!(songs.len(), 3);
        assert_eq!(songs[2].title(), "Static");
        assert_eq!(lib.find_song("3").unwrap().slug, "static");
        assert_eq!(lib.find_song("02").unwrap().slug, "grey-morning-2");
        assert_eq!(lib.find_song("static").unwrap().slug, "static");
        assert_eq!(lib.find_song("Grey Morning").unwrap().slug, "grey-morning");
        assert!(lib.find_song("9").is_none());

        let mut entry = lib.find_song("static").unwrap();
        entry.song.set_status(SongStatus::Done, day("2026-10-05"));
        lib.save(&mut entry).unwrap();
        let reloaded = lib.find_song("static").unwrap();
        assert_eq!(reloaded.song.status(), SongStatus::Done);

        let grouped = lib.songs_by_status();
        assert_eq!(grouped.last().unwrap().0, 3);
        assert_eq!(lib.count_with_status(SongStatus::Sketch), 2);
    }

    #[test]
    fn broken_files_do_not_stop_the_library() {
        let (dir, lib) = library();
        let folder = dir.path().join("pisne/rucni");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(SONG_FILE), b"{title: ru\xffcni}\n[Am]la la\n").unwrap();
        std::fs::create_dir_all(dir.path().join("pisne/prazdna")).unwrap();
        std::fs::write(dir.path().join("pisne/soubor.txt"), "x").unwrap();
        let songs = lib.songs();
        assert_eq!(songs.len(), 1);
        assert!(songs[0].title().starts_with("ru"));
    }

    #[test]
    fn rhythm_counts_this_week() {
        let (_dir, lib) = library();
        let mut a = lib
            .create_song("a", &builtin()[0], 92, 4, day("2026-09-01"))
            .unwrap();
        a.song.set_status(SongStatus::InProgress, day("2026-09-20"));
        lib.save(&mut a).unwrap();
        let mut b = lib
            .create_song("b", &builtin()[0], 92, 4, day("2026-10-05"))
            .unwrap();
        b.song.set_status(SongStatus::Done, day("2026-10-06"));
        lib.save(&mut b).unwrap();
        // 2026-10-06 is a Tuesday; 2026-10-11 the Sunday of the same week.
        let stats = lib.stats(day("2026-10-11"));
        assert_eq!(stats.finished_total, 2);
        assert_eq!(stats.finished_this_period, 1);
        assert_eq!(
            stats.describe(),
            "dokončené skici 2 · rytmus jedna týdně · tento týden 1 z 1"
        );
        let next_week = lib.stats(day("2026-10-12"));
        assert_eq!(next_week.finished_this_period, 0);
    }

    #[test]
    fn changes_made_elsewhere_are_never_overwritten() {
        let (_dir, lib) = library();
        let mut entry = lib
            .create_song("grey morning", &builtin()[0], 92, 4, day("2026-10-01"))
            .unwrap();
        // Our edit, saved normally.
        entry.song.set_tempo(100);
        assert_eq!(lib.save(&mut entry).unwrap(), SaveOutcome::Saved);

        // Someone edits the file in another editor.
        let theirs = std::fs::read_to_string(&entry.path)
            .unwrap()
            .replace("{tempo: 100}", "{tempo: 70}");
        std::fs::write(&entry.path, &theirs).unwrap();

        // Our next save must not overwrite it.
        entry.song.set_tempo(120);
        let outcome = lib.save(&mut entry).unwrap();
        let SaveOutcome::Conflict { kept, .. } = outcome else {
            panic!("expected a conflict, got {outcome:?}");
        };
        assert_eq!(kept.file_name().unwrap(), CONFLICT_FILE);
        assert_eq!(std::fs::read_to_string(&entry.path).unwrap(), theirs);
        assert!(
            std::fs::read_to_string(&kept)
                .unwrap()
                .contains("{tempo: 120}")
        );
        // The conflict copy is not a song of its own.
        assert_eq!(lib.songs().len(), 1);

        // A second conflict does not overwrite the first copy.
        let outcome = lib.save(&mut entry).unwrap();
        assert!(matches!(outcome, SaveOutcome::Conflict { ref kept, .. }
            if kept.file_name().unwrap() == "pisen.konflikt-2.cho"));

        // After reading the disk version again, saving works.
        let mut fresh = lib.reread(&entry).unwrap();
        fresh.song.set_tempo(80);
        assert_eq!(lib.save(&mut fresh).unwrap(), SaveOutcome::Saved);
    }

    #[test]
    fn same_content_with_a_new_time_is_not_a_conflict() {
        let (_dir, lib) = library();
        let mut entry = lib
            .create_song("static", &builtin()[0], 92, 4, day("2026-10-01"))
            .unwrap();
        let text = std::fs::read_to_string(&entry.path).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(&entry.path, &text).unwrap();
        entry.song.set_tempo(100);
        assert_eq!(lib.save(&mut entry).unwrap(), SaveOutcome::Saved);
        // A deleted file is simply written again.
        std::fs::remove_file(&entry.path).unwrap();
        assert_eq!(lib.save(&mut entry).unwrap(), SaveOutcome::Saved);
    }

    #[test]
    fn atomic_write_replaces_content() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a/b.txt");
        write_atomic(&path, "one").unwrap();
        write_atomic(&path, "two").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "two");
        assert_eq!(std::fs::read_dir(dir.path().join("a")).unwrap().count(), 1);
    }
}
